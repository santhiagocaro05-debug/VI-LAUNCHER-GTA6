//! Actualizador contra el repositorio **oficial** del port.
//!
//! El port no es un fork: es un clon del oficial (AMD o NVIDIA) más una capa
//! de parches que vive en el launcher. Por eso la actualización hace
//! `fetch` + `reset --hard` + reaplicar parches, no un rebase de commits
//! propios.
//!
//! Reglas:
//! - `run.sh`, `env.sh`, `config/`, `tools/` → sólo checkout.
//! - `setup.sh`, `patches/`, refs fijadas → `setup.sh`.
//! - `crates/victory-*` → además, `run.sh warm`.

use std::path::Path;

use crate::detect::Backend;
use crate::patches::{self, Patch};
use crate::runner::capture;

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Plan {
    pub rebuild: bool,
    pub rebuild_mesa: bool,
    pub warm: bool,
    pub notes: Vec<String>,
}

impl Plan {
    pub fn summary(&self) -> String {
        let mut parts = Vec::new();
        if self.rebuild_mesa {
            parts.push("recompilar Mesa/RADV (20-40 min)".to_string());
        } else if self.rebuild {
            parts.push("recompilar el port".to_string());
        }
        if self.warm {
            parts.push("conviene rehacer la caché de pipelines (warm)".to_string());
        }
        if parts.is_empty() {
            parts.push("sólo actualizar los scripts (rápido)".to_string());
        }
        parts.join(" · ")
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Info {
    pub current: String,
    pub target: String,
    pub commits: Vec<String>,
    pub files: Vec<String>,
    pub plan: Plan,
}

/// Busca actualizaciones en `origin/main`. `Ok(None)` = ya está al día.
///
/// No rechaza el árbol por estar modificado: los parches propios viven en el
/// worktree y se descartan/re aplican en `apply`.
pub fn check(dir: &Path) -> Result<Option<Info>, String> {
    let (ok, current) = capture(dir, "git", &["rev-parse", "--short", "HEAD"])
        .map_err(|e| format!("git no está disponible: {e}"))?;
    if !ok {
        return Err(format!("{} no es un repositorio git", dir.display()));
    }
    let current = current.trim().to_string();

    let fetch = std::process::Command::new("timeout")
        .args(["30", "git", "fetch", "--quiet", "origin"])
        .current_dir(dir)
        .output()
        .map_err(|e| format!("no pude ejecutar git fetch: {e}"))?;
    if !fetch.status.success() {
        return Err("no pude contactar con GitHub (sin red o sin permisos)".to_string());
    }

    let (ok, target) =
        capture(dir, "git", &["rev-parse", "--short", "origin/main"]).map_err(|e| e.to_string())?;
    if !ok {
        return Err("no encuentro origin/main".to_string());
    }
    let target = target.trim().to_string();
    if target == current {
        return Ok(None);
    }

    let (_, log) = capture(
        dir,
        "git",
        &[
            "log",
            "--oneline",
            "--no-decorate",
            "-n",
            "40",
            &format!("{current}..{target}"),
        ],
    )
    .map_err(|e| e.to_string())?;
    let commits: Vec<String> = log.lines().map(|l| l.to_string()).collect();

    let (_, diff) = capture(
        dir,
        "git",
        &["diff", "--name-only", &format!("{current}..{target}")],
    )
    .map_err(|e| e.to_string())?;
    let files: Vec<String> = diff.lines().map(|l| l.to_string()).collect();

    let plan = plan_for(dir, &files, &current, &target);
    Ok(Some(Info {
        current,
        target,
        commits,
        files,
        plan,
    }))
}

fn plan_for(dir: &Path, files: &[String], current: &str, target: &str) -> Plan {
    let mut plan = Plan::default();
    for file in files {
        if file.starts_with("patches/mesa") {
            plan.rebuild = true;
            plan.rebuild_mesa = true;
        }
        if file.starts_with("patches/") || file == "setup.sh" {
            plan.rebuild = true;
        }
        if file.starts_with("crates/victory-shader")
            || file.starts_with("crates/victory-pipeline")
            || file.starts_with("crates/victory-gpu")
            || file.starts_with("crates/victory-hle")
        {
            plan.warm = true;
            plan.notes
                .push(format!("{file}: cambia la traducción de shaders/recursos"));
        }
        if file == "run.sh"
            || file == "env.sh"
            || file.starts_with("config/")
            || file.starts_with("tools/")
        {
            plan.notes
                .push(format!("{file}: script, no requiere compilar"));
        }
    }

    if files.iter().any(|f| f == "setup.sh") {
        let range = format!("{current}..{target}");
        if let Ok((true, diff)) = capture(dir, "git", &["diff", "-U0", &range, "--", "setup.sh"]) {
            let pins_changed = diff.lines().any(|l| {
                (l.starts_with('+') || l.starts_with('-'))
                    && (l.contains("MESA=") || l.contains("mesa-2"))
            });
            if pins_changed {
                plan.rebuild_mesa = true;
            }
        }
    }
    plan
}

#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct ApplyOptions {
    /// Aceptar recompilar (si es false, un plan con rebuild se rechaza).
    pub rebuild: bool,
    /// Ejecutar `run.sh warm` después.
    pub warm: bool,
    pub backend: Backend,
}

impl Default for ApplyOptions {
    fn default() -> Self {
        Self {
            rebuild: false,
            warm: false,
            backend: Backend::Amd,
        }
    }
}

/// Aplica la actualización. Devuelve el commit final o revierte al de partida.
pub fn apply(
    dir: &Path,
    info: &Info,
    opts: ApplyOptions,
    patches: &[Patch],
    sink: &dyn Fn(String),
) -> Result<String, String> {
    if info.plan.rebuild && !opts.rebuild {
        return Err("la actualización requiere recompilar: confirma y reintenta".to_string());
    }
    let previous = info.current.clone();
    sink(format!(
        "==> actualizando {} -> {}",
        info.current, info.target
    ));

    let status =
        crate::runner::run_streamed(dir, "git", &["reset", "--hard", "origin/main"], |line| {
            sink(line.to_string())
        })
        .map_err(|e| format!("no pude ejecutar git reset: {e}"))?;
    if !status.success() {
        return Err("no pude mover el port al commit oficial".to_string());
    }

    if let Err(err) = patches::apply(dir, patches) {
        rollback(dir, &previous, patches, sink);
        return Err(err);
    }

    if info.plan.rebuild {
        sink("==> compilando (setup.sh)".to_string());
        let status = crate::runner::run_streamed_env(
            dir,
            "./setup.sh",
            &[],
            &[
                ("XWIN_ACCEPT_LICENSE", "true"),
                ("ACCEPT_MS_LICENSE", "1"),
                ("VICTORY_GPU", opts.backend.id()),
            ],
            |line| sink(line.to_string()),
        )
        .map_err(|e| format!("no pude ejecutar setup.sh: {e}"))?;
        if !status.success() {
            rollback(dir, &previous, patches, sink);
            return Err(format!(
                "setup.sh falló; se ha vuelto al commit {previous} (revisa deps/*.log)"
            ));
        }
    }

    if opts.warm && info.plan.warm {
        sink("==> rehaciendo la caché de pipelines (run.sh warm)".to_string());
        let status = crate::runner::run_streamed_env(
            dir,
            "./run.sh",
            &["warm", "--used"],
            &[("VICTORY_GPU", opts.backend.id())],
            |line| sink(line.to_string()),
        )
        .map_err(|e| format!("no pude ejecutar run.sh warm: {e}"))?;
        if !status.success() {
            sink("aviso: run.sh warm falló; la caché se rehará al jugar".to_string());
        }
    }

    let (_, commit) = capture(dir, "git", &["rev-parse", "--short", "HEAD"])
        .map_err(|e| format!("no pude leer el commit final: {e}"))?;
    let commit = commit.trim().to_string();
    sink(format!("==> actualizado a {commit}"));
    Ok(commit)
}

fn rollback(dir: &Path, previous: &str, patches: &[Patch], sink: &dyn Fn(String)) {
    sink(format!("==> revirtiendo a {previous}"));
    let _ = crate::runner::run_streamed(dir, "git", &["reset", "--hard", previous], |line| {
        sink(line.to_string())
    });
    if let Err(err) = patches::apply(dir, patches) {
        sink(format!("aviso: no pude reaplicar los parches: {err}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_classifies_paths() {
        let files = vec![
            "run.sh".to_string(),
            "crates/victory-gpu/src/host.rs".to_string(),
            "setup.sh".to_string(),
        ];
        let plan = plan_for(Path::new("/"), &files, "aaa", "bbb");
        assert!(plan.warm);
        assert!(plan.rebuild);
        assert!(plan.summary().contains("pipelines"));
    }

    #[test]
    fn plan_marks_rebuild_for_patches() {
        let files = vec!["patches/vkd3d.patch".to_string()];
        let plan = plan_for(Path::new("/"), &files, "aaa", "bbb");
        assert!(plan.rebuild);
        assert!(!plan.rebuild_mesa);
    }

    #[test]
    fn backend_is_part_of_the_apply_options() {
        let opts = ApplyOptions::default();
        assert_eq!(opts.backend, Backend::Amd);
    }
}
