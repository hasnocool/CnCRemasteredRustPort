// The closure `dial8.cpp` needs from the object model -- the Red Alert copy.
//
// `REDALERT/DIAL8.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. The unit's live bodies are the constructor, `Action`,
// `Draw_Me`, `Get_Direction` and `Set_Direction`. The two `*Class` names it
// reaches are `Dial8Class` (the module) and `ControlClass` (its base); it also
// names `GadgetClass::Get_Color_Scheme`, which supplies the two line colors.
//
// The base is de-virtualised here, the way `checkboxstub.h` de-virtualises
// `ToggleClass` for the sibling checkbox. `ControlClass` derives from
// `GadgetClass`, so the reached gadget members are flattened into it:
//
//   * `ControlClass`'s constructor is `CONTROL.CPP:71-76` with the
//     `GadgetClass` initialisation `GADGET.CPP:109-117`, bodies verbatim. The
//     dial passes `LEFTPRESS|LEFTHELD|LEFTRELEASE` and `sticky = true`, so the
//     shipped sticky mask ORs the left press/release pair it already has.
//   * `ControlClass::Action` is `CONTROL.CPP:122-142`; its final
//     `GadgetClass::Action` call (`GADGET.CPP:391-403`) is flattened in, body
//     verbatim: the peer notification, the `ID | KN_BUTTON` substitution, the
//     redraw flag and the sticky processing.
//   * `ControlClass::Draw_Me` is `CONTROL.CPP:217-224` with the
//     `GadgetClass::Draw_Me` flag gate (`GADGET.CPP:435-443`) flattened in.
//   * `GadgetClass::Sticky_Process` is `GADGET.CPP:736-743` and `StuckOn` is
//     the shipped class-static (`GADGET.CPP:65`), bodies verbatim.
//   * `GadgetClass::Flag_To_Redraw` is `GADGET.CPP:713-716`, body verbatim.
//   * `GadgetClass::Peer_To_Peer` is the shipped empty base
//     (`GADGET.H:135`). The module reaches it through the `Peer` link, so the
//     stub records each notification instead of leaving it empty; the body
//     lives in `dial8stub.cpp`.
//   * `GadgetClass::Get_Color_Scheme` (`GADGET.H:157-158`) and `ColorScheme`
//     (`GADGET.CPP:83-84`, initialised with `{15}`) supply the remap pointer.
//     The two fields this unit reads, `Shadow` and `Highlight`, are pinned to
//     the shipped zero initial state; the harness can overwrite them.
//   * The shipped one-bit fields (`IsToRepaint`, `IsSticky`, `IsDisabled`) are
//     plain `unsigned` here: every one is read and written as a boolean in the
//     reached code, so the bit packing is not observable, and the translator
//     emits full-width fields anyway.
//
// The display layer is not this unit's arithmetic. `LogicPage`/`SeenBuff` are
// `WIN32LIB/DRAWBUFF.H:62` and `EXTERNS.H:361`; `Draw_Line` is
// `WIN32LIB/GBUFFER.H:298`; `Hide_Mouse`/`Show_Mouse` are
// `WIN32LIB/MOUSE.H:116-117`; `Draw_Box` is `FUNCTION.H:598`. They are
// declared here and defined in `dial8stub.cpp` as recorders, so the
// differential harness sees the painted calls without a screen.
//
// The shipped values are pinned:
//
//   * `LEFTPRESS`, `LEFTHELD`, `LEFTRELEASE` are `GADGET.H:102-104`: 1, 2, 4.
//   * `KN_NONE`/`KN_BUTTON` are `KEYBOARD.H:530,643`: 0, 0x8000.
//   * `BOXSTYLE_DOWN`/`BOXSTYLE_RAISED` are the first two `BoxStyleEnum`
//     enumerators (`DEFINES.H:2652-2653`): 0, 1.
//   * `Dir_Facing` is `INLINE.H:627-630`, body verbatim.
#ifndef DIAL8STUB_H
#define DIAL8STUB_H

#include <stdint.h>

/* `DEFINES.H:3033`'s `FacingType : char`, the enumerators this unit reaches. */
enum FacingType : char {
	FACING_NONE = -1,
	FACING_N,
	FACING_NE,
	FACING_E,
	FACING_SE,
	FACING_S,
	FACING_SW,
	FACING_W,
	FACING_NW,
	FACING_COUNT,
	FACING_FIRST = 0
};

/* `FACE.H:40`'s `DirType : unsigned char`, the enumerators it names. */
enum DirType : unsigned char {
	DIR_MIN = 0,
	DIR_N = 0,
	DIR_NE = 1 << 5,
	DIR_E = 2 << 5,
	DIR_SE = 3 << 5,
	DIR_S = 4 << 5,
	DIR_SW = 5 << 5,
	DIR_W = 6 << 5,
	DIR_NW = 7 << 5,
	DIR_MAX = 255
};

/* `KEYBOARD.H:528`'s `KeyNumType` is an enum; the unit only stores and
** compares the button bit. */
typedef int KeyNumType;

/* `GADGET.H:102-104`'s `FlagEnum`, the bits this unit names or passes. */
#define LEFTPRESS   0x0001
#define LEFTHELD    0x0002
#define LEFTRELEASE 0x0004
#define RIGHTPRESS  0x0010

/* `KEYBOARD.H:530,643`. */
#define KN_NONE   0
#define KN_BUTTON 0x8000

/* `DEFINES.H:2652`'s `BoxStyleEnum`, the two styles this unit passes. */
enum BoxStyleEnum : unsigned char {
	BOXSTYLE_DOWN = 0,
	BOXSTYLE_RAISED = 1,
	BOXSTYLE_DIS_DOWN = 2,
	BOXSTYLE_DIS_RAISED = 3,
	BOXSTYLE_BOX = 4,
	BOXSTYLE_BORDER = 5,
	BOXSTYLE_COUNT = 6
};

/* `DEFINES.H:3498`'s colour scheme, widths preserved. The dial reads only the
** two line colours; the rest is carried so the layout is the shipped one. */
typedef struct RemapControlType {
	unsigned char BrightColor;
	unsigned char Color;
	unsigned char RemapTable[256];
	unsigned char FontRemap[16];
	unsigned char Shadow;
	unsigned char Background;
	unsigned char Corners;
	unsigned char Highlight;
	unsigned char Box;
	unsigned char Bright;
	unsigned char Underline;
	unsigned char Bar;
} RemapControlType;

/* `WIN32LIB/GBUFFER.H:298`'s line primitive, narrowed to its shipped
** signature. The body lives in `dial8stub.cpp` as a recorder. */
class GraphicViewPortClass {
	public:
		void Draw_Line(int sx, int sy, int dx, int dy, unsigned char color);
};

/* `WIN32LIB/DRAWBUFF.H:62` and `EXTERNS.H:361`. */
extern GraphicViewPortClass *LogicPage;
extern GraphicViewPortClass SeenBuff;

/* `WIN32LIB/MOUSE.H:116-117`, `FUNCTION.H:598`, `WIN32LIB/MISC.H:214`. */
void Hide_Mouse(void);
void Show_Mouse(void);
void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled);
int Desired_Facing8(int x1, int y1, int x2, int y2);
int Get_Mouse_X(void);
int Get_Mouse_Y(void);

/* `INLINE.H:627-630`, body verbatim. */
inline FacingType Dir_Facing(DirType facing)
{
	return (FacingType)(((unsigned char)((int)facing+0x10)&0xFF)>>5);
}

/* `GADGET.H:135`'s empty base, recording the notification the module sends
** through `Peer`; defined in `dial8stub.cpp`. */
void CNC_Dial8_Peer_Notify(unsigned flags, int key, unsigned from_id);

/* `GADGET.H:96`'s base, narrowed to the one static the unit names. */
class GadgetClass {
	public:
		/* `GADGET.H:157-158`. */
		static RemapControlType * Get_Color_Scheme(void)
			{ return (ColorScheme); }

		static RemapControlType * ColorScheme;
};

/* `CONTROL.H:55`'s base, flattened to the closure: the gadget geometry, the
** control `ID`/`Peer` pair, and the reached gadget methods. */
class ControlClass {
	public:
		ControlClass(unsigned id, int x, int y, int w, int h,
			unsigned flags = LEFTPRESS|RIGHTPRESS, int sticky = false);

		virtual void Peer_To_Peer(unsigned flags, KeyNumType &key, ControlClass &from);
		virtual int Draw_Me(int forced=false);
		virtual void Flag_To_Redraw(void);

		int X;
		int Y;
		int Width;
		int Height;

		unsigned Flags;
		unsigned IsToRepaint;
		unsigned IsSticky;
		unsigned IsDisabled;

		unsigned ID;
		ControlClass *Peer;

		/* `GADGET.H:181`: the gadget the input system is stuck on. */
		static ControlClass *StuckOn;

		virtual void Sticky_Process(unsigned flags);
		virtual int Action(unsigned flags, KeyNumType &key);
};

/* `CONTROL.CPP:71-76` + `GADGET.CPP:109-117`, bodies verbatim. */
inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h,
	unsigned flags, int sticky)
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

	ID = id;
	Peer = 0;
}

/* `GADGET.CPP:713-716`, body verbatim. */
inline void ControlClass::Flag_To_Redraw(void)
{
	IsToRepaint = true;
}

/* `GADGET.CPP:736-743`, body verbatim. */
inline void ControlClass::Sticky_Process(unsigned flags)
{
	if (IsSticky && (flags & LEFTPRESS)) {
		StuckOn = this;
	}
	if (StuckOn == this && (flags & LEFTRELEASE)) {
		StuckOn = 0;
	}
}

/* `CONTROL.CPP:122-142`, body verbatim, with `GadgetClass::Action`
** (`GADGET.CPP:391-403`) flattened in. */
inline int ControlClass::Action(unsigned flags, KeyNumType & key)
{
	/*
	**	Only if the flags indicate that a recognized action has occurred, do the
	**	normal processing of this gadget and set return value to the gadget ID.
	*/
	if (flags) {
		if (ID) {
			key = (KeyNumType)(ID | KN_BUTTON);
		} else {
			key = KN_NONE;
		}
	}

	/*
	**	If there is a peer link established, inform that gadget of this
	**	action call.
	*/
	if (Peer) {
		Peer->Peer_To_Peer(flags, key, *this);
	}

	/*
	**	`GadgetClass::Action` (`GADGET.CPP:391-403`): if any of the event flags
	**	are active, flag the gadget and clear up any sticky flags.
	*/
	if (flags) {
		IsToRepaint = true;
		Sticky_Process(flags);
		return(true);
	}
	return(false);
}

/* `CONTROL.CPP:217-224` with the `GadgetClass::Draw_Me` flag gate
** (`GADGET.CPP:435-443`) flattened in, bodies verbatim. */
inline int ControlClass::Draw_Me(int forced)
{
	if (Peer) {
		Peer->Draw_Me();
	}
	if (forced || IsToRepaint) {
		IsToRepaint = false;
		return(true);
	}
	return(false);
}

#endif
