#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `wspudp.cpp` needs from the object model and from Winsock.
//
// `REDALERT/WSPUDP.CPP` includes `function.h`, the umbrella that pulls in the
// whole game, plus `<winsock.h>` through `WSPROTO.H`. Measured with
// `tools/measure_units.py --defines shipped`, the unit is 136 own live lines
// whose class set is `['UDPInterfaceClass', 'WinsockInterfaceClass']`:
//
//   * `UDPInterfaceClass` is the module itself (`WSPUDP.H:41`).
//   * `WinsockInterfaceClass` is its base (`WSPROTO.H:70`). This unit reaches
//     only `WinsockInitialised`, `Socket`, `ReceiveBuffer`, `InBuffers`,
//     `OutBuffers`, and the five members `Init`, `Close`, `Close_Socket`,
//     `Set_Socket_Options`, `Clear_Socket_Error`. The base's virtual table is
//     not reached by any live line, so the closure is de-virtualized: the base
//     is a plain class with exactly those members.
//   * `WinsockBufferType` (`WSPROTO.H:143`) -- the packet header/body the two
//     queues carry.
//   * `DynamicVectorClass<T>` (`VECTOR.H:129`) -- only `Count`, `Add`,
//     `Delete(int)` and `operator[]`, over two pointer element types. The
//     shipped vector grows from free store; the stub is fixed storage of 64
//     entries, which is the bound the harness never crosses.
//   * Winsock 1.0: the socket calls and constants the unit names. The functions
//     are declared here and defined by the Rust stub crate (`cnc_wspudp`) so
//     the C++ and Rust sides of the differential harness read one socket state.
//   * `Keyboard->Check()`, `SendMessage`, `OutputDebugString`, `WWDebugString`
//     -- side effects `Broadcast` performs and observes.
//
// Win32 widths are pinned: `SOCKET` is `unsigned int` (32 bits), the shipped
// `unsigned long` address word is `uint32_t`, `LONG`/`LRESULT` are `int32_t`,
// and `WSAGETSELECTEVENT`/`ERROR` take `lParam`'s low/high 16 bits.
#ifndef WSPUDPSTUB_H
#define WSPUDPSTUB_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>

/* `WSProto.h`'s constants. */
#define WINSOCK_MINOR_VER 1
#define WINSOCK_MAJOR_VER 1
#define WS_RECEIVE_BUFFER_LEN 1024
#define SOCKET_BUFFER_SIZE (1024 * 128)
#define PLANET_WESTWOOD_HANDLE_MAX 20

#define WM_IPXASYNCEVENT (0x0400 + 115)
#define WM_UDPASYNCEVENT (0x0400 + 116)

typedef enum tProtocolEnum {
	PROTOCOL_NONE,
	PROTOCOL_IPX,
	PROTOCOL_UDP
} ProtocolEnum;

/* `winsock.h`'s scalar types and socket constants, Win32 widths. */
typedef uint32_t SOCKET;
typedef int32_t LONG;
typedef int32_t LRESULT;
typedef unsigned int UINT;
typedef void *HWND;
typedef char *LPSTR;
typedef unsigned short u_short;
typedef unsigned int u_int;
typedef cnc_ulong u_long;

#define INVALID_SOCKET ((SOCKET)0xFFFFFFFFu)
#define SOCKET_ERROR (-1)
#define AF_INET 2
#define SOCK_DGRAM 2
#define INADDR_ANY 0u
#define SOL_SOCKET 0xFFFF
#define SO_LINGER 0x0080
#define SO_BROADCAST 0x0020
#define SO_ERROR 0x1007
#define FD_READ 0x01
#define FD_WRITE 0x02
#define WSAEWOULDBLOCK 10035

/* `LOWORD`/`HIWORD` over `lParam`, Win32's 32-bit pack. */
#define WSAGETSELECTEVENT(lParam) ((unsigned short)((uint32_t)(lParam) & 0xFFFFu))
#define WSAGETSELECTERROR(lParam) ((unsigned short)(((uint32_t)(lParam) >> 16) & 0xFFFFu))

struct in_addr {
	uint32_t s_addr;
};

struct sockaddr {
	unsigned short sa_family;
	char sa_data[14];
};

struct sockaddr_in {
	unsigned short sin_family;
	unsigned short sin_port;
	struct in_addr sin_addr;
	char sin_zero[8];
};

typedef struct sockaddr *LPSOCKADDR;

struct hostent {
	char *h_name;
	char **h_aliases;
	short h_addrtype;
	short h_length;
	char **h_addr_list;
};

struct linger {
	unsigned short l_onoff;
	unsigned short l_linger;
};

typedef struct linger LINGER;

/* The winsock calls the unit names. The bodies are the Rust stub's, so the two
** sides of the differential harness read one socket state. */
#ifdef __cplusplus
extern "C" {
#endif
uint32_t cnc_wspudp_socket(int domain, int type, int protocol);
int cnc_wspudp_closesocket(uint32_t socket);
int cnc_wspudp_bind(uint32_t socket, void const *name, int namelen);
int cnc_wspudp_setsockopt(uint32_t socket, int level, int optname,
                          void const *optval, int optlen);
int cnc_wspudp_getsockopt(uint32_t socket, int level, int optname,
                          void *optval, int *optlen);
int cnc_wspudp_gethostname(char *name, int namelen);
struct hostent *cnc_wspudp_gethostbyname(char const *name);
int cnc_wspudp_recvfrom(uint32_t socket, char *buf, int len, int flags,
                        void *from, int *fromlen);
int cnc_wspudp_sendto(uint32_t socket, char const *buf, int len, int flags,
                      void const *to, int tolen);
int cnc_wspudp_last_error(void);
int cnc_wspudp_wsa_startup(uint16_t version, void *data);
int cnc_wspudp_wsa_cleanup(void);
uint16_t cnc_wspudp_htons(uint16_t value);
uint32_t cnc_wspudp_htonl(uint32_t value);
/* The C++ stub's two side effects report into the Rust stub's counters, so the
** differential harness sees one number per language side. */
void cnc_wspudp_stub_note_keyboard_check(void);
void cnc_wspudp_stub_note_send_message(void);
#ifdef __cplusplus
}
#endif

/* The shipped calls, spelled as `<winsock.h>` spells them. */
inline SOCKET socket(int domain, int type, int protocol)
{
	return (SOCKET)cnc_wspudp_socket(domain, type, protocol);
}
inline int closesocket(SOCKET socket)
{
	return cnc_wspudp_closesocket(socket);
}
inline int bind(SOCKET socket, LPSOCKADDR name, int namelen)
{
	return cnc_wspudp_bind(socket, name, namelen);
}
inline int setsockopt(SOCKET socket, int level, int optname,
                      char const *optval, int optlen)
{
	return cnc_wspudp_setsockopt(socket, level, optname, optval, optlen);
}
inline int getsockopt(SOCKET socket, int level, int optname,
                      char *optval, int *optlen)
{
	return cnc_wspudp_getsockopt(socket, level, optname, optval, optlen);
}
inline int gethostname(char *name, int namelen)
{
	return cnc_wspudp_gethostname(name, namelen);
}
inline struct hostent *gethostbyname(char const *name)
{
	return cnc_wspudp_gethostbyname(name);
}
inline int recvfrom(SOCKET socket, char *buf, int len, int flags,
                    LPSOCKADDR from, int *fromlen)
{
	return cnc_wspudp_recvfrom(socket, buf, len, flags, from, fromlen);
}
inline int sendto(SOCKET socket, char const *buf, int len, int flags,
                  LPSOCKADDR to, int tolen)
{
	return cnc_wspudp_sendto(socket, buf, len, flags, to, tolen);
}
inline int WSAGetLastError(void)
{
	return cnc_wspudp_last_error();
}
inline u_short htons(u_short value)
{
	return cnc_wspudp_htons(value);
}
inline u_long htonl(u_long value)
{
	return (u_long)cnc_wspudp_htonl((uint32_t)value);
}

/* `WSPROTO.H:143`'s packet record, verbatim. */
typedef struct tWinsockBufferType {
	unsigned char Address[64];
	int BufferLen;
	bool IsBroadcast;
	unsigned char Buffer[1024];
} WinsockBufferType;

/* `DynamicVectorClass<T>`'s four reached members, over fixed storage. */
template<class T>
class DynamicVectorClass {
	public:
		DynamicVectorClass(void) : ActiveCount(0) {}

		int Count(void) const { return ActiveCount; }

		int Add(T const & object) {
			if (ActiveCount >= CAPACITY) return 0;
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

		T & operator[](int index) { return Items[index]; }
		T const & operator[](int index) const { return Items[index]; }

	private:
		enum { CAPACITY = 64 };
		T Items[CAPACITY];
		int ActiveCount;
};

/* `WSPROTO.H:70`'s base, de-virtualized to the members this unit reaches. */
class WinsockInterfaceClass {
	public:
		WinsockInterfaceClass(void);
		~WinsockInterfaceClass(void);

		bool Init(void);
		void Close(void);
		void Close_Socket(void);
		bool Set_Socket_Options(void);
		void Clear_Socket_Error(SOCKET socket);

		ProtocolEnum Get_Protocol(void) { return PROTOCOL_NONE; }
		int Protocol_Event_Message(void) { return 0; }

	protected:
		DynamicVectorClass<WinsockBufferType *> InBuffers;
		DynamicVectorClass<WinsockBufferType *> OutBuffers;
		bool WinsockInitialised;
		SOCKET Socket;
		unsigned char ReceiveBuffer[WS_RECEIVE_BUFFER_LEN];
};

/* `EXTERNS.H:450`, `:464`, `WIN32LIB/GBUFFER.H:180`, `KEYBOARD.H`'s wrapper. */
void WWDebugString(char *string);
void OutputDebugString(char *string);
LRESULT SendMessage(HWND window, UINT message, UINT wParam, LONG lParam);

extern HWND MainWindow;
extern LONG PlanetWestwoodPortNumber;

class KeyboardClass {
	public:
		unsigned short Check(void);
};

extern KeyboardClass *Keyboard;

#endif
