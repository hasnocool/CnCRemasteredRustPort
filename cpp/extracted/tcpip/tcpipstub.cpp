#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
#include "tcpipstub.h"

HWND MainWindow = 0;
static KeyboardClass keyboard_instance;
KeyboardClass *Keyboard = &keyboard_instance;

char PlanetWestwoodIPAddress[40] = {"206.154.108.87"};
cnc_long PlanetWestwoodPortNumber = 1234;
bool PlanetWestwoodIsHost = false;

static CNC_TCPIP_Record record;

int KeyboardClass::Check(void)
{
	record.KeyboardChecks++;
	return (record.KeyboardResult);
}

int WSAStartup(unsigned short version, WSADATA *data)
{
	(void)version;
	record.WsaStartupCalls++;
	if (data) {
		data->wVersion = record.WsaVersion;
	}
	return (record.WsaStartupResult);
}

int WSACleanup(void)
{
	record.WsacleanupCalls++;
	return (0);
}

int WSACancelAsyncRequest(HANDLE request)
{
	record.CancelCalls++;
	record.CancelLast = request;
	return (0);
}

SOCKET cnc_tcpip_socket(int family, int type, int protocol)
{
	record.SocketCalls++;
	record.SocketFamily = family;
	record.SocketType = type;
	record.SocketProtocol = protocol;
	return ((SOCKET)record.SocketResult);
}

int cnc_tcpip_bind(SOCKET sock, LPSOCKADDR addr, int addrlen)
{
	sockaddr_in *in = (sockaddr_in*)addr;
	(void)sock;
	(void)addrlen;
	record.BindCalls++;
	if (in) {
		record.BindPort = in->sin_port;
		record.BindAddr = in->sin_addr.s_addr;
	}
	return (record.BindResult);
}

int cnc_tcpip_setsockopt(SOCKET sock, int level, int optname, char const *optval, int optlen)
{
	(void)sock;
	record.SetsockoptCalls++;
	record.SetsockoptLevel = level;
	record.SetsockoptOptname = optname;
	record.SetsockoptValue = 0;
	if (optval && optlen >= 4) {
		memcpy(&record.SetsockoptValue, optval, 4);
	}
	return (record.SetsockoptResult);
}

int cnc_tcpip_getsockopt(SOCKET sock, int level, int optname, char *optval, int *optlen)
{
	(void)sock;
	(void)level;
	(void)optname;
	record.GetsockoptCalls++;
	if (optval && optlen && *optlen >= 4) {
		memcpy(optval, &record.GetsockoptValue, 4);
	}
	return (record.GetsockoptResult);
}

SOCKET cnc_tcpip_accept(SOCKET sock, LPSOCKADDR addr, int *addrlen)
{
	sockaddr_in *in = (sockaddr_in*)addr;
	(void)sock;
	record.AcceptCalls++;
	if (in) {
		in->sin_family = AF_INET;
		in->sin_port = htons(4000);
		in->sin_addr.s_addr = record.AcceptAddr;
	}
	if (addrlen) {
		*addrlen = sizeof(sockaddr_in);
	}
	return ((SOCKET)record.AcceptResult);
}

int cnc_tcpip_closesocket(SOCKET sock)
{
	if (record.CloseSocketCalls < 8) {
		record.CloseSocketLast[record.CloseSocketCalls] = sock;
	}
	record.CloseSocketCalls++;
	return (0);
}

HANDLE WSAAsyncGetHostByAddr(HWND window, UINT msg, char const *addr, int len, int type, char *buf, int buflen)
{
	(void)window;
	(void)msg;
	(void)addr;
	(void)buf;
	(void)buflen;
	record.AsyncGetByAddrCalls++;
	record.AsyncLastLen = len;
	record.AsyncLastType = type;
	return ((HANDLE)record.AsyncResult);
}

HANDLE WSAAsyncGetHostByName(HWND window, UINT msg, char *name, char *buf, int buflen)
{
	(void)window;
	(void)msg;
	(void)name;
	(void)buf;
	(void)buflen;
	record.AsyncGetByNameCalls++;
	return ((HANDLE)record.AsyncResult);
}

int WSAAsyncSelect(SOCKET sock, HWND window, UINT msg, int32_t event)
{
	(void)window;
	record.AsyncSelectCalls++;
	record.AsyncSelectSocket = sock;
	record.AsyncSelectMsg = msg;
	record.AsyncSelectEvent = event;
	return (record.AsyncSelectResult);
}

int cnc_tcpip_recvfrom(SOCKET sock, char *buf, int len, int flags, LPSOCKADDR from, int *fromlen)
{
	sockaddr_in *in = (sockaddr_in*)from;
	(void)sock;
	(void)flags;
	record.RecvfromCalls++;
	if (in) {
		in->sin_family = AF_INET;
		in->sin_addr.s_addr = record.RecvfromAddr;
	}
	if (fromlen) {
		*fromlen = sizeof(sockaddr_in);
	}
	if (record.RecvfromResult > 0 && buf) {
		int n = record.RecvfromResult;
		if (n > len) {
			n = len;
		}
		for (int i = 0; i < n; i++) {
			buf[i] = (char)(record.RecvFillLen > 0 ? record.RecvFill[i % record.RecvFillLen] : 0);
		}
	}
	return (record.RecvfromResult);
}

int cnc_tcpip_sendto(SOCKET sock, char const *buf, int len, int flags, LPSOCKADDR to, int tolen)
{
	sockaddr_in *in = (sockaddr_in*)to;
	(void)sock;
	(void)flags;
	(void)tolen;
	record.SendtoCalls++;
	record.SendtoLen = len;
	if (in) {
		record.SendtoPort = in->sin_port;
		record.SendtoAddr = in->sin_addr.s_addr;
	}
	if (buf && len > 0) {
		int n = len;
		if (n > 32) {
			n = 32;
		}
		memcpy(record.SendtoData, buf, n);
	}
	return (record.SendtoResult);
}

int cnc_tcpip_last_error(void)
{
	record.LastErrorCalls++;
	return (record.LastErrorResult);
}

unsigned short cnc_tcpip_htons(unsigned short value)
{
	return (unsigned short)(((value & 0xffu) << 8) | ((value >> 8) & 0xffu));
}

uint32_t cnc_tcpip_htonl(uint32_t value)
{
	return ((value & 0x000000ffu) << 24) | ((value & 0x0000ff00u) << 8) |
		((value & 0x00ff0000u) >> 8) | ((value & 0xff000000u) >> 24);
}

uint32_t cnc_tcpip_inet_addr(char const *cp)
{
	(void)cp;
	record.InetAddrCalls++;
	return (record.InetAddrResult);
}

char *cnc_tcpip_inet_ntoa(IN_ADDR addr)
{
	static char buf[32];
	unsigned char *p = (unsigned char*)&addr.s_addr;
	char *out = buf;
	for (int part = 0; part < 4; part++) {
		unsigned int v = p[part];
		char digits[4];
		int nd = 0;
		if (v == 0) {
			digits[nd++] = '0';
		}
		while (v > 0) {
			digits[nd++] = (char)('0' + (v % 10));
			v /= 10;
		}
		while (nd > 0) {
			*out++ = digits[--nd];
		}
		if (part < 3) {
			*out++ = '.';
		}
	}
	*out = 0;
	return (buf);
}

int32_t SendMessage(HWND window, UINT msg, unsigned int wparam, int32_t lparam)
{
	(void)window;
	(void)wparam;
	record.SendMessageCalls++;
	record.SendMessageMsg = msg;
	record.SendMessageLParam = lparam;
	return (record.SendMessageResult);
}

extern "C" {

CNC_TCPIP_Record *CNC_TCPIP_Record_Get(void)
{
	return (&record);
}

void CNC_TCPIP_Record_Reset(void)
{
	memset(&record, 0, sizeof(record));
	record.WsaVersion = 0x0101;
	record.SocketResult = 7;
	record.AcceptResult = 9;
	record.AsyncResult = (void*)0x1234;
	record.InetAddrResult = 0x01020304u;
}

void CNC_TCPIP_WsaStartup_Set(int result, unsigned short version)
{
	record.WsaStartupResult = result;
	record.WsaVersion = version;
}

void CNC_TCPIP_Socket_Result_Set(unsigned int result)
{
	record.SocketResult = result;
}

void CNC_TCPIP_Bind_Result_Set(int result)
{
	record.BindResult = result;
}

void CNC_TCPIP_Setsockopt_Result_Set(int result)
{
	record.SetsockoptResult = result;
}

void CNC_TCPIP_Getsockopt_Value_Set(uint32_t value)
{
	record.GetsockoptValue = value;
}

void CNC_TCPIP_Accept_Result_Set(unsigned int result, uint32_t addr)
{
	record.AcceptResult = result;
	record.AcceptAddr = addr;
}

void CNC_TCPIP_AsyncSelect_Result_Set(int result)
{
	record.AsyncSelectResult = result;
}

void CNC_TCPIP_Async_Result_Set(void *result)
{
	record.AsyncResult = result;
}

void CNC_TCPIP_Recvfrom_Set(int result, uint32_t addr, unsigned char const *fill, int fill_len)
{
	record.RecvfromResult = result;
	record.RecvfromAddr = addr;
	record.RecvFillLen = 0;
	if (fill && fill_len > 0) {
		int n = fill_len;
		if (n > 32) {
			n = 32;
		}
		memcpy(record.RecvFill, fill, n);
		record.RecvFillLen = n;
	}
}

void CNC_TCPIP_Sendto_Result_Set(int result)
{
	record.SendtoResult = result;
}

void CNC_TCPIP_LastError_Set(int result)
{
	record.LastErrorResult = result;
}

void CNC_TCPIP_InetAddr_Result_Set(uint32_t result)
{
	record.InetAddrResult = result;
}

void CNC_TCPIP_Keyboard_Result_Set(int result)
{
	record.KeyboardResult = result;
}

void CNC_TCPIP_SendMessage_Result_Set(int result)
{
	record.SendMessageResult = result;
}

void CNC_TCPIP_MainWindow_Set(void *window)
{
	MainWindow = window;
}

void *CNC_TCPIP_MainWindow_Get(void)
{
	return (MainWindow);
}

} // extern "C"
