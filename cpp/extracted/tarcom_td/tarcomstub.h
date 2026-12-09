// The closure `tarcom.cpp` needs from the Tiberian Dawn object model.
//
// `TIBERIANDAWN/TARCOM.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured: the unit is 65 own live lines, and its live
// bodies are `TarComClass::~TarComClass`, `TarComClass::AI` and (under
// `CHEAT_KEYS`, not in the shipped build) `TarComClass::Debug_Dump`. The four
// `*Class` names it reaches are `TarComClass` (the module), `TurretClass` (its
// immediate base), `UnitClass` (the downcast in the fire-animation branch) and
// `WeaponTypeClass` (the weapon's sound).
//
// The bases are de-virtualised here, the way `shapebtnstub.h` does for the
// shape button and `turretstub.h` for the Red Alert turret:
//
//   * `DriveClass` carries only the members `TarComClass::AI` reaches:
//     `Class`, `IsFiring`, `IsRotating`, `IsDriving`, `NavCom`, `TarCom`,
//     `PrimaryFacing` and `Coord`. The shipped one-bit flags are plain
//     `unsigned` here: every one is read and written as a boolean in the
//     reached code, so the bit packing is not observable.
//   * `TurretClass` adds the reached `SecondaryFacing`, its two constructors and
//     the three base calls the body makes: `AI()`, `Can_Fire()` and `Fire_At()`.
//   * `UnitClass` is the downcast in
//     `((UnitClass *)this)->Class->IsFireAnim`. The only member that cast reads
//     is `Class`, which `TarComClass` already carries through `DriveClass`; the
//     up-cast is therefore the identity here (`typedef TarComClass UnitClass`),
//     not a reconstruction of the whole unit hierarchy.
//
// The game services the body calls are declared here and recorded in
// `tarcomstub.cpp`; the differential harness compares every argument and return
// on both sides. The scenario struct is the harness's input: it selects the
// unit descriptor, the weapon sounds, the target legality, the firing answer,
// the facing answer and the RTTI answer without the game's type tables.
//
// Shipped widths and values are pinned: `UnitType`/`HousesType` are `char`
// enums, `DirType` and `FireErrorType` are `unsigned char`, `TARGET` is
// `unsigned short`, `COORDINATE` is the Win32 32-bit unsigned long, `VocType`
// is a `char` enum. The shipped enumerators are transcribed from `DEFINES.H`.
#ifndef TARCOMSTUB_H
#define TARCOMSTUB_H

#include <stdint.h>

/* `DEFINES.H:1008-1039`'s `UnitType`, with the shipped blocks. */
typedef enum UnitType : char {
	UNIT_NONE = -1,
	UNIT_HTANK,
	UNIT_MTANK,
	UNIT_LTANK,
	UNIT_STANK,
	UNIT_FTANK,
	UNIT_VICE,
	UNIT_APC,
	UNIT_MLRS,
	UNIT_JEEP,
	UNIT_BUGGY,
	UNIT_HARVESTER,
	UNIT_ARTY,
	UNIT_MSAM,
	UNIT_HOVER,
	UNIT_MHQ,
	UNIT_GUNBOAT,
	UNIT_MCV,
	UNIT_BIKE,
	UNIT_TRIC,
	UNIT_TREX,
	UNIT_RAPT,
	UNIT_STEG,
	UNIT_COUNT,
	UNIT_FIRST = 0
} UnitType;

/* `DEFINES.H:655-670`'s `HousesType`. */
typedef enum HousesType : char {
	HOUSE_NONE = -1,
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
	HOUSE_COUNT,
	HOUSE_FIRST = HOUSE_GOOD
} HousesType;

/* `DEFINES.H:2118-2131`'s `DirType`. */
typedef enum DirType : unsigned char {
	DIR_MIN = 0,
	DIR_N = 0,
	DIR_NE = 1 << 5,
	DIR_E = 2 << 5,
	DIR_SE = 3 << 5,
	DIR_S = 4 << 5,
	DIR_SW = 5 << 5,
	DIR_SW_X1 = (5 << 5) - 8,
	DIR_SW_X2 = (5 << 5) - 16,
	DIR_W = 6 << 5,
	DIR_NW = 7 << 5,
	DIR_MAX = 254
} DirType;

/* `DEFINES.H:2073-2082`'s `FacingType`. */
typedef enum FacingType : char {
	FACING_NONE = -1,
	FACING_N,
	FACING_NE,
	FACING_E,
	FACING_SE,
	FACING_S,
	FACING_SW,
	FACING_W,
	FACING_NW
} FacingType;

/* `FUNCTION.H:739-740`'s two direction conversions, bodies verbatim. */
inline FacingType Dir_Facing(DirType facing)
{
	return (FacingType)(((unsigned char)((int)facing + 0x10) & 0xFF) >> 5);
}

inline DirType Facing_Dir(FacingType facing)
{
	return (DirType)((int)facing << 5);
}

/* `DEFINES.H:437-450`'s `FireErrorType`. */
typedef enum FireErrorType : unsigned char {
	FIRE_OK,
	FIRE_AMMO,
	FIRE_FACING,
	FIRE_REARM,
	FIRE_ROTATING,
	FIRE_ILLEGAL,
	FIRE_CANT,
	FIRE_MOVING,
	FIRE_RANGE,
	FIRE_CLOAKED,
	FIRE_BUSY
} FireErrorType;

/* `DEFINES.H:193-...`'s `RTTIType`, narrowed to the value this unit compares. */
typedef enum RTTIType : unsigned char {
	RTTI_NONE = 0,
	RTTI_INFANTRY,
	RTTI_INFANTRYTYPE,
	RTTI_UNIT
} RTTIType;

/* `DEFINES.H:1806-1840`'s `WeaponType`. */
typedef enum WeaponType : char {
	WEAPON_NONE = -1,
	WEAPON_RIFLE,
	WEAPON_CHAIN_GUN,
	WEAPON_PISTOL,
	WEAPON_M16,
	WEAPON_DRAGON,
	WEAPON_FLAMETHROWER,
	WEAPON_FLAME_TONGUE,
	WEAPON_CHEMSPRAY,
	WEAPON_GRENADE,
	WEAPON_75MM,
	WEAPON_105MM,
	WEAPON_120MM,
	WEAPON_TURRET_GUN,
	WEAPON_MAMMOTH_TUSK,
	WEAPON_MLRS,
	WEAPON_155MM,
	WEAPON_M60MG,
	WEAPON_TOMAHAWK,
	WEAPON_TOW_TWO,
	WEAPON_NAPALM,
	WEAPON_OBELISK_LASER,
	WEAPON_NIKE,
	WEAPON_HONEST_JOHN,
	WEAPON_STEG,
	WEAPON_TREX,
	WEAPON_COUNT
} WeaponType;

/* `DEFINES.H:2162-2173`'s `SpeedType`. */
typedef enum SpeedType : char {
	SPEED_NONE = -1,
	SPEED_FOOT,
	SPEED_TRACK,
	SPEED_HARVESTER,
	SPEED_WHEEL,
	SPEED_WINGED,
	SPEED_HOVER,
	SPEED_FLOAT,
	SPEED_COUNT,
	SPEED_FIRST = SPEED_FOOT
} SpeedType;

/* `DEFINES.H:2181`'s `VocType`, a `char` enum; only its stored value is read. */
typedef char VocType;

/* `DEFINES.H:1648,1651`: the Win32 32-bit unsigned long and unsigned short. */
typedef uint32_t COORDINATE;
typedef uint16_t TARGET;

#define TARGET_NONE ((TARGET)0)

/* The two scenario target ids; the recorder keys target legality on them. */
#define CNC_TARCOM_TARGET ((TARGET)0x1111)
#define CNC_NAVCOM_TARGET ((TARGET)0x2222)

/* `TYPE.H:858-960`'s `UnitTypeClass`, narrowed to the members this unit reads
** through `Class` (plus `Type`, which `DriveClass::operator UnitType` reads). */
class UnitTypeClass {
	public:
		UnitType Type;
		WeaponType Primary;
		WeaponType Secondary;
		unsigned IsFireAnim;
		unsigned IsLockTurret;
		unsigned IsTurretEquipped;
		SpeedType Speed;
};

/* `TYPE.H:46-93`'s `WeaponTypeClass`, narrowed to the one member this unit
** reads. */
class WeaponTypeClass {
	public:
		VocType Sound;
};

extern UnitTypeClass CNC_UnitType;
extern WeaponTypeClass Weapons[WEAPON_COUNT];

class BulletClass;

/* `FACING.H:44-73`, bodies verbatim from `FACING.CPP:58-116`. */
class FacingClass {
	public:
		FacingClass(void) { CurrentFacing = DIR_N; DesiredFacing = DIR_N; };
		FacingClass(DirType dir) { CurrentFacing = DesiredFacing = dir; };
		operator DirType(void) const { return CurrentFacing; };

		DirType Current(void) const { return CurrentFacing; };
		DirType Desired(void) const { return DesiredFacing; };

		int Set_Desired(DirType facing) {
			if (DesiredFacing != facing) {
				DesiredFacing = facing;
				return 1;
			}
			return 0;
		}

		int Set_Current(DirType facing) {
			if (CurrentFacing != facing) {
				CurrentFacing = facing;
				return 1;
			}
			return 0;
		}

		void Set(DirType facing) {
			Set_Current(facing);
			Set_Desired(facing);
		}

		int Is_Rotating(void) const { return DesiredFacing != CurrentFacing; }

		int Difference(DirType facing) const {
			return (signed char)((int)(signed char)facing - (int)(signed char)CurrentFacing);
		}

	private:
		DirType CurrentFacing;
		DirType DesiredFacing;
};

/* The harness input. The C++ and Rust recorders carry this identical
** `#[repr(C)]` layout; the harness writes the same values to both. */
struct CNC_TarCom_Config {
	int WhatAmI;
	int DirectionTarCom;
	int DirectionNavCom;
	int TargetLegalTarCom;
	int TargetLegalNavCom;
	int FirePrimary;
	int FireSecondary;
	int FireAtResult;
	int UnitType;
	int Primary;
	int Secondary;
	int IsFireAnim;
	int IsLockTurret;
	int IsTurretEquipped;
	int Speed;
	int WeaponSound[WEAPON_COUNT];
};

/* The observed calls. Fixed slots, sentinel-filled on reset. */
struct CNC_TarCom_Record {
	int BaseConstructCalls;
	int BaseConstructClass;
	int BaseConstructHouse;

	int BaseAICalls;

	int CanFireCalls;
	int CanFireWhich[16];
	int CanFireResult[16];

	int FireAtCalls;
	int FireAtTarget[16];
	int FireAtWhich[16];
	int FireAtResult[16];

	int SoundCalls;
	int SoundVoc[16];
	int SoundCoord[16];

	int DirectionCalls;
	int DirectionTarget[16];
	int DirectionResult[16];

	int TargetLegalCalls;
	int TargetLegalTarget[16];
	int TargetLegalResult[16];

	int WhatAmICalls;
	int WhatAmIResult;

	int DoUncloakCalls;
};

extern "C" {
CNC_TarCom_Config *CNC_TarCom_Config_Get(void);
CNC_TarCom_Record *CNC_TarCom_Record_Get(void);
void CNC_TarCom_Config_Reset(void);
void CNC_TarCom_Record_Reset(void);
void CNC_TarCom_Apply(void);

void CNC_TarCom_Base_Construct(int classid, int house);
void CNC_TarCom_Base_AI(void);
int CNC_TarCom_What_Am_I(void);
int CNC_TarCom_Direction(int target);
void CNC_TarCom_Do_Uncloak(void);
int CNC_TarCom_Can_Fire(int target, int which);
void *CNC_TarCom_Fire_At(int target, int which);
int CNC_TarCom_Target_Legal(int target);
void CNC_TarCom_Sound_Effect(int voc, unsigned int coord, int variation);
}

/* `DRIVE.H:44-...`'s base, flattened to the reached members. The `Class`
** pointer is the first member so the `UnitClass` up-cast in the shipped body
** observes the identical `Class` this object already carries. */
class DriveClass {
	public:
		UnitTypeClass const * Class;

		unsigned IsFiring;
		unsigned IsRotating;
		unsigned IsDriving;

		TARGET NavCom;
		TARGET TarCom;

		FacingClass PrimaryFacing;
		COORDINATE Coord;

		DriveClass(UnitType classid, HousesType house);
		DriveClass(void);
		~DriveClass(void) {}

		/* `DRIVE.H:...`: `operator UnitType(void) const {return Class->Type;}`. */
		operator UnitType(void) const { return Class->Type; }

		RTTIType What_Am_I(void) const;
		DirType Direction(TARGET target) const;
		void Do_Uncloak(void);
};

inline DriveClass::DriveClass(UnitType classid, HousesType house)
{
	Class = &CNC_UnitType;
	IsFiring = 0;
	IsRotating = 0;
	IsDriving = 0;
	NavCom = TARGET_NONE;
	TarCom = TARGET_NONE;
	Coord = 0;
	CNC_TarCom_Base_Construct((int)classid, (int)house);
}

inline DriveClass::DriveClass(void)
{
	Class = &CNC_UnitType;
	IsFiring = 0;
	IsRotating = 0;
	IsDriving = 0;
	NavCom = TARGET_NONE;
	TarCom = TARGET_NONE;
	Coord = 0;
}

inline RTTIType DriveClass::What_Am_I(void) const
{
	return (RTTIType)CNC_TarCom_What_Am_I();
}

inline DirType DriveClass::Direction(TARGET target) const
{
	return (DirType)CNC_TarCom_Direction((int)target);
}

inline void DriveClass::Do_Uncloak(void)
{
	CNC_TarCom_Do_Uncloak();
}

/* `TURRET.H:40`'s base, flattened to the reached members. */
class TurretClass : public DriveClass {
	public:
		FacingClass SecondaryFacing;

		TurretClass(UnitType classid, HousesType house);
		TurretClass(void);
		~TurretClass(void) {}

		void AI(void);
		FireErrorType Can_Fire(TARGET target, int which) const;
		BulletClass * Fire_At(TARGET target, int which);
};

inline TurretClass::TurretClass(UnitType classid, HousesType house)
	: DriveClass(classid, house)
{
}

inline TurretClass::TurretClass(void)
{
}

inline void TurretClass::AI(void)
{
	CNC_TarCom_Base_AI();
}

inline FireErrorType TurretClass::Can_Fire(TARGET target, int which) const
{
	return (FireErrorType)CNC_TarCom_Can_Fire((int)target, which);
}

inline BulletClass * TurretClass::Fire_At(TARGET target, int which)
{
	return (BulletClass *)CNC_TarCom_Fire_At((int)target, which);
}

/* `TARGET.CPP:399-401`'s entry condition, recorded. */
inline bool Target_Legal(TARGET target)
{
	return CNC_TarCom_Target_Legal((int)target) != 0;
}

/* `FUNCTION.H:328`'s two-argument form, recorded. */
inline void Sound_Effect(VocType voc, COORDINATE coord, int variation = 1)
{
	CNC_TarCom_Sound_Effect((int)voc, (unsigned int)coord, variation);
}

/* The shipped body's `((UnitClass *)this)->Class->IsFireAnim` downcast reads
** only `Class`, which `TarComClass` already carries; the up-cast is the
** identity in this de-virtualised closure. */
class TarComClass;
typedef TarComClass UnitClass;

#endif
