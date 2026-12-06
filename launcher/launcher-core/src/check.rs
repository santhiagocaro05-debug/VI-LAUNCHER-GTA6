//! Comprobación de los repos oficiales, escrita en `local/` para ejecutarla
//! desde el port instalado (que puede ser el oficial AMD o el NVIDIA).

use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

pub const SCRIPT: &str = include_str!("../../tools/check-upstreams.sh");

pub fn script_path(port_dir: &Path) -> io::Result<PathBuf> {
    let path = port_dir.join("local/check-upstreams.sh");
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
    fn writes_the_script() {
        let dir = std::env::temp_dir().join(format!("victory-check-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = script_path(&dir).unwrap();
        assert!(std::fs::read_to_string(&path).unwrap().contains("NVIDIA"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
