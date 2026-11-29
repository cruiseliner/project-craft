use crate::model::Project;
use crate::scheduling::Scheduler;
use crate::views::calendar_view::CalendarSettingsView;
use crate::views::export_dialog::ExportDialog;
use crate::views::gantt::GanttView;
use crate::views::network::NetworkView;
use crate::views::reports::ReportsView;
use crate::views::resource_usage::ResourceUsageView;
use crate::views::resources::ResourcesView;
use crate::views::sheet::SheetView;
use crate::views::task_usage::TaskUsageView;
use crate::views::timeline::TimelineView;
use crate::views::tracking_gantt::TrackingGanttView;
use eframe::egui::{self, Color32, ColorImage, Context};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Gantt,
    TrackingGantt,
    Network,
    Sheet,
    TaskUsage,
    Resources,
    ResourceUsage,
    Calendar,
    Timeline,
    Reports,
    ExportImport,
}

pub struct ProjectApp {
    pub project: Project,
    pub active_tab: ActiveTab,
    pub is_dark_mode: bool,

    // Sub-views
    pub gantt_view: GanttView,
    pub tracking_gantt_view: TrackingGanttView,
    pub network_view: NetworkView,
    pub timeline_view: TimelineView,
    pub sheet_view: SheetView,
    pub task_usage_view: TaskUsageView,
    pub resources_view: ResourcesView,
    pub resource_usage_view: ResourceUsageView,
    pub calendar_view: CalendarSettingsView,
    pub reports_view: ReportsView,
    pub export_dialog: ExportDialog,

    // Screenshot automation
    pub screenshot_path: Option<PathBuf>,
    pub frame_counter: u32,
    pub screenshot_requested: bool,
}

impl ProjectApp {
    pub fn new(_cc: &eframe::CreationContext<'_>, screenshot_path: Option<PathBuf>) -> Self {
        let mut project = Project::create_sample_software_project();
        Scheduler::recalculate(&mut project);

        Self {
            project,
            active_tab: ActiveTab::Gantt,
            is_dark_mode: true, // Dark mode enabled by default as requested!
            gantt_view: GanttView::default(),
            tracking_gantt_view: TrackingGanttView::default(),
            network_view: NetworkView::default(),
            timeline_view: TimelineView::default(),
            sheet_view: SheetView::default(),
            task_usage_view: TaskUsageView::default(),
            resources_view: ResourcesView::default(),
            resource_usage_view: ResourceUsageView::default(),
            calendar_view: CalendarSettingsView::default(),
            reports_view: ReportsView::default(),
            export_dialog: ExportDialog::default(),
            screenshot_path,
            frame_counter: 0,
            screenshot_requested: false,
        }
    }

    fn apply_theme(&self, ctx: &Context) {
        if self.is_dark_mode {
            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = Color32::from_rgb(20, 22, 28);
            visuals.window_fill = Color32::from_rgb(26, 29, 36);
            visuals.extreme_bg_color = Color32::from_rgb(15, 17, 22);
            visuals.faint_bg_color = Color32::from_rgb(32, 36, 46);
            ctx.set_visuals(visuals);
        } else {
            let mut visuals = egui::Visuals::light();
            visuals.panel_fill = Color32::from_rgb(245, 248, 252);
            visuals.window_fill = Color32::from_rgb(255, 255, 255);
            visuals.extreme_bg_color = Color32::from_rgb(238, 242, 248);
            visuals.faint_bg_color = Color32::from_rgb(240, 244, 250);
            ctx.set_visuals(visuals);
        }
    }
}

impl eframe::App for ProjectApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.apply_theme(ctx);

        // Keep requesting repaints if screenshot is active so frames tick continuously without focus
        if self.screenshot_path.is_some() {
            ctx.request_repaint();
            self.frame_counter += 1;

            if self.frame_counter >= 120 && !self.screenshot_requested {
                self.screenshot_requested = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
            }

            // Check for screenshot event
            ctx.input(|i| {
                for event in &i.raw.events {
                    if let egui::Event::Screenshot { image, .. } = event {
                        if let Some(dest_path) = &self.screenshot_path {
                            save_color_image_to_png(image, dest_path);
                            println!("Screenshot saved successfully to: {:?}", dest_path);
                            std::process::exit(0);
                        }
                    }
                }
            });
        }

        // Top Ribbon Panel
        egui::TopBottomPanel::top("top_ribbon").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                // Application Brand & Project Name
                ui.label(egui::RichText::new("📊 ProjectCraft").strong().size(18.0).color(Color32::from_rgb(45, 140, 240)));
                ui.separator();
                ui.add(egui::TextEdit::singleline(&mut self.project.name).font(egui::TextStyle::Heading).desired_width(220.0));

                ui.separator();

                // MS Project Office "File" Tab (Backstage untitled2)
                let is_file_active = self.active_tab == ActiveTab::ExportImport;
                let file_btn_color = if is_file_active {
                    Color32::from_rgb(10, 85, 42)
                } else {
                    Color32::from_rgb(16, 124, 65)
                };
                if ui.add(
                    egui::Button::new(egui::RichText::new("📁 File").strong().color(Color32::WHITE))
                        .fill(file_btn_color)
                        .rounding(3.0),
                ).clicked() {
                    self.active_tab = ActiveTab::ExportImport;
                }

                ui.separator();

                // MS Project Standard View Tabs
                ui.selectable_value(&mut self.active_tab, ActiveTab::Gantt, "📊 Gantt");
                ui.selectable_value(&mut self.active_tab, ActiveTab::TrackingGantt, "🎯 Tracking");
                ui.selectable_value(&mut self.active_tab, ActiveTab::Network, "🕸 Network");
                ui.selectable_value(&mut self.active_tab, ActiveTab::Sheet, "📑 Task Sheet");
                ui.selectable_value(&mut self.active_tab, ActiveTab::TaskUsage, "📋 Task Usage");
                ui.selectable_value(&mut self.active_tab, ActiveTab::Resources, "👥 Resources");
                ui.selectable_value(&mut self.active_tab, ActiveTab::ResourceUsage, "👥 Allocation");
                ui.selectable_value(&mut self.active_tab, ActiveTab::Calendar, "📅 Calendar");
                ui.selectable_value(&mut self.active_tab, ActiveTab::Timeline, "⏱ Timeline");
                ui.selectable_value(&mut self.active_tab, ActiveTab::Reports, "📈 Reports");

                // Right-aligned Actions & Theme Toggle
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mode_label = if self.is_dark_mode { "🌙 Dark" } else { "☀ Light" };
                    if ui.button(mode_label).clicked() {
                        self.is_dark_mode = !self.is_dark_mode;
                    }

                    if ui.button(egui::RichText::new("💾 Save As...").size(13.0)).clicked() {
                        self.export_dialog.open_explorer_dialog(true);
                    }

                    if ui.button(egui::RichText::new("📂 Open (Explorer)...").strong().color(Color32::from_rgb(90, 220, 150))).clicked() {
                        self.export_dialog.open_explorer_dialog(false);
                    }
                });
            });
            ui.add_space(4.0);
        });

        // Bottom Status Bar
        egui::TopBottomPanel::bottom("bottom_status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let finish_date = self.project.tasks.iter().map(|t| t.finish_date).max().unwrap_or(self.project.start_date);
                let total_work_days = self.project.calendar.working_days_between(self.project.start_date, finish_date);
                let critical_count = self.project.tasks.iter().filter(|t| t.is_critical && !t.is_summary).count();
                let milestone_count = self.project.tasks.iter().filter(|t| t.is_milestone).count();

                ui.label(format!("Start: {}", self.project.start_date.format("%Y-%m-%d")));
                ui.separator();
                ui.label(format!("Finish: {}", finish_date.format("%Y-%m-%d")));
                ui.separator();
                ui.label(format!("Duration: {:.0} working days", total_work_days));
                ui.separator();
                ui.label(format!("Tasks: {}", self.project.tasks.len()));
                ui.separator();
                ui.label(
                    egui::RichText::new(format!("Critical: {}", critical_count))
                        .color(if critical_count > 0 { Color32::from_rgb(235, 65, 75) } else { Color32::GRAY })
                );
                ui.separator();
                ui.label(format!("Milestones: {}", milestone_count));

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label("Format: MS Project OLE2 (.MPP) / XML / JSON | Scheduling: CPM");
                });
            });
        });

        // Central Content Area
        egui::CentralPanel::default().show(ctx, |ui| {
            match self.active_tab {
                ActiveTab::Gantt => {
                    self.gantt_view.ui(ui, &mut self.project, self.is_dark_mode);
                }
                ActiveTab::TrackingGantt => {
                    self.tracking_gantt_view.ui(ui, &mut self.project, self.is_dark_mode);
                }
                ActiveTab::Network => {
                    self.network_view.ui(ui, &self.project, self.is_dark_mode);
                }
                ActiveTab::Timeline => {
                    self.timeline_view.ui(ui, &self.project, self.is_dark_mode);
                }
                ActiveTab::Sheet => {
                    self.sheet_view.ui(ui, &mut self.project, self.is_dark_mode);
                }
                ActiveTab::TaskUsage => {
                    self.task_usage_view.ui(ui, &mut self.project, self.is_dark_mode);
                }
                ActiveTab::Resources => {
                    self.resources_view.ui(ui, &mut self.project);
                }
                ActiveTab::ResourceUsage => {
                    self.resource_usage_view.ui(ui, &mut self.project, self.is_dark_mode);
                }
                ActiveTab::Calendar => {
                    self.calendar_view.ui(ui, &mut self.project);
                }
                ActiveTab::Reports => {
                    self.reports_view.ui(ui, &mut self.project, self.is_dark_mode);
                }
                ActiveTab::ExportImport => {
                    self.export_dialog.ui(ui, &mut self.project);
                }
            }
        });

        // Handle Return to Project from Backstage
        if self.export_dialog.back_requested {
            self.export_dialog.back_requested = false;
            self.active_tab = ActiveTab::Gantt;
        }

        // Render Windows Explorer Pop-up Window on top of any view (untitled1)
        self.export_dialog.render_explorer_window(ctx, &mut self.project);
    }
}

fn save_color_image_to_png(img: &Arc<ColorImage>, path: &PathBuf) {
    let width = img.width() as u32;
    let height = img.height() as u32;

    let mut raw_rgba = Vec::with_capacity((width * height * 4) as usize);
    for pixel in &img.pixels {
        raw_rgba.push(pixel.r());
        raw_rgba.push(pixel.g());
        raw_rgba.push(pixel.b());
        raw_rgba.push(pixel.a());
    }

    if let Some(buf) = image::RgbaImage::from_raw(width, height, raw_rgba) {
        if let Err(e) = buf.save(path) {
            eprintln!("Failed to save screenshot image: {}", e);
        }
    } else {
        eprintln!("Failed to construct RgbaImage from raw pixels");
    }
}
