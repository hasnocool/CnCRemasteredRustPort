// The Win32 / Winsock closure `REDALERT/WSPROTO.CPP` reaches.
//
// The shipped unit includes `function.h` (the umbrella) and `WSProto.h`, which
// pulls `<winsock.h>`, `DynamicVectorClass<T>` and `IPXAddressClass`. None of
// that is this unit's arithmetic: the unit is `WinsockInterfaceClass`'s
// twelve out-of-line members. This header carries only the names those bodies
// spell, with the Win32 widths pinned to the shipped build:
//
//   * `SOCKET` is Win32's 32-bit word (`uint32_t`), `HANDLE`/`HWND` a pointer,
//     `LONG` 32 bits;
//   * the Winsock calls are mapped onto the stub ABI `cnc_wsproto_*`, which is
//     the one socket state both language sides read;
//   * `IPXAddressClass` mirrors `cnc_ipxaddr`'s two array fields -- the unit
//     only takes its size (`sizeof (IPXAddressClass)` is ten bytes, the
//     `memcpy` in `WriteTo`);
//   * `DynamicVectorClass<WinsockBufferType *>` is de-templated to
//     `PacketList`, the four reached members over fixed storage, the same
//     bound and shift-down `Delete` the C++ stub carries;
//   * `assert` is compiled out, as the shipped release build (`NDEBUG`) does.
#ifndef WSPROTOSTUB_H
#define WSPROTOSTUB_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>

typedef uint32_t SOCKET;
typedef void *HANDLE;
typedef void *HWND;
typedef unsigned int UINT;
typedef int32_t LONG;
typedef int32_t LRESULT;
typedef char *LPSTR;

#define INVALID_SOCKET ((SOCKET)0xFFFFFFFFu)
#define INVALID_HANDLE_VALUE ((HANDLE)(intptr_t)-1)
#define SOCKET_ERROR (-1)
#define FD_READ 0x01
#define FD_WRITE 0x02
#define SOL_SOCKET 0xFFFF
#define SO_ERROR 0x1007
#define SO_RCVBUF 0x1002
#define SO_SNDBUF 0x1001

/* `WSADATA`'s shipped layout, wide enough for `Init`'s version check. */
struct WSADATA {
	uint16_t wVersion;
	uint16_t wHighVersion;
	char szDescription[257];
	char szSystemStatus[129];
	uint16_t iMaxSockets;
	uint16_t iMaxUdpDg;
	char *lpVendorInfo;
};
typedef struct WSADATA WSADATA;

/* `IPXADDR.H:50-100`'s data fields; the unit takes only `sizeof`. */
class IPXAddressClass {
	public:
		unsigned char NetworkNumber[4];
		unsigned char NodeAddress[6];
};

/* `WSPROTO.H`'s packet record, verbatim. */
typedef struct tWinsockBufferType {
	unsigned char Address[64];
	int BufferLen;
	bool IsBroadcast;
	unsigned char Buffer[1024];
} WinsockBufferType;

/* `DynamicVectorClass<WinsockBufferType *>`'s four reached members. */
class PacketList {
	public:
		PacketList(void) : ActiveCount(0) {}

		int Count(void) const { return ActiveCount; }

		int Add(WinsockBufferType *const & object) {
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

		WinsockBufferType *& operator[](int index) { return Items[index]; }
		WinsockBufferType *const & operator[](int index) const { return Items[index]; }

	private:
		enum { CAPACITY = 64 };
		WinsockBufferType *Items[CAPACITY];
		int ActiveCount;
};

/* The `function.h` names the unit's live lines reach. */
class KeyboardClass {
	public:
		unsigned short Check(void);
};

extern KeyboardClass *Keyboard;
extern HWND MainWindow;

void WWDebugString(char *string);
void OutputDebugString(char *string);
LRESULT SendMessage(HWND window, UINT message, UINT wParam, LONG lParam);

/* The winsock calls the unit names. The bodies are the Rust stub's, so the two
** sides of the differential harness read one socket state. */
#ifdef __cplusplus
extern "C" {
#endif
int cnc_wsproto_wsa_startup(uint16_t version, void *data);
int cnc_wsproto_wsa_cleanup(void);
int cnc_wsproto_wsa_async_select(uint32_t socket, void *window,
                                 unsigned int message, int32_t events);
int cnc_wsproto_wsa_cancel_async_request(void *request);
int cnc_wsproto_closesocket(uint32_t socket);
int cnc_wsproto_setsockopt(uint32_t socket, int level, int optname,
                           const char *optval, int optlen);
int cnc_wsproto_getsockopt(uint32_t socket, int level, int optname,
                           char *optval, int *optlen);
int cnc_wsproto_last_error(void);
void cnc_wsproto_stub_note_keyboard_check(void);
void cnc_wsproto_stub_note_send_message(void);
#ifdef __cplusplus
}
#endif

/* The shipped calls, spelled as `<winsock.h>` spells them. */
#define WSAStartup cnc_wsproto_wsa_startup
#define WSACleanup cnc_wsproto_wsa_cleanup
#define WSAAsyncSelect cnc_wsproto_wsa_async_select
#define WSACancelAsyncRequest cnc_wsproto_wsa_cancel_async_request
#define closesocket cnc_wsproto_closesocket
#define setsockopt cnc_wsproto_setsockopt
#define getsockopt cnc_wsproto_getsockopt
#define GetLastError cnc_wsproto_last_error
#define assert(expression) ((void)0)

#endif
