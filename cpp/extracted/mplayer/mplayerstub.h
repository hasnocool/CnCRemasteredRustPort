// The closure `REDALERT/MPLAYER.CPP` needs from the game object model.
//
// `MPLAYER.CPP` includes `function.h`. Measured with
// `tools/measure_units.py --defines shipped` (ENGLISH;WIN32): 417 own live
// lines reaching ControlClass, DynamicVectorClass, GadgetClass,
// GraphicBufferClass, ListClass and TextButtonClass. This stub supplies
// exactly the names the live lines reach; compiled-out branches
// (WOLAPI_INTEGRATION, FIXIT_VERSION_3, TEN, MPATH, `#ifdef NEVER` bodies
// of Computer_Message/Garble_Message) contribute nothing.
//
// The gadget hierarchy is flattened the way `descdlgstub.h` flattens it:
// `LinkClass` folds into `ControlClass` (only Next/Prev, Add_Tail, Input
// and the redraw flags are reached), and `GadgetClass`/`ToggleClass`
// fold into the same class (Turn_On/Turn_Off/Draw_Me/IsPressed). The
// window layer (Dialog_Box, Draw_Caption, Fancy_Text_Print, mouse and
// palette calls) is recorders over a scripted key queue
// (`Stub_PushKey`), a scripted Main_Loop result queue and a scripted
// Select_Serial_Dialog result, so the dialog loops are deterministic on
// both sides. `mplayerstub.cpp` is translated with the unit.
//
// Shipped values pinned here (asserted by tools/prepare_mplayer.py):
// RESFACTOR 2 (DEFINES.H); TXT_* ids (CONQUER.H); TPF_* flags
// (DEFINES.H:2860-2895); KN_* codes = VK_* / WWKEY_BTN_BIT 0x8000
// (KEY.H:63,557-649); GameType order (SESSION.H:117-127).
#ifndef MPLAYERSTUB_H
#define MPLAYERSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>

#ifdef BIG_ENDIAN
#undef BIG_ENDIAN
#endif

#define RESFACTOR 2
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

#define TXT_NONE 0
#define TXT_CANCEL 19
#define TXT_OK 23
#define TXT_YES 13
#define TXT_NO 14
#define TXT_CONFIRM_EXIT 159
#define TXT_SELECT_MPLAYER_GAME 186
#define TXT_MODEM_SERIAL 187
#define TXT_NETWORK 188
#define TXT_SKIRMISH 482

#define TPF_6PT_GRAD 0x0006
#define TPF_NOSHADOW 0x0010
#define TPF_FULLSHADOW 0x0040
#define TPF_CENTER 0x0100
#define TPF_USE_GRAD_PAL 0x4000
#define TPF_BUTTON (TPF_CENTER | TPF_6PT_GRAD | TPF_NOSHADOW)
#define TPF_TEXT (TPF_6PT_GRAD | TPF_NOSHADOW)
#define TBLACK 0

#define KN_ESC 0x1B
#define KN_RETURN 0x0D
#define KN_LEFT 0x25
#define KN_UP 0x26
#define KN_RIGHT 0x27
#define KN_DOWN 0x28
#define KN_BUTTON 0x8000

typedef int KeyNumType;

typedef enum GameEnum {
	GAME_NORMAL,
	GAME_MODEM,
	GAME_NULL_MODEM,
	GAME_IPX,
	GAME_INTERNET,
	GAME_SKIRMISH,
	GAME_TEN,
	GAME_MPATH,
	GAME_GLYPHX_MULTIPLAYER
} GameType;

class GraphicBufferClass {
	public:
		GraphicBufferClass(void);
		GraphicBufferClass(int w, int h, void * buffer);
		int Get_Width(void);
		int Get_Height(void);
		void Blit(GraphicBufferClass & source);
		void Clear(void);
		int Width;
		int Height;
		int BlitCalls;
		int ClearCalls;
};

class PaletteClass {
	public:
		PaletteClass(void);
		void Set(void);
		int SetCalls;
};

class KeyboardClass {
	public:
		KeyboardClass(void);
		void Clear(void);
		int ClearCalls;
};

class ControlClass {
	public:
		ControlClass(void);
		ControlClass(unsigned id, int x, int y, int w, int h, unsigned flags, int sticky);
		ControlClass & Add_Tail(ControlClass & object);
		KeyNumType Input(void);
		void Flag_List_To_Redraw(void);
		void Flag_To_Redraw(void);
		void Turn_On(void);
		void Turn_Off(void);
		int Draw_Me(int forced);
		static int Get_Color_Scheme(void);
		int X;
		int Y;
		int Width;
		int Height;
		unsigned Flags;
		unsigned IsToRepaint;
		unsigned IsOn;
		unsigned ID;
		ControlClass * Next;
		ControlClass * Prev;
};

class TextButtonClass : public ControlClass {
	public:
		TextButtonClass(unsigned id, int text, int style, int x, int y, int w, int h);
		int TextID;
		unsigned PrintFlags;
		unsigned IsPressed;
		char const * String;
};

class MapClass {
	public:
		MapClass(void);
		void Flag_To_Redraw(int forced);
		void Render(void);
		int FlagRedrawCalls;
		int RenderCalls;
};

class AllSurfacesClass {
	public:
		AllSurfacesClass(void);
		int SurfacesRestored;
};

class SessionClass {
	public:
		SessionClass(void);
		GameType Type;
};

class ListClass {
	public:
		ListClass(void);
		int Count(void);
		void * Get_Item(int index);
		void Remove_Item(void * item);
		void Flag_To_Redraw(void);
		void * Items[64];
		int ItemCount;
		int FlagRedrawCalls;
		int RemoveCalls;
};

class NodeNameType {
	public:
		NodeNameType(void);
		char Name[64];
};

template <typename T>
class DynamicVectorClass {
	public:
		DynamicVectorClass(void);
		int Count(void);
		T & operator[](int index);
		void Clear(void);
		void Add(T item);
		T Items[64];
		int ItemCount;
};

template <typename T>
DynamicVectorClass<T>::DynamicVectorClass(void)
{
	ItemCount = 0;
}

template <typename T>
int DynamicVectorClass<T>::Count(void)
{
	return ItemCount;
}

template <typename T>
T & DynamicVectorClass<T>::operator[](int index)
{
	return Items[index];
}

template <typename T>
void DynamicVectorClass<T>::Clear(void)
{
	ItemCount = 0;
}

template <typename T>
void DynamicVectorClass<T>::Add(T item)
{
	if (ItemCount < 64) {
		Items[ItemCount] = item;
		ItemCount++;
	}
}

extern GraphicBufferClass VisiblePage;
extern GraphicBufferClass SeenBuff;
extern GraphicBufferClass HidPage;
extern PaletteClass CCPalette;
extern KeyboardClass * Keyboard;
extern MapClass Map;
extern AllSurfacesClass AllSurfaces;
extern SessionClass Session;

class IPXClass {
	public:
		IPXClass(void);
		int Is_IPX(void);
		int Active;
};

extern IPXClass Ipx;

// Shipped `GadgetClass::Get_Color_Scheme()`; the flattened hierarchy
// carries the static on ControlClass.
typedef ControlClass GadgetClass;

void Set_Logic_Page(GraphicBufferClass & page);
void Hide_Mouse(void);
void Show_Mouse(void);
void Call_Back(void);
bool Main_Loop(void);
void Load_Title_Page(bool);
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int text, int x, int y, int w);
void Fancy_Text_Print(char const * text, int x, int y, int fore, int back, int flags);
void Fancy_Text_Print(int text, int x, int y, int fore, int back, int flags);
char const * Text_String(int text);
GameType Select_Serial_Dialog(void);

struct MplayerStubRecord {
	int SetLogicPageCalls;
	int HideMouseCalls;
	int ShowMouseCalls;
	int CallBackCalls;
	int MainLoopCalls;
	int LoadTitleCalls;
	int DialogBoxCalls;
	int DrawCaptionCalls;
	int FancyTextIntCalls;
	int FancyTextStrCalls;
	int TextStringCalls;
	int SerialDialogCalls;
	int TurnOnCalls;
	int TurnOffCalls;
	int AddTailCalls;
	int FlagListRedrawCalls;
	int FlagRedrawCalls;
	int DrawMeCalls;
	int InputCalls;
	int KeyboardClearCalls;
	int PaletteSetCalls;
	int ButtonCtorCalls;
	int LastDialogX;
	int LastDialogY;
	int LastDialogW;
	int LastDialogH;
	int LastCaptionText;
	int LastCaptionX;
	int LastCaptionY;
	int LastCaptionW;
	int LastFancyTextId;
	int LastFancyX;
	int LastFancyY;
	int LastFancyFlags;
	int LastTurnOnId;
	int LastTurnOffId;
	int LastDrawMeId;
	int LastDrawMeForced;
	int LastButtonId;
	int LastButtonText;
	int LastButtonX;
	int LastButtonY;
	int LastButtonW;
	int LastButtonH;
	int LastAddTailThisId;
	int LastAddTailObjectId;
	int LastTextStringId;
	char LastFancyText[64];
};

extern MplayerStubRecord StubRecord;
extern int StubKeys[64];
extern int StubKeyCount;
extern int StubKeyIndex;
extern int StubMainLoopResults[16];
extern int StubMainLoopResultCount;
extern int StubMainLoopResultIndex;
extern int StubSerialResult;
extern int StubColorScheme;

void Stub_Reset(void);
void Stub_PushKey(int key);
void Stub_ClearKeys(void);
void Stub_SetMainLoopResults(int const * results, int count);
void Stub_ListAdd(ListClass * list, char const * text);
NodeNameType * Stub_NewNodeName(char const * name);

#endif
