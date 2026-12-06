# Plan v0.3.0 — GUI-only

Objetivo: `Victory-xmem-tux` deja de ser un fork del port. Es solo el launcher
más una capa de parches. Los ports vienen de los repos oficiales:

- AMD: <https://github.com/lobomfz/VIctory-xmem>
- NVIDIA: <https://github.com/CrumbleCode/VIctory-xmem-Nvidia>

## Fase 0 — Repositorio GUI-only

- [x] Sacar del repo el código del port (`apps/`, `crates/`, `env.sh`,
      `run.sh`, `setup.sh`, `nvidia/`, etc.).
- [x] Dejar `launcher/`, `patches/`, `build-appimage.sh` y documentación.
- [x] Mantener las releases v0.2.x como legacy.

## Fase 1 — Backend oficial

- [x] URL oficial por backend.
- [x] Carpeta por backend: `~/VIctory-xmem` (AMD) y
      `~/VIctory-xmem-nvidia` (NVIDIA).
- [x] `settings.dir` y `settings.dir_nvidia`.
- [x] El selector Auto/AMD/NVIDIA cambia carpeta y recarga estado.

## Fase 2 — Parches del port

- [x] `launcher/patches/amd/series-s.patch`.
- [x] `launcher/patches/nvidia/series-s.patch`.
- [x] `launcher/patches/nvidia/doctor-exec.patch`.
- [x] Aplicación idempotente con `git apply` y detección de ya aplicado.
- [x] Si un parche falla: rollback al commit anterior y aviso.

## Fase 3 — Instalación oficial

- [x] Clonar el repo oficial del backend elegido.
- [x] Aplicar parches antes de compilar.
- [x] Pasar `ACCEPT_MS_LICENSE=1` y `VICTORY_GPU`.
- [x] Instalación desde cero solo de la carpeta del backend.

## Fase 4 — Actualización automática

- [x] `updater::check` contra `origin/main` del repo oficial.
- [x] `updater::apply`: fetch, reset, parches, plan de build/warm.
- [x] Sin `git rebase` de un fork; sin rechazar el árbol por parches.
- [x] Auto-update al arrancar (opción en Ajustes).
- [x] No actualizar con una partida en marcha.

## Fase 5 — UI

- [x] Ajustes: actualizar automáticamente, carpetas por backend.
- [x] Mantenimiento: estado del repo oficial, parches y última actualización.
- [x] Repos oficiales: comprobar AMD y NVIDIA desde el launcher.

## Fase 6 — Pruebas

- [x] Instalar AMD oficial en una carpeta limpia y aplicar el parche.
- [x] Verificar `git apply --check` del parche NVIDIA.
- [x] Probar actualización y rollback.
- [x] Compilar el AppImage y hacer smoke test.

## Fase 7 — Publicación

- [x] README GUI-only.
- [x] `RELEASE_NOTES.md` v0.3.0.
- [ ] Release v0.3.0 con AppImage y `SHA256SUMS`.
- [ ] PRs upstream del fix de Series S y del permiso de `doctor.sh`.
