// wspipxstub.cpp -- recorder definitions for REDALERT/WSPIPX.CPP closure.
// Translated with the unit; lib.rs mirrors the record accessors.
#include "wspipxstub.h"
#include <cstdio>
#include <cstring>

static WspipxStubRecord record;

WinsockInterfaceClass::WinsockInterfaceClass(void)
	: WinsockInitialised(false), Socket(INVALID_SOCKET)
{
	memset(ReceiveBuffer, 0, sizeof(ReceiveBuffer));
}
bool WinsockInterfaceClass::Init(void)
{
	record.InitCalls++;
	WinsockInitialised = record.InitResult != 0;
	return WinsockInitialised;
}
void WinsockInterfaceClass::Clear_Socket_Error(SOCKET socket)
{
	(void)socket;
	record.ClearErrorCalls++;
}
bool WinsockInterfaceClass::Set_Socket_Options(void)
{
	record.SetOptionsCalls++;
	return true;
}

SOCKET socket(int af, int type, int protocol)
{
	record.SocketCalls++;
	record.SocketLastAF = af;
	record.SocketLastType = type;
	record.SocketLastProtocol = protocol;
	return (SOCKET)record.SocketResult;
}
int bind(SOCKET s, const SOCKADDR *addr, int namelen)
{
	(void)s;
	(void)namelen;
	record.BindCalls++;
	if (addr) {
		SOCKADDR_IPX const *ipx = (SOCKADDR_IPX const *)addr;
		memcpy(record.BindLastNetnum, ipx->sa_netnum, sizeof(record.BindLastNetnum));
		memcpy(record.BindLastNodenum, ipx->sa_nodenum, sizeof(record.BindLastNodenum));
		memcpy(record.BindLastSocket, &ipx->sa_socket, sizeof(record.BindLastSocket));
	}
	return record.BindResult;
}
int getsockopt(SOCKET s, int level, int optname, char *optval, int *optlen)
{
	(void)s;
	(void)level;
	(void)optname;
	record.GetSockOptCalls++;
	if (record.GetSockOptResult == 0 && optval) {
		IPX_ADDRESS_DATA *data = (IPX_ADDRESS_DATA *)optval;
		memcpy(data->netnum, record.ScriptNetnum, sizeof(data->netnum));
		memcpy(data->nodenum, record.ScriptNodenum, sizeof(data->nodenum));
		if (optlen) *optlen = sizeof(IPX_ADDRESS_DATA);
	}
	return record.GetSockOptResult;
}
int setsockopt(SOCKET s, int level, int optname, const char *optval, int optlen)
{
	(void)s;
	(void)optval;
	(void)optlen;
	record.SetSockOptCalls++;
	record.SetSockOptLastLevel = level;
	record.SetSockOptLastOptName = optname;
	return record.SetSockOptResult;
}
int closesocket(SOCKET s)
{
	(void)s;
	record.CloseSocketCalls++;
	return 0;
}
unsigned short htons(unsigned short hostshort)
{
	record.HtonsCalls++;
	return (unsigned short)(((hostshort & 0xFF) << 8) | ((hostshort >> 8) & 0xFF));
}
int GetLastError(void) { return record.GetLastErrorVal; }
int WSAGetLastError(void) { return record.WSAGetLastErrorVal; }
int recvfrom(SOCKET s, char *buf, int len, int flags, SOCKADDR *from, int *fromlen)
{
	(void)s;
	(void)flags;
	record.RecvFromCalls++;
	if (record.RecvFromResult > 0) {
		int n = record.RecvFromResult;
		if (n > record.RecvFillLen) n = record.RecvFillLen;
		if (n > len) n = len;
		if (buf && n > 0) memcpy(buf, record.RecvFill, (size_t)n);
		if (from) {
			SOCKADDR_IPX *ipx = (SOCKADDR_IPX *)from;
			ipx->sa_family = AF_IPX;
			memcpy(ipx->sa_netnum, record.RecvAddrNet, sizeof(ipx->sa_netnum));
			memcpy(ipx->sa_nodenum, record.RecvAddrNode, sizeof(ipx->sa_nodenum));
		}
		if (fromlen) *fromlen = sizeof(SOCKADDR_IPX);
	}
	return record.RecvFromResult;
}
int sendto(SOCKET s, const char *buf, int len, int flags, const SOCKADDR *to, int tolen)
{
	(void)s;
	(void)buf;
	(void)flags;
	(void)to;
	(void)tolen;
	record.SendToCalls++;
	record.SendToLastLen = len;
	return record.SendToResult;
}
void OutputDebugString(char const *text)
{
	record.DebugStringCalls++;
	if (text) {
		std::snprintf(record.LastDebug, sizeof(record.LastDebug), "%s", text);
	}
}

extern "C" {
WspipxStubRecord *CNC_WSPIPX_Record_Get(void) { return &record; }
void CNC_WSPIPX_Record_Reset(void) { memset(&record, 0, sizeof(record)); }
void CNC_WSPIPX_Socket_Set(unsigned int result) { record.SocketResult = result; }
void CNC_WSPIPX_Bind_Set(int result) { record.BindResult = result; }
void CNC_WSPIPX_GetSockOpt_Set(int result, unsigned char const *netnum, unsigned char const *nodenum)
{
	record.GetSockOptResult = result;
	if (netnum) memcpy(record.ScriptNetnum, netnum, sizeof(record.ScriptNetnum));
	if (nodenum) memcpy(record.ScriptNodenum, nodenum, sizeof(record.ScriptNodenum));
}
void CNC_WSPIPX_SetSockOpt_Set(int result) { record.SetSockOptResult = result; }
void CNC_WSPIPX_GetLastError_Set(int value) { record.GetLastErrorVal = value; }
void CNC_WSPIPX_WSAGetLastError_Set(int value) { record.WSAGetLastErrorVal = value; }
void CNC_WSPIPX_RecvFrom_Set(int result, unsigned char const *fill, int fill_len, unsigned char const *netnum, unsigned char const *nodenum)
{
	record.RecvFromResult = result;
	record.RecvFillLen = 0;
	if (fill && fill_len > 0) {
		int n = fill_len > 64 ? 64 : fill_len;
		memcpy(record.RecvFill, fill, (size_t)n);
		record.RecvFillLen = n;
	}
	if (netnum) memcpy(record.RecvAddrNet, netnum, sizeof(record.RecvAddrNet));
	if (nodenum) memcpy(record.RecvAddrNode, nodenum, sizeof(record.RecvAddrNode));
}
void CNC_WSPIPX_SendTo_Set(int result) { record.SendToResult = result; }
void CNC_WSPIPX_Init_Set(int result) { record.InitResult = result; }
} /* extern "C" */
