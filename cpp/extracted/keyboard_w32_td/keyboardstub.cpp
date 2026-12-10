#include "keyboard_w32_td.h"
#include <cstring>

static short KeyState[256];
static short AsyncKeyState[256];
static int PeekCount = 0;

extern "C" short VkKeyScan(int ch)
{
	if (ch < 0 || ch > 255) return(0);
	return((short)ch);
}

extern "C" SHORT GetKeyState(int vKey)
{
	if (vKey < 0 || vKey > 255) return(0);
	return(KeyState[vKey]);
}

extern "C" SHORT GetAsyncKeyState(int vKey)
{
	if (vKey < 0 || vKey > 255) return(0);
	return(AsyncKeyState[vKey]);
}

extern "C" BOOL PeekMessage(MSG *lpMsg, HWND hWnd, UINT wMsgFilterMin, UINT wMsgFilterMax, UINT wRemoveMsg)
{
	(void)lpMsg; (void)hWnd; (void)wMsgFilterMin; (void)wMsgFilterMax; (void)wRemoveMsg;
	PeekCount++;
	return(FALSE);
}

extern "C" BOOL GetMessage(MSG *lpMsg, HWND hWnd, UINT wMsgFilterMin, UINT wMsgFilterMax)
{
	(void)lpMsg; (void)hWnd; (void)wMsgFilterMin; (void)wMsgFilterMax;
	return(FALSE);
}

extern "C" LONG TranslateMessage(MSG const *lpMsg)
{
	(void)lpMsg;
	return(0);
}

extern "C" LRESULT DispatchMessage(MSG const *lpMsg)
{
	(void)lpMsg;
	return(0);
}

void CNC_KEYBOARD_W32_TD_Reset(void)
{
	std::memset(KeyState, 0, sizeof(KeyState));
	std::memset(AsyncKeyState, 0, sizeof(AsyncKeyState));
	PeekCount = 0;
}

void CNC_KEYBOARD_W32_TD_SetKeyState(int vk, short value)
{
	if (vk >= 0 && vk <= 255) KeyState[vk] = value;
}

short CNC_KEYBOARD_W32_TD_GetKeyState(int vk)
{
	if (vk < 0 || vk > 255) return(0);
	return(KeyState[vk]);
}

void CNC_KEYBOARD_W32_TD_SetAsyncKeyState(int vk, short value)
{
	if (vk >= 0 && vk <= 255) AsyncKeyState[vk] = value;
}

short CNC_KEYBOARD_W32_TD_GetAsyncKeyState(int vk)
{
	if (vk < 0 || vk > 255) return(0);
	return(AsyncKeyState[vk]);
}

int CNC_KEYBOARD_W32_TD_PeekCount(void) { return(PeekCount); }
