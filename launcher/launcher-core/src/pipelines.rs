//! Progreso de la preparación de pipelines (`victory warm`).
//!
//! El port escribe en `local/run/last.log` líneas como:
//!
//! ```text
//! 53441 of 85505, 255 s
//! ```
//!
//! y, al terminar la primera sesión, `first run: pipelines learned, restarting
//! to prepare them`. Con eso el lanzador puede mostrar una barra sin depender
//! de la salida del proceso (el juego se lanza separado del AppImage).

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// El port considera primera ejecución si conoce menos de 20.000 pipelines
/// (`FIRST_RUN_BELOW` en `known.rs`). Por debajo de eso, tras cerrar el juego
/// se reinicia para prepararlos.
pub const FIRST_RUN_BELOW: usize = 20_000;

/// Última línea de avance del `warm`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    pub done: u64,
    pub total: u64,
    pub seconds: u64,
}

impl Progress {
    pub fn fraction(self) -> f32 {
        if self.total == 0 {
            0.0
        } else {
            (self.done as f64 / self.total as f64).clamp(0.0, 1.0) as f32
        }
    }

    /// Pipelines por segundo de media desde que empezó el `warm`.
    pub fn per_second(self) -> f64 {
        if self.seconds == 0 {
            0.0
        } else {
            self.done as f64 / self.seconds as f64
        }
    }

    /// Segundos que faltan al ritmo actual (0 si ya terminó).
    pub fn eta_seconds(self) -> u64 {
        let rate = self.per_second();
        if rate <= 0.0 || self.done >= self.total {
            0
        } else {
            ((self.total - self.done) as f64 / rate).ceil() as u64
        }
    }
}

/// Extrae `N of M, S s` de una línea del log.
///
/// Tolera prefijos (por ejemplo códigos ANSI) porque toma los dígitos finales
/// de cada campo. No confunde otras líneas que también dicen `of`.
pub fn parse_line(line: &str) -> Option<Progress> {
    let (done, rest) = line.rsplit_once(" of ")?;
    let (total, seconds) = rest.split_once(", ")?;
    let seconds = seconds.trim().strip_suffix('s')?.trim_end();
    Some(Progress {
        done: trailing_number(done)?,
        total: trailing_number(total)?,
        seconds: trailing_number(seconds)?,
    })
}

fn trailing_number(text: &str) -> Option<u64> {
    let text = text.trim_end();
    let start = text
        .rfind(|c: char| !c.is_ascii_digit())
        .map(|i| i + 1)
        .unwrap_or(0);
    if start == text.len() {
        return None;
    }
    text[start..].parse().ok()
}

/// Último avance del texto del log.
pub fn last_progress(text: &str) -> Option<Progress> {
    text.lines().filter_map(parse_line).last()
}

/// Pipelines hechos en la línea de cierre del `warm`
/// (`85505 made in 372 s (...)`). La línea inicial `0 made in 3 s` no cuenta.
pub fn parse_made(line: &str) -> Option<u64> {
    let (made, rest) = line.split_once(" made in ")?;
    if !rest.contains('s') {
        return None;
    }
    let made = trailing_number(made)?;
    (made > 0).then_some(made)
}

/// Último recuento de cierre del `warm`.
pub fn last_made(text: &str) -> Option<u64> {
    text.lines().filter_map(parse_made).last()
}

/// `true` si el PID sigue siendo el `run.sh` de la partida.
pub fn process_is_run(pid: u32) -> bool {
    let Ok(cmdline) = std::fs::read(format!("/proc/{pid}/cmdline")) else {
        return false;
    };
    cmdline
        .split(|byte| *byte == 0)
        .any(|arg| arg.ends_with(b"run.sh"))
}

/// Sigue `local/run/last.log` aunque `run.sh` lo reemplace al reiniciarse.
///
/// La primera lectura empieza al final (para no confundir líneas de una sesión
/// anterior); las siguientes devuelven solo lo nuevo. Si el symlink apunta a
/// otro archivo, empieza desde el principio de ese archivo.
pub struct LogTracker {
    path: std::path::PathBuf,
    current: Option<std::path::PathBuf>,
    offset: u64,
}

impl LogTracker {
    /// Sigue el log desde su estado actual.
    pub fn new(port_dir: &Path) -> Self {
        let path = port_dir.join("local/run/last.log");
        let (current, offset) = log_state(&path);
        Self {
            path,
            current,
            offset,
        }
    }

    /// Sigue el log desde el principio del archivo actual.
    pub fn from_start(port_dir: &Path) -> Self {
        let path = port_dir.join("local/run/last.log");
        let current = std::fs::canonicalize(&path).ok();
        Self {
            path,
            current,
            offset: 0,
        }
    }

    /// Texto nuevo desde la llamada anterior.
    pub fn poll(&mut self) -> String {
        let (current, len) = log_state(&self.path);
        let Some(current) = current else {
            self.current = None;
            self.offset = 0;
            return String::new();
        };
        if self.current.as_deref() != Some(current.as_path()) {
            self.current = Some(current.clone());
            self.offset = 0;
        }
        if len < self.offset {
            self.offset = 0;
        }
        if len == self.offset {
            return String::new();
        }
        let text = read_range(&current, self.offset, len);
        self.offset = len;
        text
    }
}

fn log_state(path: &Path) -> (Option<std::path::PathBuf>, u64) {
    let Ok(real) = std::fs::canonicalize(path) else {
        return (None, 0);
    };
    let len = std::fs::metadata(&real).map(|meta| meta.len()).unwrap_or(0);
    (Some(real), len)
}

fn read_range(path: &Path, offset: u64, len: u64) -> String {
    let Ok(mut file) = File::open(path) else {
        return String::new();
    };
    if file.seek(SeekFrom::Start(offset)).is_err() {
        return String::new();
    }
    let mut bytes = Vec::with_capacity((len - offset).min(4 * 1024 * 1024) as usize);
    if file.read_to_end(&mut bytes).is_err() {
        return String::new();
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Últimos `max_bytes` del archivo, sin la primera línea si quedó cortada.
pub fn read_tail(path: &Path, max_bytes: usize) -> String {
    let Ok(mut file) = File::open(path) else {
        return String::new();
    };
    let len = file.metadata().map(|m| m.len()).unwrap_or(0);
    let start = len.saturating_sub(max_bytes as u64);
    if file.seek(SeekFrom::Start(start)).is_err() {
        return String::new();
    }
    let mut bytes = Vec::with_capacity(max_bytes.min(len as usize));
    if file.read_to_end(&mut bytes).is_err() {
        return String::new();
    }
    let text = String::from_utf8_lossy(&bytes).into_owned();
    if start == 0 {
        return text;
    }
    match text.find('\n') {
        Some(end) => text[end + 1..].to_string(),
        None => String::new(),
    }
}

/// Cuenta los pipelines nativos (`.pso`) de la caché, parando al llegar a
/// [`FIRST_RUN_BELOW`]: solo interesa saber si hay una primera ejecución
/// pendiente, no el total exacto.
pub fn known_on_disk(port_dir: &Path) -> usize {
    let root = port_dir.join("local/cache/pipelines");
    let mut count = 0;
    let mut pending = vec![root];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                pending.push(entry.path());
            } else if kind.is_file()
                && entry
                    .path()
                    .extension()
                    .is_some_and(|extension| extension == "pso")
            {
                count += 1;
                if count >= FIRST_RUN_BELOW {
                    return count;
                }
            }
        }
    }
    count
}

/// `true` si el próximo `play` puede aprender y reiniciar para preparar
/// pipelines (PR #333 del port).
pub fn first_run_expected(port_dir: &Path) -> bool {
    known_on_disk(port_dir) < FIRST_RUN_BELOW
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_progress_lines() {
        assert_eq!(
            parse_line("53441 of 85505, 255 s"),
            Some(Progress {
                done: 53441,
                total: 85505,
                seconds: 255
            })
        );
        assert_eq!(
            parse_line("\u{1b}[2m1 of 85505, 4 s"),
            Some(Progress {
                done: 1,
                total: 85505,
                seconds: 4
            })
        );
        assert_eq!(parse_line("2743 of 2743 native pipelines on disk"), None);
        assert_eq!(parse_line("Restarting the game..."), None);
    }

    #[test]
    fn last_progress_wins() {
        let text = "1 of 100, 1 s\n500 of 100, 10 s\n500 of 100, 10 s\n";
        assert_eq!(
            last_progress(text),
            Some(Progress {
                done: 500,
                total: 100,
                seconds: 10
            })
        );
    }

    #[test]
    fn parses_the_final_made_line() {
        assert_eq!(
            parse_made("85505 made in 372 s (0 have no host pipeline, 0 ended their process)"),
            Some(85505)
        );
        assert_eq!(parse_made("0 made in 3 s (0 have no host pipeline)"), None);
        assert_eq!(parse_made("89202 pipelines known"), None);
    }

    #[cfg(unix)]
    #[test]
    fn tracker_follows_a_replaced_log() {
        use std::os::unix::fs::symlink;

        let dir = std::env::temp_dir().join(format!("victory-tracker-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("local/run")).unwrap();
        let first = dir.join("local/run/uno.log");
        let second = dir.join("local/run/dos.log");
        let link = dir.join("local/run/last.log");
        std::fs::write(&first, "viejo\n").unwrap();
        symlink(&first, &link).unwrap();

        let mut tracker = LogTracker::new(&dir);
        assert_eq!(tracker.poll(), "");
        std::fs::write(&first, "viejo\nfirst run: pipelines learned\n").unwrap();
        assert!(tracker.poll().contains("first run"));

        std::fs::write(&second, "1 of 100, 1 s\n2 of 100, 2 s\n").unwrap();
        let _ = std::fs::remove_file(&link);
        symlink(&second, &link).unwrap();
        let text = tracker.poll();
        assert!(text.contains("2 of 100, 2 s"), "{text:?}");

        let mut from_start = LogTracker::from_start(&dir);
        assert!(from_start.poll().contains("1 of 100"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn computes_fraction_and_eta() {
        let progress = Progress {
            done: 25,
            total: 100,
            seconds: 50,
        };
        assert!((progress.fraction() - 0.25).abs() < 1e-6);
        assert!((progress.per_second() - 0.5).abs() < 1e-6);
        assert_eq!(progress.eta_seconds(), 150);
    }

    #[test]
    fn reads_the_end_of_the_log() {
        let dir = std::env::temp_dir().join(format!("victory-tail-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("last.log");
        std::fs::write(&path, "viejo\n1 of 100, 1 s\n2 of 100, 2 s\n").unwrap();
        let tail = read_tail(&path, 22);
        assert!(tail.ends_with("2 of 100, 2 s\n"), "{tail:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn counts_only_pipeline_files() {
        let dir = std::env::temp_dir().join(format!("victory-known-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let root = dir.join("local/cache/pipelines/native");
        std::fs::create_dir_all(root.join("aa")).unwrap();
        std::fs::write(root.join("aa/uno.pso"), "x").unwrap();
        std::fs::write(root.join("aa/dos.pso"), "x").unwrap();
        std::fs::write(root.join("aa/otro.bin"), "x").unwrap();
        assert_eq!(known_on_disk(&dir), 2);
        assert!(first_run_expected(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
