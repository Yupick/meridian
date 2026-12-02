# Soporte y ciclo de vida

> Meridian está en desarrollo pre-producción. No hay SLA, soporte 24x7 ni
> garantía de idoneidad para datos sensibles.

## Canales

| Canal | Uso |
|---|---|
| GitHub Issues | Errores reproducibles, dudas de uso y solicitudes de mejora |
| GitHub Security Advisories | Vulnerabilidades; no abras un issue público con detalles explotables |
| `docs/` y `README.md` | Documentación técnica, QA y guías de arranque |

No se ofrece soporte por correo privado ni por teléfono. Cualquier compromiso
comercial debe acordarse por escrito y queda fuera de esta política.

## Severidades y respuesta

La respuesta es **best-effort** y no contractual:

| Severidad | Ejemplo | Objetivo orientativo |
|---|---|---|
| Crítica | bypass de login/capacidades, ejecución de código no autenticada, fuga de clave | acuse en 72 h; parche prioritario |
| Alta | corrupción de volumen, caída reproducible del kernel, firma evadible | triaje en 7 días |
| Media | fallo de un comando, regresión de un driver, error de documentación | siguiente ciclo |
| Baja | cosmética, mensaje confuso, mejora de logs | sin plazo |

Las cifras son objetivos de buena fe, no un SLA. En seguridad, la prioridad es
contener y coordinar la divulgación antes que cumplir un plazo.

## Configuraciones soportadas

| Plataforma | Estado | Evidencia |
|---|---|---|
| x86-64 QEMU q35 + OVMF | Soportada para desarrollo/QA | `tests/run-alpha.sh`, `tests/run-reference-board.sh` |
| x86-64 UEFI físico | Perfil validado, sin certificación de placa | `docs/reference-board.md` |
| aarch64 QEMU virt | Experimental | `tests/run-aarch64.sh` |
| Multi-SO UEFI | Soportado por configuración | `tests/run-multiboot.sh` |
| ARM64 físico | No soportado | — |

Requisitos de host y compilación: `tools/check-env.sh` y
`docs/alpha.md`. La beta de servidor y sus limitaciones están en
`docs/beta.md`.

## Ciclo de vida

- Solo se mantiene la última etiqueta publicada y `develop`.
- No hay versiones LTS ni soporte de ramas antiguas.
- Una etiqueta puede declararse obsoleta si cambia el contrato de arranque,
  la ABI de guests o el formato de volumen.
- Las migraciones de formato deben documentarse antes de cambiar la etiqueta.

## Qué incluir en un reporte

1. Etiqueta o commit (`git rev-parse HEAD`).
2. Comando exacto de build/run y variables de entorno.
3. Salida de `build/serial.log`, `build/debugcon.log` y `build/qemu.log`.
4. Si aplica, captura GOP y pasos para reproducir.
5. Confirmación de que no se adjuntan claves privadas, passphrases ni datos
   personales.

## Datos y privacidad

Meridian no envía telemetría. Los logs son locales. Antes de compartirlos,
revisa que no contengan claves, PSK, contraseñas, rutas personales o contenido
de volúmenes. La clave de firma de desarrollo y la passphrase de la beta están
en el repositorio y **no deben usarse en producción**.

## Divulgación de seguridad

No publiques exploits, claves ni datos de usuarios en Issues. Usa el canal
privado de GitHub Security Advisories del repositorio. Si el reporte afecta a
una dependencia, incluye versión y enlace al aviso original.

## Fin de soporte

Una configuración deja de estar soportada cuando:

- no arranca con la última etiqueta y no hay un plan de migración documentado;
- depende de claves o firmware de desarrollo retirados;
- el hardware requiere drivers que el proyecto no mantiene.

La retirada se anunciará en `README.md` y en las notas de la etiqueta.
