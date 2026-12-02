/* userland/guest.ld — enlaza guests freestanding en una VA fija de Meridian.
 *
 * El cargador del kernel exige ET_EXEC, sin PIE ni relocaciones dinámicas. Cada
 * sección se alinea a página para que el loader pueda aplicar W^X por segmento.
 */
ENTRY(_start)

SECTIONS
{
    . = 0x08000000;

    .text : ALIGN(4096) {
        KEEP(*(.text._start))
        *(.text .text.*)
    }

    .rodata : ALIGN(4096) {
        *(.rodata .rodata.*)
    }

    .data : ALIGN(4096) {
        *(.data .data.*)
    }

    .bss : ALIGN(4096) {
        *(.bss .bss.*)
        *(COMMON)
    }

    /DISCARD/ : {
        *(.comment)
        *(.note .note.*)
        *(.eh_frame .eh_frame_hdr)
        *(.gcc_except_table .gcc_except_table.*)
        *(.got .got.plt)
        *(.interp)
        *(.dynamic)
        *(.dynsym)
        *(.dynstr)
        *(.hash)
        *(.gnu.hash)
    }
}
