#!/bin/bash
# Precompila la caché del port: shaders y/o TODOS los pipelines conocidos.
#
#   prepare-all.sh shaders   # traduce los shaders del dump (run.sh shaders)
#   prepare-all.sh warm      # victory warm sin --used: todos los pipelines
#   prepare-all.sh all       # las dos cosas
#
# Vive en el fork (gui/tools) y no modifica nada de upstream: reutiliza env.sh
# y tools/play-wine.sh, y replica el entorno que arma run.sh. Si upstream
# cambia ese entorno, hay que actualizar el bloque marcado más abajo.
set -euo pipefail

mode=${1:-all}
case $mode in
  shaders | warm | all) ;;
  *)
    echo "usage: prepare-all.sh [shaders|warm|all]"
    exit 1
    ;;
esac

root=${VICTORY_ROOT:-$(cd "$(dirname "$(readlink -f "$0")")/../.." && pwd)}
# shellcheck source=/dev/null
source "$root/env.sh"

if [ ! -d "${GAME:-}" ]; then
  echo "no game: escribe GAME=/ruta/al/dump en $root/run.conf"
  exit 1
fi

exe=${EXE:-}
if [ -z "$exe" ]; then
  if [ -f "$root/target/x86_64-pc-windows-msvc/release/victory.exe" ]; then
    exe=$root/target/x86_64-pc-windows-msvc/release/victory.exe
  else
    exe=$root/target/x86_64-pc-windows-msvc/diag/victory.exe
  fi
fi
if [ ! -f "$exe" ]; then
  echo "no victory.exe en $exe: ejecuta $root/setup.sh"
  exit 1
fi

# --- entorno equivalente a run.sh (mantener en sintonía con upstream) ---
for k in $(env | grep -o '^VICTORY_[A-Z0-9_]*' || true); do unset "$k"; done
export VICTORY_BVH_BUILDER=1 VICTORY_BVH_IN_PLACE=1
mkdir -p "$state/cache" "$state/data" "$state/run" "$state/mesa-cache" "$state/vkd3d-cache"
export WINEDLLOVERRIDES='mmdevapi=b;d3d12,d3d12core,dxgi=n;d3dcompiler_47=n,b;winemenubuilder.exe=d'
export VICTORY_GAME_DIR=$(win "$GAME") VICTORY_CACHE_DIR=$(win "$state/cache") VICTORY_DATA_DIR=$(win "$state/data")
export VICTORY_DXC=$(win "$root/deps/dxc") VICTORY_DXIL=$(win "$root/deps/dxc/dxil.dll")
if [ -f "$root/deps/fsr4/amd_fidelityfx_upscaler_dx12.dll" ]; then
  export VICTORY_FIDELITYFX_DIR=$(win "$root/deps/fsr4") FSR4_UPGRADE=1
fi
export DISABLE_LSFGVK=1
unset MLFG_UPGRADE FSR_FG_WATERMARK || true
export RADV_PERFTEST="${RADV_PERFTEST:+$RADV_PERFTEST,}nosam"
if [ -f "$root/run.conf" ]; then
  set -a
  # shellcheck source=/dev/null
  source "$root/run.conf"
  set +a
fi
# ---------------------------------------------------------------------------

log=$state/run/prepare-$(date +%Y%m%d-%H%M%S).log
ln -sfn "$log" "$state/run/last.log"
exec > >(tee -a "$log") 2>&1

avail=$(awk '/MemAvailable/{print int($2/1024)}' /proc/meminfo)
cap=$((avail - ${KEEP_FREE:-8192}))
(( cap < 2048 )) && cap=2048

echo "Runtime: ${PROTON_DIR:-$WINE_BIN} | Binary: $exe | modo: $mode"

step() {
  local name=$1
  shift
  echo "==> $name"
  systemd-run --user --scope --collect -q --unit "um-prep-$name-$$" \
    -p "MemoryMax=${cap}M" -p MemorySwapMax=2G -- \
    unshare -rnm --propagation private "$root/tools/play-wine.sh" "$exe" "$@"
}

if [ "$mode" = shaders ] || [ "$mode" = all ]; then
  step shaders shaders "$(win "$GAME/shaders.rpf")"
fi

if [ "$mode" = warm ] || [ "$mode" = all ]; then
  step warm warm
fi

echo "==> preparación terminada ($mode)"
