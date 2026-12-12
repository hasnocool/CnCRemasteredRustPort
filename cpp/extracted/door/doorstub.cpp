#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// `Frame`'s storage: `JSHELL.H` declares it and the game's modules share it.
#include "doorstub.h"

cnc_long Frame = 0;
