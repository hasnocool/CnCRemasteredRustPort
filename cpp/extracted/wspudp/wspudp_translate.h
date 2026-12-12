#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The translation-unit view of the `WSPUDP` closure.
//
// `cpp2rust` has no template or virtual-dispatch support, so the shipped class
// hierarchy is de-virtualized here: `UDPInterfaceClass` is one concrete class
// with the reached `WinsockInterfaceClass` members flattened into it and one
// implementation per method the shipped file defines. The bodies in
// `wspudp_translate.cpp` are the shipped bodies, with four mechanical
// adaptations:
//
//   1. the Winsock calls are mapped onto the stub ABI `cnc_wspudp_*`, which is
//      the one socket state both language sides read;
//   2. `sscanf("%hhu.%hhu.%hhu.%hhu")` becomes the fixed-arity parser
//      `cnc_wspudp_scan_ip`, because the translator has no varargs calling
//      convention for the scan set;
//   3. `memcmp` becomes `cnc_wspudp_memcmp`, because the libc shim does not
//      carry `memcmp`;
//   4. `assert` is compiled out, as the shipped release build (`NDEBUG`) does.
//
// `WSPUDP.H` uses `DynamicVectorClass<T>`; the concrete lists below are its
// four reached members over fixed storage of 64 entries -- the same bound and
// shift-down `Delete` the C++ stub carries.
#ifndef WSPUDP_TRANSLATE_H
#define WSPUDP_TRANSLATE_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>

#define WS_RECEIVE_BUFFER_LEN 1024
#define WM_UDPASYNCEVENT (0x0400 + 116)

typedef uint32_t SOCKET;
typedef int32_t LONG;
typedef int32_t LRESULT;
typedef unsigned int UINT;
typedef void *HWND;
typedef char *LPSTR;
typedef unsigned short u_short;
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

#define WSAGETSELECTEVENT(lParam) ((unsigned short)((uint32_t)(lParam) & 0xFFFFu))
#define WSAGETSELECTERROR(lParam) ((unsigned short)(((uint32_t)(lParam) >> 16) & 0xFFFFu))

typedef enum tProtocolEnum {
	PROTOCOL_NONE,
	PROTOCOL_IPX,
	PROTOCOL_UDP
} ProtocolEnum;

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

/* The stub ABI: one socket state for both language sides. */
extern "C" {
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
int cnc_wspudp_scan_ip(char const *source, char const *format,
                       unsigned char *a, unsigned char *b,
                       unsigned char *c, unsigned char *d);
int cnc_wspudp_memcmp(void const *a, void const *b, size_t n);
}

#define socket cnc_wspudp_socket
#define closesocket cnc_wspudp_closesocket
#define bind cnc_wspudp_bind
#define setsockopt cnc_wspudp_setsockopt
#define getsockopt cnc_wspudp_getsockopt
#define gethostname cnc_wspudp_gethostname
#define gethostbyname cnc_wspudp_gethostbyname
#define recvfrom cnc_wspudp_recvfrom
#define sendto cnc_wspudp_sendto
#define WSAGetLastError cnc_wspudp_last_error
#define htons cnc_wspudp_htons
#define htonl cnc_wspudp_htonl
#define sscanf cnc_wspudp_scan_ip
#define memcmp cnc_wspudp_memcmp
#define assert(expression) ((void)0)

/* `WSPROTO.H:143`, verbatim. */
typedef struct tWinsockBufferType {
	unsigned char Address[64];
	int BufferLen;
	bool IsBroadcast;
	unsigned char Buffer[1024];
} WinsockBufferType;

class AddressList {
	public:
		AddressList(void) : ActiveCount(0) {}
		int Count(void) const { return ActiveCount; }
		int Add(unsigned char *const & object) {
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
		unsigned char *& operator[](int index) { return Items[index]; }

	private:
		unsigned char *Items[64];
		int ActiveCount;
};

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

	private:
		WinsockBufferType *Items[64];
		int ActiveCount;
};

/* `WSPUDP.CPP`'s two globals of the object model. */
class KeyboardClass {
	public:
		unsigned short Check(void);
};

extern KeyboardClass *Keyboard;
extern HWND MainWindow;
extern int32_t PlanetWestwoodPortNumber;

void WWDebugString(char *string);
void OutputDebugString(char *string);
LRESULT SendMessage(HWND window, UINT message, UINT wParam, LONG lParam);

class UDPInterfaceClass {
	public:
		UDPInterfaceClass(void);
		~UDPInterfaceClass(void);

		cnc_long Message_Handler(HWND window, UINT message, UINT wParam, LONG lParam);
		bool Open_Socket(SOCKET socketnum);
		void Set_Broadcast_Address(void *address);
		void Broadcast(void *buffer, int buffer_len);

		ProtocolEnum Get_Protocol(void) { return PROTOCOL_UDP; }
		int Protocol_Event_Message(void) { return WM_UDPASYNCEVENT; }

		bool Init(void);
		void Close(void);
		void Close_Socket(void);
		bool Set_Socket_Options(void);
		void Clear_Socket_Error(SOCKET socket);

	private:
		AddressList BroadcastAddresses;
		AddressList LocalAddresses;
		PacketList InBuffers;
		PacketList OutBuffers;
		bool WinsockInitialised;
		SOCKET Socket;
		unsigned char ReceiveBuffer[WS_RECEIVE_BUFFER_LEN];
};

#endif
