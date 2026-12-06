//! Ventana independiente con el progreso de preparación de pipelines.
//!
//! La abre el vigilante (`--wait-pipelines`) cuando el juego cierra para
//! preparar los pipelines de la primera partida. Es un proceso aparte para que
//! siga funcionando aunque el lanzador se haya cerrado al jugar.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui::{self, Align, Layout, RichText};
use launcher_core::{i18n, pipelines};

use crate::{theme, widgets};

const TAIL_PENDING: usize = 256 * 1024;

pub fn run(port_dir: PathBuf, run_pid: u32) -> eframe::Result {
    let settings = launcher_core::settings::Settings::load();
    let lang = std::env::var("VICTORY_LAUNCHER_LANG")
        .ok()
        .map(|code| i18n::from_code(&code))
        .unwrap_or_else(|| i18n::from_code(&settings.lang));
    i18n::set(lang);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([540.0, 340.0])
            .with_min_inner_size([460.0, 320.0])
            .with_resizable(false)
            .with_always_on_top()
            .with_title(i18n::tr("Preparando pipelines")),
        ..Default::default()
    };
    eframe::run_native(
        i18n::tr("Preparando pipelines"),
        options,
        Box::new(move |cc| {
            theme::apply(&cc.egui_ctx);
            Ok(Box::new(ProgressApp::new(port_dir, run_pid)))
        }),
    )
}

struct ProgressApp {
    tracker: pipelines::LogTracker,
    pending: String,
    run_pid: u32,
    progress: Option<pipelines::Progress>,
    made: Option<u64>,
    finished_at: Option<Instant>,
    interrupted: bool,
}

impl ProgressApp {
    fn new(port_dir: PathBuf, run_pid: u32) -> Self {
        Self {
            tracker: pipelines::LogTracker::from_start(&port_dir),
            pending: String::new(),
            run_pid,
            progress: None,
            made: None,
            finished_at: None,
            interrupted: false,
        }
    }

    fn poll(&mut self, ctx: &egui::Context) {
        let chunk = self.tracker.poll();
        if !chunk.is_empty() {
            self.ingest(&chunk);
        }
        self.tick(pipelines::process_is_run(self.run_pid));

        if self.finished_at.is_some() {
            ctx.request_repaint_after(Duration::from_millis(200));
        } else {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
    }

    /// Procesa un trozo nuevo del log, conservando la última línea incompleta.
    fn ingest(&mut self, chunk: &str) {
        self.pending.push_str(chunk);
        if self.pending.len() > TAIL_PENDING {
            let cut = self.pending.len() - TAIL_PENDING;
            let cut = self
                .pending
                .char_indices()
                .find(|(index, _)| *index >= cut)
                .map(|(index, _)| index)
                .unwrap_or(0);
            self.pending.drain(..cut);
        }
        if let Some(progress) = pipelines::last_progress(&self.pending) {
            self.progress = Some(match self.progress {
                Some(old) if old.total == progress.total => pipelines::Progress {
                    done: old.done.max(progress.done),
                    ..progress
                },
                _ => progress,
            });
        }
        if let Some(made) = pipelines::last_made(&self.pending) {
            self.made = Some(made);
            self.finished_at.get_or_insert(Instant::now());
        }
        // Conserva solo la línea incompleta para la siguiente lectura.
        if let Some(end) = self.pending.rfind('\n') {
            self.pending.drain(..=end);
        }
    }

    fn tick(&mut self, run_alive: bool) {
        if self.finished_at.is_none() && !run_alive {
            self.interrupted = true;
            self.finished_at = Some(Instant::now());
        }
    }

    fn eta(&self) -> Option<u64> {
        self.progress.map(|progress| progress.eta_seconds())
    }
}

impl eframe::App for ProgressApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        crate::shot::tick(ctx);
        self.poll(ctx);

        let (mood, fraction) = if self.interrupted {
            (widgets::Mood::Error, None)
        } else if self.finished_at.is_some() {
            (widgets::Mood::Ready, Some(1.0))
        } else if let Some(progress) = self.progress {
            let f = progress.fraction() as f32;
            (widgets::Mood::Busy { progress: f }, Some(f))
        } else {
            (widgets::Mood::Busy { progress: 0.0 }, None)
        };
        if matches!(mood, widgets::Mood::Busy { .. }) {
            ctx.request_repaint_after(Duration::from_millis(60));
        }

        widgets::backdrop(
            &ctx.layer_painter(egui::LayerId::background()),
            ctx.screen_rect(),
            mood,
            ctx.input(|i| i.time),
        );
        egui::CentralPanel::default()
            .frame(egui::Frame::new().inner_margin(egui::Margin::same(18)))
            .show(ctx, |ui| {
                ui.set_min_height(ui.available_height());
                widgets::glass(ui, |ui| {
                ui.set_min_height(ui.available_height());
                ui.horizontal(|ui| {
                    ui.label(
                        theme::strong(i18n::tr("Preparando pipelines"), 22.0).color(theme::TEXT),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let Some(progress) = self.progress {
                            ui.label(
                                RichText::new(human_duration(progress.seconds))
                                    .monospace()
                                    .size(theme::NOTE)
                                    .color(theme::DIM),
                            );
                        }
                    });
                });
                ui.add(
                    egui::Label::new(
                        RichText::new(i18n::tr(
                            "El juego cerró para preparar los pipelines de la primera partida.",
                        ))
                        .size(theme::BODY)
                        .color(theme::DIM),
                    )
                    .wrap(),
                );
                ui.add_space(14.0);

                // Cifra grande: el porcentaje, o el estado si no hay cifra.
                let big = if self.interrupted {
                    i18n::tr("Interrumpido").to_string()
                } else if let Some(f) = fraction {
                    format!("{:.0} %", f * 100.0)
                } else {
                    "…".to_string()
                };
                ui.label(theme::strong(big, 40.0).color(theme::TEXT));
                ui.add_space(6.0);
                widgets::progress_bar(
                    ui,
                    fraction.unwrap_or(0.0),
                    if self.interrupted { theme::WARN } else { theme::ACCENT },
                );
                ui.add_space(10.0);

                if self.interrupted {
                    widgets::notice(
                        ui,
                        widgets::Kind::Warn,
                        i18n::tr("La preparación se interrumpió. Se reanudará en el próximo arranque."),
                    );
                } else if self.finished_at.is_some() {
                    let done = self
                        .made
                        .or_else(|| self.progress.map(|progress| progress.done))
                        .unwrap_or(0);
                    let total = self
                        .progress
                        .map(|progress| progress.total)
                        .unwrap_or(done);
                    widgets::notice(ui, widgets::Kind::Ok, i18n::tr("Listo. Abriendo el juego…"));
                    ui.label(
                        RichText::new(i18n::tr_args(
                            "{} de {} pipelines preparados",
                            &[&done, &total],
                        ))
                        .monospace()
                        .size(theme::NOTE)
                        .color(theme::FAINT),
                    );
                } else if let Some(progress) = self.progress {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{} / {}", progress.done, progress.total))
                                .monospace()
                                .size(theme::MONO)
                                .color(theme::TEXT),
                        );
                        let rate = progress.per_second();
                        if rate > 0.0 {
                            ui.label(
                                RichText::new(format!("· {:.0} {}", rate, i18n::tr("pipelines/s")))
                                    .monospace()
                                    .size(theme::MONO)
                                    .color(theme::FAINT),
                            );
                        }
                        if let Some(eta) = self.eta().filter(|eta| *eta > 0) {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(i18n::tr_args(
                                        "Quedan ~{}",
                                        &[&human_duration(eta)],
                                    ))
                                    .size(theme::NOTE)
                                    .color(theme::DIM),
                                );
                            });
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        ui.add(egui::Spinner::new().size(14.0).color(theme::ACCENT_HOVER));
                        ui.label(
                            RichText::new(i18n::tr("Esperando el primer avance del compilador…"))
                                .size(theme::BODY)
                                .color(theme::DIM),
                        );
                    });
                }

                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    widgets::nota(
                        ui,
                        i18n::tr("Puedes cerrar esta ventana; la preparación sigue en segundo plano."),
                    );
                });

                });
                if let Some(finished) = self.finished_at {
                    if finished.elapsed() > Duration::from_secs(6) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
            });
    }
}

fn human_duration(seconds: u64) -> String {
    if seconds < 60 {
        format!("{seconds} s")
    } else if seconds < 3600 {
        format!("{} min {} s", seconds / 60, seconds % 60)
    } else {
        format!("{} h {} min", seconds / 3600, (seconds % 3600) / 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> ProgressApp {
        ProgressApp::new(PathBuf::from("/tmp/victory-progress-test"), 1)
    }

    #[test]
    fn initial_readiness_does_not_finish() {
        let mut app = app();
        app.ingest(
            "2743 of 2743 native pipelines on disk\n\
             0 made in 3 s (0 have no host pipeline, 0 ended their process)\n",
        );
        assert!(app.progress.is_none());
        assert!(app.finished_at.is_none());
        app.tick(true);
        assert!(app.finished_at.is_none());
    }

    #[test]
    fn progress_and_final_made_line_finish() {
        let mut app = app();
        app.ingest("1 of 100, 4 s\n");
        assert_eq!(app.progress.unwrap().done, 1);
        app.ingest("100 of 100, 50 s\n100 made in 50 s (0 ended their process)\n");
        let progress = app.progress.unwrap();
        assert_eq!((progress.done, progress.total), (100, 100));
        assert_eq!(app.made, Some(100));
        assert!(app.finished_at.is_some());
        assert!(!app.interrupted);
    }

    #[test]
    fn split_lines_are_joined() {
        let mut app = app();
        app.ingest("53 of 100,");
        assert!(app.progress.is_none());
        app.ingest(" 30 s\n");
        assert_eq!(app.progress.unwrap().done, 53);
    }

    #[test]
    fn run_death_before_finish_is_interrupted() {
        let mut app = app();
        app.ingest("53 of 100, 30 s\n");
        app.tick(false);
        assert!(app.interrupted);
        assert!(app.finished_at.is_some());
    }
}
