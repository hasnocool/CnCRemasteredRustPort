// The behaviour the de-virtualized closure carries, as its own translation unit.
//
// `WSPUDP.CPP` calls five `WinsockInterfaceClass` members and four globals that
// the umbrella used to supply. None is this unit's arithmetic; each is spelled
// here so the extracted `wspudp.cpp` links and the differential harness can
// drive it. The socket calls themselves reach the Rust stub in `cnc_wspudp`,
// which owns the one socket state both language sides read.
//
// Shipped references:
//   * `WinsockInterfaceClass::Init` -- `WSPROTO.CPP:289`, the `WSAStartup`
//     gate. The unit calls it only while `WinsockInitialised` is false.
//   * `WinsockInterfaceClass::Close` -- `WSPROTO.CPP:117`, which stops
//     listening and closes the socket.
//   * `Close_Socket` -- `WSPROTO.CPP:158`, `closesocket` plus the invalid
//     sentinel.
//   * `Set_Socket_Options` -- `WSPROTO.CPP:561`, which enables broadcast.
//   * `Clear_Socket_Error` -- `WSPROTO.CPP:531`, the `getsockopt(SO_ERROR)`
//     drain.
#include "wspudpstub.h"

HWND MainWindow = 0;
LONG PlanetWestwoodPortNumber = 1234; // `INTERNET.CPP:75`

static KeyboardClass TheKeyboard;
KeyboardClass *Keyboard = &TheKeyboard;

unsigned short KeyboardClass::Check(void)
{
	cnc_wspudp_stub_note_keyboard_check();
	return 0;
}

void WWDebugString(char *)
{
}

void OutputDebugString(char *)
{
}

LRESULT SendMessage(HWND, UINT, UINT, LONG)
{
	cnc_wspudp_stub_note_send_message();
	return 0;
}

WinsockInterfaceClass::WinsockInterfaceClass(void)
	: WinsockInitialised(false)
	, Socket(INVALID_SOCKET)
{
	memset(ReceiveBuffer, 0, sizeof(ReceiveBuffer));
}

WinsockInterfaceClass::~WinsockInterfaceClass(void)
{
	Close();
}

bool WinsockInterfaceClass::Init(void)
{
	struct {
		unsigned short wVersion;
		unsigned short wHighVersion;
		char szDescription[257];
		char szSystemStatus[129];
		unsigned short iMaxSockets;
		unsigned short iMaxUdpDg;
		char *lpVendorInfo;
	} data;

	if (WinsockInitialised) return true;
	if (cnc_wspudp_wsa_startup(0x0101, &data) != 0) return false;
	WinsockInitialised = true;
	return true;
}

void WinsockInterfaceClass::Close(void)
{
	// `WSPROTO.CPP:117-140`: never initialised means nothing to release.
	if (!WinsockInitialised) return;
	Close_Socket();
	cnc_wspudp_wsa_cleanup();
	WinsockInitialised = false;
}

void WinsockInterfaceClass::Close_Socket(void)
{
	if (Socket != INVALID_SOCKET) {
		closesocket(Socket);
		Socket = INVALID_SOCKET;
	}
}

bool WinsockInterfaceClass::Set_Socket_Options(void)
{
	int enabled = 1;
	setsockopt(Socket, SOL_SOCKET, SO_BROADCAST,
	           (char const *)&enabled, sizeof(enabled));
	return true;
}

void WinsockInterfaceClass::Clear_Socket_Error(SOCKET socket)
{
	int error = 0;
	int size = sizeof(error);
	getsockopt(socket, SOL_SOCKET, SO_ERROR, (char *)&error, &size);
}
