// The closure REDALERT/TCPIP.CPP needs from Winsock and Win32.
//
// TCPIP.CPP is live under the shipped defines (WIN32; measured 382 own
// live lines, class TcpipManagerClass) but includes "function.h", the
// umbrella over the whole game, and calls the Winsock API directly.
// This stub carries, flattened to the reached surface with shipped
// spellings and values:
//
//   * the Win32 scalar typedefs the unit and TCPIP.H spell (BOOL, HWND,
//     HANDLE, UINT, LONG), with LONG pinned to 32 bits as shipped;
//   * the Winsock types the bodies touch (SOCKET, WSADATA.wVersion,
//     in_addr/IN_ADDR, sockaddr_in, hostent.h_name/h_addr, LINGER) and
//     the constants they compare against (AF_INET, SOCK_DGRAM,
//     SOL_SOCKET, SO_RCVBUF/SO_SNDBUF/SO_LINGER/SO_ERROR, TCP_NODELAY,
//     FD_READ/FD_WRITE/FD_CONNECT/FD_CLOSE, WSAEWOULDBLOCK,
//     WSAECONNRESET, INADDR_ANY/INADDR_NONE, MAXGETHOSTSTRUCT, WM_USER);
//   * the Winsock entry points the bodies call, as recorders with
//     harness-set results (tcpipstub.cpp, translated with the unit so
//     the Rust side owns the same recorder state): WSAStartup,
//     WSACleanup, WSACancelAsyncRequest, socket, bind, setsockopt,
//     getsockopt, accept, closesocket, WSAAsyncSelect,
//     WSAAsyncGetHostByAddr, WSAAsyncGetHostByName, recvfrom, sendto,
//     WSAGetLastError, inet_addr. htons/htonl/inet_ntoa keep their real
//     byte-order behaviour (deterministic on both sides);
//   * SendMessage and the Keyboard object (Check()) as recorders;
//   * MainWindow and the PlanetWestwood globals TCPIP.H declares
//     (defined in tcpipstub.cpp with the shipped initialisers from
//     INTERNET.CPP:74-76).
#ifndef TCPIPSTUB_H
#define TCPIPSTUB_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <stdlib.h>
#include <stdio.h>

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

typedef int BOOL;
typedef void *HWND;
typedef void *HANDLE;
typedef unsigned int UINT;
typedef int32_t LONG;
typedef char *LPSTR;

#define WM_USER 0x0400

typedef unsigned int SOCKET;
#define INVALID_SOCKET ((SOCKET)~0u)
#define SOCKET_ERROR (-1)

typedef struct in_addr {
	uint32_t s_addr;
} IN_ADDR;

typedef struct sockaddr {
	unsigned short sa_family;
	char sa_data[14];
} sockaddr;
typedef sockaddr *LPSOCKADDR;

typedef struct sockaddr_in {
	unsigned short sin_family;
	unsigned short sin_port;
	IN_ADDR sin_addr;
	char sin_zero[8];
} sockaddr_in;

typedef struct hostent {
	char *h_name;
	char **h_aliases;
	short h_addrtype;
	short h_length;
	char *h_addr;
} hostent;

typedef struct {
	unsigned short l_onoff;
	unsigned short l_linger;
} LINGER;

typedef struct WSAData {
	unsigned short wVersion;
	unsigned short wHighVersion;
} WSADATA;

#define AF_INET 2
#define PF_INET 2
#define SOCK_STREAM 1
#define SOCK_DGRAM 2
#define IPPROTO_TCP 6
#define SOL_SOCKET 0xffff
#define SO_RCVBUF 0x1002
#define SO_SNDBUF 0x1004
#define SO_LINGER 0x0080
#define SO_ERROR 0x1007
#define TCP_NODELAY 1
#define FD_READ 0x01
#define FD_WRITE 0x02
#define FD_CONNECT 0x10
#define FD_CLOSE 0x20
#define WSAEWOULDBLOCK 10035
#define WSAECONNRESET 10054
#define INADDR_ANY 0
#define INADDR_NONE 0xffffffffu
#define MAXGETHOSTSTRUCT 1024

#define WSAGETASYNCERROR(lParam) ((int)((uint32_t)(lParam) & 0xffffu))
#define WSAGETSELECTERROR(lParam) ((int)(((uint32_t)(lParam) >> 16) & 0xffffu))
#define WSAGETSELECTEVENT(lParam) ((int)((uint32_t)(lParam) & 0xffffu))

#ifndef MIN
#define MIN(a, b) ((a) < (b) ? (a) : (b))
#endif

int WSAStartup(unsigned short version, WSADATA *data);
int WSACleanup(void);
int WSACancelAsyncRequest(HANDLE request);
extern "C" {
SOCKET cnc_tcpip_socket(int family, int type, int protocol);
int cnc_tcpip_bind(SOCKET sock, LPSOCKADDR addr, int addrlen);
int cnc_tcpip_setsockopt(SOCKET sock, int level, int optname, char const *optval, int optlen);
int cnc_tcpip_getsockopt(SOCKET sock, int level, int optname, char *optval, int *optlen);
SOCKET cnc_tcpip_accept(SOCKET sock, LPSOCKADDR addr, int *addrlen);
int cnc_tcpip_closesocket(SOCKET sock);
int cnc_tcpip_recvfrom(SOCKET sock, char *buf, int len, int flags, LPSOCKADDR from, int *fromlen);
int cnc_tcpip_sendto(SOCKET sock, char const *buf, int len, int flags, LPSOCKADDR to, int tolen);
int cnc_tcpip_last_error(void);
unsigned short cnc_tcpip_htons(unsigned short value);
uint32_t cnc_tcpip_htonl(uint32_t value);
uint32_t cnc_tcpip_inet_addr(char const *cp);
char *cnc_tcpip_inet_ntoa(IN_ADDR addr);
}
HANDLE WSAAsyncGetHostByAddr(HWND window, UINT msg, char const *addr, int len, int type, char *buf, int buflen);
HANDLE WSAAsyncGetHostByName(HWND window, UINT msg, char *name, char *buf, int buflen);
int WSAAsyncSelect(SOCKET sock, HWND window, UINT msg, int32_t event);
int32_t SendMessage(HWND window, UINT msg, unsigned int wparam, int32_t lparam);

/* The shipped Winsock names map onto the recorder ABI above, so
** cpp2rust's libc rules never see the colliding libc names. */
#define socket cnc_tcpip_socket
#define bind cnc_tcpip_bind
#define setsockopt cnc_tcpip_setsockopt
#define getsockopt cnc_tcpip_getsockopt
#define accept cnc_tcpip_accept
#define closesocket cnc_tcpip_closesocket
#define recvfrom cnc_tcpip_recvfrom
#define sendto cnc_tcpip_sendto
#define WSAGetLastError cnc_tcpip_last_error
#define htons cnc_tcpip_htons
#define htonl cnc_tcpip_htonl
#define inet_addr cnc_tcpip_inet_addr
#define inet_ntoa cnc_tcpip_inet_ntoa

class KeyboardClass {
	public:
		int Check(void);
};
extern KeyboardClass *Keyboard;
extern HWND MainWindow;

/* The recorder the stub TU, lib.rs and the harness share. */
struct CNC_TCPIP_Record {
	int WsaStartupCalls;
	int WsaStartupResult;
	unsigned short WsaVersion;
	int WsacleanupCalls;
	int CancelCalls;
	void *CancelLast;
	int SocketCalls;
	int SocketFamily;
	int SocketType;
	int SocketProtocol;
	unsigned int SocketResult;
	int BindCalls;
	int BindResult;
	unsigned short BindPort;
	uint32_t BindAddr;
	int SetsockoptCalls;
	int SetsockoptResult;
	int SetsockoptLevel;
	int SetsockoptOptname;
	int SetsockoptValue;
	int GetsockoptCalls;
	int GetsockoptResult;
	uint32_t GetsockoptValue;
	int AcceptCalls;
	unsigned int AcceptResult;
	uint32_t AcceptAddr;
	int CloseSocketCalls;
	unsigned int CloseSocketLast[8];
	int AsyncSelectCalls;
	int AsyncSelectResult;
	unsigned int AsyncSelectSocket;
	unsigned int AsyncSelectMsg;
	int AsyncSelectEvent;
	int AsyncGetByAddrCalls;
	int AsyncGetByNameCalls;
	void *AsyncResult;
	int AsyncLastLen;
	int AsyncLastType;
	int RecvfromCalls;
	int RecvfromResult;
	uint32_t RecvfromAddr;
	unsigned char RecvFill[32];
	int RecvFillLen;
	int SendtoCalls;
	int SendtoResult;
	int SendtoLen;
	unsigned char SendtoData[32];
	unsigned short SendtoPort;
	uint32_t SendtoAddr;
	int LastErrorCalls;
	int LastErrorResult;
	int InetAddrCalls;
	uint32_t InetAddrResult;
	int KeyboardChecks;
	int KeyboardResult;
	int SendMessageCalls;
	unsigned int SendMessageMsg;
	int SendMessageLParam;
	int SendMessageResult;
};

extern "C" {
CNC_TCPIP_Record *CNC_TCPIP_Record_Get(void);
void CNC_TCPIP_Record_Reset(void);
void CNC_TCPIP_WsaStartup_Set(int result, unsigned short version);
void CNC_TCPIP_Socket_Result_Set(unsigned int result);
void CNC_TCPIP_Bind_Result_Set(int result);
void CNC_TCPIP_Setsockopt_Result_Set(int result);
void CNC_TCPIP_Getsockopt_Value_Set(uint32_t value);
void CNC_TCPIP_Accept_Result_Set(unsigned int result, uint32_t addr);
void CNC_TCPIP_AsyncSelect_Result_Set(int result);
void CNC_TCPIP_Async_Result_Set(void *result);
void CNC_TCPIP_Recvfrom_Set(int result, uint32_t addr, unsigned char const *fill, int fill_len);
void CNC_TCPIP_Sendto_Result_Set(int result);
void CNC_TCPIP_LastError_Set(int result);
void CNC_TCPIP_InetAddr_Result_Set(uint32_t result);
void CNC_TCPIP_Keyboard_Result_Set(int result);
void CNC_TCPIP_SendMessage_Result_Set(int result);
void CNC_TCPIP_MainWindow_Set(void *window);
void *CNC_TCPIP_MainWindow_Get(void);
}

#endif
