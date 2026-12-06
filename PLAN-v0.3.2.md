# Plan v0.3.2

Arreglar la actualización que falla porque el parche de Series S toca `run.sh`,
un archivo que el oficial AMD reescribió en `842767a`.

## Contexto

- `32b136e` → `842767a` en `lobomfz/VIctory-xmem`.
- El hunk de `run.rs` sigue aplicando; el de `run.sh:76` no, porque upstream
  insertó los bloques de presets y benchmark justo en ese punto.
- En `842767a` upstream ya desactiva `VICTORY_FSR_4K` para Series S en
  `run.rs` (líneas 79-87). La parte de `run.sh` del parche es redundante.
- Sigue haciendo falta el `VICTORY_UPSCALER=6` para Series S: se queda en
  `run.rs`.

## Fases

### 0. Restaurar el repo

- [x] Clonar `NexusGT/Victory-xmem-tux` en `~/Victory-xmem-tux`
      (`main` = `0c6f0f2`, v0.3.1).

### 1. Parche AMD

- [x] Dejar `launcher/patches/amd/series-s.patch` con un solo hunk:
      `apps/victory/src/run.rs`.
- [x] Quitar el hunk de `run.sh` (ya lo cubre upstream + `run.rs`).
- [x] Tratar `VICTORY_UPSCALER` vacío como no definido, no solo ausente.
- [x] Verificar `git apply --check` contra el `main` actual del oficial AMD.
- [x] Verificar que el parche NVIDIA sigue aplicando contra su `main`
      (`10419cb`).

### 2. Endurecer `patches.rs`

- [x] Si el `git apply --check` normal falla, intentar `git apply -3`
      (merge a tres bandas) antes de rendirse.
- [x] Mantener la idempotencia (`--reverse --check`).
- [x] Mensaje de error que diga que hace falta actualizar el launcher.
- [x] Test de integración: aplicar, reaplicar y aplicar con contexto movido.

### 3. Red de seguridad en la UI

- [x] Si la actualización falla por un parche, ofrecer
      “Actualizar sin parches” con aviso claro.
- [x] No ofrecerlo si la actualización falla por otro motivo.

### 4. CI de deriva

- [x] `.github/workflows/patch-check.yml`: diario + manual + al tocar
      `launcher/patches/**`.
- [x] Clona AMD y NVIDIA y hace `git apply --check` de cada parche.
- [x] Falla si un parche deja de aplicar, antes de que lo vea un usuario.

### 5. Pruebas

- [x] `cargo test` de `launcher-core` y del launcher.
- [x] Simular la actualización real `32b136e` → `842767a` en una copia.
- [x] Comprobar que el parche queda en `run.rs` y que `run.sh` queda limpio.
- [x] `--check` del AppImage nuevo.

### 6. Publicación

- [x] Recompilar el AppImage.
- [x] `RELEASE_NOTES.md` de v0.3.2.
- [x] Release v0.3.2 con `SHA256SUMS`.

### 7. Upstream

- [x] PR del fix de Series S (AMD): <https://github.com/lobomfz/VIctory-xmem/pull/291>
- [x] PR del fix de Series S (NVIDIA): <https://github.com/CrumbleCode/VIctory-xmem-Nvidia/pull/5>
- [x] PR del bit de ejecución de `doctor.sh` (NVIDIA): <https://github.com/CrumbleCode/VIctory-xmem-Nvidia/pull/6>
- [ ] Cuando se acepten, borrar los parches y subir versión.

## Criterio de hecho

- Instalar/actualizar el port AMD desde `32b136e` a `842767a` sin rollback.
- `run.sh` sin cambios locales; `run.rs` con el fix de Series S.
- `cargo test` verde y AppImage v0.3.2 con checksum verificado.
