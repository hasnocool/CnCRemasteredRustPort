// The closure's global inputs, defined once for the C++ side of the
// differential harness.
//
// The Rust side owns the same four objects: `patch_combat_td_output.py`
// supplies them in the generated module, and `cnc_combat_td`'s wrapper
// functions read them. The translation itself only ever sees the `extern`
// declarations in `combatstub.h`.
#include "combatstub.h"

/* `CONST.CPP:111`, value for value: spread factor, destroys walls, destroys
** wood, destroys tiberium, then the {none, wood, aluminum, steel, concrete}
** modifier table. */
WarheadTypeClass const Warheads[WARHEAD_COUNT] = {
	{  2,false,false,false,{0x100, 0x80, 0x90, 0x40, 0x40}},	//	WARHEAD_SA
	{  6,true,true,true,{0xE0, 0xC0, 0x90, 0x40, 0x100}},		//	WARHEAD_HE
	{  6,true,true,false,{0x40, 0xC0, 0xC0, 0x100, 0x80}},		//	WARHEAD_AP
	{  8,false,true,true,{0xE0, 0x100, 0xB0, 0x40, 0x80}},		//	WARHEAD_FIRE
	{  4,false,false,false,{0x100, 0x100, 0x100, 0x100, 0x100}},//	WARHEAD_LASER
	{  7,true,true,true,{0x100, 0x100, 0xC0, 0xC0, 0xC0}},		//	WARHEAD_PB
	{  4,false,false,false,{0x100, 0x20, 0x20, 0x10, 0x10}},	//	WARHEAD_FIST
	{  4,false,false,false,{0x100, 0x20, 0x20, 0x10, 0x10}},	//	WARHEAD_FOOT
	{  4,false,false,false,{0x100, 0x08, 0x08, 0x08, 0x08}},	//	WARHEAD_HOLLOW_POINT
	{255,false,false,false,{0x100, 0x01, 0x01, 0x01, 0x01}},	//	WARHEAD_SPORE
	{  1, true,true,false,{0x100, 0xC0, 0x80, 0x20, 0x08}},		//	WARHEAD_HEADBUTT
	{  1, true,true,false,{0x100, 0xC0, 0x80, 0x20, 0x08}},		//	WARHEAD_FEEDME
};

/* The rules-loaded overlay table, zeroed until the harness configures it. */
OverlayTypeClass OverlayTypes[OVERLAY_COUNT];

/* `EXTERNS.H:135`'s special-flags block, narrowed to `IsInert`. */
SpecialClass Special;

/* `EXTERNS.H`'s map. `CellClass`'s constructor initialises every cell. */
MapClass Map;
