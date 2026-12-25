//! Block-Oriented VT100 Emulator, Real Unix PTY Runner with Live Secret Redaction,
//! and Semantic CLI Completion Engine powered by WarpTerminal
//! (warp_terminal + secret_redaction + warp_completer).

use std::collections::{HashMap, HashSet};
use std::io::{self, Read};
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result};
use async_trait::async_trait;
use clap::{Parser, Subcommand};
use regex::Regex;
use regex_dfas::RegexDFAs;
use secret_redaction::{
    SecretLevel, find_secrets_in_text_with_levels, redact_secrets,
    set_user_and_enterprise_secret_regexes,
};
use smol_str::SmolStr;
use typed_path::{TypedPath, TypedPathBuf};
use warp_completer::completer::{EngineDirEntry, EngineFileType};
use warp_completer::completer::{
    CompleterOptions, CompletionContext, GeneratorContext, PathCompletionContext, PathSeparators,
    suggestions,
};
use warp_completer::signatures::CommandRegistry;
use warp_terminal::SizeInfo;
use warp_terminal::event::Event as TerminalEvent;
use warp_terminal::event_listener::ChannelEventListener;
use warp_terminal::model::ansi;
use warp_terminal::model::blockgrid::BlockGrid;
use warp_terminal::model::grid::grid_handler::PerformResetGridChecks;
use warp_terminal::model::secrets::ObfuscateSecrets;
use warp_util::path::ShellFamily;

#[derive(Parser)]
#[command(
    name = "block_terminal_runner",
    about = "Non-trivial WarpTerminal runner: VT100 BlockGrid emulation, real Unix PTY execution with live Secret Redaction, and semantic CLI completion"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Run all 3 stages end-to-end (default).
    Demo,
    /// Execute a shell command inside a real Unix PTY and capture it into a BlockGrid.
    Exec {
        /// Shell command string passed to /bin/sh -c.
        command: String,
        /// Terminal width in columns.
        #[arg(long, default_value_t = 100)]
        cols: usize,
        /// Terminal height in rows.
        #[arg(long, default_value_t = 30)]
        rows: usize,
        /// Enable secret detection & masking on the captured BlockGrid.
        #[arg(long, default_value_t = true)]
        redact: bool,
    },
    /// Query Warp's semantic CLI completion engine for a partial command line.
    Complete {
        /// Partial command line, e.g. "git che" or "docker run --".
        line: String,
    },
}

fn new_block_grid(rows: usize, cols: usize, obfuscate: ObfuscateSecrets) -> BlockGrid {
    let (wakeup_tx, _wakeup_rx) = async_channel::unbounded::<()>();
    let (ev_tx, _ev_rx) = async_channel::unbounded::<TerminalEvent>();
    let (pty_tx, _pty_rx) = async_broadcast::broadcast::<Arc<Vec<u8>>>(16);
    let listener = ChannelEventListener::new(wakeup_tx, ev_tx, pty_tx);
    let mut grid = BlockGrid::new(
        SizeInfo::new_without_font_metrics(rows, cols),
        10_000,
        listener,
        obfuscate,
        PerformResetGridChecks::default(),
    );
    grid.start();
    grid
}

fn install_demo_secret_rules() {
    let user_rules = vec![
        Regex::new(r"AKIA[0-9A-Z]{16}").unwrap(),
        Regex::new(r"sk-[A-Za-z0-9]{20,}").unwrap(),
        Regex::new(r"Bearer\s+[A-Za-z0-9._-]{16,}").unwrap(),
    ];
    let enterprise_rules = vec![Regex::new(r"ENT_TOKEN_[A-Z0-9]{12}").unwrap()];
    set_user_and_enterprise_secret_regexes(&user_rules, &enterprise_rules);
}

fn run_stage1_vt100_blockgrid() -> Result<()> {
    println!("=== Stage 1: VT100 / TrueColor / Line-Rewrite / OSC-8 / CJK BlockGrid Emulation ===");
    let mut grid = new_block_grid(24, 100, ObfuscateSecrets::No);
    let mut parser = ansi::Processor::new();

    let stream = concat!(
        "\x1b[1;38;2;99;179;237m[BUILD]\x1b[0m Compiling warp-lib workspace (macOS arm64)...\r\n",
        "Progress: [####      ] 40%",
        "\r\x1b[2KProgress: [########  ] 80%",
        "\r\x1b[2KProgress: [##########] 100% \x1b[38;2;72;187;120mDONE\x1b[0m\r\n",
        "Docs: \x1b]8;;https://github.com/warpdotdev/warp\x1b\\Warp Open Source\x1b]8;;\x1b\\ | ",
        "中文宽字符测试: 成功\r\n",
        "WARN  latency=142ms endpoint=/v1/chat/completions status=200\r\n",
        "ERROR latency=981ms endpoint=/v1/embeddings status=504 code=ERR-5040\r\n",
        "INFO  retry succeeded endpoint=/v1/embeddings status=200\r\n",
    );
    parser.parse_bytes(&mut grid, stream.as_bytes(), &mut io::sink());
    grid.finish();

    let plain = grid.contents_to_string_with_secrets_unobfuscated(false, None);
    println!("Emulated BlockGrid ({} rows, 100 cols):", grid.len());
    for (idx, line) in plain.lines().enumerate() {
        println!("  row[{idx}] {line}");
    }
    assert!(!plain.contains("40%"), "carriage-return overwrite should have replaced 40%");
    assert!(plain.contains("100% DONE"));

    let dfas = RegexDFAs::new(r"endpoint=/[a-z0-9/_-]+").expect("valid DFA regex");
    let matches: Vec<_> = grid.find(&dfas).collect();
    println!("Cell-grid RegexDFAs search matched {} span(s):", matches.len());
    for (idx, m) in matches.iter().enumerate() {
        println!("  match[{idx}] {:?} ..= {:?}", m.start(), m.end());
    }
    assert_eq!(matches.len(), 3);

    grid.resize(SizeInfo::new_without_font_metrics(24, 48));
    let after_resize_rows = grid.len();
    println!("After resize(100 -> 48 cols): {} rows", after_resize_rows);

    let split_row = NonZeroUsize::new(3).unwrap();
    let (top, bottom) = grid.split(split_row);
    let bottom_rows = bottom.as_ref().map(|b| b.len()).unwrap_or(0);
    println!(
        "After split(row=3): top={} rows, bottom={} rows\n",
        top.len(),
        bottom_rows
    );
    Ok(())
}

#[cfg(unix)]
fn run_in_unix_pty(
    shell_command: &str,
    rows: usize,
    cols: usize,
    redact: bool,
) -> Result<BlockGrid> {
    use std::fs::File;
    use std::os::fd::{FromRawFd, IntoRawFd};
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};

    use nix::pty::openpty;
    use nix::unistd::dup;

    let pty = openpty(None, None).context("nix::pty::openpty failed")?;
    let master_fd = pty.master;
    let slave_fd = pty.slave;

    let slave_out = dup(slave_fd).context("dup slave stdout failed")?;
    let slave_err = dup(slave_fd).context("dup slave stderr failed")?;

    let mut child = unsafe {
        let mut cmd = Command::new("/bin/sh");
        cmd.arg("-c")
            .arg(shell_command)
            .env("TERM", "xterm-256color")
            .stdin(Stdio::from_raw_fd(slave_fd))
            .stdout(Stdio::from_raw_fd(slave_out))
            .stderr(Stdio::from_raw_fd(slave_err));
        cmd.pre_exec(|| {
            let _ = nix::unistd::setsid();
            Ok(())
        });
        cmd.spawn().context("failed to spawn /bin/sh inside PTY")?
    };

    let mut master_file = unsafe { File::from_raw_fd(master_fd.into_raw_fd()) };
    let obfuscate = if redact {
        ObfuscateSecrets::Yes
    } else {
        ObfuscateSecrets::No
    };
    let mut grid = new_block_grid(rows, cols, obfuscate);
    let mut parser = ansi::Processor::new();

    let mut buf = [0u8; 4096];
    loop {
        match master_file.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                parser.parse_bytes(&mut grid, &buf[..n], &mut io::sink());
            }
            Err(e) if e.raw_os_error() == Some(libc_eio()) => break,
            Err(e) => return Err(e).context("reading PTY master failed"),
        }
    }

    let _status = child.wait().context("waiting for PTY child failed")?;
    if redact {
        grid.scan_full_grid_for_secrets();
    }
    grid.finish();
    Ok(grid)
}

#[cfg(unix)]
fn libc_eio() -> i32 {
    nix::errno::Errno::EIO as i32
}

fn run_stage2_pty_and_secret_redaction() -> Result<()> {
    println!("=== Stage 2: Real Unix PTY Execution + Live Secret Redaction ===");
    install_demo_secret_rules();

    let fake_api_key = ["sk-", "demo1234567890", "abcdefghij"].concat();
    let fake_bearer = ["Bearer ", "demo_header_payload_", "sig0123456789"].concat();
    let pty_script = format!(
        "printf '\\033[1;36m==> Deploying service from real PTY (tty=%s)\\033[0m\\n' \"$(tty)\"; \
printf 'AWS_ACCESS_KEY_ID=AKIAIOSFODNN7EXAMPLE\\n'; \
printf 'DEEPSEEK_API_KEY={fake_api_key}\\n'; \
printf 'Authorization: {fake_bearer}\\n'; \
printf 'CORP_INTERNAL=ENT_TOKEN_A1B2C3D4E5F6\\n'; \
printf 'Status: healthy (non-secret line)\\n'"
    );

    let grid = run_in_unix_pty(&pty_script, 24, 100, true)?;
    let redacted = grid.contents_to_string_force_secrets_obfuscated(false, None);
    let raw = grid.contents_to_string_with_secrets_unobfuscated(false, None);

    println!("Secrets detected & obfuscated in BlockGrid: {}", grid.num_secrets_obfuscated());
    println!("--- Redacted Grid View (safe for UI / logs / sharing) ---");
    for line in redacted.lines() {
        println!("  {line}");
    }
    println!("--- Unobfuscated Grid View (privileged inspection) ---");
    for line in raw.lines() {
        println!("  {line}");
    }

    assert!(grid.num_secrets_obfuscated() >= 4);
    assert!(!redacted.contains("AKIAIOSFODNN7EXAMPLE"));
    assert!(!redacted.contains(&fake_api_key));
    assert!(!redacted.contains("ENT_TOKEN_A1B2C3D4E5F6"));
    assert!(raw.contains("AKIAIOSFODNN7EXAMPLE"));

    let mut log_line = "token=ENT_TOKEN_ZZ9988776655 key=sk-user9876543210abcdefgh".to_string();
    let matches = find_secrets_in_text_with_levels(&log_line);
    println!("Standalone secret levels detected ({}):", matches.len());
    for (range, level) in &matches {
        let tag = match level {
            SecretLevel::Enterprise => "Enterprise",
            SecretLevel::User => "User",
        };
        println!("  {:?} [{tag}]", range);
    }
    redact_secrets(&mut log_line);
    println!("Redacted string: {log_line}\n");
    Ok(())
}

/// Real filesystem + alias + env CompletionContext driving warp_completer.
struct LocalCompletionContext {
    registry: Arc<CommandRegistry>,
    pwd: TypedPathBuf,
    home: Option<String>,
    aliases: HashMap<String, String>,
    env_vars: HashSet<SmolStr>,
    top_level: Vec<String>,
}

impl LocalCompletionContext {
    fn new(pwd: PathBuf) -> Self {
        let mut aliases = HashMap::new();
        aliases.insert("gs".to_string(), "git status".to_string());
        aliases.insert("gco".to_string(), "git checkout".to_string());
        aliases.insert("dc".to_string(), "docker compose".to_string());

        let env_vars: HashSet<SmolStr> = ["HOME", "PATH", "RUST_LOG", "WARP_LOCAL_MODEL"]
            .into_iter()
            .map(SmolStr::new)
            .collect();

        let top_level = vec![
            "git".into(),
            "docker".into(),
            "cargo".into(),
            "kubectl".into(),
            "cat".into(),
            "ls".into(),
            "rg".into(),
        ];

        Self {
            registry: CommandRegistry::global_instance(),
            pwd: TypedPathBuf::from(pwd.to_string_lossy().as_bytes()),
            home: std::env::var("HOME").ok(),
            aliases,
            env_vars,
            top_level,
        }
    }
}

#[async_trait]
impl PathCompletionContext for LocalCompletionContext {
    async fn list_directory_entries(&self, directory: TypedPathBuf) -> Arc<Vec<EngineDirEntry>> {
        let dir_str = String::from_utf8_lossy(directory.as_bytes()).into_owned();
        let mut entries = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&dir_str) {
            for entry in rd.flatten() {
                let file_name = entry.file_name().to_string_lossy().into_owned();
                let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
                entries.push(EngineDirEntry {
                    file_name,
                    file_type: if is_dir {
                        EngineFileType::Directory
                    } else {
                        EngineFileType::File
                    },
                });
            }
        }
        entries.sort_by(|a, b| a.file_name.cmp(&b.file_name));
        Arc::new(entries)
    }

    fn home_directory(&self) -> Option<&str> {
        self.home.as_deref()
    }

    fn shell_family(&self) -> ShellFamily {
        ShellFamily::Posix
    }

    fn pwd(&self) -> TypedPath<'_> {
        self.pwd.to_path()
    }

    fn path_separators(&self) -> PathSeparators {
        PathSeparators::for_unix()
    }
}

impl CompletionContext for LocalCompletionContext {
    fn path_completion_context(&self) -> Option<&dyn PathCompletionContext> {
        Some(self)
    }

    fn generator_context(&self) -> Option<&dyn GeneratorContext> {
        None
    }

    fn top_level_commands(&self) -> Box<dyn Iterator<Item = &str> + '_> {
        Box::new(self.top_level.iter().map(String::as_str))
    }

    fn command_registry(&self) -> &CommandRegistry {
        &self.registry
    }

    fn environment_variable_names(&self) -> Option<&HashSet<SmolStr>> {
        Some(&self.env_vars)
    }

    fn alias_command(&self, alias: &str) -> Option<&str> {
        self.aliases.get(alias).map(String::as_str)
    }

    fn aliases(&self) -> Box<dyn Iterator<Item = (&str, &str)> + '_> {
        Box::new(self.aliases.iter().map(|(k, v)| (k.as_str(), v.as_str())))
    }

    fn shell_family(&self) -> Option<ShellFamily> {
        Some(ShellFamily::Posix)
    }
}

async fn query_completions(line: &str, ctx: &LocalCompletionContext, limit: usize) {
    let res = suggestions(line, line.len(), None, CompleterOptions::default(), ctx).await;
    match res {
        Some(results) => {
            println!(
                "Query {:?} -> {} suggestion(s) (replace span {:?}):",
                line,
                results.suggestions.len(),
                results.replacement_span
            );
            for item in results.suggestions.iter().take(limit) {
                let desc = item
                    .suggestion
                    .description
                    .as_deref()
                    .unwrap_or("")
                    .lines()
                    .next()
                    .unwrap_or("");
                println!(
                    "  - {:<24} [{:?}] {}",
                    item.suggestion.display, item.suggestion.suggestion_type, desc
                );
            }
        }
        None => println!("Query {:?} -> no suggestions", line),
    }
}

async fn run_stage3_completer() -> Result<()> {
    println!("=== Stage 3: Semantic CLI Completion Engine (warp_completer) ===");
    let pwd = std::env::current_dir()?;
    let ctx = LocalCompletionContext::new(pwd);

    for probe in ["git che", "docker run --", "cargo bu", "gs --", "cat ./"] {
        query_completions(probe, &ctx, 6).await;
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    for flag in warp_features::RELEASE_FLAGS {
        flag.set_enabled(true);
    }
    warp_features::mark_initialized();
    let cli = Cli::parse();

    match cli.command.unwrap_or(Commands::Demo) {
        Commands::Demo => {
            run_stage1_vt100_blockgrid()?;
            run_stage2_pty_and_secret_redaction()?;
            run_stage3_completer().await?;
        }
        Commands::Exec {
            command,
            cols,
            rows,
            redact,
        } => {
            if redact {
                install_demo_secret_rules();
            }
            let grid = run_in_unix_pty(&command, rows, cols, redact)?;
            println!(
                "Captured BlockGrid: {} rows x {} cols | secrets_obfuscated={}",
                grid.len(),
                cols,
                grid.num_secrets_obfuscated()
            );
            let out = if redact {
                grid.contents_to_string_force_secrets_obfuscated(false, None)
            } else {
                grid.contents_to_string_with_secrets_unobfuscated(false, None)
            };
            println!("{out}");
        }
        Commands::Complete { line } => {
            let ctx = LocalCompletionContext::new(std::env::current_dir()?);
            query_completions(&line, &ctx, 15).await;
        }
    }

    Ok(())
}
