//! Guest Rust de T6.2: `no_std`, sin libstd ni runtime de host.
//!
//! Se compila con `rustc --target x86_64-unknown-none` y el linker script de
//! `userland/guest.ld`, igual que los guests C/C++ de T6.1.

#![no_std]
#![no_main]

#[repr(C)]
pub struct GuestInfo {
    pub version: u32,
    pub reserved: u32,
    pub putc: Option<unsafe extern "C" fn(u8)>,
    pub puts: Option<unsafe extern "C" fn(*const u8)>,
    pub heap_base: *mut u8,
    pub heap_len: usize,
}

/// Punto de entrada ABI v1. El wrapper del kernel pasa `&GuestInfo` en `rdi`.
#[no_mangle]
pub unsafe extern "C" fn _start(info: *const GuestInfo) -> u64 {
    if let Some(puts) = (*info).puts {
        puts(b"MERIDIAN RUST OK\n\0".as_ptr());
        puts(b"T6.2: Rust guest executed\n\0".as_ptr());
    }
    0
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
