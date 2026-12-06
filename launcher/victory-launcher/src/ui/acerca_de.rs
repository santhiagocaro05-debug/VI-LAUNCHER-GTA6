use std::time::Duration;

use eframe::egui::{self, RichText};

use launcher_core::i18n;

use crate::{theme, widgets};

use super::App;

impl App {
    pub(crate) fn screen_acerca_de(&self, ui: &mut egui::Ui) {
        let elapsed = self
            .acerca_since
            .map(|started| started.elapsed().as_secs_f32())
            .unwrap_or(1.0);
        let entrance = reveal(elapsed, 0.0, 0.72);
        if entrance < 1.0 {
            ui.ctx().request_repaint_after(Duration::from_millis(16));
        }

        widgets::page_header(ui, i18n::tr("Acerca de"), "VI LAUNCHER");
        ui.add_space(24.0 * entrance);
        widgets::glass_with(
            ui,
            theme::GLASS.gamma_multiply(entrance),
            theme::STROKE.gamma_multiply(entrance),
            32,
            |ui| {
                ui.set_min_height(470.0);
                ui.vertical_centered(|ui| {
                    ui.add_space(18.0);
                    if let Some(logo) = &self.brand_logo {
                        ui.add(
                            egui::Image::new(logo)
                                .fit_to_exact_size(egui::vec2(136.0, 136.0))
                                .tint(theme::TEXT.gamma_multiply(reveal(elapsed, 0.0, 0.42))),
                        );
                    }
                    ui.add_space(8.0);
                    ui.label(
                        theme::strong("Nexus Studios", theme::DISPLAY)
                            .color(theme::TEXT.gamma_multiply(reveal(elapsed, 0.0, 0.42))),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(i18n::tr("Creador de VI LAUNCHER"))
                            .size(theme::BODY)
                            .color(theme::DIM.gamma_multiply(reveal(elapsed, 0.08, 0.42))),
                    );
                    ui.add_space(18.0);
                    ui.label(
                        RichText::new(format!(
                            "{} {}",
                            i18n::tr("Versión"),
                            self.versions.launcher
                        ))
                        .size(theme::SECTION)
                        .color(theme::ACCENT_HOVER.gamma_multiply(reveal(elapsed, 0.16, 0.42))),
                    );
                    ui.add_space(28.0);
                    widgets::hairline(ui);
                    ui.add_space(20.0);
                    ui.label(
                        theme::strong(i18n::tr("Créditos"), theme::SECTION)
                            .color(theme::TEXT.gamma_multiply(reveal(elapsed, 0.24, 0.42))),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(i18n::tr("Diseño, desarrollo y soporte"))
                            .size(theme::BODY)
                            .color(theme::DIM.gamma_multiply(reveal(elapsed, 0.30, 0.42))),
                    );
                    ui.label(
                        RichText::new("Nexus Studios")
                            .size(theme::BODY)
                            .color(theme::TEXT.gamma_multiply(reveal(elapsed, 0.34, 0.42))),
                    );
                    ui.add_space(24.0);
                    ui.label(
                        RichText::new(i18n::tr("Discord oficial"))
                            .size(theme::NOTE)
                            .color(theme::FAINT.gamma_multiply(reveal(elapsed, 0.40, 0.42))),
                    );
                    ui.hyperlink_to(
                        RichText::new("discord.gg/SNdj93Mg5d")
                            .color(theme::ACCENT_HOVER.gamma_multiply(reveal(elapsed, 0.44, 0.42))),
                        "https://discord.gg/SNdj93Mg5d",
                    );
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new(i18n::tr("Web oficial"))
                            .size(theme::NOTE)
                            .color(theme::FAINT.gamma_multiply(reveal(elapsed, 0.50, 0.42))),
                    );
                    ui.hyperlink_to(
                        RichText::new("nexusmusic.cloud")
                            .color(theme::OCEAN.gamma_multiply(reveal(elapsed, 0.54, 0.42))),
                        "https://nexusmusic.cloud",
                    );
                    ui.add_space(20.0);
                });
            },
        );
    }
}

fn reveal(elapsed: f32, delay: f32, duration: f32) -> f32 {
    let linear = ((elapsed - delay) / duration).clamp(0.0, 1.0);
    1.0 - (1.0 - linear).powi(3)
}
