#!/usr/bin/env bash
# tests/run-crypto-audit.sh — preparación de la auditoría criptográfica (T8.1).
#
# Ejecuta los vectores oficiales y comprueba que el paquete de auditoría existe.
# No sustituye a una auditoría externa: solo valida que la evidencia interna
# está presente y pasa antes de entregarla a un auditor.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD_DIR="${MERIDIAN_BUILD_DIR:-$ROOT/build}"
LOG="$BUILD_DIR/crypto-audit.log"
DOC="$ROOT/docs/crypto-audit.md"

log()  { printf '[crypto-audit] %s\n' "$*"; }
fail() { printf '[crypto-audit] ERROR: %s\n' "$*" >&2; exit 1; }

mkdir -p "$BUILD_DIR"
[[ -f "$DOC" ]] || fail "falta docs/crypto-audit.md"

log "ejecutando vectores oficiales de meridian-crypto"
cargo test --manifest-path "$ROOT/Cargo.toml" -p meridian-crypto --release 2>&1 | tee "$LOG"

# Pruebas obligatorias del alcance T8.1.
for test_name in \
    sha_nist_fips_180_4 \
    blake2b_rfc_7693_selftest \
    blake2b_variable_rfc_9106_h_prime \
    aes_fips_197_vectors \
    xts_nist_sp_800_38e_vectors \
    argon2id_rfc_9106_vector \
    ed25519_rfc_8032_vectors \
    aes128_gcm_nist_sp_800_38d_vector; do
    grep -Fq -- "test $test_name ... ok" "$LOG" ||
        fail "no se ejecutó el vector $test_name"
done

grep -Fq -- "No se ha realizado" "$DOC" ||
    fail "el documento debe declarar que no hay auditoría externa"
grep -Fq -- "Criterio de cierre real" "$DOC" ||
    fail "el documento debe incluir criterios de auditoría externa"

log "PASS: T8.1 evidencia criptográfica interna preparada"
log "Log:  $LOG"
log "Doc:  $DOC"
log "AVISO: esto NO es una auditoría externa; la beta sigue sin ser producción."
exit 0
