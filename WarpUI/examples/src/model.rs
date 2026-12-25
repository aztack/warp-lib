use std::time::Duration;

use warpui::{Entity, ModelContext};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Tasks,
    ThemeStudio,
    JobRunner,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskFilter {
    All,
    Open,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    High,
    Medium,
    Low,
}

impl Priority {
    pub fn label(self) -> &'static str {
        match self {
            Self::High => "HIGH",
            Self::Medium => "MED",
            Self::Low => "LOW",
        }
    }
}

#[derive(Debug, Clone)]
pub struct TaskItem {
    pub id: u32,
    pub title: String,
    pub module: &'static str,
    pub priority: Priority,
    pub done: bool,
}

#[derive(Debug, Clone)]
pub struct PipelineJob {
    pub name: &'static str,
    pub progress_pct: u8,
    pub status: &'static str,
}

#[derive(Debug, Clone)]
pub enum WorkbenchEvent {
    StateChanged,
    JobCompleted { job_index: usize },
}

pub struct WorkbenchModel {
    pub active_tab: ActiveTab,
    pub filter: TaskFilter,
    pub dark_mode: bool,
    pub sidebar_visible: bool,
    pub tasks: Vec<TaskItem>,
    pub selected_task_index: usize,
    pub next_task_id: u32,
    pub card_radius: f32,
    pub card_spacing: f32,
    pub accent_mix: f32,
    pub jobs: Vec<PipelineJob>,
    pub is_pipeline_running: bool,
    pub event_log: Vec<String>,
}

impl Entity for WorkbenchModel {
    type Event = WorkbenchEvent;
}

impl WorkbenchModel {
    pub fn new() -> Self {
        Self {
            active_tab: ActiveTab::Tasks,
            filter: TaskFilter::All,
            dark_mode: true,
            sidebar_visible: true,
            tasks: vec![
                TaskItem { id: 1, title: "Extract WarpComputerUse with zero internal deps".into(), module: "WarpComputerUse", priority: Priority::High, done: true },
                TaskItem { id: 2, title: "Build native Metal GPU multi-pane workbench demo".into(), module: "WarpUI", priority: Priority::High, done: false },
                TaskItem { id: 3, title: "Implement multi-cursor + Vim FSA editing showcase".into(), module: "WarpEditor", priority: Priority::Medium, done: false },
                TaskItem { id: 4, title: "Stream live PTY output into BlockGrid with redaction".into(), module: "WarpTerminal", priority: Priority::High, done: false },
                TaskItem { id: 5, title: "Verify semantic CLI completions via CommandRegistry".into(), module: "WarpTerminal", priority: Priority::Low, done: false },
            ],
            selected_task_index: 1,
            next_task_id: 6,
            card_radius: 10.0,
            card_spacing: 12.0,
            accent_mix: 0.65,
            jobs: vec![
                PipelineJob { name: "compile-metal-shaders", progress_pct: 100, status: "done" },
                PipelineJob { name: "run-layout-engine", progress_pct: 60, status: "idle" },
                PipelineJob { name: "package-artifacts", progress_pct: 0, status: "queued" },
            ],
            is_pipeline_running: false,
            event_log: vec![
                "[init] WorkbenchModel initialized with 5 engineering tasks".into(),
                "[gpu]  WarpUI presenter ready (Entity-Model-Handle reactive graph)".into(),
            ],
        }
    }

    pub fn filtered_tasks(&self) -> Vec<(usize, &TaskItem)> {
        self.tasks.iter().enumerate().filter(|(_, t)| match self.filter {
            TaskFilter::All => true,
            TaskFilter::Open => !t.done,
            TaskFilter::Done => t.done,
        }).collect()
    }

    pub fn stats(&self) -> (usize, usize) {
        let done = self.tasks.iter().filter(|t| t.done).count();
        (done, self.tasks.len())
    }

    pub fn push_log(&mut self, msg: impl Into<String>) {
        self.event_log.push(msg.into());
        if self.event_log.len() > 24 {
            let overflow = self.event_log.len() - 24;
            self.event_log.drain(0..overflow);
        }
    }

    pub fn set_tab(&mut self, tab: ActiveTab, ctx: &mut ModelContext<Self>) {
        self.active_tab = tab;
        self.push_log(format!("[nav]  Switched tab -> {tab:?}"));
        ctx.emit(WorkbenchEvent::StateChanged);
        ctx.notify();
    }

    pub fn set_filter(&mut self, filter: TaskFilter, ctx: &mut ModelContext<Self>) {
        self.filter = filter;
        self.selected_task_index = 0;
        self.push_log(format!("[list] Filter -> {filter:?}"));
        ctx.emit(WorkbenchEvent::StateChanged);
        ctx.notify();
    }

    pub fn toggle_theme(&mut self, ctx: &mut ModelContext<Self>) {
        self.dark_mode = !self.dark_mode;
        self.push_log(format!("[ui]   Theme -> {}", if self.dark_mode { "Dark" } else { "Light" }));
        ctx.emit(WorkbenchEvent::StateChanged);
        ctx.notify();
    }

    pub fn toggle_sidebar(&mut self, ctx: &mut ModelContext<Self>) {
        self.sidebar_visible = !self.sidebar_visible;
        ctx.emit(WorkbenchEvent::StateChanged);
        ctx.notify();
    }

    pub fn move_selection(&mut self, delta: isize, ctx: &mut ModelContext<Self>) {
        let len = self.filtered_tasks().len();
        if len == 0 {
            self.selected_task_index = 0;
            return;
        }
        let next = (self.selected_task_index as isize + delta).clamp(0, (len - 1) as isize);
        self.selected_task_index = next as usize;
        ctx.emit(WorkbenchEvent::StateChanged);
        ctx.notify();
    }

    pub fn toggle_selected_task(&mut self, ctx: &mut ModelContext<Self>) {
        let Some((real_idx, _)) = self.filtered_tasks().get(self.selected_task_index).map(|(i, t)| (*i, (*t).clone())) else {
            return;
        };
        self.toggle_task_by_index(real_idx, ctx);
    }

    pub fn toggle_task_by_index(&mut self, index: usize, ctx: &mut ModelContext<Self>) {
        if let Some(task) = self.tasks.get_mut(index) {
            task.done = !task.done;
            let state = if task.done { "DONE" } else { "OPEN" };
            let title = task.title.clone();
            self.push_log(format!("[task] Marked #{}: '{title}' -> {state}", index + 1));
            ctx.emit(WorkbenchEvent::StateChanged);
            ctx.notify();
        }
    }

    pub fn add_task(&mut self, ctx: &mut ModelContext<Self>) {
        let id = self.next_task_id;
        self.next_task_id += 1;
        let modules = ["WarpUI", "WarpEditor", "WarpTerminal", "WarpComputerUse"];
        let module = modules[(id as usize) % modules.len()];
        let priority = match id % 3 { 0 => Priority::High, 1 => Priority::Medium, _ => Priority::Low };
        self.tasks.push(TaskItem {
            id,
            title: format!("Benchmark & verify {module} integration scenario #{id}"),
            module,
            priority,
            done: false,
        });
        self.push_log(format!("[task] Created task #{id} ({module})"));
        ctx.emit(WorkbenchEvent::StateChanged);
        ctx.notify();
    }

    pub fn delete_selected_task(&mut self, ctx: &mut ModelContext<Self>) {
        let Some((real_idx, _)) = self.filtered_tasks().get(self.selected_task_index).copied() else {
            return;
        };
        let removed = self.tasks.remove(real_idx);
        let new_len = self.filtered_tasks().len();
        self.selected_task_index = if new_len == 0 { 0 } else { self.selected_task_index.min(new_len - 1) };
        self.push_log(format!("[task] Removed #{}: '{}'", removed.id, removed.title));
        ctx.emit(WorkbenchEvent::StateChanged);
        ctx.notify();
    }

    pub fn start_async_pipeline(&mut self, ctx: &mut ModelContext<Self>) {
        if self.is_pipeline_running {
            return;
        }
        self.is_pipeline_running = true;
        for job in &mut self.jobs {
            job.progress_pct = 0;
            job.status = "running";
        }
        self.push_log("[job]  Started async 3-stage background pipeline".to_string());
        ctx.emit(WorkbenchEvent::StateChanged);
        ctx.notify();

        for job_idx in 0..self.jobs.len() {
            let delay_ms = 120 * (job_idx as u64 + 1);
            ctx.spawn(
                async move {
                    warpui::r#async::Timer::after(Duration::from_millis(delay_ms)).await;
                    job_idx
                },
                |me, finished_idx, ctx| {
                    if let Some(job) = me.jobs.get_mut(finished_idx) {
                        job.progress_pct = 100;
                        job.status = "passed";
                        let name = job.name;
                        me.push_log(format!("[job]  Stage '{name}' passed (100%)"));
                    }
                    if me.jobs.iter().all(|j| j.progress_pct == 100) {
                        me.is_pipeline_running = false;
                        me.push_log("[job]  All pipeline stages completed".to_string());
                    }
                    ctx.emit(WorkbenchEvent::JobCompleted { job_index: finished_idx });
                    ctx.notify();
                },
            );
        }
    }
}
