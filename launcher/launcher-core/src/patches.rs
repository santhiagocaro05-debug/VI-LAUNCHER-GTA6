//! Parches propios que se aplican encima del port oficial.
//!
//! Se mantienen aquí, no en un fork del port. Si el oficial cambia el contexto,
//! el parche falla y el launcher vuelve al commit anterior en vez de dejar un
//! port a medias.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

pub struct Patch {
    pub name: &'static str,
    pub text: &'static str,
}

pub const AMD: &[Patch] = &[
    Patch {
        name: "menu-key-and-save.patch",
        text: include_str!("../../patches/amd/menu-key-and-save.patch"),
    },
    Patch {
        name: "menu-key-modifiers.patch",
        text: include_str!("../../patches/amd/menu-key-modifiers.patch"),
    },
];

pub const NVIDIA: &[Patch] = &[];

pub fn for_backend(backend: crate::detect::Backend) -> &'static [Patch] {
    match backend {
        crate::detect::Backend::Amd => AMD,
        crate::detect::Backend::Nvidia => NVIDIA,
    }
}

struct Applied {
    ok: bool,
    stderr: String,
}

fn git_apply(dir: &Path, args: &[&str], text: &str) -> Result<Applied, String> {
    let mut child = Command::new("git")
        .arg("apply")
        .args(args)
        .arg("-")
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("no pude ejecutar git apply: {e}"))?;
    if let Some(stdin) = child.stdin.as_mut() {
        stdin
            .write_all(text.as_bytes())
            .map_err(|e| format!("no pude escribir el parche: {e}"))?;
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("git apply no terminó: {e}"))?;
    Ok(Applied {
        ok: out.status.success(),
        stderr: String::from_utf8_lossy(&out.stderr).trim().to_string(),
    })
}

/// `true` si el índice tiene conflictos sin resolver.
fn has_conflicts(dir: &Path) -> bool {
    let Ok(out) = Command::new("git")
        .args(["diff", "--name-only", "--diff-filter=U"])
        .current_dir(dir)
        .output()
    else {
        return true;
    };
    !String::from_utf8_lossy(&out.stdout).trim().is_empty()
}

/// Intenta el merge a tres bandas. `git apply -3` implica `--index`, así que
/// después se deja el cambio sin preparar, como el resto de parches.
///
/// Un merge con conflictos no cuenta como aplicado: `git apply -3` puede
/// terminar con código 0 y dejar `<<<<<<<` en el archivo. En ese caso se
/// revierte el árbol y se devuelve el fallo, para que el llamante no compile
/// un archivo con marcadores de conflicto.
fn apply_three_way(dir: &Path, text: &str) -> Result<Applied, String> {
    let applied = git_apply(dir, &["-3"], text)?;
    if applied.ok && !has_conflicts(dir) {
        let _ = Command::new("git")
            .args(["reset", "-q"])
            .current_dir(dir)
            .status();
        return Ok(applied);
    }
    let _ = Command::new("git")
        .args(["reset", "--hard", "-q", "HEAD"])
        .current_dir(dir)
        .status();
    Ok(Applied {
        ok: false,
        stderr: if applied.stderr.is_empty() {
            "el merge a tres bandas dejó conflictos sin resolver".to_string()
        } else {
            applied.stderr
        },
    })
}

/// Aplica los parches de un backend. Es idempotente: si un parche ya estaba
/// aplicado, se salta. Si el contexto se movió pero el cambio sigue teniendo
/// sentido, el merge a tres bandas lo coloca igualmente.
pub fn apply(dir: &Path, patches: &[Patch]) -> Result<(), String> {
    for patch in patches {
        let check = git_apply(dir, &["--check"], patch.text)?;
        if check.ok {
            let applied = git_apply(dir, &[], patch.text)?;
            if !applied.ok {
                return Err(format!(
                    "el parche {} no se pudo aplicar: {}",
                    patch.name, applied.stderr
                ));
            }
            continue;
        }
        let reverse = git_apply(dir, &["--reverse", "--check"], patch.text)?;
        if reverse.ok {
            continue;
        }
        let three = apply_three_way(dir, patch.text)?;
        if three.ok {
            continue;
        }
        let detail = if !three.stderr.is_empty() {
            &three.stderr
        } else if !check.stderr.is_empty() {
            &check.stderr
        } else {
            &reverse.stderr
        };
        return Err(format!(
            "el parche {} ya no aplica (el port oficial cambió): {}. \
             Actualiza el launcher para recibir un parche revisado.",
            patch.name, detail
        ));
    }
    Ok(())
}
