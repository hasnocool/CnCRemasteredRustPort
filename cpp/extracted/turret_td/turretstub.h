#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `turret.cpp` (Tiberian Dawn) needs from the object model.
//
// `TIBERIANDAWN/TURRET.CPP` includes `function.h` (the umbrella) and
// `turret.h`. Measured with `tools/measure_units.py --defines shipped`:
// 233 own live lines; class set ['BulletClass', 'BulletTypeClass',
// 'DriveClass', 'TurretClass', 'WeaponTypeClass'].
//
// De-virtualised closure, shipped bodies where the logic is the dependency's
// own arithmetic:
//   * `FacingClass` -- `FACING.H:44-73` members plus `FACING.CPP` bodies
//     (Set_Desired/Set_Current/Rotation_Adjust), `Facing_To_32` over the
//     shipped `CONST.CPP` table;
//   * `Coord_Move`/`Move_Point` -- `COORD.CPP:171-177,471-598` over the
//     shipped Cos/Sin tables, calcx/calcy reduced to the shift they spell;
//   * `Direction(COORDINATE,COORDINATE)` -- `Desired_Facing256` from
//     `FACE.CPP:147-224` (the WWLIB body, also `cnc_face`'s unit);
//   * `Fixed_To_Cardinal` -- `COORDA.ASM` form as in `audiostreamstub.h`;
//   * `TCountDownTimerClass` -- `FTIMER.H:43-83` fields/methods over the
//     stub `Frame` clock. `operator=(long)` is spelled directly; the shipped
//     `Reload = TICKS_PER_SECOND * 30` reaches it through a temporary timer
//     whose Started is the same Frame, so the observable pair is identical.
//   * `DriveClass` -- flattened to the members the unit reaches: `Class`,
//     `Coord` (for `Center_Coord`), `PrimaryFacing`, `TarCom`/`NavCom`,
//     `IsRotating`/`IsFiring` (`FOOT.H:92,99`), `IsSecondShot`
//     (`TECHNO.H:144`), `IsTurretLockedDown` (`DRIVE.H:89`). Its reached
//     methods (`AI`, `Fire_At`, `Can_Fire`, `Unlimbo`, `Mark`) are recorders
//     in `turretstub.cpp` with harness-configurable returns; `Direction(TARGET)`
//     keeps the shipped `ABSTRACT.H:98` form over the `As_Coord` hook and
//     `Target_Legal` is the shipped free function (`FUNCTION.H:727`) as a
//     configurable hook.
//   * `UnitTypeClass`/`WeaponTypeClass`/`BulletTypeClass` -- only the reached
//     fields (`TYPE.H`): Type, IsTurretEquipped, IsLockTurret,
//     IsRadarEquipped, ROT, TurretOffset, Primary/Secondary; Fires; IsHoming.
//     `Weapons`/`BulletTypes` are harness-set tables; `As_Reference` indexes
//     the bullet table exactly as shipped.
//
// Widths are the shipped Win32 ones: TARGET u16, COORDINATE u32, CELL i16,
// UnitType/HousesType/WeaponType/BulletType signed char, DirType/FireErrorType
// unsigned char, TurretOffset signed char, ROT unsigned char.
#ifndef TURRETSTUB_H
#define TURRETSTUB_H

#include <stdint.h>
#include <stddef.h>

#ifndef ABS
#define ABS(x) (((x) < 0) ? -(x) : (x))
#endif
#ifndef MIN
#define MIN(a,b) (((a) < (b)) ? (a) : (b))
#endif
#ifndef MAX
#define MAX(a,b) (((a) > (b)) ? (a) : (b))
#endif

#define TICKS_PER_SECOND 15
#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)

typedef uint16_t TARGET;
#define TARGET_NONE ((TARGET)0)
typedef uint32_t COORDINATE;
typedef int16_t CELL;

typedef enum HousesType : char {
	HOUSE_NONE=-1,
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
	HOUSE_FIRST=HOUSE_GOOD
} HousesType;

typedef enum UnitType : char{
	UNIT_NONE=-1,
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
	UNIT_FIRST=0
} UnitType;

typedef enum WeaponType : char {
	WEAPON_NONE=-1,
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

typedef enum BulletType : char {
	BULLET_NONE=-1,
	BULLET_SNIPER,
	BULLET_BULLET,
	BULLET_APDS,
	BULLET_HE,
	BULLET_SSM,
	BULLET_SSM2,
	BULLET_SAM,
	BULLET_TOW,
	BULLET_FLAME,
	BULLET_CHEMSPRAY,
	BULLET_NAPALM,
	BULLET_GRENADE,
	BULLET_LASER,
	BULLET_NUKE_UP,
	BULLET_NUKE_DOWN,
	BULLET_HONEST_JOHN,
	BULLET_SPREADFIRE,
	BULLET_HEADBUTT,
	BULLET_TREXBITE,
	BULLET_COUNT
} BulletType;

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

typedef enum MarkType : unsigned char {
	MARK_UP,
	MARK_DOWN,
	MARK_CHANGE,
	MARK_OVERLAP_DOWN,
	MARK_OVERLAP_UP
} MarkType;

typedef enum FacingType : char {
	FACING_NONE=-1,
	FACING_N,
	FACING_NE,
	FACING_E,
	FACING_SE,
	FACING_S,
	FACING_SW,
	FACING_W,
	FACING_NW,
	FACING_COUNT,
	FACING_FIRST=0
} FacingType;

typedef enum DirType : unsigned char {
	DIR_MIN=0,
	DIR_N=0,
	DIR_NE=1<<5,
	DIR_E=2<<5,
	DIR_SE=3<<5,
	DIR_S=4<<5,
	DIR_SW=5<<5,
	DIR_SW_X1=(5<<5)-8,
	DIR_SW_X2=(5<<5)-16,
	DIR_W=6<<5,
	DIR_NW=7<<5,
	DIR_MAX=254
} DirType;

inline DirType operator + (DirType f1, DirType f2)
{
	return (DirType)(((int)f1 + (int)f2) & 0x00FF);
}
inline DirType operator + (DirType f1, int f2)
{
	return (DirType)(((int)f1 + (int)f2) & 0x00FF);
}
inline DirType operator - (DirType f1, DirType f2)
{
	return (DirType)(((int)f1 - (int)f2) & 0x00FF);
}
inline DirType operator - (DirType f1, int f2)
{
	return (DirType)(((int)f1 - (int)f2) & 0x00FF);
}

typedef struct {
	COORDINATE Center;
	int Distance;
} FireDataType;

/* The stub game clock (`FTIMER.H` reads the global `Frame`). */
extern cnc_long Frame;

inline COORDINATE XY_Coord(int x, int y)
{
	return (COORDINATE)(((uint32_t)(uint16_t)(y) << 16) | (uint32_t)(uint16_t)(x));
}
inline int Coord_X(COORDINATE coord) { return (int16_t)(coord & 0xFFFFu); }
inline int Coord_Y(COORDINATE coord) { return (int16_t)((coord >> 16) & 0xFFFFu); }

inline FacingType Dir_Facing(DirType facing)
{
	return (FacingType)(((unsigned char)(facing+0x10)&0xFF)>>5);
}

/* `CONST.CPP:132-135`, verbatim. */
static unsigned char const Pixel2Lepton[24] = {
	0x00,0x0B,0x15,0x20,0x2B,0x35,0x40,0x4B,
	0x55,0x60,0x6B,0x75,0x80,0x8B,0x95,0xA0,
	0xAB,0xB5,0xC0,0xCB,0xD5,0xE0,0xEB,0xF5
};

/* `CONST.CPP:201-210`, verbatim. */
static unsigned char const Facing32[256] = {
	0,0,0,0,0,1,1,1,1,1,1,1,1,1,2,2,2,2,2,2,2,2,3,3,3,3,3,3,3,3,3,3,
	3,4,4,4,4,4,4,5,5,5,5,5,5,5,6,6,6,6,6,6,6,7,7,7,7,7,7,7,8,8,8,8,
	8,8,8,9,9,9,9,9,9,9,10,10,10,10,10,10,10,11,11,11,11,11,11,11,12,12,12,12,12,12,12,12,
	13,13,13,13,13,13,13,13,14,14,14,14,14,14,14,14,15,15,15,15,15,15,15,15,15,16,16,16,16,16,16,
	16,16,16,16,16,17,17,17,17,17,17,17,17,17,18,18,18,18,18,18,18,18,18,19,19,19,19,19,19,19,
	19,20,20,20,20,20,20,21,21,21,21,21,21,22,22,22,22,22,22,23,23,23,23,23,23,23,23,24,24,24,24,
	24,24,24,25,25,25,25,25,25,26,26,26,26,26,26,27,27,27,27,27,27,28,28,28,28,28,28,28,28,
	29,29,29,29,29,29,29,29,30,30,30,30,30,30,30,30,30,31,31,31,31,31,31,31,31,31,0,0,0,0,0,0
};

inline int Facing_To_32(DirType facing) { return Facing32[facing]; }

/* `COORDA.ASM:111`'s Fixed_To_Cardinal, statement for statement. */
inline unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed)
{
	uint32_t product = (uint32_t)base * (uint32_t)fixed;
	product += 0x80u;
	if (product & 0xFF000000u) {
		return (0xFFFFu);
	}
	return ((unsigned)(product >> 8));
}

/* `FACE.CPP:147-224` Desired_Facing256, statement for statement. */
inline DirType Desired_Facing256(int srcx, int srcy, int dstx, int dsty)
{
	int composite=0;
	int xdiff = dstx - srcx;
	if (xdiff < 0) {
		composite |= 0x00C0;
		xdiff = -xdiff;
	}
	int ydiff = srcy - dsty;
	if (ydiff < 0) {
		composite ^= 0x0040;
		ydiff = -ydiff;
	}
	if (xdiff == 0 && ydiff == 0) return(DirType(0xFF));
	unsigned bigger;
	unsigned smaller;
	if (xdiff < ydiff) {
		smaller = xdiff;
		bigger = ydiff;
	} else {
		smaller = ydiff;
		bigger = xdiff;
	}
	int frac = (smaller * 32U) / bigger;
	int adder = (composite & 0x0040);
	if (xdiff > ydiff) {
		adder ^= 0x0040;
	}
	if (adder) {
		frac = (adder - frac)-1;
	}
	composite += frac;
	return(DirType(composite & 0x00FF));
}

inline DirType Direction(COORDINATE coord1, COORDINATE coord2)
{
	return ((DirType)Desired_Facing256(Coord_X(coord1), Coord_Y(coord1), Coord_X(coord2), Coord_Y(coord2)));
}

/* `COORD.CPP:471-598` Move_Point over its shipped tables; calcx/calcy
** (`COORD.CPP:403-441`) spell `(param * distance) << 1 >> 8` sign-extended
** from bit 15, calcy negated. */
inline void Move_Point(short &x, short &y, DirType dir, unsigned short distance)
{
	static unsigned char const CosTable[256] = {
		0x00,0x03,0x06,0x09,0x0c,0x0f,0x12,0x15,
		0x18,0x1b,0x1e,0x21,0x24,0x27,0x2a,0x2d,
		0x30,0x33,0x36,0x39,0x3b,0x3e,0x41,0x43,
		0x46,0x49,0x4b,0x4e,0x50,0x52,0x55,0x57,
		0x59,0x5b,0x5e,0x60,0x62,0x64,0x65,0x67,
		0x69,0x6b,0x6c,0x6e,0x6f,0x71,0x72,0x74,
		0x75,0x76,0x77,0x78,0x79,0x7a,0x7b,0x7b,
		0x7c,0x7d,0x7d,0x7e,0x7e,0x7e,0x7e,0x7e,
		0x7f,0x7e,0x7e,0x7e,0x7e,0x7e,0x7d,0x7d,
		0x7c,0x7b,0x7b,0x7a,0x79,0x78,0x77,0x76,
		0x75,0x74,0x72,0x71,0x70,0x6e,0x6c,0x6b,
		0x69,0x67,0x66,0x64,0x62,0x60,0x5e,0x5b,
		0x59,0x57,0x55,0x52,0x50,0x4e,0x4b,0x49,
		0x46,0x43,0x41,0x3e,0x3b,0x39,0x36,0x33,
		0x30,0x2d,0x2a,0x27,0x24,0x21,0x1e,0x1b,
		0x18,0x15,0x12,0x0f,0x0c,0x09,0x06,0x03,
		0x00,0xfd,0xfa,0xf7,0xf4,0xf1,0xee,0xeb,
		0xe8,0xe5,0xe2,0xdf,0xdc,0xd9,0xd6,0xd3,
		0xd0,0xcd,0xca,0xc7,0xc5,0xc2,0xbf,0xbd,
		0xba,0xb7,0xb5,0xb2,0xb0,0xae,0xab,0xa9,
		0xa7,0xa5,0xa2,0xa0,0x9e,0x9c,0x9a,0x99,
		0x97,0x95,0x94,0x92,0x91,0x8f,0x8e,0x8c,
		0x8b,0x8a,0x89,0x88,0x87,0x86,0x85,0x85,
		0x84,0x83,0x83,0x82,0x82,0x82,0x82,0x82,
		0x82,0x82,0x82,0x82,0x82,0x82,0x83,0x83,
		0x84,0x85,0x85,0x86,0x87,0x88,0x89,0x8a,
		0x8b,0x8c,0x8e,0x8f,0x90,0x92,0x94,0x95,
		0x97,0x99,0x9a,0x9c,0x9e,0xa0,0xa2,0xa5,
		0xa7,0xa9,0xab,0xae,0xb0,0xb2,0xb5,0xb7,
		0xba,0xbd,0xbf,0xc2,0xc5,0xc7,0xca,0xcd,
		0xd0,0xd3,0xd6,0xd9,0xdc,0xdf,0xe2,0xe5,
		0xe8,0xeb,0xee,0xf1,0xf4,0xf7,0xfa,0xfd,
	};
	static unsigned char const SinTable[256] = {
		0x7f,0x7e,0x7e,0x7e,0x7e,0x7e,0x7d,0x7d,
		0x7c,0x7b,0x7b,0x7a,0x79,0x78,0x77,0x76,
		0x75,0x74,0x72,0x71,0x70,0x6e,0x6c,0x6b,
		0x69,0x67,0x66,0x64,0x62,0x60,0x5e,0x5b,
		0x59,0x57,0x55,0x52,0x50,0x4e,0x4b,0x49,
		0x46,0x43,0x41,0x3e,0x3b,0x39,0x36,0x33,
		0x30,0x2d,0x2a,0x27,0x24,0x21,0x1e,0x1b,
		0x18,0x15,0x12,0x0f,0x0c,0x09,0x06,0x03,
		0x00,0xfd,0xfa,0xf7,0xf4,0xf1,0xee,0xeb,
		0xe8,0xe5,0xe2,0xdf,0xdc,0xd9,0xd6,0xd3,
		0xd0,0xcd,0xca,0xc7,0xc5,0xc2,0xbf,0xbd,
		0xba,0xb7,0xb5,0xb2,0xb0,0xae,0xab,0xa9,
		0xa7,0xa5,0xa2,0xa0,0x9e,0x9c,0x9a,0x99,
		0x97,0x95,0x94,0x92,0x91,0x8f,0x8e,0x8c,
		0x8b,0x8a,0x89,0x88,0x87,0x86,0x85,0x85,
		0x84,0x83,0x83,0x82,0x82,0x82,0x82,0x82,
		0x82,0x82,0x82,0x82,0x82,0x82,0x83,0x83,
		0x84,0x85,0x85,0x86,0x87,0x88,0x89,0x8a,
		0x8b,0x8c,0x8e,0x8f,0x90,0x92,0x94,0x95,
		0x97,0x99,0x9a,0x9c,0x9e,0xa0,0xa2,0xa5,
		0xa7,0xa9,0xab,0xae,0xb0,0xb2,0xb5,0xb7,
		0xba,0xbd,0xbf,0xc2,0xc5,0xc7,0xca,0xcd,
		0xd0,0xd3,0xd6,0xd9,0xdc,0xdf,0xe2,0xe5,
		0xe8,0xeb,0xee,0xf1,0xf4,0xf7,0xfa,0xfd,
		0x00,0x03,0x06,0x09,0x0c,0x0f,0x12,0x15,
		0x18,0x1b,0x1e,0x21,0x24,0x27,0x2a,0x2d,
		0x30,0x33,0x36,0x39,0x3b,0x3e,0x41,0x43,
		0x46,0x49,0x4b,0x4e,0x50,0x52,0x55,0x57,
		0x59,0x5b,0x5e,0x60,0x62,0x64,0x65,0x67,
		0x69,0x6b,0x6c,0x6e,0x6f,0x71,0x72,0x74,
		0x75,0x76,0x77,0x78,0x79,0x7a,0x7b,0x7b,
		0x7c,0x7d,0x7d,0x7e,0x7e,0x7e,0x7e,0x7e,
	};
	int32_t prodx = (int32_t)(int8_t)CosTable[dir] * (int32_t)distance;
	int32_t prody = (int32_t)(int8_t)SinTable[dir] * (int32_t)distance;
	x = (short)(x + (int16_t)((prodx << 1) >> 8));
	y = (short)(y - (int16_t)((prody << 1) >> 8));
}

inline COORDINATE Coord_Move(COORDINATE start, DirType dir, unsigned short distance)
{
	short x = (short)Coord_X(start);
	short y = (short)Coord_Y(start);
	Move_Point(x, y, dir, distance);
	return XY_Coord(x, y);
}

/* `FTIMER.H:43-83`, verbatim fields and bodies. */
class TCountDownTimerClass {
	public:
		TCountDownTimerClass(cnc_long set=0) {
			Set(set);
		};
		~TCountDownTimerClass(void) {}
		TCountDownTimerClass & operator=(cnc_long set) {
			Set(set);
			return (*this);
		};
		operator cnc_long(void) const {return Time();};
		void Set(cnc_long set) {
			Started = Frame;
			DelayTime = set;
		};
		void Clear(void) {
			Started   = -1;
			DelayTime = 0;
		};
		cnc_long Get_Start(void) const {
			return(Started);
		};
		cnc_long Get_Delay(void) const {
			return(DelayTime);
		};
		bool Active(void) const {
			return(Started != -1);
		};
		int Expired(void) const {return (Time() == 0);};
		cnc_long Time(void) const {
			cnc_long remain = DelayTime - (Frame-Started);
			if (remain < 0) remain = 0;
			return(remain);
		};
		cnc_long Started;
		cnc_long DelayTime;
};

/* `FACING.H:44-73` + `FACING.CPP` bodies. Fields are public here so the
** harness can preset both facings; the shipped accessors are kept. */
class FacingClass {
	public:
		FacingClass(void) {
			CurrentFacing = DIR_N;
			DesiredFacing = DIR_N;
		};
		FacingClass(DirType dir) {CurrentFacing = DesiredFacing = dir;};
		operator DirType(void) const {return CurrentFacing;};
		FacingClass & operator=(DirType facing) {
			CurrentFacing = facing;
			DesiredFacing = facing;
			return (*this);
		};
		DirType Current(void) const {return CurrentFacing;};
		DirType Desired(void) const {return DesiredFacing;};
		int Set_Desired(DirType facing) {
			if (DesiredFacing != facing) {
				DesiredFacing = facing;
				return(true);
			}
			return(false);
		};
		int Set_Current(DirType facing) {
			if (CurrentFacing != facing) {
				CurrentFacing = facing;
				return(true);
			}
			return(false);
		};
		void Set(DirType facing) {
			Set_Current(facing);
			Set_Desired(facing);
		};
		DirType Get(void) const { return CurrentFacing; }
		int Is_Rotating(void) const {return (DesiredFacing != CurrentFacing);};
		int Difference(void) const {return (signed char)(*((unsigned char*)&DesiredFacing) - *((unsigned char*)&CurrentFacing));};
		int Difference(DirType facing) const {return (signed char)(*((signed char*)&facing) - *((signed char*)&CurrentFacing));};
		int Rotation_Adjust(int rate) {
			if (Is_Rotating()) {
				rate = MIN(rate, 127);
				DirType oldfacing = CurrentFacing;
				int diff = Difference();
				if (ABS(diff) < rate) {
					CurrentFacing = DesiredFacing;
				} else {
					if (diff < 0) {
						CurrentFacing = (DirType)(CurrentFacing - (DirType)rate);
					} else {
						CurrentFacing = (DirType)(CurrentFacing + (DirType)rate);
					}
				}
				return(Facing_To_32(CurrentFacing) != Facing_To_32(oldfacing));
			}
			return(false);
		};
		DirType CurrentFacing;
		DirType DesiredFacing;
};

class WeaponTypeClass {
	public:
		BulletType Fires;
};

class BulletTypeClass {
	public:
		unsigned IsHoming;
		static BulletTypeClass const & As_Reference(BulletType type);
};

class UnitTypeClass {
	public:
		UnitType Type;
		unsigned IsTurretEquipped;
		unsigned IsLockTurret;
		unsigned IsRadarEquipped;
		unsigned char ROT;
		signed char TurretOffset;
		WeaponType Primary;
		WeaponType Secondary;
};

class BulletClass {
	public:
		int Dummy;
};

/* Harness-set type tables (`EXTERNS.H:345` Weapons; BulletTypes likewise). */
extern WeaponTypeClass const Weapons[64];
extern BulletTypeClass const BulletTypes[64];

/* Fixture hooks supplied by `turretstub.cpp`. */
UnitTypeClass const * CNC_TurretTd_UnitType_Ptr(UnitType classid);
void CNC_TurretTd_Drive_Construct(UnitType classid, HousesType house);
COORDINATE As_Coord(TARGET target);
bool Target_Legal(TARGET target);

class DriveClass {
	public:
		UnitTypeClass const * Class;
		COORDINATE Coord;
		FacingClass PrimaryFacing;
		TARGET TarCom;
		TARGET NavCom;
		unsigned IsRotating;
		unsigned IsFiring;
		unsigned IsSecondShot;
		unsigned IsTurretLockedDown;

		DriveClass(UnitType classid, HousesType house);
		DriveClass(void);
		virtual ~DriveClass(void) {}

		operator UnitType(void) const {return Class->Type;};

		COORDINATE Center_Coord(void) const {return Coord;};
		DirType Direction(TARGET target) const {return ::Direction(Center_Coord(), As_Coord(target));};

		void AI(void);
		BulletClass * Fire_At(TARGET target, int which);
		FireErrorType Can_Fire(TARGET target, int which) const;
		bool Unlimbo(COORDINATE coord, DirType dir);
		bool Mark(MarkType mark);
};

inline DriveClass::DriveClass(UnitType classid, HousesType house)
{
	Class = CNC_TurretTd_UnitType_Ptr(classid);
	Coord = 0;
	PrimaryFacing = FacingClass(DIR_N);
	TarCom = TARGET_NONE;
	NavCom = TARGET_NONE;
	IsRotating = 0;
	IsFiring = 0;
	IsSecondShot = 0;
	IsTurretLockedDown = 0;
	CNC_TurretTd_Drive_Construct(classid, house);
}

inline DriveClass::DriveClass(void)
{
	Class = NULL;
	Coord = 0;
	PrimaryFacing = FacingClass(DIR_N);
	TarCom = TARGET_NONE;
	NavCom = TARGET_NONE;
	IsRotating = 0;
	IsFiring = 0;
	IsSecondShot = 0;
	IsTurretLockedDown = 0;
}

#endif
