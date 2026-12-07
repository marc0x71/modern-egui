//! Demonstrates the [`UiLayouts`] helpers: `halign` and `hdistribute`.
//!
//! Run with:
//!
//! ```sh
//! cargo run --example layouts
//! ```

use eframe::egui::{self, Align, Layout, ThemePreference};

use egui_phosphor::regular as ph;

use modern_egui::prelude::*;
use modern_egui::theme;

fn main() -> eframe::Result {
    let title = "Modern egui — Layouts";

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(title)
            .with_inner_size([560.0, 720.0])
            .with_min_inner_size([420.0, 480.0]),
        ..Default::default()
    };

    eframe::run_native(
        title,
        options,
        Box::new(|cc| Ok(Box::new(LayoutApp::new(cc)))),
    )
}

#[derive(Default)]
struct LayoutApp {
    /// Shared state handed to the `hdistribute` items in the last section.
    autosave: bool,
}

impl LayoutApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut fonts = egui::FontDefinitions::default();
        egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
        cc.egui_ctx.set_fonts(fonts);

        theme::apply(&cc.egui_ctx);
        cc.egui_ctx.set_theme(ThemePreference::Dark);
        Self::default()
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.app_title("UiLayouts");
                ui.muted_label("`halign` and `hdistribute`: helpers for horizontal rows.");
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let current = ui.ctx().theme();

                if ui
                    .selectable_label(current == egui::Theme::Dark, (ph::MOON, "Dark"))
                    .clicked()
                {
                    ui.ctx().set_theme(ThemePreference::Dark);
                }

                if ui
                    .selectable_label(current == egui::Theme::Light, (ph::SUN, "Light"))
                    .clicked()
                {
                    ui.ctx().set_theme(ThemePreference::Light);
                }
            });
        });
    }

    /// `halign`: place a whole row of widgets at the start, center or end of
    /// the available width.
    fn halign_section(&mut self, ui: &mut egui::Ui) {
        ui.card(|ui| {
            ui.set_min_width(ui.available_width());

            ui.card_title("halign");
            ui.muted_label("Aligns a row of widgets to the left, center or right.");
            ui.space_group();

            // Spacing goes *between* the three rows, never after the last one:
            // a trailing space leaves the block "open" and egui flags it.
            for (index, (label, align)) in [
                ("Left", HAlign::Left),
                ("Center", HAlign::Center),
                ("Right", HAlign::Right),
            ]
            .into_iter()
            .enumerate()
            {
                if index > 0 {
                    ui.space_inline();
                }
                ui.metadata_label(label.to_uppercase());
                ui.halign(align, |ui| {
                    let _ = ui.primary_button((ph::FLOPPY_DISK, "Save"));
                    let _ = ui.ghost_button(ph::X);
                    let _ = ui.danger_button((ph::TRASH, "Delete"));
                });
            }
        });
    }

    /// `hdistribute`: the classic "text on the left, action on the right" row.
    fn hdistribute_action_section(&mut self, ui: &mut egui::Ui) {
        ui.card(|ui| {
            ui.set_min_width(ui.available_width());

            ui.card_title("hdistribute — label left, action right");
            ui.muted_label("Splits the free space between the items.");
            ui.space_group();

            ui.hdistribute(
                &mut (),
                HDistribution::new()
                    .left(|ui, _| {
                        ui.strong_label("Autosave");
                    })
                    .right(|ui, _| {
                        let _ = ui.primary_button((ph::FLOPPY_DISK, "Save now"));
                    }),
            );

            ui.space_inline();

            ui.hdistribute(
                &mut (),
                HDistribution::new()
                    .left(|ui, _| {
                        ui.strong_label("Connection");
                    })
                    .right(|ui, _| {
                        let _ = ui.danger_button((ph::WIFI_HIGH, "Disconnect"));
                    }),
            );
        });
    }

    /// `hdistribute`: three zones — left, center, right.
    fn hdistribute_zones_section(&mut self, ui: &mut egui::Ui) {
        ui.card(|ui| {
            ui.set_min_width(ui.available_width());

            ui.card_title("hdistribute — left | center | right");
            ui.muted_label("Each item is placed in its share of the row.");
            ui.space_group();

            ui.hdistribute(
                &mut (),
                HDistribution::new()
                    .left(|ui, _| {
                        let _ = ui.ghost_button((ph::ARROW_LEFT, "Back"));
                    })
                    .center(|ui, _| {
                        ui.strong_label("Step 2 of 3");
                    })
                    .right(|ui, _| {
                        let _ = ui.primary_button((ph::ARROW_RIGHT, "Next"));
                    }),
            );
        });
    }

    /// `hdistribute`: items sharing one piece of state.
    fn hdistribute_state_section(&mut self, ui: &mut egui::Ui) {
        ui.card(|ui| {
            ui.set_min_width(ui.available_width());

            ui.card_title("hdistribute — shared state");
            ui.muted_label("The same state is handed to every item, in turn.");
            ui.space_group();

            ui.hdistribute(
                &mut self.autosave,
                HDistribution::new()
                    .left(|ui, autosave| {
                        ui.checkbox(autosave, "Enable autosave");
                    })
                    .right(|ui, autosave| {
                        let (text, color) = if *autosave {
                            ("Active", TextColor::Success)
                        } else {
                            ("Inactive", TextColor::Muted)
                        };
                        ui.text_colored(text, TextSize::Md, color);
                    }),
            );
        });
    }
}

impl eframe::App for LayoutApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                self.header(ui);
                ui.space_page();

                self.halign_section(ui);
                ui.space_page();

                self.hdistribute_action_section(ui);
                ui.space_page();

                self.hdistribute_zones_section(ui);
                ui.space_page();

                self.hdistribute_state_section(ui);
            });
        });
    }
}
