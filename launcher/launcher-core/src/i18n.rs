//! Traducción de la interfaz.
//!
//! La cadena en español **es la clave**: si falta una traducción al inglés se
//! muestra el español, así que nunca aparece una clave cruda en pantalla.
//! Las claves con `{}` se rellenan con [`tr_args`].

use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Es,
    En,
}

static LANG: AtomicU8 = AtomicU8::new(0);

pub fn set(lang: Lang) {
    LANG.store(
        match lang {
            Lang::Es => 0,
            Lang::En => 1,
        },
        Ordering::Relaxed,
    );
}

pub fn lang() -> Lang {
    if LANG.load(Ordering::Relaxed) == 1 {
        Lang::En
    } else {
        Lang::Es
    }
}

pub fn code() -> &'static str {
    match lang() {
        Lang::Es => "es",
        Lang::En => "en",
    }
}

pub fn from_code(code: &str) -> Lang {
    if code.to_ascii_lowercase().starts_with("en") {
        Lang::En
    } else {
        Lang::Es
    }
}

fn table() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| EN.iter().copied().collect())
}

/// Traduce una cadena; sin traducción devuelve la propia clave (español).
pub fn tr(key: &'static str) -> &'static str {
    if lang() == Lang::En {
        table().get(key).copied().unwrap_or(key)
    } else {
        key
    }
}

/// Traduce una plantilla con `{}` y la rellena con `args`.
pub fn tr_args(key: &'static str, args: &[&dyn std::fmt::Display]) -> String {
    let template = tr(key);
    let mut out = String::with_capacity(template.len() + 32);
    let mut parts = template.split("{}");
    if let Some(first) = parts.next() {
        out.push_str(first);
    }
    for (i, part) in parts.enumerate() {
        if let Some(arg) = args.get(i) {
            out.push_str(&arg.to_string());
        }
        out.push_str(part);
    }
    out
}

/// Traducciones al inglés. La clave es el texto español.
const EN: &[(&str, &str)] = &[
    // interfaz Aurora
    ("Acerca de", "About"),
    ("Creador de VI LAUNCHER", "Creator of VI LAUNCHER"),
    ("Créditos", "Credits"),
    ("Discord oficial", "Official Discord"),
    ("Diseño, desarrollo y soporte", "Design, development and support"),
    ("Versión", "Version"),
    ("Web oficial", "Official website"),
    ("Modo historia", "Story mode"),
    ("Tres destinos, una ciudad", "Three destinations, one city"),
    ("Los Santos te espera", "Los Santos is waiting"),
    ("Tu mundo. Tu siguiente movimiento.", "Your world. Your next move."),
    ("Bienvenido a Leonida", "Welcome to Leonida"),
    ("Una nueva historia comienza", "A new story begins"),
    ("Ver sitio oficial", "Visit official site"),
    ("Ir a Inicio", "Go to Home"),
    ("Resumen de partidas", "Save summary"),
    ("Líneas visibles", "Visible lines"),
    ("Errores", "Errors"),
    ("Prueba con otro filtro o limpia la búsqueda.", "Try another filter or clear the search."),
    ("Abrir", "Open"),
    ("Actualización del port", "Port update"),
    ("Actualizar sin parches", "Update without patches"),
    ("Aparecerá aquí después de jugar una vez.", "It will appear here after you play once."),
    ("Aparecerán aquí en cuanto guardes una partida en el juego.", "They will appear here once you save in the game."),
    ("Busca la carpeta de tu copia del juego; se comprueban los cinco archivos que necesita.", "Find the folder of your copy of the game; the five files it needs are checked."),
    ("Buscando cambios en el repositorio oficial…", "Checking the official repository for changes…"),
    ("Buscar en el registro", "Search the log"),
    ("Cambiar", "Change"),
    ("Cambiar carpeta del juego", "Change game folder"),
    ("Carpeta", "Folder"),
    ("Comprobar", "Check"),
    ("Comprueba driver, módulos, ReBAR, Vulkan y memoria para el backend elegido.", "Checks driver, modules, ReBAR, Vulkan and memory for the chosen backend."),
    ("Deja el port al día sin los parches del lanzador. Úsalo solo para desbloquearte hasta que salga un lanzador con el parche revisado.", "Brings the port up to date without the launcher patches. Use it only to get unstuck until a launcher with the fixed patch is out."),
    ("Dependencias, compilación y caché en un solo paso. Tarda unos 30 minutos y ocupa unos 9 GB.", "Dependencies, build and cache in one step. Takes about 30 minutes and about 9 GB."),
    ("Descarga el port si falta y compila el backend de tu GPU, vkd3d y victory.exe.", "Downloads the port if missing and builds your GPU backend, vkd3d and victory.exe."),
    ("Diagnóstico del port", "Port diagnostics"),
    ("Ejecutar", "Run"),
    ("El juego tarda un minuto en abrir su ventana. Si ya había una partida abierta, se reinicia.", "The game takes a minute to open its window. If a game was already running, it restarts."),
    ("Exportar e importar partidas llegará pronto: un .zip con copia automática antes de importar.", "Exporting and importing saves is coming soon: a .zip with an automatic backup before importing."),
    ("Guardado. Se aplica al próximo arranque del juego.", "Saved. Applies the next time the game starts."),
    ("Guardando…", "Saving…"),
    ("Instalado. Escala la imagen y añade generación de fotogramas.", "Installed. Upscales the image and adds frame generation."),
    ("Interrumpido", "Interrupted"),
    ("La instalación se detuvo", "The installation stopped"),
    ("La primera vez tarda 15–20 min y ocupa ~9 GB. Sin caché, el juego compila mientras juegas y da tirones.", "The first time takes 15–20 min and ~9 GB. Without a cache the game compiles while you play and stutters."),
    ("Lo que escribió el juego en la última partida (local/run/last.log)", "What the game wrote during the last session (local/run/last.log)"),
    ("Menú Z-ROX", "Z-ROX menu"),
    ("Menú del juego", "In-game menu"),
    ("Mira si los ports de AMD y NVIDIA tienen commits nuevos; no cambia nada.", "Checks whether the AMD and NVIDIA ports have new commits; changes nothing."),
    ("Ninguna línea coincide con la búsqueda.", "No line matches the search."),
    ("No instalado. Escala la imagen y añade generación de fotogramas; necesita amdxc64.dll de Proton.", "Not installed. Upscales the image and adds frame generation; needs amdxc64.dll from Proton."),
    ("Perfiles", "Profiles"),
    ("Port", "Port"),
    ("Pulsa otra vez para restaurar", "Press again to restore"),
    ("Refrescar", "Refresh"),
    ("Reinstalar", "Reinstall"),
    ("Repos oficiales", "Official repos"),
    ("Restaurar valores", "Restore defaults"),
    ("Se guardan solos y se aplican al próximo arranque del juego", "Saved automatically; applied the next time the game starts"),
    ("Tamaño", "Size"),
    ("Todavía no hay registro", "No log yet"),
    ("Tus guardados del juego, dentro de la carpeta del port", "Your game saves, inside the port folder"),
    ("Ver el registro", "View log"),
    ("actualizar automáticamente", "update automatically"),
    ("buscando…", "checking…"),
    ("no se pudo comprobar", "could not check"),
    ("pipelines/s", "pipelines/s"),
    ("sin instalar", "not installed"),
    ("todas instaladas", "all installed"),
    ("Última tarea", "Last task"),
    ("Último guardado", "Last save"),
    // interfaz nueva (fase 2)
    ("Abrir carpeta", "Open folder"),
    (
        "Cualquier AMD o NVIDIA; Automático prefiere lo probado",
        "Any AMD or NVIDIA; Automatic prefers what is tested",
    ),
    ("Aparecerán aquí en cuanto guardes una partida.", "They will appear here once you save a game."),
    ("Aquí aparecerá lo que haga cada trabajo.", "Each job's output will appear here."),
    ("Buscar:", "Search:"),
    ("Caché de shaders y pipelines", "Shader and pipeline cache"),
    ("Cambiar…", "Change…"),
    ("Carpeta:", "Folder:"),
    ("Comportamiento", "Behavior"),
    ("Comprueba si hay cambios en el repositorio oficial.", "Check for changes in the official repository."),
    ("Copiar", "Copy"),
    ("Detalles", "Details"),
    ("El lanzador se cierra al arrancar el juego; si ya había una partida, la reinicia.", "The launcher closes when the game starts; if a game was already running, it restarts it."),
    ("Elegir carpeta del juego", "Choose game folder"),
    ("Elige la carpeta del juego", "Choose the game folder"),
    ("Exportar e importar", "Export and import"),
    ("FSR 4", "FSR 4"),
    ("Guardados del título, en local/data", "Title saves, in local/data"),
    ("Imagen", "Image"),
    ("Instalar el port", "Install the port"),
    ("Interfaz", "Interface"),
    ("Perfil", "Profile"),
    ("Preparar caché", "Prepare cache"),
    ("Registro del trabajo", "Job log"),
    ("Reparar el port, preparar la caché o actualizar", "Repair the port, prepare the cache or update"),
    ("Se guardan solos; lo que cambies se aplica al próximo arranque", "Saved automatically; changes apply on the next start"),
    ("Se validan los cinco archivos que el título necesita.", "The five files the title needs are checked."),
    ("Todavía no hay partidas", "No saves yet"),
    ("Todo listo para jugar", "Ready to play"),
    ("Todo lo necesario para jugar, en un sitio", "Everything you need to play, in one place"),
    ("Trabajando…", "Working…"),
    ("Ver", "View"),
    ("Ver el progreso", "View progress"),
    ("Ver en Mantenimiento", "Open in Maintenance"),
    ("activada", "enabled"),
    ("cerrar el lanzador al jugar", "close the launcher when playing"),
    ("con errores", "with errors"),
    ("precompilar la caché", "precompile the cache"),
    ("requiere FSR 4", "requires FSR 4"),
    ("sólo errores", "errors only"),
    // estados y comprobaciones
    ("ok", "ok"),
    ("aviso", "warn"),
    ("fallo", "fail"),
    ("Distro", "Distro"),
    ("GPU", "GPU"),
    ("RAM", "RAM"),
    ("Runtime", "Runtime"),
    (
        "Wine/Proton con el que se ejecuta el port; Automático usa el primero que encuentra env.sh",
        "Wine/Proton used to run the port; Automatic uses the first one env.sh finds",
    ),
    ("Automático (recomendado)", "Automatic (recommended)"),
    ("Volver a detectar", "Detect again"),
    (
        "el Proton elegido ya no está instalado; elige otro o Automático",
        "the chosen Proton is no longer installed; pick another one or Automatic",
    ),
    (
        "no se encontró ningún Proton instalado",
        "no installed Proton was found",
    ),
    ("systemd --user", "systemd --user"),
    ("Namespaces de usuario", "User namespaces"),
    ("polkit", "polkit"),
    ("Dump", "Dump"),
    ("Dump en disco", "Dump on disk"),
    ("Espacio", "Free space"),
    ("{} (Arch: paquetes con pacman)", "{} (Arch: packages via pacman)"),
    (
        "{} (sin soporte de instalación automática de paquetes)",
        "{} (no automatic package installation)",
    ),
    (
        "no se encontró una GPU AMD en /sys/class/drm",
        "no AMD GPU found in /sys/class/drm",
    ),
    (
        "RDNA2 o superior es obligatorio; esta GPU no lo cumple",
        "RDNA2 or newer is required; this GPU does not qualify",
    ),
    ("{} GB totales, {} GB disponibles", "{} GB total, {} GB available"),
    ("wine del sistema en {} (sin Proton)", "system wine at {} (no Proton)"),
    (
        "no hay Proton ni wine: instala wine o Proton",
        "no Proton or wine found: install wine or Proton",
    ),
    (
        "disponible (el build y el juego lo usan para limitar memoria)",
        "available (build and game use it to cap memory)",
    ),
    (
        "no responde; setup.sh y run.sh lo necesitan",
        "not responding; setup.sh and run.sh need it",
    ),
    ("habilitados (unshare -rnm)", "enabled (unshare -rnm)"),
    (
        "deshabilitados: el juego no podrá arrancar",
        "disabled: the game will not start",
    ),
    (
        "pkexec disponible (instalación de paquetes con diálogo gráfico)",
        "pkexec available (graphical package install)",
    ),
    (
        "sin pkexec: habrá que instalar paquetes desde una terminal",
        "no pkexec: packages must be installed from a terminal",
    ),
    ("{}, versión {}", "{}, version {}"),
    (
        "el dump está en un disco giratorio: las cargas serán lentas",
        "the dump is on a spinning disk: loading will be slow",
    ),
    ("{} GB libres junto al dump", "{} GB free next to the dump"),
    (
        "{} no es un dump válido: {}",
        "{} is not a valid dump: {}",
    ),
    ("falta {}", "missing {}"),
    ("todas presentes", "all present"),
    ("faltan: {}", "missing: {}"),
    // actualizador
    ("{} no es un repositorio git", "{} is not a git repository"),
    (
        "hay cambios locales en archivos versionados; guárdalos o descártalos antes de actualizar:\n{}",
        "local changes in tracked files; stash or discard them before updating:\n{}",
    ),
    (
        "no hay remoto 'upstream' ni 'origin' configurado",
        "no 'upstream' or 'origin' remote configured",
    ),
    (
        "no pude contactar con GitHub (sin red o sin permisos)",
        "could not reach GitHub (offline or no permission)",
    ),
    ("no encuentro {}", "cannot find {}"),
    (
        "la actualización requiere recompilar: confirma y reintenta",
        "the update requires rebuilding: confirm and retry",
    ),
    (
        "el rebase tuvo conflictos; se ha revertido",
        "rebase had conflicts; reverted",
    ),
    (
        "setup.sh falló; se ha vuelto al commit {} (revisa deps/*.log)",
        "setup.sh failed; rolled back to commit {} (see deps/*.log)",
    ),
    ("no pude ejecutar cargo: {}", "could not run cargo: {}"),
    (
        "la recompilación del lanzador falló; se ha vuelto atrás",
        "launcher rebuild failed; rolled back",
    ),
    ("cargo no dejó el binario esperado", "cargo left no binary"),
    ("no pude copiar el binario: {}", "could not copy the binary: {}"),
    ("no pude apartar el binario: {}", "could not move the binary aside: {}"),
    ("no pude instalar el binario: {}", "could not install the binary: {}"),
    ("recompilar el lanzador", "rebuild the launcher"),
    ("recompilar Mesa/RADV (20-40 min)", "rebuild Mesa/RADV (20-40 min)"),
    ("recompilar el port", "rebuild the port"),
    (
        "conviene rehacer la caché de pipelines (warm)",
        "pipeline cache should be redone (warm)",
    ),
    (
        "sólo actualizar los scripts (rápido)",
        "only update scripts (fast)",
    ),
    (
        "{}: cambia la traducción de shaders/recursos",
        "{}: shader/resource translation changes",
    ),
    ("{}: script, no requiere compilar", "{}: script, no rebuild needed"),
    // interfaz
    ("VIctory xmem", "VIctory xmem"),
    ("instalador y lanzador", "installer and launcher"),
    ("Inicio", "Home"),
    ("Partidas", "Saves"),
    ("Mantenimiento", "Maintenance"),
    ("Registro", "Logs"),
    ("Juego", "Game"),
    ("Build", "Build"),
    ("Logs", "Logs"),
    ("Ajustes", "Settings"),
    ("Diagnóstico", "Diagnostics"),
    ("Actualizaciones", "Updates"),
    ("Buscar", "Check"),
    ("sin comprobar", "not checked"),
    ("al día", "up to date"),
    ("ver cambios", "show changes"),
    ("Actualizar", "Update"),
    ("Recomprobar", "Re-check"),
    ("Instalar", "Install"),
    ("Descargar e instalar", "Download and install"),
    ("Repositorio: {}", "Repository: {}"),
    ("Instalar / reparar", "Install / repair"),
    ("Shaders", "Shaders"),
    ("Cancelar", "Cancel"),
    ("Ver log", "View log"),
    ("Faltan: {}", "Missing: {}"),
    ("o a mano:", "or by hand:"),
    ("Instalar dependencias", "Install dependencies"),
    ("Carpeta del juego", "Game folder"),
    ("Dump:", "Dump:"),
    ("sin elegir", "not selected"),
    ("Elegir…", "Choose…"),
    ("dump válido · {} GB", "valid dump · {} GB"),
    ("no es un dump válido", "not a valid dump"),
    ("sin dump seleccionado", "no dump selected"),
    ("versión {}", "version {}"),
    ("Guardar en run.conf", "Save to run.conf"),
    ("Guardar run.conf", "Save run.conf"),
    ("sin trabajos todavía", "no jobs yet"),
    ("en curso", "running"),
    ("terminado", "done"),
    ("terminó con errores", "finished with errors"),
    ("fase: {}", "phase: {}"),
    ("Perfil de consola", "Console profile"),
    ("Series X", "Series X"),
    ("Series S", "Series S"),
    ("Resolución de render", "Render resolution"),
    ("Ray tracing", "Ray tracing"),
    ("activado", "enabled"),
    ("Importar…", "Import…"),
    ("Escala de la interfaz", "UI scale"),
    ("automática", "automatic"),
    ("Cinemáticas", "Cutscenes"),
    ("saltar las que se ven una vez", "skip the ones shown once"),
    ("Sonido", "Sound"),
    ("silenciar", "mute"),
    ("Ventana", "Window"),
    ("pantalla completa sin bordes", "borderless fullscreen"),
    ("Jugar", "Play"),
    ("Instalar FSR 4", "Install FSR 4"),
    ("Exportar diagnóstico", "Export diagnostics"),
    ("Log", "Log"),
    ("Recargar", "Reload"),
    ("filtrar:", "filter:"),
    ("sin coincidencias", "no matches"),
    ("Build en curso", "Build running"),
    (
        "Hay un trabajo en marcha. ¿Cerrar de todos modos?",
        "A job is running. Close anyway?",
    ),
    ("Seguir esperando", "Keep waiting"),
    ("Cerrar y cancelar", "Close and cancel"),
    // mensajes de estado
    ("elige primero la carpeta del juego", "choose the game folder first"),
    (
        "juego lanzado; tarda ~1 min en abrir la ventana (F3 muestra el overlay)",
        "game launched; the window takes ~1 min (F3 shows the overlay)",
    ),
    ("no pude lanzar el juego: {}", "could not launch the game: {}"),
    (
        "todavía no está compilado: pulsa Instalar",
        "not built yet: press Install",
    ),
    ("no pude escribir run.conf: {}", "could not write run.conf: {}"),
    ("hay un trabajo en curso", "a job is already running"),
    ("no pude lanzar setup.sh: {}", "could not run setup.sh: {}"),
    ("configuración guardada en {}", "settings saved to {}"),
    ("no pude guardar: {}", "could not save: {}"),
    ("guardado en {}", "saved to {}"),
    (
        "actualizado; reinicia el lanzador para usar la versión nueva",
        "updated; restart the launcher to use the new version",
    ),
    (
        "la actualización no terminó bien: revisa el log",
        "the update did not finish correctly: check the log",
    ),
    (
        "el dump cambió de {} a {}: puede que el port necesite actualizarse",
        "the dump changed from {} to {}: the port may need an update",
    ),
    ("informe en {}", "report at {}"),
    ("no pude escribir el informe: {}", "could not write the report: {}"),
    (
        "instalando FSR 4 (necesita amdxc64.dll de Proton)",
        "installing FSR 4 (needs amdxc64.dll from Proton)",
    ),
    (
        "no pude instalar paquetes: {}",
        "could not install packages: {}",
    ),
    ("paquetes del sistema", "system packages"),
    ("compilando el port", "building the port"),
    ("actualizando desde GitHub", "updating from GitHub"),
    ("shaders", "shaders"),
    // informe
    ("VIctory xmem — informe de diagnóstico", "VIctory xmem — diagnostics report"),
    ("Fecha: {}", "Date: {}"),
    ("Port:  {}", "Port:  {}"),
    ("Comprobaciones", "Checks"),
    ("Versiones", "Versions"),
    ("Dependencias", "Dependencies"),
    (
        "Últimas líneas de {}",
        "Last lines of {}",
    ),
    ("(sin log)", "(no log)"),
    // instalación desde cero
    (
        "instalación desde cero: borrando {}",
        "fresh install: removing {}",
    ),
    ("no voy a borrar {}", "refusing to remove {}"),
    ("no pude borrar {}: {}", "could not remove {}: {}"),
    // progreso de pipelines
    ("Preparando pipelines", "Preparing pipelines"),
    (
        "El juego cerró para preparar los pipelines de la primera partida.",
        "The game closed to prepare the first run's pipelines.",
    ),
    (
        "Esperando el primer avance del compilador…",
        "Waiting for the compiler's first progress…",
    ),
    (
        "La preparación se interrumpió. Se reanudará en el próximo arranque.",
        "Preparation was interrupted. It will resume on the next start.",
    ),
    ("Listo. Abriendo el juego…", "Ready. Opening the game…"),
    (
        "Puedes cerrar esta ventana; la preparación sigue en segundo plano.",
        "You can close this window; preparation continues in the background.",
    ),
    ("tiempo", "time"),
    ("Quedan ~{}", "About {} left"),
    (
        "{} de {} pipelines preparados",
        "{} of {} pipelines prepared",
    ),
    ("mostrar la ventana", "show the window"),
    (
        "si el juego cierra para preparar pipelines, se abrirá una ventana con el progreso",
        "if the game closes to prepare pipelines, a progress window will open",
    ),
    // interfaz Aurora (textos que faltaban)
    ("Abrir Mantenimiento", "Open Maintenance"),
    ("Ajustes de imagen", "Image settings"),
    ("Copiar registro", "Copy log"),
    ("Detalles técnicos", "Technical details"),
    ("Instalando el port", "Installing the port"),
    ("Reintentar", "Retry"),
    ("Tiempo:", "Time:"),
    ("Tu equipo", "Your PC"),
];
