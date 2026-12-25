use pathfinder_color::ColorU;
use warpui::elements::{
    Border, ConstrainedBox, Container, CornerRadius, CrossAxisAlignment, Expanded, Fill, Flex,
    Hoverable, MainAxisAlignment, MainAxisSize, MouseStateHandle, ParentElement, Radius, Rect,
    Text,
};
use warpui::fonts::FamilyId;
use warpui::keymap::FixedBinding;
use warpui::presenter::ChildView;
use warpui::ui_components::components::{Coords, UiComponent, UiComponentStyles};
use warpui::ui_components::segmented_control::{
    LabelConfig, RenderableOptionConfig, SegmentedControl, SegmentedControlEvent,
};
use warpui::ui_components::slider::{Slider, SliderStateHandle};
use warpui::{
    AppContext, Element, Entity, ModelHandle, SingletonEntity as _, TypedActionView, View,
    ViewContext, ViewHandle,
};

use crate::model::{ActiveTab, Priority, TaskFilter, WorkbenchEvent, WorkbenchModel};

#[derive(Debug, Clone)]
pub enum WorkbenchAction {
    SwitchTab(ActiveTab),
    ToggleTheme,
    ToggleSidebar,
    SelectPrev,
    SelectNext,
    ToggleSelectedTask,
    ToggleTask(usize),
    AddTask,
    DeleteSelectedTask,
    SetRadius(f32),
    SetSpacing(f32),
    SetAccentMix(f32),
    RunPipeline,
}

pub fn init_keybindings(ctx: &mut AppContext) {
    use warpui::keymap::macros::*;

    ctx.register_fixed_bindings([
        FixedBinding::new("cmdorctrl-1", WorkbenchAction::SwitchTab(ActiveTab::Tasks), id!("WorkbenchRoot")),
        FixedBinding::new("cmdorctrl-2", WorkbenchAction::SwitchTab(ActiveTab::ThemeStudio), id!("WorkbenchRoot")),
        FixedBinding::new("cmdorctrl-3", WorkbenchAction::SwitchTab(ActiveTab::JobRunner), id!("WorkbenchRoot")),
        FixedBinding::new("cmdorctrl-n", WorkbenchAction::AddTask, id!("WorkbenchRoot")),
        FixedBinding::new("cmdorctrl-b", WorkbenchAction::ToggleSidebar, id!("WorkbenchRoot")),
        FixedBinding::new("cmdorctrl-t", WorkbenchAction::ToggleTheme, id!("WorkbenchRoot")),
        FixedBinding::new("j", WorkbenchAction::SelectNext, id!("WorkbenchRoot")),
        FixedBinding::new("k", WorkbenchAction::SelectPrev, id!("WorkbenchRoot")),
        FixedBinding::new("space", WorkbenchAction::ToggleSelectedTask, id!("WorkbenchRoot")),
        FixedBinding::new("backspace", WorkbenchAction::DeleteSelectedTask, id!("WorkbenchRoot")),
    ]);
}

#[derive(Clone, Copy)]
struct Palette {
    bg: ColorU,
    sidebar: ColorU,
    surface: ColorU,
    surface_hover: ColorU,
    border: ColorU,
    text: ColorU,
    subtext: ColorU,
    accent: ColorU,
    green: ColorU,
    amber: ColorU,
    red: ColorU,
}

impl Palette {
    fn for_model(m: &WorkbenchModel) -> Self {
        let r = (56.0 + 140.0 * m.accent_mix).clamp(0.0, 255.0) as u8;
        let g = (189.0 - 50.0 * m.accent_mix).clamp(0.0, 255.0) as u8;
        let accent = ColorU::new(r, g, 248, 255);
        if m.dark_mode {
            Self {
                bg: ColorU::new(16, 18, 24, 255),
                sidebar: ColorU::new(22, 25, 33, 255),
                surface: ColorU::new(30, 34, 46, 255),
                surface_hover: ColorU::new(40, 46, 62, 255),
                border: ColorU::new(56, 62, 82, 255),
                text: ColorU::new(236, 240, 248, 255),
                subtext: ColorU::new(148, 160, 184, 255),
                accent,
                green: ColorU::new(52, 211, 153, 255),
                amber: ColorU::new(251, 191, 36, 255),
                red: ColorU::new(248, 113, 113, 255),
            }
        } else {
            Self {
                bg: ColorU::new(244, 246, 250, 255),
                sidebar: ColorU::new(235, 239, 246, 255),
                surface: ColorU::new(255, 255, 255, 255),
                surface_hover: ColorU::new(238, 243, 252, 255),
                border: ColorU::new(208, 216, 230, 255),
                text: ColorU::new(20, 24, 34, 255),
                subtext: ColorU::new(92, 104, 126, 255),
                accent,
                green: ColorU::new(16, 155, 106, 255),
                amber: ColorU::new(202, 138, 4, 255),
                red: ColorU::new(220, 38, 38, 255),
            }
        }
    }
}

pub struct WorkbenchRoot {
    model: ModelHandle<WorkbenchModel>,
    ui_font: FamilyId,
    mono_font: FamilyId,
    tab_control: ViewHandle<SegmentedControl<ActiveTab>>,
    filter_control: ViewHandle<SegmentedControl<TaskFilter>>,
    radius_slider: SliderStateHandle,
    spacing_slider: SliderStateHandle,
    accent_slider: SliderStateHandle,
    add_btn_mouse: MouseStateHandle,
    theme_btn_mouse: MouseStateHandle,
    sidebar_btn_mouse: MouseStateHandle,
    run_job_btn_mouse: MouseStateHandle,
    task_row_mice: Vec<MouseStateHandle>,
}

impl Entity for WorkbenchRoot {
    type Event = ();
}

impl WorkbenchRoot {
    pub fn new(ctx: &mut ViewContext<Self>) -> Self {
        let model = ctx.add_model(|_| WorkbenchModel::new());
        let (ui_font, mono_font) = warpui::fonts::Cache::handle(ctx).update(ctx, |cache, _| {
            let ui = cache
                .load_system_font("Helvetica Neue")
                .or_else(|_| cache.load_system_font("Arial"))
                .expect("system UI font");
            let mono = cache
                .load_system_font("Menlo")
                .or_else(|_| cache.load_system_font("Courier"))
                .expect("system mono font");
            (ui, mono)
        });

        let tab_control = ctx.add_typed_action_view(move |_| {
            SegmentedControl::new(
                vec![ActiveTab::Tasks, ActiveTab::ThemeStudio, ActiveTab::JobRunner],
                move |tab, is_selected, _| {
                    Some(RenderableOptionConfig {
                        icon_path: "",
                        icon_color: ColorU::white(),
                        label: Some(LabelConfig {
                            label: match tab {
                                ActiveTab::Tasks => "1. Tasks".into(),
                                ActiveTab::ThemeStudio => "2. GPU Studio".into(),
                                ActiveTab::JobRunner => "3. Async Jobs".into(),
                            },
                            width_override: Some(102.0),
                            color: if is_selected { ColorU::new(56, 189, 248, 255) } else { ColorU::new(190, 200, 220, 255) },
                        }),
                        tooltip: None,
                        background: if is_selected { Fill::Solid(ColorU::new(45, 52, 72, 255)) } else { Fill::None },
                    })
                },
                ActiveTab::Tasks,
                UiComponentStyles {
                    font_family_id: Some(ui_font),
                    font_size: Some(12.0),
                    border_radius: Some(CornerRadius::with_all(Radius::Pixels(6.0))),
                    border_width: Some(1.0),
                    border_color: Some(Fill::Solid(ColorU::new(60, 68, 92, 255))),
                    background: Some(Fill::Solid(ColorU::new(22, 25, 34, 255))),
                    height: Some(28.0),
                    padding: Some(Coords::uniform(3.0)),
                    ..Default::default()
                },
            )
        });

        let filter_control = ctx.add_typed_action_view(move |_| {
            SegmentedControl::new(
                vec![TaskFilter::All, TaskFilter::Open, TaskFilter::Done],
                move |filter, is_selected, _| {
                    Some(RenderableOptionConfig {
                        icon_path: "",
                        icon_color: ColorU::white(),
                        label: Some(LabelConfig {
                            label: match filter {
                                TaskFilter::All => "All".into(),
                                TaskFilter::Open => "Open".into(),
                                TaskFilter::Done => "Done".into(),
                            },
                            width_override: Some(54.0),
                            color: if is_selected { ColorU::new(56, 189, 248, 255) } else { ColorU::new(175, 185, 205, 255) },
                        }),
                        tooltip: None,
                        background: if is_selected { Fill::Solid(ColorU::new(45, 52, 72, 255)) } else { Fill::None },
                    })
                },
                TaskFilter::All,
                UiComponentStyles {
                    font_family_id: Some(ui_font),
                    font_size: Some(11.0),
                    border_radius: Some(CornerRadius::with_all(Radius::Pixels(5.0))),
                    border_width: Some(1.0),
                    border_color: Some(Fill::Solid(ColorU::new(60, 68, 92, 255))),
                    background: Some(Fill::Solid(ColorU::new(22, 25, 34, 255))),
                    height: Some(24.0),
                    padding: Some(Coords::uniform(2.0)),
                    ..Default::default()
                },
            )
        });

        ctx.subscribe_to_view(&tab_control, |me, _, event, ctx| {
            let SegmentedControlEvent::OptionSelected(tab) = event;
            let tab = *tab;
            me.model.update(ctx, |m, ctx| m.set_tab(tab, ctx));
        });

        ctx.subscribe_to_view(&filter_control, |me, _, event, ctx| {
            let SegmentedControlEvent::OptionSelected(filter) = event;
            let filter = *filter;
            me.model.update(ctx, |m, ctx| m.set_filter(filter, ctx));
        });

        ctx.subscribe_to_model(&model, |me, _, event: &WorkbenchEvent, ctx| {
            if matches!(event, WorkbenchEvent::StateChanged | WorkbenchEvent::JobCompleted { .. }) {
                let needed = me.model.as_ref(ctx).tasks.len();
                while me.task_row_mice.len() < needed {
                    me.task_row_mice.push(MouseStateHandle::default());
                }
                ctx.notify();
            }
        });

        ctx.focus_self();

        Self {
            model,
            ui_font,
            mono_font,
            tab_control,
            filter_control,
            radius_slider: SliderStateHandle::default(),
            spacing_slider: SliderStateHandle::default(),
            accent_slider: SliderStateHandle::default(),
            add_btn_mouse: MouseStateHandle::default(),
            theme_btn_mouse: MouseStateHandle::default(),
            sidebar_btn_mouse: MouseStateHandle::default(),
            run_job_btn_mouse: MouseStateHandle::default(),
            task_row_mice: (0..16).map(|_| MouseStateHandle::default()).collect(),
        }
    }

    fn action_pill(&self, label: &str, mouse: MouseStateHandle, p: Palette, accent: bool, action: WorkbenchAction) -> Box<dyn Element> {
        let font = self.ui_font;
        let label = label.to_owned();
        Hoverable::new(mouse, move |state| {
            let bg = if accent { p.accent } else if state.is_mouse_over_element() { p.surface_hover } else { p.surface };
            let fg = if accent { ColorU::new(15, 23, 42, 255) } else { p.text };
            Container::new(Text::new_inline(label.clone(), font, 12.0).with_color(fg).finish())
                .with_background_color(bg)
                .with_border(Border::all(1.0).with_border_color(p.border))
                .with_corner_radius(CornerRadius::with_all(Radius::Pixels(6.0)))
                .with_padding_top(5.0).with_padding_bottom(5.0)
                .with_padding_left(10.0).with_padding_right(10.0)
                .finish()
        })
        .on_click(move |ctx, _, _| { ctx.dispatch_typed_action(action.clone()); })
        .finish()
    }

    fn render_tasks_tab(&self, m: &WorkbenchModel, p: Palette) -> Box<dyn Element> {
        let filtered = m.filtered_tasks();
        let mut list = Flex::column().with_spacing(m.card_spacing);

        for (visible_idx, (real_idx, task)) in filtered.into_iter().enumerate() {
            let is_selected = visible_idx == m.selected_task_index;
            let mouse = self.task_row_mice.get(real_idx).cloned().unwrap_or_default();
            let ui_font = self.ui_font;
            let mono_font = self.mono_font;
            let title = task.title.clone();
            let module = task.module;
            let priority = task.priority;
            let done = task.done;
            let radius = m.card_radius;
            let badge_color = match priority { Priority::High => p.red, Priority::Medium => p.amber, Priority::Low => p.green };

            let row = Hoverable::new(mouse, move |state| {
                let bg = if state.is_mouse_over_element() { p.surface_hover } else { p.surface };
                let border_color = if is_selected { p.accent } else { p.border };
                let check = if done { "[x]" } else { "[ ]" };
                let check_color = if done { p.green } else { p.subtext };

                let inner = Flex::row()
                    .with_main_axis_size(MainAxisSize::Max)
                    .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
                    .with_cross_axis_alignment(CrossAxisAlignment::Center)
                    .with_child(
                        Flex::row().with_spacing(10.0).with_cross_axis_alignment(CrossAxisAlignment::Center)
                            .with_child(Text::new_inline(check, mono_font, 13.0).with_color(check_color).finish())
                            .with_child(Text::new_inline(title.clone(), ui_font, 13.5).with_color(if done { p.subtext } else { p.text }).finish())
                            .finish(),
                    )
                    .with_child(
                        Flex::row().with_spacing(8.0).with_cross_axis_alignment(CrossAxisAlignment::Center)
                            .with_child(
                                Container::new(Text::new_inline(module, mono_font, 11.0).with_color(p.subtext).finish())
                                    .with_padding_left(6.0).with_padding_right(6.0).with_padding_top(2.0).with_padding_bottom(2.0)
                                    .with_border(Border::all(1.0).with_border_color(p.border))
                                    .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.0)))
                                    .finish(),
                            )
                            .with_child(
                                Container::new(Text::new_inline(priority.label(), mono_font, 10.5).with_color(ColorU::new(15, 23, 42, 255)).finish())
                                    .with_background_color(badge_color)
                                    .with_padding_left(6.0).with_padding_right(6.0).with_padding_top(2.0).with_padding_bottom(2.0)
                                    .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.0)))
                                    .finish(),
                            )
                            .finish(),
                    )
                    .finish();

                Container::new(inner)
                    .with_background_color(bg)
                    .with_border(Border::all(if is_selected { 2.0 } else { 1.0 }).with_border_color(border_color))
                    .with_corner_radius(CornerRadius::with_all(Radius::Pixels(radius)))
                    .with_uniform_padding(12.0)
                    .finish()
            })
            .on_click(move |ctx, _, _| { ctx.dispatch_typed_action(WorkbenchAction::ToggleTask(real_idx)); })
            .finish();

            list.add_child(row);
        }

        let header = Flex::row()
            .with_main_axis_size(MainAxisSize::Max)
            .with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(Text::new_inline("Engineering Task Board (j/k, Space, Backspace, Cmd+N)", self.ui_font, 14.0).with_color(p.text).finish())
            .with_child(
                Flex::row().with_spacing(10.0).with_cross_axis_alignment(CrossAxisAlignment::Center)
                    .with_child(ChildView::new(&self.filter_control).finish())
                    .with_child(self.action_pill("+ New Task", self.add_btn_mouse.clone(), p, true, WorkbenchAction::AddTask))
                    .finish(),
            )
            .finish();

        Flex::column().with_spacing(16.0).with_child(header).with_child(list.finish()).finish()
    }

    fn render_theme_studio_tab(&self, m: &WorkbenchModel, p: Palette) -> Box<dyn Element> {
        let radius_row = Flex::column().with_spacing(6.0)
            .with_child(Text::new_inline(format!("Card Corner Radius: {:.1} px", m.card_radius), self.mono_font, 12.5).with_color(p.text).finish())
            .with_child(
                Slider::new(self.radius_slider.clone()).with_range(0.0..24.0).with_default_value(m.card_radius)
                    .on_drag(|ctx, _, v| ctx.dispatch_typed_action(WorkbenchAction::SetRadius(v)))
                    .on_change(|ctx, _, v| ctx.dispatch_typed_action(WorkbenchAction::SetRadius(v)))
                    .with_style(UiComponentStyles { width: Some(380.0), ..Default::default() })
                    .build().finish(),
            ).finish();

        let spacing_row = Flex::column().with_spacing(6.0)
            .with_child(Text::new_inline(format!("Layout Row Spacing: {:.1} px", m.card_spacing), self.mono_font, 12.5).with_color(p.text).finish())
            .with_child(
                Slider::new(self.spacing_slider.clone()).with_range(4.0..24.0).with_default_value(m.card_spacing)
                    .on_drag(|ctx, _, v| ctx.dispatch_typed_action(WorkbenchAction::SetSpacing(v)))
                    .on_change(|ctx, _, v| ctx.dispatch_typed_action(WorkbenchAction::SetSpacing(v)))
                    .with_style(UiComponentStyles { width: Some(380.0), ..Default::default() })
                    .build().finish(),
            ).finish();

        let accent_row = Flex::column().with_spacing(6.0)
            .with_child(Text::new_inline(format!("Accent Hue Blend: {:.0}%", m.accent_mix * 100.0), self.mono_font, 12.5).with_color(p.text).finish())
            .with_child(
                Slider::new(self.accent_slider.clone()).with_range(0.0..1.0).with_default_value(m.accent_mix)
                    .on_drag(|ctx, _, v| ctx.dispatch_typed_action(WorkbenchAction::SetAccentMix(v)))
                    .on_change(|ctx, _, v| ctx.dispatch_typed_action(WorkbenchAction::SetAccentMix(v)))
                    .with_style(UiComponentStyles { width: Some(380.0), ..Default::default() })
                    .build().finish(),
            ).finish();

        let preview = Container::new(
            Flex::column().with_spacing(8.0)
                .with_child(Text::new_inline("Live GPU Surface Preview", self.ui_font, 15.0).with_color(p.accent).finish())
                .with_child(Text::new_inline("Rendered with WarpUI native Metal shaders - drag sliders to re-layout live.", self.ui_font, 12.5).with_color(p.subtext).finish())
                .finish(),
        )
        .with_background_color(p.surface)
        .with_border(Border::all(2.0).with_border_color(p.accent))
        .with_corner_radius(CornerRadius::with_all(Radius::Pixels(m.card_radius)))
        .with_uniform_padding(18.0)
        .finish();

        Flex::column().with_spacing(18.0)
            .with_child(Text::new_inline("WarpUI Interactive GPU Layout & Theme Studio", self.ui_font, 15.0).with_color(p.text).finish())
            .with_child(radius_row).with_child(spacing_row).with_child(accent_row).with_child(preview)
            .finish()
    }

    fn render_job_runner_tab(&self, m: &WorkbenchModel, p: Palette) -> Box<dyn Element> {
        let mut jobs_col = Flex::column().with_spacing(10.0);
        for job in &m.jobs {
            let bar_width = (f32::from(job.progress_pct) / 100.0) * 320.0;
            let bar_color = if job.progress_pct == 100 { p.green } else { p.accent };
            let card = Container::new(
                Flex::column().with_spacing(8.0)
                    .with_child(
                        Flex::row().with_main_axis_size(MainAxisSize::Max).with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
                            .with_child(Text::new_inline(job.name, self.mono_font, 13.0).with_color(p.text).finish())
                            .with_child(Text::new_inline(format!("{} ({}%)", job.status, job.progress_pct), self.mono_font, 12.0).with_color(bar_color).finish())
                            .finish(),
                    )
                    .with_child(
                        Container::new(
                            ConstrainedBox::new(Rect::new().with_background_color(bar_color).finish())
                                .with_width(bar_width.max(4.0)).with_height(8.0).finish(),
                        )
                        .with_background_color(p.bg)
                        .with_corner_radius(CornerRadius::with_all(Radius::Pixels(4.0)))
                        .finish(),
                    )
                    .finish(),
            )
            .with_background_color(p.surface)
            .with_border(Border::all(1.0).with_border_color(p.border))
            .with_corner_radius(CornerRadius::with_all(Radius::Pixels(m.card_radius)))
            .with_uniform_padding(12.0)
            .finish();
            jobs_col.add_child(card);
        }

        let header = Flex::row().with_main_axis_size(MainAxisSize::Max).with_main_axis_alignment(MainAxisAlignment::SpaceBetween).with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_child(Text::new_inline("Background Async Pipeline (ctx.spawn + Timer)", self.ui_font, 14.5).with_color(p.text).finish())
            .with_child(self.action_pill(
                if m.is_pipeline_running { "Running..." } else { "Run Async Pipeline" },
                self.run_job_btn_mouse.clone(), p, true, WorkbenchAction::RunPipeline,
            ))
            .finish();

        Flex::column().with_spacing(16.0).with_child(header).with_child(jobs_col.finish()).finish()
    }
}

impl View for WorkbenchRoot {
    fn ui_name() -> &'static str {
        "WorkbenchRoot"
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        let m = self.model.as_ref(app);
        let p = Palette::for_model(m);
        let (done, total) = m.stats();

        let top_bar = Container::new(
            Flex::row().with_main_axis_size(MainAxisSize::Max).with_main_axis_alignment(MainAxisAlignment::SpaceBetween).with_cross_axis_alignment(CrossAxisAlignment::Center)
                .with_child(
                    Flex::row().with_spacing(12.0).with_cross_axis_alignment(CrossAxisAlignment::Center)
                        .with_child(Text::new_inline("WarpUI Workbench", self.ui_font, 16.0).with_color(p.text).finish())
                        .with_child(ChildView::new(&self.tab_control).finish())
                        .finish(),
                )
                .with_child(
                    Flex::row().with_spacing(8.0)
                        .with_child(self.action_pill(if m.sidebar_visible { "Hide Sidebar (Cmd+B)" } else { "Show Sidebar (Cmd+B)" }, self.sidebar_btn_mouse.clone(), p, false, WorkbenchAction::ToggleSidebar))
                        .with_child(self.action_pill(if m.dark_mode { "Light Theme (Cmd+T)" } else { "Dark Theme (Cmd+T)" }, self.theme_btn_mouse.clone(), p, false, WorkbenchAction::ToggleTheme))
                        .finish(),
                )
                .finish(),
        )
        .with_background_color(p.sidebar).with_border(Border::bottom(1.0).with_border_color(p.border)).with_uniform_padding(12.0).finish();

        let main_panel = match m.active_tab {
            ActiveTab::Tasks => self.render_tasks_tab(m, p),
            ActiveTab::ThemeStudio => self.render_theme_studio_tab(m, p),
            ActiveTab::JobRunner => self.render_job_runner_tab(m, p),
        };

        let mut body_row = Flex::row().with_main_axis_size(MainAxisSize::Max);
        if m.sidebar_visible {
            let mut log_col = Flex::column().with_spacing(6.0);
            for line in m.event_log.iter().rev().take(12) {
                log_col.add_child(Text::new_inline(line.clone(), self.mono_font, 11.0).with_color(p.subtext).finish());
            }
            let sidebar = ConstrainedBox::new(
                Container::new(
                    Flex::column().with_spacing(12.0)
                        .with_child(Text::new_inline("Live Inspector", self.ui_font, 13.5).with_color(p.text).finish())
                        .with_child(Text::new_inline(format!("Completed: {done} / {total} tasks"), self.mono_font, 12.0).with_color(p.green).finish())
                        .with_child(Text::new_inline("Recent Entity Events:", self.ui_font, 12.0).with_color(p.text).finish())
                        .with_child(log_col.finish())
                        .finish(),
                )
                .with_background_color(p.sidebar).with_border(Border::right(1.0).with_border_color(p.border)).with_uniform_padding(14.0).finish(),
            ).with_width(290.0).finish();
            body_row.add_child(sidebar);
        }

        body_row.add_child(Expanded::new(1.0, Container::new(main_panel).with_background_color(p.bg).with_uniform_padding(20.0).finish()).finish());

        let status_bar = Container::new(
            Flex::row().with_main_axis_size(MainAxisSize::Max).with_main_axis_alignment(MainAxisAlignment::SpaceBetween)
                .with_child(Text::new_inline(format!("WarpUI MIT | Tab={:?} | Tasks={done}/{total} | Radius={:.0}px", m.active_tab, m.card_radius), self.mono_font, 11.5).with_color(p.subtext).finish())
                .with_child(Text::new_inline("Shortcuts: Cmd+1/2/3 Tabs | Cmd+N Add | j/k Move | Space Toggle | Cmd+T Theme", self.mono_font, 11.5).with_color(p.subtext).finish())
                .finish(),
        )
        .with_background_color(p.sidebar).with_border(Border::top(1.0).with_border_color(p.border))
        .with_padding_top(6.0).with_padding_bottom(6.0).with_padding_left(12.0).with_padding_right(12.0).finish();

        Flex::column().with_main_axis_size(MainAxisSize::Max)
            .with_child(top_bar)
            .with_child(Expanded::new(1.0, body_row.finish()).finish())
            .with_child(status_bar)
            .finish()
    }
}

impl TypedActionView for WorkbenchRoot {
    type Action = WorkbenchAction;

    fn handle_action(&mut self, action: &Self::Action, ctx: &mut ViewContext<Self>) {
        match action {
            WorkbenchAction::SwitchTab(tab) => { let tab = *tab; self.model.update(ctx, |m, ctx| m.set_tab(tab, ctx)); }
            WorkbenchAction::ToggleTheme => self.model.update(ctx, |m, ctx| m.toggle_theme(ctx)),
            WorkbenchAction::ToggleSidebar => self.model.update(ctx, |m, ctx| m.toggle_sidebar(ctx)),
            WorkbenchAction::SelectPrev => self.model.update(ctx, |m, ctx| m.move_selection(-1, ctx)),
            WorkbenchAction::SelectNext => self.model.update(ctx, |m, ctx| m.move_selection(1, ctx)),
            WorkbenchAction::ToggleSelectedTask => self.model.update(ctx, |m, ctx| m.toggle_selected_task(ctx)),
            WorkbenchAction::ToggleTask(idx) => { let idx = *idx; self.model.update(ctx, |m, ctx| m.toggle_task_by_index(idx, ctx)); }
            WorkbenchAction::AddTask => self.model.update(ctx, |m, ctx| m.add_task(ctx)),
            WorkbenchAction::DeleteSelectedTask => self.model.update(ctx, |m, ctx| m.delete_selected_task(ctx)),
            WorkbenchAction::SetRadius(v) => { let v = *v; self.model.update(ctx, |m, ctx| { m.card_radius = v; ctx.emit(WorkbenchEvent::StateChanged); ctx.notify(); }); }
            WorkbenchAction::SetSpacing(v) => { let v = *v; self.model.update(ctx, |m, ctx| { m.card_spacing = v; ctx.emit(WorkbenchEvent::StateChanged); ctx.notify(); }); }
            WorkbenchAction::SetAccentMix(v) => { let v = *v; self.model.update(ctx, |m, ctx| { m.accent_mix = v; ctx.emit(WorkbenchEvent::StateChanged); ctx.notify(); }); }
            WorkbenchAction::RunPipeline => self.model.update(ctx, |m, ctx| m.start_async_pipeline(ctx)),
        }
    }
}
