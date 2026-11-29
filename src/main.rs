mod app;
mod model;
mod mpp;
mod scheduling;
mod views;

use app::{ActiveTab, ProjectApp};
use eframe::egui;
use std::env;
use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = env::args().collect();
    let mut screenshot_path: Option<PathBuf> = None;
    let mut open_file_path: Option<PathBuf> = None;

    let mut i = 1;
    let mut initial_tab: Option<String> = None;
    while i < args.len() {
        if args[i] == "--screenshot" && i + 1 < args.len() {
            screenshot_path = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else if args[i] == "--tab" && i + 1 < args.len() {
            initial_tab = Some(args[i + 1].clone());
            i += 2;
        } else if !args[i].starts_with('-') {
            open_file_path = Some(PathBuf::from(&args[i]));
            i += 1;
        } else {
            i += 1;
        }
    }

    let is_headless_screenshot = screenshot_path.is_some();

    let mut viewport_builder = egui::ViewportBuilder::default()
        .with_inner_size([1280.0, 760.0])
        .with_min_inner_size([900.0, 500.0])
        .with_title("ProjectCraft - Professional Project Management & MPP Engine");

    if is_headless_screenshot {
        viewport_builder = viewport_builder.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport_builder = viewport_builder.with_window_level(egui::viewport::WindowLevel::AlwaysOnBottom);
        }
    }

    let options = eframe::NativeOptions {
        viewport: viewport_builder,
        ..Default::default()
    };

    eframe::run_native(
        "ProjectCraft",
        options,
        Box::new(move |cc| {
            let mut app = ProjectApp::new(cc, screenshot_path);
            if let Some(file_path) = open_file_path {
                let file_str = file_path.to_string_lossy();
                if let Some(resolved) = mpp::resolve_project_file(&file_str) {
                    let ext = resolved.extension().and_then(|e| e.to_str()).unwrap_or("");
                    let res = if ext.eq_ignore_ascii_case("xml") {
                        mpp::MppHandler::open_xml(&resolved)
                    } else if ext.eq_ignore_ascii_case("json") {
                        mpp::MppHandler::open_gantt_json(&resolved)
                    } else {
                        mpp::MppHandler::open_mpp(&resolved)
                    };
                    if let Ok(loaded) = res {
                        app.project = loaded;
                        scheduling::Scheduler::recalculate(&mut app.project);
                    }
                }
            }
            if let Some(tab) = initial_tab {
                match tab.to_lowercase().as_str() {
                    "explorer" | "open" => {
                        app.export_dialog.open_explorer_dialog(false);
                    }
                    "saveas" | "save_as" => {
                        app.export_dialog.open_explorer_dialog(true);
                    }
                    "file" | "export" | "import" | "browser" | "backstage" => {
                        app.active_tab = ActiveTab::ExportImport;
                    }
                    "tracking" => app.active_tab = ActiveTab::TrackingGantt,
                    "network" | "pert" => app.active_tab = ActiveTab::Network,
                    "timeline" => app.active_tab = ActiveTab::Timeline,
                    "sheet" => app.active_tab = ActiveTab::Sheet,
                    "taskusage" | "task_usage" => app.active_tab = ActiveTab::TaskUsage,
                    "resources" => app.active_tab = ActiveTab::Resources,
                    "resourceusage" | "resource_usage" | "allocation" => app.active_tab = ActiveTab::ResourceUsage,
                    "calendar" => app.active_tab = ActiveTab::Calendar,
                    "reports" | "report" => app.active_tab = ActiveTab::Reports,
                    _ => app.active_tab = ActiveTab::Gantt,
                }
            }
            Ok(Box::new(app))
        }),
    )
}
