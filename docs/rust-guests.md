# Guests Rust `no_std` (T6.2)

T6.2 añade un guest escrito en Rust y ejecutado dentro de Meridian sobre el
cargador ELF y la ABI v1 introducidos en T6.1. El artefacto se compila en el
host con `rustc` para `x86_64-unknown-none`, sin libstd y sin enlazar libc.

## Alcance

- `#![no_std]` + `#![no_main]`, usando únicamente `core`.
- Compilación **en el host** con `rustc` y el linker script
  `userland/guest.ld`; el ELF es `ET_EXEC`, `EM_X86_64`, estático y sin PIE.
- Ejecución **dentro de Meridian** con el mismo cargador de T6.1: validación
  ELF, copia de segmentos, espacio de direcciones propio y auditoría W^X.
- Salida por la ABI v1 (`puts`) implementada por el kernel sobre COM1.

El port nativo de `rustc`/libstd al SO no forma parte de esta entrega. El
entorno de desarrollo no dispone de un compilador autohospedado y el alcance de
Fase 6 se cubre compilando en el host y ejecutando el artefacto dentro de
Meridian. Esta limitación sigue el riesgo R3 del plan; un guest que necesite
`std`, asignador o hilos requerirá un runtime adicional.

## Estructura

```
userland/guests/rust_hello.rs     guest Rust no_std de ejemplo
tools/build-guests.py             compilación C/C++/Rust freestanding
kernel/guest/mod.rs               cargador ELF y ABI v1 compartidos
kernel/guest/selftest.rs          pruebas y marcadores T6.2
tests/run-rust-guests.sh          QA de integración en QEMU
```

## Compilación

`tools/build.sh` invoca `tools/build-guests.py`, que ejecuta:

```bash
rustc --edition 2021 -O \
  --target x86_64-unknown-none \
  -C panic=abort \
  -C relocation-model=static \
  -C link-arg=--no-pie \
  -C link-arg=--gc-sections \
  -C link-arg=-Tuserland/guest.ld \
  -C link-arg=--build-id=none \
  -o rust_hello.elf userland/guests/rust_hello.rs
```

El resultado se embebe en el kernel mediante `include_bytes!` y se ejecuta en
el `selftest` de T6.2.

## Contrato del guest

`_start` recibe en `rdi` el puntero a `MeridianGuestInfo` de la ABI v1 y
devuelve un `u64` en `rax`. El guest de ejemplo solo usa `puts`; no accede a
puertos, MMIO ni al framebuffer.

```rust
#[no_mangle]
pub unsafe extern "C" fn _start(info: *const GuestInfo) -> u64 {
    if let Some(puts) = (*info).puts {
        puts(b"MERIDIAN RUST OK\n\0".as_ptr());
    }
    0
}
```

## Layout de memoria

Se reutiliza el layout de T6.1:

| Rango | Uso | Permisos |
|---|---|---|
| `0x0800_0000` | Imagen ELF (`PT_LOAD`) | RX / R+NX / RW+NX según segmento |
| `0x0900_0000`–`0x0900_FFFF` | Pila (16 páginas, 64 KiB) | RW+NX |
| `0x0A00_0000`–`0x0A00_FFFF` | Heap inicial (16 páginas, 64 KiB) | RW+NX |

## QA

```bash
tools/build.sh
tests/run-rust-guests.sh
```

`tests/run-rust-guests.sh` exige:

- `T6.1: C/C++ guest tests PASS` (sin regresión del cargador).
- `T6.2: Rust guest ABI v1 ready`.
- `T6.2: Rust guest loaded PASS (entry=0x0000000008000000 ...)`.
- `MERIDIAN RUST OK`.
- `T6.2: Rust guest executed`.
- `T6.2: Rust guest W^X audit PASS`.
- `T6.2: Rust guest tests PASS`.

El runner falla si el kernel hace panic o si aparece cualquier marcador
`T6.1: ... FAIL` / `T6.2: ... FAIL`.

## Limitaciones actuales

- No hay libstd, `alloc`, hilos ni syscalls; el guest corre en ring 0 como los
  guests C/C++ y solo dispone de la ABI v1.
- No se porta `rustc` nativo al SO; se usa el compilador del host.
- El heap de la ABI todavía no tiene un asignador de Rust asociado.
