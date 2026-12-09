// The closure `REDALERT/CONST.CPP` reaches, transcribed from `REDALERT/DEFINES.H`,
// `REDALERT/CONQUER.H` and `REDALERT/WIN32LIB/wwstd.h`.
//
// The unit is data only: no functions, no classes. Every name below is used by
// the shipped initializers -- the array bounds, the animation values, the text
// resource ids, and the palette indices.
#ifndef CONSTSTUB_H
#define CONSTSTUB_H

#include <stdint.h>

// DEFINES.H: Win32 widths.
typedef uint32_t COORDINATE;
typedef signed short CELL;
typedef int fixed;

// DEFINES.H.
#define MAP_CELL_W 128

// The shipped enumerator values the tables index.
#define MISSION_COUNT 23
#define SPC_COUNT 8
#define QUARRY_COUNT 12
#define FORMATION_COUNT 9
#define SOURCE_COUNT 5
#define ARMOR_COUNT 5
#define VQ_COUNT 124
#define FACING_COUNT 8
#define CRATE_COUNT 18
#define LAND_COUNT 9
#define THEATER_COUNT 3
#define SPEED_COUNT 5

// DEFINES.H: CYCLE_COLOR_START (6*16), CYCLE_COLOR_COUNT, CC_EMBER_COLOR.
#define CC_EMBER_COLOR 103
// WIN32LIB/wwstd.h: the ColorType enum's BLACK is the thirteenth entry.
#define BLACK 12

// CONQUER.H: the text resource ids SpecialWeaponHelp holds.
#define TXT_SONAR_PULSE 465
#define TXT_NUCLEAR_BOMB 468
#define TXT_CHRONOSHIFT 507
#define TXT_PARA_BOMB 408
#define TXT_PARA_INFANTRY 409
#define TXT_SPY_MISSION 414
#define TXT_INVUL 423
#define TXT_GPS_SATELLITE 467

// DEFINES.H: CrateAnims holds ANIM_NONE for every crate.
enum AnimType : signed char {
	ANIM_NONE = -1
};

// DEFINES.H.
typedef struct {
	char Name[16];
	char Root[10];
	char Suffix[4];
} TheaterDataType;

typedef struct {
	fixed Cost[SPEED_COUNT];
	bool Build;
} GroundType;

#endif
