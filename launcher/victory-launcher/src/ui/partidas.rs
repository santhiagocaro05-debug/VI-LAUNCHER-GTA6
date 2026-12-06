//! Partidas: estado de los guardados. La exportación/importación llega en la
//! fase 4 del plan.

use std::path::{Path, PathBuf};

use eframe::egui::{self, RichText};

use crate::{theme, widgets};

use super::App;
use launcher_core::i18n;

#[derive(Clone)]
pub(crate) struct Saves {
    root: PathBuf,
    profiles: usize,
    bytes: u64,
    newest: Option<std::time::SystemTime>,
}

impl App {
    pub(crate) fn screen_partidas(&mut self, ui: &mut egui::Ui) {
        ui.add_space((1.0 - self.page_enter_progress()) * 12.0);
        widgets::page_header(
            ui,
            i18n::tr("Partidas"),
            i18n::tr("Tus guardados del juego, dentro de la carpeta del port"),
        );

        // Recorrer los guardados cuesta: como mucho cada 5 s.
        let stale = self
            .saves_at
            .is_none_or(|at| at.elapsed() > std::time::Duration::from_secs(5));
        if stale {
            self.saves = self.find_saves();
            self.saves_at = Some(std::time::Instant::now());
        }

        let Some(saves) = self.saves.clone() else {
            let mut go_home = false;
            widgets::glass_with(ui, theme::GLASS, theme::STROKE, 24, |ui| {
                ui.horizontal(|ui| {
                    widgets::status_badge(ui, 68.0, widgets::Mood::Idle);
                    ui.vertical(|ui| {
                        ui.label(theme::strong(
                            i18n::tr("Todavía no hay partidas"),
                            theme::SECTION,
                        ));
                        widgets::nota(
                            ui,
                            i18n::tr("Aparecerán aquí en cuanto guardes una partida en el juego."),
                        );
                        ui.add_space(8.0);
                        if widgets::secondary(ui, i18n::tr("Ir a Inicio")).clicked() {
                            go_home = true;
                        }
                    });
                });
            });
            if go_home {
                self.go(super::Screen::Inicio);
            }
            return;
        };

        widgets::section(ui, i18n::tr("Resumen de partidas"), |ui| {
            widgets::stats_row(
                ui,
                &[
                    (
                        saves.profiles.to_string(),
                        i18n::tr("Perfiles"),
                        String::new(),
                    ),
                    (human_size(saves.bytes), i18n::tr("Tamaño"), String::new()),
                    (
                        match saves.newest {
                            Some(t) => human_age(t),
                            None => "—".into(),
                        },
                        i18n::tr("Último guardado"),
                        String::new(),
                    ),
                ],
            );
            ui.add_space(12.0);
            widgets::hairline(ui);
            widgets::info_row(ui, i18n::tr("Carpeta"), |ui| {
                if widgets::secondary(
                    ui,
                    &format!("{}  {}", theme::ICON_FOLDER, i18n::tr("Abrir carpeta")),
                )
                .clicked()
                {
                    super::mantenimiento::open_folder(&saves.root);
                }
                ui.add(
                    egui::Label::new(
                        RichText::new(saves.root.display().to_string())
                            .monospace()
                            .size(theme::NOTE)
                            .color(theme::FAINT),
                    )
                    .truncate(),
                );
            });
            ui.add_space(10.0);
            widgets::notice(
                ui,
                widgets::Kind::Info,
                i18n::tr("Exportar e importar partidas llegará pronto: un .zip con copia automática antes de importar."),
            );
        });
    }

    fn find_saves(&self) -> Option<Saves> {
        let data = self.port_dir.join("local/data");
        let title = std::fs::read_dir(&data)
            .ok()?
            .flatten()
            .map(|e| e.path())
            .find(|p| p.join("saves").is_dir())?;
        let root = title.join("saves");

        let mut profiles = 0;
        let mut bytes = 0;
        let mut newest = None;
        for container in std::fs::read_dir(&root).ok()?.flatten() {
            for profile in std::fs::read_dir(container.path()).ok()?.flatten() {
                if !profile.path().is_dir() {
                    continue;
                }
                profiles += 1;
                walk(&profile.path(), &mut bytes, &mut newest);
            }
        }
        Some(Saves {
            root,
            profiles,
            bytes,
            newest,
        })
    }
}

fn walk(path: &Path, bytes: &mut u64, newest: &mut Option<std::time::SystemTime>) {
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                walk(&p, bytes, newest);
            } else if let Ok(meta) = entry.metadata() {
                *bytes += meta.len();
                if let Ok(modified) = meta.modified() {
                    if newest.map(|n| modified > n).unwrap_or(true) {
                        *newest = Some(modified);
                    }
                }
            }
        }
    }
}

fn human_size(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / 1024.0 / 1024.0)
    } else {
        format!("{:.0} KB", bytes as f64 / 1024.0)
    }
}

fn human_age(when: std::time::SystemTime) -> String {
    let Ok(age) = std::time::SystemTime::now().duration_since(when) else {
        return "ahora".into();
    };
    let mins = age.as_secs() / 60;
    if mins < 1 {
        "ahora".into()
    } else if mins < 60 {
        format!("hace {mins} min")
    } else if mins < 60 * 24 {
        format!("hace {} h", mins / 60)
    } else {
        format!("hace {} días", mins / 60 / 24)
    }
}
