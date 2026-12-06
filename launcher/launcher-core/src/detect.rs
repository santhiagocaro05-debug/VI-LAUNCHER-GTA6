//! Detección del entorno: distro, GPU, memoria, discos y runtime de Windows.

use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, serde::Serialize)]
pub struct Distro {
    pub id: String,
    pub name: String,
    pub arch: bool,
}

pub fn distro() -> Distro {
    let (mut id, mut name) = (String::from("unknown"), String::from("Linux"));
    if let Ok(text) = std::fs::read_to_string("/etc/os-release") {
        for line in text.lines() {
            if let Some(v) = line.strip_prefix("ID=") {
                id = v.trim_matches('"').to_string();
            }
            if let Some(v) = line.strip_prefix("PRETTY_NAME=") {
                name = v.trim_matches('"').to_string();
            }
        }
    }
    let arch = Path::new("/etc/arch-release").exists() || id == "arch";
    Distro { id, name, arch }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Gpu {
    /// "AMD Radeon RX 6650 XT"
    pub name: String,
    pub vendor_id: String,
    pub device_id: String,
    pub pci: String,
    pub vram_mb: Option<u64>,
    /// Generación RDNA según la tabla de ids conocidos (1..=4).
    pub rdna: Option<u8>,
    pub amd: bool,
    pub nvidia: bool,
    /// Compute capability de NVIDIA (8.9 en Ada, 8.6 en Ampere...).
    pub compute_cap: Option<f32>,
    pub driver: Option<String>,
    /// `Some(true)` = módulos open de NVIDIA; `Some(false)` = propietarios.
    pub open_modules: Option<bool>,
    /// Tamaño de BAR1 en MiB (Resizable BAR) en NVIDIA.
    pub bar1_mb: Option<u64>,
}

/// Backend del port que se usará según la tarjeta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum Backend {
    Amd,
    Nvidia,
}

impl Backend {
    pub fn id(self) -> &'static str {
        match self {
            Backend::Amd => "amd",
            Backend::Nvidia => "nvidia",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Backend::Amd => "AMD (RADV)",
            Backend::Nvidia => "NVIDIA (um-layer)",
        }
    }
}

/// Ids de dispositivo AMD conocidos: (id, generación RDNA, nombre orientativo).
const AMD_DEVS: &[(&str, u8, &str)] = &[
    // RDNA 1
    ("731f", 1, "Navi 10"),
    ("7340", 1, "Navi 14"),
    // RDNA 2
    ("73bf", 2, "Navi 21"),
    ("73df", 2, "Navi 22"),
    ("73ef", 2, "Navi 23"),
    ("73e3", 2, "Navi 24"),
    ("73ff", 2, "Navi 23"),
    // RDNA 3
    ("744c", 3, "Navi 31"),
    ("747e", 3, "Navi 32"),
    ("7480", 3, "Navi 33"),
    ("7483", 3, "Navi 33"),
    // RDNA 4
    ("7550", 4, "Navi 48"),
    ("7590", 4, "Navi 44"),
];

fn read_trim(path: &Path) -> Option<String> {
    std::fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
}

fn lspci_name(pci: &str) -> Option<String> {
    let out = Command::new("lspci")
        .args(["-nn", "-s", pci])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().next()?;
    // "...: Advanced Micro Devices, Inc. [AMD/ATI] Navi 23 [Radeon RX 6650 XT] [1002:73ef] (rev c1)"
    let after = line.split_once("]: ")?.1;
    let name = match after.rsplit_once(" [") {
        Some((head, _)) => head,
        None => after,
    };
    Some(name.trim().to_string())
}

/// Datos que `nvidia-smi` da de cada tarjeta.
#[derive(Debug, Clone)]
struct NvidiaInfo {
    name: String,
    vram_mb: u64,
    compute_cap: Option<f32>,
    driver: Option<String>,
    pci: Option<String>,
}

fn nvidia_info() -> Vec<NvidiaInfo> {
    let Ok(out) = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,memory.total,compute_cap,driver_version,pci.bus_id",
            "--format=csv,noheader,nounits",
        ])
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split(',').map(str::trim).collect();
            if fields.len() < 5 {
                return None;
            }
            let vram_mb = fields[1].parse::<u64>().ok()?;
            Some(NvidiaInfo {
                name: fields[0].to_string(),
                vram_mb,
                compute_cap: fields[2].parse::<f32>().ok(),
                driver: Some(fields[3].to_string()),
                pci: Some(fields[4].to_string()),
            })
        })
        .collect()
}

fn nvidia_open_modules() -> Option<bool> {
    let text = std::fs::read_to_string("/proc/driver/nvidia/version").ok()?;
    Some(text.contains("Open Kernel Module"))
}

/// BAR1 en MiB (Resizable BAR) según `nvidia-smi -q -d MEMORY`.
fn nvidia_bar1() -> Option<u64> {
    let out = Command::new("nvidia-smi")
        .args(["-q", "-d", "MEMORY"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let mut in_bar1 = false;
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let text = line.trim();
        if text.starts_with("BAR1 Memory Usage") {
            in_bar1 = true;
            continue;
        }
        if in_bar1 {
            if let Some(rest) = text.strip_prefix("Total") {
                let value = rest.trim_start_matches(':').trim();
                return value
                    .split_whitespace()
                    .next()
                    .and_then(|n| n.parse::<u64>().ok());
            }
            if text.starts_with("FB Memory Usage") {
                break;
            }
        }
    }
    None
}

/// Parte `dominio:bus:dispositivo.función` en `bus:dispositivo.función`.
fn pci_tail(pci: &str) -> String {
    let parts: Vec<&str> = pci.split(':').collect();
    if parts.len() >= 2 {
        format!("{}:{}", parts[parts.len() - 2], parts[parts.len() - 1])
    } else {
        pci.to_string()
    }
}

fn nvidia_match(infos: &[NvidiaInfo], used: &[bool], pci: &str, name: &str) -> Option<usize> {
    if !pci.is_empty() {
        let tail = pci_tail(pci);
        if let Some(index) = infos.iter().enumerate().position(|(i, info)| {
            !used[i] && info.pci.as_deref().is_some_and(|p| pci_tail(p) == tail)
        }) {
            return Some(index);
        }
    }
    if let Some(index) = infos
        .iter()
        .enumerate()
        .position(|(i, info)| !used[i] && info.name.eq_ignore_ascii_case(name))
    {
        return Some(index);
    }
    infos.iter().enumerate().position(|(i, _)| !used[i])
}

/// Todas las tarjetas DRM con datos de PCI, empezando por `card0`.
pub fn gpus() -> Vec<Gpu> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir("/sys/class/drm") else {
        return out;
    };
    let mut cards: Vec<_> = entries
        .flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().to_string();
            n.starts_with("card") && n[4..].chars().all(|c| c.is_ascii_digit()) && n.len() > 4
        })
        .collect();
    cards.sort_by_key(|e| e.file_name());

    for entry in cards {
        let dev = entry.path().join("device");
        let Some(vendor_id) = read_trim(&dev.join("vendor")) else {
            continue;
        };
        let device_id = read_trim(&dev.join("device")).unwrap_or_default();
        let id = device_id.trim_start_matches("0x").to_ascii_lowercase();
        let known = AMD_DEVS.iter().find(|(d, _, _)| *d == id);
        let vram_mb = read_trim(&dev.join("mem_info_vram_total"))
            .and_then(|s| s.parse::<u64>().ok())
            .map(|b| b / 1024 / 1024);
        let pci = std::fs::canonicalize(&dev)
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
            .unwrap_or_default();
        let name = lspci_name(&pci)
            .or_else(|| known.map(|(_, _, n)| format!("AMD {n}")))
            .unwrap_or_else(|| format!("GPU {vendor_id}:{device_id}"));
        let amd = vendor_id.eq_ignore_ascii_case("0x1002");
        let nvidia = vendor_id.eq_ignore_ascii_case("0x10de");
        out.push(Gpu {
            name,
            vendor_id,
            device_id,
            pci,
            vram_mb,
            rdna: known.map(|(_, g, _)| *g),
            amd,
            nvidia,
            compute_cap: None,
            driver: None,
            open_modules: None,
            bar1_mb: None,
        });
    }

    let infos = nvidia_info();
    let open_modules = nvidia_open_modules();
    let bar1_mb = nvidia_bar1();
    let mut used = vec![false; infos.len()];
    for gpu in out.iter_mut().filter(|g| g.nvidia) {
        gpu.open_modules = open_modules;
        gpu.bar1_mb = bar1_mb;
        if let Some(index) = nvidia_match(&infos, &used, &gpu.pci, &gpu.name) {
            used[index] = true;
            let info = &infos[index];
            gpu.vram_mb = Some(info.vram_mb);
            gpu.compute_cap = info.compute_cap;
            gpu.driver = info.driver.clone();
            if gpu.name.is_empty() {
                gpu.name = info.name.clone();
            }
        }
    }
    for (index, info) in infos.iter().enumerate() {
        if used[index] {
            continue;
        }
        out.push(Gpu {
            name: info.name.clone(),
            vendor_id: "0x10de".to_string(),
            device_id: String::new(),
            pci: info.pci.clone().unwrap_or_default(),
            vram_mb: Some(info.vram_mb),
            rdna: None,
            amd: false,
            nvidia: true,
            compute_cap: info.compute_cap,
            driver: info.driver.clone(),
            open_modules,
            bar1_mb,
        });
    }
    out
}

#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct Memory {
    pub total_mb: u64,
    pub avail_mb: u64,
}

/// Elige la tarjeta y el backend según la preferencia (`auto`, `amd`, `nvidia`).
///
/// Solo falla si no hay ninguna GPU AMD o NVIDIA. Lo que el port oficial tiene
/// probado (AMD RDNA2+, NVIDIA RTX de 12 GB con módulos open y ReBAR) decide
/// qué tarjeta se prefiere, pero una tarjeta por debajo sigue siendo válida:
/// [`caveats`] explica el riesgo y el lanzador aplica un perfil de bajo
/// consumo. Así una GTX 1650 de 4 GB puede intentarlo en vez de quedarse en
/// «no compatible».
pub fn choose(gpus: &[Gpu], preference: &str) -> Result<(Backend, Gpu), String> {
    let pref = preference.trim().to_ascii_lowercase();
    let best = |keep: &dyn Fn(&Gpu) -> bool| {
        gpus.iter()
            .filter(|g| keep(g))
            .max_by_key(|g| g.vram_mb.unwrap_or(0))
            .cloned()
    };
    let amd_ok = best(&|g| g.amd && g.rdna.unwrap_or(0) >= 2);
    let nvidia_ok = best(&|g| {
        g.nvidia
            && g.vram_mb.unwrap_or(0) >= 11_000
            && g.open_modules != Some(false)
            && g.bar1_mb.map_or(true, |bar| bar > 256)
    });
    let any_amd = best(&|g| g.amd);
    let any_nvidia = best(&|g| g.nvidia);

    match pref.as_str() {
        "amd" => any_amd
            .map(|g| (Backend::Amd, g))
            .ok_or_else(|| "no se encontró una GPU AMD".to_string()),
        "nvidia" => any_nvidia
            .map(|g| (Backend::Nvidia, g))
            .ok_or_else(|| "no se encontró una GPU NVIDIA".to_string()),
        _ => match (amd_ok, nvidia_ok) {
            (Some(a), Some(n)) => {
                if n.vram_mb.unwrap_or(0) > a.vram_mb.unwrap_or(0) {
                    Ok((Backend::Nvidia, n))
                } else {
                    Ok((Backend::Amd, a))
                }
            }
            (Some(a), None) => Ok((Backend::Amd, a)),
            (None, Some(n)) => Ok((Backend::Nvidia, n)),
            (None, None) => match (any_amd, any_nvidia) {
                (Some(a), Some(n)) => {
                    if n.vram_mb.unwrap_or(0) > a.vram_mb.unwrap_or(0) {
                        Ok((Backend::Nvidia, n))
                    } else {
                        Ok((Backend::Amd, a))
                    }
                }
                (Some(a), None) => Ok((Backend::Amd, a)),
                (None, Some(n)) => Ok((Backend::Nvidia, n)),
                (None, None) => {
                    if gpus.is_empty() {
                        Err("no se encontró ninguna GPU".to_string())
                    } else {
                        Err(
                            "no hay una GPU AMD o NVIDIA; el port no tiene backend para otras tarjetas"
                                .to_string(),
                        )
                    }
                }
            },
        },
    }
}

/// Motivos por los que una tarjeta queda por debajo de lo que el port oficial
/// tiene probado. La lista vacía significa que está dentro de lo probado.
///
/// No son errores: el lanzador deja instalar y jugar igualmente, con un perfil
/// de bajo consumo y estos avisos visibles.
pub fn caveats(kind: Backend, gpu: &Gpu) -> Vec<String> {
    let mut out = Vec::new();
    let vram = gpu.vram_mb.unwrap_or(0);
    match kind {
        Backend::Amd => {
            match gpu.rdna {
                Some(rdna) if rdna >= 2 => {}
                Some(rdna) => out.push(format!(
                    "AMD RDNA{rdna}: el port está probado en RDNA2 o superior"
                )),
                None => out.push(
                    "no se pudo identificar la generación AMD; el port está probado en RDNA2 o superior"
                        .to_string(),
                ),
            }
            if vram > 0 && vram < 7 * 1024 {
                out.push(format!(
                    "AMD con {vram} MiB de VRAM: por debajo de 8 GB se usará un perfil mínimo"
                ));
            }
        }
        Backend::Nvidia => {
            if vram > 0 && vram < 11_000 {
                out.push(format!(
                    "NVIDIA con {vram} MiB de VRAM: el port oficial pide 12 GB y las de 8 GB no llegan al mundo; se intentará con un perfil mínimo"
                ));
            }
            match gpu.open_modules {
                Some(false) => out.push(
                    "módulos NVIDIA propietarios; el port necesita los módulos open (nvidia-open)"
                        .to_string(),
                ),
                None => out.push(
                    "no se pudo leer si los módulos NVIDIA son open; el port necesita nvidia-open"
                        .to_string(),
                ),
                Some(true) => {}
            }
            if gpu.bar1_mb.is_some_and(|bar| bar <= 256) {
                out.push(
                    "Resizable BAR desactivado: activa Above 4G Decoding y Re-Size BAR en la BIOS"
                        .to_string(),
                );
            }
            if gpu.compute_cap.is_some_and(|cap| cap < 8.0) {
                out.push(format!(
                    "NVIDIA compute {}: Turing no está probada en este port",
                    gpu.compute_cap.unwrap_or(0.0)
                ));
            }
        }
    }
    out
}

pub fn memory() -> Memory {
    let mut total_mb = 0;
    let mut avail_mb = 0;
    if let Ok(text) = std::fs::read_to_string("/proc/meminfo") {
        for line in text.lines() {
            if let Some(v) = line.strip_prefix("MemTotal:") {
                total_mb = first_number(v) / 1024;
            } else if let Some(v) = line.strip_prefix("MemAvailable:") {
                avail_mb = first_number(v) / 1024;
            }
        }
    }
    Memory { total_mb, avail_mb }
}

fn first_number(s: &str) -> u64 {
    s.split_whitespace()
        .next()
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

/// GB libres en el sistema de archivos que contiene `path`.
pub fn free_gb(path: &Path) -> Option<u64> {
    let out = Command::new("df").arg("-Pk").arg(path).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().nth(1)?;
    let kb: u64 = line.split_whitespace().nth(3)?.parse().ok()?;
    Some(kb / 1024 / 1024)
}

/// `true` si el dispositivo que contiene `path` es un disco giratorio.
pub fn is_rotational(path: &Path) -> Option<bool> {
    let src = Command::new("findmnt")
        .args(["-no", "SOURCE", "--target"])
        .arg(path)
        .output()
        .ok()?;
    let src = String::from_utf8_lossy(&src.stdout).trim().to_string();
    if src.is_empty() {
        return None;
    }
    let out = Command::new("lsblk")
        .args(["-no", "ROTA"])
        .arg(&src)
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    Some(text.trim().lines().next()? == "1")
}

/// Proton/GE-Proton que encontraría `env.sh`, o `None` si habrá que usar Wine del sistema.
pub fn proton() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    let mut candidates = vec![PathBuf::from(
        "/usr/share/steam/compatibilitytools.d/proton-cachyos-slr",
    )];
    for base in [
        home.join(".local/share/Steam/compatibilitytools.d"),
        PathBuf::from("/usr/share/steam/compatibilitytools.d"),
    ] {
        if let Ok(entries) = std::fs::read_dir(&base) {
            let mut found: Vec<PathBuf> = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name()
                        .map(|n| n.to_string_lossy().starts_with("GE-Proton"))
                        .unwrap_or(false)
                })
                .collect();
            found.sort();
            found.reverse();
            candidates.extend(found);
        }
    }
    for base in ["Proton - Experimental", "Proton 11.0"] {
        candidates.push(home.join(".local/share/Steam/steamapps/common").join(base));
    }
    if let Ok(entries) = std::fs::read_dir(home.join(".local/share/Steam/steamapps/common")) {
        let mut more: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .map(|n| n.to_string_lossy().starts_with("Proton"))
                    .unwrap_or(false)
            })
            .collect();
        more.sort();
        more.reverse();
        candidates.extend(more);
    }
    candidates
        .into_iter()
        .find(|p| p.join("files/bin/wine").is_file())
}

/// Proton/GE-Proton instalado que puede usar el port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proton {
    /// Nombre de la carpeta (`GE-Proton9-20`, `Proton - Experimental`…).
    pub name: String,
    pub path: PathBuf,
}

/// Proton/GE-Proton instalados que puede usar `env.sh`.
///
/// Mira las carpetas estándar de Steam, las bibliotecas de `libraryfolders.vdf`
/// y `STEAM_EXTRA_COMPAT_TOOLS_PATHS`. Solo comprueba que exista
/// `files/bin/wine`; no ejecuta nada.
pub fn protons() -> Vec<Proton> {
    let mut roots = Vec::new();
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        for steam in [
            home.join(".local/share/Steam"),
            home.join(".steam/steam"),
            home.join(".steam/root"),
            home.join(".var/app/com.valvesoftware.Steam/data/Steam"),
            home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
        ] {
            add_steam_roots(&steam, &mut roots);
        }
    }
    add_steam_roots(Path::new("/usr/share/steam"), &mut roots);
    if let Some(extra) = std::env::var_os("STEAM_EXTRA_COMPAT_TOOLS_PATHS") {
        roots.extend(std::env::split_paths(&extra));
    }
    protons_in(&roots)
}

fn add_steam_roots(steam: &Path, roots: &mut Vec<PathBuf>) {
    roots.push(steam.join("compatibilitytools.d"));
    roots.push(steam.join("steamapps/common"));
    let libraries = steam.join("steamapps/libraryfolders.vdf");
    if let Ok(text) = std::fs::read_to_string(libraries) {
        for library in library_paths(&text) {
            let library = PathBuf::from(library);
            roots.push(library.join("compatibilitytools.d"));
            roots.push(library.join("steamapps/common"));
        }
    }
}

fn protons_in(roots: &[PathBuf]) -> Vec<Proton> {
    let mut found = Vec::new();
    for root in roots {
        let Ok(entries) = std::fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !is_proton_dir(&path) {
                continue;
            }
            let Some(name) = path.file_name().map(|n| n.to_string_lossy().to_string()) else {
                continue;
            };
            found.push(Proton { name, path });
        }
    }

    let mut seen = std::collections::HashSet::new();
    found.retain(|proton| {
        let key = std::fs::canonicalize(&proton.path).unwrap_or_else(|_| proton.path.clone());
        seen.insert(key)
    });
    found.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.path.cmp(&b.path))
    });
    found
}

fn is_proton_dir(path: &Path) -> bool {
    path.is_dir()
        && (path.join("files/bin/wine").is_file() || path.join("files/bin/wine64").is_file())
}

/// Rutas de las bibliotecas de Steam declaradas en `libraryfolders.vdf`.
fn library_paths(text: &str) -> Vec<String> {
    let mut paths = Vec::new();
    for line in text.lines() {
        let tokens = quoted_tokens(line);
        if let Some(i) = tokens.iter().position(|token| *token == "path") {
            if let Some(path) = tokens.get(i + 1) {
                if path.starts_with('/') {
                    paths.push((*path).to_string());
                }
            }
        } else if tokens.len() >= 2
            && tokens[0].chars().all(|c| c.is_ascii_digit())
            && tokens[1].starts_with('/')
        {
            // Formato antiguo: `"1" "/ruta/a/SteamLibrary"`.
            paths.push(tokens[1].to_string());
        }
    }
    paths
}

fn quoted_tokens(line: &str) -> Vec<&str> {
    let mut tokens = Vec::new();
    let mut rest = line;
    while let Some(start) = rest.find('"') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('"') else {
            break;
        };
        tokens.push(&after[..end]);
        rest = &after[end + 1..];
    }
    tokens
}

pub fn wine_in_path() -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join("wine"))
        .find(|p| p.is_file())
}

/// Namespaces de usuario sin privilegios (los usan `unshare -rnm` y el juego).
pub fn userns_ok() -> bool {
    if let Some(v) = read_trim(Path::new("/proc/sys/kernel/unprivileged_userns_clone")) {
        return v == "1";
    }
    read_trim(Path::new("/proc/sys/user/max_user_namespaces"))
        .and_then(|v| v.parse::<u64>().ok())
        .map(|n| n > 0)
        .unwrap_or(false)
}

pub fn systemd_user_ok() -> bool {
    Command::new("systemd-run")
        .args(["--user", "--scope", "-q", "true"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn pkexec() -> Option<PathBuf> {
    which("pkexec")
}

pub fn which(cmd: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join(cmd))
        .find(|p| p.is_file() && is_executable(p))
}

fn is_executable(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p)
        .map(|m| m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

// ------------------------------------------------------------------ informe

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum Status {
    Ok,
    Warn,
    Fail,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Check {
    pub name: String,
    pub status: Status,
    pub detail: String,
}

impl Check {
    pub fn new(name: impl Into<String>, status: Status, detail: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            status,
            detail: detail.into(),
        }
    }
}

/// Lista de comprobaciones del entorno, en el orden en que se muestran.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Report {
    pub checks: Vec<Check>,
}

impl Report {
    pub fn has_failures(&self) -> bool {
        self.checks.iter().any(|c| c.status == Status::Fail)
    }

    pub fn push(&mut self, check: Check) {
        self.checks.push(check);
    }

    /// Diagnóstico completo; `game_dir` es opcional (sin dump sólo se revisa el entorno).
    pub fn environment(game_dir: Option<&Path>) -> Self {
        Self::environment_with(game_dir, "auto")
    }

    /// Igual que [`Report::environment`], con el backend preferido.
    pub fn environment_with(game_dir: Option<&Path>, backend: &str) -> Self {
        let mut r = Report::default();

        let d = distro();
        r.push(Check::new(
            "Distro",
            if d.arch { Status::Ok } else { Status::Warn },
            if d.arch {
                format!("{} (Arch: paquetes con pacman)", d.name)
            } else {
                format!(
                    "{} (sin soporte de instalación automática de paquetes)",
                    d.name
                )
            },
        ));

        let gpus = gpus();
        match choose(&gpus, backend) {
            Ok((kind, g)) => {
                let vram = g.vram_mb.map(|m| format!("{:.0} GB", m as f64 / 1024.0));
                let detail = match kind {
                    Backend::Amd => format!(
                        "{}{}",
                        g.name,
                        match (g.rdna, vram) {
                            (Some(n), Some(v)) => format!(" (RDNA{n}, {v} VRAM)"),
                            (Some(n), None) => format!(" (RDNA{n})"),
                            (None, Some(v)) => format!(" ({v} VRAM)"),
                            (None, None) => String::new(),
                        }
                    ),
                    Backend::Nvidia => {
                        let cap = g
                            .compute_cap
                            .map(|c| format!(", compute {c}"))
                            .unwrap_or_default();
                        let drv = g
                            .driver
                            .as_deref()
                            .map(|d| format!(", driver {d}"))
                            .unwrap_or_default();
                        let mods = match g.open_modules {
                            Some(true) => "módulos open",
                            Some(false) => "módulos propietarios",
                            None => "módulos no detectados",
                        };
                        format!(
                            "{} ({}{}{}, {mods})",
                            g.name,
                            vram.as_deref().unwrap_or("VRAM desconocida"),
                            cap,
                            drv
                        )
                    }
                };
                r.push(Check::new(
                    "GPU",
                    if caveats(kind, &g).is_empty() {
                        Status::Ok
                    } else {
                        Status::Warn
                    },
                    detail,
                ));
                let notes = caveats(kind, &g);
                if !notes.is_empty() {
                    r.push(Check::new("Soporte GPU", Status::Warn, notes.join(" · ")));
                }
                r.push(Check::new("Backend", Status::Ok, kind.label().to_string()));
                if kind == Backend::Nvidia {
                    let driver = g.driver.as_deref().unwrap_or("");
                    let status = if driver.is_empty() {
                        Status::Fail
                    } else if driver.starts_with("620.70") {
                        Status::Fail
                    } else if driver.starts_with("615") {
                        Status::Ok
                    } else {
                        Status::Warn
                    };
                    r.push(Check::new(
                        "Driver NVIDIA",
                        status,
                        if driver.is_empty() {
                            "no se pudo leer con nvidia-smi".to_string()
                        } else if driver.starts_with("620.70") {
                            format!("{driver}: usa 615; 620.70 puede colgar el escritorio")
                        } else {
                            format!("{driver} (probado: 615)")
                        },
                    ));
                    r.push(Check::new(
                        "Módulos NVIDIA",
                        match g.open_modules {
                            Some(true) => Status::Ok,
                            Some(false) => Status::Fail,
                            None => Status::Warn,
                        },
                        match g.open_modules {
                            Some(true) => "open".to_string(),
                            Some(false) => {
                                "propietarios; el backend NVIDIA necesita nvidia-open".to_string()
                            }
                            None => "no se pudo leer /proc/driver/nvidia/version".to_string(),
                        },
                    ));
                    let vram_mb = g.vram_mb.unwrap_or(0);
                    let (status, detail) = match g.bar1_mb {
                        Some(bar) if bar <= 256 => (
                            Status::Fail,
                            format!(
                                "ReBAR off (BAR1 {bar} MiB): activa Above 4G Decoding y Re-Size BAR"
                            ),
                        ),
                        Some(bar) if vram_mb > 0 && bar < vram_mb => {
                            (Status::Warn, format!("BAR1 {bar} MiB < VRAM {vram_mb} MiB"))
                        }
                        Some(bar) => (Status::Ok, format!("BAR1 {bar} MiB")),
                        None => (
                            Status::Warn,
                            "no se pudo leer BAR1 (nvidia-smi -q -d MEMORY)".to_string(),
                        ),
                    };
                    r.push(Check::new("ReBAR", status, detail));
                }
            }
            Err(err) => r.push(Check::new("GPU", Status::Fail, err)),
        }

        let mem = memory();
        let gb = mem.total_mb as f64 / 1024.0;
        r.push(Check::new(
            "RAM",
            if mem.total_mb >= 15 * 1024 {
                Status::Ok
            } else {
                Status::Fail
            },
            format!(
                "{gb:.0} GB totales, {:.0} GB disponibles",
                mem.avail_mb as f64 / 1024.0
            ),
        ));

        let proton = proton();
        match (&proton, wine_in_path()) {
            (Some(p), _) => r.push(Check::new(
                "Runtime",
                Status::Ok,
                format!("{}", p.display()),
            )),
            (None, Some(w)) => r.push(Check::new(
                "Runtime",
                Status::Warn,
                format!("wine del sistema en {} (sin Proton)", w.display()),
            )),
            (None, None) => r.push(Check::new(
                "Runtime",
                Status::Fail,
                "no hay Proton ni wine: instala wine o Proton".to_string(),
            )),
        }

        r.push(Check::new(
            "systemd --user",
            if systemd_user_ok() {
                Status::Ok
            } else {
                Status::Warn
            },
            if systemd_user_ok() {
                "disponible (el build y el juego lo usan para limitar memoria)"
            } else {
                "no responde; setup.sh y run.sh lo necesitan"
            },
        ));

        r.push(Check::new(
            "Namespaces de usuario",
            if userns_ok() {
                Status::Ok
            } else {
                Status::Fail
            },
            if userns_ok() {
                "habilitados (unshare -rnm)"
            } else {
                "deshabilitados: el juego no podrá arrancar"
            },
        ));

        r.push(Check::new(
            "polkit",
            if pkexec().is_some() {
                Status::Ok
            } else {
                Status::Warn
            },
            if pkexec().is_some() {
                "pkexec disponible (instalación de paquetes con diálogo gráfico)"
            } else {
                "sin pkexec: habrá que instalar paquetes desde una terminal"
            },
        ));

        if let Some(dir) = game_dir {
            match crate::dump::validate(dir) {
                Ok(dump) => {
                    r.push(Check::new(
                        "Dump",
                        Status::Ok,
                        format!(
                            "{:.0} GB{}",
                            dump.size_bytes as f64 / 1024.0 / 1024.0 / 1024.0,
                            dump.version
                                .as_deref()
                                .map(|v| format!(", versión {v}"))
                                .unwrap_or_default()
                        ),
                    ));
                    if is_rotational(dir) == Some(true) {
                        r.push(Check::new(
                            "Dump en disco",
                            Status::Warn,
                            "el dump está en un disco giratorio: las cargas serán lentas"
                                .to_string(),
                        ));
                    }
                    if let Some(free) = free_gb(dir) {
                        if free < 40 {
                            r.push(Check::new(
                                "Espacio",
                                Status::Warn,
                                format!("{free} GB libres junto al dump"),
                            ));
                        }
                    }
                }
                Err(errors) => r.push(Check::new(
                    "Dump",
                    Status::Fail,
                    format!(
                        "{} no es un dump válido: {}",
                        dir.display(),
                        errors.join(", ")
                    ),
                )),
            }
        }

        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gpu(name: &str, amd: bool, rdna: Option<u8>, nvidia: bool, vram_mb: u64) -> Gpu {
        Gpu {
            name: name.to_string(),
            vendor_id: if amd { "0x1002" } else { "0x10de" }.to_string(),
            device_id: String::new(),
            pci: String::new(),
            vram_mb: Some(vram_mb),
            rdna,
            amd,
            nvidia,
            compute_cap: None,
            driver: None,
            open_modules: None,
            bar1_mb: None,
        }
    }

    #[test]
    fn auto_prefers_amd_rdna2() {
        let gpus = vec![gpu("AMD", true, Some(2), false, 8 * 1024)];
        let (backend, _) = choose(&gpus, "auto").unwrap();
        assert_eq!(backend, Backend::Amd);
    }

    #[test]
    fn auto_picks_nvidia_with_open_modules_and_12_gb() {
        let mut nv = gpu("NVIDIA", false, None, true, 12 * 1024);
        nv.open_modules = Some(true);
        let gpus = vec![nv];
        let (backend, _) = choose(&gpus, "auto").unwrap();
        assert_eq!(backend, Backend::Nvidia);
    }

    #[test]
    fn nvidia_small_or_proprietary_is_allowed_with_caveats() {
        let mut small = gpu("NVIDIA", false, None, true, 4 * 1024);
        small.open_modules = Some(true);
        let (backend, card) = choose(&[small], "nvidia").unwrap();
        assert_eq!(backend, Backend::Nvidia);
        assert_eq!(card.vram_mb, Some(4 * 1024));
        assert!(!caveats(Backend::Nvidia, &card).is_empty());

        let mut closed = gpu("NVIDIA", false, None, true, 12 * 1024);
        closed.open_modules = Some(false);
        let (backend, card) = choose(&[closed], "nvidia").unwrap();
        assert_eq!(backend, Backend::Nvidia);
        assert!(caveats(Backend::Nvidia, &card)
            .iter()
            .any(|c| c.contains("nvidia-open")));
    }

    #[test]
    fn nvidia_without_resizable_bar_is_allowed_with_caveat() {
        let mut nv = gpu("NVIDIA", false, None, true, 12 * 1024);
        nv.open_modules = Some(true);
        nv.bar1_mb = Some(256);
        let (backend, card) = choose(&[nv], "nvidia").unwrap();
        assert_eq!(backend, Backend::Nvidia);
        assert!(caveats(Backend::Nvidia, &card)
            .iter()
            .any(|c| c.contains("Resizable BAR")));
    }

    #[test]
    fn manual_amd_accepts_rdna1_with_caveat() {
        let gpus = vec![gpu("AMD", true, Some(1), false, 8 * 1024)];
        let (backend, card) = choose(&gpus, "amd").unwrap();
        assert_eq!(backend, Backend::Amd);
        assert!(!caveats(Backend::Amd, &card).is_empty());
    }

    #[test]
    fn eight_gb_amd_stays_supported() {
        // Una de 8 GB reporta ~8176 MiB por la VRAM reservada.
        let gpus = vec![gpu("AMD", true, Some(2), false, 8176)];
        let (backend, card) = choose(&gpus, "auto").unwrap();
        assert_eq!(backend, Backend::Amd);
        assert!(caveats(Backend::Amd, &card).is_empty());
    }

    #[test]
    fn no_gpu_at_all_still_fails() {
        assert!(choose(&[], "auto").is_err());
        let intel = Gpu {
            name: "Intel Arc".into(),
            vendor_id: "0x8086".into(),
            device_id: String::new(),
            pci: String::new(),
            vram_mb: Some(8 * 1024),
            rdna: None,
            amd: false,
            nvidia: false,
            compute_cap: None,
            driver: None,
            open_modules: None,
            bar1_mb: None,
        };
        assert!(choose(&[intel], "auto").is_err());
    }

    #[test]
    fn reads_steam_library_paths() {
        let vdf = r#"
"libraryfolders"
{
    "0"
    {
        "path"      "/home/NexusGT/.local/share/Steam"
        "label"     ""
    }
    "1" "/mnt/juegos/SteamLibrary"
}
"#;
        assert_eq!(
            library_paths(vdf),
            vec![
                "/home/NexusGT/.local/share/Steam".to_string(),
                "/mnt/juegos/SteamLibrary".to_string(),
            ]
        );
    }

    #[test]
    fn finds_proton_builds_in_all_roots() {
        let dir = std::env::temp_dir().join(format!("victory-protons-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let tools = dir.join("compatibilitytools.d");
        let common = dir.join("library/steamapps/common");

        for proton in [
            tools.join("GE-Proton9-20"),
            common.join("Proton - Experimental"),
            common.join("Proton 11.0"),
            common.join("No es Proton"),
        ] {
            std::fs::create_dir_all(proton.join("files/bin")).unwrap();
        }
        for proton in [
            tools.join("GE-Proton9-20"),
            common.join("Proton - Experimental"),
            common.join("Proton 11.0"),
        ] {
            std::fs::write(proton.join("files/bin/wine"), "").unwrap();
        }

        let found = protons_in(&[tools, common]);
        let names: Vec<&str> = found.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(
            names,
            vec!["GE-Proton9-20", "Proton - Experimental", "Proton 11.0"]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn auto_prefers_the_bigger_card() {
        let mut nv = gpu("NVIDIA", false, None, true, 12 * 1024);
        nv.open_modules = Some(true);
        let gpus = vec![gpu("iGPU", true, Some(2), false, 512), nv];
        let (backend, _) = choose(&gpus, "auto").unwrap();
        assert_eq!(backend, Backend::Nvidia);
    }
}
