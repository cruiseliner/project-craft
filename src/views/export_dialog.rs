use crate::model::Project;
use crate::mpp::MppHandler;
use crate::scheduling::Scheduler;
use eframe::egui::{self, Color32, Stroke, Ui, Vec2};
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub struct DiscoveredFile {
    pub filename: String,
    pub relative_path: String,
    pub full_path: PathBuf,
    pub size_bytes: u64,
    pub format: ExportFormat,
    pub modified_str: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FolderEntry {
    pub name: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RecentFileEntry {
    pub path: PathBuf,
    pub filename: String,
    pub last_opened: String,
    pub format: ExportFormat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Mpp,
    Xml,
    Json,
    Csv,
    Markdown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackstageTab {
    Info,
    New,
    Open,
    Save,
    SaveAs,
    Export,
}

pub struct ExportDialog {
    // MS Project File Backstage State (untitled2)
    pub backstage_tab: BackstageTab,
    pub back_requested: bool,

    // Windows Explorer Pop-up Window State (untitled1)
    pub show_explorer_window: bool,
    pub explorer_is_save_mode: bool,
    pub selected_file_name: String,
    pub folder_history_back: Vec<PathBuf>,
    pub folder_history_forward: Vec<PathBuf>,

    // Directory Browser State
    pub current_directory: PathBuf,
    pub current_dir_text: String,
    pub subdirectories: Vec<FolderEntry>,
    pub current_files: Vec<DiscoveredFile>,
    pub file_filter_mode: usize, // 0: All Project Files, 1: MPP, 2: XML, 3: JSON, 4: CSV, 5: All Files

    // Compatibility & search fields
    pub file_path: String,
    pub search_query: String,
    pub discovered_files: Vec<DiscoveredFile>,
    pub status_message: Option<(String, bool)>, // (message, is_error)
    pub exported_text_preview: String,
    pub current_format: ExportFormat,
    pub initialized: bool,

    // Dynamic Recent Files list
    pub recent_files: Vec<RecentFileEntry>,
}

impl Default for ExportDialog {
    fn default() -> Self {
        let start_dir = if Path::new("app").is_dir() {
            PathBuf::from("app")
        } else {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        };

        let start_dir_text = start_dir.to_string_lossy().to_string();

        let mut dialog = Self {
            backstage_tab: BackstageTab::Open,
            back_requested: false,
            show_explorer_window: false,
            explorer_is_save_mode: false,
            selected_file_name: "ProjectManagementPlan.mpp".into(),
            folder_history_back: Vec::new(),
            folder_history_forward: Vec::new(),

            current_directory: start_dir,
            current_dir_text: start_dir_text,
            subdirectories: Vec::new(),
            current_files: Vec::new(),
            file_filter_mode: 0,
            file_path: "ProjectManagementPlan.mpp".into(),
            search_query: String::new(),
            discovered_files: Vec::new(),
            status_message: None,
            exported_text_preview: String::new(),
            current_format: ExportFormat::Mpp,
            initialized: false,
            recent_files: Vec::new(),
        };

        dialog.refresh_current_directory();
        dialog.scan_directories();

        // Seed recent files with discovered MPP files
        if let Some(first_mpp) = dialog.discovered_files.iter().find(|f| f.format == ExportFormat::Mpp) {
            dialog.file_path = first_mpp.relative_path.clone();
            dialog.recent_files.push(RecentFileEntry {
                path: first_mpp.full_path.clone(),
                filename: first_mpp.filename.clone(),
                last_opened: "Today, 10:00 AM".into(),
                format: ExportFormat::Mpp,
            });
        }

        dialog
    }
}

impl ExportDialog {
    /// Navigates to and scans the contents of `current_directory`
    pub fn refresh_current_directory(&mut self) {
        self.subdirectories.clear();
        self.current_files.clear();
        self.current_dir_text = self.current_directory.to_string_lossy().to_string();

        if let Ok(entries) = std::fs::read_dir(&self.current_directory) {
            for entry in entries.flatten() {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();

                if path.is_dir() {
                    // Skip hidden folders (.git, target, etc.)
                    if !name.starts_with('.') && name != "target" && name != "node_modules" {
                        self.subdirectories.push(FolderEntry {
                            name,
                            path,
                        });
                    }
                } else if path.is_file() {
                    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
                    let format = match ext.as_str() {
                        "mpp" => Some(ExportFormat::Mpp),
                        "xml" => Some(ExportFormat::Xml),
                        "json" => Some(ExportFormat::Json),
                        "csv" => Some(ExportFormat::Csv),
                        "md" | "markdown" => Some(ExportFormat::Markdown),
                        _ => None,
                    };

                    let meta = entry.metadata().ok();
                    let size_bytes = meta.as_ref().map(|m| m.len()).unwrap_or(0);
                    let modified_str = meta
                        .and_then(|m| m.modified().ok())
                        .map(|t| {
                            let dt: chrono::DateTime<chrono::Local> = t.into();
                            dt.format("%Y-%m-%d %H:%M").to_string()
                        })
                        .unwrap_or_else(|| "-".into());

                    // If it matches any project format or we are showing all files
                    if let Some(fmt) = format {
                        self.current_files.push(DiscoveredFile {
                            filename: name.clone(),
                            relative_path: path.to_string_lossy().to_string(),
                            full_path: path,
                            size_bytes,
                            format: fmt,
                            modified_str,
                        });
                    } else if self.file_filter_mode == 5 {
                        self.current_files.push(DiscoveredFile {
                            filename: name.clone(),
                            relative_path: path.to_string_lossy().to_string(),
                            full_path: path,
                            size_bytes,
                            format: ExportFormat::Markdown,
                            modified_str,
                        });
                    }
                }
            }
        }

        // Sort alphabetically
        self.subdirectories.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        self.current_files.sort_by(|a, b| a.filename.to_lowercase().cmp(&b.filename.to_lowercase()));
    }

    /// Navigate into child directory with history
    pub fn navigate_to(&mut self, path: PathBuf) {
        if path.is_dir() {
            self.folder_history_back.push(self.current_directory.clone());
            self.folder_history_forward.clear();
            self.current_directory = path;
            self.refresh_current_directory();
        }
    }

    /// Navigate back in history
    pub fn navigate_back(&mut self) {
        if let Some(prev) = self.folder_history_back.pop() {
            self.folder_history_forward.push(self.current_directory.clone());
            self.current_directory = prev;
            self.refresh_current_directory();
        }
    }

    /// Navigate forward in history
    pub fn navigate_forward(&mut self) {
        if let Some(next) = self.folder_history_forward.pop() {
            self.folder_history_back.push(self.current_directory.clone());
            self.current_directory = next;
            self.refresh_current_directory();
        }
    }

    /// Navigate to parent folder
    pub fn navigate_up(&mut self) {
        if let Some(parent) = self.current_directory.parent() {
            self.folder_history_back.push(self.current_directory.clone());
            self.folder_history_forward.clear();
            self.current_directory = parent.to_path_buf();
            self.refresh_current_directory();
        }
    }

    /// Open Windows Explorer pop-up dialog
    pub fn open_explorer_dialog(&mut self, is_save_mode: bool) {
        self.show_explorer_window = true;
        self.explorer_is_save_mode = is_save_mode;
        self.refresh_current_directory();
    }

    /// Adds a file to the dynamic recent files list
    pub fn add_recent_file(&mut self, path: &Path, format: ExportFormat) {
        let abs_path = if let Ok(canonical) = path.canonicalize() {
            canonical
        } else {
            path.to_path_buf()
        };

        let filename = abs_path
            .file_name()
            .map(|f| f.to_string_lossy().to_string())
            .unwrap_or_else(|| abs_path.to_string_lossy().to_string());

        let now_str = chrono::Local::now().format("%b %d, %H:%M").to_string();

        self.recent_files.retain(|f| f.path != abs_path);
        self.recent_files.insert(
            0,
            RecentFileEntry {
                path: abs_path,
                filename,
                last_opened: now_str,
                format,
            },
        );

        if self.recent_files.len() > 15 {
            self.recent_files.truncate(15);
        }
    }

    pub fn scan_directories(&mut self) {
        let mut found = Vec::new();
        let search_dirs = [".", "app", "./app", "../app", ".."];
        let mut seen_canonical = std::collections::HashSet::new();

        for dir in &search_dirs {
            let dir_path = Path::new(dir);
            if let Ok(entries) = std::fs::read_dir(dir_path) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_file() {
                        if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
                            let format = match ext.to_lowercase().as_str() {
                                "mpp" => Some(ExportFormat::Mpp),
                                "xml" => Some(ExportFormat::Xml),
                                "json" => Some(ExportFormat::Json),
                                "csv" => Some(ExportFormat::Csv),
                                "md" | "markdown" => Some(ExportFormat::Markdown),
                                _ => None,
                            };

                            if let Some(fmt) = format {
                                let filename = entry.file_name().to_string_lossy().to_string();
                                let canonical = path.canonicalize().unwrap_or_else(|_| path.clone());
                                if !seen_canonical.insert(canonical.clone()) {
                                    continue;
                                }

                                let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
                                let modified_str = entry
                                    .metadata()
                                    .ok()
                                    .and_then(|m| m.modified().ok())
                                    .map(|t| {
                                        let dt: chrono::DateTime<chrono::Local> = t.into();
                                        dt.format("%Y-%m-%d %H:%M").to_string()
                                    })
                                    .unwrap_or_else(|| "-".into());

                                found.push(DiscoveredFile {
                                    filename,
                                    relative_path: path.to_string_lossy().to_string(),
                                    full_path: canonical,
                                    size_bytes,
                                    format: fmt,
                                    modified_str,
                                });
                            }
                        }
                    }
                }
            }
        }

        self.discovered_files = found;
    }

    pub fn load_file_into_project(
        file_path: &Path,
        format: ExportFormat,
        project: &mut Project,
        status_message: &mut Option<(String, bool)>,
    ) {
        match format {
            ExportFormat::Mpp => match MppHandler::open_mpp(file_path) {
                Ok(mut loaded_proj) => {
                    Scheduler::recalculate(&mut loaded_proj);
                    let count = loaded_proj.tasks.len();
                    *project = loaded_proj;
                    *status_message = Some((
                        format!(
                            "Successfully parsed authentic Microsoft Project (.MPP): {} ({} tasks loaded & scheduled with CPM)",
                            file_path.display(),
                            count
                        ),
                        false,
                    ));
                }
                Err(e) => {
                    *status_message = Some((
                        format!("Failed to open MPP file {}: {}", file_path.display(), e),
                        true,
                    ));
                }
            },
            ExportFormat::Xml => match MppHandler::open_xml(file_path) {
                Ok(mut loaded_proj) => {
                    Scheduler::recalculate(&mut loaded_proj);
                    let count = loaded_proj.tasks.len();
                    *project = loaded_proj;
                    *status_message = Some((
                        format!(
                            "Successfully imported MS Project XML file: {} ({} tasks loaded)",
                            file_path.display(),
                            count
                        ),
                        false,
                    ));
                }
                Err(e) => {
                    *status_message = Some((
                        format!("Failed to open XML file {}: {}", file_path.display(), e),
                        true,
                    ));
                }
            },
            ExportFormat::Json => match MppHandler::open_gantt_json(file_path) {
                Ok(mut loaded_proj) => {
                    Scheduler::recalculate(&mut loaded_proj);
                    let count = loaded_proj.tasks.len();
                    *project = loaded_proj;
                    *status_message = Some((
                        format!(
                            "Successfully imported Gantt JSON file: {} ({} tasks loaded)",
                            file_path.display(),
                            count
                        ),
                        false,
                    ));
                }
                Err(e) => {
                    *status_message = Some((
                        format!("Failed to open JSON file {}: {}", file_path.display(), e),
                        true,
                    ));
                }
            },
            ExportFormat::Csv | ExportFormat::Markdown => {
                *status_message = Some((
                    format!(
                        "Opening format {:?} is not supported for project import",
                        format
                    ),
                    true,
                ));
            }
        }
    }

    /// Renders the authentic MS Project File Backstage View (untitled2)
    pub fn ui(&mut self, ui: &mut Ui, project: &mut Project) {
        if !self.initialized {
            self.refresh_current_directory();
            self.scan_directories();
            self.initialized = true;
        }

        let is_dark = ui.visuals().dark_mode;
        let sidebar_bg = if is_dark {
            Color32::from_rgb(18, 38, 28) // Office Dark Green
        } else {
            Color32::from_rgb(16, 124, 65) // Office Fluent Green
        };
        let sidebar_text = Color32::WHITE;

        ui.horizontal(|ui| {
            // --- LEFT SIDEBAR: MS Project Office Backstage Menu ---
            ui.allocate_ui_with_layout(
                Vec2::new(180.0, ui.available_height()),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    egui::Frame::none()
                        .fill(sidebar_bg)
                        .inner_margin(12.0)
                        .show(ui, |ui| {
                            ui.set_width(160.0);
                            ui.set_height(ui.available_height());

                            // Top Back Button (Circular arrow return to project)
                            if ui.button(egui::RichText::new("⬅ Back to Project").strong().size(13.0).color(sidebar_text)).clicked() {
                                self.back_requested = true;
                            }

                            ui.add_space(16.0);

                            // Menu items
                            let tabs = [
                                (BackstageTab::Info, "ℹ️  Info"),
                                (BackstageTab::New, "📄  New"),
                                (BackstageTab::Open, "📂  Open"),
                                (BackstageTab::Save, "💾  Save"),
                                (BackstageTab::SaveAs, "💾  Save As"),
                                (BackstageTab::Export, "📤  Export"),
                            ];

                            for (tab, label) in tabs {
                                let is_sel = self.backstage_tab == tab;
                                let btn_color = if is_sel {
                                    if is_dark { Color32::from_rgb(32, 70, 52) } else { Color32::from_rgb(10, 85, 42) }
                                } else {
                                    Color32::TRANSPARENT
                                };

                                let res = ui.add_sized(
                                    [156.0, 36.0],
                                    egui::Button::new(
                                        egui::RichText::new(label)
                                            .strong()
                                            .size(14.0)
                                            .color(sidebar_text),
                                    )
                                    .fill(btn_color)
                                    .rounding(4.0),
                                );

                                if res.clicked() {
                                    self.backstage_tab = tab;
                                }
                                ui.add_space(2.0);
                            }

                            ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                                ui.add_space(10.0);
                                ui.label(egui::RichText::new("ProjectCraft 2025\nOffice Backstage").size(10.0).color(Color32::from_rgba_unmultiplied(255, 255, 255, 160)));
                            });
                        });
                },
            );

            // --- RIGHT PANE: Backstage Content Area ---
            ui.vertical(|ui| {
                ui.add_space(10.0);

                // Show status notification bar if active
                if let Some((msg, is_error)) = &self.status_message {
                    let bg = if *is_error {
                        Color32::from_rgb(180, 40, 40)
                    } else {
                        Color32::from_rgb(30, 140, 80)
                    };
                    egui::Frame::none()
                        .fill(bg)
                        .rounding(4.0)
                        .inner_margin(8.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(msg).color(Color32::WHITE).strong());
                            });
                        });
                    ui.add_space(8.0);
                }

                match self.backstage_tab {
                    BackstageTab::Info => self.render_backstage_info(ui, project),
                    BackstageTab::New => self.render_backstage_new(ui, project),
                    BackstageTab::Open => self.render_backstage_open(ui, project),
                    BackstageTab::Save => self.render_backstage_save(ui, project),
                    BackstageTab::SaveAs => self.render_backstage_save_as(ui, project),
                    BackstageTab::Export => self.render_backstage_export(ui, project),
                }
            });
        });
    }

    /// Backstage: Project Info
    fn render_backstage_info(&mut self, ui: &mut Ui, project: &Project) {
        ui.heading("Project Information");
        ui.label(egui::RichText::new("Details and scheduling statistics for current project").color(Color32::GRAY));
        ui.add_space(16.0);

        let card_bg = if ui.visuals().dark_mode { Color32::from_rgb(28, 32, 42) } else { Color32::from_rgb(245, 248, 252) };
        let border_c = if ui.visuals().dark_mode { Color32::from_rgb(45, 52, 68) } else { Color32::from_rgb(220, 226, 238) };

        egui::Frame::none()
            .fill(card_bg)
            .stroke(Stroke::new(1.0_f32, border_c))
            .rounding(6.0)
            .inner_margin(16.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new(&project.name).strong().size(18.0));
                        ui.add_space(6.0);
                        ui.label(format!("📁 Location: {}", self.current_directory.display()));
                        ui.label(format!("📅 Start Date: {}", project.start_date.format("%Y-%m-%d")));
                        let finish = project.tasks.iter().map(|t| t.finish_date).max().unwrap_or(project.start_date);
                        ui.label(format!("🏁 Finish Date: {}", finish.format("%Y-%m-%d")));
                        let work_days = project.calendar.working_days_between(project.start_date, finish);
                        ui.label(format!("⏱ Total Duration: {:.0} working days", work_days));
                    });

                    ui.add_space(40.0);

                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("Work Breakdown & Metrics").strong().size(14.0));
                        ui.add_space(6.0);
                        ui.label(format!("📋 Total Tasks: {}", project.tasks.len()));
                        let critical = project.tasks.iter().filter(|t| t.is_critical && !t.is_summary).count();
                        ui.label(format!("🚨 Critical Path Tasks: {}", critical));
                        let milestones = project.tasks.iter().filter(|t| t.is_milestone).count();
                        ui.label(format!("🏁 Milestones: {}", milestones));
                        let resources = project.resources.len();
                        ui.label(format!("👥 Resources Defined: {}", resources));
                        let total_cost: f32 = project.tasks.iter().map(|t| t.cost).sum();
                        ui.label(format!("💵 Total Project Cost: ${:.0}", total_cost));
                    });
                });
            });

        ui.add_space(20.0);
        ui.horizontal(|ui| {
            if ui.button(egui::RichText::new("📂 Open Another Project (Windows Explorer)...").size(14.0)).clicked() {
                self.open_explorer_dialog(false);
            }
            if ui.button(egui::RichText::new("💾 Save As...").size(14.0)).clicked() {
                self.open_explorer_dialog(true);
            }
        });
    }

    /// Backstage: New Project Templates
    fn render_backstage_new(&mut self, ui: &mut Ui, project: &mut Project) {
        ui.heading("New Project");
        ui.label(egui::RichText::new("Start from a blank project or a Microsoft Project template").color(Color32::GRAY));
        ui.add_space(16.0);

        ui.horizontal_wrapped(|ui| {
            // Template 1: Blank Project
            if self.render_template_card(ui, "📄 Blank Project", "Create a clean, empty project schedule ready for custom tasks.") {
                *project = Project::new("New Blank Project", chrono::Local::now().date_naive());
                Scheduler::recalculate(project);
                self.status_message = Some(("Created new blank project.".into(), false));
            }

            ui.add_space(16.0);

            // Template 2: Software Development Plan
            if self.render_template_card(ui, "💻 Enterprise Software Plan", "Full 23-task agile cloud migration with CPM, resources, and baselines.") {
                *project = Project::create_sample_software_project();
                Scheduler::recalculate(project);
                self.status_message = Some(("Loaded Enterprise Software Development Plan template.".into(), false));
            }

            ui.add_space(16.0);

            // Template 3: Commercial Construction
            if self.render_template_card(ui, "🏗️ Construction & Engineering", "8-phase foundation, structural framing, MEP, and finishes schedule.") {
                *project = Project::create_sample_construction_project();
                Scheduler::recalculate(project);
                self.status_message = Some(("Loaded Commercial Construction schedule template.".into(), false));
            }
        });
    }

    fn render_template_card(&self, ui: &mut Ui, title: &str, desc: &str) -> bool {
        let is_dark = ui.visuals().dark_mode;
        let card_bg = if is_dark { Color32::from_rgb(26, 30, 40) } else { Color32::from_rgb(250, 252, 255) };
        let border_c = if is_dark { Color32::from_rgb(45, 52, 68) } else { Color32::from_rgb(215, 222, 235) };

        let mut clicked = false;
        egui::Frame::none()
            .fill(card_bg)
            .stroke(Stroke::new(1.0_f32, border_c))
            .rounding(6.0)
            .inner_margin(16.0)
            .show(ui, |ui| {
                ui.set_width(220.0);
                ui.set_height(140.0);
                ui.label(egui::RichText::new(title).strong().size(15.0));
                ui.add_space(6.0);
                ui.label(egui::RichText::new(desc).size(11.0).color(Color32::GRAY));
                ui.add_space(12.0);
                if ui.button(egui::RichText::new("Create").strong()).clicked() {
                    clicked = true;
                }
            });
        clicked
    }

    /// Backstage: Open Project (untitled2)
    fn render_backstage_open(&mut self, ui: &mut Ui, project: &mut Project) {
        ui.heading("Open Project");
        ui.label(egui::RichText::new("Open recent project files or browse your computer using Windows Explorer").color(Color32::GRAY));
        ui.add_space(16.0);

        // Big Prominent "Browse" Button that opens Windows Explorer Pop-up Window
        let is_dark = ui.visuals().dark_mode;
        let browse_bg = if is_dark { Color32::from_rgb(30, 70, 50) } else { Color32::from_rgb(230, 246, 236) };
        let browse_border = if is_dark { Color32::from_rgb(45, 120, 80) } else { Color32::from_rgb(16, 124, 65) };

        egui::Frame::none()
            .fill(browse_bg)
            .stroke(Stroke::new(1.5_f32, browse_border))
            .rounding(6.0)
            .inner_margin(14.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("📁").size(32.0));
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("Browse This PC (Windows Explorer)").strong().size(16.0));
                        ui.label(egui::RichText::new("Open standard Windows Explorer file chooser to locate any .mpp, .xml, .json, or .csv project").size(11.0).color(Color32::GRAY));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(egui::RichText::new("Browse...").strong().size(14.0)).clicked() {
                            self.open_explorer_dialog(false);
                        }
                    });
                });
            });

        ui.add_space(20.0);

        // Recent Projects Section
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Recent Projects").strong().size(15.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("🔄 Refresh List").clicked() {
                    self.scan_directories();
                }
            });
        });

        ui.add_space(6.0);

        // Search recent projects
        ui.horizontal(|ui| {
            ui.label("🔍");
            ui.add(egui::TextEdit::singleline(&mut self.search_query).hint_text("Filter recent projects...").desired_width(320.0));
        });

        ui.add_space(8.0);

        // List of Recent Projects
        let query = self.search_query.to_lowercase();
        egui::ScrollArea::vertical()
            .id_salt("backstage_recent_scroll")
            .max_height(340.0)
            .show(ui, |ui| {
                // First show dynamic recent files
                let mut displayed_count = 0;
                for recent in self.recent_files.clone() {
                    if !query.is_empty() && !recent.filename.to_lowercase().contains(&query) && !recent.path.to_string_lossy().to_lowercase().contains(&query) {
                        continue;
                    }
                    displayed_count += 1;
                    self.render_recent_project_row(ui, project, &recent.filename, &recent.path, recent.format, &recent.last_opened);
                }

                // Also list discovered files if not already in recent
                for disc in self.discovered_files.clone() {
                    if self.recent_files.iter().any(|r| r.path == disc.full_path) {
                        continue;
                    }
                    if !query.is_empty() && !disc.filename.to_lowercase().contains(&query) && !disc.relative_path.to_lowercase().contains(&query) {
                        continue;
                    }
                    displayed_count += 1;
                    self.render_recent_project_row(ui, project, &disc.filename, &disc.full_path, disc.format, &disc.modified_str);
                }

                if displayed_count == 0 {
                    ui.label(egui::RichText::new("No matching project files found. Click 'Browse...' above to find files on your computer.").italics().color(Color32::GRAY));
                }
            });
    }

    fn render_recent_project_row(&mut self, ui: &mut Ui, project: &mut Project, name: &str, path: &Path, format: ExportFormat, date_str: &str) {
        let is_dark = ui.visuals().dark_mode;
        let row_bg = if is_dark { Color32::from_rgb(24, 28, 36) } else { Color32::from_rgb(250, 252, 255) };
        let border_c = if is_dark { Color32::from_rgb(38, 44, 58) } else { Color32::from_rgb(230, 235, 245) };

        egui::Frame::none()
            .fill(row_bg)
            .stroke(Stroke::new(1.0_f32, border_c))
            .rounding(4.0)
            .inner_margin(8.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let icon = match format {
                        ExportFormat::Mpp => "📊",
                        ExportFormat::Xml => "📑",
                        ExportFormat::Json => "📋",
                        ExportFormat::Csv => "📈",
                        ExportFormat::Markdown => "📄",
                    };
                    ui.label(egui::RichText::new(icon).size(18.0));
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new(name).strong().size(13.0));
                        ui.label(egui::RichText::new(path.to_string_lossy().to_string()).size(10.0).color(Color32::GRAY));
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(egui::RichText::new("Open").strong().color(Color32::from_rgb(45, 140, 240))).clicked() {
                            Self::load_file_into_project(path, format, project, &mut self.status_message);
                            self.add_recent_file(path, format);
                        }
                        ui.label(egui::RichText::new(date_str).size(11.0).color(Color32::GRAY));
                    });
                });
            });
        ui.add_space(4.0);
    }

    /// Backstage: Save
    fn render_backstage_save(&mut self, ui: &mut Ui, project: &Project) {
        ui.heading("Save Project");
        ui.label(egui::RichText::new("Save changes to the current file").color(Color32::GRAY));
        ui.add_space(16.0);

        let cur_target = self.current_directory.join(&self.selected_file_name);
        ui.label(format!("Target File: {}", cur_target.display()));
        ui.add_space(10.0);

        if ui.button(egui::RichText::new("💾 Save Now").strong().size(14.0)).clicked() {
            let csv = project.export_excel_csv();
            let dest = cur_target.with_extension("csv");
            if let Ok(mut f) = File::create(&dest) {
                let _ = f.write_all(csv.as_bytes());
                self.status_message = Some((format!("Project saved successfully to: {}", dest.display()), false));
            }
        }
        ui.add_space(12.0);
        if ui.button("Browse to Save in Different Folder...").clicked() {
            self.open_explorer_dialog(true);
        }
    }

    /// Backstage: Save As
    fn render_backstage_save_as(&mut self, ui: &mut Ui, _project: &Project) {
        ui.heading("Save As");
        ui.label(egui::RichText::new("Save a copy of your project with a new name or format").color(Color32::GRAY));
        ui.add_space(16.0);

        // Big Browse Button
        egui::Frame::none()
            .fill(if ui.visuals().dark_mode { Color32::from_rgb(30, 40, 60) } else { Color32::from_rgb(240, 245, 255) })
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(45, 140, 240)))
            .rounding(6.0)
            .inner_margin(14.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("💾").size(32.0));
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("Browse Folder & Save (Windows Explorer)").strong().size(16.0));
                        ui.label(egui::RichText::new("Pick destination directory and custom filename via Windows Explorer").size(11.0).color(Color32::GRAY));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(egui::RichText::new("Browse...").strong().size(14.0)).clicked() {
                            self.open_explorer_dialog(true);
                        }
                    });
                });
            });
    }

    /// Backstage: Export
    fn render_backstage_export(&mut self, ui: &mut Ui, project: &Project) {
        ui.heading("Export Project");
        ui.label(egui::RichText::new("Export your project schedule to Excel, XML, JSON, or text").color(Color32::GRAY));
        ui.add_space(16.0);

        ui.horizontal(|ui| {
            if ui.button(egui::RichText::new("📗 Export to Excel (CSV)").strong().size(13.0)).clicked() {
                self.current_format = ExportFormat::Csv;
                self.exported_text_preview = project.export_excel_csv();
                self.status_message = Some(("Generated Excel CSV export preview below.".into(), false));
            }
            if ui.button(egui::RichText::new("📑 Export as MS Project XML").size(13.0)).clicked() {
                self.current_format = ExportFormat::Xml;
                self.exported_text_preview = MppHandler::export_xml(project);
                self.status_message = Some(("Generated MS Project XML export preview below.".into(), false));
            }
            if ui.button(egui::RichText::new("📋 Export as Gantt JSON").size(13.0)).clicked() {
                self.current_format = ExportFormat::Json;
                match MppHandler::export_gantt_json(project) {
                    Ok(json) => {
                        self.exported_text_preview = json;
                        self.status_message = Some(("Generated Gantt JSON export preview below.".into(), false));
                    }
                    Err(e) => {
                        self.status_message = Some((format!("Export JSON failed: {}", e), true));
                    }
                }
            }
        });

        ui.add_space(12.0);

        if !self.exported_text_preview.is_empty() {
            ui.horizontal(|ui| {
                if ui.button("💾 Save Preview to File...").clicked() {
                    self.open_explorer_dialog(true);
                }
                ui.label(format!("Format: {:?} | Characters: {}", self.current_format, self.exported_text_preview.len()));
            });
            ui.add_space(6.0);
            egui::ScrollArea::both()
                .id_salt("export_preview_scroll")
                .max_height(320.0)
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.exported_text_preview)
                            .font(egui::TextStyle::Monospace)
                            .desired_width(f32::INFINITY)
                            .desired_rows(14),
                    );
                });
        }
    }

    /// Renders the Windows Explorer Pop-up Window (untitled1)
    pub fn render_explorer_window(&mut self, ctx: &egui::Context, project: &mut Project) {
        if !self.show_explorer_window {
            return;
        }

        let is_save = self.explorer_is_save_mode;
        let title = if is_save { "Save As" } else { "Open" };

        let mut is_open = true;
        egui::Window::new(egui::RichText::new(format!("📁 {}", title)).strong())
            .open(&mut is_open)
            .default_size([860.0, 530.0])
            .min_size([700.0, 420.0])
            .collapsible(false)
            .resizable(true)
            .show(ctx, |ui| {
                let is_dark = ui.visuals().dark_mode;
                let toolbar_bg = if is_dark { Color32::from_rgb(26, 30, 38) } else { Color32::from_rgb(243, 244, 246) };
                let address_bg = if is_dark { Color32::from_rgb(18, 20, 26) } else { Color32::WHITE };
                let sidebar_bg = if is_dark { Color32::from_rgb(22, 25, 32) } else { Color32::from_rgb(248, 249, 251) };

                // --- 1. WINDOWS EXPLORER TOP NAVIGATION & ADDRESS BAR ---
                egui::Frame::none()
                    .fill(toolbar_bg)
                    .inner_margin(6.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            // Back, Forward, Up buttons
                            let can_back = !self.folder_history_back.is_empty();
                            if ui.add_enabled(can_back, egui::Button::new("⬅").frame(false)).on_hover_text("Back").clicked() {
                                self.navigate_back();
                            }
                            let can_fwd = !self.folder_history_forward.is_empty();
                            if ui.add_enabled(can_fwd, egui::Button::new("➡").frame(false)).on_hover_text("Forward").clicked() {
                                self.navigate_forward();
                            }
                            if ui.button("⬆").on_hover_text("Up to parent folder (..)").clicked() {
                                self.navigate_up();
                            }

                            ui.separator();

                            // Address / Breadcrumb Bar
                            ui.label("📁");
                            let addr_res = ui.add(
                                egui::TextEdit::singleline(&mut self.current_dir_text)
                                    .desired_width(ui.available_width() - 210.0),
                            );
                            if addr_res.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                let target_path = PathBuf::from(&self.current_dir_text);
                                self.navigate_to(target_path);
                            }

                            if ui.button("Go").clicked() {
                                let target_path = PathBuf::from(&self.current_dir_text);
                                self.navigate_to(target_path);
                            }

                            if ui.button("🔄").on_hover_text("Refresh").clicked() {
                                self.refresh_current_directory();
                            }

                            ui.separator();

                            // Search bar on top-right
                            ui.label("🔍");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.search_query)
                                    .hint_text("Search...")
                                    .desired_width(120.0),
                            );
                        });
                    });

                ui.add_space(4.0);

                // --- 2. MAIN BODY: LEFT QUICK ACCESS PANE + RIGHT FILE TABLE ---
                let available_h = ui.available_height() - 76.0;

                ui.horizontal(|ui| {
                    // Left Quick Access & This PC Pane (~180px)
                    egui::Frame::none()
                        .fill(sidebar_bg)
                        .stroke(Stroke::new(1.0_f32, if is_dark { Color32::from_rgb(38, 42, 54) } else { Color32::from_rgb(225, 230, 240) }))
                        .rounding(4.0)
                        .inner_margin(8.0)
                        .show(ui, |ui| {
                            ui.set_width(170.0);
                            ui.set_height(available_h);

                            egui::ScrollArea::vertical()
                                .id_salt("explorer_sidebar_scroll")
                                .show(ui, |ui| {
                                    ui.label(egui::RichText::new("⭐ Quick access").strong().size(12.0));
                                    ui.add_space(4.0);

                                    // Desktop, Documents, Downloads shortcuts
                                    if let Some(user_dirs) = std::env::var_os("USERPROFILE") {
                                        let base = PathBuf::from(user_dirs);
                                        let desktop = base.join("Desktop");
                                        let docs = base.join("Documents");
                                        let downloads = base.join("Downloads");

                                        if ui.selectable_label(self.current_directory == desktop, "🖥️ Desktop").clicked() {
                                            self.navigate_to(desktop);
                                        }
                                        if ui.selectable_label(self.current_directory == docs, "📄 Documents").clicked() {
                                            self.navigate_to(docs);
                                        }
                                        if ui.selectable_label(self.current_directory == downloads, "📥 Downloads").clicked() {
                                            self.navigate_to(downloads);
                                        }
                                    }

                                    let ws_path = PathBuf::from(".");
                                    if ui.selectable_label(self.current_directory == ws_path, "📁 Workspace Root").clicked() {
                                        self.navigate_to(ws_path);
                                    }
                                    let app_path = PathBuf::from("app");
                                    if ui.selectable_label(self.current_directory == app_path, "📦 App Folder").clicked() {
                                        self.navigate_to(app_path);
                                    }

                                    ui.add_space(10.0);
                                    ui.separator();
                                    ui.add_space(6.0);

                                    ui.label(egui::RichText::new("💻 This PC").strong().size(12.0));
                                    ui.add_space(4.0);

                                    for drive in ["C:\\", "D:\\", "E:\\"] {
                                        let drive_path = PathBuf::from(drive);
                                        if drive_path.exists() {
                                            let label = format!("💽 Local Disk ({})", &drive[0..2]);
                                            if ui.selectable_label(self.current_directory == drive_path, label).clicked() {
                                                self.navigate_to(drive_path);
                                            }
                                        }
                                    }
                                });
                        });

                    ui.separator();

                    // Right File & Folder Listing Pane
                    ui.vertical(|ui| {
                        ui.set_height(available_h);

                        // Windows Explorer Column Headers
                        ui.horizontal(|ui| {
                            ui.add_sized([260.0, 20.0], egui::Label::new(egui::RichText::new("Name").strong()));
                            ui.add_sized([130.0, 20.0], egui::Label::new(egui::RichText::new("Date modified").strong()));
                            ui.add_sized([130.0, 20.0], egui::Label::new(egui::RichText::new("Type").strong()));
                            ui.add_sized([70.0, 20.0], egui::Label::new(egui::RichText::new("Size").strong()));
                        });
                        ui.separator();

                        let query = self.search_query.to_lowercase();

                        egui::ScrollArea::vertical()
                            .id_salt("explorer_file_list_scroll")
                            .show(ui, |ui| {
                                let mut nav_into: Option<PathBuf> = None;
                                let mut file_double_clicked: Option<DiscoveredFile> = None;

                                // 1. Render Subfolders
                                for folder in &self.subdirectories {
                                    if !query.is_empty() && !folder.name.to_lowercase().contains(&query) {
                                        continue;
                                    }

                                    let is_sel = false;
                                    ui.horizontal(|ui| {
                                        let res = ui.add_sized(
                                            [260.0, 20.0],
                                            egui::SelectableLabel::new(is_sel, format!("📁 {}", folder.name)),
                                        );

                                        if res.double_clicked() || res.clicked() {
                                            nav_into = Some(folder.path.clone());
                                        }

                                        ui.add_sized([130.0, 20.0], egui::Label::new("-"));
                                        ui.add_sized([130.0, 20.0], egui::Label::new("File folder"));
                                        ui.add_sized([70.0, 20.0], egui::Label::new(""));
                                    });
                                }

                                // 2. Render Files (filtered by mode and search query)
                                for file in &self.current_files {
                                    if !query.is_empty() && !file.filename.to_lowercase().contains(&query) {
                                        continue;
                                    }

                                    // Filter by file_filter_mode
                                    let match_filter = match self.file_filter_mode {
                                        0 => true, // All Project files
                                        1 => file.format == ExportFormat::Mpp,
                                        2 => file.format == ExportFormat::Xml,
                                        3 => file.format == ExportFormat::Json,
                                        4 => file.format == ExportFormat::Csv,
                                        _ => true,
                                    };
                                    if !match_filter {
                                        continue;
                                    }

                                    let is_sel = self.selected_file_name == file.filename;
                                    let icon = match file.format {
                                        ExportFormat::Mpp => "📊",
                                        ExportFormat::Xml => "📑",
                                        ExportFormat::Json => "📋",
                                        ExportFormat::Csv => "📈",
                                        ExportFormat::Markdown => "📄",
                                    };
                                    let type_desc = match file.format {
                                        ExportFormat::Mpp => "Microsoft Project Document",
                                        ExportFormat::Xml => "XML Project File",
                                        ExportFormat::Json => "Gantt JSON File",
                                        ExportFormat::Csv => "CSV Spreadsheet",
                                        ExportFormat::Markdown => "Markdown File",
                                    };

                                    ui.horizontal(|ui| {
                                        let res = ui.add_sized(
                                            [260.0, 20.0],
                                            egui::SelectableLabel::new(is_sel, format!("{} {}", icon, file.filename)),
                                        );

                                        if res.clicked() {
                                            self.selected_file_name = file.filename.clone();
                                        }
                                        if res.double_clicked() {
                                            self.selected_file_name = file.filename.clone();
                                            file_double_clicked = Some(file.clone());
                                        }

                                        ui.add_sized([130.0, 20.0], egui::Label::new(&file.modified_str));
                                        ui.add_sized([130.0, 20.0], egui::Label::new(type_desc));
                                        ui.add_sized([70.0, 20.0], egui::Label::new(Self::format_size(file.size_bytes)));
                                    });
                                }

                                if let Some(target) = nav_into {
                                    self.navigate_to(target);
                                }

                                if let Some(target_file) = file_double_clicked {
                                    Self::load_file_into_project(&target_file.full_path, target_file.format, project, &mut self.status_message);
                                    self.add_recent_file(&target_file.full_path, target_file.format);
                                    self.show_explorer_window = false;
                                }
                            });
                    });
                });

                ui.separator();

                // --- 3. BOTTOM CONTROLS: FILE NAME, FILTER COMBO, OPEN / CANCEL BUTTONS ---
                ui.horizontal(|ui| {
                    ui.label("File name:");
                    ui.add(egui::TextEdit::singleline(&mut self.selected_file_name).desired_width(ui.available_width() - 220.0));

                    let action_label = if is_save { "💾 Save" } else { "Open" };
                    if ui.button(egui::RichText::new(action_label).strong()).clicked() {
                        let target_path = self.current_directory.join(&self.selected_file_name);
                        if is_save {
                            // Save mode
                            let csv = project.export_excel_csv();
                            if let Ok(mut f) = File::create(&target_path) {
                                let _ = f.write_all(csv.as_bytes());
                                self.status_message = Some((format!("Saved to {}", target_path.display()), false));
                            }
                            self.show_explorer_window = false;
                        } else {
                            // Open mode
                            let ext = target_path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
                            let fmt = match ext.as_str() {
                                "xml" => ExportFormat::Xml,
                                "json" => ExportFormat::Json,
                                "csv" => ExportFormat::Csv,
                                _ => ExportFormat::Mpp,
                            };
                            Self::load_file_into_project(&target_path, fmt, project, &mut self.status_message);
                            self.add_recent_file(&target_path, fmt);
                            self.show_explorer_window = false;
                        }
                    }

                    if ui.button("Cancel").clicked() {
                        self.show_explorer_window = false;
                    }
                });

                ui.horizontal(|ui| {
                    ui.label("Files of type:");
                    let filter_labels = [
                        "All Project Files (*.mpp, *.xml, *.json, *.csv)",
                        "Microsoft Project Files (*.mpp)",
                        "XML Project Files (*.xml)",
                        "Gantt JSON Files (*.json)",
                        "CSV Spreadsheets (*.csv)",
                        "All Files (*.*)",
                    ];

                    egui::ComboBox::from_id_salt("explorer_type_filter")
                        .width(360.0)
                        .selected_text(filter_labels[self.file_filter_mode])
                        .show_ui(ui, |ui| {
                            for (idx, lbl) in filter_labels.iter().enumerate() {
                                ui.selectable_value(&mut self.file_filter_mode, idx, *lbl);
                            }
                        });
                });
            });

        if !is_open {
            self.show_explorer_window = false;
        }
    }

    fn format_size(bytes: u64) -> String {
        if bytes == 0 {
            return "-".into();
        }
        if bytes < 1024 {
            return format!("{} B", bytes);
        }
        if bytes < 1024 * 1024 {
            return format!("{:.0} KB", bytes as f64 / 1024.0);
        }
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dialog_scan_and_search_and_load_project_management_plan() {
        let mut dialog = ExportDialog::default();
        dialog.scan_directories();

        // 1. Verify file discovery
        let found = dialog
            .discovered_files
            .iter()
            .find(|f| f.filename.eq_ignore_ascii_case("ProjectManagementPlan.mpp"));
        assert!(
            found.is_some(),
            "Expected ProjectManagementPlan.mpp to be found during scan, found: {:?}",
            dialog.discovered_files
        );

        let target_file = found.unwrap().clone();
        assert_eq!(target_file.format, ExportFormat::Mpp);

        // 2. Test search filter functionality
        dialog.search_query = "projectmanagement".into();
        let matches: Vec<&DiscoveredFile> = dialog
            .discovered_files
            .iter()
            .filter(|f| {
                let q = dialog.search_query.to_lowercase();
                f.filename.to_lowercase().contains(&q) || f.relative_path.to_lowercase().contains(&q)
            })
            .collect();

        assert!(
            !matches.is_empty(),
            "Search query 'projectmanagement' should match ProjectManagementPlan.mpp"
        );
        assert_eq!(matches[0].filename, "ProjectManagementPlan.mpp");

        // 3. Test loading through the dialog loader
        let mut project = Project::default();
        ExportDialog::load_file_into_project(
            &target_file.full_path,
            target_file.format,
            &mut project,
            &mut dialog.status_message,
        );

        assert_eq!(project.tasks.len(), 61, "Loaded project should have 61 tasks");
        assert!(
            dialog.status_message.is_some(),
            "Status message should be populated"
        );
        let (msg, is_error) = dialog.status_message.as_ref().unwrap();
        assert!(!is_error, "Loading should succeed without error, got: {}", msg);
        assert!(
            msg.contains("61 tasks"),
            "Status message should confirm 61 tasks loaded: {}",
            msg
        );
    }
}
