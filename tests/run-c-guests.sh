#!/usr/bin/env bash
# tests/run-c-guests.sh — QA de T6.1: guests C/C++ freestanding en Meridian.
#
# Compila la imagen completa, arranca QEMU/OVMF y exige que el cargador del
# kernel ejecute un guest C y uno C++ en espacios de direcciones propios.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD_DIR="${MERIDIAN_BUILD_DIR:-$ROOT/build}"
SERIAL_LOG="${BUILD_DIR}/serial.log"

DO_BUILD=1
TIMEOUT=60

log()  { printf '[c-guests] %s\n' "$*"; }
log_stream() { while IFS= read -r line; do log "$line"; done; }
fail() { printf '[c-guests] ERROR: %s\n' "$*" >&2; exit 1; }

usage() {
    sed -n '2,10p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
}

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
            usage
            exit 0
            ;;
        *)
            fail "opción desconocida: $1"
            ;;
    esac
done

if (( DO_BUILD )); then
    log "construyendo imagen con guests C/C++ (ver $ROOT/tools/build.sh)"
    "$ROOT/tools/build.sh" 2>&1 | log_stream
else
    log "omitiendo build (--no-build)"
fi

log "arrancando QEMU/OVMF y ejecutando guests T6.1"
"$ROOT/tools/run.sh" --timeout "$TIMEOUT" --no-screenshot 2>&1 | log_stream

log "verificando logs en $SERIAL_LOG"
[[ -s "$SERIAL_LOG" ]] || fail "no hay salida COM1 en $SERIAL_LOG"

T61_MARKERS=(
    "T6.1: guest ABI v1 ready"
    "T6.1: C guest loaded PASS"
    "MERIDIAN C OK"
    "T6.1: C guest executed"
    "T6.1: C++ guest loaded PASS"
    "MERIDIAN CPP OK"
    "T6.1: C++ guest executed"
    "T6.1: invalid guest rejected PASS"
    "T6.1: guest W^X audit PASS"
    "T6.1: C/C++ guest tests PASS"
)

missing=0
for marker in "${T61_MARKERS[@]}"; do
    if grep -Fq -- "$marker" "$SERIAL_LOG"; then
        printf '  [OK] %s\n' "$marker"
    else
        printf '  [FALTA] %s\n' "$marker" >&2
        missing=$((missing + 1))
    fi
done

if (( missing > 0 )); then
    fail "faltan $missing marcadores T6.1 en $SERIAL_LOG"
fi

if ! grep -Fq -- "T6.1: C guest loaded PASS (entry=0x0000000008000000" "$SERIAL_LOG"; then
    fail "el cargador no reportó el entry C esperado (0x08000000)"
fi
if ! grep -Fq -- "T6.1: C++ guest loaded PASS (entry=0x0000000008000000" "$SERIAL_LOG"; then
    fail "el cargador no reportó el entry C++ esperado (0x08000000)"
fi

if grep -Eq 'T6\.1: .*FAIL|MERIDIAN-KERNEL: PANIC' "$SERIAL_LOG"; then
    fail "los guests T6.1 fallaron o el kernel hizo panic en $SERIAL_LOG"
fi

log "T6.1 C/C++ guests QA PASS"
exit 0
