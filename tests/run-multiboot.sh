#!/usr/bin/env bash
# tests/run-multiboot.sh — QA del cargador multi-SO (T7.1).
#
# Verifica dos rutas con la misma imagen GPT/ESP:
#   1. default=meridian: el bootloader sigue arrancando el kernel de Meridian.
#   2. default=other:    el bootloader hace chainload de \EFI\other\BOOTX64.EFI
#                        y el payload alternativo imprime OTHER OS BOOT OK.
#
# El menú se cambia directamente en la ESP de la imagen con mtools, sin
# reconstruir el kernel. Al terminar se restaura default=meridian.
#
# Uso: tests/run-multiboot.sh [--timeout SEGUNDOS] [--no-build]

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD_DIR="${MERIDIAN_BUILD_DIR:-$ROOT/build}"
IMAGE="$BUILD_DIR/meridian.img"
PART_OFFSET=$((2048 * 512))
TIMEOUT=60
DO_BUILD=1
QEMU_PID=""

log()  { printf '[multiboot] %s\n' "$*"; }
fail() { printf '[multiboot] ERROR: %s\n' "$*" >&2; exit 1; }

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
            sed -n '2,14p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
            exit 0
            ;;
        *)
            fail "opción desconocida: $1"
            ;;
    esac
done

command -v qemu-system-x86_64 >/dev/null 2>&1 || fail "qemu-system-x86_64 no está instalado"
command -v mcopy >/dev/null 2>&1 || fail "mcopy no está instalado"
command -v mtype >/dev/null 2>&1 || fail "mtype no está instalado"

OVMF_CODE=""
OVMF_VARS_TEMPLATE=""
for candidate in /usr/share/OVMF/OVMF_CODE_4M.fd /usr/share/OVMF/OVMF_CODE.fd; do
    [[ -f "$candidate" ]] && { OVMF_CODE="$candidate"; break; }
done
for candidate in /usr/share/OVMF/OVMF_VARS_4M.fd /usr/share/OVMF/OVMF_VARS.fd; do
    [[ -f "$candidate" ]] && { OVMF_VARS_TEMPLATE="$candidate"; break; }
done
[[ -n "$OVMF_CODE" ]] || fail "no se encontró OVMF_CODE en /usr/share/OVMF/"
[[ -n "$OVMF_VARS_TEMPLATE" ]] || fail "no se encontró OVMF_VARS en /usr/share/OVMF/"

mkdir -p "$BUILD_DIR"
MENU_DEFAULT="$BUILD_DIR/menu-default.cfg"
MENU_OTHER="$BUILD_DIR/menu-other.cfg"
printf '# Menú de arranque multi-SO (T7.1)\ndefault=meridian\n' > "$MENU_DEFAULT"
printf '# Menú de arranque multi-SO (T7.1)\ndefault=other\n' > "$MENU_OTHER"

cleanup() {
    if [[ -n "$QEMU_PID" ]] && kill -0 "$QEMU_PID" 2>/dev/null; then
        kill "$QEMU_PID" 2>/dev/null || true
        wait "$QEMU_PID" 2>/dev/null || true
    fi
    if [[ -f "$IMAGE" ]]; then
        mcopy -o -i "$IMAGE@@$PART_OFFSET" "$MENU_DEFAULT" ::/boot/menu.cfg >/dev/null 2>&1 || true
    fi
}
trap cleanup EXIT

if (( DO_BUILD )); then
    log "construyendo imagen con default=meridian"
    "$ROOT/tools/build.sh" >"$BUILD_DIR/multiboot-build.log" 2>&1 ||
        { cat "$BUILD_DIR/multiboot-build.log" >&2; fail "falló tools/build.sh"; }
fi
[[ -f "$IMAGE" ]] || fail "no existe $IMAGE"

ACCEL=()
if [[ -w /dev/kvm ]]; then
    ACCEL=(-accel kvm)
fi

set_menu() {
    local cfg="$1"
    mcopy -o -i "$IMAGE@@$PART_OFFSET" "$cfg" ::/boot/menu.cfg >/dev/null
    mtype -i "$IMAGE@@$PART_OFFSET" ::/boot/menu.cfg | grep -Fq "default=$2" ||
        fail "no se pudo escribir default=$2 en la ESP"
}

run_qemu() {
    local label="$1" wait_pattern="$2"
    local serial_log="$BUILD_DIR/multiboot-$label-serial.log"
    local debug_log="$BUILD_DIR/multiboot-$label-debugcon.log"
    local qemu_log="$BUILD_DIR/multiboot-$label-qemu.log"
    local ovmf_vars="$BUILD_DIR/OVMF_VARS_multiboot_$label.fd"

    rm -f "$serial_log" "$debug_log" "$qemu_log" "$ovmf_vars"
    cp "$OVMF_VARS_TEMPLATE" "$ovmf_vars"

    log "arrancando QEMU ($label), esperando: $wait_pattern"
    qemu-system-x86_64 \
        -machine q35 \
        -m 512 \
        "${ACCEL[@]}" \
        -drive "if=pflash,format=raw,unit=0,readonly=on,file=$OVMF_CODE" \
        -drive "if=pflash,format=raw,unit=1,file=$ovmf_vars" \
        -drive "file=$IMAGE,format=raw,if=virtio" \
        -vga std \
        -display none \
        -no-reboot \
        -serial "file:$serial_log" \
        -debugcon "file:$debug_log" \
        >"$qemu_log" 2>&1 &
    QEMU_PID=$!

    local deadline=$((SECONDS + TIMEOUT))
    local found=0
    while (( SECONDS < deadline )); do
        if grep -Fq -- "$wait_pattern" "$debug_log" 2>/dev/null ||
           grep -Fq -- "$wait_pattern" "$serial_log" 2>/dev/null; then
            found=1
            break
        fi
        if ! kill -0 "$QEMU_PID" 2>/dev/null; then
            break
        fi
        sleep 0.2
    done

    if kill -0 "$QEMU_PID" 2>/dev/null; then
        kill "$QEMU_PID" 2>/dev/null || true
    fi
    wait "$QEMU_PID" 2>/dev/null || true
    QEMU_PID=""

    (( found == 1 )) || {
        printf '%s\n' "--- debugcon ($label) ---" >&2
        cat "$debug_log" >&2 2>/dev/null || true
        printf '%s\n' "--- serial ($label) ---" >&2
        cat "$serial_log" >&2 2>/dev/null || true
        fail "no apareció '$wait_pattern' en $TIMEOUT s"
    }
    RUN_SERIAL_LOG="$serial_log"
    RUN_DEBUG_LOG="$debug_log"
}

# 1) Ruta por defecto: Meridian debe arrancar con el menú presente.
set_menu "$MENU_DEFAULT" meridian
run_qemu meridian "Meridian booting"
grep -Fq "meridian: T7.1 menú de arranque default=meridian" "$RUN_DEBUG_LOG" ||
    fail "falta el marcador del menú default=meridian"
grep -Fq "Meridian booting" "$RUN_SERIAL_LOG" ||
    fail "el kernel de Meridian no arrancó con default=meridian"
log "OK: default=meridian arranca Meridian"

# 2) Chainload: el payload alternativo debe ejecutarse.
set_menu "$MENU_OTHER" other
run_qemu other "OTHER OS BOOT OK"
grep -Fq "meridian: T7.1 menú de arranque default=other" "$RUN_DEBUG_LOG" ||
    fail "falta el marcador del menú default=other"
grep -Fq "meridian: T7.1 chainloading other OS" "$RUN_DEBUG_LOG" ||
    fail "el bootloader no registró el chainload"
grep -Fq "OTHER OS BOOT OK" "$RUN_DEBUG_LOG" ||
    fail "el payload alternativo no se ejecutó"
log "OK: default=other hace chainload del payload EFI"

log "PASS: T7.1 multi-SO (meridian + chainload) verificado"
exit 0
