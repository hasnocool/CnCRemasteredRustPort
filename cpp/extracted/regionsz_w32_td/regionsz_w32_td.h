#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Closure TIBERIANDAWN/WIN32LIB/REGIONSZ.CPP needs: the shipped unit has no
// includes, so routing is a leading include of this header (as _DIPTABL).
#ifndef REGIONSZ_W32_TD_H
#define REGIONSZ_W32_TD_H
cnc_long Size_Of_Region(int width, int height);
#endif
