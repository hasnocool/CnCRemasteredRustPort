// The closure `gscreen.cpp` needs from the object model -- the TiberianDawn
// copy.
//
// `TIBERIANDAWN/GSCREEN.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured: the unit is 105 own live lines and the
// four `*Class` names it reaches are `GScreenClass` (the module), `GadgetClass`
// (the input list), `GraphicBufferClass`/`GraphicViewPortClass` (the display
// buffers). The chain is de-virtualised here the way `confdlgstub.h` does for
// the sibling dialogs:
//
//   * `LinkClass` is flattened into `GadgetClass`: only `Next`/`Prev`,
//     `Get_Next`, `Add_Tail` and `Remove` are reached. `Add_Tail` is
//     `LINK.CPP:353-370` and `Remove` is `LINK.CPP:390-411` verbatim.
//   * `GadgetClass`'s constructor is `GADGET.CPP:103-119`; `Draw_Me` is
//     `GADGET.CPP:383-391`, `Draw_All` `GADGET.CPP:419-431`, `Flag_List_To_Redraw`
//     and `Is_List_To_Redraw` are the shipped list walks. `Input` is replaced
//     by a scripted key source (`CNC_Next_Input`) so the caller's own dispatch
//     is observable.
//   * `GraphicBufferClass`/`GraphicViewPortClass` carry only the width,
//     height, clear and blit surface the unit reaches; the renderers are
//     recorders in `gscreenstub.cpp` (C++) and `rust/cnc_gscreen_td` (Rust).
//   * The window/display layer (`Set_Logic_Page`, the mouse calls, the map,
//     the multiplayer message list, the keyboard statics) is declared, not
//     supplied by the game: every call is recorded by the two sides.
//
// `CNC_ID` is an observability field, not shipped state: it labels each page
// and gadget in the differential record so the two sides can be compared
// without sharing addresses. The three static pages get ids 0-2 and the
// shadow page allocated by `One_Time` gets id 3.
//
// Shipped values pinned here, from the Tiberian Dawn headers: `THEATER_NONE`
// is -1 (`DEFINES.H:305-333`); `KN_NONE` is 0 and `KN_BUTTON` 0x8000
// (`WIN32LIB/KEYBOARD.H:35-46,575,615,655`); `LEFTPRESS` 1, `LEFTRELEASE` 4
// and `RIGHTPRESS` 0x10 (`GADGET.H:100,104`); `ICON_PIXEL_W` is 24
// (`DEFINES.H`).

#ifndef GSCREENSTUB_H
#define GSCREENSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>

// The stub's boolean spellings, as the shipped unit uses them.
#define TRUE 1
#define FALSE 0

// `COMPAT.H:41`, `WIN32LIB/KEYBOARD.H:35-46,575,615,655`.
typedef int KeyNumType;
typedef int BOOL;
#define KN_NONE   0x0000
#define KN_BUTTON 0x8000

// `DEFINES.H:305-333`.
typedef enum TheaterType {
	THEATER_NONE = -1
} TheaterType;

// `MOUSE.H`'s mouse cursor selector; the unit only forwards it.
typedef int MouseType;

// The save/load "no initialisation" tag.
class NoInitClass {};

// `CELL.H`'s cell, the base `GScreenClass` vector is declared over.
class CellClass {};

// `VECTOR.H`'s `VectorClass<T>`, narrowed to the default constructor the
// base chain calls. `GScreenClass` never reads a vector member.
template<class T>
class VectorClass {
	public:
		VectorClass(void) {}
};

// `WIN32LIB/GBUFFER.H:230-320`'s viewport, as the module uses it.
class GraphicViewPortClass {
	public:
		int Width;
		int Height;
		int CNC_ID;

		int Get_Width(void) { return Width; }
		int Get_Height(void) { return Height; }

		void Blit(GraphicViewPortClass & dest, int sx, int sy, int dx, int dy,
			int w, int h, int override_);
};

// `WIN32LIB/GBUFFER.H`'s buffer.
class GraphicBufferClass : public GraphicViewPortClass {
	public:
		GraphicBufferClass(void);
		GraphicBufferClass(int w, int h);

		void Clear(void);
		char * Get_Buffer(void) { return Buffer; }

		char Buffer[8];
};

// `EXTERNS.H` / `DRAWBUFF.H:62`.
extern GraphicViewPortClass SeenBuff;
extern GraphicBufferClass HidPage;
extern GraphicBufferClass HiddenPage;

// `WIN32LIB/GBUFFER.H:211-212`, recorded.
GraphicBufferClass * Set_Logic_Page(GraphicViewPortClass & page);
GraphicBufferClass * Set_Logic_Page(GraphicViewPortClass * page);

// `JSHELL.H:43-58`'s keyboard shim, narrowed to the four statics the unit
// calls. The recorders are the second TU's.
class Keyboard {
	public:
		static KeyNumType Check(void);
		static KeyNumType Get(void);
		static int Mouse_X(void);
		static int Mouse_Y(void);
};

// `WIN32LIB/MOUSE.H`'s cursor layer, recorded.
class MouseClass {
	public:
		void Draw_Mouse(GraphicBufferClass * page);
		void Erase_Mouse(GraphicBufferClass * page, int forced);
};

extern MouseClass * WWMouse;

// `FUNCTION.H`'s map call surface.
class MapClass {
	public:
		int TacLeptonWidth;

		void Flag_To_Redraw(bool complete);
		void Render(void);
};

extern MapClass Map;

// `DEFINES.H`'s icon width, and `FUNCTION.H`'s cell conversion.
#define ICON_PIXEL_W 24
int Lepton_To_Cell(int leptons);

// `MESSAGES.H`'s multiplayer message list, narrowed to the three calls the
// renderer makes.
class MessageListClass {
	public:
		int Num_Messages(void) const { return Count; }
		void Set_Width(int width);
		void Draw(void);

		int Count;
};

extern MessageListClass Messages;

// `LINK.CPP`/`GADGET.CPP`'s input list, de-virtualised.
class GadgetClass {
	public:
		typedef enum FlagEnum {
			LEFTPRESS   = 0x0001,
			LEFTRELEASE = 0x0004,
			RIGHTPRESS  = 0x0010
		} FlagEnum;

		GadgetClass(void);
		GadgetClass(int x, int y, int w, int h, unsigned flags, int sticky=false);

		// `LINK.CPP:353-370`, `LINK.CPP:390-411`.
		GadgetClass & Add_Tail(GadgetClass & object);
		GadgetClass * Remove(void);
		GadgetClass * Get_Next(void) const { return Next; }

		// `GADGET.CPP`'s list flags and draws.
		int Is_List_To_Redraw(void);
		void Flag_To_Redraw(void) { IsToRepaint = true; }
		void Flag_List_To_Redraw(void);
		void Draw_All(bool forced=true);
		// The scripted key source stands in for the shipped input dispatcher.
		KeyNumType Input(void);
		// `GADGET.CPP:383-391`.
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
};

// The differential record. The layout is repeated verbatim in
// `gscreenstub.cpp`, `cpp/harness/gscreen_td_diff.cpp` and the crate's
// `#[repr(C)] GScreenRecord`.
struct CNC_GScreen_Record {
	int NewShadowCalls;
	int ShadowW;
	int ShadowH;

	int ShadowClears;
	int HiddenClears;

	int SetLogicCalls;
	int SetLogicPages[8];

	int AddTailCalls;
	int AddTailThisID[8];
	int AddTailListID[8];

	int RemoveCalls;
	int RemoveID[8];

	int DrawAllCalls;
	int DrawAllForced[8];
	int VisitCalls;

	int InputCalls;
	int InputKeys[8];

	int IsListCalls;
	int IsListResult[8];

	int KeyCheckCalls;
	int KeyCheckResult[8];
	int KeyGetCalls;
	int KeyGetResult[8];
	int MouseXCalls;
	int MouseYCalls;

	int DrawItCalls;
	int DrawItForced[8];
	int AICalls;
	int AIKeys[8];
	int MapFlagCalls;
	int MapRenderCalls;

	int MsgWidthCalls;
	int MsgWidth;
	int MsgDrawCalls;

	int BlitCalls;
	int BlitSrc;
	int BlitDst;
	int MouseDrawCalls;
	int MouseEraseCalls;
};

extern "C" const struct CNC_GScreen_Record *CNC_GScreen_Record_Get(void);
extern "C" void CNC_GScreen_Record_Reset(void);
extern "C" void CNC_GScreen_Push_Key(int key);
extern "C" void CNC_GScreen_Push_Input(int key);

// The differential recorders (`gscreenstub.cpp` for C++, the crate for Rust).
void CNC_Record_NewShadow(int w, int h);
void CNC_Record_Clear(int page);
void CNC_Record_SetLogicPage(int page);
void CNC_Record_AddTail(int this_kind, int this_id, int list_kind, int list_id);
void CNC_Record_Remove(int page);
void CNC_Record_DrawAll(int forced);
void CNC_Record_DrawVisit(int kind, int id, int redrew, int repaint);
void CNC_Record_Input(int key);
void CNC_Record_IsList(int result);
void CNC_Record_KeyCheck(int key);
void CNC_Record_KeyGet(int key);
void CNC_Record_MouseX(int x);
void CNC_Record_MouseY(int y);
void CNC_Record_DrawIt(int forced);
void CNC_Record_AI(int key);
void CNC_Record_MapFlag(bool complete);
void CNC_Record_MapRender(void);
void CNC_Record_MsgWidth(int width);
void CNC_Record_MsgDraw(int count);
void CNC_Record_Blit(int src, int dst);
void CNC_Record_MouseDraw(int page);
void CNC_Record_MouseErase(int page);
KeyNumType CNC_Next_Input(void);
KeyNumType CNC_Next_Key(void);
KeyNumType CNC_Peek_Key(void);

// The shipped bodies, inline so cpp2rust translates them.

inline GraphicBufferClass::GraphicBufferClass(void)
{
	Width = 0;
	Height = 0;
	Buffer[0] = 0;
	CNC_ID = 3;
}

inline GraphicBufferClass::GraphicBufferClass(int w, int h)
{
	Width = w;
	Height = h;
	Buffer[0] = 0;
	CNC_ID = 3;
	CNC_Record_NewShadow(w, h);
}

inline void GraphicBufferClass::Clear(void)
{
	CNC_Record_Clear(CNC_ID);
}

inline void GraphicViewPortClass::Blit(GraphicViewPortClass & dest, int, int,
	int, int, int, int, int)
{
	CNC_Record_Blit(CNC_ID, dest.CNC_ID);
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

// `GADGET.CPP:103-119`, body verbatim.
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

// `LINK.CPP:353-370`, body verbatim over the flattened fields.
inline GadgetClass & GadgetClass::Add_Tail(GadgetClass & object)
{
	CNC_Record_AddTail((int)CNC_Kind, (int)CNC_ID, (int)object.CNC_Kind,
		(int)object.CNC_ID);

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

// `LINK.CPP:390-411`, body verbatim over the flattened fields.
inline GadgetClass * GadgetClass::Remove(void)
{
	GadgetClass * head = this;
	GadgetClass * tail = this;

	while (head->Prev) {
		head = head->Prev;
	}
	while (tail->Next) {
		tail = tail->Next;
	}

	if (Prev) {
		Prev->Next = Next;
	}
	if (Next) {
		Next->Prev = Prev;
	}
	Prev = 0;
	Next = 0;

	CNC_Record_Remove((int)CNC_ID);

	if (head == this) {
		if (tail == this) {
			return(0);
		}
		return(tail);
	}
	return(head);
}

// `GADGET.CPP`'s list walks.
inline int GadgetClass::Is_List_To_Redraw(void)
{
	GadgetClass * gadget = this;
	int result = false;

	while (gadget != NULL) {
		if (gadget->IsToRepaint) {
			result = true;
			break;
		}
		gadget = gadget->Get_Next();
	}
	CNC_Record_IsList(result);
	return(result);
}

inline void GadgetClass::Flag_List_To_Redraw(void)
{
	GadgetClass * gadget = this;

	while (gadget != NULL) {
		gadget->IsToRepaint = true;
		gadget = gadget->Get_Next();
	}
}

// `GADGET.CPP:419-431`, body verbatim.
inline void GadgetClass::Draw_All(bool forced)
{
	CNC_Record_DrawAll(forced);

	GadgetClass * gadget = this;

	while (gadget != NULL) {
		int redrew = gadget->Draw_Me(forced);
		CNC_Record_DrawVisit((int)gadget->CNC_Kind, (int)gadget->CNC_ID,
			redrew, (int)gadget->IsToRepaint);
		gadget = gadget->Get_Next();
	}
}

// `GADGET.CPP:383-391`, body verbatim.
inline int GadgetClass::Draw_Me(int forced)
{
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

// The scripted key source stands in for the shipped input dispatcher.
inline KeyNumType GadgetClass::Input(void)
{
	KeyNumType key = CNC_Next_Input();
	CNC_Record_Input((int)key);
	return(key);
}

#endif
