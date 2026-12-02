# Política de seguridad

Meridian está en desarrollo pre-producción. No uses la beta con datos sensibles
ni expongas el puerto de acceso remoto a redes no confiables.

## Reportar una vulnerabilidad

Usa **GitHub Security Advisories** del repositorio para enviar un reporte
privado. No abras un Issue público con detalles explotables, claves, PSK,
contraseñas o datos de usuarios.

Incluye:

- versión o commit afectado;
- impacto y pasos de reproducción mínimos;
- configuración (QEMU/OVMF, física, multi-SO, etc.);
- logs saneados;
- si conoces una mitigación.

## Divulgación coordinada

El proyecto intentará acusar el reporte en un plazo orientativo de 72 horas,
preparar un parche y coordinar la publicación. Estos plazos son best-effort y
no constituyen un SLA. Ver `docs/support.md` para severidades y canales.

## Fuera de alcance

- Claves de desarrollo, PSK fijo y passphrases incluidas en el repositorio: son
  deliberadamente públicas y no cuentan como secretos de producción.
- Falta de auditoría externa: es una limitación conocida, no una vulnerabilidad
  nueva.
- Ataques que requieran acceso físico ilimitado o modificar el firmware del
  usuario.
