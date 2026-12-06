//! Configuración persistente del lanzador (`~/.config/victory-launcher/config.toml`).
//!
//! Guarda lo que no cabe en `run.conf`: dónde está el port, qué commit está
//! instalado, con qué dump se estaba trabajando y las preferencias de la
//! interfaz. Todo se guarda solo al cambiar (no hay botón "Guardar").

use std::path::PathBuf;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub dir: String,
    /// Carpeta del port NVIDIA (la de AMD es `dir`).
    #[serde(default)]
    pub dir_nvidia: String,
    #[serde(default)]
    pub game: String,
    /// Commit instalado; lo usa el actualizador para saber qué falta.
    #[serde(default)]
    pub commit: String,
    #[serde(default)]
    pub game_version: String,
    /// Perfil de consola (`series-x` o `series-s`).
    #[serde(default)]
    pub console: String,
    #[serde(default)]
    pub output: String,
    #[serde(default)]
    pub rt: bool,
    #[serde(default = "default_lang")]
    pub lang: String,
    #[serde(default)]
    pub screen: String,
    #[serde(default = "yes")]
    pub close_on_play: bool,
    #[serde(default = "yes")]
    pub auto_prepare: bool,
    /// Ventana con la barra de progreso mientras el port prepara pipelines
    /// después de la primera partida.
    #[serde(default = "yes")]
    pub pipeline_progress: bool,
    #[serde(default)]
    pub fsr4: bool,
    /// `quality`, `balanced` o `performance` (ver `crate::fsr`).
    #[serde(default = "default_preset")]
    pub fsr_preset: String,
    #[serde(default)]
    pub frame_gen: bool,
    /// `auto`, `amd` o `nvidia`.
    #[serde(default = "default_backend")]
    pub backend: String,
    #[serde(default = "yes")]
    pub auto_update: bool,
    /// Tecla que abre el menú de ajustes del juego (`VICTORY_MENU_KEY`).
    #[serde(default = "default_menu_key")]
    pub menu_key: String,
    /// Proton/GE-Proton elegido (`PROTON` en `run.conf`); vacío = automático.
    #[serde(default)]
    pub proton: String,
    /// Menú mod Z-ROX: se inyecta al arrancar el juego.
    #[serde(default)]
    pub zrox_enabled: bool,
    /// Tecla que abre el menú de Z-ROX (formato del mod: `F4`, `Ctrl+F4`…).
    #[serde(default = "default_zrox_key")]
    pub zrox_key: String,
    #[serde(default = "one")]
    pub zoom: f32,
    #[serde(default)]
    pub win_w: f32,
    #[serde(default)]
    pub win_h: f32,
    #[serde(default)]
    pub win_x: f32,
    #[serde(default)]
    pub win_y: f32,
}

fn yes() -> bool {
    true
}
fn one() -> f32 {
    1.0
}
fn default_lang() -> String {
    "es".into()
}
fn default_preset() -> String {
    "performance".into()
}
fn default_backend() -> String {
    "auto".into()
}
fn default_zrox_key() -> String {
    crate::zrox::DEFAULT_KEY.into()
}
fn default_menu_key() -> String {
    "F1".into()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            dir: String::new(),
            dir_nvidia: String::new(),
            game: String::new(),
            commit: String::new(),
            game_version: String::new(),
            console: String::new(),
            output: String::new(),
            rt: false,
            lang: default_lang(),
            screen: String::new(),
            close_on_play: true,
            auto_prepare: true,
            pipeline_progress: true,
            fsr4: false,
            fsr_preset: default_preset(),
            frame_gen: false,
            backend: default_backend(),
            auto_update: true,
            menu_key: default_menu_key(),
            proton: String::new(),
            zrox_enabled: false,
            zrox_key: default_zrox_key(),
            zoom: 1.0,
            win_w: 0.0,
            win_h: 0.0,
            win_x: 0.0,
            win_y: 0.0,
        }
    }
}

pub fn config_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    base.join("victory-launcher/config.toml")
}

impl Settings {
    pub fn load() -> Self {
        let text = std::fs::read_to_string(config_path()).unwrap_or_default();
        toml::from_str(&text).unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = config_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = toml::to_string_pretty(self)
            .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
        std::fs::write(path, text)
    }
}
