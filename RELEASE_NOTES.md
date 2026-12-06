# v0.9.0

Ya puedes elegir con qué Proton/GE-Proton arranca el port desde **Ajustes**,
sin editar `run.conf` ni recordar rutas.

## Lo nuevo

- **Sección Proton en Ajustes**, después de GPU, con una lista de los
  Proton/GE-Proton instalados en el equipo.
- **Automático (recomendado)** mantiene el comportamiento anterior: `env.sh`
  elige el primero que encuentra. La pantalla muestra cuál sería.
- Al elegir un Proton concreto, el lanzador escribe `PROTON=/ruta` en
  `run.conf`; al volver a Automático, quita la clave.
- Botón **Volver a detectar** para refrescar la lista si instalas o quitas un
  Proton con Steam abierto.
- La detección mira `compatibilitytools.d`, `steamapps/common`, las bibliotecas
  de `libraryfolders.vdf`, Steam Flatpak y `STEAM_EXTRA_COMPAT_TOOLS_PATHS`.
- Se conserva un `PROTON` escrito a mano en `run.conf` antes de esta versión.
  Si el Proton elegido desaparece, Ajustes avisa en vez de fallar al arrancar.

## Qué no cambia

- El valor por defecto sigue siendo **Automático**; no hace falta elegir nada.
- La instalación, las dependencias, la compilación, la caché, las
  actualizaciones y los parches siguen usando el mismo código.
- No hay dependencias nuevas. Se mantienen los backends AMD/NVIDIA, Z-ROX y la
  ventana de progreso de pipelines.

## Verificación

- `cargo test`: 59 pruebas correctas (45 de `launcher-core`, 4 de parches, 1 de
  actualizador y 9 del lanzador).
- `cargo build --release` sin avisos nuevos; AppImage generado y abierto con
  `--version`.
- Captura real de Ajustes con `GE-Proton11-16-x86_64` instalado: aparece en la
  lista y Automático muestra la ruta que usaría `env.sh`.
- La escritura y limpieza de `PROTON` en `run.conf` está cubierta por pruebas.
  Falta probar partidas completas con varios Proton distintos.

```sh
sha256sum -c SHA256SUMS
```
