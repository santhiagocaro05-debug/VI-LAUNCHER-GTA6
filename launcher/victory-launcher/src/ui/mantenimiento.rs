//! Mantenimiento: instalar, dependencias, caché, FSR 4, actualizar y el log.

use eframe::egui;
use std::path::Path;
use std::process::Command;

use launcher_core::updater::ApplyOptions;

use crate::{theme, widgets};

use super::{App, Step};
use launcher_core::i18n;

impl App {
    pub(crate) fn screen_mantenimiento(&mut self, ui: &mut egui::Ui) {
        widgets::page_header(
            ui,
            i18n::tr("Mantenimiento"),
            i18n::tr("Reparar el port, preparar la caché o actualizar"),
        );

        let height = ui.available_height();
        ui.horizontal_top(|ui| {
            let left = (ui.available_width() * 0.5).clamp(340.0, 520.0);
            ui.allocate_ui_with_layout(
                egui::vec2(left, height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    widgets::sheet_frame().show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.set_min_height(ui.available_height());
                        // Cada columna con su propio id: si no, comparten la
                        // posición y el registro, al bajar solo, arrastra esta.
                        egui::ScrollArea::vertical()
                            .id_salt("mantenimiento_acciones")
                            .auto_shrink([false, false])
                            .show(ui, |ui| self.actions(ui));
                    });
                },
            );
            ui.add_space(14.0);
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| self.log_panel(ui),
            );
        });
    }

    fn actions(&mut self, ui: &mut egui::Ui) {
        let busy = self.busy();
        let installed = self.installed();

        widgets::action_row(
            ui,
            i18n::tr("Instalar / reparar"),
            i18n::tr(
                "Descarga el port si falta y compila el backend de tu GPU, vkd3d y victory.exe.",
            ),
            |ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    if widgets::primary(ui, i18n::tr("Instalar / reparar")).clicked() {
                        self.install();
                    }
                });
            },
        );

        if !self.missing.is_empty() {
            widgets::hairline(ui);
            let names: Vec<&str> = self.missing.iter().map(|t| t.cmd).collect();
            let note = format!(
                "Faltan: {}. Se instalan con pacman (pide tu contraseña).",
                names.join(", ")
            );
            widgets::action_row(ui, i18n::tr("Dependencias"), &note, |ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    if widgets::secondary(ui, i18n::tr("Instalar dependencias")).clicked() {
                        self.enqueue(&[Step::Deps]);
                    }
                });
            });
        }

        widgets::hairline(ui);
        widgets::action_row(
            ui,
            i18n::tr("Caché de shaders y pipelines"),
            i18n::tr("La primera vez tarda 15–20 min y ocupa ~9 GB. Sin caché, el juego compila mientras juegas y da tirones."),
            |ui| {
                ui.add_enabled_ui(!busy && installed, |ui| {
                    if widgets::secondary(ui, i18n::tr("Preparar caché")).clicked() {
                        self.enqueue(&[Step::Prepare]);
                    }
                });
            },
        );

        widgets::hairline(ui);
        let fsr4 = self
            .port_dir
            .join("deps/fsr4/amd_fidelityfx_upscaler_dx12.dll")
            .is_file();
        widgets::action_row(
            ui,
            i18n::tr("FSR 4"),
            if fsr4 {
                i18n::tr("Instalado. Escala la imagen y añade generación de fotogramas.")
            } else {
                i18n::tr("No instalado. Escala la imagen y añade generación de fotogramas; necesita amdxc64.dll de Proton.")
            },
            |ui| {
                ui.add_enabled_ui(!busy && installed, |ui| {
                    if widgets::secondary(
                        ui,
                        if fsr4 {
                            i18n::tr("Reinstalar")
                        } else {
                            i18n::tr("Instalar FSR 4")
                        },
                    )
                    .clicked()
                    {
                        self.install_fsr4();
                    }
                });
            },
        );

        widgets::hairline(ui);
        let update_note = if let Some(info) = &self.update {
            if info.commits.is_empty() {
                format!("Al día ({}).", info.current)
            } else {
                format!(
                    "{} commits nuevos ({} → {}). {}",
                    info.commits.len(),
                    info.current,
                    info.target,
                    info.plan.summary()
                )
            }
        } else if self.update_rx.is_some() {
            i18n::tr("Buscando cambios en el repositorio oficial…").to_string()
        } else {
            i18n::tr("Comprueba si hay cambios en el repositorio oficial.").to_string()
        };
        let has_update = self.update.as_ref().is_some_and(|i| !i.commits.is_empty());
        widgets::action_row(ui, i18n::tr("Actualizaciones"), &update_note, |ui| {
            ui.add_enabled_ui(!busy && has_update, |ui| {
                if widgets::secondary(ui, i18n::tr("Actualizar")).clicked() {
                    self.apply_update();
                }
            });
            ui.add_enabled_ui(!busy && installed && self.update_rx.is_none(), |ui| {
                if widgets::secondary(ui, i18n::tr("Buscar")).clicked() {
                    self.update = None;
                    self.update_error = None;
                    self.check_updates();
                }
            });
        });
        let patch_failed = self
            .update_error
            .as_deref()
            .is_some_and(|err| err.contains("parche"));
        if let Some(err) = self.update_error.clone() {
            widgets::notice(ui, widgets::Kind::Warn, &err);
            ui.add_space(6.0);
        }
        if patch_failed {
            ui.horizontal(|ui| {
                ui.add_enabled_ui(!busy && has_update, |ui| {
                    if widgets::danger(ui, i18n::tr("Actualizar sin parches")).clicked() {
                        self.apply_update_without_patches();
                    }
                });
            });
            widgets::nota(
                ui,
                i18n::tr("Deja el port al día sin los parches del lanzador. Úsalo solo para desbloquearte hasta que salga un lanzador con el parche revisado."),
            );
            ui.add_space(8.0);
        }

        widgets::hairline(ui);
        widgets::action_row(
            ui,
            i18n::tr("Repos oficiales"),
            i18n::tr("Mira si los ports de AMD y NVIDIA tienen commits nuevos; no cambia nada."),
            |ui| {
                ui.add_enabled_ui(!busy && installed, |ui| {
                    if widgets::secondary(ui, i18n::tr("Comprobar")).clicked() {
                        match launcher_core::check::script_path(&self.port_dir) {
                            Ok(path) => {
                                let job = crate::job::Job::spawn(
                                    &self.port_dir,
                                    "bash",
                                    &[path.to_string_lossy().to_string()],
                                    &[],
                                    "repos oficiales",
                                );
                                self.steps_total = 0;
                                self.start_job(job, "comprobando repos oficiales");
                            }
                            Err(err) => {
                                self.say(format!("no pude preparar la comprobación: {err}"), true)
                            }
                        }
                    }
                });
            },
        );

        if self.port_dir.join("tools/doctor.sh").is_file() {
            widgets::hairline(ui);
            widgets::action_row(
                ui,
                i18n::tr("Diagnóstico del port"),
                i18n::tr(
                    "Comprueba driver, módulos, ReBAR, Vulkan y memoria para el backend elegido.",
                ),
                |ui| {
                    ui.add_enabled_ui(!busy && installed, |ui| {
                        if widgets::secondary(ui, i18n::tr("Ejecutar")).clicked() {
                            let job = crate::job::Job::spawn(
                                &self.port_dir,
                                "./run.sh",
                                &["doctor".to_string()],
                                &[],
                                "doctor del port",
                            );
                            self.steps_total = 0;
                            self.start_job(job, "diagnóstico del port");
                        }
                    });
                },
            );
        }
    }

    fn log_panel(&mut self, ui: &mut egui::Ui) {
        widgets::sheet_frame().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.set_min_height(ui.available_height());
            widgets::toolbar(
                ui,
                "mantenimiento_registro",
                |ui| match &self.job {
                    Some(job) => {
                        ui.label(theme::mid(&job.title, theme::BODY + 0.5));
                        if job.is_running() {
                            widgets::chip(ui, widgets::Kind::Active, i18n::tr("en curso"));
                        } else {
                            match job.finished_ok() {
                                Some(true) => {
                                    widgets::chip(ui, widgets::Kind::Ok, i18n::tr("terminado"))
                                }
                                Some(false) => {
                                    widgets::chip(ui, widgets::Kind::Fail, i18n::tr("con errores"))
                                }
                                None => {}
                            }
                        }
                    }
                    None => {
                        ui.label(theme::mid(
                            i18n::tr("Registro del trabajo"),
                            theme::BODY + 0.5,
                        ));
                    }
                },
                |ui| {
                    if let Some(job) = &self.job {
                        if widgets::secondary(
                            ui,
                            &format!("{}  {}", theme::ICON_COPY, i18n::tr("Copiar")),
                        )
                        .clicked()
                        {
                            ui.ctx().copy_text(job.tail(4000).join("\n"));
                        }
                        if job.is_running()
                            && widgets::secondary(
                                ui,
                                &format!("{}  {}", theme::ICON_STOP, i18n::tr("Cancelar")),
                            )
                            .clicked()
                        {
                            job.cancel();
                        }
                    }
                },
            );
            ui.add_space(6.0);
            widgets::hairline(ui);
            ui.add_space(6.0);

            let Some(job) = &self.job else {
                ui.add_space(12.0);
                widgets::nota(ui, i18n::tr("Aquí aparecerá lo que haga cada trabajo."));
                return;
            };
            let lines = job.tail(800);
            widgets::mono_log(
                ui,
                egui::ScrollArea::both()
                    .id_salt("mantenimiento_registro")
                    .stick_to_bottom(true)
                    .auto_shrink([false, false]),
                &lines,
                |_| theme::DIM,
            );
        });
    }

    // ------------------------------------------------------------ acciones

    fn install_fsr4(&mut self) {
        let job = crate::job::Job::spawn(
            &self.port_dir,
            "./setup.sh",
            &["fsr4".to_string()],
            &[("XWIN_ACCEPT_LICENSE", "true"), ("ACCEPT_MS_LICENSE", "1")],
            "instalando FSR 4",
        );
        match job {
            Ok(job) => {
                self.job = Some(job);
                self.job_reported = false;
                self.steps_total = 0;
                self.say("instalando FSR 4 (necesita amdxc64.dll de Proton)", false);
            }
            Err(err) => self.say(format!("no pude instalar FSR 4: {err}"), true),
        }
    }

    pub(crate) fn apply_update(&mut self) {
        self.start_update(false);
    }

    /// Última salida: actualizar el port saltándose los parches propios.
    pub(crate) fn apply_update_without_patches(&mut self) {
        self.start_update(true);
    }

    fn start_update(&mut self, skip_patches: bool) {
        let Some(info) = self.update.clone() else {
            return;
        };
        self.update_error = None;
        let dir = self.port_dir.clone();
        let backend = self
            .selected
            .as_ref()
            .map(|(kind, _)| *kind)
            .unwrap_or(launcher_core::detect::Backend::Amd);
        let opts = ApplyOptions {
            rebuild: true,
            warm: info.plan.warm,
            backend,
        };
        let patches = if skip_patches {
            &[][..]
        } else {
            launcher_core::patches::for_backend(backend)
        };
        let job = crate::job::Job::spawn_task("actualizando el port", move |sink| {
            match launcher_core::updater::apply(&dir, &info, opts, patches, sink) {
                Ok(commit) => {
                    sink(format!("==> actualizado a {commit}"));
                    true
                }
                Err(err) => {
                    sink(format!("error: {err}"));
                    false
                }
            }
        });
        match job {
            Ok(job) => {
                self.job = Some(job);
                self.job_reported = false;
                self.steps_total = 0;
                self.say("actualizando el port desde GitHub", false);
            }
            Err(err) => self.say(format!("no pude actualizar: {err}"), true),
        }
    }
}

/// Abre una carpeta con el gestor del escritorio.
pub fn open_folder(path: &Path) {
    let _ = Command::new("xdg-open").arg(path).spawn();
}
