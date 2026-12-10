// Stub closure for REDALERT/MPGSET.CPP (cnc_mpgset): the reached
// slice of the settings-dialog machinery -- INIClass over a
// scripted load/device value, FileClass/RawFileClass name capture,
// gadget/list classes with a scripted Input() queue, and the
// dialog backdrop/theme/mouse recorders. The unit body sits under
// #ifdef DVD, which the shipped DEFINES.H defines unconditionally
// (RESFACTOR 2 under WIN32), so this code is live in the shipped
// build (254 own live lines with the umbrella on); the inner
// MCIMPEG blocks stay off, exactly as shipped. mpgsetstub.cpp is
// translated with the unit; lib.rs mirrors the record accessors.
#ifndef MPGSETSTUB_H
#define MPGSETSTUB_H

#define DVD 1

#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <strings.h>
#include <ctype.h>

#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif

#define RESFACTOR 2
#define CONFIG_FILE_NAME "REDALERT.INI"
#define THEME_CRUS 1
#define TXT_OK 100
#define TXT_CANCEL 101
#define TXT_NONE 102
#define TBLACK 0
#define TPF_CENTER 0x0001
#define TPF_TEXT 0x0002
#define TPF_BUTTON 0x0004

typedef int KeyNumType;
#define KN_BUTTON 0x8000
#define KN_ESC 0x1B
#define KN_UP 0x26
#define KN_DOWN 0x28
#define KN_RETURN 0x0D

class FileClass {
	public:
		char FileName[256];
		FileClass(void) { FileName[0] = '\0'; }
		FileClass(char const *filename);
};

class RawFileClass : public FileClass {
	public:
		RawFileClass(char const *filename);
};

class INIClass {
	public:
		bool Load(FileClass &file);
		void Get_String(char const *section, char const *key, char const *def,
			char *buffer, unsigned int size);
		void Put_String(char const *section, char const *key, char const *value);
		void Save(FileClass &file);
};

class GadgetClass {
	public:
		bool IsPressed;
		int OnOff;
		GadgetClass(void) : IsPressed(false), OnOff(0) {}
		void Turn_On(void) { OnOff = 1; }
		void Turn_Off(void) { OnOff = 0; }
		void Flag_To_Redraw(void) {}
		void Flag_List_To_Redraw(void) {}
		void Draw_Me(bool forced) { (void)forced; }
		KeyNumType Input(void);
		void Add_Tail(GadgetClass &gadget);
		static int Get_Color_Scheme(void) { return 0; }
};
typedef GadgetClass ControlClass;

inline int stricmp(char const *a, char const *b)
{
	while (*a && *b) {
		int ca = tolower((unsigned char)*a);
		int cb = tolower((unsigned char)*b);
		if (ca != cb) return ca - cb;
		a++; b++;
	}
	return (int)(unsigned char)*a - (int)(unsigned char)*b;
}

class TextButtonClass : public GadgetClass {
	public:
		int ButtonId;
		int TextId;
		long long TextHash;
		int X, Y, W, H;
		TextButtonClass(int id, int text, int flags, int x, int y, int w, int h);
		TextButtonClass(int id, char const *text, int flags, int x, int y, int w, int h);
};

class ListClass : public GadgetClass {
	public:
		int ButtonId;
		int SelectedIndex;
		int ItemCount;
		char LastItem[128];
		ListClass(int id, int x, int y, int w, int h, int flags, void const *up, void const *down);
		void Add_Item(char const *item);
		void Set_Selected_Index(int index) { SelectedIndex = index; }
		int Current_Index(void) { return SelectedIndex; }
};

class MFCD {
	public:
		static void const *Retrieve(char const *filename);
};

class PaletteClass {
	public:
		void Set(void);
};
extern PaletteClass CCPalette;

class GraphicBufferClass {
	public:
		void Clear(void);
};
extern GraphicBufferClass VisiblePage;
extern void *SeenBuff;

class KeyboardClass {
	public:
		void Clear(void);
};
extern KeyboardClass *Keyboard;

class ThemeClass {
	public:
		void Fade_Out(void);
		void Queue_Song(int theme);
};
extern ThemeClass Theme;

struct AllSurfacesClass {
	bool SurfacesRestored;
	AllSurfacesClass(void) : SurfacesRestored(false) {}
};
extern AllSurfacesClass AllSurfaces;

void *Set_Logic_Page(void *page);
void Fancy_Text_Print(int text, int x, int y, int fore, int back, int flags);
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(char const *text, int x, int y, int w);
void Load_Title_Page(bool forced);
void Hide_Mouse(void);
void Show_Mouse(void);
void Call_Back(void);

struct MpgsetStubRecord {
	int IniLoadResult;
	char IniDeviceValue[256];
	int IniGetStringCalls;
	char LastGetSection[64];
	char LastGetKey[64];
	int IniPutStringCalls;
	char LastPutSection[64];
	char LastPutKey[64];
	char LastPutValue[256];
	int IniSaveCalls;
	int LoadTitleCalls;
	int DialogBoxCalls;
	int LastBoxX, LastBoxY, LastBoxW, LastBoxH;
	int DrawCaptionCalls;
	char LastCaption[64];
	int FancyCalls;
	int LastFancyText, LastFancyX, LastFancyY, LastFancyFore, LastFancyBack, LastFancyFlags;
	int HideMouseCalls;
	int ShowMouseCalls;
	int KeyboardClearCalls;
	int SetLogicPageCalls;
	int MFCDCalls;
	char LastMFCDName[64];
	int CallBackCalls;
	int ThemeFadeCalls;
	int QueueSongCalls;
	int LastSong;
	int VisibleClearCalls;
	int PaletteSetCalls;
	int InputCalls;
	int InputSeq[16];
	int InputSeqLen;
	int InputPos;
	int RawFileCtorCalls;
	char LastRawFileName[256];
	int TextButtonCtorCalls;
	int ListCtorCalls;
	int AddTailCalls;
	int AddItemCalls;
	char LastItem[128];
	int FlagListRedrawCalls;
};

#ifdef __cplusplus
extern "C" {
#endif
struct MpgsetStubRecord *CNC_MPGSET_Record_Get(void);
void CNC_MPGSET_Record_Reset(void);
void CNC_MPGSET_IniLoad_Set(int result);
void CNC_MPGSET_IniDevice_Set(char const *value);
void CNC_MPGSET_Input_Set(int index, int keynum);
void CNC_MPGSET_Input_Clear(void);
void CNC_MPGSET_Surfaces_Set(int value);
#ifdef __cplusplus
}
#endif

#endif
