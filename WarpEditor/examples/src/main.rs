//! Headless Rope, Rich-Markdown, Multi-Cursor, Diff, and Vim-FSA Engine Lab
//! powered by WarpEditor (warp_editor + vim + markdown_parser + sum_tree).

use std::borrow::Cow;
use std::path::PathBuf;
use std::time::Instant;

use anyhow::{Context, Result, anyhow};
use clap::{Parser, Subcommand};
use futures_lite::future::block_on;
use markdown_parser::parse_markdown;
use string_offset::CharOffset;
use vec1::Vec1;
use vim::vim::{BracketChar, Direction, VimEvent, VimModel, WordBound, WordType};
use vim::{
    find_next_paragraph_end, find_previous_paragraph_start, vim_find_matching_bracket,
    vim_word_iterator_from_offset,
};
use warp_editor::content::buffer::{Buffer, BufferEditAction, EditOrigin};
use warp_editor::content::diff::text_diff;
use warp_editor::content::find::SearchConfig;
use warp_editor::content::markdown::MarkdownStyle;
use warp_editor::content::selection_model::BufferSelectionModel;
use warp_editor::content::text::{IndentBehavior, TextStyles};
use warp_editor::model::CoreEditorModel;
use warp_editor::render::model::{RenderState, RichTextStyles};
use warp_editor::selection::SelectionModel;
use warpui::AssetProvider;
use warpui::platform::{AppBuilder, AppCallbacks, TerminationMode};
use warpui_core::keymap::Keystroke;
use pathfinder_color::ColorU;
use warp_editor::render::model::{
    BrokenLinkStyle, CheckBoxStyle, DEFAULT_BLOCK_SPACINGS, HorizontalRuleStyle, InlineCodeStyle,
    PARAGRAPH_MIN_HEIGHT, ParagraphStyles, TableStyle,
};
use warpui_core::elements::{Border, Fill};
use warpui_core::fonts::{FamilyId, Weight};
use warpui_core::{AppContext, Entity, ModelAsRef, ModelContext, ModelHandle};

#[derive(Parser)]
#[command(
    name = "editor_engine_lab",
    about = "Non-trivial WarpEditor + Vim engine lab: Markdown Rope, Regex Search, Multi-Cursor, Histogram Diff, Undo/Redo, Vim FSA, and 50k-line Benchmark"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Run all 4 stages end-to-end (default).
    Demo,
    /// Parse a local Markdown file into a WarpEditor Buffer and inspect its outline & exports.
    Outline {
        /// Path to a Markdown file.
        file: PathBuf,
    },
    /// Load any file into a SumTree Buffer and run lazy-DFA search.
    Search {
        /// Literal or regex search pattern.
        pattern: String,
        /// Path to the file to search.
        file: PathBuf,
        /// Interpret pattern as a regular expression.
        #[arg(long)]
        regex: bool,
        /// Case-insensitive search.
        #[arg(short = 'i', long)]
        ignore_case: bool,
    },
}


fn default_headless_styles() -> RichTextStyles {
    let white = ColorU::white();
    let paragraph = ParagraphStyles {
        font_family: FamilyId(0),
        font_size: 13.0,
        font_weight: Weight::Normal,
        line_height_ratio: 1.4,
        text_color: white,
        baseline_ratio: 0.75,
        fixed_width_tab_size: None,
    };
    let mut code_paragraph = paragraph;
    code_paragraph.fixed_width_tab_size = Some(4);
    RichTextStyles {
        base_text: paragraph,
        code_text: code_paragraph,
        code_background: Fill::None,
        embedding_background: Fill::None,
        embedding_text: code_paragraph,
        code_border: Border::new(0.0),
        placeholder_color: white,
        selection_fill: Fill::None,
        cursor_fill: Fill::None,
        inline_code_style: InlineCodeStyle {
            font_family: FamilyId(0),
            background: white,
            font_color: white,
        },
        check_box_style: CheckBoxStyle {
            border_width: 2.0,
            border_color: white,
            icon_path: "bundled/svg/check-thick.svg",
            background: white,
            hover_background: white,
        },
        horizontal_rule_style: HorizontalRuleStyle {
            rule_height: 2.0,
            color: white,
        },
        broken_link_style: BrokenLinkStyle {
            icon_path: "bundled/svg/link-broken-02.svg",
            icon_color: white,
        },
        block_spacings: DEFAULT_BLOCK_SPACINGS,
        show_placeholder_text_on_empty_block: false,
        minimum_paragraph_height: Some(PARAGRAPH_MIN_HEIGHT),
        cursor_width: 1.0,
        highlight_urls: true,
        table_style: TableStyle {
            border_color: white,
            header_background: white,
            cell_background: white,
            alternate_row_background: None,
            text_color: white,
            header_text_color: white,
            scrollbar_nonactive_thumb_color: white,
            scrollbar_active_thumb_color: white,
            font_family: FamilyId(0),
            font_size: 13.0,
            cell_padding: 8.0,
            outer_border: true,
            column_dividers: true,
            row_dividers: true,
        },
    }
}

struct EmptyAssets;

impl AssetProvider for EmptyAssets {
    fn get(&self, path: &str) -> Result<Cow<'_, [u8]>> {
        Err(anyhow!("no embedded asset at {path}"))
    }
}

/// Minimal concrete CoreEditorModel hosting Buffer + BufferSelectionModel + SelectionModel + RenderState.
struct DocumentEditor {
    content: ModelHandle<Buffer>,
    buffer_selection: ModelHandle<BufferSelectionModel>,
    selection: ModelHandle<SelectionModel>,
    render_state: ModelHandle<RenderState>,
}

impl Entity for DocumentEditor {
    type Event = ();
}

impl DocumentEditor {
    fn from_plain(text: &str, ctx: &mut AppContext) -> ModelHandle<Self> {
        let render_state = ctx.add_model(|ctx| {
            RenderState::new(default_headless_styles(), false, None, ctx)
        });
        let content = ctx.add_model(|_| Buffer::new(Box::new(|_, _| IndentBehavior::Ignore)));
        let buffer_selection = ctx.add_model(|_| BufferSelectionModel::new(content.clone()));
        let text_owned = text.to_string();
        let bs_clone = buffer_selection.clone();
        content.update(ctx, |buf, ctx| {
            *buf = Buffer::from_plain_text(
                &text_owned,
                None,
                Box::new(|_, _| IndentBehavior::Ignore),
                bs_clone,
                ctx,
            );
        });
        let selection = ctx.add_model(|ctx| {
            SelectionModel::new(
                content.clone(),
                render_state.clone(),
                buffer_selection.clone(),
                None,
                ctx,
            )
        });
        ctx.add_model(|_| Self {
            content,
            buffer_selection,
            selection,
            render_state,
        })
    }

    fn from_markdown(markdown: &str, ctx: &mut AppContext) -> Result<ModelHandle<Self>> {
        let formatted = parse_markdown(markdown).context("parse_markdown failed")?;
        let render_state = ctx.add_model(|ctx| {
            RenderState::new(default_headless_styles(), false, None, ctx)
        });
        let content = ctx.add_model(|_| Buffer::new(Box::new(|_, _| IndentBehavior::Ignore)));
        let buffer_selection = ctx.add_model(|_| BufferSelectionModel::new(content.clone()));
        let bs_clone = buffer_selection.clone();
        content.update(ctx, |buf, ctx| {
            *buf = Buffer::from_formatted_text(
                formatted,
                None,
                Box::new(|_, _| IndentBehavior::Ignore),
                bs_clone,
                ctx,
            );
        });
        let selection = ctx.add_model(|ctx| {
            SelectionModel::new(
                content.clone(),
                render_state.clone(),
                buffer_selection.clone(),
                None,
                ctx,
            )
        });
        Ok(ctx.add_model(|_| Self {
            content,
            buffer_selection,
            selection,
            render_state,
        }))
    }
}

impl CoreEditorModel for DocumentEditor {
    type T = Self;

    fn content(&self) -> &ModelHandle<Buffer> {
        &self.content
    }

    fn buffer_selection_model(&self) -> &ModelHandle<BufferSelectionModel> {
        &self.buffer_selection
    }

    fn selection_model(&self) -> &ModelHandle<SelectionModel> {
        &self.selection
    }

    fn render_state(&self) -> &ModelHandle<RenderState> {
        &self.render_state
    }

    fn validate(&self, _ctx: &impl ModelAsRef) {}

    fn active_text_style(&self) -> TextStyles {
        TextStyles::default()
    }

    fn on_buffer_version_updated(
        &self,
        _buffer_version: warp_editor::content::version::BufferVersion,
        _ctx: &mut ModelContext<Self::T>,
    ) {
    }
}

/// Captures emitted VimEvents via WarpUI's Entity-Model subscription bus.
struct VimEventRecorder {
    _vim_model: ModelHandle<VimModel>,
    events: Vec<(String, u32)>,
}

impl Entity for VimEventRecorder {
    type Event = ();
}

impl VimEventRecorder {
    fn new(vim_model: &ModelHandle<VimModel>, ctx: &mut ModelContext<Self>) -> Self {
        ctx.subscribe_to_model(vim_model, |recorder, _, event: &VimEvent, _| {
            recorder
                .events
                .push((format!("{:?}", event.event_type()), event.count()));
        });
        Self {
            _vim_model: vim_model.clone(),
            events: Vec::new(),
        }
    }
}

fn sample_markdown() -> &'static str {
    concat!(
        "# WarpEditor Engine Architecture\n\n",
        "WarpEditor stores rich text inside a B-tree rope (`SumTree`) with **O(log n)** seeks ",
        "and first-class [Markdown round-trip](https://github.com/warpdotdev/warp) support.\n\n",
        "## Core Capabilities\n\n",
        "- Lazy-DFA regular expression search over non-contiguous chunks\n",
        "- Anchor-tracked multi-cursor edits with full undo/redo\n",
        "- Histogram diff ingestion for incremental file reload\n\n",
        "### Example Pipeline\n\n",
        "```rust\n",
        "let query = buffer.prepare_search(&SearchConfig::regex(r\"ERR-\\d{4}\"))?;\n",
        "let (_, results) = buffer.search(query).await;\n",
        "```\n\n",
        "> See also [WarpUI Docs](https://docs.warp.dev/terminal) for GPU layout integration.\n",
    )
}

fn inspect_markdown_buffer(markdown: &str, label: &str, ctx: &mut AppContext) -> Result<()> {
    let editor = DocumentEditor::from_markdown(markdown, ctx)?;
    let buf_handle = editor.as_ref(ctx).content().clone();
    let buf = buf_handle.as_ref(ctx);

    println!("=== Stage 1: Rich Markdown Model & Outline ({label}) ===");
    println!(
        "Buffer length: {} chars | max CharOffset: {:?}",
        buf.text().as_str().chars().count(),
        buf.max_charoffset()
    );

    let outlines: Vec<_> = buf.outline_blocks().collect();
    println!("Outline blocks ({}):", outlines.len());
    for (idx, block) in outlines.iter().enumerate().take(20) {
        let preview = buf
            .text_in_range(block.start..block.end)
            .as_str()
            .replace('\n', " / ");
        let short = if preview.chars().count() > 72 {
            format!("{}...", preview.chars().take(72).collect::<String>())
        } else {
            preview
        };
        println!(
            "  [{idx:02}] {:?} {:?}..{:?} -> {:?}",
            block.block_type, block.start, block.end, short
        );
    }

    let mut links: Vec<(CharOffset, String)> = Vec::new();
    let max_off = buf.max_charoffset().as_usize();
    let mut last_url: Option<String> = None;
    for i in 1..=max_off {
        let off = CharOffset::from(i);
        let url = buf.link_url_at_offset(off);
        if url != last_url {
            if let Some(ref u) = url {
                links.push((off, u.clone()));
            }
            last_url = url;
        }
    }
    println!("Detected hyperlinks ({}):", links.len());
    for (off, url) in &links {
        println!("  offset {:?} -> {url}", off);
    }

    let exported_md = buf.to_markdown(MarkdownStyle::Export {
        app_context: Some(ctx),
        should_not_escape_markdown_punctuation: true,
    });
    let full_range = CharOffset::from(1)..buf.max_charoffset() + 1;
    let html = buf
        .ranges_as_html(Vec1::new(full_range), ctx)
        .unwrap_or_default();
    println!(
        "Round-trip export: Markdown={} bytes | HTML={} bytes\n",
        exported_md.len(),
        html.len()
    );
    Ok(())
}

fn run_stage2_search_multicursor_diff_undo(ctx: &mut AppContext) -> Result<()> {
    println!("=== Stage 2: Regex Search, Multi-Cursor Batch Replace, Histogram Diff & Undo/Redo ===");
    let initial = concat!(
        "fn handle_request(req: Request) -> Response {\n",
        "    // TODO(alice): add request timeout check\n",
        "    let user = authenticate(&req);\n",
        "    // TODO(bob): validate rate limit bucket\n",
        "    let payload = decode_body(req.body);\n",
        "    // TODO(carol): emit structured latency metric\n",
        "    dispatch(user, payload)\n",
        "}\n"
    );

    let editor = DocumentEditor::from_plain(initial, ctx);
    let buf_handle = editor.as_ref(ctx).content().clone();

    let pattern = r"TODO\([a-z]+\):[^\n]*";
    let config = SearchConfig::regex(pattern);
    let query = buf_handle.as_ref(ctx).prepare_search(&config)?;
    let (_, results) = block_on(buf_handle.as_ref(ctx).search(query));
    let results = results?;
    println!("Regex /{pattern}/ matched {} ranges:", results.matches.len());

    let mut batch_edits = Vec::new();
    for (idx, m) in results.matches.iter().enumerate() {
        let matched = buf_handle
            .as_ref(ctx)
            .text_in_range(m.start..m.end)
            .as_str()
            .to_string();
        println!("  match[{idx}] {:?}..{:?}: {matched}", m.start, m.end);
        let replacement = matched.replace("TODO(", "TRACKED(");
        batch_edits.push((replacement, m.start..m.end));
    }

    let edits_vec1 = Vec1::try_from_vec(batch_edits).map_err(|_| anyhow!("expected matches"))?;
    editor.update(ctx, |ed, ctx| {
        let sel = ed.buffer_selection_model().clone();
        ed.update_content(
            |mut w, ctx| {
                w.apply_edit(
                    BufferEditAction::InsertAtCharOffsetRanges { edits: &edits_vec1 },
                    EditOrigin::UserInitiated,
                    sel,
                    ctx,
                );
            },
            ctx,
        );
        ed.add_cursor_at(CharOffset::from(50), ctx);
        ed.add_cursor_at(CharOffset::from(100), ctx);
    });

    let after_batch = buf_handle.as_ref(ctx).text().as_str().to_string();
    let active_selections = editor.as_ref(ctx).selections(ctx);
    println!(
        "After batch replace: TRACKED count = {} | active cursors = {}",
        after_batch.matches("TRACKED(").count(),
        active_selections.len()
    );
    assert_eq!(after_batch.matches("TRACKED(").count(), 3);
    assert_eq!(active_selections.len(), 3);

    let reloaded = after_batch.replace(
        "let payload = decode_body(req.body);",
        "let payload = decode_body_strict(req.body, MAX_BYTES);",
    );
    let diff = block_on(text_diff(&after_batch, &reloaded));
    let char_edits = diff.to_char_offset_edits(buf_handle.as_ref(ctx));
    println!(
        "Histogram TextDiff computed {} hunk(s): {:?}",
        char_edits.len(),
        char_edits
    );
    let diff_edits_vec1 = Vec1::try_from_vec(
        char_edits
            .into_iter()
            .map(|(range, replacement)| (replacement, range))
            .collect(),
    )
    .map_err(|_| anyhow!("expected non-empty diff"))?;

    editor.update(ctx, |ed, ctx| {
        let sel = ed.buffer_selection_model().clone();
        ed.update_content(
            |mut w, ctx| {
                w.apply_edit(
                    BufferEditAction::InsertAtCharOffsetRanges {
                        edits: &diff_edits_vec1,
                    },
                    EditOrigin::UserInitiated,
                    sel,
                    ctx,
                );
            },
            ctx,
        );
    });
    let after_diff = buf_handle.as_ref(ctx).text().as_str().to_string();
    assert_eq!(after_diff, reloaded);

    editor.update(ctx, |ed, ctx| ed.undo(ctx));
    assert_eq!(buf_handle.as_ref(ctx).text().as_str(), after_batch);
    editor.update(ctx, |ed, ctx| ed.undo(ctx));
    assert_eq!(buf_handle.as_ref(ctx).text().as_str(), initial);
    editor.update(ctx, |ed, ctx| ed.redo(ctx));
    assert_eq!(buf_handle.as_ref(ctx).text().as_str(), after_batch);
    editor.update(ctx, |ed, ctx| ed.redo(ctx));
    assert_eq!(buf_handle.as_ref(ctx).text().as_str(), reloaded);

    println!("Undo(2) -> initial -> Redo(2) -> reloaded: EXACT MATCH VERIFIED\n");
    Ok(())
}

fn feed_vim_sequences(ctx: &mut AppContext) -> (ModelHandle<VimModel>, ModelHandle<VimEventRecorder>) {
    let vim_model = ctx.add_model(|_| VimModel::new());
    let recorder = ctx.add_model(|ctx| VimEventRecorder::new(&vim_model, ctx));

    let escape = Keystroke {
        key: "escape".to_string(),
        ctrl: false,
        alt: false,
        shift: false,
        cmd: false,
        meta: false,
    };
    let ctrl_r = Keystroke {
        key: "r".to_string(),
        ctrl: true,
        alt: false,
        shift: false,
        cmd: false,
        meta: false,
    };

    let sequences: &[(&str, bool)] = &[
        ("3j", false),
        ("2w", false),
        ("ci\"", true),
        ("di(", false),
        ("dd", false),
        ("vaw", true),
        ("u", false),
    ];

    vim_model.update(ctx, |m, ctx| m.keypress(&escape, ctx));
    for (seq, exit_back_to_normal) in sequences {
        vim_model.update(ctx, |m, ctx| {
            for ch in seq.chars() {
                m.typed_character(ch, ctx);
            }
            if *exit_back_to_normal {
                m.keypress(&escape, ctx);
            }
        });
    }
    vim_model.update(ctx, |m, ctx| m.keypress(&ctrl_r, ctx));
    (vim_model, recorder)
}

fn finish_stage3_vim_and_helpers(events: &[(String, u32)], ctx: &mut AppContext) -> Result<()> {
    println!("=== Stage 3: Vim Finite-State Automaton & Structural Buffer Helpers ===");
    println!(
        "Captured {} VimEvents from sequences (Esc, 3j, 2w, ci\", di(, dd, vaw, u, Ctrl-r):",
        events.len()
    );
    assert!(events.len() >= 8, "expected VimModel to emit >= 8 events, got {}", events.len());
    for (idx, (evt, count)) in events.iter().enumerate() {
        println!("  [{idx:02}] count={count:<2} {evt}");
    }

    let rust_code = concat!(
        "fn compute_score(items: &[Item]) -> usize {\n",
        "    items.iter().map(|it| (it.weight * (it.bonus + 1))).sum()\n",
        "}\n\n",
        "fn second_paragraph() {\n",
        "    let url = \"https://warp.dev/docs/vim-mode\";\n",
        "    println!(\"{url}\");\n",
        "}\n"
    );
    let editor = DocumentEditor::from_plain(rust_code, ctx);
    let buf_handle = editor.as_ref(ctx).content().clone();
    let buf = buf_handle.as_ref(ctx);

    let open_brace_idx = rust_code.find('{').context("missing '{'")?;
    let open_brace_off = CharOffset::from(open_brace_idx + 1);
    let matching = vim_find_matching_bracket(buf, &BracketChar::try_from('{').unwrap(), open_brace_off);
    println!(
        "Bracket match for '{{' at {:?} -> {:?}",
        open_brace_off, matching
    );

    let url_line_idx = rust_code.find("https://").context("missing url")?;
    let url_off = CharOffset::from(url_line_idx + 1);
    let default_words: Vec<CharOffset> = vim_word_iterator_from_offset(
        url_off,
        buf,
        Direction::Forward,
        WordBound::Start,
        WordType::Default,
    )?
    .take(5)
    .collect();
    let big_words: Vec<CharOffset> = vim_word_iterator_from_offset(
        url_off,
        buf,
        Direction::Forward,
        WordBound::Start,
        WordType::BigWord,
    )?
    .take(3)
    .collect();
    println!("Word motion from URL ({:?}):", url_off);
    println!("  w (WordType::Default) next 5 starts: {:?}", default_words);
    println!("  W (WordType::BigWord) next 3 starts: {:?}", big_words);

    let next_para = find_next_paragraph_end(buf, CharOffset::from(1));
    let prev_para = next_para.and_then(|end| find_previous_paragraph_start(buf, end));
    println!(
        "Paragraph boundaries: next_end={:?}, prev_start_from_end={:?}\n",
        next_para, prev_para
    );
    Ok(())
}

fn run_stage4_large_rope_benchmark(ctx: &mut AppContext) -> Result<()> {
    const LINES: usize = 50_000;
    println!("=== Stage 4: {LINES}-Line SumTree Rope Benchmark ===");

    let mut payload = String::with_capacity(LINES * 72);
    for i in 0..LINES {
        if i % 5_000 == 2_500 {
            payload.push_str(&format!(
                "2026-04-01T12:00:{:02}Z ERROR shard={:02} ERR-{:04}: timeout waiting for peer\n",
                i % 60,
                i % 16,
                1000 + (i / 5_000)
            ));
        } else {
            payload.push_str(&format!(
                "2026-04-01T12:00:{:02}Z INFO  shard={:02} processed batch #{i:06} ok\n",
                i % 60,
                i % 16
            ));
        }
    }
    let payload_bytes = payload.len();

    let t0 = Instant::now();
    let editor = DocumentEditor::from_plain(&payload, ctx);
    let build_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let buf_handle = editor.as_ref(ctx).content().clone();

    let mid_off = CharOffset::from(buf_handle.as_ref(ctx).max_charoffset().as_usize() / 2);
    let t1 = Instant::now();
    let mid_edit = Vec1::new((
        "\n2026-04-01T12:30:00Z ERROR shard=99 ERR-9999: timeout injected at midpoint\n".to_string(),
        mid_off..mid_off,
    ));
    editor.update(ctx, |ed, ctx| {
        let sel = ed.buffer_selection_model().clone();
        ed.update_content(
            |mut w, ctx| {
                w.apply_edit(
                    BufferEditAction::InsertAtCharOffsetRanges { edits: &mid_edit },
                    EditOrigin::UserInitiated,
                    sel,
                    ctx,
                );
            },
            ctx,
        );
    });
    let insert_ms = t1.elapsed().as_secs_f64() * 1000.0;

    let t2 = Instant::now();
    let config = SearchConfig::regex(r"ERR-\d{4}: timeout");
    let query = buf_handle.as_ref(ctx).prepare_search(&config)?;
    let (_, results) = block_on(buf_handle.as_ref(ctx).search(query));
    let results = results?;
    let search_ms = t2.elapsed().as_secs_f64() * 1000.0;

    println!(
        "Input size       : {:.2} MB ({LINES} lines)",
        payload_bytes as f64 / (1024.0 * 1024.0)
    );
    println!("Rope build       : {build_ms:.2} ms");
    println!("Mid-file insert  : {insert_ms:.2} ms (at {:?})", mid_off);
    println!(
        "Lazy-DFA search  : {search_ms:.2} ms ({} matches; expected 11)",
        results.matches.len()
    );
    assert_eq!(results.matches.len(), 11);
    Ok(())
}

fn run_file_search(
    pattern: String,
    file: PathBuf,
    regex: bool,
    ignore_case: bool,
    ctx: &mut AppContext,
) -> Result<()> {
    let raw = std::fs::read_to_string(&file)
        .with_context(|| format!("failed to read {}", file.display()))?;
    let editor = DocumentEditor::from_plain(&raw, ctx);
    let buf_handle = editor.as_ref(ctx).content().clone();
    let buf = buf_handle.as_ref(ctx);

    let cfg = if regex {
        SearchConfig::regex(&pattern)
    } else {
        SearchConfig::new(&pattern)
    }
    .with_case_sensitive(!ignore_case);

    let t0 = Instant::now();
    let query = buf.prepare_search(&cfg)?;
    let (_, res) = block_on(buf.search(query));
    let res = res?;
    let ms = t0.elapsed().as_secs_f64() * 1000.0;

    println!(
        "File: {} ({} bytes) | matches: {} | elapsed: {ms:.2} ms",
        file.display(),
        raw.len(),
        res.matches.len()
    );
    for (idx, m) in res.matches.iter().enumerate().take(30) {
        let snippet = buf
            .text_in_range(m.start..m.end)
            .as_str()
            .replace('\n', "\\n");
        println!("  [{idx:02}] {:?}..{:?}: {snippet}", m.start, m.end);
    }
    Ok(())
}

fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    for flag in warp_features::RELEASE_FLAGS {
        flag.set_enabled(true);
    }
    warp_features::mark_initialized();
    let cli = Cli::parse();
    let cmd = cli.command.unwrap_or(Commands::Demo);

    let builder = AppBuilder::new_windowless(AppCallbacks::default(), Box::new(EmptyAssets), None);
    let outcome: std::sync::Arc<std::sync::Mutex<Option<Result<()>>>> =
        std::sync::Arc::new(std::sync::Mutex::new(None));
    let outcome_inner = outcome.clone();

    let _ = builder.run(move |ctx| {
        match cmd {
            Commands::Demo => {
                if let Err(err) = (|| -> Result<()> {
                    inspect_markdown_buffer(sample_markdown(), "built-in architecture spec", ctx)?;
                    run_stage2_search_multicursor_diff_undo(ctx)?;
                    Ok(())
                })() {
                    *outcome_inner.lock().unwrap() = Some(Err(err));
                    ctx.terminate_app(TerminationMode::ForceTerminate, None);
                    return;
                }
                let (vim_model, recorder) = feed_vim_sequences(ctx);
                let keep_recorder_alive = recorder.clone();
                let keep_vim_alive = vim_model.clone();
                let outcome_async = outcome_inner.clone();
                recorder.update(ctx, move |_, ctx| {
                    ctx.spawn(
                        async move {
                            warpui::r#async::Timer::after(std::time::Duration::from_millis(10)).await;
                            (keep_vim_alive, keep_recorder_alive)
                        },
                        move |rec, _handles, ctx| {
                            let events = rec.events.clone();
                            let res = (|| -> Result<()> {
                                finish_stage3_vim_and_helpers(&events, ctx)?;
                                run_stage4_large_rope_benchmark(ctx)?;
                                Ok(())
                            })();
                            *outcome_async.lock().unwrap() = Some(res);
                            ctx.terminate_app(TerminationMode::ForceTerminate, None);
                        },
                    );
                });
            }
            Commands::Outline { file } => {
                let res = std::fs::read_to_string(&file)
                    .with_context(|| format!("failed to read {}", file.display()))
                    .and_then(|md| inspect_markdown_buffer(&md, &file.display().to_string(), ctx));
                *outcome_inner.lock().unwrap() = Some(res);
                ctx.terminate_app(TerminationMode::ForceTerminate, None);
            }
            Commands::Search {
                pattern,
                file,
                regex,
                ignore_case,
            } => {
                let res = run_file_search(pattern, file, regex, ignore_case, ctx);
                *outcome_inner.lock().unwrap() = Some(res);
                ctx.terminate_app(TerminationMode::ForceTerminate, None);
            }
        }
    });

    if let Some(res) = outcome.lock().unwrap().take() {
        res?;
    }
    Ok(())
}
