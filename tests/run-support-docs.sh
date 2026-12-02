#!/usr/bin/env bash
# tests/run-support-docs.sh — QA documental de soporte y licenciamiento (T8.2).

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
log()  { printf '[support-docs] %s\n' "$*"; }
fail() { printf '[support-docs] ERROR: %s\n' "$*" >&2; exit 1; }

for file in \
    "$ROOT/LICENSE" \
    "$ROOT/NOTICE" \
    "$ROOT/SECURITY.md" \
    "$ROOT/docs/support.md" \
    "$ROOT/docs/licensing.md" \
    "$ROOT/docs/crypto-audit.md" \
    "$ROOT/README.md"; do
    [[ -f "$file" ]] || fail "falta $file"
done

check() {
    local file="$1" needle="$2"
    grep -Fq -- "$needle" "$file" || fail "falta '$needle' en ${file#$ROOT/}"
    log "OK: ${file#$ROOT/} contiene '$needle'"
}

check "$ROOT/docs/support.md" "No hay SLA"
check "$ROOT/docs/support.md" "GitHub Security Advisories"
check "$ROOT/docs/support.md" "Configuraciones soportadas"
check "$ROOT/docs/support.md" "Ciclo de vida"
check "$ROOT/docs/licensing.md" "AGPL-3.0-or-later"
check "$ROOT/docs/licensing.md" "Licencia comercial"
check "$ROOT/docs/licensing.md" "no constituye asesoramiento"
check "$ROOT/docs/licensing.md" "inbound = outbound"
check "$ROOT/SECURITY.md" "Divulgación coordinada"
check "$ROOT/NOTICE" "AGPL"
check "$ROOT/README.md" "docs/support.md"
check "$ROOT/README.md" "docs/licensing.md"
check "$ROOT/README.md" "SECURITY.md"

log "PASS: T8.2 documentación de soporte y licenciamiento verificada"
exit 0
