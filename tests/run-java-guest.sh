#!/usr/bin/env bash
# tests/run-java-guest.sh — QA de T6.3: JVM mínima y class file Java.
#
# Genera el class file sin javac, lo valida opcionalmente con el `java` del
# host, arranca QEMU/OVMF y exige que la JVM del kernel ejecute el `main`.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD_DIR="${MERIDIAN_BUILD_DIR:-$ROOT/build}"
SERIAL_LOG="${BUILD_DIR}/serial.log"
JAVA_CLASS="$BUILD_DIR/java/JavaHello.class"

DO_BUILD=1
TIMEOUT=60

log()  { printf '[java-guest] %s\n' "$*"; }
log_stream() { while IFS= read -r line; do log "$line"; done; }
fail() { printf '[java-guest] ERROR: %s\n' "$*" >&2; exit 1; }

usage() {
    sed -n '2,8p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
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
    log "construyendo imagen con la JVM mínima (ver $ROOT/tools/build.sh)"
    "$ROOT/tools/build.sh" 2>&1 | log_stream
else
    log "omitiendo build (--no-build)"
fi

log "generando class file sin javac"
python3 "$ROOT/tools/build-java-guest.py" "$JAVA_CLASS" 2>&1 | log_stream

if command -v java >/dev/null 2>&1; then
    host_out="$(cd "$BUILD_DIR/java" && java JavaHello 2>&1)"
    grep -Fq -- "MERIDIAN JAVA OK" <<<"$host_out" \
        || fail "el java del host no imprimió MERIDIAN JAVA OK"
    grep -Fq -- "T6.3: Java guest executed" <<<"$host_out" \
        || fail "el java del host no imprimió el marcador T6.3"
    log "class file válido para el java del host PASS"
else
    log "java del host no disponible; omitiendo validación cruzada"
fi

log "arrancando QEMU/OVMF y ejecutando el class file en la JVM del kernel"
"$ROOT/tools/run.sh" --timeout "$TIMEOUT" --no-screenshot 2>&1 | log_stream

log "verificando logs en $SERIAL_LOG"
[[ -s "$SERIAL_LOG" ]] || fail "no hay salida COM1 en $SERIAL_LOG"

T63_MARKERS=(
    "T6.1: C/C++ guest tests PASS"
    "T6.2: Rust guest tests PASS"
    "T6.3: Java class ready"
    "T6.3: Java class parsed PASS"
    "MERIDIAN JAVA OK"
    "T6.3: Java guest executed"
    "T6.3: Java bytecode executed PASS"
    "T6.3: invalid class rejected PASS"
    "T6.3: Java VM tests PASS"
)

missing=0
for marker in "${T63_MARKERS[@]}"; do
    if grep -Fq -- "$marker" "$SERIAL_LOG"; then
        printf '  [OK] %s\n' "$marker"
    else
        printf '  [FALTA] %s\n' "$marker" >&2
        missing=$((missing + 1))
    fi
done

if (( missing > 0 )); then
    fail "faltan $missing marcadores T6.3 en $SERIAL_LOG"
fi

if ! grep -Fq -- "T6.3: Java class parsed PASS (cp=" "$SERIAL_LOG"; then
    fail "la JVM no reportó la constant pool parseada"
fi

if grep -Eq 'T6\.[123]: .*FAIL|MERIDIAN-KERNEL: PANIC' "$SERIAL_LOG"; then
    fail "falló un guest T6 o el kernel hizo panic en $SERIAL_LOG"
fi

log "T6.3 Java VM QA PASS"
exit 0
