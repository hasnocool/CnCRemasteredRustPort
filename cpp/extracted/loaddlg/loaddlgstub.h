#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `loaddlg.cpp` needs from the object model -- the Red Alert copy.
//
// `REDALERT/LOADDLG.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is 325 own live lines and the class
// names it reaches are `LoadOptionsClass` (the module, `LOADDLG.H`: plain,
// `Style` + the `Files` vector), `FileEntryClass` (the module's data record),
// the gadgets the live lines construct and drive (`GadgetClass`,
// `ControlClass`, `ToggleClass`, `TextButtonClass`, `EditClass`, `ListClass`),
// and the timer the load/save branches build (`CDTimerClass<SystemTimerClass>`).
// The chain is de-virtualised here the way `loaddlgstub.h` does for the
// Tiberian Dawn sibling:
//
//   * `LinkClass` is flattened into `GadgetClass`: `Next`/`Prev`, `Get_Next`,
//     `Add_Tail` (`LINK.CPP` verbatim) and the list walks.
//   * `GadgetClass`'s constructor is `GADGET.CPP:109-116`; `Draw_Me` is the
//     shipped gate, `Set_Focus`/`Clear_Focus` are `GADGET.CPP` without the
//     rendering, `Extract_Gadget` is `CONTROL.CPP`'s shipped walk, and `Input`
//     is replaced by a scripted key source so the dialog's own switch is
//     observable.
//   * `ControlClass` is `CONTROL.CPP:69-75`.
//   * `ToggleClass` is `TOGGLE.CPP:62-67`, with `Turn_On`/`Turn_Off`
//     (`TOGGLE.CPP:86-112`) setting `IsOn` and flagging the redraw.
//   * `TextButtonClass`'s int-text constructor is `TEXTBTN.CPP:140-157`
//     (the `-1` height measurement; the print is `PG_TO_FIX`-disabled) and
//     `Set_Text` is `TEXTBTN.CPP:223-259`.
//   * `EditClass`'s constructor is `EDIT.CPP:80-109` (`ControlClass(...,
//     LEFTPRESS)` + `Color = Get_Color_Scheme()` + `Set_Text`) and `Set_Text`
//     is `EDIT.CPP:142-148`; the `-1` height is `FontHeight+1`.
//   * `ListClass` carries the reached members of `LIST.CPP:79-112` with the
//     never-observed scroll bar omitted (`Add_Item`, `Remove_Item`,
//     `Get_Item`, `Current_Index`), and the `List` container is the shipped
//     `DynamicVectorClass<char const *>` narrowed to
//     `Add`/`Delete`/`Clear`/`Count`/`operator[]`, bounded at 64 slots.
//   * `Files` is `DynamicVectorClass<FileEntryClass *>` (`LOADDLG.H:85`) with
//     `Add`/`Clear`/`Count`/`operator[]` and a zeroed fixture backing store, so
//     an empty list indexes deterministically on both sides.
//   * `CDTimerClass<SystemTimerClass>` is the shipped countdown timer
//     (`FTIMER.H:460-476`), flattened to the reached assignment and conversion.
//
// The window layer, the display pages, the palette, the text printer/lookup and
// the fixed font metrics are declared here and recorded by `loaddlgstub.cpp`
// (C++) and `rust/cnc_loaddlg` (Rust). `Session.Type` and `Theme` are the
// shipped globals; the message box, the keyboard clear, `MFCD::Retrieve`, the
// save-game layer and `Speak` are recorders.
//
// `CNC_ID` is an observability field, not shipped state: it labels each gadget
// and page in the differential record so the two sides can be compared without
// sharing addresses.
//
// Shipped values pinned here, from the Red Alert headers: the operation mode
// `NONE` 0, `LOAD` 1, `SAVE` 2, `WWDELETE` 3 (`LOADDLG.H:50-58`); the dialog
// strings `TXT_LOAD_MISSION` 35, `TXT_SAVE_MISSION` 36, `TXT_DELETE_MISSION`
// 37, `TXT_LOAD_BUTTON` 38, `TXT_SAVE_BUTTON` 39, `TXT_DELETE_BUTTON` 40,
// `TXT_CANCEL` 19, `TXT_NONE` 0, `TXT_YES` 13, `TXT_NO` 14,
// `TXT_MISSION_DESCRIPTION` 160, `TXT_ERROR_LOADING_GAME` 180,
// `TXT_OBSOLETE_SAVEGAME` 181, `TXT_MUSTENTER_DESCRIPTION` 182,
// `TXT_ERROR_SAVING_GAME` 183, `TXT_DELETE_FILE_QUERY` 184, `TXT_NO_SAVES`
// 304, `TXT_GAME_WAS_SAVED` 349, `TXT_SPACE_CANT_SAVE` 350, `TXT_LOADING`
// 357 (`CONQUER.H`); `TPF_6PT_GRAD` 6, `TPF_NOSHADOW` 0x0010, `TPF_CENTER`
// 0x0100, `TPF_USE_GRAD_PAL` 0x4000 (`DEFINES.H:2860-2895`); `KN_RETURN`
// 0x100D, `KN_ESC` 0x101B, `KN_NONE` 0, `KN_BUTTON` 0x8000
// (`WIN32LIB/KEYBOARD.H`); `LEFTPRESS` 1, `LEFTRELEASE` 4, `KEYBOARD` 256
// (`GADGET.H`); `GAME_NORMAL` 0, `GAME_SKIRMISH` 5 (`SESSION.H:115-127`);
// `CC_GREEN` 3 (`DEFINES.H`); `SAVE_GAME_DISK_SPACE` `1024*4096`
// (`DEFINES.H`); `RESFACTOR` 2 (`DEFINES.H:221-226`, the WIN32 build);
// `DESCRIP_MAX` 44 (`DEFINES.H:2911`); `TICKS_PER_SECOND` 15
// (`DEFINES.H:3123`).

#ifndef LOADDLGSTUB_H
#define LOADDLGSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define TRUE 1
#define FALSE 0

/* The shipped build is the WIN32 one, so the resolution factor is 2. */
#define RESFACTOR 2
#define DESCRIP_MAX 44
#define _MAX_NAME 256
#define _MAX_EXT 256
#define TICKS_PER_SECOND 15
#define SAVE_GAME_DISK_SPACE (1024*4096)

/* `COMPAT.H`, `WIN32LIB/KEYBOARD.H`. */
typedef int KeyNumType;
#define KN_NONE   0x0000
#define KN_RETURN 0x100D
#define KN_ESC    0x101B
#define KN_BUTTON 0x8000

/* `DEFINES.H:2851-2895`'s `TextPrintType`. */
typedef unsigned short TextPrintType;
#define TPF_6PT_GRAD     0x0006
#define TPF_NOSHADOW     0x0010
#define TPF_CENTER       0x0100
#define TPF_USE_GRAD_PAL 0x4000
#define TPF_BUTTON       (TPF_CENTER|TPF_6PT_GRAD|TPF_NOSHADOW)
#define TPF_TEXT         (TPF_6PT_GRAD|TPF_NOSHADOW)

/* `CONQUER.H`. */
#define TXT_NONE                  0
#define TXT_YES                   13
#define TXT_NO                    14
#define TXT_CANCEL                19
#define TXT_LOAD_MISSION          35
#define TXT_SAVE_MISSION          36
#define TXT_DELETE_MISSION        37
#define TXT_LOAD_BUTTON           38
#define TXT_SAVE_BUTTON           39
#define TXT_DELETE_BUTTON         40
#define TXT_MISSION_DESCRIPTION   160
#define TXT_ERROR_LOADING_GAME    180
#define TXT_OBSOLETE_SAVEGAME     181
#define TXT_MUSTENTER_DESCRIPTION 182
#define TXT_ERROR_SAVING_GAME     183
#define TXT_DELETE_FILE_QUERY     184
#define TXT_NO_SAVES              304
#define TXT_GAME_WAS_SAVED        349
#define TXT_SPACE_CANT_SAVE       350
#define TXT_LOADING               357

/* `DEFINES.H`'s palette constants. */
#define CC_GREEN 3
#define TBLACK 0

/* `SESSION.H:115-127`. */
typedef enum GameEnum {
	GAME_NORMAL = 0,
	GAME_MODEM = 1,
	GAME_NULL_MODEM = 2,
	GAME_IPX = 3,
	GAME_INTERNET = 4,
	GAME_SKIRMISH = 5
} GameType;

/* `DEFINES.H`'s house enumerator; the record only carries it. */
typedef int HousesType;

/* `DEFINES.H:3498-3512`, narrowed to the recorded colour. */
struct RemapControlType {
	int CNC_Color;
};

/* `WIN32LIB/MISC.H:105-127`. */
struct SurfaceMonitorClass {
	int SurfacesRestored;
};

extern SurfaceMonitorClass AllSurfaces;

/* `WIN32LIB/GBUFFER.H`'s buffer/viewport, narrowed to the reached surface. */
class GraphicViewPortClass {
	public:
		int Width;
		int Height;
		int CNC_ID;

		int Get_Width(void) { return Width; }
		int Get_Height(void) { return Height; }

		void Clear(void);
};

extern GraphicViewPortClass SeenBuff;
extern GraphicViewPortClass SeenPage;

GraphicViewPortClass * Set_Logic_Page(GraphicViewPortClass & page);

/* `MIXFILE.H`'s `MixFileClass<CCFileClass>::Retrieve`. */
class MFCD {
	public:
		static void const * Retrieve(char const * filename);
};

/* `MSGBOX.H:40-48`. */
class WWMessageBox {
	public:
		WWMessageBox(int caption=TXT_NONE) { (void)caption; }
		int Process(int msg, int b1txt=TXT_NONE, int b2txt=TXT_NONE,
			int b3txt=TXT_NONE);
};

/* `THEME.H:38-90`, narrowed to the reached call. */
class ThemeClass {
	public:
		void Fade_Out(void);
};

extern ThemeClass Theme;

/* `SESSION.H:459-520`, narrowed to the reached member. */
class SessionClass {
	public:
		GameType Type;
};

extern SessionClass Session;

/* `JSHELL.H:59-92`'s keyboard, narrowed to the reached call. */
class KeyboardClass {
	public:
		void Clear(void);
};

extern KeyboardClass * Keyboard;

/* `PALETTE.H`'s palette, narrowed to `Set`. */
class PaletteClass {
	public:
		void Set(void);
};

extern PaletteClass GamePalette;

/* `FUNCTION.H:477-482`'s voice layer. */
#define VOX_SAVE1 0
#define VOX_LOAD1 1
void Speak(int voice);
bool Is_Speaking(void);

/* The window layer, recorded. */
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int id, int x, int y, int w);
void Fancy_Text_Print(int text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flags);
void Hide_Mouse(void);
void Show_Mouse(void);
void Call_Back(void);
int Main_Loop(void);

/* `FUNCTION.H`'s text lookup and fixed font metrics. */
char const * Text_String(int text);
int String_Pixel_Width(char const * text);
int Char_Pixel_Width(char c);
extern int FontHeight;
extern int FontYSpacing;
extern int FontXSpacing;

/* `FUNCTION.H`'s save-game layer, recorded. */
int Load_Game(int number);
int Save_Game(int number, char * description);
int Disk_Space_Available(void);
extern "C" int unlink(char const * path) noexcept;

/* `FUNCTION.H`'s string trim (`READLINE.CPP`). */
void strtrim(char * string);

/* `<stdlib.h>`'s path split and integer parse, narrowed to the unit's use. */
void _splitpath(char const * path, char * drive, char * dir, char * name,
	char * ext);
int atoi(char const * text);

/* `VECTOR.H`'s `DynamicVectorClass<T>`, narrowed to the reached surface. */
template<class T>
class DynamicVectorClass {
	public:
		DynamicVectorClass(void)
		{
			ActiveCount = 0;
			for (int i = 0; i < 64; i++) {
				Items[i] = (T)0;
			}
		}

		int Add(T const & object)
		{
			if (ActiveCount >= 64) {
				return(false);
			}
			Items[ActiveCount++] = object;
			return(true);
		}

		int Delete(T const & object)
		{
			int index = ID(object);
			if (index != -1) {
				return(Delete(index));
			}
			return(false);
		}

		int Delete(int index)
		{
			if (index < ActiveCount) {
				ActiveCount--;
				for (int i = index; i < ActiveCount; i++) {
					Items[i] = Items[i+1];
				}
				return(true);
			}
			return(false);
		}

		void Clear(void) { ActiveCount = 0; }

		int Count(void) const { return(ActiveCount); }

		int ID(T const & object)
		{
			for (int index = 0; index < Count(); index++) {
				if (Items[index] == object) return(index);
			}
			return(-1);
		}

		T & operator[](unsigned index) { return(Items[index]); }
		T const & operator[](unsigned index) const { return(Items[index]); }

	private:
		T Items[64];
		int ActiveCount;
};

/* The differential record, repeated in `loaddlgstub.cpp`, the harness and the
** crate's `#[repr(C)] CNC_LoadDlg_Record`. */
struct CNC_LoadDlg_Record {
	int MessageCalls;
	int MessageText[8];

	int AddTailCalls;
	int AddTailThisID[8];
	int AddTailListID[8];
	int AddTailThisX[8];
	int AddTailThisY[8];
	int AddTailThisW[8];
	int AddTailThisH[8];
	int AddTailListX[8];
	int AddTailListY[8];
	int AddTailListW[8];
	int AddTailListH[8];

	int FlagListCalls;
	int InputCalls;
	int InputKeys[8];

	int SetLogicCalls;
	int SetLogicPages[8];

	int ListCtorCalls;
	int ListLineHeight;
	int ListLineCount;
	int ListWidth;
	int ListHeight;

	int EditCtorCalls;
	int EditWidth;
	int EditHeight;
	int EditTextCalls;
	int EditTextLen[8];
	int FocusCalls;
	int FocusID[8];

	int DialogBoxCalls;
	int DialogX;
	int DialogY;
	int DialogW;
	int DialogH;

	int CaptionCalls;
	int CaptionID;
	int CaptionX;
	int CaptionY;
	int CaptionW;

	int FancyCalls;
	int FancyText;
	int FancyX;
	int FancyY;
	int FancyFore;
	int FancyBack;
	int FancyFlags;

	int HideMouseCalls;
	int ShowMouseCalls;
	int HiddenClearCalls;
	int VisibleClearCalls;
	int PaletteCalls;
	int LoadGameCalls;
	int SaveGameCalls;
	int DiskSpaceCalls;
	int UnlinkCalls;
	int SprintfCalls;

	int ClearListRemoves;
	int GetItemCalls;

	int KeyboardCalls;
	int ThemeCalls;
	int SpeakCalls;
	int SpeakingCalls;
	int RetrieveCalls;
	int DrawAllCalls;
	int ExtractCalls;
	int ToggleOnCalls;
	int ToggleOffCalls;
};

extern "C" const struct CNC_LoadDlg_Record *CNC_LoadDlg_Record_Get(void);
extern "C" void CNC_LoadDlg_Record_Reset(void);
extern "C" void CNC_LoadDlg_Push_Input(int key);
extern "C" void CNC_LoadDlg_Push_Message(int result);

/* The differential recorders. */
void CNC_Record_Message(int text);
void CNC_Record_AddTail(int this_kind, int this_id, int this_x, int this_y,
	int this_w, int this_h, int list_kind, int list_id, int list_x, int list_y,
	int list_w, int list_h);
void CNC_Record_FlagList(void);
void CNC_Record_Input(int key);
void CNC_Record_SetLogicPage(int page);
void CNC_Record_ListCtor(int width, int height, int line_height,
	int line_count);
void CNC_Record_EditCtor(int width, int height);
void CNC_Record_EditText(char const * text, int max_len);
void CNC_Record_Focus(int id);
void CNC_Record_DialogBox(int x, int y, int w, int h);
void CNC_Record_Caption(int id, int x, int y, int w);
void CNC_Record_Fancy(int text, int x, int y, int fore, int back, int flags);
void CNC_Record_HideMouse(void);
void CNC_Record_ShowMouse(void);
void CNC_Record_HiddenClear(void);
void CNC_Record_VisibleClear(void);
void CNC_Record_Palette(void);
void CNC_Record_LoadGame(int number);
void CNC_Record_SaveGame(int number, char const * description);
void CNC_Record_DiskSpace(int available);
void CNC_Record_Unlink(char const * path);
void CNC_Record_Sprintf(char const * buffer);
void CNC_Record_ClearListRemove(void);
void CNC_Record_GetItem(int index);
void CNC_Record_Keyboard(void);
void CNC_Record_Theme(void);
void CNC_Record_Speak(void);
void CNC_Record_Speaking(void);
void CNC_Record_Retrieve(void);
void CNC_Record_DrawAll(int forced);
void CNC_Record_Extract(void);
void CNC_Record_ToggleOn(void);
void CNC_Record_ToggleOff(void);
KeyNumType CNC_Next_Input(void);

/* The shipped gadget closure, inline so cpp2rust translates it. */

class GadgetClass {
	public:
		typedef enum FlagEnum {
			LEFTPRESS   = 0x0001,
			LEFTRELEASE = 0x0004,
			KEYBOARD    = 0x0100
		} FlagEnum;

		GadgetClass(void);
		GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky=false);

		GadgetClass & Add_Tail(GadgetClass & object);
		GadgetClass * Get_Next(void) const { return Next; }

		void Set_Focus(void);
		void Clear_Focus(void);
		int Has_Focus(void) const { return((Flags & KEYBOARD) != 0); }

		void Flag_To_Redraw(void) { IsToRepaint = true; }
		void Flag_List_To_Redraw(void);
		void Draw_All(bool forced=true);
		KeyNumType Input(void);
		virtual int Draw_Me(int forced=false);

		static RemapControlType * Get_Color_Scheme(void);

		int X;
		int Y;
		int Width;
		int Height;

		unsigned Flags;
		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;

		GadgetClass * Next;
		GadgetClass * Prev;

		unsigned CNC_Kind;
		unsigned CNC_ID;

		static GadgetClass * Focused;
};

class ControlClass : public GadgetClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h,
			unsigned flags=LEFTPRESS, int sticky=false);

		GadgetClass * Extract_Gadget(int id);

		unsigned ID;

	protected:
		GadgetClass * Peer;
};

class ToggleClass : public ControlClass {
	public:
		ToggleClass(unsigned id, int x, int y, int w, int h);

		void Turn_On(void);
		void Turn_Off(void);

		unsigned IsPressed;
		unsigned IsOn;
		unsigned IsToggleType;
};

class TextButtonClass : public ToggleClass {
	public:
		TextButtonClass(unsigned id, int text, TextPrintType style, int x,
			int y, int w=-1, int h=-1, int blackborder=false);

		void Set_Text(int text, bool resize=false);
		void Set_Text(char const * text, bool resize=false);

	protected:
		unsigned IsBlackBorder;
		char const * String;
		TextPrintType PrintFlags;
};

class EditClass : public ControlClass {
	public:
		typedef enum EditStyle {
			ALPHA        = 0x0001,
			NUMERIC      = 0x0002,
			MISC         = 0x0004,
			UPPERCASE    = 0x0008,
			ALPHANUMERIC = (int)ALPHA|(int)NUMERIC|(int)MISC
		} EditStyle;

		EditClass(int id, char * text, int max_len, TextPrintType flags,
			int x, int y, int w=-1, int h=-1, EditStyle style=ALPHANUMERIC);

		void Set_Text(char * text, int max_len);
		void Set_Focus(void);

		TextPrintType TextFlags;
		EditStyle EditFlags;
		char * String;
		int MaxLength;
		int Length;
		RemapControlType * Color;
		int IsReadOnly;
};

class ListClass : public ControlClass {
	public:
		ListClass(int id, int x, int y, int w, int h, TextPrintType flags,
			void const * up, void const * down);

		int Add_Item(char const * text);
		void Remove_Item(char const * text);

		int Count(void) { return List.Count(); }
		int Current_Index(void) const { return SelectedIndex; }
		char const * Get_Item(int index) const;

		TextPrintType TextFlags;
		DynamicVectorClass<char const *> List;
		int LineHeight;
		int LineCount;
		int SelectedIndex;
		int CurrentTopIndex;
};

/* `GADGET.CPP:109-116`, body verbatim. */
inline GadgetClass::GadgetClass(int x, int y, int w, int h, unsigned flags,
	int sticky)
{
	X = x;
	Y = y;
	Width = w;
	Height = h;
	Flags = flags;
	IsToRepaint = false;
	IsSticky = sticky;
	IsDisabled = false;

	if (IsSticky) {
		Flags |= LEFTPRESS|LEFTRELEASE;
	}

	Next = NULL;
	Prev = NULL;
	CNC_Kind = 0;
	CNC_ID = 0;
}

inline GadgetClass::GadgetClass(void)
{
	X = 0;
	Y = 0;
	Width = 0;
	Height = 0;
	Flags = 0;
	IsToRepaint = false;
	IsSticky = false;
	IsDisabled = false;
	Next = NULL;
	Prev = NULL;
	CNC_Kind = 0;
	CNC_ID = 0;
}

/* `LINK.CPP`'s `Add_Tail`, body verbatim over the flattened fields. */
inline GadgetClass & GadgetClass::Add_Tail(GadgetClass & object)
{
	CNC_Record_AddTail((int)CNC_Kind, (int)CNC_ID, X, Y, Width, Height,
		(int)object.CNC_Kind, (int)object.CNC_ID, object.X, object.Y,
		object.Width, object.Height);

	GadgetClass * ptr = &object;

	while (ptr->Next) {
		ptr = ptr->Next;
	}

	ptr->Next = this;
	Prev = ptr;
	Next = NULL;

	GadgetClass * link = this;

	while (link->Prev) {
		link = link->Prev;
	}

	return(*link);
}

/* `GADGET.CPP`'s `Set_Focus`, without the rendering side. */
inline void GadgetClass::Set_Focus(void)
{
	if (Focused) {
		Focused->Flag_To_Redraw();
		Focused->Clear_Focus();
	}
	Flags |= KEYBOARD;
	Focused = this;
	CNC_Record_Focus((int)CNC_ID);
}

/* `GADGET.CPP`'s `Clear_Focus`, body verbatim. */
inline void GadgetClass::Clear_Focus(void)
{
	if (Focused == this) {
		Flags &= ~KEYBOARD;
		Focused = 0;
	}
}

inline void GadgetClass::Flag_List_To_Redraw(void)
{
	CNC_Record_FlagList();

	GadgetClass * gadget = this;

	while (gadget != NULL) {
		gadget->IsToRepaint = true;
		gadget = gadget->Get_Next();
	}
}

/* `GADGET.CPP`'s `Draw_All`, body verbatim. */
inline void GadgetClass::Draw_All(bool forced)
{
	CNC_Record_DrawAll((int)forced);

	GadgetClass * gadget = this;

	while (gadget != NULL) {
		gadget->Draw_Me(forced);
		gadget = gadget->Get_Next();
	}
}

/* `GADGET.CPP:383-391`, body verbatim. */
inline int GadgetClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

/* The scripted key source stands in for the shipped input dispatcher. */
inline KeyNumType GadgetClass::Input(void)
{
	KeyNumType key = CNC_Next_Input();
	CNC_Record_Input((int)key);
	return(key);
}

/* `CONTROL.CPP:69-75`. */
inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h,
	unsigned flags, int sticky) :
	GadgetClass(x, y, w, h, flags, sticky),
	ID(id),
	Peer(0)
{
	CNC_Kind = 1;
	CNC_ID = id;
}

/* `CONTROL.CPP`'s `Extract_Gadget`, the shipped walk. */
inline GadgetClass * ControlClass::Extract_Gadget(int id)
{
	CNC_Record_Extract();

	ControlClass * gadget = this;

	while (gadget != NULL) {
		if (gadget->ID == (unsigned)id) {
			return(gadget);
		}
		gadget = (ControlClass *)gadget->Get_Next();
	}
	return(NULL);
}

/* `TOGGLE.CPP:62-67`. */
inline ToggleClass::ToggleClass(unsigned id, int x, int y, int w, int h) :
	ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true),
	IsPressed(false),
	IsOn(false),
	IsToggleType(false)
{
	CNC_Kind = 2;
}

/* `TOGGLE.CPP:86-90`. */
inline void ToggleClass::Turn_On(void)
{
	IsOn = true;
	Flag_To_Redraw();
	CNC_Record_ToggleOn();
}

/* `TOGGLE.CPP:108-112`. */
inline void ToggleClass::Turn_Off(void)
{
	IsOn = false;
	Flag_To_Redraw();
	CNC_Record_ToggleOff();
}

/* `TEXTBTN.CPP:140-157`. */
inline TextButtonClass::TextButtonClass(unsigned id, int text,
	TextPrintType style, int x, int y, int w, int h, int blackborder) :
	ToggleClass(id, x, y, w, h),
	IsBlackBorder(blackborder),
	String(0)
{
	PrintFlags = style;
	Set_Text(text);

	if (w == -1 || h == -1) {
		if (w == -1) {
			Width = String_Pixel_Width(String)+8;
		}
		if (h == -1) {
			Height = FontHeight + FontYSpacing + 2;
		}
	}

	CNC_Kind = 3;
}

/* `TEXTBTN.CPP:223-233`, without the renderer. */
inline void TextButtonClass::Set_Text(char const * text, bool resize)
{
	String = text;
	Flag_To_Redraw();
	if (resize && String) {
		Width = String_Pixel_Width(String)+8;
		Height = FontHeight + FontYSpacing + 2;
	}
}

inline void TextButtonClass::Set_Text(int text, bool resize)
{
	if (text != TXT_NONE) {
		Set_Text(Text_String(text), resize);
	}
}

/* `EDIT.CPP:80-109`, body verbatim (rendering calls `PG_TO_FIX`-disabled). */
inline EditClass::EditClass(int id, char * text, int max_len,
	TextPrintType flags, int x, int y, int w, int h, EditStyle style) :
	ControlClass(id, x, y, w, h, LEFTPRESS),
	String(text)
{
	TextFlags = flags & ~(TPF_CENTER);
	EditFlags = style;
	Set_Text(text, max_len);
	Color = GadgetClass::Get_Color_Scheme();

	if (w == -1 || h == -1) {
		if (h == -1) {
			Height = FontHeight+1;
		}
		if (w == -1) {
			if (strlen(String) > 0) {
				Width = String_Pixel_Width(String) + 6;
			} else {
				Width = ((Char_Pixel_Width('X')+FontXSpacing) * (MaxLength+1)) + 2;
			}
		}
	}

	IsReadOnly = 0;

	CNC_Record_EditCtor(Width, Height);
	CNC_Kind = 4;
}

/* `EDIT.CPP:142-148`, body verbatim. */
inline void EditClass::Set_Text(char * text, int max_len)
{
	String = text;
	MaxLength = max_len-1;
	Length = strlen(String);
	Flag_To_Redraw();
	CNC_Record_EditText(String, max_len);
}

/* `EDIT.CPP:465-472`. */
inline void EditClass::Set_Focus(void)
{
	Length = 0;
	if (String) {
		Length = strlen(String);
	}
	GadgetClass::Set_Focus();
}

/* `LIST.CPP:79-112`, with the never-observed scroll bar omitted. */
inline ListClass::ListClass(int id, int x, int y, int w, int h,
	TextPrintType flags, void const * up, void const * down) :
	ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE|KEYBOARD, false)
{
	(void)up;
	(void)down;
	TextFlags = flags;
	SelectedIndex = 0;
	CurrentTopIndex = 0;
	LineHeight = FontHeight+FontYSpacing-1;
	LineCount = (h-1) / LineHeight;
	CNC_Record_ListCtor(w, h, LineHeight, LineCount);
	CNC_Kind = 7;
}

/* `LIST.CPP:139-163`, without the never-reached scroll bar. */
inline int ListClass::Add_Item(char const * text)
{
	if (text) {
		List.Add(text);
		Flag_To_Redraw();
	}
	return(List.Count() - 1);
}

/* `LIST.CPP:198-239`, with the never-true slider half left out. */
inline void ListClass::Remove_Item(char const * text)
{
	if (text) {
		List.Delete(text);

		if (SelectedIndex >= List.Count()) {
			SelectedIndex--;
			if (SelectedIndex < 0) {
				SelectedIndex = 0;
			}
		}
		if (CurrentTopIndex >= List.Count()) {
			CurrentTopIndex--;
			if (CurrentTopIndex < 0) {
				CurrentTopIndex = 0;
			}
		}
	}
	CNC_Record_ClearListRemove();
}

/* `LIST.CPP:417-421`, body verbatim. */
inline char const * ListClass::Get_Item(int index) const
{
	CNC_Record_GetItem(index);
	if (List.Count() == 0) return (NULL);

	index = (index < List.Count()-1) ? index : List.Count()-1;
	return(List[index]);
}

/* `JSHELL.H:364-378`'s system tick source, narrowed to the timer's use. */
class SystemTimerClass {
	public:
		cnc_long operator () (void) const { return(0); }
		operator cnc_long (void) const { return(0); }
};

/* `FTIMER.H:460-476`'s countdown timer, flattened to the reached assignment
** and conversion. The conversion counts down so a fixture cannot spin. */
template<class T>
class CDTimerClass {
	public:
		CDTimerClass(cnc_ulong set=0) : DelayTime(set) {}

		CDTimerClass & operator=(cnc_ulong set)
		{
			DelayTime = set;
			return(*this);
		}

		operator cnc_ulong(void)
		{
			if (DelayTime > 0) {
				DelayTime--;
			}
			return(DelayTime);
		}

		cnc_ulong DelayTime;
};

#endif
