//! Versiones visibles en la UI: repo, Mesa, vkd3d, dump y lanzador.

use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Versions {
    /// Commit de esta copia del port.
    pub repo: Option<String>,
    /// `deps/mesa/VERSION` (lo que fija `setup.sh`).
    pub mesa: Option<String>,
    /// Commit corto de `deps/vkd3d`.
    pub vkd3d: Option<String>,
    /// `version.txt` del dump.
    pub game: Option<String>,
    /// Versión del lanzador.
    pub launcher: &'static str,
}

impl Versions {
    pub fn read(port_dir: &Path, game_dir: Option<&Path>) -> Self {
        Self {
            repo: git(port_dir, &["rev-parse", "--short", "HEAD"]),
            mesa: std::fs::read_to_string(port_dir.join("deps/mesa/VERSION"))
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
            vkd3d: git(
                &port_dir.join("deps/vkd3d"),
                &["rev-parse", "--short", "HEAD"],
            ),
            game: game_dir
                .and_then(|d| std::fs::read_to_string(d.join("version.txt")).ok())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
            launcher: env!("CARGO_PKG_VERSION"),
        }
    }
}

fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!text.is_empty()).then_some(text)
}
