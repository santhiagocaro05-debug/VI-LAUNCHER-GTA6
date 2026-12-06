//! Escalas de FSR 4 y resoluciones del título.
//!
//! Series X usa los modos del SDK de FSR 4 (`VICTORY_FSR_4K`). Series S no
//! tiene esos modos: FSR 4 sirve el upscaler propio del título
//! (`VICTORY_FSR_HOST=1`) y el "preset" ajusta su escala de render
//! (`VICTORY_RENDER_SCALE`). El título no baja de 2/3, por eso "rendimiento"
//! en S es 0.67 y no 0.5.

/// Resoluciones que el título tiene como modo de pantalla.
pub const OUTPUTS: [&str; 5] = [
    "1280x720",
    "1664x936",
    "1920x1080",
    "2560x1440",
    "3840x2160",
];

/// Presets, en el orden en que se muestran.
pub const PRESETS: [&str; 3] = ["quality", "balanced", "performance"];

pub fn valid_output(spec: &str) -> bool {
    spec == "native" || OUTPUTS.contains(&spec)
}

/// `<w>x<h>` de una resolución del título; `native` vale como 3840x2160
/// (el tamaño de partida del título cuando no se le pide otro).
pub fn parse_output(spec: &str) -> Option<(u32, u32)> {
    if spec == "native" {
        return Some((3840, 2160));
    }
    let (w, h) = spec.split_once(['x', 'X'])?;
    let size = (w.parse().ok()?, h.parse().ok()?);
    OUTPUTS.iter().any(|m| *m == spec).then_some(size)
}

/// Escala de render del preset para el perfil dado.
pub fn preset_scale(console: &str, preset: &str) -> f32 {
    if console == "series-s" {
        match preset {
            "quality" => 1.0,
            "balanced" => 0.8,
            _ => 2.0 / 3.0,
        }
    } else {
        match preset {
            "quality" => 2.0 / 3.0,
            "balanced" => 1.0 / 1.7,
            _ => 0.5,
        }
    }
}

/// Tamaño de render que resulta de un preset (truncado, como el port).
pub fn render_size(console: &str, preset: &str, output: (u32, u32)) -> (u32, u32) {
    let scale = preset_scale(console, preset);
    (
        (output.0 as f32 * scale) as u32,
        (output.1 as f32 * scale) as u32,
    )
}

/// Escribe los interruptores de FSR en `run.conf` según perfil y preset.
///
/// El lanzador es el dueño de estas claves: primero se borran todas y luego se
/// ponen las que tocan. Series S nunca lleva `VICTORY_FSR_4K`.
pub fn write_conf(
    conf: &mut crate::config::RunConf,
    console: &str,
    enabled: bool,
    preset: &str,
    frame_gen: bool,
) {
    conf.remove("VICTORY_FSR_4K");
    conf.remove("VICTORY_FSR_HOST");
    conf.remove("VICTORY_RENDER_SCALE");
    if enabled {
        if console == "series-s" {
            let scale = preset_scale("series-s", preset);
            conf.set("VICTORY_FSR_HOST", "1");
            conf.set("VICTORY_RENDER_SCALE", &format!("{scale:.4}"));
        } else {
            conf.set("VICTORY_FSR_4K", preset);
        }
    }
    if enabled && console != "series-s" && frame_gen {
        conf.set("VICTORY_FIDELITYFX_FRAMEGEN", "1");
    } else {
        conf.remove("VICTORY_FIDELITYFX_FRAMEGEN");
    }
}

/// Etiqueta legible de un preset.
pub fn preset_label(preset: &str) -> &'static str {
    match preset {
        "quality" => "Calidad",
        "balanced" => "Equilibrado",
        _ => "Rendimiento",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn series_x_presets() {
        assert_eq!(
            render_size("series-x", "quality", (1920, 1080)),
            (1280, 720)
        );
        assert_eq!(
            render_size("series-x", "balanced", (1920, 1080)),
            (1129, 635)
        );
        assert_eq!(
            render_size("series-x", "performance", (1920, 1080)),
            (960, 540)
        );
        assert_eq!(
            render_size("series-x", "performance", (3840, 2160)),
            (1920, 1080)
        );
    }

    #[test]
    fn series_s_presets() {
        assert_eq!(
            render_size("series-s", "quality", (1920, 1080)),
            (1920, 1080)
        );
        assert_eq!(
            render_size("series-s", "balanced", (1920, 1080)),
            (1536, 864)
        );
        assert_eq!(
            render_size("series-s", "performance", (1920, 1080)),
            (1280, 720)
        );
    }

    fn conf() -> crate::config::RunConf {
        crate::config::RunConf::load(std::path::Path::new("/no/existe"))
    }

    #[test]
    fn series_x_writes_fsr_4k() {
        let mut c = conf();
        write_conf(&mut c, "series-x", true, "quality", true);
        assert_eq!(c.get("VICTORY_FSR_4K").as_deref(), Some("quality"));
        assert_eq!(c.get("VICTORY_FSR_HOST"), None);
        assert_eq!(c.get("VICTORY_RENDER_SCALE"), None);
        assert_eq!(c.get("VICTORY_FIDELITYFX_FRAMEGEN").as_deref(), Some("1"));
    }

    #[test]
    fn series_s_writes_host_and_scale() {
        let mut c = conf();
        write_conf(&mut c, "series-s", true, "balanced", true);
        assert_eq!(c.get("VICTORY_FSR_HOST").as_deref(), Some("1"));
        assert_eq!(c.get("VICTORY_RENDER_SCALE").as_deref(), Some("0.8000"));
        assert_eq!(c.get("VICTORY_FSR_4K"), None);
        assert_eq!(c.get("VICTORY_FIDELITYFX_FRAMEGEN"), None);
    }

    #[test]
    fn off_clears_everything() {
        let mut c = conf();
        write_conf(&mut c, "series-s", true, "performance", false);
        write_conf(&mut c, "series-s", false, "performance", false);
        assert_eq!(c.get("VICTORY_FSR_4K"), None);
        assert_eq!(c.get("VICTORY_FSR_HOST"), None);
        assert_eq!(c.get("VICTORY_RENDER_SCALE"), None);
    }

    #[test]
    fn outputs() {
        assert!(valid_output("native"));
        assert!(valid_output("1920x1080"));
        assert!(!valid_output("1920x1800"));
        assert_eq!(parse_output("1664x936"), Some((1664, 936)));
        assert_eq!(parse_output("native"), Some((3840, 2160)));
        assert_eq!(parse_output("1024x768"), None);
    }
}
