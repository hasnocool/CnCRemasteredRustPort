#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// Stub closure for REDALERT/WSPIPX.CPP (cnc_wspipx): the Winsock IPX
// surface the unit reaches -- WinsockInterfaceClass over scripted
// socket recorders, WinsockBufferType, IPXAddressClass, and the
// SOCKADDR_IPX / IPX_ADDRESS_DATA layouts with shipped spellings and
// values (WSNWLink.h IPX_PTYPE/IPX_FILTERPTYPE/IPX_ADDRESS).
// wspipxstub.cpp is translated with the unit (the tcpip precedent):
// recorders over scripted inputs in WspipxStubRecord, mirrored by
// lib.rs accessors.
#ifndef WSPIPXSTUB_H
#define WSPIPXSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <stdlib.h>

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

typedef void *HWND;
typedef unsigned int UINT;
typedef cnc_long LONG;
typedef unsigned int SOCKET;
#define SOCKET_ERROR (-1)
#define INVALID_SOCKET ((SOCKET)~0u)

struct sockaddr {
	unsigned short sa_family;
	char sa_data[14];
};
typedef struct sockaddr *LPSOCKADDR;
typedef struct sockaddr SOCKADDR;

struct SOCKADDR_IPX {
	unsigned short sa_family;
	unsigned char sa_netnum[4];
	unsigned char sa_nodenum[6];
	unsigned short sa_socket;
};

typedef struct _IPX_ADDRESS_DATA {
	int adapternum;
	unsigned char netnum[4];
	unsigned char nodenum[6];
	unsigned char wan;
	unsigned char status;
	int maxpkt;
	cnc_ulong linkspeed;
} IPX_ADDRESS_DATA;

#define AF_IPX 6
#define AF_NS 6
#define SOCK_DGRAM 2
#define NSPROTO_IPX 1000
#define SOL_SOCKET 0xFFFF
#define SO_BROADCAST 0x20
#define IPX_PTYPE 0x4000
#define IPX_FILTERPTYPE 0x4001
#define IPX_ADDRESS 0x4007
#define WSAEWOULDBLOCK 10035
#define FD_READ 1
#define FD_WRITE 2
#define WM_USER 0x0400
#define WM_IPXASYNCEVENT (WM_USER + 115)
#define WSAGETSELECTEVENT(lParam) (((lParam) >> 16) & 0xFFFF)
#define WSAGETSELECTERROR(lParam) ((lParam) & 0xFFFF)

typedef enum tProtocolEnum {
	PROTOCOL_NONE = 0,
	PROTOCOL_IPX,
	PROTOCOL_UDP
} ProtocolEnum;

typedef unsigned char NetNumType[4];
typedef unsigned char NetNodeType[6];

class IPXAddressClass {
	public:
		unsigned char NetworkNumber[4];
		unsigned char NodeAddress[6];
		IPXAddressClass(void) { memset(NetworkNumber, 0, sizeof(NetworkNumber)); memset(NodeAddress, 0, sizeof(NodeAddress)); }
		void Set_Address(NetNumType net, NetNodeType node) { memcpy(NetworkNumber, net, sizeof(NetworkNumber)); memcpy(NodeAddress, node, sizeof(NodeAddress)); }
		void Get_Address(NetNumType net, NetNodeType node) { memcpy(net, NetworkNumber, sizeof(NetworkNumber)); memcpy(node, NodeAddress, sizeof(NodeAddress)); }
};

typedef struct tWinsockBufferType {
	unsigned char Address[64];
	int BufferLen;
	bool IsBroadcast;
	unsigned char Buffer[1024];
} WinsockBufferType;

template<class T> class DynamicVectorClass {
	public:
		DynamicVectorClass(void) : Count_(0) {}
		int Count(void) const { return Count_; }
		void Add(T item) { if (Count_ < 16) Items[Count_++] = item; }
		void Delete(int index) {
			if (index < 0 || index >= Count_) return;
			for (int i = index; i + 1 < Count_; i++) Items[i] = Items[i + 1];
			Count_--;
		}
		T & operator[](int index) { return Items[index]; }
		T const & operator[](int index) const { return Items[index]; }
		T Items[16];
		int Count_;
};

class WinsockInterfaceClass {
	public:
		WinsockInterfaceClass(void);
		bool Init(void);
		void Clear_Socket_Error(SOCKET socket);
		bool Set_Socket_Options(void);
		bool WinsockInitialised;
		SOCKET Socket;
		unsigned char ReceiveBuffer[1024];
		DynamicVectorClass<WinsockBufferType *> InBuffers;
		DynamicVectorClass<WinsockBufferType *> OutBuffers;
};

SOCKET cnc_wspipx_socket(int af, int type, int protocol);
int cnc_wspipx_bind(SOCKET s, const SOCKADDR *addr, int namelen);
int cnc_wspipx_getsockopt(SOCKET s, int level, int optname, char *optval, int *optlen);
int cnc_wspipx_setsockopt(SOCKET s, int level, int optname, const char *optval, int optlen);
int cnc_wspipx_closesocket(SOCKET s);
unsigned short cnc_wspipx_htons(unsigned short hostshort);
int GetLastError(void);
int WSAGetLastError(void);
int cnc_wspipx_recvfrom(SOCKET s, char *buf, int len, int flags, SOCKADDR *from, int *fromlen);
int cnc_wspipx_sendto(SOCKET s, const char *buf, int len, int flags, const SOCKADDR *to, int tolen);
void OutputDebugString(char const *text);

/* cpp2rust ships POSIX rules for these names; route the unit's calls
   to the stub recorders instead (the tcpip precedent). */
#define socket cnc_wspipx_socket
#define bind cnc_wspipx_bind
#define getsockopt cnc_wspipx_getsockopt
#define setsockopt cnc_wspipx_setsockopt
#define closesocket cnc_wspipx_closesocket
#define recvfrom cnc_wspipx_recvfrom
#define sendto cnc_wspipx_sendto
#define htons cnc_wspipx_htons

struct WspipxStubRecord {
	int SocketCalls;
	int SocketLastAF;
	int SocketLastType;
	int SocketLastProtocol;
	unsigned int SocketResult;
	int BindCalls;
	int BindResult;
	unsigned char BindLastNetnum[4];
	unsigned char BindLastNodenum[6];
	unsigned char BindLastSocket[2];
	int GetSockOptCalls;
	int GetSockOptResult;
	unsigned char ScriptNetnum[4];
	unsigned char ScriptNodenum[6];
	int SetSockOptCalls;
	int SetSockOptResult;
	int SetSockOptLastLevel;
	int SetSockOptLastOptName;
	int CloseSocketCalls;
	int GetLastErrorVal;
	int WSAGetLastErrorVal;
	int RecvFromCalls;
	int RecvFromResult;
	unsigned char RecvFill[64];
	int RecvFillLen;
	unsigned char RecvAddrNet[4];
	unsigned char RecvAddrNode[6];
	int SendToCalls;
	int SendToResult;
	int SendToLastLen;
	int InitCalls;
	int InitResult;
	int ClearErrorCalls;
	int SetOptionsCalls;
	int DebugStringCalls;
	char LastDebug[128];
	int HtonsCalls;
};

extern "C" {
WspipxStubRecord *CNC_WSPIPX_Record_Get(void);
void CNC_WSPIPX_Record_Reset(void);
void CNC_WSPIPX_Socket_Set(unsigned int result);
void CNC_WSPIPX_Bind_Set(int result);
void CNC_WSPIPX_GetSockOpt_Set(int result, unsigned char const *netnum, unsigned char const *nodenum);
void CNC_WSPIPX_SetSockOpt_Set(int result);
void CNC_WSPIPX_GetLastError_Set(int value);
void CNC_WSPIPX_WSAGetLastError_Set(int value);
void CNC_WSPIPX_RecvFrom_Set(int result, unsigned char const *fill, int fill_len, unsigned char const *netnum, unsigned char const *nodenum);
void CNC_WSPIPX_SendTo_Set(int result);
void CNC_WSPIPX_Init_Set(int result);
}

#endif
