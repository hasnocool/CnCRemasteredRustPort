#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Closure TIBERIANDAWN/WIN32LIB/KEYBOARD.CPP needs, narrowed to the reached
// slice with shipped spellings (KEYBOARD.H WWKeyboardClass/WWKEY bits/VK
// codes). The Win32 keyboard/message APIs (VkKeyScan, GetKeyState,
// GetAsyncKeyState, PeekMessage/GetMessage/TranslateMessage/DispatchMessage)
// are recorders in keyboardstub.cpp with identical semantics in the generated
// stub TU; PeekMessage always reports no message, so Message_Loop is a no-op
// and Check()/Get() spin only on the unit's own buffer. CNC_KEYBOARD_W32_TD_*
// controls drive both sides identically. Message_Handler's shipped body is
// `return;` followed by #if(0) dead code.
#ifndef KEYBOARD_W32_TD_H
#define KEYBOARD_W32_TD_H
#include <windows.h>
#include <ctype.h>
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

#ifndef VK_NONE
#define VK_NONE 0x00
#endif
#ifndef VK_LBUTTON
#define VK_LBUTTON 0x01
#endif
#ifndef VK_RBUTTON
#define VK_RBUTTON 0x02
#endif
#ifndef VK_MBUTTON
#define VK_MBUTTON 0x04
#endif
#ifndef VK_BACK
#define VK_BACK 0x08
#endif
#ifndef VK_TAB
#define VK_TAB 0x09
#endif
#ifndef VK_RETURN
#define VK_RETURN 0x0D
#endif
#ifndef VK_SHIFT
#define VK_SHIFT 0x10
#endif
#ifndef VK_CONTROL
#define VK_CONTROL 0x11
#endif
#ifndef VK_MENU
#define VK_MENU 0x12
#endif
#ifndef VK_CAPITAL
#define VK_CAPITAL 0x14
#endif
#ifndef VK_ESCAPE
#define VK_ESCAPE 0x1B
#endif
#ifndef VK_NUMPAD0
#define VK_NUMPAD0 0x60
#endif
#ifndef VK_NUMPAD9
#define VK_NUMPAD9 0x69
#endif
#ifndef VK_DIVIDE
#define VK_DIVIDE 0x6F
#endif
#ifndef VK_NUMLOCK
#define VK_NUMLOCK 0x90
#endif
#ifndef VK_SCROLL
#define VK_SCROLL 0x91
#endif

typedef enum {
	WWKEY_SHIFT_BIT	= 0x100,
	WWKEY_CTRL_BIT		= 0x200,
	WWKEY_ALT_BIT		= 0x400,
	WWKEY_RLS_BIT		= 0x800,
	WWKEY_VK_BIT		= 0x1000,
	WWKEY_DBL_BIT		= 0x2000,
	WWKEY_BTN_BIT		= 0x8000,
} WWKey_Type;

enum {
	KA_NONE = 0,
	KA_0 = 48,
	KN_NONE = 0,
};

extern "C" short VkKeyScan(int ch);

class WWKeyboardClass {
	public:
		WWKeyboardClass();
		BOOL Check(void);
		int Get(void);
		BOOL Put(int key);
		BOOL Put_Key_Message(UINT vk_key, BOOL release = FALSE, BOOL dbl = FALSE);
		void Clear(void);
		int To_ASCII(int key);
		int Down(int key);
		VOID Split(int &key, int &shift, int &ctrl, int &alt, int &rls, int &dbl);
		void Message_Handler(HWND hwnd, UINT message, UINT wParam, LONG lParam);
		BOOL Is_Mouse_Key(int key);
		int MouseQX;
		int MouseQY;
		unsigned char VKRemap[256];
	private:
		int Buff_Get(void);
		unsigned char AsciiRemap[2048];
		unsigned short Buffer[256];
		unsigned char ToggleKeys[256];
		cnc_long Head;
		cnc_long Tail;
		int MState;
		int Conditional;
		HANDLE CurrentCursor;
};

extern WWKeyboardClass *_Kbd;

void Message_Loop(void);
int Check_Key(void);
void Clear_KeyBuffer(void);
int Check_Key_Num(void);
int Get_Key_Num(void);
int KN_To_KA(int key);
int KN_To_VK(int key);
int Key_Down(int key);
int Get_Key(void);

void CNC_KEYBOARD_W32_TD_Reset(void);
void CNC_KEYBOARD_W32_TD_SetKeyState(int vk, short value);
short CNC_KEYBOARD_W32_TD_GetKeyState(int vk);
void CNC_KEYBOARD_W32_TD_SetAsyncKeyState(int vk, short value);
short CNC_KEYBOARD_W32_TD_GetAsyncKeyState(int vk);
int CNC_KEYBOARD_W32_TD_PeekCount(void);

#endif
