#!/bin/sh
# Comprueba los repos oficiales de AMD y NVIDIA contra el port instalado.
#
# Esto no cambia el port: solo dice cuántos commits nuevos hay en cada oficial
# y cuántos commits propios lleva la copia instalada.
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)

ensure_remote() {
  remote=$1
  url=$2
  if ! git -C "$root" remote get-url "$remote" >/dev/null 2>&1; then
    git -C "$root" remote add "$remote" "$url"
  fi
}

ensure_remote nvidia https://github.com/CrumbleCode/VIctory-xmem-Nvidia
ensure_remote amd https://github.com/lobomfz/VIctory-xmem

origin=$(git -C "$root" remote get-url origin 2>/dev/null || echo "sin origin")
head=$(git -C "$root" rev-parse --short HEAD 2>/dev/null || echo "?")
echo "Port instalado: $head"
echo "Origen: $origin"
echo

for spec in "nvidia|NVIDIA oficial (CrumbleCode)" "amd|AMD oficial (lobomfz)"; do
  remote=${spec%%|*}
  label=${spec#*|}
  if ! git -C "$root" fetch -q "$remote" 2>/dev/null; then
    echo "$label: no se pudo consultar (sin red o sin permisos)"
    continue
  fi
  if ! git -C "$root" rev-parse --verify -q "$remote/main" >/dev/null; then
    echo "$label: no tiene rama main"
    continue
  fi
  behind=$(git -C "$root" rev-list --count "HEAD..$remote/main" 2>/dev/null || echo "?")
  ahead=$(git -C "$root" rev-list --count "$remote/main..HEAD" 2>/dev/null || echo "?")
  echo "$label: $behind commits nuevos, $ahead propios"
  if [ "$behind" != "0" ] && [ "$behind" != "?" ]; then
    git -C "$root" log --oneline -n 5 "HEAD..$remote/main" 2>/dev/null | sed 's/^/  /' || true
  fi
  echo
done
