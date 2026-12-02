# Paquete de auditoría criptográfica (T8.1)

> **Estado:** paquete de preparación y evidencia interna. **No se ha realizado
> una auditoría externa** en este entorno. Este documento no certifica la
> criptografía de Meridian ni autoriza su uso con datos sensibles.

## Objetivo

Preparar el alcance, las evidencias y los criterios de aceptación para que un
auditor externo pueda revisar la criptografía de Meridian sin trabajo previo de
descubrimiento. La beta sigue marcada como **no apta para producción** hasta que
exista un informe externo sin hallazgos críticos abiertos.

## Alcance propuesto

| Área | Implementación | Uso |
|---|---|---|
| AES-128/192/256 | `crypto/src/aes.rs` | cifrado de bloque, GCM y XTS |
| XTS-AES | `crypto/src/xts.rs` | volumen cifrado T1.5 |
| AES-128-GCM | `crypto/src/gcm.rs` | sesión remota/TLS |
| SHA-256 / SHA-512 | `crypto/src/sha256.rs`, `sha512.rs` | hashes, firmas y KDF |
| BLAKE2b | `crypto/src/blake2b.rs` | Argon2id/HKDF interna |
| Argon2id | `crypto/src/argon2.rs` | derivación de clave del volumen |
| Ed25519 | `crypto/src/ed25519.rs` | firma del kernel al arrancar |
| HKDF-SHA-256 | `services/tls/mod.rs` | expansión de claves TLS 1.3 |
| TLS 1.3 PSK | `services/tls/mod.rs` | acceso remoto T2.3 |

Quedan fuera del alcance inicial: TLS con certificados, X.509, Secure Boot,
gestión de secretos de producción, HSM/TPM y side-channels físicos.

## Evidencia interna

`crypto/tests/vectors.rs` contiene vectores oficiales:

- SHA-2: FIPS 180-4, incluido el millón de `a`.
- BLAKE2b: RFC 7693 y RFC 9106 (H').
- AES: FIPS 197.
- XTS-AES: NIST SP 800-38E e IEEE 1619.
- Argon2id: RFC 9106.
- Ed25519: RFC 8032.
- AES-GCM: NIST SP 800-38D.

Además, `crypto/src/xts.rs` incluye vectores IEEE 1619 y pruebas de CTS.

Comando de reproducción:

```bash
cargo test -p meridian-crypto --release
tests/run-crypto-audit.sh
```

## Modelo de amenazas resumido

| Amenaza | Mitigación actual | Riesgo residual |
|---|---|---|
| Kernel manipulado en la ESP | Firma Ed25519 antes de cargar | Clave de desarrollo y sin Secure Boot |
| Lectura de disco sin clave | XTS-AES-256 + Argon2id | Clave/passphrase de desarrollo |
| Manipulación de objetos | Checksums y COW | Sin auditoría externa |
| Sesión remota interceptada | TLS 1.3 PSK + HKDF | PSK fijo de desarrollo |
| Errores de implementación | Vectores oficiales y tests | Sin revisión externa ni fuzzing formal |
| Timing/side-channel | Diseño sin ramas secretas en rutas críticas | No medido en hardware real |

## Checklist para el auditor externo

1. Revisar reducción modular, manejo de longitudes y padding en cada primitiva.
2. Verificar comparaciones y rutas de error sin dependencia de secretos.
3. Revisar generación/derivación de nonces, IVs y tweaks.
4. Revisar el uso de claves: firma de kernel, XTS, GCM y HKDF/TLS.
5. Revisar la implementación TLS 1.3 PSK y la transcripción/Finished.
6. Ejecutar vectores oficiales y pruebas negativas (clave/etiqueta corrupta).
7. Buscar fugas por `panic!`, slicing, overflow y conversiones.
8. Emitir informe con severidad, evidencia y recomendación de aceptación.

## Criterio de cierre real

T8.1 solo puede considerarse cerrada en producción cuando exista:

- Informe de un auditor independiente con alcance y metodología acordados.
- Ningún hallazgo crítico o alto abierto.
- Plan de remediación con plazos para hallazgos medios/bajos.
- Claves de producción fuera del repositorio y rotación documentada.

## Limitaciones actuales

- No hay auditor externo ni presupuesto para contratarlo en este entorno.
- Las claves y passphrases por defecto son de desarrollo.
- No hay Secure Boot ni cadena de confianza del firmware.
- No se ha ejecutado análisis diferencial, fuzzing formal ni medición de timing
  en hardware físico.
