// The behaviour the de-virtualized closure carries, as its own translation unit.
//
// `WSPIPX.CPP` calls four `WinsockInterfaceClass` members and one global that
// the umbrella used to supply. None is this unit's arithmetic; each is spelled
// here so the extracted `wspipx_translate.cpp` links and the differential
// harness can drive it. The socket calls themselves reach the Rust stub in
// `cnc_wspipx`, which owns the one socket state both language sides read.
//
// Shipped references:
//   * `WinsockInterfaceClass::Init` -- `WSPROTO.CPP:289`, the `WSAStartup`
//     gate. The shipped `new char[sizeof(WSADATA) + 1024]` workaround is for
//     BoundsChecker; the stack record is the same behaviour.
//   * `Close_Socket` -- `WSPROTO.CPP:158`, `closesocket` plus the invalid
//     sentinel.
//   * `Set_Socket_Options` -- `WSPROTO.CPP:561`, the two buffer sizes.
//   * `Clear_Socket_Error` -- `WSPROTO.CPP:531`, the `getsockopt`/`setsockopt`
//     drain over `SO_ERROR`.
#include "wspipx.h"

#include <stdio.h>

struct WSADATA {
	unsigned short wVersion;
	unsigned short wHighVersion;
	char szDescription[257];
	char szSystemStatus[129];
	unsigned short iMaxSockets;
	unsigned short iMaxUdpDg;
	char *lpVendorInfo;
};

void OutputDebugString(char *)
{
}

bool IPXInterfaceClass::Init(void)
{
	short version;
	int rc;
	WSADATA winsock_info;

	if (WinsockInitialised) return (true);

	Socket = INVALID_SOCKET;

	while (InBuffers.Count()) {
		WinsockBufferType *packet = InBuffers[0];
		delete packet;
		InBuffers.Delete(0);
	}
	while (OutBuffers.Count()) {
		WinsockBufferType *packet = OutBuffers[0];
		delete packet;
		OutBuffers.Delete(0);
	}

	version = (WINSOCK_MINOR_VER << 8) | WINSOCK_MAJOR_VER;
	rc = cnc_wspipx_wsa_startup((uint16_t)version, &winsock_info);
	if (rc != 0) {
		char out[128];
		sprintf(out, "TS: Winsock failed to initialise - error code %d.\n", cnc_wspipx_last_error());
		OutputDebugString(out);
		return (false);
	}

	if ((winsock_info.wVersion & 0x00ff) != (version & 0x00ff) ||
		(winsock_info.wVersion >> 8) != (version >> 8)) {
		OutputDebugString((char *)"TS: Winsock version is less than 1.1\n");
		return (false);
	}

	WinsockInitialised = true;
	return (true);
}

void IPXInterfaceClass::Close_Socket(void)
{
	if (Socket != INVALID_SOCKET) {
		cnc_wspipx_closesocket(Socket);
		Socket = INVALID_SOCKET;
	}
}

bool IPXInterfaceClass::Set_Socket_Options(void)
{
	static int socket_transmit_buffer_size = SOCKET_BUFFER_SIZE;
	static int socket_receive_buffer_size = SOCKET_BUFFER_SIZE;

	int err = cnc_wspipx_setsockopt(Socket, SOL_SOCKET, SO_RCVBUF,
	                     (char *)&socket_receive_buffer_size, 4);
	if (err == INVALID_SOCKET) {
		char out[128];
		sprintf(out, "TS: Failed to set IPX socket option SO_RCVBUF - error code %d.\n",
		        cnc_wspipx_last_error());
		OutputDebugString(out);
	}

	err = cnc_wspipx_setsockopt(Socket, SOL_SOCKET, SO_SNDBUF,
	                 (char *)&socket_transmit_buffer_size, 4);
	if (err == INVALID_SOCKET) {
		char out[128];
		sprintf(out, "TS: Failed to set IPX socket option SO_SNDBUF - error code %d.\n",
		        cnc_wspipx_last_error());
		OutputDebugString(out);
	}

	return (true);
}

void IPXInterfaceClass::Clear_Socket_Error(SOCKET socket)
{
	uint32_t error_code;
	int length = 4;

	cnc_wspipx_getsockopt(socket, SOL_SOCKET, SO_ERROR, (char *)&error_code, &length);
	error_code = 0;
	cnc_wspipx_setsockopt(socket, SOL_SOCKET, SO_ERROR, (char *)&error_code, length);
}
