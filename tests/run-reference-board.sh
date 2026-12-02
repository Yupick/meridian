#!/usr/bin/env bash
# tests/run-reference-board.sh — QA del perfil de placa de referencia x86-64 (T7.2).
#
# Construye la imagen, arranca QEMU/OVMF con la máquina q35 y verifica por COM1:
#   - vendor/family/model de CPU detectados por CPUID;
#   - extensiones mínimas SSE2/APIC/TSC/NX/LM;
#   - resolución GOP y memoria usable;
#   - marcador final `T7.2: reference board profile PASS`.
#
# Uso: tests/run-reference-board.sh [--timeout SEGUNDOS] [--no-build]

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD_DIR="${MERIDIAN_BUILD_DIR:-$ROOT/build}"
SERIAL_LOG="$BUILD_DIR/serial.log"
RUN_LOG="$BUILD_DIR/reference-board-run.log"
TIMEOUT=60
DO_BUILD=1

log()  { printf '[reference-board] %s\n' "$*"; }
fail() { printf '[reference-board] ERROR: %s\n' "$*" >&2; exit 1; }

while [[ $# -gt 0 ]]; do
    case "$1" in
        --timeout)
            [[ $# -ge 2 ]] || fail "--timeout requiere un valor"
            TIMEOUT="$2"
            shift 2
            ;;
        --no-build)
            DO_BUILD=0
            shift
            ;;
        -h|--help)
            sed -n '2,12p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
            exit 0
            ;;
        *)
            fail "opción desconocida: $1"
            ;;
    esac
done

mkdir -p "$BUILD_DIR"
if (( DO_BUILD )); then
    log "construyendo imagen"
    "$ROOT/tools/build.sh" >"$BUILD_DIR/reference-board-build.log" 2>&1 ||
        { cat "$BUILD_DIR/reference-board-build.log" >&2; fail "falló tools/build.sh"; }
fi

log "arrancando QEMU q35/OVMF (timeout ${TIMEOUT}s)"
"$ROOT/tools/run.sh" --no-screenshot --timeout "$TIMEOUT" 2>&1 | tee "$RUN_LOG"
[[ -s "$SERIAL_LOG" ]] || fail "no hay salida COM1 en $SERIAL_LOG"

MARKERS=(
    "T7.2: CPU vendor="
    "T7.2: CPU features SSE2=1 APIC=1 TSC=1 NX=1 LM=1"
    "T7.2: platform x86_64 UEFI GOP="
    "T7.2: reference board profile PASS"
)

log "verificando ${#MARKERS[@]} marcadores T7.2 en COM1"
missing=0
for marker in "${MARKERS[@]}"; do
    if grep -Fq -- "$marker" "$SERIAL_LOG"; then
        printf '  [OK] %s\n' "$marker"
    else
        printf '  [FALTA] %s\n' "$marker" >&2
        missing=$((missing + 1))
    fi
done
(( missing == 0 )) || fail "faltan $missing marcadores T7.2 en $SERIAL_LOG"

if grep -Eq 'T7\.2: .*FAIL' "$SERIAL_LOG"; then
    fail "el kernel reportó un fallo T7.2 (ver $SERIAL_LOG)"
fi

log "PASS: perfil de placa de referencia x86-64 verificado"
log "Serial: $SERIAL_LOG"
log "Run:    $RUN_LOG"
exit 0
