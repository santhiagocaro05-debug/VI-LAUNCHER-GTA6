# VI LAUNCHER 2 — plan por fases

Reconstrucción del lanzador (instalador + lanzador + partidas) para VIctory xmem.

- **Código:** `~/VIctory-xmem/gui` (workspace Rust aparte; `gui/` está en
  `.git/info/exclude` del port para no ensuciar su git)
- **AppImage actual:** `~/AppImages/victory_launcher.appimage` (6,6 MB, parche
  de `AppRun` en `~/AppImages/.victory-appimage/`)
- **Creado:** 2026-12-01
- **Estado:** fases 1–3 completadas; fase 4 (partidas) siguiente

---

## 0. Punto de partida

El código fuente del lanzador anterior se perdió en la limpieza completa del
2026-12-01: la rama local `gui` no se había subido y no hay copia ni snapshot.
Queda:

- el binario dentro del AppImage (comportamiento de referencia);
- el `AppRun` actual (`~/AppImages/.victory-appimage/AppRun`);
- un **snapshot temprano** en el historial de OpenCode (creación del proyecto,
  hasta ~17:54 del 1 dic), sin el rediseño final ni `close_on_play`.

Por eso se reconstruye, no se "retoca".

## 1. Decisiones

| Tema | Decisión |
|---|---|
| Pantallas | 5: **Inicio · Partidas · Mantenimiento · Registro · Ajustes** |
| Acción principal | Un solo botón contextual en Inicio |
| Primera vez | Un clic: deps + build + caché en un trabajo |
| Ajustes | Única fuente de verdad, auto-guardado (sin botón Guardar) |
| Duplicados | Un dueño por control (ver tabla en fase 2) |
| Partida en curso | El `AppRun` la termina y relanza al abrir el AppImage |
| Partidas | Exportar/importar `.zip` con manifiesto y copia automática |
| Idioma | Español como clave, tabla inglesa, fallback a español |

## 2. Fases

### Fase 1 — Base (completada)

- [x] Toolchain Rust operativo (`rustup default 1.98.1`)
- [x] `gui/` fuera del git del port (`.git/info/exclude`)
- [x] Recuperar del historial de OpenCode el núcleo (`launcher-core`) y la UI
      temprana; script en `tools/recover-history.py`
- [x] Completar dependencias que falten (eframe 0.31, rfd, libc, toml)
- [x] `cargo build --release` sin errores y `cargo test` (10 pruebas)
- [x] Repo git propio en `gui/` con el estado inicial commiteado (`d48fb82`)

**Aceptación:** el workspace compila y arranca la ventana con la UI temprana de
4 pestañas (Inicio · Juego · Build · Ajustes). `theme.rs` y `widgets.rs`
recuperados se conservan como base para la fase 2.

### Fase 2 — Interfaz (5 pantallas) — completada

- [x] Tema y componentes (`theme.rs`, `widgets.rs`, iconos Remix embebidos)
- [x] Barra lateral: Inicio · Partidas · Mantenimiento · Registro · Ajustes,
      con modo compacto (sólo iconos) en ventanas estrechas
- [x] **Inicio**: chips de estado + botón contextual (`Elegir carpeta` →
      `Instalar` → `Jugar`) + "Detalles" plegable
- [x] **Partidas**: estado de los guardados (exportar/importar en fase 4)
- [x] **Mantenimiento**: reparar/reinstalar port, deps, FSR 4, actualizar,
      reconstruir caché; log con progreso; resumen en solo lectura
- [x] **Registro**: filtros, copiar, abrir carpeta
- [x] **Ajustes**: Juego · Imagen · Comportamiento · Interfaz, auto-guardado
- [x] Persistir pantalla y tamaño/posición; escala de ventana

**Deduplicación:**

| Control | Antes | Ahora |
|---|---|---|
| Jugar | Inicio + pantalla Jugar | Inicio |
| Frame gen | Jugar + Ajustes | Ajustes |
| Consola/resolución/RT | Instalar + Ajustes | Ajustes |
| Caché | Ajustes + Cachés + Instalar | Mantenimiento (acción) / Ajustes (interruptor) |
| Actualizar | Inicio + Instalar | Mantenimiento (aviso en Inicio) |
| Abrir carpeta | 3 pantallas | icono contextual por pantalla |

**Aceptación:** un solo CTA por pantalla; ningún ajuste en dos sitios; primera
vez en 2 clics y siguientes en 1.

### Fase 3 — Núcleo y paridad — completada (implementación)

- [x] `launcher-core`: detect, dump, config, deps, version, updater, port,
      prepare, report, i18n, settings, runner y jobs
- [x] Instalación en cola: deps → clonar → `setup.sh` → caché
- [x] Caché: `prepare-all.sh` embebido, con progreso
- [x] FSR 4: instalar/reinstalar con `setup.sh fsr4`
- [x] Jugar: `run.sh play` desacoplado, `close_on_play`, log
- [x] Actualizador: comprobar y aplicar (con aviso si el árbol está sucio)
- [x] i18n: etiquetas estáticas de la interfaz (61) traducidas; los mensajes
      dinámicos caen al español (diseño de respaldo)
- [x] Ventana: tamaño/posición y escala persistentes

**Pendiente de probar de extremo a extremo** (instalar desde cero, caché,
jugar, actualizar): el port está en uso por la prueba de Series S; se hará en
la fase 5 sobre una copia.

**Aceptación:** paridad funcional implementada y compilada; pruebas completas
en fase 5.

### Fase 4 — Partidas

- [ ] `saves.rs`: localizar `local/data/*/saves`, listar perfiles, fecha,
      tamaño y ruta
- [ ] Exportar `.zip`: `saves/` + `manifest.json` (juego, versión, commit,
      fecha) + `settings.xml` opcional
- [ ] Importar: validar manifiesto, avisar de versión distinta, **copia
      automática** de las partidas actuales y restaurar
- [ ] Listar copias automáticas y permitir restaurarlas
- [ ] Bloquear importar/restaurar con partida en curso (`um-play-*`)
- [ ] Prueba real con `~/.local/share/Trash/files/victory-saves-backup`

**Aceptación:** ida y vuelta conserva el progreso; toda importación deja copia.

### Fase 5 — AppImage y cierre

- [ ] `packaging/appimage` (AppRun, `.desktop`, icono, `build.sh`)
- [ ] AppImage en `~/Downloads` y `~/AppImages`, con copia del anterior
- [ ] Pruebas: instancia única, partida en curso, importar partidas, jugar
- [ ] Documentar uso y decisiones

## 3. Riesgos

| Riesgo | Mitigación |
|---|---|
| El snapshot recuperado está incompleto | Reimplementar lo que falte tomando el AppImage actual y los scripts del port como referencia |
| Pruebas de instalación/caché largas (~30 min + 9 GB) | Probar primero con el port ya instalado; instalación desde cero al final |
| Pérdida de código otra vez | Repo git propio + commit por fase + copia del AppImage anterior |
| egui/eframe cambian | Versión fijada (egui 0.31) en `Cargo.toml` |

## 4. Registro

| Fecha | Fase | Hecho |
|---|---|---|
| 2026-12-01 | — | AppImage parcheado: instancia única, termina y relanza la partida, limpieza por PID |
| 2026-12-01 | 1 | Toolchain 1.98.1, `gui/` excluido del git del port, plan escrito |
| 2026-12-01 | 1 | Recuperación del historial: 24 ficheros, workspace compilando, 10 tests en verde, commit `d48fb82` |
| 2026-12-01 | 2 | Interfaz de 5 pantallas, tema, iconos, toasts, cola de trabajos y auto-guardado (`e829f00`) |
| 2026-12-01 | 3 | i18n de etiquetas, persistencia de ventana, FSR 4, actualizador y caché; tests en verde |
| 2026-12-01 | 2 | Rejilla de Inicio: columnas iguales (4/2/1), altura fija y textos truncados |
| 2026-12-01 | 5 (avance) | AppImage de prueba con la UI nueva en `~/Downloads/VI-LAUNCHER-x86_64.AppImage` (payload y AppRun verificados) |
