//! Estado de la aplicación, barra lateral, barra de estado y avisos.

mod acerca_de;
mod ajustes;
mod inicio;
mod mantenimiento;
mod partidas;
pub(crate) mod progreso;
mod registro;

use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use eframe::egui::{self, Align2, RichText};

use launcher_core::detect::Report;
use launcher_core::settings::Settings;
use launcher_core::version::Versions;
use launcher_core::{config, deps, detect, dump, fsr, i18n, runner, updater};

use crate::job::{spawn_detached, Job};
use crate::{theme, widgets};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Inicio,
    Partidas,
    Mantenimiento,
    Registro,
    Ajustes,
    AcercaDe,
}

impl Screen {
    fn label(self) -> &'static str {
        i18n::tr(match self {
            Screen::Inicio => "Inicio",
            Screen::Partidas => "Partidas",
            Screen::Mantenimiento => "Mantenimiento",
            Screen::Registro => "Registro",
            Screen::Ajustes => "Ajustes",
            Screen::AcercaDe => "Acerca de",
        })
    }

    fn icon(self) -> &'static str {
        match self {
            Screen::Inicio => theme::ICON_HOME,
            Screen::Partidas => theme::ICON_SAVES,
            Screen::Mantenimiento => theme::ICON_TOOLS,
            Screen::Registro => theme::ICON_LOGS,
            Screen::Ajustes => theme::ICON_SETTINGS,
            Screen::AcercaDe => theme::ICON_INFO,
        }
    }

    fn code(self) -> &'static str {
        match self {
            Screen::Inicio => "inicio",
            Screen::Partidas => "partidas",
            Screen::Mantenimiento => "mantenimiento",
            Screen::Registro => "registro",
            Screen::Ajustes => "ajustes",
            Screen::AcercaDe => "acerca-de",
        }
    }

    fn from_code(code: &str) -> Option<Self> {
        match code {
            "inicio" => Some(Screen::Inicio),
            "partidas" => Some(Screen::Partidas),
            "mantenimiento" => Some(Screen::Mantenimiento),
            "registro" => Some(Screen::Registro),
            "ajustes" => Some(Screen::Ajustes),
            "acerca-de" => Some(Screen::AcercaDe),
            _ => None,
        }
    }
}

struct Toast {
    text: String,
    error: bool,
    at: Instant,
}

/// Paso pendiente de la cola de instalación.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Deps,
    Clone,
    Patch,
    Build,
    Prepare,
}

impl Step {
    /// Nombre corto del paso, para las pastillas de progreso.
    fn label(self) -> &'static str {
        i18n::tr(match self {
            Step::Deps => "Dependencias",
            Step::Clone => "Descargar el port",
            Step::Patch => "Parches",
            Step::Build => "Compilar",
            Step::Prepare => "Caché",
        })
    }
}

pub struct App {
    screen: Screen,
    acerca_since: Option<Instant>,
    brand_logo: Option<egui::TextureHandle>,
    sidebar_collapsed: bool,
    page_transition_started: Option<Instant>,
    home_slide_index: usize,
    home_slide_changed_at: Instant,
    port_dir: PathBuf,
    dir_amd: PathBuf,
    dir_nvidia: PathBuf,
    game: Option<PathBuf>,
    report: Report,
    missing: Vec<deps::Tool>,
    versions: Versions,
    settings: Settings,
    job: Option<Job>,
    job_reported: bool,
    queue: Vec<Step>,
    toasts: Vec<Toast>,

    // Ajustes en edición (se guardan solos).
    console: String,
    output: String,
    rt: bool,
    close_on_play: bool,
    auto_prepare: bool,
    pipeline_progress: bool,
    fsr4: bool,
    fsr_preset: String,
    frame_gen: bool,
    capturing_menu_key: bool,
    capturing_zrox_key: bool,
    lang: i18n::Lang,
    backend: String,
    auto_update: bool,
    menu_key: String,
    /// Proton elegido; `None` deja que `env.sh` detecte el primero.
    proton: Option<String>,
    protons: Vec<detect::Proton>,
    auto_proton: Option<PathBuf>,
    zrox_enabled: bool,
    zrox_key: String,
    selected: Option<(detect::Backend, detect::Gpu)>,
    selection_error: Option<String>,
    port_outdated: bool,

    // Datos caros de obtener: se calculan en `refresh`, no en cada cuadro.
    dump_info: Option<dump::Dump>,
    memory: detect::Memory,
    saves: Option<partidas::Saves>,
    saves_at: Option<Instant>,

    // Guardado diferido: un cambio de ajuste agenda el guardado.
    save_due: Option<Instant>,
    saved_at: Option<Instant>,
    confirm_reset: Option<Instant>,

    // Progreso de la cola, para el campo aurora.
    steps_total: usize,
    plan: Vec<Step>,
    failed_step: Option<usize>,
    queue_started: Option<Instant>,
    details_open: bool,

    // Registro
    log_filter: String,
    log_errors: bool,
    log_text: String,
    log_view: Vec<String>,
    log_view_key: Option<(String, bool)>,

    // Cierre diferido tras lanzar el juego.
    close_at: Option<Instant>,
    last_geometry: Instant,

    // Actualizaciones (se consultan en segundo plano).
    update: Option<updater::Info>,
    update_error: Option<String>,
    update_rx: Option<std::sync::mpsc::Receiver<Result<Option<updater::Info>, String>>>,
    update_checked: bool,
    update_applied: bool,
}

impl App {
    pub fn new(port_dir: PathBuf) -> Self {
        let settings = Settings::load();
        let dir_amd = if !settings.dir.is_empty() {
            PathBuf::from(&settings.dir)
        } else {
            port_dir
        };
        let dir_nvidia = if !settings.dir_nvidia.is_empty() {
            PathBuf::from(&settings.dir_nvidia)
        } else {
            launcher_core::port::default_dir(detect::Backend::Nvidia)
        };

        let backend = match settings.backend.as_str() {
            "amd" | "nvidia" => settings.backend.clone(),
            _ => "auto".to_string(),
        };
        let selection = detect::choose(&detect::gpus(), &backend);
        let (rdna, vram, kind) = match &selection {
            Ok((kind, gpu)) => (gpu.rdna, gpu.vram_mb, Some(*kind)),
            Err(_) => (None, None, None),
        };
        let (console, output, rt) = config::defaults_for_gpu(kind, rdna, vram);
        let (selected, selection_error) = match selection {
            Ok(found) => (Some(found), None),
            Err(err) => (None, Some(err)),
        };
        let port_dir = match kind {
            Some(detect::Backend::Nvidia) => dir_nvidia.clone(),
            _ => dir_amd.clone(),
        };

        let lang = std::env::var("VICTORY_LAUNCHER_LANG")
            .ok()
            .map(|code| i18n::from_code(&code))
            .unwrap_or_else(|| i18n::from_code(&settings.lang));
        i18n::set(lang);

        let game = if !settings.game.is_empty()
            && Path::new(&settings.game)
                .join("game_scarlett_master.exe")
                .is_file()
        {
            Some(PathBuf::from(&settings.game))
        } else {
            detect_game(&port_dir)
        };

        // Hooks de prueba: permiten abrir una pantalla o idioma concretos.
        let screen = std::env::var("VICTORY_LAUNCHER_SCREEN")
            .ok()
            .and_then(|code| Screen::from_code(&code))
            .or_else(|| Screen::from_code(&settings.screen))
            .unwrap_or(Screen::Inicio);

        let output = if fsr::valid_output(&settings.output) {
            settings.output.clone()
        } else {
            output.to_string()
        };
        let fsr_preset = if fsr::PRESETS.contains(&settings.fsr_preset.as_str()) {
            settings.fsr_preset.clone()
        } else {
            "performance".to_string()
        };
        let proton = if !settings.proton.is_empty() {
            Some(settings.proton.clone())
        } else {
            // Conserva un PROTON escrito a mano antes de esta versión.
            config::RunConf::load(&port_dir.join("run.conf")).get("PROTON")
        };

        let mut app = Self {
            screen,
            acerca_since: (screen == Screen::AcercaDe).then(Instant::now),
            brand_logo: None,
            sidebar_collapsed: false,
            page_transition_started: None,
            home_slide_index: 0,
            home_slide_changed_at: Instant::now(),
            port_dir,
            dir_amd,
            dir_nvidia,
            game,
            report: Report::default(),
            missing: Vec::new(),
            versions: Versions::default(),
            console: if settings.console.is_empty() {
                console.to_string()
            } else {
                settings.console.clone()
            },
            output,
            rt: settings.rt || rt,
            close_on_play: settings.close_on_play,
            auto_prepare: settings.auto_prepare,
            pipeline_progress: settings.pipeline_progress,
            fsr4: settings.fsr4,
            fsr_preset,
            frame_gen: settings.frame_gen,
            capturing_menu_key: false,
            capturing_zrox_key: false,
            lang,
            backend,
            auto_update: settings.auto_update,
            menu_key: settings.menu_key.clone(),
            proton,
            protons: detect::protons(),
            auto_proton: detect::proton(),
            zrox_enabled: settings.zrox_enabled,
            zrox_key: settings.zrox_key.clone(),
            selected,
            selection_error,
            port_outdated: false,
            settings,
            job: None,
            job_reported: false,
            queue: Vec::new(),
            toasts: Vec::new(),
            dump_info: None,
            memory: detect::memory(),
            saves: None,
            saves_at: None,
            save_due: None,
            saved_at: None,
            confirm_reset: None,
            steps_total: 0,
            plan: Vec::new(),
            failed_step: None,
            queue_started: None,
            details_open: false,
            log_filter: String::new(),
            log_errors: false,
            log_text: String::new(),
            log_view: Vec::new(),
            log_view_key: None,
            close_at: None,
            last_geometry: Instant::now(),
            update: None,
            update_error: None,
            update_rx: None,
            update_checked: false,
            update_applied: false,
        };
        app.refresh();
        app.check_updates();
        if app.screen == Screen::Registro {
            app.reload_log();
        }
        app
    }

    // ------------------------------------------------------------- estado

    fn refresh(&mut self) {
        let selection = detect::choose(&detect::gpus(), &self.backend);
        match selection {
            Ok(found) => {
                self.selected = Some(found);
                self.selection_error = None;
            }
            Err(err) => {
                self.selected = None;
                self.selection_error = Some(err);
            }
        }
        self.report = Report::environment_with(self.game.as_deref(), &self.backend);
        // Recorrer el dump suma ~100 GB de archivos: una vez aquí, nunca al pintar.
        self.dump_info = self.game.as_ref().and_then(|g| dump::validate(g).ok());
        self.memory = detect::memory();
        self.saves_at = None;
        self.missing = deps::missing();
        self.versions = Versions::read(&self.port_dir, self.game.as_deref());
        self.protons = detect::protons();
        self.auto_proton = detect::proton();
        self.port_outdated = self.selected.as_ref().is_some_and(|(kind, _)| {
            runner::looks_installed(&self.port_dir)
                && !runner::same_repo(&self.port_dir, launcher_core::port::repo(*kind))
        });
    }

    /// Cambia de pantalla y recuerda la elección.
    fn go(&mut self, screen: Screen) {
        if self.screen == screen {
            return;
        }
        self.screen = screen;
        self.page_transition_started = Some(Instant::now());
        if screen == Screen::AcercaDe {
            self.acerca_since = Some(Instant::now());
        }
        if screen == Screen::Registro {
            self.reload_log();
        }
        if screen == Screen::Ajustes {
            self.protons = detect::protons();
            self.auto_proton = detect::proton();
        }
        self.schedule_save();
    }

    pub(crate) fn page_enter_progress(&self) -> f32 {
        self.page_transition_started
            .map(|started| (started.elapsed().as_secs_f32() / 0.24).clamp(0.0, 1.0))
            .unwrap_or(1.0)
    }

    /// Agenda el guardado: arrastrar un deslizador o escribir no reescribe
    /// `run.conf` en cada cuadro.
    fn schedule_save(&mut self) {
        self.save_due = Some(Instant::now() + Duration::from_millis(450));
    }

    /// Progreso aproximado de la cola actual (0–1), por pasos.
    fn queue_progress(&self) -> f32 {
        if self.steps_total == 0 {
            return 0.5;
        }
        let running = usize::from(self.busy());
        let done = self.steps_total.saturating_sub(self.queue.len() + running);
        (done as f32 + 0.5 * running as f32) / self.steps_total as f32
    }

    /// Lo que el campo aurora debe mostrar ahora.
    pub(crate) fn mood(&self) -> widgets::Mood {
        if self.busy() || !self.queue.is_empty() {
            return widgets::Mood::Busy {
                progress: self.queue_progress(),
            };
        }
        let failed = self
            .job
            .as_ref()
            .is_some_and(|j| j.finished_ok() == Some(false));
        if failed {
            return widgets::Mood::Error;
        }
        if self.game.is_none() {
            widgets::Mood::Idle
        } else if self.installed() {
            widgets::Mood::Ready
        } else {
            widgets::Mood::Pending
        }
    }

    fn busy(&self) -> bool {
        self.job.as_ref().is_some_and(|j| j.is_running())
    }

    fn say(&mut self, text: impl Into<String>, error: bool) {
        let text = text.into();
        self.toasts.push(Toast {
            text,
            error,
            at: Instant::now(),
        });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
    }

    fn installed(&self) -> bool {
        runner::has_binary(&self.port_dir)
    }

    /// Avisos de compatibilidad de la GPU elegida (vacío si está probada).
    fn gpu_caveats(&self) -> Vec<String> {
        self.selected
            .as_ref()
            .map(|(kind, gpu)| detect::caveats(*kind, gpu))
            .unwrap_or_default()
    }

    /// Guarda preferencias y, si hay juego, `run.conf` (con idioma).
    fn save(&mut self) {
        self.settings.dir = self.dir_amd.to_string_lossy().to_string();
        self.settings.dir_nvidia = self.dir_nvidia.to_string_lossy().to_string();
        self.settings.game = self
            .game
            .as_ref()
            .map(|g| g.to_string_lossy().to_string())
            .unwrap_or_default();
        self.settings.console = self.console.clone();
        self.settings.output = self.output.clone();
        self.settings.rt = self.rt;
        self.settings.lang = i18n::code().to_string();
        self.settings.screen = self.screen.code().to_string();
        self.settings.close_on_play = self.close_on_play;
        self.settings.auto_prepare = self.auto_prepare;
        self.settings.pipeline_progress = self.pipeline_progress;
        self.settings.fsr4 = self.fsr4;
        self.settings.fsr_preset = self.fsr_preset.clone();
        self.settings.frame_gen = self.frame_gen;
        self.settings.backend = self.backend.clone();
        self.settings.auto_update = self.auto_update;
        self.settings.menu_key = self.menu_key.clone();
        self.settings.proton = self.proton.clone().unwrap_or_default();
        self.settings.zrox_enabled = self.zrox_enabled;
        self.settings.zrox_key = self.zrox_key.clone();
        let _ = self.settings.save();

        if let Some(game) = self.game.clone() {
            let _ = config::write_with(
                &self.port_dir,
                &game,
                &self.console,
                &self.output,
                self.rt,
                Some(i18n::code()),
            );
            if let Some((kind, gpu)) = &self.selected {
                let _ = config::set_backend(&self.port_dir, kind.id());
                let _ = config::apply_memory_profile(&self.port_dir, *kind, gpu);
            }
            let _ = config::set_menu_key(&self.port_dir, &self.menu_key);
            let _ = config::set_proton(&self.port_dir, self.proton.as_deref().map(Path::new));
            let path = self.port_dir.join("run.conf");
            let mut conf = config::RunConf::load(&path);
            fsr::write_conf(
                &mut conf,
                &self.console,
                self.fsr4,
                &self.fsr_preset,
                self.frame_gen,
            );
            let _ = conf.save(&path);
        }
    }

    fn choose_game(&mut self) {
        if let Some(dir) = rfd::FileDialog::new()
            .set_title("Carpeta de datos del juego")
            .pick_folder()
        {
            match dump::validate(&dir) {
                Ok(d) => {
                    self.settings.game_version = d.version.clone().unwrap_or_default();
                    self.game = Some(dir);
                    self.save();
                    self.refresh();
                    self.say(format!("dump válido · {:.0} GB", d.size_gb()), false);
                }
                Err(errors) => {
                    self.say(format!("no es un dump válido: {}", errors.join(", ")), true);
                }
            }
        }
    }

    // ------------------------------------------------------------ acciones

    fn enqueue(&mut self, steps: &[Step]) {
        if !self.busy() && self.queue.is_empty() {
            self.steps_total = 0;
            self.plan.clear();
            self.failed_step = None;
            self.queue_started = Some(Instant::now());
        }
        self.steps_total += steps.len();
        self.plan.extend_from_slice(steps);
        self.queue.extend_from_slice(steps);
        self.pump();
    }

    fn pump(&mut self) {
        if self.busy() {
            return;
        }
        let Some(step) = self.queue.first().copied() else {
            return;
        };
        self.queue.remove(0);
        self.run_step(step);
    }

    fn run_step(&mut self, step: Step) {
        match step {
            Step::Deps => self.start_deps_job(),
            Step::Clone => self.start_clone_job(),
            Step::Patch => self.start_patch_job(),
            Step::Build => self.start_build_job(),
            Step::Prepare => self.start_prepare_job(),
        }
    }

    fn start_job(&mut self, job: std::io::Result<Job>, what: &str) {
        match job {
            Ok(job) => {
                self.job = Some(job);
                self.job_reported = false;
                self.say(what, false);
            }
            Err(err) => {
                self.queue.clear();
                self.say(format!("no pude lanzar {what}: {err}"), true);
            }
        }
    }

    fn start_deps_job(&mut self) {
        if self.missing.is_empty() {
            self.say("las dependencias ya están instaladas", false);
            self.pump();
            return;
        }
        let mut pkgs = deps::packages(&self.missing);
        pkgs.extend_from_slice(deps::MESA_LIBS);
        pkgs.sort_unstable();
        pkgs.dedup();
        let program = if detect::pkexec().is_some() {
            "pkexec"
        } else {
            "sudo"
        };
        let mut args = vec![
            "pacman".to_string(),
            "-S".into(),
            "--needed".into(),
            "--noconfirm".into(),
        ];
        args.extend(pkgs.iter().map(|p| p.to_string()));
        let job = Job::spawn(Path::new("/"), program, &args, &[], "paquetes del sistema");
        self.start_job(job, "instalando dependencias del sistema");
    }

    fn start_clone_job(&mut self) {
        let Some((kind, _)) = &self.selected else {
            self.queue.clear();
            self.say(
                self.selection_error
                    .clone()
                    .unwrap_or_else(|| "no hay una GPU compatible".to_string()),
                true,
            );
            return;
        };
        let repo = launcher_core::port::repo(*kind);
        if runner::looks_installed(&self.port_dir) && runner::same_repo(&self.port_dir, repo) {
            self.pump();
            return;
        }
        if self.port_dir.exists() {
            self.say(
                i18n::tr_args(
                    "instalación desde cero: borrando {}",
                    &[&self.port_dir.display()],
                ),
                false,
            );
        }
        if let Err(err) = launcher_core::port::wipe(&self.port_dir) {
            self.say(err, true);
            return;
        }
        let parent = self
            .port_dir
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| self.port_dir.clone());
        let args = vec![
            "clone".to_string(),
            "--quiet".to_string(),
            repo.to_string(),
            self.port_dir.to_string_lossy().to_string(),
        ];
        let job = Job::spawn(&parent, "git", &args, &[], "descargando el port");
        self.start_job(job, "descargando el port desde GitHub");
    }

    fn start_patch_job(&mut self) {
        let Some((kind, _)) = &self.selected else {
            self.queue.clear();
            self.say(
                self.selection_error
                    .clone()
                    .unwrap_or_else(|| "no hay una GPU compatible".to_string()),
                true,
            );
            return;
        };
        match launcher_core::patches::apply(
            &self.port_dir,
            launcher_core::patches::for_backend(*kind),
        ) {
            Ok(()) => self.pump(),
            Err(err) => {
                self.queue.clear();
                let _ = std::process::Command::new("git")
                    .args(["reset", "--hard", "HEAD"])
                    .current_dir(&self.port_dir)
                    .status();
                self.say(err, true);
            }
        }
    }

    fn start_build_job(&mut self) {
        if let Some(game) = self.game.clone() {
            if let Err(err) = config::write_with(
                &self.port_dir,
                &game,
                &self.console,
                &self.output,
                self.rt,
                Some(i18n::code()),
            ) {
                self.say(format!("no pude escribir run.conf: {err}"), true);
                return;
            }
            if let Some((kind, gpu)) = &self.selected {
                let _ = config::set_backend(&self.port_dir, kind.id());
                let _ = config::apply_memory_profile(&self.port_dir, *kind, gpu);
            }
            let _ = config::set_menu_key(&self.port_dir, &self.menu_key);
        }
        let job = Job::spawn(
            &self.port_dir,
            "./setup.sh",
            &[],
            &[("XWIN_ACCEPT_LICENSE", "true"), ("ACCEPT_MS_LICENSE", "1")],
            "compilando el port",
        );
        self.start_job(job, "compilando el port (Mesa, vkd3d y victory.exe)");
    }

    fn start_prepare_job(&mut self) {
        if !self.installed() {
            self.say("el port no está compilado todavía", true);
            return;
        }
        let script = match launcher_core::prepare::script_path(&self.port_dir) {
            Ok(path) => path,
            Err(err) => {
                self.say(format!("no pude escribir el script de caché: {err}"), true);
                return;
            }
        };
        let root = self.port_dir.to_string_lossy().to_string();
        let job = Job::spawn(
            &self.port_dir,
            "bash",
            &[script.to_string_lossy().to_string(), "all".into()],
            &[("VICTORY_ROOT", root.as_str())],
            "preparando la caché",
        );
        self.start_job(job, "precompilando shaders y pipelines");
    }

    fn play(&mut self) {
        if self.selected.is_none() {
            self.say(
                self.selection_error
                    .clone()
                    .unwrap_or_else(|| "no hay una GPU compatible".to_string()),
                true,
            );
            return;
        }
        if !self.installed() {
            self.say("todavía no está compilado: usa Instalar", true);
            return;
        }
        if let Some((kind, _)) = &self.selected {
            if !runner::same_repo(&self.port_dir, launcher_core::port::repo(*kind)) {
                self.say(
                    "el port instalado no es el repositorio oficial esperado; ejecuta Instalar / reparar",
                    true,
                );
                return;
            }
        }
        let Some(game) = self.game.clone() else {
            self.say("elige primero la carpeta del juego", true);
            self.go(Screen::Inicio);
            return;
        };
        if let Some((kind, _)) = &self.selected {
            let marker = self.port_dir.join(".victory-backend");
            match std::fs::read_to_string(&marker) {
                Ok(text) if text.trim() != kind.id() => {
                    self.say(
                        "el port se compiló para otro backend; ejecuta Instalar / reparar",
                        true,
                    );
                    return;
                }
                Ok(_) => {}
                Err(_) => {
                    let _ = std::fs::write(&marker, kind.id());
                }
            }
        }
        if let Err(err) = config::write_with(
            &self.port_dir,
            &game,
            &self.console,
            &self.output,
            self.rt,
            Some(i18n::code()),
        ) {
            self.say(format!("no pude escribir run.conf: {err}"), true);
            return;
        }
        if let Some((kind, gpu)) = &self.selected {
            let _ = config::set_backend(&self.port_dir, kind.id());
            let _ = config::apply_memory_profile(&self.port_dir, *kind, gpu);
        }
        let _ = config::set_menu_key(&self.port_dir, &self.menu_key);
        match spawn_detached(&self.port_dir, "./run.sh", &["play".to_string()]) {
            Ok(run) => {
                self.say(
                    "juego lanzado; tarda ~1 min en abrir la ventana (F3 muestra el overlay)",
                    false,
                );
                if self.pipeline_progress
                    && launcher_core::pipelines::first_run_expected(&self.port_dir)
                {
                    self.spawn_pipeline_watcher(run.pid);
                    self.say(
                        "si el juego cierra para preparar pipelines, se abrirá una ventana con el progreso",
                        false,
                    );
                }
                self.start_zrox();
                if self.close_on_play {
                    self.close_at = Some(Instant::now() + Duration::from_millis(1500));
                }
            }
            Err(err) => self.say(format!("no pude lanzar el juego: {err}"), true),
        }
    }

    /// Lanza el vigilante que abrirá la ventana de progreso si el juego cierra
    /// para preparar pipelines. Va en su propia sesión: sobrevive al cierre del
    /// lanzador.
    fn spawn_pipeline_watcher(&self, run_pid: u32) {
        let exe = std::env::var_os("APPIMAGE")
            .map(PathBuf::from)
            .filter(|path| path.is_file())
            .or_else(|| std::env::current_exe().ok());
        let Some(exe) = exe else {
            return;
        };
        let port_dir =
            std::fs::canonicalize(&self.port_dir).unwrap_or_else(|_| self.port_dir.clone());
        let mut command = std::process::Command::new(&exe);
        command
            .arg("--wait-pipelines")
            .arg(&port_dir)
            .arg("--run-pid")
            .arg(run_pid.to_string())
            .arg("--launcher-exe")
            .arg(&exe)
            .current_dir(&port_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        for var in [
            "APPIMAGE",
            "APPDIR",
            "ARGV0",
            "OWD",
            "LD_LIBRARY_PATH",
            "LD_PRELOAD",
        ] {
            command.env_remove(var);
        }
        unsafe {
            command.pre_exec(|| {
                libc::setsid();
                Ok(())
            });
        }
        let _ = command.spawn();
    }

    /// Configura y lanza Z-ROX con el Wine del port, si está activado.
    pub(crate) fn start_zrox(&mut self) {
        if !self.zrox_enabled {
            return;
        }
        let Some(exe) = launcher_core::zrox::exe_path(&self.port_dir) else {
            self.say(
                "Z-ROX está activado pero no encuentro Z-ROX.exe; impórtalo en Ajustes",
                true,
            );
            return;
        };
        let key = self.zrox_key.trim();
        let key = if key.is_empty() {
            launcher_core::zrox::DEFAULT_KEY.to_string()
        } else {
            key.to_string()
        };
        let game = self.game.clone().unwrap_or_else(|| self.port_dir.clone());
        if let Err(err) = launcher_core::zrox::write_config(&game, true, &key) {
            self.say(format!("Z-ROX: {err}"), true);
            return;
        }
        match launcher_core::zrox::spawn(&self.port_dir, &game, &exe) {
            Ok(log) => self.say(
                format!("Z-ROX inyectándose · menú: {key} · log: {}", log.display()),
                false,
            ),
            Err(err) => self.say(format!("Z-ROX: {err}"), true),
        }
    }

    fn install(&mut self) {
        if self.selected.is_none() {
            self.say(
                self.selection_error
                    .clone()
                    .unwrap_or_else(|| "no hay una GPU compatible".to_string()),
                true,
            );
            return;
        }
        if self.game.is_none() {
            self.say("elige primero la carpeta del juego", true);
            return;
        }
        let mut steps = Vec::new();
        if !self.missing.is_empty() {
            steps.push(Step::Deps);
        }
        let Some((kind, _)) = &self.selected else {
            return;
        };
        let repo = launcher_core::port::repo(*kind);
        let outdated =
            runner::looks_installed(&self.port_dir) && !runner::same_repo(&self.port_dir, repo);
        if !runner::looks_installed(&self.port_dir) || outdated {
            steps.push(Step::Clone);
        }
        steps.push(Step::Patch);
        steps.push(Step::Build);
        if self.auto_prepare {
            steps.push(Step::Prepare);
        }
        self.go(Screen::Mantenimiento);
        self.enqueue(&steps);
    }

    fn check_updates(&mut self) {
        if self.update_rx.is_some() || !runner::looks_installed(&self.port_dir) {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let dir = self.port_dir.clone();
        std::thread::spawn(move || {
            let _ = tx.send(updater::check(&dir));
        });
        self.update_rx = Some(rx);
        self.update_checked = true;
        self.update_applied = false;
    }

    fn poll_updates(&mut self) {
        let Some(rx) = &self.update_rx else { return };
        match rx.try_recv() {
            Ok(Ok(info)) => {
                self.update = info;
                self.update_rx = None;
            }
            Ok(Err(err)) => {
                self.update_rx = None;
                self.update_error = Some(err);
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => self.update_rx = None,
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
        if self.auto_update
            && !self.update_applied
            && !self.busy()
            && !runner::game_running()
            && self
                .update
                .as_ref()
                .is_some_and(|info| !info.commits.is_empty())
        {
            self.update_applied = true;
            self.apply_update();
        }
    }

    // ------------------------------------------------------------- pintado

    /// Cabecera: marca a la izquierda y las pantallas como pestañas píldora.
    fn header(&mut self, ctx: &egui::Context) {
        let mut navigate = None;
        let mut toggle_sidebar = false;
        let width = if self.sidebar_collapsed { 78.0 } else { 224.0 };
        egui::SidePanel::left("navegacion")
            .exact_width(width)
            .resizable(false)
            .show_separator_line(false)
            .frame(widgets::panel_frame(
                egui::Color32::TRANSPARENT,
                egui::Margin {
                    left: if self.sidebar_collapsed { 10 } else { 14 },
                    right: if self.sidebar_collapsed { 10 } else { 14 },
                    top: 18,
                    bottom: 14,
                },
            ))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    if let Some(logo) = &self.brand_logo {
                        let size = if self.sidebar_collapsed { 42.0 } else { 54.0 };
                        ui.add(egui::Image::new(logo).fit_to_exact_size(egui::vec2(size, size)));
                    }
                    if !self.sidebar_collapsed {
                        ui.add_space(10.0);
                        widgets::wordmark(ui);
                        ui.label(
                            RichText::new("Nexus Studios")
                                .size(11.0)
                                .color(theme::FAINT),
                        );
                    }
                });
                ui.add_space(14.0);
                let toggle = widgets::sidebar_button(
                    ui,
                    false,
                    if self.sidebar_collapsed { "›" } else { "‹" },
                    if self.sidebar_collapsed {
                        ""
                    } else {
                        i18n::tr("Ocultar barra")
                    },
                );
                let toggle_clicked = toggle.clicked();
                if self.sidebar_collapsed {
                    toggle.on_hover_text(i18n::tr("Mostrar barra lateral"));
                }
                if toggle_clicked {
                    toggle_sidebar = true;
                }
                ui.add_space(14.0);
                let mut go = None;
                for screen in [
                    Screen::Inicio,
                    Screen::Partidas,
                    Screen::Mantenimiento,
                    Screen::Registro,
                    Screen::Ajustes,
                ] {
                    let button = widgets::sidebar_button(
                        ui,
                        self.screen == screen,
                        screen.icon(),
                        if self.sidebar_collapsed {
                            ""
                        } else {
                            screen.label()
                        },
                    );
                    let clicked = button.clicked();
                    if self.sidebar_collapsed {
                        button.on_hover_text(screen.label());
                    }
                    if clicked {
                        go = Some(screen);
                    }
                    ui.add_space(4.0);
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    let button = widgets::sidebar_button(
                        ui,
                        self.screen == Screen::AcercaDe,
                        Screen::AcercaDe.icon(),
                        if self.sidebar_collapsed {
                            ""
                        } else {
                            Screen::AcercaDe.label()
                        },
                    );
                    let clicked = button.clicked();
                    if self.sidebar_collapsed {
                        button.on_hover_text(Screen::AcercaDe.label());
                    }
                    if clicked {
                        go = Some(Screen::AcercaDe);
                    }
                });
                navigate = go;
            });
        if toggle_sidebar {
            self.sidebar_collapsed = !self.sidebar_collapsed;
        }
        if let Some(screen) = navigate {
            self.go(screen);
        }
    }

    fn status_bar(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.job else { return };
        // En Inicio y Mantenimiento el trabajo ya está a la vista.
        if matches!(self.screen, Screen::Inicio | Screen::Mantenimiento) || !job.is_running() {
            return;
        }
        let title = job.title.clone();
        let mut open = false;
        egui::TopBottomPanel::bottom("estado")
            .show_separator_line(false)
            .frame(widgets::panel_frame(
                egui::Color32::TRANSPARENT,
                egui::Margin::symmetric(28, 12),
            ))
            .show(ctx, |ui| {
                widgets::glass_with(ui, theme::GLASS, theme::STROKE, 12, |ui| {
                    ui.horizontal(|ui| {
                        ui.add(egui::Spinner::new().size(14.0).color(theme::ACCENT_HOVER));
                        ui.label(theme::mid(&title, theme::NOTE + 0.5).color(theme::TEXT));
                        ui.label(
                            egui::RichText::new(format!("{:.0} %", self.queue_progress() * 100.0))
                                .size(theme::NOTE)
                                .color(theme::FAINT),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if widgets::text_link(ui, i18n::tr("Ver el progreso")).clicked() {
                                open = true;
                            }
                        });
                    });
                });
            });
        if open {
            self.go(Screen::Inicio);
        }
    }

    fn toasts(&self, ctx: &egui::Context) {
        if self.toasts.is_empty() {
            return;
        }
        egui::Area::new(egui::Id::new("avisos"))
            .anchor(Align2::RIGHT_BOTTOM, egui::vec2(-24.0, -24.0))
            .interactable(false)
            .show(ctx, |ui| {
                for toast in &self.toasts {
                    let color = if toast.error { theme::FAIL } else { theme::OK };
                    egui::Frame::new()
                        .fill(theme::POPUP)
                        .stroke(egui::Stroke::new(1.0_f32, theme::STROKE))
                        .corner_radius(egui::CornerRadius::same(16))
                        .inner_margin(egui::Margin::symmetric(16, 12))
                        .shadow(theme::shadow(8, 22, 160))
                        .show(ui, |ui| {
                            ui.set_max_width(380.0);
                            ui.horizontal_top(|ui| {
                                ui.label(
                                    theme::icon(
                                        if toast.error {
                                            theme::ICON_ERROR
                                        } else {
                                            theme::ICON_CHECK
                                        },
                                        16.0,
                                    )
                                    .color(color),
                                );
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&toast.text)
                                            .size(theme::NOTE + 0.5)
                                            .color(theme::TEXT),
                                    )
                                    .wrap(),
                                );
                            });
                        });
                    ui.add_space(8.0);
                }
            });
    }
}

fn detect_game(port_dir: &Path) -> Option<PathBuf> {
    let conf = config::RunConf::load(&port_dir.join("run.conf"));
    if let Some(game) = conf.get("GAME") {
        let path = PathBuf::from(game);
        if path.join("game_scarlett_master.exe").is_file() {
            return Some(path);
        }
    }
    dump::find()
}

fn load_brand_logo(ctx: &egui::Context) -> egui::TextureHandle {
    let rgba = image::load_from_memory(include_bytes!(
        "../../../packaging/appimage/victory-launcher.png"
    ))
    .expect("embedded launcher logo must be a valid PNG")
    .resize_exact(512, 512, image::imageops::FilterType::Lanczos3)
    .to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
    ctx.load_texture(
        "vi-launcher-brand-logo",
        image,
        egui::TextureOptions::LINEAR,
    )
}

impl eframe::App for App {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // El guardado es diferido: si se cierra la ventana antes de que venza,
        // aplica ahora los ajustes pendientes en vez de perderlos.
        if self.save_due.take().is_some() {
            self.save();
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        crate::shot::tick(ctx);
        ctx.request_repaint_after(Duration::from_millis(60));
        if self.brand_logo.is_none() {
            self.brand_logo = Some(load_brand_logo(ctx));
        }
        self.poll_updates();

        // Fondo: negro con los dos brillos, detrás de todo.
        let mood = self.mood();
        if matches!(mood, widgets::Mood::Busy { .. }) {
            // Los brillos derivan mientras hay trabajo; a ~20 fps basta.
            ctx.request_repaint_after(Duration::from_millis(50));
        }
        widgets::backdrop(
            &ctx.layer_painter(egui::LayerId::background()),
            ctx.screen_rect(),
            mood,
            ctx.input(|i| i.time),
        );

        // Trabajo terminado → avisar y seguir con la cola.
        if let Some(job) = &self.job {
            if job.is_running() {
                ctx.request_repaint_after(Duration::from_millis(250));
            } else if !self.job_reported {
                self.job_reported = true;
                let (title, ok) = (job.title.clone(), job.finished_ok().unwrap_or(false));
                if ok {
                    self.say(format!("{title}: terminado"), false);
                    if title.contains("compilando") {
                        if let Some((kind, _)) = &self.selected {
                            let _ =
                                std::fs::write(self.port_dir.join(".victory-backend"), kind.id());
                        }
                    }
                } else {
                    if title.contains("actualizando el port") {
                        let patch_failed = self.job.as_ref().is_some_and(|job| {
                            job.tail(120)
                                .iter()
                                .any(|line| line.contains("ya no aplica"))
                        });
                        if patch_failed {
                            self.update_error = Some(
                                "Un parche del launcher ya no aplica con el port oficial. \
                                 Puedes actualizar sin parches; mientras tanto no tendrás \
                                 la tecla configurable del menú del juego."
                                    .to_string(),
                            );
                        }
                    }
                    self.say(format!("{title}: terminó con errores"), true);
                    if self.steps_total > 0 {
                        self.failed_step =
                            Some(self.steps_total.saturating_sub(self.queue.len() + 1));
                    }
                    self.queue.clear();
                }
                self.refresh();
            }
        }
        if !self.busy() && !self.queue.is_empty() {
            self.pump();
        }

        // Guardar tamaño y posición de la ventana cada 2 s si cambiaron.
        if self.last_geometry.elapsed() > Duration::from_secs(2) {
            self.last_geometry = Instant::now();
            let size = ctx
                .input(|i| i.viewport().inner_rect)
                .map(|r| r.size())
                .unwrap_or_else(|| ctx.screen_rect().size());
            {
                let (w, h) = (size.x, size.y);
                if (w - self.settings.win_w).abs() > 1.0 || (h - self.settings.win_h).abs() > 1.0 {
                    self.settings.win_w = w;
                    self.settings.win_h = h;
                    if let Some(outer) = ctx.input(|i| i.viewport().outer_rect) {
                        self.settings.win_x = outer.min.x;
                        self.settings.win_y = outer.min.y;
                    }
                    let _ = self.settings.save();
                }
            }
        }
        if !self.toasts.is_empty() {
            // Repintar solo cuando caduque el próximo aviso.
            let life = |t: &Toast| {
                if t.error {
                    Duration::from_secs(10)
                } else {
                    Duration::from_secs(5)
                }
            };
            let now = Instant::now();
            self.toasts.retain(|t| now.duration_since(t.at) < life(t));
            if let Some(next) = self.toasts.iter().map(|t| t.at + life(t)).min() {
                ctx.request_repaint_after(next.saturating_duration_since(now));
            }
        }

        // Guardado diferido de ajustes.
        if let Some(due) = self.save_due {
            if Instant::now() >= due {
                self.save_due = None;
                self.save();
                self.saved_at = Some(Instant::now());
            } else {
                ctx.request_repaint_after(due - Instant::now());
            }
        }

        self.header(ctx);
        self.status_bar(ctx);

        if let Some(at) = self.close_at {
            if Instant::now() >= at {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                ctx.request_repaint_after(Duration::from_millis(150));
            }
        }

        let central = egui::CentralPanel::default()
            .frame(widgets::panel_frame(
                egui::Color32::TRANSPARENT,
                egui::Margin {
                    left: 0,
                    right: 0,
                    top: 8,
                    bottom: 16,
                },
            ))
            .show(ctx, |ui| match self.screen {
                // Pantallas de lectura: columna centrada que se desplaza entera.
                Screen::Inicio | Screen::Partidas | Screen::Ajustes | Screen::AcercaDe => {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            widgets::centered(ui, 920.0, |ui| match self.screen {
                                Screen::Inicio => self.screen_inicio(ui),
                                Screen::Partidas => self.screen_partidas(ui),
                                Screen::Ajustes => self.screen_ajustes(ui),
                                Screen::AcercaDe => self.screen_acerca_de(ui),
                                _ => unreachable!(),
                            });
                            ui.add_space(24.0);
                        });
                }
                // Pantallas con registro: ocupan el alto y desplazan por dentro.
                Screen::Mantenimiento => {
                    widgets::centered(ui, 1120.0, |ui| self.screen_mantenimiento(ui));
                }
                Screen::Registro => {
                    widgets::centered(ui, 1120.0, |ui| self.screen_registro(ui));
                }
            });
        if let Some(started) = self.page_transition_started {
            let progress = started.elapsed().as_secs_f32() / 0.24;
            if progress >= 1.0 {
                self.page_transition_started = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(16));
                let alpha = ((1.0 - progress) * 28.0) as u8;
                ctx.layer_painter(egui::LayerId::new(
                    egui::Order::Foreground,
                    egui::Id::new("section-transition"),
                ))
                .rect_filled(
                    central.response.rect,
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgba_unmultiplied(38, 28, 54, alpha),
                );
            }
        }

        self.toasts(ctx);
    }
}

/// Arranca la ventana con el tema aplicado.
pub fn run(port_dir: PathBuf) -> eframe::Result {
    let settings = Settings::load();
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size(if settings.win_w >= 900.0 && settings.win_h >= 560.0 {
            [settings.win_w, settings.win_h]
        } else {
            [1060.0, 720.0]
        })
        .with_min_inner_size([900.0, 560.0])
        .with_title("VI LAUNCHER");
    if settings.win_x != 0.0 || settings.win_y != 0.0 {
        viewport = viewport.with_position([settings.win_x, settings.win_y]);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "VI LAUNCHER",
        options,
        Box::new(move |cc| {
            theme::apply(&cc.egui_ctx);
            let app = App::new(port_dir);
            cc.egui_ctx
                .set_zoom_factor(app.settings.zoom.clamp(0.85, 1.4));
            Ok(Box::new(app))
        }),
    )
}
