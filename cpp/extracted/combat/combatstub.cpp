// The closure's global inputs, defined once for the C++ side of the
// differential harness.
//
// The Rust side owns the same objects: `patch_combat_output.py` supplies them
// in the generated module, and `cnc_combat`'s wrapper functions read them. The
// translation itself only ever sees the `extern` declarations in
// `combatstub.h`.
#include "combatstub.h"

/* `WARHEAD.CPP:70-83`'s constructor defaults: spread factor 1, no wall, no
** wood, no tiberium, every armor modifier 1, explosion set 0. The rules loader
** replaces these at run time in the shipped build; they are closure input
** here, and the harness configures the rows it exercises. */
WarheadTypeClass Warheads[WARHEAD_COUNT] = {
	{1,false,false,false,{1,1,1,1,1},0},	//	WARHEAD_SA
	{1,false,false,false,{1,1,1,1,1},0},	//	WARHEAD_HE
	{1,false,false,false,{1,1,1,1,1},0},	//	WARHEAD_AP
	{1,false,false,false,{1,1,1,1,1},0},	//	WARHEAD_FIRE
	{1,false,false,false,{1,1,1,1,1},0},	//	WARHEAD_HOLLOW_POINT
	{1,false,false,false,{1,1,1,1,1},0},	//	WARHEAD_TESLA
	{1,false,false,false,{1,1,1,1,1},0},	//	WARHEAD_DOG
	{1,false,false,false,{1,1,1,1,1},0},	//	WARHEAD_NUKE
	{1,false,false,false,{1,1,1,1,1},0},	//	WARHEAD_MECHANICAL
};

/* The rules-loaded overlay table, zeroed until the harness configures it. */
OverlayTypeClass OverlayTypes[OVERLAY_COUNT] = {};

/* `RULES.CPP:222-263`'s defaults. */
RuleClass Rule = {1, 1000, 1000};

/* `EXTERNS.H`'s special-flags block, narrowed to `IsInert`. */
SpecialClass Special = {0};

/* `EXTERNS.H`'s 128x128 map. `CellClass`'s constructor initialises every cell;
** the harness sets the radar bounds. */
MapClass Map = {};

/* The narrowed side-effect recorders. */
CombatCounters CombatCount = {0};

/* The static slot `SmudgeClass::operator new` hands out. */
SmudgeClass SmudgeClass::Storage[64];
