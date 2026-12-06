//! Vigilante sin interfaz: espera a que la primera partida cierre para
//! preparar pipelines y abre la ventana de progreso.
//!
//! Es un proceso aparte a propósito: el lanzador puede cerrarse al jugar y el
//! `run.sh` sigue vivo. Este vigilante no abre ninguna ventana hasta que el
//! log muestra el reinicio del PR #333.

use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

use launcher_core::pipelines;

/// Espera máxima vigilando una partida (6 h). Si no hubo preparación, sale sin
/// hacer nada.
const MAX_WAIT: Duration = Duration::from_secs(6 * 60 * 60);

pub fn run(port_dir: PathBuf, run_pid: u32, launcher: Option<PathBuf>) -> ExitCode {
    let deadline = Instant::now() + MAX_WAIT;
    let mut tracker = pipelines::LogTracker::new(&port_dir);

    loop {
        if !pipelines::process_is_run(run_pid) {
            return ExitCode::SUCCESS;
        }
        let text = tracker.poll();
        let detected = text.contains("first run: pipelines learned")
            || text.contains("Restarting the game...")
            || pipelines::last_progress(&text).is_some()
            || pipelines::last_made(&text).is_some();
        if detected {
            let _ = open_window(&port_dir, run_pid, launcher.as_deref());
            return ExitCode::SUCCESS;
        }
        if Instant::now() >= deadline {
            return ExitCode::SUCCESS;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

fn open_window(port_dir: &Path, run_pid: u32, launcher: Option<&Path>) -> std::io::Result<()> {
    let exe = launcher
        .map(Path::to_path_buf)
        .or_else(|| std::env::current_exe().ok())
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "no encuentro el ejecutable del lanzador",
            )
        })?;

    let mut command = Command::new(exe);
    command
        .arg("--progress-window")
        .arg(port_dir)
        .arg("--run-pid")
        .arg(run_pid.to_string())
        .current_dir(port_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // Que no herede el montaje del AppImage actual: si el lanzador se cierra,
    // sus librerías desaparecen. El ejecutable es el propio AppImage o el
    // binario de cargo, que monta lo suyo.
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
    command.spawn()?;
    Ok(())
}
