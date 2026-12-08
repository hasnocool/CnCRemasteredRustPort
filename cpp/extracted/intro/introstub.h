// The closure `intro.cpp` needs from the object model.
//
// `REDALERT/INTRO.CPP` includes `function.h`, the umbrella that pulls in the whole
// object model. Measured: after `clang++ -E -DTRUE_FALSE_DEFINED` over the shipped
// file, the unit is 4 live lines whose only external names are `Whom`,
// `HOUSE_GOOD` and the `HousesType` spelling. So the closure is two symbols and
// the module is one assignment.
//
// `HousesType` is `DEFINES.H`'s enum, verbatim -- and `HOUSE_GOOD`'s value is
// measured by walking it, not guessed: `HOUSE_NONE` is `-1` and the eight
// enumerators that follow are therefore `0` through `7`, so `HOUSE_GOOD` is `8`.
// That is the whole of what the module does, and a wrong value would make it
// assign the wrong house.
//
// `Whom` is `EXTERNS.H`'s `extern HousesType Whom;` -- the game's "which side am
// I" global, which `CONQUER.CPP` and `EVENT.CPP` also read and write. It is a
// plain process-wide global here, as it is there.
#ifndef INTROSTUB_H
#define INTROSTUB_H

/* `HousesType`, from `DEFINES.H`. */
typedef enum HousesType : char {
	HOUSE_NONE=-1,
	HOUSE_SPAIN,				//	Gold (unremapped)
	HOUSE_GREECE,				// LtBlue
	HOUSE_USSR,					// Red
	HOUSE_ENGLAND,				// Green
	HOUSE_UKRAINE,				// Orange
	HOUSE_GERMANY,				// Grey
	HOUSE_FRANCE,				// Blue
	HOUSE_TURKEY,				// Brown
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
	HOUSE_MULTI7,				// Multi-Player house #7
	HOUSE_MULTI8,				// Multi-Player house #8
	HOUSE_COUNT,
	HOUSE_FIRST=0
} HousesType;

/* `Whom`, from `EXTERNS.H`: which side the player is. */
extern HousesType Whom;

#endif
