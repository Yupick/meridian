/* runtime.c — runtime mínimo compartido por guests C/C++ de Meridian. */
#include "meridian.h"

void meridian_putc(const MeridianGuestInfo *info, unsigned char byte) {
    if (info != NULL && info->putc != NULL) {
        info->putc(byte);
    }
}

void meridian_puts(const MeridianGuestInfo *info, const char *text) {
    if (info != NULL && info->puts != NULL && text != NULL) {
        info->puts(text);
    }
}
