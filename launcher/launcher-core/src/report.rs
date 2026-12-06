//! Informe de diagnóstico en texto, para adjuntar en un issue o revisar a mano.

use std::path::Path;

use crate::{deps, detect, version};

/// Texto completo del informe: entorno, dump, dependencias, versiones y las
/// últimas líneas del log de la última partida.
pub fn text(port_dir: &Path, game: Option<&Path>) -> String {
    let report = detect::Report::environment(game);
    let versions = version::Versions::read(port_dir, game);
    let missing = deps::missing();

    let mut out = String::new();
    out.push_str("VIctory xmem — informe de diagnóstico\n");
    out.push_str(&format!("Fecha: {}\n", timestamp()));
    out.push_str(&format!("Port:  {}\n", port_dir.display()));
    out.push_str(&format!(
        "Dump:  {}\n\n",
        game.map(|g| g.display().to_string())
            .unwrap_or_else(|| "—".into())
    ));

    out.push_str("Comprobaciones\n");
    for c in &report.checks {
        out.push_str(&format!(
            "  {:<6} {:<22} {}\n",
            match c.status {
                detect::Status::Ok => "ok",
                detect::Status::Warn => "aviso",
                detect::Status::Fail => "fallo",
            },
            c.name,
            c.detail
        ));
    }

    out.push_str("\nVersiones\n");
    out.push_str(&format!(
        "  repo    {}\n",
        versions.repo.as_deref().unwrap_or("—")
    ));
    out.push_str(&format!(
        "  mesa    {}\n",
        versions.mesa.as_deref().unwrap_or("—")
    ));
    out.push_str(&format!(
        "  vkd3d   {}\n",
        versions.vkd3d.as_deref().unwrap_or("—")
    ));
    out.push_str(&format!(
        "  dump    {}\n",
        versions.game.as_deref().unwrap_or("—")
    ));
    out.push_str(&format!("  launcher {}\n", versions.launcher));

    out.push_str("\nDependencias\n");
    if missing.is_empty() {
        out.push_str("  todas presentes\n");
    } else {
        let names: Vec<&str> = missing.iter().map(|t| t.cmd).collect();
        out.push_str(&format!("  faltan: {}\n", names.join(", ")));
    }

    let log = port_dir.join("local/run/last.log");
    out.push_str(&format!("\nÚltimas líneas de {}\n", log.display()));
    match std::fs::read_to_string(&log) {
        Ok(text) => {
            let lines: Vec<&str> = text.lines().collect();
            let start = lines.len().saturating_sub(40);
            for line in &lines[start..] {
                out.push_str(&format!("  {line}\n"));
            }
        }
        Err(_) => out.push_str("  (sin log)\n"),
    }
    out
}

fn timestamp() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("epoch {now}")
}
