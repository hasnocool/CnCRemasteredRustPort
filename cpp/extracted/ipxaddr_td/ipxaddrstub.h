// The closure `TIBERIANDAWN/IPXADDR.CPP` needs from the object model.
//
// Measured: the unit is 127 own live lines and its only class is
// `IPXAddressClass`. The class is plain data (`IPXADDR.H:50-100`): two array
// fields, no base, no virtual function, no global. Everything the live lines
// touch beyond that is the C library's `memcpy`/`memset`/`memcmp`, so the only
// thing the extracted unit needs from outside is the address vocabulary of
// `IPX.H`:
//
//   * `NetNumType` is `unsigned char[4]`, `NetNodeType` is `unsigned char[6]`
//     (`IPX.H:41-42`), and
//   * `IPXHeaderType` is the IPX packet header (`IPX.H:51-62`); the unit reads
//     its two Source fields and writes its two Dest fields.
//
// The Tiberian Dawn source reaches the header through `function.h` and
// `tcpip.h`; the former is the umbrella, and the latter's `Winsock`,
// `UseVirtualSubnetServer` and `PlanetWestwoodIsHost` appear only inside the
// `VIRTUAL_SUBNET_SERVER` branch, which the shipped define set compiles out.
// That branch is kept in the source as the shipped shape, but nothing in it is
// translated.
#ifndef IPXADDRSTUB_H
#define IPXADDRSTUB_H

typedef unsigned char NetNumType[4];
typedef unsigned char NetNodeType[6];

typedef struct IPXHEADER {
	unsigned short CheckSum;
	unsigned short Length;
	unsigned char TransportControl;
	unsigned char PacketType;
	unsigned char DestNetworkNumber[4];
	unsigned char DestNetworkNode[6];
	unsigned short DestNetworkSocket;
	unsigned char SourceNetworkNumber[4];
	unsigned char SourceNetworkNode[6];
	unsigned short SourceNetworkSocket;
} IPXHeaderType;

#endif
