//! `run.conf`: las variables que leen `env.sh` y `run.sh`.
//!
//! Se conserva todo lo que el usuario haya escrito (claves propias y comentarios)
//! y sólo se reemplazan las claves que gestiona el lanzador.

use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Default)]
pub struct RunConf {
    lines: Vec<String>,
}

/// Claves que escribe el lanzador, en el orden en que aparecen.
pub const MANAGED: &[&str] = &[
    "GAME",
    "CONSOLE",
    "VICTORY_OUTPUT",
    "VICTORY_BVH_BUILDER",
    "VICTORY_GPU",
    "VICTORY_MENU_KEY",
    "PROTON",
];

impl RunConf {
    /// Lee `run.conf`; si no existe, arranca vacío.
    pub fn load(path: &Path) -> Self {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        Self {
            lines: text.lines().map(|l| l.to_string()).collect(),
        }
    }

    /// Valor actual de una clave (admite comillas simples o dobles).
    pub fn get(&self, key: &str) -> Option<String> {
        for line in &self.lines {
            if let Some((k, v)) = split(line) {
                if k == key {
                    return Some(unquote(v));
                }
            }
        }
        None
    }

    /// Fija una clave: reemplaza la línea existente o la añade al final.
    pub fn set(&mut self, key: &str, value: &str) {
        let rendered = render(key, value);
        for line in &mut self.lines {
            if let Some((k, _)) = split(line) {
                if k == key {
                    *line = rendered;
                    return;
                }
            }
        }
        self.lines.push(rendered);
    }

    pub fn remove(&mut self, key: &str) {
        self.lines.retain(|line| match split(line) {
            Some((k, _)) => k != key,
            None => true,
        });
    }

    pub fn render(&self) -> String {
        let mut out = String::new();
        for line in &self.lines {
            out.push_str(line);
            out.push('\n');
        }
        out
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, self.render())
    }
}

/// Configuración recomendada según la GPU detectada.
///
/// En RDNA2 el perfil `series-s` aborta en `System Init` (issue #66 del repo),
/// así que la elección automática es `series-x`.
pub fn defaults_for(rdna: Option<u8>) -> (&'static str, &'static str, bool) {
    match rdna {
        Some(1) | Some(2) => ("series-x", "1920x1080", false),
        Some(3) | Some(4) => ("series-x", "2560x1440", true),
        _ => ("series-x", "1920x1080", false),
    }
}

/// Igual que [`defaults_for`], teniendo en cuenta el backend y la VRAM.
///
/// El port NVIDIA está probado a 2560x1440 con ray tracing en 12 GB. Con menos
/// VRAM se baja el perfil en vez de bloquear la instalación: 6-11 GB a 1080p
/// sin ray tracing, y por debajo de 6 GB a Series S 720p. En AMD, por debajo de
/// 6 GB también se baja a 720p sin ray tracing.
pub fn defaults_for_gpu(
    backend: Option<crate::detect::Backend>,
    rdna: Option<u8>,
    vram_mb: Option<u64>,
) -> (&'static str, &'static str, bool) {
    let vram = vram_mb.unwrap_or(0);
    match backend {
        Some(crate::detect::Backend::Nvidia) => {
            if vram >= 11_000 {
                ("series-x", "2560x1440", true)
            } else if vram >= 6 * 1024 {
                ("series-x", "1920x1080", false)
            } else {
                ("series-s", "1280x720", false)
            }
        }
        Some(crate::detect::Backend::Amd) if vram > 0 && vram < 7 * 1024 => {
            ("series-x", "1280x720", false)
        }
        _ => defaults_for(rdna),
    }
}

/// Ajustes de memoria para tarjetas por debajo de lo que el port tiene probado.
///
/// Son los que más pesan en VRAM y no dependen de FSR 4: el tope del pool de
/// texturas y, en NVIDIA, un presupuesto de VRAM con holgura para el
/// escritorio. Con `None` se deja el valor por defecto del port.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MemoryProfile {
    pub texture_pool_mb: Option<u64>,
    pub vram_budget_mb: Option<u64>,
}

/// Perfil de memoria recomendado para la tarjeta.
pub fn memory_profile(kind: crate::detect::Backend, gpu: &crate::detect::Gpu) -> MemoryProfile {
    let vram = gpu.vram_mb.unwrap_or(0);
    match kind {
        crate::detect::Backend::Nvidia => {
            if vram == 0 || vram >= 11_000 {
                return MemoryProfile::default();
            }
            let texture_pool_mb = match vram {
                v if v < 5 * 1024 => 512,
                v if v < 8 * 1024 => 768,
                _ => 1024,
            };
            // Deja 768 MiB al escritorio en las más pequeñas y 1 GiB en el
            // resto, sin bajar de 3 GiB (por debajo el port no cabe).
            let reserve = if vram < 5 * 1024 { 768 } else { 1024 };
            MemoryProfile {
                texture_pool_mb: Some(texture_pool_mb),
                vram_budget_mb: Some(vram.saturating_sub(reserve).max(3 * 1024)),
            }
        }
        crate::detect::Backend::Amd => {
            if vram == 0 || vram >= 7 * 1024 {
                return MemoryProfile::default();
            }
            MemoryProfile {
                texture_pool_mb: Some(if vram < 5 * 1024 { 768 } else { 1024 }),
                vram_budget_mb: None,
            }
        }
    }
}

/// Escribe (o borra) las claves del perfil de memoria en `run.conf`.
pub fn apply_memory_profile(
    port_dir: &Path,
    kind: crate::detect::Backend,
    gpu: &crate::detect::Gpu,
) -> std::io::Result<()> {
    let path = port_dir.join("run.conf");
    let mut conf = RunConf::load(&path);
    let profile = memory_profile(kind, gpu);
    set_or_remove(
        &mut conf,
        "VICTORY_TEXTURE_POOL_MB",
        profile.texture_pool_mb,
    );
    set_or_remove(&mut conf, "VICTORY_VRAM_BUDGET_MB", profile.vram_budget_mb);
    conf.save(&path)
}

fn set_or_remove<T: ToString>(conf: &mut RunConf, key: &str, value: Option<T>) {
    match value {
        Some(value) => conf.set(key, &value.to_string()),
        None => conf.remove(key),
    }
}

/// Fija `VICTORY_GPU` en `run.conf` (`amd` o `nvidia`).
pub fn set_backend(port_dir: &Path, backend: &str) -> std::io::Result<()> {
    let path = port_dir.join("run.conf");
    let mut conf = RunConf::load(&path);
    conf.set("VICTORY_GPU", backend);
    conf.save(&path)
}

/// Fija la tecla que abre el menú de ajustes del juego (`VICTORY_MENU_KEY`).
pub fn set_menu_key(port_dir: &Path, key: &str) -> std::io::Result<()> {
    let path = port_dir.join("run.conf");
    let mut conf = RunConf::load(&path);
    conf.set("VICTORY_MENU_KEY", key.trim());
    conf.save(&path)
}

/// Fija el Proton/GE-Proton con el que arranca el port (`PROTON`), o lo quita
/// para que `env.sh` lo detecte solo.
pub fn set_proton(port_dir: &Path, proton: Option<&Path>) -> std::io::Result<()> {
    let path = port_dir.join("run.conf");
    let mut conf = RunConf::load(&path);
    match proton {
        Some(proton) => conf.set("PROTON", &proton.to_string_lossy()),
        None => conf.remove("PROTON"),
    }
    conf.save(&path)
}

/// Escribe `run.conf` dentro del directorio del port.
pub fn write(
    port_dir: &Path,
    game: &Path,
    console: &str,
    output: &str,
    bvh: bool,
) -> std::io::Result<PathBuf> {
    write_with(port_dir, game, console, output, bvh, None)
}

/// Igual que [`write`], fijando también el idioma del juego.
///
/// `run.sh` vuelca `run.conf` después de sus propias variables, así que estas
/// claves (LANG/LC_ALL/LANGUAGE) llegan al proceso del juego y cambian su
/// idioma. Los locales `es_ES`/`en_US` pueden no estar generados en el sistema;
/// el juego usa la cadena igualmente.
pub fn write_with(
    port_dir: &Path,
    game: &Path,
    console: &str,
    output: &str,
    bvh: bool,
    lang: Option<&str>,
) -> std::io::Result<PathBuf> {
    let path = port_dir.join("run.conf");
    let mut conf = RunConf::load(&path);
    conf.set("GAME", &game.to_string_lossy());
    conf.set("CONSOLE", console);
    conf.set("VICTORY_OUTPUT", output);
    conf.set("VICTORY_BVH_BUILDER", if bvh { "1" } else { "0" });
    if let Some(lang) = lang {
        let (locale, language) = if lang.to_ascii_lowercase().starts_with("en") {
            ("en_US.UTF-8", "en")
        } else {
            ("es_ES.UTF-8", "es")
        };
        // Si el locale no está generado, Bash avisa al leer run.conf y el
        // juego no lo puede usar. Se cae a C.UTF-8, que siempre existe.
        let locale = if locale_available(locale) {
            locale
        } else {
            "C.UTF-8"
        };
        conf.set("LANG", locale);
        conf.set("LC_ALL", locale);
        conf.set("LANGUAGE", language);
    }
    conf.save(&path)?;
    Ok(path)
}

fn locale_available(locale: &str) -> bool {
    let Ok(out) = Command::new("locale").arg("-a").output() else {
        return false;
    };
    let want = normalize_locale(locale);
    let listed = String::from_utf8_lossy(&out.stdout)
        .lines()
        .any(|line| normalize_locale(line) == want);
    listed && locale_works(locale)
}

/// `locale -a` puede listar un locale que setlocale no puede cargar. Se
/// comprueba en un bash hijo, que es quien imprime el aviso.
fn locale_works(locale: &str) -> bool {
    let Ok(out) = Command::new("bash")
        .args(["-c", ":"])
        .env("LC_ALL", locale)
        .output()
    else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let err = String::from_utf8_lossy(&out.stderr);
    !err.contains("setlocale") && !err.contains("LC_ALL")
}

fn normalize_locale(locale: &str) -> String {
    locale
        .trim()
        .to_ascii_lowercase()
        .replace('-', "")
        .replace('_', "")
}

fn split(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim_start();
    if trimmed.starts_with('#') || trimmed.is_empty() {
        return None;
    }
    let (k, v) = trimmed.split_once('=')?;
    let key = k.trim();
    if key.is_empty() || key.contains(char::is_whitespace) {
        return None;
    }
    Some((key, v.trim()))
}

fn unquote(v: &str) -> String {
    let v = v.trim();
    if v.len() >= 2 {
        let bytes = v.as_bytes();
        let (a, _b) = (bytes[0], bytes[v.len() - 1]);
        if a == b'"' || a == b'\'' {
            return v[1..v.len() - 1].to_string();
        }
    }
    v.to_string()
}

/// `GAME` va entre comillas porque las rutas suelen tener espacios; el resto no.
fn render(key: &str, value: &str) -> String {
    if key == "GAME" || value.contains(char::is_whitespace) {
        format!("{key}=\"{value}\"")
    } else {
        format!("{key}={value}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_unknown_keys_and_comments() {
        let mut c = RunConf::default();
        c.lines = vec!["# mío".into(), "MUTE=1".into(), "GAME=\"/viejo\"".into()];
        c.set("GAME", "/nuevo disco/GTA VI XBOX");
        c.set("CONSOLE", "series-x");
        let text = c.render();
        assert!(text.contains("# mío"));
        assert!(text.contains("MUTE=1"));
        assert!(text.contains("GAME=\"/nuevo disco/GTA VI XBOX\""));
        assert!(text.contains("CONSOLE=series-x"));
        assert_eq!(c.get("GAME").as_deref(), Some("/nuevo disco/GTA VI XBOX"));
    }

    #[test]
    fn replaces_instead_of_duplicating() {
        let mut c = RunConf::default();
        c.set("GAME", "/a");
        c.set("GAME", "/b");
        assert_eq!(c.render().lines().count(), 1);
    }

    #[test]
    fn ignores_comments_and_blank_lines() {
        let mut c = RunConf::default();
        c.lines = vec![" ".into(), "# GAME=/x".into()];
        assert_eq!(c.get("GAME"), None);
    }

    #[test]
    fn language_locale_is_available() {
        let dir = std::env::temp_dir().join(format!("victory-locale-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = write_with(
            &dir,
            Path::new("/tmp/juego"),
            "series-x",
            "1920x1080",
            false,
            Some("es"),
        )
        .unwrap();
        let conf = RunConf::load(&path);
        let locale = conf.get("LC_ALL").unwrap();
        assert!(locale_available(&locale), "{locale}");
        assert_eq!(conf.get("LANGUAGE").as_deref(), Some("es"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn nvidia_card(vram_mb: u64) -> crate::detect::Gpu {
        crate::detect::Gpu {
            name: "NVIDIA".into(),
            vendor_id: "0x10de".into(),
            device_id: String::new(),
            pci: String::new(),
            vram_mb: Some(vram_mb),
            rdna: None,
            amd: false,
            nvidia: true,
            compute_cap: None,
            driver: None,
            open_modules: Some(true),
            bar1_mb: None,
        }
    }

    #[test]
    fn small_nvidia_gets_the_minimum_profile() {
        use crate::detect::Backend;
        assert_eq!(
            defaults_for_gpu(Some(Backend::Nvidia), None, Some(4 * 1024)),
            ("series-s", "1280x720", false)
        );
        let profile = memory_profile(Backend::Nvidia, &nvidia_card(4 * 1024));
        assert_eq!(profile.texture_pool_mb, Some(512));
        assert_eq!(profile.vram_budget_mb, Some(3 * 1024 + 256));
    }

    #[test]
    fn tested_nvidia_keeps_ray_tracing() {
        use crate::detect::Backend;
        assert_eq!(
            defaults_for_gpu(Some(Backend::Nvidia), None, Some(12 * 1024)),
            ("series-x", "2560x1440", true)
        );
        assert_eq!(
            memory_profile(Backend::Nvidia, &nvidia_card(12 * 1024)),
            MemoryProfile::default()
        );
    }

    #[test]
    fn eight_gb_amd_keeps_its_defaults() {
        use crate::detect::Backend;
        assert_eq!(
            defaults_for_gpu(Some(Backend::Amd), Some(2), Some(8176)),
            ("series-x", "1920x1080", false)
        );
        let mut gpu = nvidia_card(8176);
        gpu.nvidia = false;
        gpu.amd = true;
        gpu.vendor_id = "0x1002".into();
        gpu.rdna = Some(2);
        assert_eq!(memory_profile(Backend::Amd, &gpu), MemoryProfile::default());
    }

    #[test]
    fn memory_profile_is_written_and_cleared() {
        use crate::detect::Backend;
        let dir = std::env::temp_dir().join(format!("victory-profile-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("run.conf");
        RunConf::default().save(&path).unwrap();

        apply_memory_profile(&dir, Backend::Nvidia, &nvidia_card(4 * 1024)).unwrap();
        let conf = RunConf::load(&path);
        assert_eq!(conf.get("VICTORY_TEXTURE_POOL_MB").as_deref(), Some("512"));
        assert_eq!(conf.get("VICTORY_VRAM_BUDGET_MB").as_deref(), Some("3328"));

        apply_memory_profile(&dir, Backend::Nvidia, &nvidia_card(12 * 1024)).unwrap();
        let conf = RunConf::load(&path);
        assert_eq!(conf.get("VICTORY_TEXTURE_POOL_MB"), None);
        assert_eq!(conf.get("VICTORY_VRAM_BUDGET_MB"), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn menu_key_is_written_and_preserved() {
        let dir = std::env::temp_dir().join(format!("victory-menu-key-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        set_menu_key(&dir, "F2").unwrap();
        let path = write(
            &dir,
            Path::new("/tmp/juego"),
            "series-x",
            "1920x1080",
            false,
        )
        .unwrap();
        let conf = RunConf::load(&path);
        assert_eq!(conf.get("VICTORY_MENU_KEY").as_deref(), Some("F2"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn proton_is_written_and_can_be_cleared() {
        let dir = std::env::temp_dir().join(format!("victory-proton-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let proton = Path::new("/home/NexusGT/Proton GE/GE-Proton9-20");

        set_proton(&dir, Some(proton)).unwrap();
        let path = dir.join("run.conf");
        let conf = RunConf::load(&path);
        assert_eq!(
            conf.get("PROTON").as_deref(),
            Some(proton.to_str().unwrap())
        );
        assert!(conf
            .render()
            .contains("PROTON=\"/home/NexusGT/Proton GE/GE-Proton9-20\""));

        set_proton(&dir, None).unwrap();
        assert_eq!(RunConf::load(&path).get("PROTON"), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
