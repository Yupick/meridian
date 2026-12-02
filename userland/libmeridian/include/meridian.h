/* meridian.h — ABI v1 para guests C/C++ freestanding de Meridian.
 *
 * Los guests se enlazan en 0x0800_0000, no usan libc y reciben un único
 * puntero a `MeridianGuestInfo`. Las llamadas `putc`/`puts` son funciones del
 * kernel: el guest no accede directamente a puertos ni al framebuffer.
 */
#ifndef MERIDIAN_GUEST_H
#define MERIDIAN_GUEST_H

#include <stddef.h>
#include <stdint.h>

#define MERIDIAN_GUEST_ABI_VERSION 1u

#ifdef __cplusplus
extern "C" {
#endif

typedef struct MeridianGuestInfo {
    uint32_t version;
    uint32_t reserved;
    void (*putc)(unsigned char byte);
    void (*puts)(const char *text);
    unsigned char *heap_base;
    size_t heap_len;
} MeridianGuestInfo;

void meridian_putc(const MeridianGuestInfo *info, unsigned char byte);
void meridian_puts(const MeridianGuestInfo *info, const char *text);

#ifdef __cplusplus
}
#endif

#endif
