//! Pruebas del motor de parches contra un repositorio git local.

use std::path::{Path, PathBuf};
use std::process::Command;

use launcher_core::patches::{self, Patch};

fn git(dir: &Path, args: &[&str]) -> std::process::Output {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .output()
        .expect("git");
    assert!(
        out.status.success(),
        "git {args:?} falló: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

fn repo(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("victory-patches-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q"]);
    dir
}

fn commit(dir: &Path, message: &str) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", message]);
}

fn patch(text: String) -> Patch {
    Patch {
        name: "prueba.patch",
        text: Box::leak(text.into_boxed_str()),
    }
}

/// Genera un parche real (con línea `index`) insertando `inserted` tras `a`.
fn make_patch(dir: &Path) -> String {
    std::fs::write(dir.join("run.rs"), "a\ninserted\nb\nc\nd\n").unwrap();
    let diff = git(dir, &["diff"]).stdout;
    git(dir, &["reset", "--hard", "-q", "HEAD"]);
    assert_eq!(
        std::fs::read_to_string(dir.join("run.rs")).unwrap(),
        "a\nb\nc\nd\n"
    );
    String::from_utf8(diff).unwrap()
}

#[test]
fn applies_twice_without_duplicating() {
    let dir = repo("idempotente");
    std::fs::write(dir.join("run.rs"), "a\nb\nc\nd\n").unwrap();
    commit(&dir, "base");
    let text = make_patch(&dir);
    let p = patch(text);

    patches::apply(&dir, std::slice::from_ref(&p)).expect("primera aplicación");
    let once = std::fs::read_to_string(dir.join("run.rs")).unwrap();
    assert!(once.contains("inserted"));

    patches::apply(&dir, std::slice::from_ref(&p)).expect("segunda aplicación");
    let twice = std::fs::read_to_string(dir.join("run.rs")).unwrap();
    assert_eq!(once, twice);
    assert_eq!(twice.matches("inserted").count(), 1);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn only_the_amd_menu_patches_are_kept() {
    assert!(patches::for_backend(launcher_core::detect::Backend::Nvidia).is_empty());
    let amd = patches::for_backend(launcher_core::detect::Backend::Amd);
    assert_eq!(amd.len(), 2);
    assert_eq!(amd[0].name, "menu-key-and-save.patch");
    assert_eq!(amd[1].name, "menu-key-modifiers.patch");
}

#[test]
fn conflicting_three_way_fails_and_leaves_the_tree_clean() {
    let dir = repo("conflicto");
    std::fs::write(dir.join("run.rs"), "a\nb\nc\nd\n").unwrap();
    commit(&dir, "base");

    // Parche que cambia `b` por `B`.
    std::fs::write(dir.join("run.rs"), "a\nB\nc\nd\n").unwrap();
    let text = String::from_utf8(git(&dir, &["diff"]).stdout).unwrap();
    git(&dir, &["reset", "--hard", "-q", "HEAD"]);

    // El oficial cambia la misma línea de otra forma: conflicto real.
    std::fs::write(dir.join("run.rs"), "a\nb upstream\nc\nd\n").unwrap();
    commit(&dir, "cambio incompatible");

    let err = patches::apply(&dir, &[patch(text)]).expect_err("debe fallar");
    assert!(!err.is_empty());
    let after = std::fs::read_to_string(dir.join("run.rs")).unwrap();
    assert!(!after.contains("<<<<<<<"), "{after}");
    assert!(!after.contains("B\n"), "{after}");
    let unmerged = git(&dir, &["diff", "--name-only", "--diff-filter=U"]).stdout;
    assert!(String::from_utf8_lossy(&unmerged).trim().is_empty());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn survives_context_drift_with_three_way() {
    let dir = repo("deriva");
    std::fs::write(dir.join("run.rs"), "a\nb\nc\nd\n").unwrap();
    commit(&dir, "base");
    let text = make_patch(&dir);

    // El oficial cambia justo la línea de contexto del parche: el apply normal
    // falla, pero el merge a tres bandas debe conservar ambas cosas.
    std::fs::write(dir.join("run.rs"), "a\nb\nc changed\nd\n").unwrap();
    commit(&dir, "deriva del oficial");

    patches::apply(&dir, &[patch(text)]).expect("merge a tres bandas");
    let final_text = std::fs::read_to_string(dir.join("run.rs")).unwrap();
    assert!(final_text.contains("inserted"), "{final_text}");
    assert!(final_text.contains("c changed"), "{final_text}");

    let _ = std::fs::remove_dir_all(&dir);
}
