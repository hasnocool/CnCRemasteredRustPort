// The closure `intro.cpp` needs from the object model -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/INTRO.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: after `clang++ -E -DTRUE_FALSE_DEFINED` over the
// shipped file, the unit is 6 live lines whose only external names are `Whom`,
// `HOUSE_GOOD`, `ScenPlayer`, `SCEN_PLAYER_GDI` and the two type spellings. So the
// closure is four symbols and the module is two assignments.
//
// **The Tiberian Dawn copy is not the Red Alert one, and the difference matters.**
// The Red Alert `Choose_Side` assigns `Whom = HOUSE_GOOD` where `HOUSE_GOOD` is 8;
// the Tiberian Dawn one assigns the same line *and* `ScenPlayer =
// SCEN_PLAYER_GDI`, and its `HousesType` is a shorter enum in which
// `HOUSE_GOOD` is 0 -- because `HOUSE_NONE` is the only negative value and
// `HOUSE_GOOD` immediately follows it. So the two units share a name and nothing
// else, which is why this is its own crate rather than a second half of
// `cnc_intro`.
//
// Both enums are `DEFINES.H`'s, verbatim, and both globals are `EXTERNS.H`'s --
// spelled from headers that are in the tree.
#ifndef INTROSTUB_H
#define INTROSTUB_H

/* `HousesType`, from `DEFINES.H` -- the Tiberian Dawn spelling. */
typedef enum HousesType : char {
	HOUSE_NONE=-1,
	HOUSE_GOOD,					// Global Defense Initiative
	HOUSE_BAD,					// Brotherhood of Nod
	HOUSE_NEUTRAL,				// Civilians
	HOUSE_JP,					// Disaster Containment Team
	HOUSE_MULTI1,				// Multi-Player house #1
	HOUSE_MULTI2,				// Multi-Player house #2
	HOUSE_MULTI3,				// Multi-Player house #3
	HOUSE_MULTI4,				// Multi-Player house #4
	HOUSE_MULTI5,				// Multi-Player house #5
	HOUSE_MULTI6,				// Multi-Player house #6

	HOUSE_COUNT,
	HOUSE_FIRST=HOUSE_GOOD
} HousesType;

/* `ScenarioPlayerType`, from `DEFINES.H`. */
typedef enum ScenarioPlayerEnum : char 
{
	SCEN_PLAYER_NONE = -1,
	SCEN_PLAYER_GDI,
	SCEN_PLAYER_NOD,
	SCEN_PLAYER_JP,
	SCEN_PLAYER_2PLAYER,
	SCEN_PLAYER_MPLAYER,
	SCEN_PLAYER_COUNT,
	SCEN_PLAYER_FIRST = 0,
} ScenarioPlayerType;

/* `Whom` and `ScenPlayer`, from `EXTERNS.H`: which side and which scenario
** slot the player is, both process-wide. */
extern HousesType Whom;
extern ScenarioPlayerType ScenPlayer;

#endif
