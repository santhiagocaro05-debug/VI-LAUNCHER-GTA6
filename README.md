# Victory-xmem-tux

Launcher gráfico para Linux de los ports oficiales de VIctory-xmem.

Este repositorio **no contiene el port**. Solo contiene:

- `launcher/` — interfaz, detección de GPU, instalación y actualización.
- `launcher/patches/` — parches propios que se aplican encima del oficial.
- `build-appimage.sh` — empaquetado del AppImage.

## Ports oficiales

- AMD RDNA2+: [lobomfz/VIctory-xmem](https://github.com/lobomfz/VIctory-xmem)
- NVIDIA RTX: [CrumbleCode/VIctory-xmem-Nvidia](https://github.com/CrumbleCode/VIctory-xmem-Nvidia)

El launcher detecta la GPU y elige el backend. Las carpetas son independientes:

```
~/VIctory-xmem          # AMD
~/VIctory-xmem-nvidia   # NVIDIA
```

Las actualizaciones vienen del `origin/main` del repo oficial correspondiente.
El launcher descarga, reaplica sus parches y decide si basta con los scripts,
si conviene rehacer la caché de pipelines o si hay que recompilar.

## Parches

Solo se mantiene lo que todavía no está upstream:

- **AMD**: dos parches:
  - `menu-key-and-save.patch`: tecla configurable para el menú del juego
    (`VICTORY_MENU_KEY`) y guardado al cerrarlo.
  - `menu-key-modifiers.patch`: una tecla simple no se dispara con
    `Ctrl/Shift/Alt`, para no pisar atajos como `Ctrl+K`.

Los cambios anteriores de Series S (AMD y NVIDIA) ya están en los `main`
oficiales.

Si un parche deja de aplicar porque el oficial cambió, la actualización se
revierte al commit anterior y se avisa. La idea es enviar estos cambios como
PR y quitarlos del launcher cuando estén aceptados.

## Uso

El AppImage se publica en **Releases**.

```sh
chmod +x VI-LAUNCHER-x86_64.AppImage
./VI-LAUNCHER-x86_64.AppImage
```

En Ajustes se elige el backend (`Automático`, `AMD` o `NVIDIA`) y si se
actualiza el port automáticamente.

### Progreso de pipelines

Después de la primera partida, el port puede cerrar el juego para preparar los
pipelines que ha aprendido. Si la opción **Progreso de pipelines** está activa
(Ajustes → Comportamiento, por defecto), se abre una ventana aparte con:

- barra de progreso y porcentaje;
- pipelines hechos / totales;
- ritmo y tiempo restante estimado.

La ventana la abre un vigilante independiente, así que sigue funcionando aunque
el lanzador se haya cerrado al jugar. Cerrar la ventana no detiene la
preparación; solo deja de mostrarla.

### Menú del juego

En **Ajustes → Menú del juego** (port AMD) se elige la tecla que abre el menú de
ajustes dentro del juego: cualquier letra, número, `F1`–`F24`, `Espacio`, `Tab`,
`Inicio`, `Fin`, `RePág`, `AvPág` o signos. Hay un botón **Grabar** para capturar
la tecla pulsándola.

Las teclas del propio menú (flechas, `Enter`, `Esc`, `Supr`, `F3` y `F10`) no se
pueden usar.

La tecla se guarda en `VICTORY_MENU_KEY` y se aplica al próximo arranque. Al
cerrar el menú con esa tecla o `Esc`, los cambios se guardan solos; ya no hace
falta `F10` para guardar. `F10` sigue guardando y reiniciando para aplicarlos.

Una tecla simple no se dispara con `Ctrl`, `Shift` o `Alt` pulsados: `K` abre
los ajustes gráficos y `Ctrl+K` queda libre para otro mod, por ejemplo Z-ROX.

Requiere el parche del port y recompilar `victory.exe`; el lanzador lo aplica al
instalar o actualizar. El port NVIDIA todavía no tiene este menú.

### Menú Z-ROX

> **Aviso AMD**: en este port, Z-ROX abre el menú pero puede cerrar el juego
> con un fallo de GPU `0x887A0005`. Por eso está **desactivado por defecto**.
> Actívalo solo cuando el mod se actualice para el port AMD.

El lanzador puede inyectar el menú mod externo **Z-ROX** en el juego:

- **Ajustes → Menú Z-ROX → Activar menú**.
- **Tecla del menú**: `F4` por defecto. Se puede escribir o pulsar **Grabar** y
  capturar una tecla o combinación (`K`, `Ctrl+K`, `Shift+F5`…).
- **Z-ROX.exe**: importa el `.exe` o el zip del mod. El lanzador no incluye ni
  redistribuye Z-ROX; usa tu propia copia.
- **Inyectar ahora**: vuelve a inyectar Z-ROX en el juego que ya está abierto,
  sin reiniciar la partida. Útil después de un reinicio del juego o al cambiar
  la tecla.

La inyección es solo en memoria: si el juego se reinicia, Z-ROX desaparece y hay
que pulsar **Inyectar ahora** otra vez.

El mod se ejecuta con el mismo Wine/Proton y el mismo prefijo que el port. La
configuración se escribe en `zrox.toml` en la carpeta del juego (junto a
`game_scarlett_master.exe`) y se aplica al
próximo arranque. Si el juego ya está abierto, Z-ROX espera a que aparezca.

### GPU no probadas

El lanzador acepta cualquier GPU AMD o NVIDIA, no solo las que el port oficial
tiene probadas. Si la tarjeta está por debajo (AMD anterior a RDNA2, NVIDIA sin
12 GB, sin módulos open o sin Resizable BAR), la instalación sigue adelante con
un aviso visible y un perfil de bajo consumo:

- NVIDIA de menos de 6 GB: Series S, 1280×720, sin ray tracing, pool de
  texturas de 512 MB y presupuesto de VRAM con holgura para el escritorio.
- NVIDIA de 6 a 11 GB: Series X, 1920×1080, sin ray tracing.
- AMD de menos de 8 GB: Series X, 1280×720, sin ray tracing y pool reducido.

El port oficial avisa de que las tarjetas de 8 GB no llegan al mundo y pide
12 GB; con 4 GB es probable que tampoco. El lanzador ya no lo impide, pero no
puede garantizar que el juego funcione por debajo de esos mínimos. Las GPU
Intel no tienen backend en el port.

## Compilar

```sh
cargo build --release --manifest-path launcher/Cargo.toml
./build-appimage.sh
```

## Créditos

Basado en [VIctory-xmem](https://github.com/lobomfz/VIctory-xmem) y en la línea
NVIDIA [VIctory-xmem-Nvidia](https://github.com/CrumbleCode/VIctory-xmem-Nvidia).

Tipografía [Geist](https://github.com/vercel/geist-font) (SIL Open Font License,
ver `launcher/victory-launcher/assets/fonts/GEIST-OFL.txt`) e iconos
[Remix Icon](https://remixicon.com).

GPL-3.0. Consulta [LICENSE](LICENSE).
