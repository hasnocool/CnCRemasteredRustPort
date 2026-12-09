// The closure `utracker.cpp` needs -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/UTRACKER.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured with `tools/measure_units.py --defines
// shipped`: the unit is **57 own live lines** and reaches exactly one
// `*Class`, `UnitTrackerClass`, which is its own class. Nothing from the game
// object model is read: the unit is a `long` array, its counter, and a format
// flag.
//
// The closure is therefore the C library and the byte-order convention:
//
//   * `memset` (`Clear_Unit_Total`) -- `<string.h>`.
//   * `htonl`/`ntohl` (`To_Network_Format`/`To_PC_Format`) -- the Win32
//     spelling is `<winsock.h>`, which `cpp/win32shim` deliberately does not
//     provide because the modules that call the sockets API cannot be
//     migrated. This unit only wants the big-endian convention, which POSIX
//     provides under the same names in `<arpa/inet.h>` (the `field` module's
//     precedent, `tools/prepare_field.py`).
//   * `new`/`delete` -- the shipped constructor allocates `new long[count]`
//     and the destructor frees it.
//
// **The width trap is `long`.** On Win32 it is four bytes, so every total is a
// 32-bit counter and the wire conversion is `htonl`, i.e. four bytes. On this
// 64-bit host `long` is eight bytes, which would silently double the array,
// change `sizeof(long)` in `Clear_Unit_Total`, and make the network format
// eight bytes per entry. The extraction spells the shipped `long` as
// `int32_t` (the same pin `coord_td`, `field` and `txtlabel_td` apply), and
// `tools/prepare_utracker_td.py` asserts the spelling.
#ifndef UTRACKERSTUB_H
#define UTRACKERSTUB_H

#include <arpa/inet.h>
#include <stdint.h>
#include <string.h>

#endif
