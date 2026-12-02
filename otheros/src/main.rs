//! Payload EFI mínimo que representa "otro SO" en las pruebas de T7.1.
//!
//! No es un sistema operativo real: sirve para comprobar que el bootloader de
//! Meridian usa `LoadImage`/`StartImage` correctamente y cede el control a una
//! imagen EFI ajena. En una instalación real esta ruta la ocuparía el gestor
//! de arranque del otro sistema (Windows Boot Manager, GRUB, systemd-boot…).

#![no_main]
#![no_std]

use core::time::Duration;

use uefi::boot;
use uefi::prelude::*;

#[entry]
fn main() -> Status {
    debugcon("OTHER OS BOOT OK\r\n");
    debugcon("OTHER OS: ejecutándose desde el chainload de Meridian\r\n");
    boot::stall(Duration::from_secs(2));
    // Se queda ejecutando para que la prueba pueda observar el marcador y
    // verificar que el control pasó realmente al otro payload.
    loop {
        core::hint::spin_loop();
    }
}

fn debugcon(message: &str) {
    for byte in message.bytes() {
        // SAFETY: el puerto 0xE9 es el sumidero debugcon de QEMU; no afecta a
        // memoria ni a la pila.
        unsafe {
            core::arch::asm!(
                "out dx, al",
                in("dx") 0xE9u16,
                in("al") byte,
                options(nomem, nostack, preserves_flags)
            );
        }
    }
}
