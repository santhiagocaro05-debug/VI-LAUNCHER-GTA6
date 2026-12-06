//! Integración con Z-ROX, el menú mod externo para el juego.
//!
//! Z-ROX es un `.exe` de Windows que se inyecta en el proceso del juego. En
//! Linux se ejecuta con el mismo Wine/Proton y el mismo `WINEPREFIX` que usa el
//! port. La configuración (`zrox.toml`) se lee desde la carpeta del dump, junto
//! a `game_scarlett_master.exe` (no junto a `victory.exe`):
//!
//! ```toml
//! [zrox]
//! enabled = true
//!
//! [keys]
//! menu = "F4"
//! ```

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

/// Tecla con la que Z-ROX abre el menú por defecto.
pub const DEFAULT_KEY: &str = "F4";

const LOCAL_EXE: &str = "local/zrox/Z-ROX.exe";

/// `true` si el ejecutable parece un PE de Windows.
fn is_pe(bytes: &[u8]) -> bool {
    bytes.len() > 100_000 && bytes.starts_with(b"MZ")
}

/// Ruta del Z-ROX.exe que se usará, si existe.
///
/// Se prioriza la copia dentro del port (`local/zrox`) y, si no, se aceptan
/// copias en Descargas para no obligar a importarlo a mano.
pub fn exe_path(port_dir: &Path) -> Option<PathBuf> {
    let mut candidates = vec![
        port_dir.join(LOCAL_EXE),
        port_dir.join("tools/zrox/Z-ROX.exe"),
    ];
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        candidates.push(home.join("Downloads/Z-ROX/Z-ROX.exe"));
        candidates.push(home.join("Downloads/Z-ROX_Mod_Menu/Z-ROX/Z-ROX.exe"));
        candidates.push(home.join("Downloads/Z-ROX.exe"));
    }
    candidates.into_iter().find(|path| path.is_file())
}

/// Importa `source` (Z-ROX.exe o el zip del mod) a `local/zrox/Z-ROX.exe`.
pub fn install(source: &Path, port_dir: &Path) -> Result<PathBuf, String> {
    let dest = port_dir.join(LOCAL_EXE);
    if let (Ok(a), Ok(b)) = (source.canonicalize(), dest.canonicalize()) {
        if a == b {
            return Ok(dest);
        }
    }
    if !source.is_file() {
        return Err(format!("no existe {}", source.display()));
    }
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("no pude crear {}: {e}", parent.display()))?;
    }

    let bytes = if source
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("zip"))
    {
        extract_from_zip(source)?
    } else {
        std::fs::read(source).map_err(|e| format!("no pude leer {}: {e}", source.display()))?
    };
    if !is_pe(&bytes) {
        return Err(
            "el archivo no parece Z-ROX.exe (se esperaba un .exe de Windows de más de 100 KB)"
                .to_string(),
        );
    }
    std::fs::write(&dest, &bytes)
        .map_err(|e| format!("no pude escribir {}: {e}", dest.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&dest, std::fs::Permissions::from_mode(0o755));
    }
    Ok(dest)
}

fn extract_from_zip(source: &Path) -> Result<Vec<u8>, String> {
    let listing = Command::new("unzip")
        .args(["-Z1"])
        .arg(source)
        .output()
        .map_err(|_| {
            "no encuentro `unzip`; instálalo o extrae Z-ROX.exe y selecciónalo directamente"
                .to_string()
        })?;
    if !listing.status.success() {
        return Err(format!(
            "no pude leer {}: {}",
            source.display(),
            String::from_utf8_lossy(&listing.stderr).trim()
        ));
    }
    let entry = String::from_utf8_lossy(&listing.stdout)
        .lines()
        .map(str::trim)
        .find(|line| line.to_ascii_lowercase().ends_with("z-rox.exe"))
        .map(str::to_string)
        .ok_or_else(|| "el zip no contiene Z-ROX.exe".to_string())?;
    let output = Command::new("unzip")
        .arg("-p")
        .arg(source)
        .arg(&entry)
        .output()
        .map_err(|e| format!("no pude extraer {entry}: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "no pude extraer {entry}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(output.stdout)
}

/// `zrox.toml` que lee el mod: en la carpeta del juego, junto a
/// `game_scarlett_master.exe`.
pub fn config_path(game_dir: &Path) -> PathBuf {
    game_dir.join("zrox.toml")
}

/// Escribe `[zrox] enabled` y `[keys] menu` conservando el resto del archivo.
pub fn write_config(game_dir: &Path, enabled: bool, key: &str) -> Result<PathBuf, String> {
    let path = config_path(game_dir);
    let existing = std::fs::read_to_string(&path).unwrap_or_default();
    let mut lines: Vec<String> = existing.lines().map(str::to_string).collect();
    set_in_section(
        &mut lines,
        "zrox",
        "enabled",
        if enabled { "true" } else { "false" },
    );
    set_in_section(&mut lines, "keys", "menu", &quote(key.trim()));
    let mut text = lines.join("\n");
    if !text.ends_with('\n') {
        text.push('\n');
    }
    std::fs::write(&path, text).map_err(|e| format!("no pude escribir {}: {e}", path.display()))?;
    Ok(path)
}

fn quote(value: &str) -> String {
    let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{escaped}\"")
}

/// Pone `key = value` dentro de `[section]`; si no existe, añade la sección.
fn set_in_section(lines: &mut Vec<String>, section: &str, key: &str, value: &str) {
    let mut current = String::new();
    let mut header_at: Option<usize> = None;
    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            current = trimmed.trim_matches(['[', ']']).trim().to_ascii_lowercase();
            if current == section && header_at.is_none() {
                header_at = Some(index);
            }
            continue;
        }
        if current == section {
            if let Some((name, _)) = trimmed.split_once('=') {
                if name.trim().eq_ignore_ascii_case(key) {
                    lines[index] = format!("{key} = {value}");
                    return;
                }
            }
        }
    }

    let rendered = format!("{key} = {value}");
    match header_at {
        Some(index) => lines.insert(index + 1, rendered),
        None => {
            if !lines.is_empty() && !lines.last().is_some_and(|line| line.trim().is_empty()) {
                lines.push(String::new());
            }
            lines.push(format!("[{section}]"));
            lines.push(rendered);
        }
    }
}

/// Aviso si la tecla elegida pisa un atajo del propio trainer.
pub fn key_warning(key: &str) -> Option<&'static str> {
    let normal = key.to_ascii_uppercase().replace(' ', "");
    let reserved = [
        "F5",
        "F6",
        "F7",
        "F8",
        "F9",
        "F10",
        "F11",
        "F12",
        "SHIFT+F12",
    ];
    reserved
        .contains(&normal.as_str())
        .then_some("F5–F12 ya son atajos del trainer; elige otra tecla para el menú")
}

/// `true` si hay un proceso `victory.exe run` en marcha.
pub fn game_running() -> bool {
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return false;
    };
    for entry in entries.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|name| name.parse::<u32>().ok())
        else {
            continue;
        };
        let Ok(cmdline) = std::fs::read(format!("/proc/{pid}/cmdline")) else {
            continue;
        };
        let text = String::from_utf8_lossy(&cmdline);
        if text.contains("victory.exe") && text.contains("run") {
            return true;
        }
    }
    false
}

/// Lanza Z-ROX con el Wine y el prefijo del port; espera al juego y se inyecta.
///
/// Devuelve el log del inyector. El proceso va en su propia sesión y con
/// `timeout`, para no dejar un Z-ROX colgado si el juego no llega a abrir.
pub fn spawn(port_dir: &Path, game_dir: &Path, exe: &Path) -> Result<PathBuf, String> {
    let env = port_dir.join("env.sh");
    if !env.is_file() {
        return Err(format!("el port no tiene {}", env.display()));
    }
    let log_dir = port_dir.join("local/run");
    std::fs::create_dir_all(&log_dir)
        .map_err(|e| format!("no pude crear {}: {e}", log_dir.display()))?;
    let log_path = log_dir.join("zrox-inject.log");
    let log = std::fs::File::create(&log_path)
        .map_err(|e| format!("no pude crear {}: {e}", log_path.display()))?;
    let log_err = log
        .try_clone()
        .map_err(|e| format!("no pude duplicar el log: {e}"))?;

    let script = r#"source "$1" || exit 1; exec timeout 600 "$WINE_BIN" "$2""#;
    let mut command = Command::new("bash");
    command
        .arg("-c")
        .arg(script)
        .arg("_")
        .arg(&env)
        .arg(exe)
        .current_dir(game_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(log_err));
    // El AppImage no debe prestar sus librerías al Wine del port.
    for var in [
        "APPIMAGE",
        "APPDIR",
        "ARGV0",
        "OWD",
        "LD_LIBRARY_PATH",
        "LD_PRELOAD",
        "WINEPREFIX",
    ] {
        command.env_remove(var);
    }
    unsafe {
        use std::os::unix::process::CommandExt;
        command.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    let mut child = command
        .spawn()
        .map_err(|e| format!("no pude lanzar Z-ROX: {e}"))?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    // Deja que el proceso arranque y escriba el primer error, si lo hay.
    std::thread::sleep(Duration::from_millis(300));
    Ok(log_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_and_preserves_other_settings() {
        let dir = std::env::temp_dir().join(format!("victory-zrox-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("zrox.toml");
        std::fs::write(
            &path,
            "[zrox]\nlog_file = true\n\n[keys]\nspawn_vehicle = \"F5\"\nmenu = \"F4\"\n",
        )
        .unwrap();

        write_config(&dir, true, "F2").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("enabled = true"), "{text}");
        assert!(text.contains("log_file = true"), "{text}");
        assert!(text.contains("menu = \"F2\""), "{text}");
        assert!(text.contains("spawn_vehicle = \"F5\""), "{text}");
        assert_eq!(text.matches("menu =").count(), 1, "{text}");

        write_config(&dir, false, "F4").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("enabled = false"), "{text}");
        assert!(text.contains("menu = \"F4\""), "{text}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn adds_missing_sections() {
        let dir = std::env::temp_dir().join(format!("victory-zrox-new-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = write_config(&dir, true, "Ctrl+F4").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("[zrox]"), "{text}");
        assert!(text.contains("enabled = true"), "{text}");
        assert!(text.contains("[keys]"), "{text}");
        assert!(text.contains("menu = \"Ctrl+F4\""), "{text}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn warns_about_trainer_hotkeys() {
        assert!(key_warning("F5").is_some());
        assert!(key_warning("Shift+F12").is_some());
        assert!(key_warning("F4").is_none());
        assert!(key_warning("Ctrl+F4").is_none());
    }

    #[test]
    fn imports_a_zip_with_the_trainer() {
        let dir = std::env::temp_dir().join(format!("victory-zrox-zip-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let work = dir.join("work");
        let tree = work.join("Z-ROX");
        std::fs::create_dir_all(&tree).unwrap();
        let mut fake = b"MZ".to_vec();
        fake.resize(120_000, 0);
        std::fs::write(tree.join("Z-ROX.exe"), &fake).unwrap();
        let zip = dir.join("mod.zip");
        let zipped = Command::new("zip")
            .args(["-qr"])
            .arg(&zip)
            .arg("Z-ROX")
            .current_dir(&work)
            .status();
        let Ok(status) = zipped else {
            return; // sin `zip` en el sistema, no hay nada que probar
        };
        if !status.success() {
            return;
        }
        let port = dir.join("port");
        std::fs::create_dir_all(&port).unwrap();
        let dest = install(&zip, &port).unwrap();
        let bytes = std::fs::read(dest).unwrap();
        assert!(is_pe(&bytes));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn spawn_sources_the_port_environment() {
        let dir = std::env::temp_dir().join(format!("victory-zrox-spawn-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let port = dir.join("port");
        std::fs::create_dir_all(&port).unwrap();
        std::fs::write(
            port.join("env.sh"),
            "export WINE_BIN=/bin/echo\nexport WINEPREFIX=/tmp/no-usar\n",
        )
        .unwrap();
        let exe = dir.join("Z-ROX.exe");
        std::fs::write(&exe, b"x").unwrap();
        let log = spawn(&port, &dir, &exe).unwrap();
        for _ in 0..20 {
            let text = std::fs::read_to_string(&log).unwrap_or_default();
            if text.contains("Z-ROX.exe") {
                assert!(text.contains("Z-ROX.exe"), "{text}");
                let _ = std::fs::remove_dir_all(&dir);
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        panic!(
            "Z-ROX no llegó a ejecutarse: {:?}",
            std::fs::read_to_string(&log)
        );
    }
}
