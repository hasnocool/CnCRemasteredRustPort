#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `radio.cpp` needs from the object model -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/RADIO.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured with `tools/measure_units.py --defines shipped`:
// the unit is **79 own live lines** and the two `*Class` names its own lines
// spell are `RadioClass` (the module) and `MissionClass` (its base). The
// members the live bodies actually reach are:
//
//   * `RadioMessageType` and the enumerators `RADIO_STATIC`, `RADIO_ROGER`,
//     `RADIO_HELLO`, `RADIO_OVER_OUT`, `RADIO_NEGATIVE`, `RADIO_REDRAW` and the
//     array bound `RADIO_COUNT` -- `DEFINES.H:1599-1640`, all 35 enumerators,
//     transcribed whole so `RADIO_COUNT` is the shipped 35 and not a count of
//     the 33 initialisers below.
//   * `Strength` (`OBJECT.H:127`), the short the `RADIO_HELLO` branch gates on.
//   * `IsInLimbo` (`OBJECT.H:92`), the flag `Limbo` tests.
//   * `IsToDisplay` (`OBJECT.H:87`), which the flattened base `Limbo` clears.
//   * `LParam` (`FUNCTION.H:177`), the default parameter of the second
//     `Transmit_Message` overload.
//   * `GameActive` (`FUNCTION.H:176`), which gates the flattened base `Limbo`.
//
// `MissionClass` has no `Receive_Message` or `Limbo` of its own; both qualified
// calls resolve up to `ObjectClass`. The base is de-virtualised and flattened
// onto the members the unit reaches, the way `layerstub.h` flattens its
// vector base:
//
//   * `ObjectClass::Receive_Message` (`OBJECT.CPP:1338-1355`) -- body verbatim.
//     `RADIO_REDRAW` marks the object and answers `RADIO_ROGER`; every other
//     message answers `RADIO_STATIC`. This is the answer `RadioClass`'s own
//     bodies forward to on the paths they do not handle.
//   * `ObjectClass::Limbo` (`OBJECT.CPP:1142-1173`) -- the guard and the flag
//     writes, verbatim. The interior `Unselect_All_Players`, `Detach_All`,
//     `Map.Remove`, `Logic.Delete` and `Hidden` calls are global display/logic
//     list bookkeeping: none of them reads or writes any `RadioClass` member,
//     and this unit has no accessor for them, so they are omitted rather than
//     modelled. `Mark` is the one call that is recorded, because both reached
//     base bodies make it (`MARK_UP` and `MARK_CHANGE`) and a record keeps the
//     sequence observable across the two implementations.
//
// `TechnoClass` is only a pointer type here: `Contact_With_Whom` casts the
// `Radio` pointer to it and the caller casts it straight back to
// `RadioClass *`. Nothing dereferences it, so a forward declaration is the
// whole closure.
//
// `MonoClass`, which `Debug_Dump` would need, sits behind `#ifdef CHEAT_KEYS`,
// which no file and no project setting defines -- so it never reaches the
// translation unit and is not declared here.
//
// The enumerator values are pinned by `tools/prepare_radio_td.py` and by the
// differential harness: `RADIO_STATIC`=0, `RADIO_ROGER`=1, `RADIO_HELLO`=2,
// `RADIO_OVER_OUT`=3, `RADIO_NEGATIVE`=10, `RADIO_REDRAW`=13, `RADIO_COUNT`=35.
#ifndef RADIOSTUB_H
#define RADIOSTUB_H

/* `<stddef.h>`'s `NULL`, the shipped default argument `Transmit_Message` spells. */
#include <stddef.h>

/* `DEFINES.H:1599-1640`'s `RadioMessageType`, every enumerator in shipped
** order -- the array bound `RADIO_COUNT` is the count of these, 35, and the
** shipped `Messages` initialiser only fills 33 of them. */
typedef enum RadioMessageType : unsigned char {
	RADIO_STATIC,
	RADIO_ROGER,
	RADIO_HELLO,
	RADIO_OVER_OUT,
	RADIO_PICK_UP,
	RADIO_ATTACH,
	RADIO_DELIVERY,
	RADIO_HOLD_STILL,
	RADIO_UNLOADED,
	RADIO_UNLOAD,
	RADIO_NEGATIVE,
	RADIO_BUILDING,
	RADIO_COMPLETE,
	RADIO_REDRAW,
	RADIO_DOCKING,
	RADIO_CAN_LOAD,
	RADIO_ARE_REFINERY,
	RADIO_TRYING_TO_LOAD,
	RADIO_MOVE_HERE,
	RADIO_NEED_TO_MOVE,
	RADIO_YEA_NOW_WHAT,
	RADIO_IM_IN,
	RADIO_BACKUP_NOW,
	RADIO_RUN_AWAY,
	RADIO_TETHER,
	RADIO_UNTETHER,
	RADIO_REPAIR,
	RADIO_PREPARED,
	RADIO_ATTACK_THIS,
	RADIO_RELOAD,
	RADIO_KICK,
	RADIO_PUNCH,
	RADIO_PREPARE_TO_BOX,
	RADIO_NEED_REPAIR,
	RADIO_ON_DEPOT,
	RADIO_COUNT
} RadioMessageType;

/* `DEFINES.H:2041-2047`'s `MarkType`, the two values the reached base bodies
** name. `MARK_UP`=0, `MARK_DOWN`=1, `MARK_CHANGE`=2. */
typedef enum MarkType : unsigned char {
	MARK_UP,
	MARK_DOWN,
	MARK_CHANGE,
	MARK_OVERLAP_DOWN,
	MARK_OVERLAP_UP
} MarkType;

/* `FUNCTION.H:176-177`, the two globals the reached base bodies and the
** module's default parameter name. Defined in `radiostub.cpp`. */
extern bool GameActive;
extern cnc_long LParam;

class RadioClass;

/* `OBJECT.H`/`MISSION.H`'s chain, flattened onto the members the unit reaches.
** `MissionClass` adds only the fields `RadioClass` needs to see; the shipped
** `Mission`, `MissionQueue`, `Status` and mission methods are not reached by
** any body this unit ports, so they are not declared. */
class MissionClass {
	public:
		MissionClass(void) {Strength = 0;IsInLimbo = false;IsToDisplay = false;MarkCalls = 0;}

		/* `OBJECT.CPP:1338-1355`, body verbatim. The `from` and `param`
		** parameters are unnamed in the shipped definition. */
		RadioMessageType Receive_Message(RadioClass * from, RadioMessageType message, cnc_long & param);

		/* `OBJECT.CPP:1142-1173`, the guard, the two flag writes and the return
		** values verbatim; the global display/logic calls are documented above
		** and not modelled. */
		bool Limbo(void);

		/* `OBJECT.H:201`'s `Mark`, de-virtualised: the shipped bodies are display
		** work this unit never observes, so the call is recorded. */
		bool Mark(MarkType mark);

		/* `OBJECT.H:127`. */
		short Strength;

		/* `OBJECT.H:87,92`. The shipped one-bit flags are full width here; every
		** reached read and write treats them as booleans. */
		unsigned IsInLimbo;
		unsigned IsToDisplay;

		/* The record of `Mark` calls, so the sequence is comparable across the
		** two implementations. */
		unsigned MarkCalls;
};

/* `OBJECT.CPP:1338-1355`, body verbatim. */
inline RadioMessageType MissionClass::Receive_Message(RadioClass *, RadioMessageType message, cnc_long &)
{
	switch (message) {

		/*
		**	This message serves as a rendering convenience. It lets the system
		**	know that there might be a visual conflict and the unit in radio
		**	contact should be redrawn. This typically occurs when a vehicle
		**	is being unloaded from a hover lander.
		*/
		case RADIO_REDRAW:
			Mark(MARK_CHANGE);
			return(RADIO_ROGER);

		default:
			break;
	}
	return(RADIO_STATIC);
}

/* `OBJECT.CPP:1142-1173`, body verbatim apart from the omitted global list
** calls (see the file comment). */
inline bool MissionClass::Limbo(void)
{
	if (GameActive && !IsInLimbo) {

		Mark(MARK_UP);

		IsInLimbo = true;
		IsToDisplay = false;
		return(true);
	}
	return(false);
}

/* `OBJECT.H:201`, de-virtualised. The shipped `ObjectClass::Mark` body
** (`OBJECT.CPP:410-520`) removes/places the object in the display map; this
** unit's live lines never read that state, so the call is recorded. */
inline bool MissionClass::Mark(MarkType)
{
	MarkCalls++;
	return(true);
}

#endif
