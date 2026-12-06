//! Script de preparación de caché, embebido en el binario.
//!
//! El port clonado es el repo oficial y **no** trae `gui/`, así que el script no
//! puede ejecutarse desde el clon: el lanzador lo escribe en `local/` y le pasa
//! `VICTORY_ROOT` para que encuentre `env.sh` y `tools/play-wine.sh`.

use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

pub const SCRIPT: &str = include_str!("../../tools/prepare-all.sh");

/// Escribe el script en `<port>/local/prepare-all.sh` y devuelve su ruta.
pub fn script_path(port_dir: &Path) -> io::Result<PathBuf> {
    let path = port_dir.join("local/prepare-all.sh");
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if std::fs::read_to_string(&path).ok().as_deref() != Some(SCRIPT) {
        std::fs::write(&path, SCRIPT)?;
    }
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_script_with_exec_bit() {
        let dir = std::env::temp_dir().join(format!("victory-prep-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = script_path(&dir).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(
            text.contains("VICTORY_ROOT"),
            "el script debe aceptar VICTORY_ROOT"
        );
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o111, 0o111, "debe ser ejecutable");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
