use crate::model::{Project, Resource, ResourceType};
use eframe::egui::{self, Color32, Ui};

pub struct ResourcesView {
    pub selected_index: Option<usize>,
}

impl Default for ResourcesView {
    fn default() -> Self {
        Self { selected_index: None }
    }
}

impl ResourcesView {
    pub fn ui(&mut self, ui: &mut Ui, project: &mut Project) {
        ui.horizontal(|ui| {
            if ui.button("➕ Add Resource").clicked() {
                let id = project.next_resource_id();
                let r = Resource::new(id, format!("Resource {}", id), 100.0);
                project.resources.push(r);
                self.selected_index = Some(project.resources.len() - 1);
            }

            let has_selection = self.selected_index.is_some() && self.selected_index.unwrap() < project.resources.len();
            if ui.add_enabled(has_selection, egui::Button::new("🗑 Delete Resource").fill(Color32::from_rgb(180, 40, 40))).clicked() {
                if let Some(idx) = self.selected_index {
                    if idx < project.resources.len() {
                        project.resources.remove(idx);
                        self.selected_index = None;
                    }
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(format!("Total Resources: {}", project.resources.len()));
            });
        });
        ui.separator();

        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Grid::new("resources_grid")
                    .striped(true)
                    .spacing([12.0, 6.0])
                    .min_col_width(40.0)
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new("ID").strong());
                        ui.label(egui::RichText::new("Resource Name").strong());
                        ui.label(egui::RichText::new("Initials").strong());
                        ui.label(egui::RichText::new("Type").strong());
                        ui.label(egui::RichText::new("Max Units %").strong());
                        ui.label(egui::RichText::new("Std Rate ($/hr)").strong());
                        ui.label(egui::RichText::new("Group / Department").strong());
                        ui.end_row();

                        for idx in 0..project.resources.len() {
                            let is_selected = self.selected_index == Some(idx);
                            let r = &mut project.resources[idx];

                            if ui.selectable_label(is_selected, format!("{}", r.id)).clicked() {
                                self.selected_index = Some(idx);
                            }

                            ui.add(egui::TextEdit::singleline(&mut r.name).desired_width(180.0));
                            ui.add(egui::TextEdit::singleline(&mut r.initials).desired_width(50.0));

                            // Type combo
                            let type_str = match r.res_type {
                                ResourceType::Work => "Work",
                                ResourceType::Material => "Material",
                                ResourceType::Cost => "Cost",
                            };
                            egui::ComboBox::from_id_salt(format!("res_type_{}", r.id))
                                .selected_text(type_str)
                                .width(90.0)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut r.res_type, ResourceType::Work, "Work");
                                    ui.selectable_value(&mut r.res_type, ResourceType::Material, "Material");
                                    ui.selectable_value(&mut r.res_type, ResourceType::Cost, "Cost");
                                });

                            let mut units = r.max_units * 100.0;
                            if ui.add(egui::DragValue::new(&mut units).speed(10.0).range(0.0..=1000.0).suffix("%")).changed() {
                                r.max_units = units / 100.0;
                            }

                            ui.add(egui::DragValue::new(&mut r.standard_rate).speed(5.0).range(0.0..=1000.0).prefix("$"));
                            ui.add(egui::TextEdit::singleline(&mut r.group).desired_width(120.0));

                            ui.end_row();
                        }
                    });
            });
    }
}
