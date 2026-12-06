//! Herramientas que `setup.sh` exige y paquetes de Arch que las proporcionan.

use std::path::PathBuf;

#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct Tool {
    pub cmd: &'static str,
    pub package: &'static str,
}

/// Las mismas que comprueba `setup.sh` (paso `step_tools`), más lo que añade la UI.
pub const TOOLS: &[Tool] = &[
    Tool {
        cmd: "git",
        package: "git",
    },
    Tool {
        cmd: "curl",
        package: "curl",
    },
    Tool {
        cmd: "unzip",
        package: "unzip",
    },
    Tool {
        cmd: "tar",
        package: "tar",
    },
    Tool {
        cmd: "xz",
        package: "xz",
    },
    Tool {
        cmd: "python3",
        package: "python",
    },
    Tool {
        cmd: "ninja",
        package: "ninja",
    },
    Tool {
        cmd: "glslangValidator",
        package: "glslang",
    },
    Tool {
        cmd: "clang-cl",
        package: "clang",
    },
    Tool {
        cmd: "lld-link",
        package: "lld",
    },
    Tool {
        cmd: "llvm-lib",
        package: "llvm",
    },
    Tool {
        cmd: "x86_64-w64-mingw32-gcc",
        package: "mingw-w64-gcc",
    },
    Tool {
        cmd: "x86_64-w64-mingw32-strip",
        package: "mingw-w64-gcc",
    },
    Tool {
        cmd: "widl",
        package: "wine",
    },
    Tool {
        cmd: "wine",
        package: "wine",
    },
    Tool {
        cmd: "cargo",
        package: "rustup",
    },
    Tool {
        cmd: "rustup",
        package: "rustup",
    },
    Tool {
        cmd: "make",
        package: "base-devel",
    },
    Tool {
        cmd: "flex",
        package: "base-devel",
    },
    Tool {
        cmd: "bison",
        package: "base-devel",
    },
    Tool {
        cmd: "gcc",
        package: "base-devel",
    },
    Tool {
        cmd: "pkg-config",
        package: "base-devel",
    },
];

/// Librerías que necesita el build de Mesa (Arch).
pub const MESA_LIBS: &[&str] = &[
    "libdrm",
    "wayland",
    "wayland-protocols",
    "libx11",
    "libxcb",
    "libxshmfence",
    "libxrandr",
    "libxext",
    "zstd",
    "expat",
];

pub fn path_of(cmd: &str) -> Option<PathBuf> {
    crate::detect::which(cmd)
}

/// Herramientas ausentes del `PATH`.
pub fn missing() -> Vec<Tool> {
    TOOLS
        .iter()
        .copied()
        .filter(|t| path_of(t.cmd).is_none())
        .collect()
}

/// Paquetes de Arch a instalar para cubrir lo que falta (sin repetir).
pub fn packages(missing: &[Tool]) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for tool in missing {
        if !out.contains(&tool.package) {
            out.push(tool.package);
        }
    }
    out
}

/// Comando listo para pegar en una terminal de Arch.
pub fn pacman_command(missing: &[Tool]) -> Option<String> {
    let mut pkgs = packages(missing);
    if pkgs.is_empty() {
        return None;
    }
    pkgs.sort_unstable();
    Some(format!(
        "sudo pacman -S --needed {}{}",
        pkgs.join(" "),
        MESA_LIBS
            .iter()
            .map(|l| format!(" {l}"))
            .collect::<String>()
    ))
}
