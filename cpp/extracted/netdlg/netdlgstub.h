#ifndef NETDLGSTUB_H
#define NETDLGSTUB_H

// The two types the live stub definitions name. Both reach the unit only as
// pointers that are never dereferenced (`Process_Global_Packet` ignores both
// arguments), so forward declarations are the whole closure:
//
//   * `GlobalPacketType` -- `SESSION.H:339`, `typedef struct GlobalPacketType
//     { ... } GlobalPacketType;` (the Global Channel packet).
//   * `IPXAddressClass` -- `IPXADDR.H:50`, the IPX address class.
//
// Measured: `tools/measure_units.py --defines shipped` reports the unit's
// `*Class` set as exactly {IPXAddressClass}.
struct GlobalPacketType;
class IPXAddressClass;

#endif
