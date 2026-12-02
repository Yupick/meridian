# Placa de referencia x86-64 (T7.2)

Meridian define un perfil de plataforma x86-64 comprobable antes de inicializar
el resto del kernel. El objetivo es detectar pronto firmware/CPU incompatibles y
tener una referencia reproducible para QA.

## Perfil de referencia

La referencia virtual usada por la QA es:

- QEMU `-machine q35` con firmware OVMF.
- CPU x86-64 con long mode, NX, SSE2, APIC, TSC, PAE y CMOV.
- 512 MiB de RAM.
- Salida GOP (1920x1200 en la configuración de las pruebas).
- COM1 16550 para las trazas y la QA.
- virtio-blk y virtio-net para los servicios de disco y red.

Una placa física debe cumplir como mínimo:

- Firmware UEFI x86-64 (sin CSM) con `GraphicsOutputProtocol`.
- CPU x86-64 con las extensiones anteriores.
- Al menos 512 MiB de RAM; se recomiendan 2 GiB.
- Teclado disponible por el firmware para el arranque y la selección de menú.
- UART 16550 opcional; sin ella la consola sigue funcionando por GOP, pero se
  pierde la salida de QA por COM1.

## Comprobación en el kernel

`kernel/src/platform.rs` ejecuta `CPUID` antes de inicializar el buddy allocator:

```text
T7.2: CPU vendor=... family=... model=... stepping=...
T7.2: CPU features SSE2=1 APIC=1 TSC=1 NX=1 LM=1
T7.2: platform x86_64 UEFI GOP=1920x1200 usable=463 MiB
T7.2: reference board profile PASS
```

Si falta una extensión obligatoria se imprime
`T7.2: reference board profile FAIL` y el kernel se detiene. El perfil no
sustituye a los chequeos de memoria, paging y W^X de A4.

## QA

```bash
tests/run-reference-board.sh
```

El script construye la imagen, arranca QEMU q35/OVMF con el disco de prueba y
verifica los cuatro marcadores T7.2 en COM1. También falla si aparece cualquier
`T7.2: ... FAIL`.

## Matriz de soporte actual

| Componente | Estado |
|---|---|
| UEFI x86-64 + GOP | Validado en QEMU/OVMF |
| CPUID/perfil mínimo | Validado en QEMU/OVMF |
| Consola COM1 | Validado |
| virtio-blk | Validado |
| virtio-net | Validado |
| SATA/AHCI, NVMe y USB físico | No implementado |
| Teclado/ratón físico | No implementado; la entrada interactiva usa COM1 |
| Secure Boot con clave propia | Pendiente de Fase 8 |

## Limitaciones

- No hay una placa física disponible en el entorno de desarrollo; la validación
  es sobre una máquina QEMU q35 que representa el perfil, no sobre hardware real.
- Arrancar en una placa física requiere al menos driver de almacenamiento y, para
  uso interactivo, entrada de teclado. Sin ellos el perfil puede pasar y el
  kernel llegar a consola GOP/COM1, pero no completar la beta de servidor.
- No se valida ACPI, sensores, actualizaciones de firmware ni suspend/resume.
