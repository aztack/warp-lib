//! Native Metal GPU multi-pane Developer Workbench built on warpui (MIT).

mod model;
mod root_view;

use std::borrow::Cow;

use anyhow::{Result, anyhow};
use pathfinder_geometry::vector::vec2f;
use warpui::platform::{AppBuilder, AppCallbacks, TerminationMode, WindowBounds};
use warpui::{AddWindowOptions, AssetProvider};

use crate::model::{ActiveTab, TaskFilter, WorkbenchEvent, WorkbenchModel};

struct EmptyAssets;

impl AssetProvider for EmptyAssets {
    fn get(&self, path: &str) -> Result<Cow<'_, [u8]>> {
        Err(anyhow!("no embedded asset at {path}"))
    }
}

fn run_windowless_smoke() {
    let builder = AppBuilder::new_windowless(AppCallbacks::default(), Box::new(EmptyAssets), None);
    let _ = builder.run(|ctx| {
        root_view::init_keybindings(ctx);
        let model = ctx.add_model(|_| WorkbenchModel::new());

        model.update(ctx, |m, ctx| {
            m.add_task(ctx);
            m.set_filter(TaskFilter::Open, ctx);
            m.move_selection(1, ctx);
            m.toggle_selected_task(ctx);
            m.set_tab(ActiveTab::JobRunner, ctx);
            m.start_async_pipeline(ctx);
        });

        let model_for_sub = model.clone();
        ctx.subscribe_to_model(&model, move |_, event, ctx| {
            if let WorkbenchEvent::JobCompleted { job_index } = event {
                let _last_job_index = *job_index;
                let m = model_for_sub.as_ref(ctx);
                if !m.is_pipeline_running {
                    let (done, total) = m.stats();
                    println!("=== WarpUI Windowless Smoke Passed ===");
                    println!("Tasks completed : {done}/{total}");
                    println!("Pipeline jobs   : {} (last completed idx={_last_job_index})", m.jobs.len());
                    println!("Event log lines : {}", m.event_log.len());
                    for line in &m.event_log {
                        println!("  {line}");
                    }
                    ctx.terminate_app(TerminationMode::ForceTerminate, None);
                }
            }
        });
    });
}

fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    if std::env::args().any(|a| a == "--smoke") {
        run_windowless_smoke();
        return Ok(());
    }

    let app_builder = AppBuilder::new(AppCallbacks::default(), Box::new(EmptyAssets), None);
    let _ = app_builder.run(|ctx| {
        root_view::init_keybindings(ctx);
        let options = AddWindowOptions {
            window_bounds: WindowBounds::ExactSize(vec2f(1100.0, 720.0)),
            ..Default::default()
        };
        ctx.add_window(options, root_view::WorkbenchRoot::new);
    });
    Ok(())
}
