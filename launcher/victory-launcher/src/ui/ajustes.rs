//! Ajustes: única fuente de verdad. Todo se guarda solo.

use eframe::egui::{self, RichText};

use launcher_core::{detect, i18n};

use crate::{theme, widgets};

use super::App;

impl App {
    pub(crate) fn screen_ajustes(&mut self, ui: &mut egui::Ui) {
        ui.add_space((1.0 - self.page_enter_progress()) * 12.0);
        let just_saved = self
            .saved_at
            .is_some_and(|at| at.elapsed() < std::time::Duration::from_secs(2));
        if just_saved {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(500));
        }
        widgets::page_header(
            ui,
            i18n::tr("Ajustes"),
            if self.save_due.is_some() {
                i18n::tr("Guardando…")
            } else if just_saved {
                i18n::tr("Guardado. Se aplica al próximo arranque del juego.")
            } else {
                i18n::tr("Se guardan solos y se aplican al próximo arranque del juego")
            },
        );

        let mut changed = false;

        if self.capturing_menu_key {
            let pressed = ui.input(|input| {
                input.events.iter().find_map(|event| match event {
                    egui::Event::Key {
                        key, pressed: true, ..
                    } => Some(*key),
                    _ => None,
                })
            });
            if let Some(key) = pressed {
                self.capturing_menu_key = false;
                if key == egui::Key::Escape {
                    // Cancelar sin cambiar la tecla.
                } else if let Some(name) = menu_key_from_egui(key) {
                    self.menu_key = name;
                    changed = true;
                } else {
                    self.say(
                        "esa tecla la usa el propio menú o no es válida; elige otra",
                        true,
                    );
                }
            }
        } else if self.capturing_zrox_key {
            let pressed = ui.input(|input| {
                input.events.iter().find_map(|event| match event {
                    egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } => Some((*key, *modifiers)),
                    _ => None,
                })
            });
            if let Some((key, modifiers)) = pressed {
                let plain = !(modifiers.ctrl || modifiers.shift || modifiers.alt);
                if key == egui::Key::Escape && plain {
                    self.capturing_zrox_key = false;
                } else if let Some(name) = zrox_key_from_egui(key, modifiers) {
                    self.zrox_key = name;
                    self.capturing_zrox_key = false;
                    changed = true;
                } else {
                    self.say(
                        "Z-ROX no admite esa tecla; usa letras, números, F1–F12, flechas o Espacio",
                        true,
                    );
                    self.capturing_zrox_key = false;
                }
            }
        }

        {
            {
                widgets::section(ui, i18n::tr("Juego"), |ui| {
                    widgets::setting_row(
                        ui,
                        "Carpeta del juego",
                        "la carpeta de datos del juego",
                        |ui| {
                            ui.horizontal(|ui| {
                                ui.monospace(
                                    self.game
                                        .as_ref()
                                        .map(|g| g.display().to_string())
                                        .unwrap_or_else(|| "sin elegir".into()),
                                );
                                if widgets::secondary(ui, i18n::tr("Cambiar…")).clicked() {
                                    self.choose_game();
                                }
                            });
                        },
                    );

                    widgets::setting_row(
                        ui,
                        "Perfil de consola",
                        "el plan de memoria del título",
                        |ui| {
                            let mut console = self.console.clone();
                            egui::ComboBox::from_id_salt("consola")
                                .selected_text(if console == "series-s" {
                                    "Series S"
                                } else {
                                    "Series X"
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut console,
                                        "series-x".into(),
                                        "Series X",
                                    );
                                    ui.selectable_value(
                                        &mut console,
                                        "series-s".into(),
                                        "Series S",
                                    );
                                });
                            if console != self.console {
                                self.console = console;
                                changed = true;
                            }
                        },
                    );

                    widgets::setting_row(
                        ui,
                        "Resolución de salida",
                        "VICTORY_OUTPUT (modos del título)",
                        |ui| {
                            egui::ComboBox::from_id_salt("resolucion")
                                .selected_text(output_label(&self.output))
                                .show_ui(ui, |ui| {
                                    for value in launcher_core::fsr::OUTPUTS {
                                        if ui
                                            .selectable_label(
                                                self.output == value,
                                                output_label(value),
                                            )
                                            .clicked()
                                        {
                                            self.output = value.to_string();
                                            changed = true;
                                        }
                                    }
                                    if ui
                                        .selectable_label(self.output == "native", "nativa")
                                        .clicked()
                                    {
                                        self.output = "native".to_string();
                                        changed = true;
                                    }
                                });
                        },
                    );

                    if self.console == "series-s"
                        && matches!(self.output.as_str(), "2560x1440" | "3840x2160")
                    {
                        widgets::notice(
                            ui,
                            widgets::Kind::Warn,
                            "el perfil Series S está pensado para 1080p (pool de 82 MiB)",
                        );
                    } else if self.output == "3840x2160" && !self.fsr4 {
                        widgets::notice(
                            ui,
                            widgets::Kind::Warn,
                            "4K sin FSR 4 en RDNA2 de 8 GB puede ir muy justo",
                        );
                    }

                    widgets::setting_row(
                        ui,
                        "Ray tracing",
                        "BVH; RDNA2 suele ir mejor sin él",
                        |ui| {
                            if widgets::switch(ui, &mut self.rt, i18n::tr("activado")).changed() {
                                changed = true;
                            }
                        },
                    );

                    if self.console == "series-s" {
                        let rdna = self
                            .selected
                            .as_ref()
                            .filter(|(kind, _)| *kind == detect::Backend::Amd)
                            .and_then(|(_, gpu)| gpu.rdna);
                        if matches!(rdna, Some(1) | Some(2)) {
                            ui.add_space(6.0);
                            widgets::notice(
                                ui,
                                widgets::Kind::Warn,
                                "Series S aborta en System Init en RDNA2 (issue #66); usa Series X",
                            );
                        }
                    }
                });

                widgets::section(ui, i18n::tr("Imagen"), |ui| {
                    let series_s = self.console == "series-s";
                    widgets::setting_row(
                        ui,
                        "FSR 4",
                        if series_s {
                            "en Series S sirve el upscaler del título (sin modos del SDK)"
                        } else {
                            "escala la imagen; se instala en Mantenimiento"
                        },
                        |ui| {
                            if widgets::switch(ui, &mut self.fsr4, i18n::tr("activado")).changed() {
                                changed = true;
                            }
                            if !self
                                .port_dir
                                .join("deps/fsr4/amd_fidelityfx_upscaler_dx12.dll")
                                .is_file()
                            {
                                widgets::notice(
                                    ui,
                                    widgets::Kind::Warn,
                                    "falta instalarlo (Mantenimiento → FSR 4)",
                                );
                            }
                        },
                    );

                    widgets::setting_row(ui, "Preset", "calidad y esfuerzo", |ui| {
                        let enabled = self.fsr4;
                        ui.add_enabled_ui(enabled, |ui| {
                            egui::ComboBox::from_id_salt("preset")
                                .selected_text(launcher_core::fsr::preset_label(&self.fsr_preset))
                                .show_ui(ui, |ui| {
                                    for preset in launcher_core::fsr::PRESETS {
                                        if ui
                                            .selectable_label(
                                                self.fsr_preset == preset,
                                                launcher_core::fsr::preset_label(preset),
                                            )
                                            .clicked()
                                        {
                                            self.fsr_preset = preset.to_string();
                                            changed = true;
                                        }
                                    }
                                });
                        });
                        if enabled {
                            if let Some(out) = launcher_core::fsr::parse_output(&self.output) {
                                let render = launcher_core::fsr::render_size(
                                    &self.console,
                                    &self.fsr_preset,
                                    out,
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "render {}×{} de {}×{}",
                                        render.0, render.1, out.0, out.1
                                    ))
                                    .size(theme::NOTE)
                                    .color(theme::FAINT),
                                );
                            }
                        } else {
                            ui.label(
                                RichText::new(i18n::tr("requiere FSR 4"))
                                    .size(theme::NOTE)
                                    .color(theme::FAINT),
                            );
                        }
                    });

                    if series_s {
                        ui.label(
                            RichText::new(
                                "En Series S el preset ajusta la escala del upscaler del título; no baja de 2/3.",
                            )
                            .size(theme::NOTE)
                            .color(theme::FAINT),
                        );
                    }

                    widgets::setting_row(
                        ui,
                        "Generación de fotogramas",
                        "x2; necesita FSR 4",
                        |ui| {
                            let enabled = self.fsr4 && !series_s;
                            ui.add_enabled_ui(enabled, |ui| {
                                if widgets::switch(ui, &mut self.frame_gen, i18n::tr("activada"))
                                    .changed()
                                {
                                    changed = true;
                                }
                            });
                            if series_s {
                                ui.label(
                                    RichText::new("no aplica en Series S")
                                        .size(theme::NOTE)
                                        .color(theme::FAINT),
                                );
                            } else if !self.fsr4 {
                                ui.label(
                                    RichText::new(i18n::tr("requiere FSR 4"))
                                        .size(theme::NOTE)
                                        .color(theme::FAINT),
                                );
                            }
                        },
                    );
                });

                widgets::section(ui, i18n::tr("GPU"), |ui| {
                    widgets::setting_row(
                        ui,
                        "Backend",
                        "Cualquier AMD o NVIDIA; Automático prefiere lo probado",
                        |ui| {
                            let mut backend = self.backend.clone();
                            egui::ComboBox::from_id_salt("backend")
                                .selected_text(match backend.as_str() {
                                    "amd" => "AMD (RADV)",
                                    "nvidia" => "NVIDIA (um-layer)",
                                    _ => "Automático",
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut backend, "auto".into(), "Automático");
                                    ui.selectable_value(&mut backend, "amd".into(), "AMD (RADV)");
                                    ui.selectable_value(
                                        &mut backend,
                                        "nvidia".into(),
                                        "NVIDIA (um-layer)",
                                    );
                                });
                            if backend != self.backend {
                                self.backend = backend;
                                let kind = detect::choose(&detect::gpus(), &self.backend)
                                    .ok()
                                    .map(|(kind, _)| kind);
                                self.port_dir = match kind {
                                    Some(detect::Backend::Nvidia) => self.dir_nvidia.clone(),
                                    _ => self.dir_amd.clone(),
                                };
                                self.update = None;
                                self.update_error = None;
                                self.update_checked = false;
                                self.refresh();
                                self.check_updates();
                                changed = true;
                            }
                        },
                    );
                    match (&self.selected, &self.selection_error) {
                        (Some((kind, gpu)), _) => {
                            let vram = gpu
                                .vram_mb
                                .map(|m| format!("{:.0} GB", m as f64 / 1024.0))
                                .unwrap_or_else(|| "—".into());
                            let detail = match kind {
                                detect::Backend::Amd => {
                                    format!("{} · RDNA{} · {vram}", gpu.name, gpu.rdna.unwrap_or(0))
                                }
                                detect::Backend::Nvidia => format!(
                                    "{} · {vram} · driver {}",
                                    gpu.name,
                                    gpu.driver.as_deref().unwrap_or("—")
                                ),
                            };
                            ui.label(RichText::new(detail).size(theme::NOTE).color(theme::FAINT));
                            for note in detect::caveats(*kind, gpu) {
                                widgets::notice(ui, widgets::Kind::Warn, &note);
                            }
                        }
                        (None, Some(err)) => {
                            ui.label(
                                RichText::new(err.as_str())
                                    .size(theme::NOTE)
                                    .color(theme::FAIL),
                            );
                        }
                        _ => {}
                    }
                    if widgets::secondary(ui, "Volver a detectar").clicked() {
                        self.refresh();
                    }
                    if self.installed() {
                        widgets::notice(
                            ui,
                            widgets::Kind::Warn,
                            "al cambiar de backend, vuelve a ejecutar Instalar / reparar",
                        );
                    }
                    if self.port_outdated {
                        widgets::notice(
                            ui,
                            widgets::Kind::Fail,
                            "el port instalado es de otra versión; ejecuta Instalar / reparar",
                        );
                    }
                });

                widgets::section(ui, i18n::tr("Proton"), |ui| {
                    widgets::setting_row(
                        ui,
                        "Proton",
                        i18n::tr(
                            "Wine/Proton con el que se ejecuta el port; Automático usa el primero que encuentra env.sh",
                        ),
                        |ui| {
                            let mut proton = self.proton.clone().unwrap_or_default();
                            ui.horizontal(|ui| {
                                egui::ComboBox::from_id_salt("proton")
                                    .selected_text(proton_label(&proton, &self.protons))
                                    .width(280.0)
                                    .show_ui(ui, |ui| {
                                        if ui
                                            .selectable_label(
                                                proton.is_empty(),
                                                i18n::tr("Automático (recomendado)"),
                                            )
                                            .clicked()
                                        {
                                            proton.clear();
                                        }
                                        for found in &self.protons {
                                            let path = found.path.to_string_lossy().to_string();
                                            if ui
                                                .selectable_label(proton == path, &found.name)
                                                .on_hover_text(&path)
                                                .clicked()
                                            {
                                                proton = path;
                                            }
                                        }
                                    });
                                if widgets::secondary(ui, i18n::tr("Volver a detectar")).clicked() {
                                    self.protons = detect::protons();
                                    self.auto_proton = detect::proton();
                                }
                            });
                            if proton != self.proton.clone().unwrap_or_default() {
                                self.proton = if proton.trim().is_empty() {
                                    None
                                } else {
                                    Some(proton)
                                };
                                changed = true;
                            }
                            if let Some(selected) = &self.proton {
                                let path = std::path::Path::new(selected);
                                let installed = path.join("files/bin/wine").is_file()
                                    || path.join("files/bin/wine64").is_file();
                                if !installed {
                                    widgets::notice(
                                        ui,
                                        widgets::Kind::Warn,
                                        i18n::tr(
                                            "el Proton elegido ya no está instalado; elige otro o Automático",
                                        ),
                                    );
                                } else {
                                    ui.label(
                                        RichText::new(selected)
                                            .size(theme::NOTE)
                                            .color(theme::FAINT),
                                    );
                                }
                            } else if let Some(auto) = &self.auto_proton {
                                ui.label(
                                    RichText::new(auto.display().to_string())
                                        .size(theme::NOTE)
                                        .color(theme::FAINT),
                                );
                            } else {
                                widgets::notice(
                                    ui,
                                    widgets::Kind::Warn,
                                    i18n::tr("no se encontró ningún Proton instalado"),
                                );
                            }
                        },
                    );
                });

                widgets::section(ui, i18n::tr("Comportamiento"), |ui| {
                    widgets::setting_row(
                        ui,
                        "Cerrar al jugar",
                        "el juego sigue en su propio scope",
                        |ui| {
                            if widgets::switch(
                                ui,
                                &mut self.close_on_play,
                                i18n::tr("cerrar el lanzador al jugar"),
                            )
                            .changed()
                            {
                                changed = true;
                            }
                        },
                    );
                    widgets::setting_row(
                        ui,
                        "Progreso de pipelines",
                        "barra al prepararlos tras la primera partida",
                        |ui| {
                            if widgets::switch(
                                ui,
                                &mut self.pipeline_progress,
                                i18n::tr("mostrar la ventana"),
                            )
                            .changed()
                            {
                                changed = true;
                            }
                            if self.pipeline_progress {
                                ui.label(
                                    RichText::new("funciona aunque el lanzador esté cerrado")
                                        .size(theme::NOTE)
                                        .color(theme::FAINT),
                                );
                            }
                        },
                    );
                    widgets::setting_row(
                        ui,
                        "Precompilar al instalar",
                        "shaders y pipelines tras compilar",
                        |ui| {
                            if widgets::switch(
                                ui,
                                &mut self.auto_prepare,
                                i18n::tr("precompilar la caché"),
                            )
                            .changed()
                            {
                                changed = true;
                            }
                        },
                    );
                    widgets::setting_row(
                        ui,
                        "Actualizar el port",
                        "comprueba el repo oficial al arrancar",
                        |ui| {
                            if widgets::switch(
                                ui,
                                &mut self.auto_update,
                                i18n::tr("actualizar automáticamente"),
                            )
                            .changed()
                            {
                                changed = true;
                            }
                        },
                    );
                });

                widgets::section(ui, i18n::tr("Menú del juego"), |ui| {
                    let amd = self
                        .selected
                        .as_ref()
                        .is_some_and(|(kind, _)| *kind == detect::Backend::Amd);
                    if amd {
                        widgets::setting_row(
                            ui,
                            "Tecla del menú",
                            "cualquier tecla; F1 por defecto",
                            |ui| {
                                ui.horizontal(|ui| {
                                    let mut key = self.menu_key.clone();
                                    let text = ui.add(
                                        egui::TextEdit::singleline(&mut key)
                                            .desired_width(90.0)
                                            .hint_text("F1"),
                                    );
                                    if text.changed() {
                                        self.menu_key = key;
                                        changed = true;
                                    }
                                    let label = if self.capturing_menu_key {
                                        "Pulsa una tecla…"
                                    } else {
                                        "Grabar"
                                    };
                                    if widgets::secondary(ui, label).clicked() {
                                        if self.capturing_menu_key {
                                            self.capturing_menu_key = false;
                                        } else {
                                            text.surrender_focus();
                                            self.capturing_zrox_key = false;
                                            self.capturing_menu_key = true;
                                        }
                                    }
                                    if ui.small_button("F1").clicked() {
                                        self.menu_key = "F1".to_string();
                                        self.capturing_menu_key = false;
                                        changed = true;
                                    }
                                });
                                if self.capturing_menu_key {
                                    widgets::notice(
                                        ui,
                                        widgets::Kind::Warn,
                                        "Pulsa la tecla; Esc cancela.",
                                    );
                                }
                                if let Some(warning) = menu_key_warning(&self.menu_key) {
                                    widgets::notice(ui, widgets::Kind::Warn, &warning);
                                }
                            },
                        );
                        ui.label(
                            RichText::new(
                                "Al cerrar el menú con esa tecla o Esc se guardan los cambios. \
                                 Se aplican al reiniciar; F10 guarda y reinicia. Las flechas, \
                                 Enter, Esc, Supr, F3 y F10 quedan reservadas.",
                            )
                            .size(theme::NOTE)
                            .color(theme::FAINT),
                        );
                        if self.zrox_enabled
                            && matches!(
                                normalize_menu_key(&self.menu_key).as_str(),
                                "F4" | "F5" | "F6" | "F7" | "F8" | "F9" | "F11" | "F12"
                            )
                        {
                            widgets::notice(
                                ui,
                                widgets::Kind::Warn,
                                "esa tecla también la usa Z-ROX; elige otra o cambia la de Z-ROX",
                            );
                        }
                    } else {
                        ui.label(
                            RichText::new(
                                "El menú F1 pertenece al port AMD; el port NVIDIA todavía no lo incluye.",
                            )
                            .size(theme::NOTE)
                            .color(theme::FAINT),
                        );
                    }
                });

                widgets::section(ui, i18n::tr("Menú Z-ROX"), |ui| {
                    let amd = self
                        .selected
                        .as_ref()
                        .is_some_and(|(kind, _)| *kind == detect::Backend::Amd);
                    if amd {
                        widgets::notice(
                            ui,
                            widgets::Kind::Warn,
                            "En AMD, Z-ROX puede cerrar el juego al abrir el menú \
                                 (fallo de GPU 0x887A0005). Está desactivado por defecto; \
                                 actívalo solo cuando el mod se actualice.",
                        );
                    }
                    widgets::setting_row(
                        ui,
                        "Activar menú",
                        "inyecta Z-ROX al arrancar el juego",
                        |ui| {
                            if widgets::switch(ui, &mut self.zrox_enabled, i18n::tr("activado"))
                                .changed()
                            {
                                changed = true;
                            }
                        },
                    );
                    widgets::setting_row(
                        ui,
                        "Tecla del menú",
                        "F4, Ctrl+F4, K… (se aplica al próximo arranque)",
                        |ui| {
                            ui.horizontal(|ui| {
                                let mut key = self.zrox_key.clone();
                                let text = ui.add(
                                    egui::TextEdit::singleline(&mut key)
                                        .desired_width(110.0)
                                        .hint_text("F4"),
                                );
                                if text.changed() {
                                    self.zrox_key = key;
                                    changed = true;
                                }
                                let label = if self.capturing_zrox_key {
                                    "Pulsa una tecla…"
                                } else {
                                    "Grabar"
                                };
                                if widgets::secondary(ui, label).clicked() {
                                    if self.capturing_zrox_key {
                                        self.capturing_zrox_key = false;
                                    } else {
                                        text.surrender_focus();
                                        self.capturing_menu_key = false;
                                        self.capturing_zrox_key = true;
                                    }
                                }
                                if ui.small_button("F4").clicked() {
                                    self.zrox_key = launcher_core::zrox::DEFAULT_KEY.to_string();
                                    self.capturing_zrox_key = false;
                                    changed = true;
                                }
                            });
                            if self.capturing_zrox_key {
                                widgets::notice(ui, widgets::Kind::Warn, "Pulsa la tecla o combinación (Ctrl+K, Shift+F5…); Esc cancela.");
                            }
                            if self.zrox_key.trim().is_empty() {
                                ui.label(
                                    RichText::new("vacío: se usará F4")
                                        .size(theme::NOTE)
                                        .color(theme::FAINT),
                                );
                            }
                            if let Some(warning) = launcher_core::zrox::key_warning(&self.zrox_key)
                            {
                                widgets::notice(ui, widgets::Kind::Warn, &warning);
                            }
                        },
                    );
                    widgets::setting_row(
                        ui,
                        "Z-ROX.exe",
                        "mod externo; el lanzador no lo distribuye",
                        |ui| {
                            ui.horizontal(|ui| {
                                match launcher_core::zrox::exe_path(&self.port_dir) {
                                    Some(path) => ui.label(
                                        RichText::new(path.display().to_string())
                                            .size(theme::NOTE)
                                            .color(theme::FAINT),
                                    ),
                                    None => ui.label(
                                        RichText::new("no encontrado")
                                            .size(theme::NOTE)
                                            .color(theme::WARN),
                                    ),
                                };
                                if widgets::secondary(ui, i18n::tr("Importar…")).clicked() {
                                    self.import_zrox();
                                }
                            });
                        },
                    );
                    if self.zrox_enabled && launcher_core::zrox::exe_path(&self.port_dir).is_none()
                    {
                        widgets::notice(
                            ui,
                            widgets::Kind::Warn,
                            "importa Z-ROX.exe o el zip del mod para que se inyecte",
                        );
                    }
                    widgets::setting_row(
                        ui,
                        "Inyectar en el juego",
                        "sin reiniciar la partida",
                        |ui| {
                            let running = launcher_core::zrox::game_running();
                            let found = launcher_core::zrox::exe_path(&self.port_dir).is_some();
                            let enabled = self.zrox_enabled && running && found;
                            if ui
                                .add_enabled(enabled, egui::Button::new("Inyectar ahora"))
                                .clicked()
                            {
                                self.start_zrox();
                            }
                            if !running {
                                ui.label(
                                    RichText::new("abre el juego primero")
                                        .size(theme::NOTE)
                                        .color(theme::FAINT),
                                );
                            } else if !found {
                                widgets::notice(
                                    ui,
                                    widgets::Kind::Warn,
                                    "importa Z-ROX.exe primero",
                                );
                            } else if !self.zrox_enabled {
                                ui.label(
                                    RichText::new("activa el menú primero")
                                        .size(theme::NOTE)
                                        .color(theme::FAINT),
                                );
                            }
                        },
                    );
                    ui.label(
                        RichText::new(
                            "Se aplica al próximo arranque. Para quitarlo de una partida abierta, \
                             usa «Unload Z-ROX» en el menú del mod.",
                        )
                        .size(theme::NOTE)
                        .color(theme::FAINT),
                    );
                });

                widgets::section(ui, i18n::tr("Interfaz"), |ui| {
                    widgets::setting_row(
                        ui,
                        "Idioma",
                        "de la interfaz y del juego (LANG en run.conf)",
                        |ui| {
                            let mut lang = self.lang;
                            egui::ComboBox::from_id_salt("idioma_ui")
                                .selected_text(match lang {
                                    i18n::Lang::Es => "Español",
                                    i18n::Lang::En => "English",
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut lang, i18n::Lang::Es, "Español");
                                    ui.selectable_value(&mut lang, i18n::Lang::En, "English");
                                });
                            if lang != self.lang {
                                self.lang = lang;
                                i18n::set(lang);
                                changed = true;
                            }
                        },
                    );
                    widgets::setting_row(ui, "Escala", "tamaño de la interfaz", |ui| {
                        let mut zoom = self.settings.zoom.clamp(0.85, 1.4);
                        if ui
                            .add(egui::Slider::new(&mut zoom, 0.85..=1.4).step_by(0.05))
                            .changed()
                        {
                            self.settings.zoom = zoom;
                            ui.ctx().set_zoom_factor(zoom);
                            changed = true;
                        }
                    });
                    widgets::setting_row(ui, "Versiones", "", |ui| {
                        ui.label(
                            RichText::new(format!(
                                "mesa {} · vkd3d {} · lanzador {}",
                                self.versions.mesa.as_deref().unwrap_or("—"),
                                self.versions.vkd3d.as_deref().unwrap_or("—"),
                                self.versions.launcher
                            ))
                            .size(theme::NOTE)
                            .color(theme::FAINT),
                        );
                    });
                });

                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    if widgets::secondary(ui, i18n::tr("Exportar diagnóstico")).clicked() {
                        self.export_report();
                    }
                    let armed = self
                        .confirm_reset
                        .is_some_and(|at| at.elapsed() < std::time::Duration::from_secs(5));
                    let label = if armed {
                        i18n::tr("Pulsa otra vez para restaurar")
                    } else {
                        i18n::tr("Restaurar valores")
                    };
                    if widgets::danger(ui, label).clicked() {
                        if armed {
                            self.confirm_reset = None;
                            self.reset_defaults();
                        } else {
                            self.confirm_reset = Some(std::time::Instant::now());
                            ui.ctx()
                                .request_repaint_after(std::time::Duration::from_secs(5));
                        }
                    }
                });
                ui.add_space(12.0);
            }
        }

        if changed {
            self.schedule_save();
        }
    }

    fn export_report(&mut self) {
        let text = launcher_core::report::text(&self.port_dir, self.game.as_deref());
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name("victory-diagnostico.txt")
            .save_file()
        {
            match std::fs::write(&path, text) {
                Ok(()) => self.say(format!("informe guardado en {}", path.display()), false),
                Err(err) => self.say(format!("no pude guardar el informe: {err}"), true),
            }
        }
    }

    fn import_zrox(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Elegir Z-ROX.exe o el zip del mod")
            .add_filter("Z-ROX (.exe, .zip)", &["exe", "zip"])
            .pick_file()
        else {
            return;
        };
        match launcher_core::zrox::install(&path, &self.port_dir) {
            Ok(dest) => self.say(format!("Z-ROX importado en {}", dest.display()), false),
            Err(err) => self.say(err, true),
        }
    }

    fn reset_defaults(&mut self) {
        let (rdna, vram, kind) = self
            .selected
            .as_ref()
            .map(|(kind, gpu)| (gpu.rdna, gpu.vram_mb, Some(*kind)))
            .unwrap_or((None, None, None));
        let (console, output, rt) = launcher_core::config::defaults_for_gpu(kind, rdna, vram);
        self.console = console.to_string();
        self.output = output.to_string();
        self.rt = rt;
        self.close_on_play = true;
        self.auto_prepare = true;
        self.pipeline_progress = true;
        self.menu_key = "F1".to_string();
        self.proton = None;
        self.capturing_menu_key = false;
        self.capturing_zrox_key = false;
        self.zrox_enabled = false;
        self.zrox_key = launcher_core::zrox::DEFAULT_KEY.to_string();
        self.fsr4 = false;
        self.frame_gen = false;
        self.settings.zoom = 1.0;
        self.save();
        self.say("valores restaurados", false);
    }
}

fn proton_label(proton: &str, protons: &[detect::Proton]) -> String {
    if proton.is_empty() {
        return i18n::tr("Automático (recomendado)").to_string();
    }
    protons
        .iter()
        .find(|found| found.path.to_string_lossy() == proton)
        .map(|found| found.name.clone())
        .or_else(|| {
            std::path::Path::new(proton)
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
        })
        .unwrap_or_else(|| proton.to_string())
}

fn output_label(value: &str) -> &'static str {
    match value {
        "1280x720" => "1280×720",
        "1664x936" => "1664×936",
        "1920x1080" => "1920×1080",
        "2560x1440" => "2560×1440",
        "3840x2160" => "3840×2160",
        "native" => "nativa",
        _ => "elegir…",
    }
}

fn normalize_menu_key(raw: &str) -> String {
    raw.trim().to_ascii_uppercase().replace(' ', "")
}

fn menu_key_reserved(name: &str) -> bool {
    matches!(
        name,
        "ESCAPE"
            | "ESC"
            | "UP"
            | "DOWN"
            | "LEFT"
            | "RIGHT"
            | "DELETE"
            | "DEL"
            | "ENTER"
            | "RETURN"
            | "F3"
            | "F10"
    )
}

fn menu_key_supported(name: &str) -> bool {
    if menu_key_reserved(name) {
        return false;
    }
    if name.len() == 1 {
        let byte = name.as_bytes()[0];
        return byte.is_ascii_uppercase() || byte.is_ascii_digit();
    }
    if let Some(number) = name.strip_prefix('F').and_then(|s| s.parse::<u16>().ok()) {
        return (1..=24).contains(&number) && number != 3 && number != 10;
    }
    matches!(
        name,
        "SPACE"
            | "TAB"
            | "BACKSPACE"
            | "INSERT"
            | "HOME"
            | "END"
            | "PAGEUP"
            | "PAGEDOWN"
            | "MINUS"
            | "EQUALS"
            | "PLUS"
            | "COMMA"
            | "PERIOD"
            | "SLASH"
            | "QUESTIONMARK"
            | "SEMICOLON"
            | "COLON"
            | "QUOTE"
            | "OPENBRACKET"
            | "CLOSEBRACKET"
            | "OPENCURLYBRACKET"
            | "CLOSECURLYBRACKET"
            | "BACKSLASH"
            | "PIPE"
            | "BACKTICK"
    )
}

fn menu_key_warning(raw: &str) -> Option<String> {
    let name = normalize_menu_key(raw);
    if name.is_empty() {
        return Some("vacío: se usará F1".to_string());
    }
    if menu_key_reserved(&name) {
        return Some(
            "esa tecla la usa el propio menú (flechas, Enter, Esc, Supr, F3 o F10); elige otra"
                .to_string(),
        );
    }
    if !menu_key_supported(&name) {
        return Some("tecla no reconocida; se usará F1".to_string());
    }
    None
}

fn menu_key_from_egui(key: egui::Key) -> Option<String> {
    let name = normalize_menu_key(key.name());
    menu_key_supported(&name).then(|| key.name().to_string())
}

fn zrox_key_from_egui(key: egui::Key, modifiers: egui::Modifiers) -> Option<String> {
    let name = key.name();
    let supported = if name.len() == 1 {
        let byte = name.as_bytes()[0];
        byte.is_ascii_uppercase() || byte.is_ascii_digit()
    } else if let Some(number) = name.strip_prefix('F').and_then(|s| s.parse::<u8>().ok()) {
        (1..=12).contains(&number)
    } else {
        matches!(
            name,
            "Backspace"
                | "Tab"
                | "Enter"
                | "Escape"
                | "Space"
                | "PageUp"
                | "PageDown"
                | "End"
                | "Home"
                | "Left"
                | "Up"
                | "Right"
                | "Down"
                | "Insert"
                | "Delete"
                | "Comma"
                | "Minus"
                | "Period"
        )
    };
    if !supported {
        return None;
    }
    let mut parts = Vec::new();
    if modifiers.ctrl {
        parts.push("Ctrl");
    }
    if modifiers.shift {
        parts.push("Shift");
    }
    if modifiers.alt {
        parts.push("Alt");
    }
    parts.push(name);
    Some(parts.join("+"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_keys_accept_letters_digits_and_more() {
        for key in ["K", "5", "F1", "F12", "F24", "Space", "PageUp", "Minus"] {
            assert!(menu_key_supported(&normalize_menu_key(key)), "{key}");
        }
        for key in [
            "F3", "F10", "Up", "Enter", "Escape", "Delete", "F25", "Nope",
        ] {
            assert!(!menu_key_supported(&normalize_menu_key(key)), "{key}");
        }
    }

    #[test]
    fn menu_key_warnings_explain_reserved_and_unknown() {
        assert!(menu_key_warning("K").is_none());
        assert!(menu_key_warning("F3").is_some());
        assert!(menu_key_warning("F25").is_some());
        assert!(menu_key_warning("").is_some());
    }

    #[test]
    fn egui_keys_map_to_names_the_port_understands() {
        assert_eq!(menu_key_from_egui(egui::Key::K).as_deref(), Some("K"));
        assert_eq!(menu_key_from_egui(egui::Key::Num7).as_deref(), Some("7"));
        assert_eq!(menu_key_from_egui(egui::Key::F12).as_deref(), Some("F12"));
        assert_eq!(menu_key_from_egui(egui::Key::F3), None);
        assert_eq!(menu_key_from_egui(egui::Key::Escape), None);
    }

    #[test]
    fn zrox_capture_builds_chords() {
        assert_eq!(
            zrox_key_from_egui(egui::Key::K, egui::Modifiers::default()).as_deref(),
            Some("K")
        );
        assert_eq!(
            zrox_key_from_egui(
                egui::Key::K,
                egui::Modifiers {
                    ctrl: true,
                    ..Default::default()
                }
            )
            .as_deref(),
            Some("Ctrl+K")
        );
        assert_eq!(
            zrox_key_from_egui(
                egui::Key::F5,
                egui::Modifiers {
                    shift: true,
                    ..Default::default()
                }
            )
            .as_deref(),
            Some("Shift+F5")
        );
        assert_eq!(
            zrox_key_from_egui(egui::Key::Slash, egui::Modifiers::default()),
            None
        );
        assert_eq!(
            zrox_key_from_egui(egui::Key::F13, egui::Modifiers::default()),
            None
        );
    }
}
