use crate::model::{CalendarException, Project};
use crate::scheduling::Scheduler;
use chrono::NaiveDate;
use eframe::egui::{self, Ui};

pub struct CalendarSettingsView {
    pub new_exception_name: String,
    pub new_exception_year: i32,
    pub new_exception_month: u32,
    pub new_exception_day: u32,
    pub new_exception_is_working: bool,
}

impl Default for CalendarSettingsView {
    fn default() -> Self {
        Self {
            new_exception_name: "Holiday".into(),
            new_exception_year: 2025,
            new_exception_month: 1,
            new_exception_day: 1,
            new_exception_is_working: false,
        }
    }
}

impl CalendarSettingsView {
    pub fn ui(&mut self, ui: &mut Ui, project: &mut Project) {
        ui.heading("Project Calendar & Working Time Configuration");
        ui.label("Configure work shifts and calendar exceptions derived from WINPROJ TBkndCalTimeMap / FUN_140206f60");
        ui.separator();

        let mut changed = false;

        ui.group(|ui| {
            ui.label(egui::RichText::new("Base Working Days of Week").strong());
            ui.horizontal(|ui| {
                let days = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
                for i in 0..7 {
                    if ui.checkbox(&mut project.calendar.work_days[i], days[i]).changed() {
                        changed = true;
                    }
                }
            });

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label("Work Hours Per Day:");
                if ui.add(egui::DragValue::new(&mut project.calendar.work_hours_per_day).speed(0.5).range(1.0..=24.0).suffix(" hrs")).changed() {
                    changed = true;
                }
                ui.label("(Default: 8.0 hours = 480 minutes = 4800 deciminutes)");
            });
        });

        ui.add_space(12.0);

        ui.group(|ui| {
            ui.label(egui::RichText::new("Calendar Exceptions & Holidays (Non-Working Periods)").strong());
            ui.label("Exceptions override standard weekly working schedules (handled by FUN_140207c30 exception lookup).");

            ui.horizontal(|ui| {
                ui.label("Add Exception:");
                ui.add(egui::TextEdit::singleline(&mut self.new_exception_name).hint_text("Holiday Name").desired_width(140.0));
                ui.add(egui::DragValue::new(&mut self.new_exception_year).range(2000..=2050).prefix("Y: "));
                ui.add(egui::DragValue::new(&mut self.new_exception_month).range(1..=12).prefix("M: "));
                ui.add(egui::DragValue::new(&mut self.new_exception_day).range(1..=31).prefix("D: "));
                ui.checkbox(&mut self.new_exception_is_working, "Is Working?");

                if ui.button("➕ Add Date").clicked() {
                    if let Some(date) = NaiveDate::from_ymd_opt(self.new_exception_year, self.new_exception_month, self.new_exception_day) {
                        project.calendar.exceptions.push(CalendarException {
                            date,
                            name: self.new_exception_name.clone(),
                            is_working: self.new_exception_is_working,
                        });
                        changed = true;
                    }
                }
            });

            ui.add_space(8.0);

            let mut to_remove = None;
            egui::Grid::new("exceptions_grid")
                .striped(true)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    ui.label(egui::RichText::new("Date").strong());
                    ui.label(egui::RichText::new("Name").strong());
                    ui.label(egui::RichText::new("Working?").strong());
                    ui.label(egui::RichText::new("Action").strong());
                    ui.end_row();

                    for (idx, exc) in project.calendar.exceptions.iter().enumerate() {
                        ui.label(exc.date.format("%Y-%m-%d").to_string());
                        ui.label(&exc.name);
                        ui.label(if exc.is_working { "Yes (Custom Shift)" } else { "No (Holiday)" });
                        if ui.button("🗑 Remove").clicked() {
                            to_remove = Some(idx);
                        }
                        ui.end_row();
                    }
                });

            if let Some(idx) = to_remove {
                project.calendar.exceptions.remove(idx);
                changed = true;
            }
        });

        if changed {
            Scheduler::recalculate(project);
        }
    }
}
