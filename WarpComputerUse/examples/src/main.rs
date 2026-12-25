//! Non-trivial runnable showcase for computer_use and computer_use_mcp.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand, ValueEnum};
use computer_use::{
    Action, Options, ScreenshotParams, ScreenshotRegion, Target, TargetedAction, Vector2I,
    WindowInfo,
};
use computer_use_mcp::{ComputerUseMcpConfig, ImageConstraints, KeyDialect, RecordingDestination};
use serde::{Deserialize, Serialize};

#[derive(Parser)]
#[command(
    name = "computer_use_studio",
    about = "Desktop inspection, screenshot coordinate verifier, workflow runner, and stdio MCP server"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Inspect platform capabilities, enumerate windows, and verify AI vision scaling factors.
    Inspect {
        #[arg(long)]
        json: bool,
        #[arg(long)]
        app: Option<String>,
    },
    /// Capture a full-screen or background window PNG and verify coordinate mapping geometry.
    Capture {
        output: PathBuf,
        #[arg(long)]
        app: Option<String>,
        #[arg(long)]
        pid: Option<i32>,
        #[arg(long)]
        window_id: Option<u32>,
        #[arg(long, value_parser = parse_region)]
        region: Option<ScreenshotRegion>,
        #[arg(long, default_value = "anthropic")]
        preset: ConstraintPreset,
    },
    /// Run a declarative JSON workflow of TargetedActions (dry-run by default unless --live).
    RunScript {
        script: PathBuf,
        #[arg(long)]
        live: bool,
    },
    /// Start a production stdio MCP server (warp-computer-use) for Claude/Codex/Cursor.
    McpStdio {
        #[arg(long, default_value = "anthropic")]
        preset: ConstraintPreset,
        #[arg(long, default_value_t = 250)]
        settle_ms: u64,
        #[arg(long)]
        record_dir: Option<PathBuf>,
    },
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum ConstraintPreset {
    Anthropic,
    Openai,
}

impl ConstraintPreset {
    fn image_constraints(self) -> ImageConstraints {
        match self {
            Self::Anthropic => ImageConstraints::ANTHROPIC,
            Self::Openai => ImageConstraints::OPENAI,
        }
    }

    fn key_dialect(self) -> KeyDialect {
        match self {
            Self::Anthropic => KeyDialect::Anthropic,
            Self::Openai => KeyDialect::OpenAi,
        }
    }
}

#[derive(Serialize)]
struct InspectReport {
    platform: String,
    supported: bool,
    background_per_window_supported: bool,
    window_count: usize,
    apps: BTreeMap<String, Vec<WindowInfo>>,
    scaling_matrix: Vec<ScalingCase>,
}

#[derive(Serialize)]
struct ScalingCase {
    display: &'static str,
    native_width: u32,
    native_height: u32,
    anthropic_scale: f64,
    anthropic_dims: (u32, u32),
    openai_scale: f64,
    openai_dims: (u32, u32),
}

#[derive(Debug, Deserialize)]
struct WorkflowScript {
    name: String,
    #[serde(default = "default_owner")]
    owner: String,
    #[serde(default)]
    background_enabled: bool,
    capture_after: Option<CaptureAfter>,
    actions: Vec<TargetedAction>,
}

#[derive(Debug, Deserialize)]
struct CaptureAfter {
    output_path: PathBuf,
    max_long_edge_px: Option<usize>,
    max_total_px: Option<usize>,
}

fn default_owner() -> String {
    "computer-use-studio".to_string()
}

fn parse_region(raw: &str) -> std::result::Result<ScreenshotRegion, String> {
    let parts: Vec<i32> = raw
        .split(',')
        .map(|p| {
            p.trim()
                .parse::<i32>()
                .map_err(|_| format!("invalid integer '{p}'"))
        })
        .collect::<std::result::Result<_, _>>()?;
    if parts.len() != 4 {
        return Err("region must be formatted as x1,y1,x2,y2".to_string());
    }
    if parts[2] <= parts[0] || parts[3] <= parts[1] {
        return Err("region requires x2 > x1 and y2 > y1".to_string());
    }
    Ok(ScreenshotRegion {
        top_left: Vector2I::new(parts[0], parts[1]),
        bottom_right: Vector2I::new(parts[2], parts[3]),
    })
}

fn build_scaling_matrix() -> Vec<ScalingCase> {
    let displays = [
        ("1080p", 1920, 1080),
        ("MacBook Pro 14 Retina (2x)", 3024, 1964),
        ("4K UHD", 3840, 2160),
        ("5K Studio Display", 5120, 2880),
    ];
    displays
        .into_iter()
        .map(|(label, w, h)| {
            let a = ImageConstraints::ANTHROPIC;
            let o = ImageConstraints::OPENAI;
            let a_scale = computer_use::screenshot_scale_factor(
                w,
                h,
                Some(a.max_long_edge_px as usize),
                Some(a.max_total_px as usize),
            );
            let o_scale = computer_use::screenshot_scale_factor(
                w,
                h,
                Some(o.max_long_edge_px as usize),
                Some(o.max_total_px as usize),
            );
            ScalingCase {
                display: label,
                native_width: w,
                native_height: h,
                anthropic_scale: a_scale,
                anthropic_dims: (
                    (f64::from(w) * a_scale).round() as u32,
                    (f64::from(h) * a_scale).round() as u32,
                ),
                openai_scale: o_scale,
                openai_dims: (
                    (f64::from(w) * o_scale).round() as u32,
                    (f64::from(h) * o_scale).round() as u32,
                ),
            }
        })
        .collect()
}

fn run_inspect(json: bool, app_filter: Option<&str>) -> Result<()> {
    let actor = computer_use::create_actor();
    let platform = format!("{:?}", actor.platform());
    let supported = computer_use::is_supported_on_current_platform();
    let background = computer_use::background_supported();

    let mut windows = computer_use::enumerate_windows();
    if let Some(needle) = app_filter {
        let needle_lower = needle.to_ascii_lowercase();
        windows.retain(|w| w.app_name.to_ascii_lowercase().contains(&needle_lower));
    }

    let mut apps: BTreeMap<String, Vec<WindowInfo>> = BTreeMap::new();
    for win in &windows {
        apps.entry(win.app_name.clone()).or_default().push(win.clone());
    }

    let report = InspectReport {
        platform,
        supported,
        background_per_window_supported: background,
        window_count: windows.len(),
        apps,
        scaling_matrix: build_scaling_matrix(),
    };

    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(());
    }

    println!("=== WarpComputerUse Platform Capabilities ===");
    println!("Platform                    : {}", report.platform);
    println!("Computer Use Supported      : {}", report.supported);
    println!("Background Per-Window Mode  : {}", report.background_per_window_supported);
    println!("Visible Application Windows : {}", report.window_count);

    println!("\n=== AI Vision Coordinate Scaling Matrix ===");
    println!("{:<28} {:>11}   {:<20}   {:<20}", "Display", "Native", "Anthropic (1568/1.15M)", "OpenAI (1600/10.24M)");
    for row in &report.scaling_matrix {
        println!(
            "{:<28} {:>4}x{:<6}   {:.4} ({:>4}x{:<4})     {:.4} ({:>4}x{:<4})",
            row.display, row.native_width, row.native_height,
            row.anthropic_scale, row.anthropic_dims.0, row.anthropic_dims.1,
            row.openai_scale, row.openai_dims.0, row.openai_dims.1,
        );
    }

    println!("\n=== Enumerated Windows (grouped by app) ===");
    for (app_name, wins) in &report.apps {
        println!("  [{app_name}] ({} window(s))", wins.len());
        for w in wins.iter().take(4) {
            let title = if w.title.is_empty() { "<untitled>" } else { &w.title };
            println!("    window_id={:<8} pid={:<7} layer={:<3} title={title}", w.window_id, w.pid, w.layer);
        }
        if wins.len() > 4 {
            println!("    ... (+{} more)", wins.len() - 4);
        }
    }
    Ok(())
}

async fn run_capture(
    output: PathBuf,
    app: Option<String>,
    pid: Option<i32>,
    window_id: Option<u32>,
    region: Option<ScreenshotRegion>,
    preset: ConstraintPreset,
) -> Result<()> {
    let target = if let Some(app_name) = app {
        let needle = app_name.to_ascii_lowercase();
        let win = computer_use::enumerate_windows()
            .into_iter()
            .find(|w| w.app_name.to_ascii_lowercase().contains(&needle) && w.layer == 0)
            .with_context(|| format!("No visible layer-0 window matched app '{app_name}'"))?;
        println!("Resolved background target: app='{}' pid={} window_id={} title='{}'", win.app_name, win.pid, win.window_id, win.title);
        Target::Window { window_id: win.window_id, pid: win.pid }
    } else {
        match (pid, window_id) {
            (Some(pid), Some(window_id)) => Target::Window { window_id, pid },
            (None, None) => Target::Screen,
            _ => bail!("Provide both --pid and --window-id together, or use --app <name>."),
        }
    };

    let constraints = preset.image_constraints();
    let background_enabled = matches!(target, Target::Window { .. });
    let mut actor = computer_use::create_actor();
    actor.set_background_session_owner(Some("computer-use-studio-capture".to_string()));

    let actions = [TargetedAction { action: Action::Wait(Duration::ZERO), target }];
    let options = Options {
        screenshot_params: Some(ScreenshotParams {
            max_long_edge_px: Some(constraints.max_long_edge_px as usize),
            max_total_px: Some(constraints.max_total_px as usize),
            region,
            target,
        }),
        background_enabled,
        pointer_sink: None,
    };

    let result = actor.perform_actions(&actions, options).await.map_err(|e| anyhow::anyhow!(e))?;
    computer_use::end_background_session("computer-use-studio-capture");

    let shot = result.screenshot.context("Actor succeeded but returned no screenshot")?;
    tokio::fs::write(&output, &shot.data).await.with_context(|| format!("Failed to write screenshot to {}", output.display()))?;

    let scale = computer_use::screenshot_scale_factor(
        shot.original_width as u32,
        shot.original_height as u32,
        Some(constraints.max_long_edge_px as usize),
        Some(constraints.max_total_px as usize),
    );
    println!("Saved screenshot : {}", output.display());
    println!("Bytes            : {} ({})", shot.data.len(), shot.mime_type);
    println!("Original capture : {}x{} px", shot.original_width, shot.original_height);
    println!("Model image      : {}x{} px (scale = {:.4})", shot.width, shot.height, scale);

    println!("\nCoordinate round-trip verification (Model px -> Native px -> Model px):");
    for (label, mx, my) in [
        ("Top-left", 0, 0),
        ("Center", (shot.width / 2) as i32, (shot.height / 2) as i32),
        ("Bottom-right", shot.width.saturating_sub(1) as i32, shot.height.saturating_sub(1) as i32),
    ] {
        let nx = ((f64::from(mx) / scale) as i32).min(shot.original_width.saturating_sub(1) as i32);
        let ny = ((f64::from(my) / scale) as i32).min(shot.original_height.saturating_sub(1) as i32);
        let rx = (f64::from(nx) * scale).round() as i32;
        let ry = (f64::from(ny) * scale).round() as i32;
        println!("  {label:<12}: model=({mx:>4}, {my:>4}) -> native=({nx:>4}, {ny:>4}) -> back=({rx:>4}, {ry:>4})");
    }
    Ok(())
}

async fn run_script(script_path: PathBuf, live: bool) -> Result<()> {
    let raw = tokio::fs::read_to_string(&script_path).await.with_context(|| format!("Failed to read workflow script {}", script_path.display()))?;
    let wf: WorkflowScript = serde_json::from_str(&raw).with_context(|| format!("Failed to parse workflow JSON {}", script_path.display()))?;

    println!("=== Workflow: {} ===", wf.name);
    println!("Owner              : {}", wf.owner);
    println!("Background mode    : {}", wf.background_enabled);
    println!("Actions            : {}", wf.actions.len());
    println!("Execution mode     : {}", if live { "LIVE" } else { "DRY-RUN (pass --live to execute)" });
    for (idx, step) in wf.actions.iter().enumerate() {
        println!("  [{:02}] target={:?} action={:?}", idx + 1, step.target, step.action);
    }
    if !live {
        println!("\nValidation passed. No OS input was injected.");
        return Ok(());
    }

    let mut actor = computer_use::create_actor();
    actor.set_background_session_owner(Some(wf.owner.clone()));
    let screenshot_params = wf.capture_after.as_ref().map(|cap| ScreenshotParams {
        max_long_edge_px: cap.max_long_edge_px,
        max_total_px: cap.max_total_px,
        region: None,
        target: wf.actions.last().map(|a| a.target).unwrap_or(Target::Screen),
    });
    let result = actor.perform_actions(&wf.actions, Options {
        screenshot_params,
        background_enabled: wf.background_enabled,
        pointer_sink: None,
    }).await;
    computer_use::end_background_session(&wf.owner);

    let result = result.map_err(|e| anyhow::anyhow!(e))?;
    if let (Some(cap), Some(shot)) = (wf.capture_after, result.screenshot) {
        tokio::fs::write(&cap.output_path, &shot.data).await?;
        println!("Executed {} actions and saved {}x{} screenshot to {}", wf.actions.len(), shot.width, shot.height, cap.output_path.display());
    } else {
        println!("Executed {} actions successfully.", wf.actions.len());
    }
    Ok(())
}

fn run_mcp_stdio(preset: ConstraintPreset, settle_ms: u64, record_dir: Option<PathBuf>) -> Result<()> {
    let config = ComputerUseMcpConfig {
        image_constraints: preset.image_constraints(),
        key_dialect: preset.key_dialect(),
        settle_delay: Duration::from_millis(settle_ms),
        recording: record_dir.map(RecordingDestination::Directory),
        recording_end_card: false,
        narration_enabled: false,
        screenshots: None,
    };
    eprintln!("Starting '{}' stdio MCP server (dialect={:?}, settle={}ms)...", computer_use_mcp::SERVER_NAME, config.key_dialect, settle_ms);
    computer_use_mcp::run_stdio(config)
}

fn main() -> ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    let cli = Cli::parse();
    let res = match cli.command {
        Command::Inspect { json, app } => run_inspect(json, app.as_deref()),
        Command::Capture { output, app, pid, window_id, region, preset } => tokio::runtime::Runtime::new().map_err(anyhow::Error::from).and_then(|rt| rt.block_on(run_capture(output, app, pid, window_id, region, preset))),
        Command::RunScript { script, live } => tokio::runtime::Runtime::new().map_err(anyhow::Error::from).and_then(|rt| rt.block_on(run_script(script, live))),
        Command::McpStdio { preset, settle_ms, record_dir } => run_mcp_stdio(preset, settle_ms, record_dir),
    };
    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Error: {err:#}");
            ExitCode::FAILURE
        }
    }
}
