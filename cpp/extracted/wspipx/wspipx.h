// The closure `WSPIPX.CPP` needs from the object model and from Winsock/IPX.
//
// `REDALERT/WSPIPX.CPP` includes `function.h`, the umbrella that pulls in the
// whole game, then `WSPIPX.H` (which includes `WSPROTO.H` and `<wsipx.h>` /
// `WSNWLINK.H`), then `IPXADDR.H`. Measured with
// `tools/measure_units.py --defines shipped`, the unit is 172 own live lines
// whose class set is `['IPXAddressClass', 'IPXInterfaceClass',
// 'WinsockInterfaceClass']`:
//
//   * `IPXInterfaceClass` is the module itself (`WSPIPX.H:52`).
//   * `WinsockInterfaceClass` is its base (`WSPROTO.H:70`). The live unit
//     reaches `WinsockInitialised`, `Socket`, `ReceiveBuffer`, `InBuffers`,
//     `OutBuffers`, and four members: `Init`, `Close_Socket`,
//     `Set_Socket_Options`, `Clear_Socket_Error`. The base's virtual table is
//     not reached by any live line, so the closure is de-virtualized: the base
//     is flattened into `IPXInterfaceClass` as plain fields and members.
//   * `WinsockBufferType` (`WSPROTO.H:143`) -- the packet record the two
//     queues carry.
//   * `IPXAddressClass` (`IPXADDR.H:51`) -- `Set_Address` and `Get_Address`
//     are the two members this unit reaches; their shipped bodies are in
//     `IPXADDR.CPP:176` and `:236`. They are the packet's first ten bytes:
//     a 4-byte network number followed by a 6-byte node.
//   * `DynamicVectorClass<T>` (`VECTOR.H:129`) -- only `Count`, `Add`,
//     `Delete(int)` and `operator[]`, over `WinsockBufferType *`. The shipped
//     vector grows from free store; the stub is fixed storage of 64 entries,
//     the same bound the wspudp extraction carries and one the harness never
//     crosses.
//   * Winsock 1.0 / NWLink: the IPX socket calls, `SOCKADDR_IPX`,
//     `IPX_ADDRESS_DATA` and the constants the unit names. The functions are
//     declared here and defined by the Rust stub crate (`cnc_wspipx`) so the
//     C++ and Rust sides of the differential harness read one socket state.
//   * `OutputDebugString` -- the failure-report side effect `Open_Socket`
//     performs and observes.
//
// Win32 widths are pinned: `SOCKET` is `unsigned int` (32 bits), the shipped
// `unsigned long` socket option word is `uint32_t`, `LONG`/`LRESULT` are
// `int32_t`, and `WSAGETSELECTEVENT`/`ERROR` take `lParam`'s low/high 16 bits.
//
// Vendor spellings kept: `SOCKADDR_IPX`'s arrays are `char` in `<wsipx.h>`.
// They are `unsigned char` here so the byte copies stay unsigned end to end;
// the layout is identical (2 + 4 + 6 + 2, alignment 2, sizeof 14).
#ifndef WSPIPX_H
#define WSPIPX_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>

/* `WSProto.h`'s constants. */
#define WINSOCK_MINOR_VER 1
#define WINSOCK_MAJOR_VER 1
#define WS_RECEIVE_BUFFER_LEN 1024
#define SOCKET_BUFFER_SIZE (1024 * 128)

#define WM_IPXASYNCEVENT (0x0400 + 115)

typedef enum tProtocolEnum {
	PROTOCOL_NONE,
	PROTOCOL_IPX,
	PROTOCOL_UDP
} ProtocolEnum;

/* `winsock.h` / `wsipx.h` / `wsnwlink.h`'s scalar types and constants. */
typedef uint32_t SOCKET;
typedef int32_t LONG;
typedef int32_t LRESULT;
typedef unsigned int UINT;
typedef void *HWND;
typedef char *LPSTR;
typedef unsigned short u_short;
typedef unsigned int u_int;
typedef unsigned long u_long;

typedef unsigned char NetNumType[4];
typedef unsigned char NetNodeType[6];

#define INVALID_SOCKET ((SOCKET)0xFFFFFFFFu)
#define SOCKET_ERROR (-1)
#define AF_IPX 6
#define AF_NS 6
#define SOCK_DGRAM 2
#define NSPROTO_IPX 1000
#define SOL_SOCKET 0xFFFF
#define SO_BROADCAST 0x0020
#define SO_ERROR 0x1007
#define SO_RCVBUF 0x1002
#define SO_SNDBUF 0x1001
#define IPX_PTYPE 0x4000
#define IPX_FILTERPTYPE 0x4001
#define IPX_ADDRESS 0x4007
#define FD_READ 0x01
#define FD_WRITE 0x02
#define WSAEWOULDBLOCK 10035

/* `LOWORD`/`HIWORD` over `lParam`, Win32's 32-bit pack. */
#define WSAGETSELECTEVENT(lParam) ((unsigned short)((uint32_t)(lParam) & 0xFFFFu))
#define WSAGETSELECTERROR(lParam) ((unsigned short)(((uint32_t)(lParam) >> 16) & 0xFFFFu))

/* `<wsipx.h>`'s address record. */
struct sockaddr {
	unsigned short sa_family;
	char sa_data[12];
};

typedef struct sockaddr SOCKADDR;
typedef struct sockaddr *LPSOCKADDR;

struct SOCKADDR_IPX {
	int16_t sa_family;
	unsigned char sa_netnum[4];
	unsigned char sa_nodenum[6];
	uint16_t sa_socket;
};

/* `WSNWLINK.H:138`'s adapter record, at its Win32 widths. */
struct IPX_ADDRESS_DATA {
	int32_t adapternum;
	unsigned char netnum[4];
	unsigned char nodenum[6];
	unsigned char wan;
	unsigned char status;
	int32_t maxpkt;
	uint32_t linkspeed;
};

typedef struct IPX_ADDRESS_DATA IPX_ADDRESS_DATA;

/* The winsock/IPX calls the unit names. The bodies are the Rust stub's, so the
** two sides of the differential harness read one socket state. */
#ifdef __cplusplus
extern "C" {
#endif
uint32_t cnc_wspipx_socket(int domain, int type, int protocol);
int cnc_wspipx_closesocket(uint32_t socket);
int cnc_wspipx_bind(uint32_t socket, void const *name, int namelen);
int cnc_wspipx_setsockopt(uint32_t socket, int level, int optname,
                          void const *optval, int optlen);
int cnc_wspipx_getsockopt(uint32_t socket, int level, int optname,
                          void *optval, int *optlen);
int cnc_wspipx_recvfrom(uint32_t socket, char *buf, int len, int flags,
                        void *from, int *fromlen);
int cnc_wspipx_sendto(uint32_t socket, char const *buf, int len, int flags,
                      void const *to, int tolen);
int cnc_wspipx_last_error(void);
int cnc_wspipx_wsa_startup(uint16_t version, void *data);
int cnc_wspipx_wsa_cleanup(void);
uint16_t cnc_wspipx_htons(uint16_t value);
int cnc_wspipx_memcmp(void const *a, void const *b, size_t n);
#ifdef __cplusplus
}
#endif

/* `WSPROTO.H:143`'s packet record, verbatim. */
typedef struct tWinsockBufferType {
	unsigned char Address[64];
	int BufferLen;
	bool IsBroadcast;
	unsigned char Buffer[1024];
} WinsockBufferType;

/* `DynamicVectorClass<WinsockBufferType *>`'s four reached members, over
** fixed storage. */
class PacketList {
	public:
		PacketList(void) : ActiveCount(0) {}

		int Count(void) const { return ActiveCount; }

		int Add(WinsockBufferType *const & object) {
			if (ActiveCount >= 64) return 0;
			Items[ActiveCount++] = object;
			return 1;
		}

		int Delete(int index) {
			if (index < 0 || index >= ActiveCount) return 0;
			for (int i = index; i < ActiveCount - 1; i++) {
				Items[i] = Items[i + 1];
			}
			ActiveCount--;
			return 1;
		}

		WinsockBufferType *& operator[](int index) { return Items[index]; }
		WinsockBufferType *const & operator[](int index) const { return Items[index]; }

	private:
		WinsockBufferType *Items[64];
		int ActiveCount;
};

/* `IPXADDR.H:51`'s utility class; the two reached members. */
class IPXAddressClass {
	public:
		void Set_Address(NetNumType net, NetNodeType node);
		void Get_Address(NetNumType net, NetNodeType node);

	private:
		NetNumType NetworkNumber;
		NetNodeType NodeAddress;
};

/* `WSPROTO.H:70`'s base, de-virtualized and flattened into the derived class
** below; the four members the unit reaches are declared there. */
class IPXInterfaceClass {
	public:
		IPXInterfaceClass(void);

		bool Get_Network_Card_Address(int card_number, SOCKADDR_IPX *addr);
		long Message_Handler(HWND window, UINT message, UINT wParam, LONG lParam);
		bool Open_Socket(SOCKET socketnum);

		ProtocolEnum Get_Protocol(void) { return PROTOCOL_IPX; }
		int Protocol_Event_Message(void) { return WM_IPXASYNCEVENT; }

		bool Init(void);
		void Close_Socket(void);
		bool Set_Socket_Options(void);
		void Clear_Socket_Error(SOCKET socket);

	private:
		/* Base fields, in the shipped base's order. */
		PacketList InBuffers;
		PacketList OutBuffers;
		bool WinsockInitialised;
		SOCKET Socket;
		unsigned char ReceiveBuffer[WS_RECEIVE_BUFFER_LEN];

		/* `WSPIPX.H`'s own fields. */
		unsigned char BroadcastNet[4];
		unsigned char BroadcastNode[6];
		unsigned char MyNode[6];
		SOCKET IPXSocketNumber;
};

/* `EXTERNS.H`'s debug sink; the failure-report side effect. */
void OutputDebugString(char *string);

#endif
