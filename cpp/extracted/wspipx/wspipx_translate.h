// The translation-unit view of the `WSPIPX` closure.
//
// `cpp2rust` has no template or virtual-dispatch support, so the shipped class
// hierarchy is de-virtualized in `wspipx.h`: `IPXInterfaceClass` is one
// concrete class with the reached `WinsockInterfaceClass` members flattened in
// and one implementation per method the shipped file defines. The bodies in
// `wspipx_translate.cpp` are the shipped bodies, with these mechanical
// adaptations:
//
//   1. the Winsock/IPX calls are mapped onto the stub ABI `cnc_wspipx_*`,
//      which is the one socket state both language sides read;
//   2. `memcmp` becomes `cnc_wspipx_memcmp`, because the libc shim does not
//      carry `memcmp`;
//   3. `assert` is compiled out, as the shipped release build (`NDEBUG`) does;
//   4. `Init` uses a stack `WSADATA` instead of the shipped
//      `new char[sizeof(WSADATA) + 1024]` workaround, which exists only for
//      BoundsChecker and is not behaviour.
#ifndef WSPIPX_TRANSLATE_H
#define WSPIPX_TRANSLATE_H

#include "wspipx.h"

/* The shipped calls, spelled as `<winsock.h>` / `<wsipx.h>` spell them. */
#define socket cnc_wspipx_socket
#define closesocket cnc_wspipx_closesocket
#define bind cnc_wspipx_bind
#define setsockopt cnc_wspipx_setsockopt
#define getsockopt cnc_wspipx_getsockopt
#define recvfrom cnc_wspipx_recvfrom
#define sendto cnc_wspipx_sendto
#define WSAGetLastError cnc_wspipx_last_error
#define htons cnc_wspipx_htons
#define memcmp cnc_wspipx_memcmp
#define assert(expression) ((void)0)

#endif
