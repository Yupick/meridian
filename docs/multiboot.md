# Cargador multi-SO (T7.1)

Meridian incluye un cargador de arranque UEFI que puede ceder el control a otro
cargador u OS EFI antes de arrancar su propio kernel. Esto permite convivir con
Windows Boot Manager, GRUB, systemd-boot u otro gestor instalado en la misma ESP.

## Menú de arranque

El cargador lee el fichero opcional `\boot\menu.cfg` de la ESP:

```text
# Menú de arranque multi-SO
default=meridian
```

Valores admitidos:

| `default` | Comportamiento |
|---|---|
| `meridian` | Verifica la firma Ed25519 y arranca el kernel de Meridian. |
| `other` | Hace `LoadImage`/`StartImage` de `\EFI\other\BOOTX64.EFI`. |

Si el fichero no existe, está corrupto o contiene otro valor, se usa
`meridian`. Un error de lectura nunca deja el sistema sin arranque.

`MERIDIAN_BOOT_DEFAULT=other tools/build.sh` genera una imagen con la entrada
alternativa para pruebas automatizadas:

```bash
MERIDIAN_BOOT_DEFAULT=other tools/build.sh
# o, sobre una imagen ya construida:
mcopy -o -i build/meridian.img@@1048576 menu-other.cfg ::/boot/menu.cfg
```

## Chainload

La ruta convencional para el otro OS es:

```text
\EFI\other\BOOTX64.EFI
```

El bootloader lee la imagen completa, llama a `LoadImage` con
`LoadImageSource::FromBuffer` y después a `StartImage`. Si el otro cargador
devuelve el control, se registra el evento y Meridian continúa con su arranque;
no se queda bloqueado. En una instalación real, esa ruta puede ser una copia o
un *shim* del gestor del otro sistema.

La imagen de desarrollo incluye `build/other-os.efi`, un payload mínimo que
imprime `OTHER OS BOOT OK` por `debugcon` y se queda ejecutando. No es un OS
real: existe para que la QA demuestre que el control pasó a una imagen EFI
externa.

## QA

```bash
tests/run-multiboot.sh
```

La prueba usa la misma imagen GPT/ESP y verifica dos rutas:

1. `default=meridian`: aparece `T7.1 menú de arranque default=meridian` y el
   kernel llega a `Meridian booting` por COM1.
2. `default=other`: aparecen `T7.1 chainloading other OS` y
   `OTHER OS BOOT OK` en el `debugcon` de QEMU.

Al terminar restaura `default=meridian` en la imagen.

## Limitaciones

- La selección es por configuración; todavía no hay menú interactivo con
  teclado ni cuenta atrás visual.
- El payload de ejemplo no arranca un OS completo. Para un sistema real hay que
  copiar su cargador EFI a `\EFI\other\BOOTX64.EFI` o adaptar la ruta.
- La firma Ed25519 sigue protegiendo únicamente el kernel de Meridian; el
  cargador alternativo se valida con la política de Secure Boot del firmware si
  está activada.
