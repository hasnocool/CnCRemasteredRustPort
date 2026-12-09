// The closure `gscreen.cpp` needs from the object model -- the Red Alert
// copy.
//
// `REDALERT/GSCREEN.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is 112 own live lines and the four
// `*Class` names it reaches are `GScreenClass` (the module), `GadgetClass`
// (the input list), `GraphicBufferClass`/`GraphicViewPortClass` (the display
// buffers). The chain is de-virtualised here the way `gscreenstub.h` does for
// the Tiberian Dawn twin:
//
//   * `LinkClass` is flattened into `GadgetClass`: only `Next`/`Prev`,
//     `Get_Next`, `Add_Tail` and `Remove` are reached. `Add_Tail` is
//     `LINK.CPP` and `Remove` is `LINK.CPP` verbatim.
//   * `GadgetClass`'s constructor, `Draw_Me`, `Draw_All`, `Flag_List_To_Redraw`
//     and `Is_List_To_Redraw` are the shipped bodies; `Input` is replaced by a
//     scripted key source (`CNC_Next_Input`).
//   * `GraphicBufferClass`/`GraphicViewPortClass` carry only the width,
//     height, clear/blit/to-buffer surface the unit reaches; the renderers are
//     recorders in `gscreenstub.cpp` (C++) and `rust/cnc_gscreen`.
//   * The window/display layer (`Set_Logic_Page`, `Hide_Mouse`/`Show_Mouse`,
//     `Shadow_Blit`, the benchmark bracket, the mouse cursor, the map, the
//     session message list, the keyboard pointer) is declared, not supplied by
//     the game: every call is recorded by the two sides.
//
// `CNC_ID` is an observability field, not shipped state: it labels each page
// and gadget in the differential record so the two sides can be compared
// without sharing addresses. The three static pages get ids 0-2 and the
// shadow page allocated by `One_Time` gets id 3.
//
// Shipped values pinned here, from the Red Alert headers: `THEATER_NONE` is
// -1 (`DEFINES.H`); `KN_NONE` is 0 and `KN_BUTTON` 0x8000
// (`WIN32LIB/KEYBOARD.H`); `LEFTPRESS` 1, `LEFTRELEASE` 4 and `RIGHTPRESS`
// 0x10 (`GADGET.H`); `ICON_PIXEL_W` is 24 (`DISPLAY.H`).

#ifndef GSCREENSTUB_H
#define GSCREENSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>

#define TRUE 1
#define FALSE 0

typedef int KeyNumType;
typedef int BOOL;
#define KN_NONE   0x0000
#define KN_BUTTON 0x8000

typedef enum TheaterType {
	THEATER_NONE = -1
} TheaterType;

typedef int MouseType;

class NoInitClass {};

// `WIN32LIB/GBUFFER.H`'s viewport, as the module uses it.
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
		void To_Buffer(int x, int y, int w, int h, GraphicBufferClass * dest);

		char Buffer[8];
};

extern GraphicViewPortClass SeenBuff;
extern GraphicBufferClass HidPage;
extern GraphicBufferClass SeenPage;

// `WIN32LIB/GBUFFER.H`, recorded. Returns the previous logic page.
GraphicBufferClass * Set_Logic_Page(GraphicViewPortClass & page);
GraphicBufferClass * Set_Logic_Page(GraphicViewPortClass * page);

// `WIN32LIB/MISC.H`'s `Shadow_Blit`.
void Shadow_Blit(int x, int y, int w, int h, GraphicBufferClass & source,
	GraphicBufferClass & dest, char * shadow);

// `BENCH.H`'s brackets; not this unit's arithmetic, only recorded.
enum {
	BENCH_GSCREEN_RENDER = 1,
	BENCH_BLIT_DISPLAY = 2
};
void BStart(int id);
void BEnd(int id);

// The window layer.
void Hide_Mouse(void);
void Show_Mouse(void);

// `WIN32LIB/KEYBOARD.H`'s statics, reached through the `Keyboard` pointer.
class KeyboardClass {
	public:
		static KeyNumType Check(void);
		static KeyNumType Get(void);
		static int Mouse_X(void);
		static int Mouse_Y(void);
};

extern KeyboardClass * Keyboard;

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

// `SESSION.H`'s session, narrowed to the message list the renderer reads.
class SessionClass {
	public:
		MessageListClass Messages;
		int Type;
};

extern SessionClass Session;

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

		GadgetClass & Add_Tail(GadgetClass & object);
		GadgetClass * Remove(void);
		GadgetClass * Get_Next(void) const { return Next; }

		int Is_List_To_Redraw(void);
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
};

// The differential record. The layout is repeated verbatim in
// `gscreenstub.cpp`, `cpp/harness/gscreen_diff.cpp` and the crate's
// `#[repr(C)] GScreenRecord`.
struct CNC_GScreen_Record {
	int NewShadowCalls;
	int ShadowW;
	int ShadowH;

	int ShadowClears;
	int HidClears;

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

	int HideMouseCalls;
	int ShowMouseCalls;
	int ToBufferCalls;
	int ShadowBlitCalls;

	int BStartCalls;
	int BEndCalls;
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
void CNC_Record_HideMouse(void);
void CNC_Record_ShowMouse(void);
void CNC_Record_ToBuffer(int page, int dest);
void CNC_Record_ShadowBlit(int src, int dst);
void CNC_Record_BStart(int id);
void CNC_Record_BEnd(int id);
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

// `GBUFFER.CPP`'s `To_Buffer`, recorded.
inline void GraphicBufferClass::To_Buffer(int, int, int, int,
	GraphicBufferClass * dest)
{
	CNC_Record_ToBuffer(CNC_ID, dest ? dest->CNC_ID : -1);
}

inline void GraphicViewPortClass::Blit(GraphicViewPortClass & dest, int, int,
	int, int, int, int, int)
{
	CNC_Record_ShadowBlit(CNC_ID, dest.CNC_ID);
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

// `GADGET.CPP`'s five-argument constructor, body verbatim.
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

// `LINK.CPP`'s `Add_Tail`, body verbatim over the flattened fields.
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

// `LINK.CPP`'s `Remove`, body verbatim over the flattened fields.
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

// `GADGET.CPP`'s `Draw_All`, body verbatim.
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

// `GADGET.CPP`'s `Draw_Me`, body verbatim.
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
