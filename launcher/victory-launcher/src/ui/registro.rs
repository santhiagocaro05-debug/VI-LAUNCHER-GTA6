//! Registro: la última partida, con búsqueda y filtro de errores.

use eframe::egui;

use crate::{theme, widgets};

use super::App;
use launcher_core::i18n;

impl App {
    pub(crate) fn screen_registro(&mut self, ui: &mut egui::Ui) {
        ui.add_space((1.0 - self.page_enter_progress()) * 12.0);
        widgets::page_header(
            ui,
            i18n::tr("Registro"),
            i18n::tr("Lo que escribió el juego en la última partida (local/run/last.log)"),
        );

        widgets::sheet_frame().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.set_min_height(ui.available_height());

            let mut copy = false;
            let mut refresh = false;
            widgets::toolbar(
                ui,
                "registro",
                |ui| {
                    ui.label(theme::icon(theme::ICON_SEARCH, 15.0).color(theme::FAINT));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.log_filter)
                            .hint_text(i18n::tr("Buscar en el registro"))
                            .desired_width(240.0),
                    );
                    widgets::switch(ui, &mut self.log_errors, i18n::tr("sólo errores"));
                },
                |ui| {
                    if widgets::secondary(ui, i18n::tr("Abrir carpeta")).clicked() {
                        super::mantenimiento::open_folder(&self.port_dir.join("local/run"));
                    }
                    copy = widgets::secondary(
                        ui,
                        &format!("{}  {}", theme::ICON_COPY, i18n::tr("Copiar")),
                    )
                    .clicked();
                    refresh = widgets::secondary(
                        ui,
                        &format!("{}  {}", theme::ICON_REFRESH, i18n::tr("Refrescar")),
                    )
                    .clicked();
                },
            );
            if copy {
                ui.ctx().copy_text(self.filtered_view().join("\n"));
            }
            if refresh {
                self.reload_log();
            }
            ui.add_space(8.0);
            widgets::hairline(ui);
            ui.add_space(6.0);

            let view = self.filtered_view();
            let lines = view.len();
            let errors = view.iter().filter(|line| is_error(line)).count();
            widgets::stats_row(
                ui,
                &[
                    (
                        lines.to_string(),
                        i18n::tr("Líneas visibles"),
                        String::new(),
                    ),
                    (errors.to_string(), i18n::tr("Errores"), String::new()),
                ],
            );
            ui.add_space(6.0);
            widgets::hairline(ui);
            if lines == 0 {
                ui.add_space(20.0);
                ui.vertical_centered(|ui| {
                    ui.add_space(22.0);
                    ui.label(
                        theme::icon(theme::ICON_LOGS, 34.0)
                            .color(theme::ACCENT_HOVER.gamma_multiply(self.page_enter_progress())),
                    );
                    ui.add_space(10.0);
                    if self.log_text.is_empty() {
                        ui.label(theme::strong(
                            i18n::tr("Todavía no hay registro"),
                            theme::SECTION,
                        ));
                        widgets::nota(ui, i18n::tr("Aparecerá aquí después de jugar una vez."));
                    } else {
                        ui.label(theme::strong(
                            i18n::tr("Ninguna línea coincide con la búsqueda."),
                            theme::SECTION,
                        ));
                        widgets::nota(ui, i18n::tr("Prueba con otro filtro o limpia la búsqueda."));
                    }
                    ui.add_space(22.0);
                });
                return;
            }

            // Solo se pintan las filas visibles: los registros tienen miles.
            widgets::mono_log(
                ui,
                egui::ScrollArea::both()
                    .id_salt("registro")
                    .auto_shrink([false, false])
                    .stick_to_bottom(true),
                &self.log_view,
                |line| {
                    if is_error(line) {
                        theme::FAIL
                    } else {
                        theme::DIM
                    }
                },
            );
        });
    }

    /// Líneas filtradas; se recalculan solo si cambia la búsqueda o el log.
    fn filtered_view(&mut self) -> &Vec<String> {
        let key = (self.log_filter.trim().to_lowercase(), self.log_errors);
        if self.log_view_key.as_ref() != Some(&key) {
            self.log_view = self
                .log_text
                .lines()
                .filter(|line| {
                    (key.0.is_empty() || line.to_lowercase().contains(&key.0))
                        && (!key.1 || is_error(line))
                })
                .map(str::to_owned)
                .collect();
            self.log_view_key = Some(key);
        }
        &self.log_view
    }

    pub(crate) fn reload_log(&mut self) {
        let path = self.port_dir.join("local/run/last.log");
        let raw = std::fs::read_to_string(&path).unwrap_or_default();
        self.log_text = strip_ansi(&raw);
        self.log_view_key = None;
    }
}

/// Quita las secuencias de color ANSI (`ESC [ … letra`).
fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for c in chars.by_ref() {
                    if c.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

fn is_error(line: &str) -> bool {
    let line = line.to_lowercase();
    [
        "error",
        "failed",
        "panic",
        "not found",
        "no such",
        "denied",
        "unhandled",
        "fatal",
    ]
    .iter()
    .any(|needle| line.contains(needle))
}

#[cfg(test)]
mod tests {
    use super::strip_ansi;

    #[test]
    fn ansi_colors_are_removed() {
        assert_eq!(
            strip_ansi("\u{1b}[32mstats:\u{1b}[0m frame fps=60"),
            "stats: frame fps=60"
        );
    }
}
