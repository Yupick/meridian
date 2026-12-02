// Guest C++ de T6.1: sin libstdc++, excepciones ni RTTI.
#include "meridian.h"

extern "C" void _start(const MeridianGuestInfo *info) {
    meridian_puts(info, "MERIDIAN CPP OK\n");
    meridian_puts(info, "T6.1: C++ guest executed\n");
}
