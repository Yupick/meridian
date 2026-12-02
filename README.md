# Meridian

Sistema operativo moderno, flexible y adaptable, para servidor y escritorio,
desarrollado desde cero en Rust.

> Nombre clave del proyecto. El nombre definitivo del sistema está pendiente.

## Estado

Fase 0 (Alpha) completada — tag `v0.1.0-alpha`: arranque UEFI, consola,
memoria, procesos, IPC, sistema de archivos RAM, login y terminal scriptada
verificados en QEMU con `tests/run-alpha.sh`. Ver `docs/alpha.md`.

Fase 1 completada — tag `v0.2.0-base`: el bootloader verifica la firma
Ed25519 de `\kernel.elf` antes de cargarlo y aborta con `SECURITY_VIOLATION`
si es inválida o ausente (T1.1, QA con `tests/run-signature.sh`); además
criptografía base, servicio de bloques virtio-blk, objetos en disco con COW y
volumen cifrado. Ver `docs/boot.md`.

Fase 2 completada — tag `v0.3.0-network`: pila de red virtio-net (T2.1),
grupos y ACLs sobre el volumen cifrado (T2.2) y acceso remoto cifrado TLS 1.3
PSK dev-only (T2.3).

Fase 3 (beta de servidor) completada — tag `v0.4.0-beta`: estabilización con
burn-in (T3.1), guía de usuario e instalación (T3.2) e imagen instalable
verificada desde cero en QEMU/OVMF (T3.3). La beta **no es apta para datos
sensibles** hasta la auditoría de la Fase 8. Ver `docs/beta.md`.

Fase 4 (escritorio y gráficos) completada — tag `v0.5.0-desktop`: compositor con
dos ventanas y foco (T4.1), driver GPU userspace con fallo aislado (T4.2) y
terminal interactiva con reflejo GUI (T4.3), verificados en QEMU/OVMF sin romper
el QA 83/83 de la beta.

Fase 5 (ARM64) completada — tag `v0.6.0-arm64`: HAL mínima para aarch64 y
arranque directo en QEMU `virt` con UART PL011 y DTB (T5.1).

Fase 6 (compiladores y runtimes) completada — tag `v0.7.0-runtimes`: T6.1 añade
compilación freestanding de C/C++ en el host y ejecución de los ELF dentro de
Meridian, con cargador propio, ABI v1 y auditoría W^X. T6.2 añade un guest Rust
`no_std` compilado con `rustc` para `x86_64-unknown-none` y ejecutado por el
mismo cargador. T6.3 añade una JVM mínima que interpreta un class file Java y
ejecuta su `main`.

Fase 7 (multi-SO y hardware real) completada: T7.1 añade un menú de arranque
`\boot\menu.cfg` y chainload UEFI de otro cargador/OS desde
`\EFI\other\BOOTX64.EFI`, verificado por `tests/run-multiboot.sh`. T7.2 añade
el perfil de plataforma x86-64 con CPUID, memoria y GOP, verificado en QEMU q35.

## Arranque rápido (beta de servidor)

```bash
tools/check-env.sh
tools/build.sh
tests/run-alpha.sh
```

`tests/run-alpha.sh` construye la imagen UEFI firmada, la arranca en
QEMU/OVMF y verifica 83/83 marcadores (76 en COM1 + 7 TLSCAP) con 6/6
`NETPEER`. Guía de instalación y uso: [`docs/beta.md`](docs/beta.md).

## Fase 4 — Escritorio y gráficos

T4.1 añade un compositor con dos ventanas y foco visible verificado por
`tests/run-desktop.sh` (ver [`docs/desktop.md`](docs/desktop.md)).

T4.2 añade una fachada de driver de GPU en espacio de usuario: valida comandos,
exige capacidades, reinicia el driver tras un fallo inyectado y mantiene el
kernel y el framebuffer vivos. Ver `tests/run-gpu-driver.sh` y
[`docs/gpu-driver.md`](docs/gpu-driver.md).

T4.3 añade la terminal interactiva: ejecuta `tools/run-interactive.sh` para
probar login dev-only, comandos de shell y la terminal GUI en QEMU/OVMF (ver
[`docs/interactive.md`](docs/interactive.md)).

## Fase 6 — Compiladores y runtimes

T6.1 añade el cargador de guests C/C++ freestanding: `tools/build.sh` compila
los ejemplos con `gcc`/`g++`, el kernel valida y mapea los ELF con W^X y
`tests/run-c-guests.sh` verifica su ejecución en QEMU/OVMF. Ver
[`docs/c-guests.md`](docs/c-guests.md).

T6.2 añade un guest Rust `no_std` compilado con `rustc` para
`x86_64-unknown-none`; `tests/run-rust-guests.sh` verifica su ejecución con la
ABI v1 y sin páginas RWX. Ver [`docs/rust-guests.md`](docs/rust-guests.md).

T6.3 añade una JVM mínima escrita desde la JVMS: parsea un class file, localiza
`main(String[])` e interpreta el bytecode necesario para imprimir por
`System.out`. El class file se genera sin `javac` y la QA lo valida con el
`java` del host y dentro de Meridian. Ver
[`docs/java-runtime.md`](docs/java-runtime.md).

## Fase 7 — Multi-SO y hardware real

T7.1 añade un cargador multi-SO: lee `\boot\menu.cfg`, mantiene el arranque
firmado de Meridian por defecto y puede hacer chainload de otro cargador EFI
desde `\EFI\other\BOOTX64.EFI`. Ver [`docs/multiboot.md`](docs/multiboot.md).

T7.2 añade un perfil de plataforma x86-64 comprobado con CPUID (long mode, NX,
SSE2, APIC, TSC, PAE, CMOV), mapa de memoria y GOP. La validación se ejecuta en
QEMU q35/OVMF; no hay placa física en el entorno. Ver
[`docs/reference-board.md`](docs/reference-board.md).

## Fase 8 — Producto

T8.1 prepara el paquete de auditoría criptográfica: alcance, modelo de amenazas,
evidencia FIPS/RFC/IEEE/NIST, checklist y criterios de cierre. **No se ha
realizado una auditoría externa**; la beta sigue sin ser apta para datos
sensibles. Ver [`docs/crypto-audit.md`](docs/crypto-audit.md) y
`tests/run-crypto-audit.sh`.

T8.2 documenta soporte y licenciamiento: canales, severidades, ciclo de vida,
AGPL-3.0-or-later, opción comercial, dependencias de terceros y divulgación de
seguridad. Ver [`docs/support.md`](docs/support.md),
[`docs/licensing.md`](docs/licensing.md) y `SECURITY.md`.

## Principios

- **Microkernel:** el núcleo solo gestiona memoria, planificación, IPC y capacidades.
  Sistemas de archivos, drivers y red son procesos de usuario.
- **Rust** en el núcleo (`no_std`), con `unsafe` mínimo y documentado.
- **Capacidades simples:** los procesos solo acceden a los recursos para los
  que reciben una capacidad explícita.
- **Arquitectura:** x86-64 primero; ARM64 después mediante la capa HAL.
- **Arranque:** UEFI, con menú multi-SO y chainload de otros cargadores EFI.
- **Criptografía propia**, validada con vectores oficiales y auditoría externa
  antes de la versión de producción.

## Estructura

```
bootloader/   Cargador UEFI propio
kernel/       Microkernel (arch, mm, sched, ipc, cap)
hal/          Capa de abstracción de hardware
services/     Servicios de usuario privilegiados (fs, drivers, net)
crypto/       Primitivas criptográficas propias
userland/     Terminal y biblioteca de sistema
toolchain/    Target de Rust y scripts de compilación cruzada
tools/        Creación de imágenes y ejecución en QEMU
tests/        Pruebas unitarias e integración
docs/         Especificaciones internas
```

## Documentación

- [`docs/beta.md`](docs/beta.md) — guía de usuario e instalación de la beta de
  servidor (Fase 3): requisitos, construcción, arranque, imagen instalable y QA.
- [`docs/alpha.md`](docs/alpha.md) — guía de construcción, arranque y terminal
  de la Alpha, con la pila de red, permisos, acceso remoto y QA detallada.
- [`docs/boot.md`](docs/boot.md) — arranque UEFI, handoff `BootInfo` y
  verificación de firma del kernel (T1.1).
- [`docs/desktop.md`](docs/desktop.md) — compositor T4.1, ventanas y foco.
- [`docs/gpu-driver.md`](docs/gpu-driver.md) — driver GPU userspace T4.2,
  capacidades, comandos y aislamiento de fallos.
- [`docs/interactive.md`](docs/interactive.md) — terminal interactiva T4.3:
  uso, credenciales dev-only y comandos soportados.
- [`docs/c-guests.md`](docs/c-guests.md) — guests C/C++ freestanding T6.1:
  ABI v1, layout de memoria, compilación y QA.
- [`docs/rust-guests.md`](docs/rust-guests.md) — guest Rust `no_std` T6.2:
  compilación con `rustc`, contrato ABI v1 y QA.
- [`docs/java-runtime.md`](docs/java-runtime.md) — JVM mínima T6.3: parser de
  class file, bytecode soportado y QA.
- [`docs/multiboot.md`](docs/multiboot.md) — menú multi-SO T7.1, chainload UEFI
  y QA con `tests/run-multiboot.sh`.
- [`docs/reference-board.md`](docs/reference-board.md) — perfil de placa x86-64
  T7.2, requisitos, matriz de soporte y QA con `tests/run-reference-board.sh`.
- [`docs/crypto-audit.md`](docs/crypto-audit.md) — alcance y evidencia para la
  auditoría criptográfica T8.1; no certifica una auditoría externa.
- [`docs/support.md`](docs/support.md) — canales, severidades, configuraciones
  soportadas y ciclo de vida.
- [`docs/licensing.md`](docs/licensing.md) — AGPL-3.0-or-later, servicios,
  licencia comercial, dependencias y marca.

## Requisitos de desarrollo (Ubuntu 24.04)

```bash
sudo apt update
sudo apt install -y qemu-system-x86 ovmf build-essential git gdisk dosfstools \
  mtools xorriso nasm socat python3 python3-cryptography
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add x86_64-unknown-uefi x86_64-unknown-none
rustup component add rust-src llvm-tools
```

Esto instala QEMU y OVMF, las herramientas de imagen (`sgdisk`, `mtools`,
`xorriso`, `mkfs.fat`), `socat` y `python3-cryptography` (necesario para la QA
de red/TLS), además de Rust con los targets `x86_64-unknown-uefi` y
`x86_64-unknown-none`. Verifica el entorno con `tools/check-env.sh`.


## QA actual

```bash
tests/run-alpha.sh          # 83/83 marcadores de la beta + 6/6 NETPEER + 7/7 TLSCAP
tests/run-desktop.sh        # T4.1: compositor, 2 ventanas y foco
tests/run-gpu-driver.sh     # T4.2: fallo de driver aislado y kernel vivo
tests/run-interactive.sh    # T4.3: terminal serie + reflejo GUI
tests/run-c-guests.sh       # T6.1: guests C/C++ freestanding en QEMU
tests/run-rust-guests.sh    # T6.2: guest Rust no_std en QEMU
tests/run-java-guest.sh     # T6.3: JVM mínima y class file Java en QEMU
tests/run-multiboot.sh      # T7.1: menú multi-SO y chainload EFI
tests/run-reference-board.sh # T7.2: perfil x86-64 CPUID/GOP/memoria
tests/run-crypto-audit.sh   # T8.1: vectores criptográficos y paquete de auditoría
tests/run-signature.sh      # rechazo de firma Ed25519 inválida
tests/run-aarch64.sh        # T5.1: arranque aarch64 en QEMU virt
```

## Licencia

Meridian se distribuye bajo **GNU AGPL v3.0 o posterior**. Ver `LICENSE` y `NOTICE`.
Política de soporte: [`docs/support.md`](docs/support.md). Licenciamiento de
servicios y opción comercial: [`docs/licensing.md`](docs/licensing.md).
Seguridad: [`SECURITY.md`](SECURITY.md).
