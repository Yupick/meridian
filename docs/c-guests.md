# Guests C/C++ freestanding (T6.1)

T6.1 incorpora al kernel un cargador de ejecutables ELF64 y una ABI mínima para
ejecutar programas compilados en C y C++ dentro de Meridian. Los guests corren
en QEMU/OVMF sobre un espacio de direcciones propio y usan el cargador como
frontera de validación y de permisos.

## Alcance

- Compilación **en el host** con `gcc`/`g++` en modo freestanding. No se enlaza
  libc, libstdc++, excepciones, RTTI ni el runtime de C++.
- Ejecución **dentro de Meridian**: el kernel valida el ELF, copia sus segmentos,
  mapea texto RX, rodata R+NX y datos/bss RW+NX, y salta al `_start`.
- ABI v1 con salida por `putc`/`puts` implementados por el kernel sobre COM1.
- El port nativo de Clang/LLVM al SO no forma parte de esta entrega: el entorno
  de desarrollo no dispone de `clang` y el alcance de Fase 6 se cubre compilando
  la herramienta en Ubuntu y ejecutando el artefacto dentro de Meridian. Esta
  limitación sigue el riesgo R3 del plan.

## Estructura

```
userland/guest.ld                       linker script (base 0x0800_0000)
userland/libmeridian/include/meridian.h ABI v1 para C/C++
userland/libmeridian/runtime.c          helpers putc/puts
userland/guests/c_hello.c               guest C de ejemplo
userland/guests/cpp_hello.cpp           guest C++ de ejemplo
tools/build-guests.py                   compilación freestanding
kernel/guest/mod.rs                     parser ELF, cargador, ABI y wrapper
kernel/guest/selftest.rs                pruebas y marcadores T6.1
tests/run-c-guests.sh                   QA de integración en QEMU
```

## ABI v1

El kernel entrega en `rdi` un puntero a `MeridianGuestInfo`:

```c
typedef struct MeridianGuestInfo {
    uint32_t version;          /* MERIDIAN_GUEST_ABI_VERSION = 1 */
    uint32_t reserved;
    void (*putc)(unsigned char byte);
    void (*puts)(const char *text);
    unsigned char *heap_base;  /* 0x0A00_0000 */
    size_t heap_len;           /* 64 KiB */
} MeridianGuestInfo;
```

`meridian_puts` no requiere NUL dentro del límite: el kernel corta la lectura a
4096 bytes. El guest no accede a puertos, MMIO ni al framebuffer; toda salida
pasa por las funciones del kernel.

## Layout de memoria

| Rango | Uso | Permisos |
|---|---|---|
| `0x0800_0000` | Imagen ELF (`PT_LOAD`) | RX / R+NX / RW+NX según segmento |
| `0x0900_0000`–`0x0900_FFFF` | Pila (16 páginas, 64 KiB) | RW+NX |
| `0x0A00_0000`–`0x0A00_FFFF` | Heap inicial (16 páginas, 64 KiB) | RW+NX |

El cargador crea un PML4 propio copiando el mapeo de kernel para `0..4 GiB`, de
modo que el wrapper, las tablas y las funciones `putc`/`puts` siguen siendo
accesibles durante la llamada. Las páginas de la imagen se escriben por la
ventana identidad del kernel antes de activar el espacio del guest; después se
aplican los permisos finales y se audita que no exista ninguna página RWX.

## Compilación y ejecución

```bash
tools/build.sh                 # compila kernel y guests, firma e imagen
tests/run-c-guests.sh          # QA T6.1 completo en QEMU/OVMF
```

También se puede compilar solo los guests:

```bash
python3 tools/build-guests.py /tmp/meridian-guests
```

Los ELF resultantes son `ET_EXEC`, `EM_X86_64`, sin PIE ni relocaciones
dinámicas. El linker script alinea cada sección a 4096 bytes para que el
cargador pueda aplicar W^X por segmento.

## Marcadores de QA

`tests/run-c-guests.sh` exige, entre otros:

- `T6.1: guest ABI v1 ready`
- `T6.1: C guest loaded PASS (entry=0x0000000008000000 ...)`
- `MERIDIAN C OK`
- `T6.1: C++ guest loaded PASS (entry=0x0000000008000000 ...)`
- `MERIDIAN CPP OK`
- `T6.1: invalid guest rejected PASS`
- `T6.1: guest W^X audit PASS`
- `T6.1: C/C++ guest tests PASS`

El runner falla si el kernel hace panic o si aparece cualquier marcador
`T6.1: ... FAIL`.

## Limitaciones actuales

- Los guests corren en ring 0 y no disponen todavía de syscalls, scheduler ni
  aislamiento de usuario; la frontera actual es la validación del ELF y W^X.
- No hay `malloc`; el heap se entrega en la ABI para futuros runtimes.
- C++ se compila sin libstdc++, excepciones ni RTTI.
- La compilación se hace en el host. Llevar Clang/LLVM o `rustc` nativos al SO
  queda para una tarea posterior si se mantiene el objetivo de autohospedaje.
