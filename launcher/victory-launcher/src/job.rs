//! Trabajos largos (build, shaders) lanzados en segundo plano con su log.

use std::io::{BufRead, BufReader};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Cuántas líneas de log se conservan en memoria.
const MAX_LINES: usize = 6000;

#[derive(Clone)]
pub struct Job {
    pub title: String,
    pub lines: Arc<Mutex<Vec<String>>>,
    pub running: Arc<AtomicBool>,
    pub ok: Arc<AtomicBool>,
    pid: Arc<Mutex<Option<i32>>>,
}

impl Job {
    pub fn spawn(
        dir: &Path,
        program: &str,
        args: &[String],
        envs: &[(&str, &str)],
        title: impl Into<String>,
    ) -> std::io::Result<Self> {
        let lines = Arc::new(Mutex::new(Vec::new()));
        let running = Arc::new(AtomicBool::new(true));
        let ok = Arc::new(AtomicBool::new(false));
        let pid = Arc::new(Mutex::new(None));

        let mut cmd = Command::new(program);
        cmd.args(args)
            .current_dir(dir)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .envs(envs.iter().copied());
        // Grupo propio: cancelar mata al script y a sus hijos (make, cargo, wine...).
        unsafe {
            cmd.pre_exec(|| {
                libc::setsid();
                Ok(())
            });
        }
        let mut child = cmd.spawn()?;
        *pid.lock().unwrap() = Some(child.id() as i32);

        let record = {
            let lines = Arc::clone(&lines);
            move |text: String| {
                let mut guard = lines.lock().unwrap();
                guard.push(text);
                if guard.len() > MAX_LINES {
                    let drop = guard.len() - MAX_LINES;
                    guard.drain(..drop);
                }
            }
        };

        if let Some(err) = child.stderr.take() {
            let record = record.clone();
            std::thread::spawn(move || {
                for line in BufReader::new(err).lines().map_while(Result::ok) {
                    record(line);
                }
            });
        }

        let stdout = child.stdout.take();
        let record_out = record.clone();
        let running_out = Arc::clone(&running);
        let ok_out = Arc::clone(&ok);
        std::thread::spawn(move || {
            if let Some(out) = stdout {
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    record_out(line);
                }
            }
            let status = child.wait();
            ok_out.store(
                status.map(|s| s.success()).unwrap_or(false),
                Ordering::SeqCst,
            );
            running_out.store(false, Ordering::SeqCst);
        });

        Ok(Self {
            title: title.into(),
            lines,
            running,
            ok,
            pid,
        })
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// SIGTERM al grupo del proceso.
    pub fn cancel(&self) {
        if let Some(pid) = *self.pid.lock().unwrap() {
            unsafe {
                libc::kill(-pid, libc::SIGTERM);
            }
        }
    }

    pub fn tail(&self, count: usize) -> Vec<String> {
        let guard = self.lines.lock().unwrap();
        guard[guard.len().saturating_sub(count)..].to_vec()
    }

    pub fn finished_ok(&self) -> Option<bool> {
        if self.is_running() {
            None
        } else {
            Some(self.ok.load(Ordering::SeqCst))
        }
    }

    /// Trabajo en un hilo, sin proceso hijo (p. ej. el actualizador).
    pub fn spawn_task<F>(title: impl Into<String>, task: F) -> std::io::Result<Self>
    where
        F: FnOnce(&dyn Fn(String)) -> bool + Send + 'static,
    {
        let lines = Arc::new(Mutex::new(Vec::new()));
        let running = Arc::new(AtomicBool::new(true));
        let ok = Arc::new(AtomicBool::new(false));
        let pid = Arc::new(Mutex::new(None));

        let lines_thread = Arc::clone(&lines);
        let running_thread = Arc::clone(&running);
        let ok_thread = Arc::clone(&ok);
        std::thread::spawn(move || {
            let record = |text: String| {
                let mut guard = lines_thread.lock().unwrap();
                guard.push(text);
                if guard.len() > MAX_LINES {
                    let drop = guard.len() - MAX_LINES;
                    guard.drain(..drop);
                }
            };
            let good = task(&record);
            ok_thread.store(good, Ordering::SeqCst);
            running_thread.store(false, Ordering::SeqCst);
        });

        Ok(Self {
            title: title.into(),
            lines,
            running,
            ok,
            pid,
        })
    }
}

/// `run.sh play` lanzado sin bloquear, con su PID para poder vigilarlo.
#[derive(Clone)]
pub struct GameRun {
    pub pid: u32,
}

/// Lanza el juego sin bloquear y sin ventana de terminal.
pub fn spawn_detached(dir: &Path, program: &str, args: &[String]) -> std::io::Result<GameRun> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // No heredar el entorno del AppImage: su montaje y sus librerías no deben
    // llegar al port (rompen el desmontaje y la limpieza de la partida).
    for var in [
        "APPIMAGE",
        "APPDIR",
        "ARGV0",
        "OWD",
        "LD_LIBRARY_PATH",
        "LD_PRELOAD",
    ] {
        cmd.env_remove(var);
    }
    unsafe {
        cmd.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    let child = cmd.spawn()?;
    let pid = child.id();
    // Recoger al hijo evita que quede como <defunct>.
    std::thread::spawn(move || {
        let mut child = child;
        let _ = child.wait();
    });
    Ok(GameRun { pid })
}
