/* Guest C de T6.1: se ejecuta dentro de Meridian en QEMU/OVMF. */
#include "meridian.h"

void _start(const MeridianGuestInfo *info) {
    meridian_puts(info, "MERIDIAN C OK\n");
    meridian_puts(info, "T6.1: C guest executed\n");
}
