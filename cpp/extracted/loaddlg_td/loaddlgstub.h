// The closure `loaddlg.cpp` needs from the object model -- the TiberianDawn
// copy.
//
// `TIBERIANDAWN/LOADDLG.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured: the unit is 284 own live lines and the six
// `*Class` names it reaches are `LoadOptionsClass` (the module, `LOADDLG.H`:
// plain, `Style` + the `Files` vector), `FileEntryClass` (the module's data
// record), and the gadgets the live lines construct and drive: `GadgetClass`,
// `ControlClass`, `TextButtonClass`, `EditClass` and `ListClass`. The chain is
// de-virtualised here the way `confdlgstub.h` and `sounddlgstub.h` do for the
// sibling dialogs:
//
//   * `LinkClass` is flattened into `GadgetClass`: `Next`/`Prev`, `Get_Next`,
//     `Add_Tail` (`LINK.CPP:353-370` verbatim) and the list walks.
//   * `GadgetClass`'s constructor is `GADGET.CPP:103-119`; `Draw_Me` is
//     `GADGET.CPP`, `Set_Focus`/`Clear_Focus` are `GADGET.CPP:721-756`
//     without the pointer bookkeeping's rendering, and `Input` is replaced by
//     a scripted key source so the dialog's own switch is observable.
//   * `ControlClass` is `CONTROL.CPP:70-74`.
//   * `TextButtonClass`'s int-text constructor is `TEXTBTN.CPP:140-166`
//     (including the `-1` height measurement) and `Set_Text` is
//     `TEXTBTN.CPP:223-259`.
//   * `EditClass`'s constructor is `EDIT.CPP:80-109` (`ControlClass(...,
//     LEFTPRESS)` + `Color = CC_GREEN` + `Set_Text`) and `Set_Text` is
//     `EDIT.CPP:142-148`.
//   * `ListClass` carries the reached members of `LIST.CPP` (constructor
//     `LIST.CPP:79-112` with the never-observed scroll bar omitted, `Add_Item`
//     `:139-183`, `Remove_Item` `:198-239` without the never-true slider half,
//     `Get_Item` `:417-421`, `Current_Index`), and the `List` container is the
//     shipped `DynamicVectorClass<char const *>` (`LIST.H:112`) narrowed to
//     `Add`/`Delete`/`Clear`/`Count`/`operator[]`, bounded at 64 slots.
//   * `Files` is `DynamicVectorClass<FileEntryClass *>` (`LOADDLG.H:85`) with
//     `Add`/`Clear`/`Count`/`operator[]` and a zeroed fixture backing store, so
//     an empty list indexes deterministically on both sides.
//
// The window layer, the display pages, the title screen, the map, the text
// printer/lookup and the fixed font metrics are declared here and recorded by
// `loaddlgstub.cpp` (C++) and `rust/cnc_loaddlg_td` (Rust). The message box is
// a scripted recorder (`CNC_LoadDlg_Push_Message`) whose return value the
// dialog's delete branch consumes.
//
// `CNC_ID` is an observability field, not shipped state: it labels each gadget
// in the differential record so the two sides can be compared without sharing
// addresses.
//
// Shipped values pinned here, from the Tiberian Dawn headers: the operation
// mode `NONE` 0, `LOAD` 1, `SAVE` 2, `WWDELETE` 3 (`LOADDLG.H:50-58`); the
// dialog strings `TXT_LOAD_MISSION` 53, `TXT_SAVE_MISSION` 54,
// `TXT_DELETE_MISSION` 55, `TXT_LOAD_BUTTON` 56, `TXT_SAVE_BUTTON` 57,
// `TXT_DELETE_BUTTON` 58, `TXT_CANCEL` 27, `TXT_NONE` 0, `TXT_YES` 18,
// `TXT_NO` 19, `TXT_MISSION_DESCRIPTION` 217, `TXT_ERROR_LOADING_GAME` 244,
// `TXT_OBSOLETE_SAVEGAME` 245, `TXT_MUSTENTER_DESCRIPTION` 246,
// `TXT_ERROR_SAVING_GAME` 247, `TXT_DELETE_FILE_QUERY` 248, `TXT_NO_SAVES`
// 648, `TXT_GAME_WAS_SAVED` 699, `TXT_SPACE_CANT_SAVE` 700, `TXT_LOADING` 707
// (`CONQUER.H`); `TPF_6PT_GRAD` 6, `TPF_NOSHADOW` 0x0010, `TPF_CENTER` 0x0100,
// `TPF_USE_GRAD_PAL` 0x4000 (`DEFINES.H:1901-1914`); `KN_RETURN` 0x100D,
// `KN_ESC` 0x101B, `KN_NONE` 0, `KN_BUTTON` 0x8000
// (`WIN32LIB/KEYBOARD.H`); `LEFTPRESS` 1 (`GADGET.H:100`); `GAME_NORMAL` 0
// (`DEFINES.H:2504`); `CC_GREEN` 3 (`DEFINES.H:2810`); `SAVE_GAME_DISK_SPACE`
// `1024*4096` (`DEFINES.H:165-166`).

#ifndef LOADDLGSTUB_H
#define LOADDLGSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define TRUE 1
#define FALSE 0

/* `COMPAT.H:41`, `WIN32LIB/KEYBOARD.H`. */
typedef int KeyNumType;
#define KN_NONE   0x0000
#define KN_RETURN 0x100D
#define KN_ESC    0x101B
#define KN_BUTTON 0x8000

/* `DEFINES.H:1901-1914`'s `TextPrintType`. */
typedef unsigned short TextPrintType;
#define TPF_6PT_GRAD     0x0006
#define TPF_NOSHADOW     0x0010
#define TPF_CENTER       0x0100
#define TPF_USE_GRAD_PAL 0x4000

/* `CONQUER.H`. */
#define TXT_NONE                  0
#define TXT_CANCEL                27
#define TXT_YES                   18
#define TXT_NO                    19
#define TXT_LOAD_MISSION          53
#define TXT_SAVE_MISSION          54
#define TXT_DELETE_MISSION        55
#define TXT_LOAD_BUTTON           56
#define TXT_SAVE_BUTTON           57
#define TXT_DELETE_BUTTON         58
#define TXT_MISSION_DESCRIPTION   217
#define TXT_ERROR_LOADING_GAME    244
#define TXT_OBSOLETE_SAVEGAME     245
#define TXT_MUSTENTER_DESCRIPTION 246
#define TXT_ERROR_SAVING_GAME     247
#define TXT_DELETE_FILE_QUERY     248
#define TXT_NO_SAVES              648
#define TXT_GAME_WAS_SAVED        699
#define TXT_SPACE_CANT_SAVE       700
#define TXT_LOADING               707

/* `GADGET.H:100`'s flag is reachable unqualified only inside a gadget
** subclass, which is the only way the unit names it. */
/* `DEFINES.H:2810`'s `CCPaletteType::CC_GREEN` (`WIN32LIB/WWSTD.H`'s GREEN). */
#define CC_GREEN 3
#define TBLACK 0

/* `DEFINES.H:165-166`. */
#define SAVE_GAME_DISK_SPACE (1024*4096)
#define _MAX_EXT 256

/* `<stdlib.h>`'s path split and integer parse, narrowed to the unit's use. */
void _splitpath(char const * path, char * drive, char * dir, char * name,
	char * ext);
int atoi(char const * text);

/* `DEFINES.H:2503-2510`. */
typedef int GameType;
#define GAME_NORMAL 0
extern GameType GameToPlay;

/* `DEFINES.H`'s house enumerator; the record only carries it. */
typedef int HousesType;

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

class GraphicBufferClass : public GraphicViewPortClass {
	public:
		GraphicBufferClass(void);
};

extern GraphicViewPortClass SeenBuff;
extern GraphicBufferClass VisiblePage;
extern GraphicBufferClass HiddenPage;
extern GraphicBufferClass HidPage;

GraphicBufferClass * Set_Logic_Page(GraphicViewPortClass & page);
GraphicBufferClass * Set_Logic_Page(GraphicViewPortClass * page);

/* `FUNCTION.H`'s shape retrieval, the title screen and the hid-page blit. */
void const * Hires_Retrieve(char const * name);
void Load_Title_Screen(char const * name, GraphicBufferClass * page,
	void * palette);
void Blit_Hid_Page_To_Seen_Buff(void);
void Set_Palette(void * palette);
extern void * Palette;
extern void * GamePalette;

/* The window layer, recorded. */
void Dialog_Box(int x, int y, int w, int h);
void Draw_Caption(int id, int x, int y, int w);
void Fancy_Text_Print(int text, int x, int y, int fore, int back,
	TextPrintType flags);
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
int unlink(char const * path);
extern int InMainLoop;

/* `FUNCTION.H`'s map call surface. */
class MapClass {
	public:
		void Flag_To_Redraw(bool complete);
		void Render(void);
};

extern MapClass Map;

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
** crate's `#[repr(C)] LoadDlgRecord`. */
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
	int EditFlagCalls;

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
	int MapFlagCalls;
	int MapRenderCalls;

	int TitleCalls;
	int BlitHidCalls;
	int PaletteCalls;
	int LoadGameCalls;
	int SaveGameCalls;
	int DiskSpaceCalls;
	int UnlinkCalls;
	int SprintfCalls;

	int ClearListRemoves;
	int GetItemCalls;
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
void CNC_Record_EditFlagToRedraw(void);
void CNC_Record_DialogBox(int x, int y, int w, int h);
void CNC_Record_Caption(int id, int x, int y, int w);
void CNC_Record_Fancy(int text, int x, int y, int fore, int back, int flags);
void CNC_Record_HideMouse(void);
void CNC_Record_ShowMouse(void);
void CNC_Record_HiddenClear(void);
void CNC_Record_VisibleClear(void);
void CNC_Record_MapFlag(bool complete);
void CNC_Record_MapRender(void);
void CNC_Record_Title(void);
void CNC_Record_BlitHid(void);
void CNC_Record_Palette(void);
void CNC_Record_LoadGame(int number);
void CNC_Record_SaveGame(int number, char const * description);
void CNC_Record_DiskSpace(int available);
void CNC_Record_Unlink(char const * path);
void CNC_Record_Sprintf(char const * buffer);
void CNC_Record_ClearListRemove(void);
void CNC_Record_GetItem(int index);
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

		unsigned ID;

	protected:
		GadgetClass * Peer;
};

class ToggleClass : public ControlClass {
	public:
		ToggleClass(unsigned id, int x, int y, int w, int h);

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
		int Color;
		int IsReadOnly;
};

class ListClass : public ControlClass {
	public:
		ListClass(int id, int x, int y, int w, int h, TextPrintType flags,
			void const * up, void const * down);

		int Add_Item(char const * text);
		void Remove_Item(char const * text);

		int Count(void) { return List.Count(); }
		int Current_Index(void) { return SelectedIndex; }
		char const * Get_Item(int index) const;

		TextPrintType TextFlags;
		DynamicVectorClass<char const *> List;
		int LineHeight;
		int LineCount;
		int SelectedIndex;
		int CurrentTopIndex;
};

/* `GADGET.CPP:103-119`, body verbatim. */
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

/* `LINK.CPP:353-370`, body verbatim over the flattened fields. */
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

/* `GADGET.CPP:721-735`, without the rendering side. */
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

/* `GADGET.CPP:751-756`, body verbatim. */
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

/* `CONTROL.CPP:70-74`. */
inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h,
	unsigned flags, int sticky) :
	GadgetClass(x, y, w, h, flags, sticky),
	ID(id),
	Peer(0)
{
	CNC_Kind = 1;
	CNC_ID = id;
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

/* `TEXTBTN.CPP:140-166`. */
inline TextButtonClass::TextButtonClass(unsigned id, int text,
	TextPrintType style, int x, int y, int w, int h, int blackborder) :
	ToggleClass(id, x, y, w, h),
	IsBlackBorder(blackborder),
	String(0)
{
	PrintFlags = style;
	Set_Text(text);

	if (w == -1 || h == -1) {
		Fancy_Text_Print(TXT_NONE, 0, 0, TBLACK, TBLACK, PrintFlags);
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
		Fancy_Text_Print(TXT_NONE, 0, 0, TBLACK, TBLACK, PrintFlags);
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

/* `EDIT.CPP:80-109`, body verbatim (rendering calls recorded). */
inline EditClass::EditClass(int id, char * text, int max_len,
	TextPrintType flags, int x, int y, int w, int h, EditStyle style) :
	ControlClass(id, x, y, w, h, LEFTPRESS),
	String(text)
{
	TextFlags = flags;
	EditFlags = style;
	Color = CC_GREEN;
	Set_Text(text, max_len);

	if (w == -1 || h == -1) {
		Fancy_Text_Print(TXT_NONE, 0, 0, TBLACK, TBLACK, TextFlags);

		if (h == -1) {
			Height = FontHeight+2;
		}
		if (w == -1) {
			if (strlen(String) > 0) {
				Width = String_Pixel_Width(String) + 6;
			} else {
				Width = (Char_Pixel_Width('X')+FontXSpacing) * (MaxLength+1) + 2;
			}
		}
	}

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
	Length = strlen(String);
	GadgetClass::Set_Focus();
}

/* `LIST.CPP:79-112`, with the never-observed scroll bar omitted. */
inline ListClass::ListClass(int id, int x, int y, int w, int h,
	TextPrintType flags, void const * up, void const * down) :
	ControlClass(id, x, y, w, h,
		GadgetClass::LEFTPRESS|GadgetClass::LEFTRELEASE|GadgetClass::KEYBOARD,
		false)
{
	(void)up;
	(void)down;
	TextFlags = flags;
	SelectedIndex = 0;
	CurrentTopIndex = 0;
	Fancy_Text_Print(TXT_NONE, 0, 0, TBLACK, TBLACK, TextFlags);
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

/* The message box: a scripted recorder. */
class CCMessageBoxClass {
	public:
		CCMessageBoxClass(void) {}
		int Process(int text, int b1=TXT_NONE, int b2=TXT_NONE,
			int b3=TXT_NONE);
};

CCMessageBoxClass CCMessageBox(void);

#endif
