// The `function.h` names the shipped `WSPROTO.CPP` bodies reach, as their own
// translation unit. None of it is this unit's arithmetic:
//
//   * `MainWindow` is the window the async select is armed on;
//   * `Keyboard->Check()` is the per-packet message pump (`Read`, `WriteTo`,
//     `Broadcast`);
//   * `SendMessage(MainWindow, Protocol_Event_Message(), 0, FD_WRITE)` is the
//     self-post that starts the write pump (`WriteTo`, `Broadcast`);
//   * `WWDebugString` / `OutputDebugString` are the diagnostics `Start_Listening`
//     and `Set_Socket_Options` emit.
//
// The two side effects report into the Rust stub's counters, so the
// differential harness reads one number per language side. The Winsock calls
// themselves (`cnc_wsproto_*`) are defined by the Rust stub.
#include "wsprotostub.h"

HWND MainWindow = 0;

static KeyboardClass TheKeyboard;
KeyboardClass *Keyboard = &TheKeyboard;

unsigned short KeyboardClass::Check(void)
{
	cnc_wsproto_stub_note_keyboard_check();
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
	cnc_wsproto_stub_note_send_message();
	return 0;
}
