//! `victory-launcher`: instalador y lanzador de VIctory xmem.
//!
//! Fase 1: modo `--headless` con diagnóstico, instalación y configuración.
//! La interfaz egui llega en la fase 2 y reutiliza `launcher-core`.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use anyhow::{bail, Context, Result};
use clap::Parser;

use launcher_core::{config, deps, detect, dump, runner, version};

mod job;
mod shot;
mod theme;
mod ui;
mod watch;
mod widgets;

#[derive(Parser, Debug)]
#[command(
    name = "victory-launcher",
    version,
    about = "Instalador y lanzador de VIctory xmem"
)]
struct Cli {
    /// Modo sin interfaz: imprime el resultado y sale
    #[arg(long)]
    headless: bool,

    /// Diagnóstico del sistema y del dump
    #[arg(long)]
    check: bool,

    /// Instalar o reparar el port
    #[arg(long)]
    install: bool,

    /// Actualizar el port desde GitHub
    #[arg(long)]
    update: bool,

    /// Ruta del dump (si se omite, se busca)
    #[arg(long, value_name = "RUTA")]
    game: Option<PathBuf>,

    /// Directorio del port (por defecto ~/VIctory-xmem)
    #[arg(long, value_name = "RUTA")]
    dir: Option<PathBuf>,

    /// Perfil de consola (series-x o series-s)
    #[arg(long, default_value = "series-x")]
    console: String,

    /// Resolución de render (por defecto según la GPU)
    #[arg(long)]
    output: Option<String>,

    /// Activar ray tracing
    #[arg(long)]
    rt: bool,

    /// Sólo escribir la configuración, sin compilar
    #[arg(long)]
    no_build: bool,

    /// Precompilar shaders al terminar el build
    #[arg(long)]
    with_shaders: bool,

    /// Instalar los paquetes que falten con pkexec o sudo
    #[arg(long)]
    install_deps: bool,

    /// Diagnóstico en JSON
    #[arg(long)]
    json: bool,

    /// Interno: vigila una partida y abre la ventana de progreso de pipelines
    #[arg(long, value_name = "RUTA", hide = true)]
    wait_pipelines: Option<PathBuf>,

    /// Interno: muestra la ventana de progreso de pipelines
    #[arg(long, value_name = "RUTA", hide = true)]
    progress_window: Option<PathBuf>,

    /// Interno: PID de `run.sh` que prepara los pipelines
    #[arg(long, value_name = "PID", hide = true)]
    run_pid: Option<u32>,

    /// Interno: ejecutable que abrirá la ventana de progreso
    #[arg(long, value_name = "RUTA", hide = true)]
    launcher_exe: Option<PathBuf>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    // Ventana de progreso y vigilante: procesos internos del lanzador.
    if let Some(dir) = cli.progress_window.clone() {
        return match ui::progreso::run(dir, cli.run_pid.unwrap_or(0)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err:#}");
                ExitCode::FAILURE
            }
        };
    }
    if let Some(dir) = cli.wait_pipelines.clone() {
        return watch::run(dir, cli.run_pid.unwrap_or(0), cli.launcher_exe.clone());
    }

    // Sin ninguna orden de línea de comandos, se abre la interfaz.
    if !cli.headless && !cli.check && !cli.install && !cli.update {
        let port_dir = resolve_port_dir(&cli);
        return match ui::run(port_dir) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: {err:#}");
                ExitCode::FAILURE
            }
        };
    }

    match run(cli) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode> {
    let port_dir = resolve_port_dir(&cli);
    let game = resolve_game(&cli);

    if cli.update {
        return update(&port_dir, game.as_deref());
    }
    if cli.install {
        return install(&cli, &port_dir, game.as_deref());
    }
    check(&cli, &port_dir, game.as_deref())
}

// ------------------------------------------------------------------ rutas

fn resolve_port_dir(cli: &Cli) -> PathBuf {
    if let Some(dir) = &cli.dir {
        return dir.clone();
    }
    if let Ok(cwd) = std::env::current_dir() {
        if runner::looks_installed(&cwd) {
            return cwd;
        }
    }
    let backend = detect::choose(&detect::gpus(), "auto")
        .ok()
        .map(|(kind, _)| kind)
        .unwrap_or(detect::Backend::Amd);
    launcher_core::port::default_dir(backend)
}

fn resolve_game(cli: &Cli) -> Option<PathBuf> {
    if let Some(game) = &cli.game {
        return Some(game.clone());
    }
    // Si el port ya tiene run.conf, respetar su GAME.
    let conf = config::RunConf::load(&resolve_port_dir(cli).join("run.conf"));
    if let Some(game) = conf.get("GAME") {
        let path = PathBuf::from(game);
        if path.join("game_scarlett_master.exe").is_file() {
            return Some(path);
        }
    }
    dump::find()
}

// ------------------------------------------------------------- diagnóstico

fn check(cli: &Cli, port_dir: &Path, game: Option<&Path>) -> Result<ExitCode> {
    let report = detect::Report::environment(game);
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("VIctory xmem — diagnóstico\n");
        for c in &report.checks {
            println!("  {} {:<22} {}", mark(c.status), c.name, c.detail);
        }
    }

    let missing = deps::missing();
    if !missing.is_empty() {
        let names: Vec<&str> = missing.iter().map(|t| t.cmd).collect();
        println!("\n  Faltan herramientas: {}", names.join(", "));
        if let Some(cmd) = deps::pacman_command(&missing) {
            println!("  {cmd}");
        }
    }

    let versions = version::Versions::read(port_dir, game);
    println!(
        "\n  repo {} · mesa {} · vkd3d {} · dump {} · lanzador {}",
        versions.repo.as_deref().unwrap_or("—"),
        versions.mesa.as_deref().unwrap_or("—"),
        versions.vkd3d.as_deref().unwrap_or("—"),
        versions.game.as_deref().unwrap_or("—"),
        versions.launcher,
    );

    if report.has_failures() || !missing.is_empty() {
        Ok(ExitCode::FAILURE)
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

fn mark(status: detect::Status) -> &'static str {
    match status {
        detect::Status::Ok => "\x1b[32mok  \x1b[0m",
        detect::Status::Warn => "\x1b[33maviso\x1b[0m",
        detect::Status::Fail => "\x1b[31mfallo\x1b[0m",
    }
}

// ---------------------------------------------------------------- instalar

fn install(cli: &Cli, port_dir: &Path, game: Option<&Path>) -> Result<ExitCode> {
    let game = match game {
        Some(game) => game.to_path_buf(),
        None => bail!("no encuentro el dump: pase --game /ruta/a/GTA\\ VI\\ XBOX"),
    };
    let dump = dump::validate(&game).map_err(|errors| {
        anyhow::anyhow!(
            "{} no es un dump válido: {}",
            game.display(),
            errors.join(", ")
        )
    })?;

    println!("==> dump: {} ({:.0} GB)", game.display(), dump.size_gb());

    let missing = deps::missing();
    if !missing.is_empty() {
        let names: Vec<&str> = missing.iter().map(|t| t.cmd).collect();
        println!("==> faltan herramientas: {}", names.join(", "));
        if !cli.install_deps {
            if let Some(cmd) = deps::pacman_command(&missing) {
                println!("    instálelas con:\n    {cmd}\n    o repita con --install-deps");
            }
            bail!("faltan dependencias del sistema");
        }
        let mut pkgs = deps::packages(&missing);
        pkgs.extend_from_slice(deps::MESA_LIBS);
        pkgs.sort_unstable();
        pkgs.dedup();
        let mut args = vec!["-S", "--needed", "--noconfirm"];
        args.extend(pkgs.iter().copied());
        let program = if detect::pkexec().is_some() {
            "pkexec"
        } else {
            "sudo"
        };
        let status = runner::run_streamed(
            Path::new("/"),
            program,
            &{
                let mut v = vec!["pacman"];
                v.extend(args.iter().copied());
                v
            },
            |line| println!("{line}"),
        )?;
        if !status.success() {
            bail!("la instalación de paquetes falló");
        }
        if !deps::missing().is_empty() {
            bail!("siguen faltando herramientas después de instalar");
        }
    }

    let selection = detect::choose(&detect::gpus(), "auto");
    let kind = match &selection {
        Ok((kind, _)) => *kind,
        Err(err) => bail!("{err}"),
    };
    let repo = launcher_core::port::repo(kind);
    let outdated = runner::looks_installed(port_dir) && !runner::same_repo(port_dir, repo);
    if !runner::looks_installed(port_dir) || outdated {
        if outdated {
            println!("==> el port instalado es de otro repositorio; reinstalando desde cero");
        }
        if port_dir.exists() {
            println!(
                "==> instalación desde cero: borrando {}",
                port_dir.display()
            );
        }
        if let Err(err) = launcher_core::port::wipe(port_dir) {
            bail!("{err}");
        }
        println!("==> clonando {} en {}", repo, port_dir.display());
        if let Some(parent) = port_dir.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let status = Command::new("git")
            .args(["clone", repo])
            .arg(port_dir)
            .status()
            .context("no pude ejecutar git")?;
        if !status.success() {
            bail!("git clone falló");
        }
    }

    if let Err(err) =
        launcher_core::patches::apply(port_dir, launcher_core::patches::for_backend(kind))
    {
        let _ = Command::new("git")
            .args(["reset", "--hard", "HEAD"])
            .current_dir(port_dir)
            .status();
        bail!("{err}");
    }
    let (console_default, output_default, bvh_default) = match &selection {
        Ok((kind, gpu)) => config::defaults_for_gpu(Some(*kind), gpu.rdna, gpu.vram_mb),
        Err(_) => config::defaults_for(None),
    };
    if let Ok((kind, gpu)) = &selection {
        println!("==> backend: {} · {}", kind.label(), gpu.name);
        for note in detect::caveats(*kind, gpu) {
            println!("aviso: {note}");
        }
    } else if let Err(err) = &selection {
        println!("aviso: {err}");
    }
    let console = if cli.console == "series-x" && console_default != "series-x" {
        console_default
    } else {
        cli.console.as_str()
    };
    let output = cli.output.as_deref().unwrap_or(output_default);
    let bvh = cli.rt || bvh_default;
    let path = config::write(port_dir, &game, console, output, bvh)?;
    if let Ok((kind, gpu)) = &selection {
        let _ = config::set_backend(port_dir, kind.id());
        let _ = config::apply_memory_profile(port_dir, *kind, gpu);
    }
    println!(
        "==> {} escrito (perfil {console}, {output})",
        path.display()
    );

    if let Some(free) = detect::free_gb(port_dir) {
        if free < 40 {
            println!(
                "aviso: sólo {free} GB libres en {} (el build necesita ~40 GB)",
                port_dir.display()
            );
        }
    }

    if !cli.no_build {
        println!("==> compilando (Mesa/RADV, vkd3d, SDK, DLLs, prefijo, victory.exe)");
        // La licencia del SDK se acepta aquí; setup.sh no se modifica.
        let status = runner::run_streamed_env(
            port_dir,
            "./setup.sh",
            &[],
            &[("XWIN_ACCEPT_LICENSE", "true"), ("ACCEPT_MS_LICENSE", "1")],
            |line| println!("{line}"),
        )?;
        if !status.success() {
            bail!("setup.sh falló; revise deps/*.log");
        }
        if !runner::has_binary(port_dir) {
            bail!("setup.sh terminó pero no hay victory.exe");
        }
        if let Ok((kind, _)) = &selection {
            let _ = std::fs::write(port_dir.join(".victory-backend"), kind.id());
        }
    }

    if cli.with_shaders {
        println!("==> precompilando shaders");
        let status = runner::run_streamed(port_dir, "./run.sh", &["shaders"], |line| {
            println!("{line}")
        })?;
        if !status.success() {
            bail!("run.sh shaders falló");
        }
    }

    println!(
        "\n==> listo\n    cd {} && ./run.sh play",
        port_dir.display()
    );
    Ok(ExitCode::SUCCESS)
}

// --------------------------------------------------------------- actualizar

fn update(port_dir: &Path, game: Option<&Path>) -> Result<ExitCode> {
    if !runner::looks_installed(port_dir) {
        bail!("no hay port instalado en {}", port_dir.display());
    }
    let _ = game;
    println!("==> actualizador: fase 3 (pendiente)");
    println!(
        "    commit actual: {}",
        version::Versions::read(port_dir, game)
            .repo
            .unwrap_or_else(|| "—".into())
    );
    Ok(ExitCode::SUCCESS)
}
