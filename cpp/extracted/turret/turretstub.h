// The closure `turret.cpp` needs from the object model -- the Red Alert copy.
//
// `REDALERT/TURRET.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is 10 own live lines, and its three
// bodies are all constructors/destructor:
//
//   * `TurretClass::~TurretClass(void)` -- empty;
//   * `TurretClass::TurretClass(void)` -- empty;
//   * `TurretClass::TurretClass(UnitType classid, HousesType house)` --
//     `DriveClass(classid, house)` and nothing else.
//
// The two `*Class` names the unit reaches are `TurretClass` (the module) and
// `DriveClass` (its base). `TURRET.H:40` declares
// `TurretClass : public DriveClass` with no data members of its own; the
// measured class set is `['DriveClass', 'TurretClass']`.
//
// The base is de-virtualised here, the way `checkboxstub.h` de-virtualises
// `ToggleClass`:
//
//   * `DriveClass(classid, house)` is the shipped call. The live Red Alert
//     `DRIVE.H:91` constructor is `DriveClass(RTTIType, int, HousesType)`; this
//     vestigial turret unit still carries the Tiberian Dawn two-argument call
//     (`TIBERIANDAWN/DRIVE.H:101`), and the unit is not listed in
//     `REDALERT/RedAlert.vcxproj`, so the stub mirrors the reached call exactly
//     and forwards both values to the recorder below.
//   * The flattened fields are the ones the Red Alert `DriveClass` constructor
//     initialises (`REDALERT/DRIVE.CPP:462-471`): the four flags, the Moebius
//     timer and cell, the speed accumulator and the track pair. The one-bit
//     flags are plain `unsigned` here: the reached code never reads them, so
//     the bit packing is not observable, and the translator emits full-width
//     fields anyway.
//   * Widths, as the shipped Win32 build spells them: `CELL` is
//     `signed short` (`DEFINES.H:557`), so 16 bits; the two enums are `char`
//     enums, so eight bits. `MoebiusCountDown` is a
//     `CDTimerClass<FrameTimerClass>`; only its zero value is ever observable
//     here, and it is modelled as the 32-bit stored value.
//
// The unit's header additionally declares `Code_Pointers`/`Decode_Pointers`
// (`TURRET.H:44-47`) with no definition anywhere in the Red Alert tree. They
// are virtual, so the stub translation unit supplies empty definitions purely
// for linkage; the unit never calls them.
#ifndef TURRETSTUB_H
#define TURRETSTUB_H

#include <stdint.h>

/* `DEFINES.H:1612`'s `UnitType`, with the shipped `FIXIT_*` blocks on. */
typedef enum UnitType : char {
	UNIT_NONE = -1,
	UNIT_HTANK,
	UNIT_MTANK,
	UNIT_MTANK2,
	UNIT_LTANK,
	UNIT_APC,
	UNIT_MINELAYER,
	UNIT_JEEP,
	UNIT_HARVESTER,
	UNIT_ARTY,
	UNIT_MRJ,
	UNIT_MGG,
	UNIT_MCV,
	UNIT_V2_LAUNCHER,
	UNIT_TRUCK,
	UNIT_ANT1,
	UNIT_ANT2,
	UNIT_ANT3,
	UNIT_CHRONOTANK,
	UNIT_TESLATANK,
	UNIT_MAD,
	UNIT_DEMOTRUCK,
	UNIT_PHASE,
	UNIT_COUNT,
	UNIT_FIRST = 0,
	UNIT_RA_COUNT = UNIT_CHRONOTANK
} UnitType;

/* `DEFINES.H:1171`'s `HousesType`. */
typedef enum HousesType : char {
	HOUSE_NONE = -1,
	HOUSE_SPAIN,
	HOUSE_GREECE,
	HOUSE_USSR,
	HOUSE_ENGLAND,
	HOUSE_UKRAINE,
	HOUSE_GERMANY,
	HOUSE_FRANCE,
	HOUSE_TURKEY,
	HOUSE_GOOD,
	HOUSE_BAD,
	HOUSE_NEUTRAL,
	HOUSE_JP,
	HOUSE_MULTI1,
	HOUSE_MULTI2,
	HOUSE_MULTI3,
	HOUSE_MULTI4,
	HOUSE_MULTI5,
	HOUSE_MULTI6,
	HOUSE_MULTI7,
	HOUSE_MULTI8,
	HOUSE_COUNT,
	HOUSE_FIRST = 0
} HousesType;

/* `DEFINES.H:557`. */
typedef int16_t CELL;

/* The observed forward of the shipped `DriveClass(classid, house)` call. The
** base's own base (`FootClass`) is outside this unit's closure; this records
** the two arguments the turret constructor hands the drive constructor. */
void TurretBase_Construct(UnitType classid, HousesType house);

/* `DRIVE.H:44`'s base, flattened to the closure. */
class DriveClass {
	public:
		/* `DRIVE.H:48-101`, in declaration order. */
		unsigned IsHarvesting;
		unsigned IsMoebius;
		int32_t MoebiusCountDown;
		CELL MoebiusCell;
		unsigned IsTurretLockedDown;
		unsigned IsOnShortTrack;

		int32_t SpeedAccum;
		int32_t TrackNumber;
		int32_t TrackIndex;

		DriveClass(UnitType classid, HousesType house);
		DriveClass(void);
		virtual ~DriveClass(void) {}
};

/* `DRIVE.CPP:462-471`'s initializer list, with the shipped two-argument call
** substituting for the three-argument one the live Red Alert base carries.
** `TrackNumber` starts at -1 and `TrackIndex` at 0; the flags and the
** accumulator start false/zero. */
inline DriveClass::DriveClass(UnitType classid, HousesType house)
{
	IsMoebius = 0;
	IsHarvesting = 0;
	IsTurretLockedDown = 0;
	IsOnShortTrack = 0;
	SpeedAccum = 0;
	MoebiusCountDown = 0;
	MoebiusCell = 0;
	TrackNumber = -1;
	TrackIndex = 0;
	TurretBase_Construct(classid, house);
}

/* The shipped `TurretClass(void)` implicitly default-constructs its base. The
** live Red Alert `DriveClass` has no default constructor; the stub supplies a
** zeroing one so the dead unit's empty default constructor is well defined
** and comparable. */
inline DriveClass::DriveClass(void)
{
	IsMoebius = 0;
	IsHarvesting = 0;
	IsTurretLockedDown = 0;
	IsOnShortTrack = 0;
	SpeedAccum = 0;
	MoebiusCountDown = 0;
	MoebiusCell = 0;
	TrackNumber = 0;
	TrackIndex = 0;
}

#endif
