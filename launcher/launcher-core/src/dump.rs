//! Validación y búsqueda del dump del juego.

use std::path::{Path, PathBuf};

/// Archivos sin los que el título no arranca.
pub const REQUIRED: &[&str] = &[
    "game_scarlett_master.exe",
    "shaders.rpf",
    "levels.rpf",
    "data.rpf",
    "common.rpf",
];

#[derive(Debug, Clone, serde::Serialize)]
pub struct Dump {
    pub path: PathBuf,
    pub version: Option<String>,
    /// Tamaño recursivo del dump (todos los archivos, incluidos `data/` y `pack/`).
    pub size_bytes: u64,
}

impl Dump {
    pub fn size_gb(&self) -> f64 {
        self.size_bytes as f64 / 1024.0 / 1024.0 / 1024.0
    }
}

/// Comprueba que `path` es un dump utilizable.
pub fn validate(path: &Path) -> Result<Dump, Vec<String>> {
    let missing: Vec<String> = REQUIRED
        .iter()
        .filter(|f| !path.join(f).is_file())
        .map(|f| format!("falta {f}"))
        .collect();
    if !missing.is_empty() {
        return Err(missing);
    }
    let version = std::fs::read_to_string(path.join("version.txt"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let size_bytes = dir_size(path);
    Ok(Dump {
        path: path.to_path_buf(),
        version,
        size_bytes,
    })
}

/// Suma recursiva de los archivos regulares de un directorio.
fn dir_size(path: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(path) else {
        return 0;
    };
    let mut total = 0;
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            total += dir_size(&entry.path());
        } else if kind.is_file() {
            if let Ok(meta) = entry.metadata() {
                total += meta.len();
            }
        }
    }
    total
}

/// Busca un dump en las rutas habituales y, si no, en `/mnt` y `$HOME` (4 niveles).
pub fn find() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(home) = &home {
        candidates.push(home.join("GTA VI XBOX"));
        candidates.push(home.join("GTA VI"));
    }
    if let Ok(entries) = std::fs::read_dir("/mnt") {
        let mut mounts: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        mounts.sort();
        for m in mounts {
            candidates.push(m.join("GTA VI XBOX"));
            candidates.push(m.join("GTA VI"));
        }
    }
    for c in &candidates {
        if c.join("game_scarlett_master.exe").is_file() {
            return Some(c.clone());
        }
    }

    let mut roots: Vec<PathBuf> = vec![PathBuf::from("/mnt")];
    if let Some(home) = home {
        roots.push(home);
    }
    for root in roots {
        if let Some(found) = walk(&root, 0, 4) {
            return Some(found);
        }
    }
    None
}

fn walk(dir: &Path, depth: usize, max: usize) -> Option<PathBuf> {
    if depth > max {
        return None;
    }
    let entries = std::fs::read_dir(dir).ok()?;
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(ft) = entry.file_type() else { continue };
        if ft.is_file() {
            if entry.file_name() == "game_scarlett_master.exe" {
                return dir.to_path_buf().into();
            }
        } else if ft.is_dir() || ft.is_symlink() {
            subdirs.push(path);
        }
    }
    for sub in subdirs {
        if let Some(found) = walk(&sub, depth + 1, max) {
            return Some(found);
        }
    }
    None
}
