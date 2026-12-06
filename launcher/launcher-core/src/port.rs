//! Poner el port en su carpeta: clonarlo si aún no está.
//!
//! Lo usan la CLI y la interfaz: `setup.sh` no existe hasta que el repo está
//! clonado, y sin esto "Instalar" fallaba con `No such file or directory`.

use std::path::{Path, PathBuf};

use crate::detect::Backend;
use crate::i18n::{tr, tr_args};

pub const AMD_REPO: &str = "https://github.com/lobomfz/VIctory-xmem";
pub const NVIDIA_REPO: &str = "https://github.com/CrumbleCode/VIctory-xmem-Nvidia";

pub fn repo(backend: Backend) -> &'static str {
    match backend {
        Backend::Amd => AMD_REPO,
        Backend::Nvidia => NVIDIA_REPO,
    }
}

/// Carpeta por defecto de cada backend, dentro del HOME.
pub fn default_dir(backend: Backend) -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    match backend {
        Backend::Amd => home.join("VIctory-xmem"),
        Backend::Nvidia => home.join("VIctory-xmem-nvidia"),
    }
}

/// Borra `dir` para instalar desde cero. Se niega a borrar `/` o el HOME.
pub fn wipe(dir: &Path) -> Result<(), String> {
    if !dir.is_absolute() || dir.as_os_str().is_empty() {
        return Err(tr_args("no voy a borrar {}", &[&dir.display()]));
    }
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let refuse = dir == Path::new("/")
        || home
            .as_deref()
            .is_some_and(|h| h == dir || h.starts_with(dir));
    if refuse {
        return Err(tr_args("no voy a borrar {}", &[&dir.display()]));
    }
    match std::fs::symlink_metadata(dir) {
        Ok(meta) if meta.file_type().is_symlink() => std::fs::remove_file(dir)
            .map_err(|e| tr_args("no pude borrar {}: {}", &[&dir.display(), &e])),
        Ok(meta) if meta.is_dir() => std::fs::remove_dir_all(dir)
            .map_err(|e| tr_args("no pude borrar {}: {}", &[&dir.display(), &e])),
        Ok(_) => std::fs::remove_file(dir)
            .map_err(|e| tr_args("no pude borrar {}: {}", &[&dir.display(), &e])),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(tr_args("no pude borrar {}: {}", &[&dir.display(), &e])),
    }
}

/// Asegura que `dir` contiene el port; si no, lo clona desde `url`.
///
/// Si la carpeta ya existe se borra antes de clonar: la instalación empieza
/// desde cero.
pub fn ensure(dir: &Path, url: &str) -> Result<(), String> {
    if crate::runner::looks_installed(dir) {
        return Ok(());
    }
    let git = crate::deps::path_of("git").ok_or_else(|| {
        tr("hace falta git para descargar el port; instálalo en Dependencias").to_string()
    })?;
    if let Some(parent) = dir.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    wipe(dir)?;

    let status = std::process::Command::new(git)
        .args(["clone", "--quiet", url])
        .arg(dir)
        .status()
        .map_err(|e| tr_args("no pude ejecutar git: {}", &[&e]))?;
    if !status.success() {
        return Err(tr("no pude clonar el repositorio (¿sin red?)").to_string());
    }

    if !crate::runner::looks_installed(dir) {
        return Err(tr("el clon no trajo setup.sh; revisa la conexión").to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wipe_removes_an_existing_directory() {
        let dir = std::env::temp_dir().join(format!("victory-wipe-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("local")).unwrap();
        std::fs::write(dir.join("otra-cosa.txt"), "x").unwrap();
        wipe(&dir).unwrap();
        assert!(!dir.exists());
    }

    #[test]
    fn wipe_refuses_root_and_home() {
        assert!(wipe(Path::new("/")).is_err());
        if let Some(home) = std::env::var_os("HOME") {
            assert!(wipe(Path::new(&home)).is_err());
        }
    }
}
