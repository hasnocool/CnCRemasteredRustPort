// The closure `dial8.cpp` needs from the object model -- the Tiberian Dawn
// copy.
//
// `TIBERIANDAWN/DIAL8.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured: the unit is **98 own live lines**, and its
// live bodies are the constructor, `Action`, `Draw_Me`, `Get_Direction` and
// `Set_Direction`. The two `*Class` names it reaches are `Dial8Class` (the
// module) and `ControlClass` (its base).
//
// The base is de-virtualised here, the way `checkboxstub.h` de-virtualises
// `ToggleClass` for the sibling checkbox. `ControlClass` derives from
// `GadgetClass`, so the reached gadget members are flattened into it:
//
//   * `ControlClass`'s constructor is `CONTROL.CPP:70-74` plus the
//     `GadgetClass` initialisation `GADGET.CPP:101-117`, bodies verbatim. The
//     dial passes `LEFTPRESS|LEFTHELD|LEFTRELEASE` and `sticky = true`, so the
//     shipped sticky mask ORs the left press/release pair it already has.
//   * `ControlClass::Action` is `CONTROL.CPP:114-137` with `GadgetClass::Action`
//     (`GADGET.CPP:351-365`) flattened in, body verbatim: the peer
//     notification, the `ID | KN_BUTTON` substitution, the redraw flag and the
//     sticky processing.
//   * `ControlClass::Draw_Me` is `CONTROL.CPP:193-199` with the
//     `GadgetClass::Draw_Me` flag gate (`GADGET.CPP:383-391`) flattened in.
//   * `GadgetClass::Sticky_Process` is `GADGET.CPP:691-700` and `StuckOn` is
//     the shipped class-static (`GADGET.CPP:64`), bodies verbatim.
//   * `GadgetClass::Flag_To_Redraw` is `GADGET.CPP:668-671`, body verbatim.
//   * `GadgetClass::Peer_To_Peer` is the shipped empty base
//     (`GADGET.H:135`). The module reaches it through the `Peer` link, so the
//     stub records each notification instead of leaving it empty; the body
//     lives in `dial8stub.cpp`.
//   * The shipped one-bit fields (`IsToRepaint`, `IsSticky`, `IsDisabled`) are
//     plain `unsigned` here: every one is read and written as a boolean in the
//     reached code, so the bit packing is not observable, and the translator
//     emits full-width fields anyway.
//
// The display layer is not this unit's arithmetic. `LogicPage`/`SeenBuff` are
// `WIN32LIB/DRAWBUFF.H:62` and `EXTERNS.H:361`; `Draw_Line` is
// `WIN32LIB/GBUFFER.H:298`; `Hide_Mouse`/`Show_Mouse` are
// `WIN32LIB/MOUSE.H:116-117`; `Draw_Box` is `FUNCTION.H:445`. They are
// declared here and defined in `dial8stub.cpp` as recorders, so the
// differential harness sees the painted calls without a screen.
//
// The shipped values are pinned:
//
//   * `LEFTPRESS`, `LEFTHELD`, `LEFTRELEASE` are `GADGET.H:100-102`: 1, 2, 4.
//   * `KN_NONE`/`KN_BUTTON` are `WIN32LIB/KEYBOARD.H:530,655`: 0, 0x8000.
//   * `BOXSTYLE_GREEN_DOWN`/`BOXSTYLE_GREEN_RAISED` are the seventh and eighth
//     `BoxStyleEnum` enumerators (`DEFINES.H:1758-1773`): 6, 7.
//   * `CC_GREEN_SHADOW`/`CC_LIGHT_GREEN` are `DEFINES.H:2813,2816`: 140, 159.
//   * `Dir_Facing` is `FUNCTION.H:739`, body verbatim.
#ifndef DIAL8STUB_H
#define DIAL8STUB_H

#include <stdint.h>

/* `DEFINES.H:2072`'s `FacingType : char`, the enumerators this unit can reach. */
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

/* `DEFINES.H:2118`'s `DirType : unsigned char`, the enumerators it names. */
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
	DIR_MAX = 254
};

/* `COMPAT.H:41`'s `#define KeyNumType int`. */
typedef int KeyNumType;

/* `GADGET.H:100-104`'s `FlagEnum`, the bits this unit names or passes. */
#define LEFTPRESS   0x0001
#define LEFTHELD    0x0002
#define LEFTRELEASE 0x0004
#define RIGHTPRESS  0x0010

/* `WIN32LIB/KEYBOARD.H:530,655`. */
#define KN_NONE   0
#define KN_BUTTON 0x8000

/* `DEFINES.H:1758-1773`'s `BoxStyleEnum`, the two styles this unit passes. */
enum BoxStyleEnum : unsigned char {
	BOXSTYLE_DOWN = 0,
	BOXSTYLE_RAISED = 1,
	BOXSTYLE_BLUE_UP = 2,
	BOXSTYLE_DIS_DOWN = 3,
	BOXSTYLE_DIS_RAISED = 4,
	BOXSTYLE_RAISED_ARROW = 5,
	BOXSTYLE_GREEN_DOWN = 6,
	BOXSTYLE_GREEN_RAISED = 7,
	BOXSTYLE_GREEN_DIS_DOWN = 8,
	BOXSTYLE_GREEN_DIS_RAISED = 9,
	BOXSTYLE_GREEN_BOX = 10,
	BOXSTYLE_GREEN_BORDER = 11,
	BOXSTYLE_COUNT = 12
};

/* `DEFINES.H:2813,2816`'s `ColorType` enumerators this unit passes. */
#define CC_GREEN_SHADOW 140
#define CC_LIGHT_GREEN  159

/* `WIN32LIB/GBUFFER.H:298`'s line primitive, narrowed to its shipped
** signature. The body lives in `dial8stub.cpp` as a recorder. */
class GraphicViewPortClass {
	public:
		void Draw_Line(int sx, int sy, int dx, int dy, unsigned char color);
};

/* `WIN32LIB/DRAWBUFF.H:62` and `EXTERNS.H:361`. */
extern GraphicViewPortClass *LogicPage;
extern GraphicViewPortClass SeenBuff;

/* `WIN32LIB/MOUSE.H:116-117`, `FUNCTION.H:445`, `WIN32LIB/MISC.H:214`,
** `WIN32LIB/MOUSE.H:120`. Declared only. */
void Hide_Mouse(void);
void Show_Mouse(void);
void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled);
int Desired_Facing8(int x1, int y1, int x2, int y2);
int Get_Mouse_X(void);
int Get_Mouse_Y(void);

/* `FUNCTION.H:739`, body verbatim. */
inline FacingType Dir_Facing(DirType facing) {return (FacingType)(((unsigned char)(facing+0x10)&0xFF)>>5);}

/* `GADGET.H:135`'s empty base, recording the notification the module sends
** through `Peer`; defined in `dial8stub.cpp`. */
void CNC_Dial8_Peer_Notify(unsigned flags, int key, unsigned from_id);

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

/* `CONTROL.CPP:70-74` + `GADGET.CPP:101-117`, bodies verbatim. */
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

/* `GADGET.CPP:668-671`, body verbatim. */
inline void ControlClass::Flag_To_Redraw(void)
{
	IsToRepaint = true;
}

/* `GADGET.CPP:691-700`, body verbatim. */
inline void ControlClass::Sticky_Process(unsigned flags)
{
	if (IsSticky && (flags & LEFTPRESS)) {
		StuckOn = this;
	}
	if (StuckOn == this && (flags & LEFTRELEASE)) {
		StuckOn = 0;
	}
}

/* `GADGET.CPP:351-365` flattened into `CONTROL.CPP:114-137`, body verbatim. */
inline int ControlClass::Action(unsigned flags, KeyNumType & key)
{
	/*
	**	If there is a peer link established, inform that gadget of this
	**	action call.
	*/
	if (Peer) {
		Peer->Peer_To_Peer(flags, key, *this);
	}

	/*
	**	Only if the flags indicate that a recognized action has occured, do the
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
	**	`GadgetClass::Action` (`GADGET.CPP:351-365`): if any of the event flags
	**	are active, flag the gadget and clear up any sticky flags.
	*/
	if (flags) {
		IsToRepaint = true;
		Sticky_Process(flags);
		return(true);
	}
	return(false);
}

/* `CONTROL.CPP:193-199` with the `GadgetClass::Draw_Me` flag gate
** (`GADGET.CPP:383-391`) flattened in, bodies verbatim. */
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
