// The closure `TIBERIANDAWN/ADATA.CPP` needs from the object model.
//
// ADATA.CPP includes `function.h`, the umbrella that pulls in the whole object
// model. Measured: 2112 own live lines, class set
// `['AnimTypeClass', 'MixFileClass', 'ObjectTypeClass', 'RawFileClass']`.
// `AnimTypeClass` is the module; the other three are reached collaborators:
//
//   * `AbstractTypeClass` (`TYPE.H:232-264`) and `ObjectTypeClass`
//     (`TYPE.H:272-387`) are its base classes; their shipped bodies are in
//     `adata.h` (`ABSTRACT.CPP:99-104` / `OBJECT.CPP:113-139`).
//   * `RawFileClass` (`RAWFILE.H:133-210`) is de-virtualised to the two calls
//     `One_Time` makes: the filename constructor and `Is_Available`. The
//     shipped mixfile/shape lookup is asset I/O, so the stub reports the file
//     absent and the unit takes its shipped `MixFileClass::Retrieve` branch.
//   * `MixFileClass::Retrieve` (`MIXFILE.H:55`) returns a name-derived token
//     (FNV-1a, forced odd) instead of a real shape; identical on both sides.
//   * `_makepath`/`_MAX_FNAME`/`_MAX_EXT`: the MSVC CRT path helper.
//   * `Load_Alloc_Data` (`FUNCTION.H`): declared here; `adatastub.cpp` carries
//     the shipped `new char[size]; Read` body.
#ifndef ADATASTUB_TD_H
#define ADATASTUB_TD_H

#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

/* MSVC's `<stdlib.h>` path limits; the shipped `fullname` is their sum. */
#define _MAX_FNAME 256
#define _MAX_EXT 256
#define _MAX_PATH 260

/* `CONQUER.H:16`; the constructor's `fullname` argument. */
#define TXT_NONE 0

/* The CRT's `_makepath` for the one shipped call site (drive and directory
** NULL): join the name and extension into the caller's buffer. */
inline void _makepath(char * path, char const *, char const *,
		char const * name, char const * ext)
{
	path[0] = '\0';
	strncat(path, name, _MAX_PATH - 1);
	if (ext && ext[0]) {
		strncat(path, ext, _MAX_PATH - strlen(path) - 1);
	}
}

/* `DEFINES.H:193-217`, verbatim. */
typedef enum RTTIType : unsigned char {
	RTTI_NONE=0,
	RTTI_INFANTRY,
	RTTI_INFANTRYTYPE,
	RTTI_UNIT,
	RTTI_UNITTYPE,
	RTTI_AIRCRAFT,
	RTTI_AIRCRAFTTYPE,
	RTTI_BUILDING,
	RTTI_BUILDINGTYPE,

	RTTI_TERRAIN,
	RTTI_ABSTRACTTYPE,
	RTTI_ANIM,
	RTTI_ANIMTYPE,
	RTTI_BULLET,
	RTTI_BULLETTYPE,
	RTTI_OVERLAY,
	RTTI_OVERLAYTYPE,
	RTTI_SMUDGE,
	RTTI_SMUDGETYPE,
	RTTI_TEAM,
	RTTI_TEMPLATE,
	RTTI_TEMPLATETYPE,
	RTTI_TERRAINTYPE,
	RTTI_OBJECT,
	RTTI_SPECIAL
} RTTIType;

/* `DEFINES.H:1849-1857`, verbatim. */
typedef enum ArmorType : unsigned char {
	ARMOR_NONE,
	ARMOR_WOOD,
	ARMOR_ALUMINUM,
	ARMOR_STEEL,
	ARMOR_CONCRETE,

	ARMOR_COUNT
} ArmorType;

/* `DEFINES.H:1987-1995`, verbatim. */
typedef enum TheaterType : char {
	THEATER_NONE=-1,
	THEATER_DESERT,
	THEATER_JUNGLE,
	THEATER_TEMPERATE,
	THEATER_WINTER,

	THEATER_COUNT,
	THEATER_FIRST=0
} TheaterType;

/* `DEFINES.H:1414-1523`; the `#ifdef NEVER` infantry-decay entries are not
** part of the shipped build. */
typedef enum AnimType : char {
	ANIM_NONE=-1,
	ANIM_FBALL1=0,
	ANIM_GRENADE,
	ANIM_FRAG1,
	ANIM_FRAG2,
	ANIM_VEH_HIT1,
	ANIM_VEH_HIT2,
	ANIM_VEH_HIT3,
	ANIM_ART_EXP1,
	ANIM_NAPALM1,
	ANIM_NAPALM2,
	ANIM_NAPALM3,
	ANIM_SMOKE_PUFF,
	ANIM_PIFF,
	ANIM_PIFFPIFF,
	ANIM_FLAME_N,
	ANIM_FLAME_NE,
	ANIM_FLAME_E,
	ANIM_FLAME_SE,
	ANIM_FLAME_S,
	ANIM_FLAME_SW,
	ANIM_FLAME_W,
	ANIM_FLAME_NW,
	ANIM_CHEM_N,
	ANIM_CHEM_NE,
	ANIM_CHEM_E,
	ANIM_CHEM_SE,
	ANIM_CHEM_S,
	ANIM_CHEM_SW,
	ANIM_CHEM_W,
	ANIM_CHEM_NW,
	ANIM_FIRE_SMALL,
	ANIM_FIRE_MED,
	ANIM_FIRE_MED2,
	ANIM_FIRE_TINY,
	ANIM_MUZZLE_FLASH,
	ANIM_SMOKE_M,
	ANIM_BURN_SMALL,
	ANIM_BURN_MED,
	ANIM_BURN_BIG,
	ANIM_ON_FIRE_SMALL,
	ANIM_ON_FIRE_MED,
	ANIM_ON_FIRE_BIG,
	ANIM_SAM_N,
	ANIM_SAM_NE,
	ANIM_SAM_E,
	ANIM_SAM_SE,
	ANIM_SAM_S,
	ANIM_SAM_SW,
	ANIM_SAM_W,
	ANIM_SAM_NW,
	ANIM_GUN_N,
	ANIM_GUN_NE,
	ANIM_GUN_E,
	ANIM_GUN_SE,
	ANIM_GUN_S,
	ANIM_GUN_SW,
	ANIM_GUN_W,
	ANIM_GUN_NW,
	ANIM_LZ_SMOKE,
	ANIM_ION_CANNON,
	ANIM_ATOM_BLAST,
	ANIM_CRATE_DEVIATOR,
	ANIM_CRATE_DOLLAR,
	ANIM_CRATE_EARTH,
	ANIM_CRATE_EMPULSE,
	ANIM_CRATE_INVUN,
	ANIM_CRATE_MINE,
	ANIM_CRATE_RAPID,
	ANIM_CRATE_STEALTH,
	ANIM_CRATE_MISSILE,
	ANIM_ATOM_DOOR,
	ANIM_MOVE_FLASH,
	ANIM_OILFIELD_BURN,
	ANIM_TRIC_DIE,
	ANIM_TREX_DIE,
	ANIM_STEG_DIE,
	ANIM_RAPT_DIE,
	ANIM_CHEM_BALL,
	ANIM_FLAG,
	ANIM_BEACON,

	ANIM_FIRE_SMALL_VIRTUAL,
	ANIM_FIRE_MED_VIRTUAL,
	ANIM_FIRE_MED2_VIRTUAL,
	ANIM_FIRE_TINY_VIRTUAL,
	ANIM_BEACON_VIRTUAL,

	ANIM_COUNT,
	ANIM_FIRST=0
} AnimType;

/* `DEFINES.H:2181-2321`, verbatim with the `PETROGLYPH_EXAMPLE_MOD` entry
** absent; the table only spells nine of them. */
typedef enum VocType : char {
	VOC_NONE=-1,

	VOC_RAMBO_PRESENT,
	VOC_RAMBO_CMON,
	VOC_RAMBO_UGOTIT,
	VOC_RAMBO_COMIN,
	VOC_RAMBO_LAUGH,
	VOC_RAMBO_LEFTY,
	VOC_RAMBO_NOPROB,
	VOC_RAMBO_ONIT,
	VOC_RAMBO_YELL,
	VOC_RAMBO_ROCK,
	VOC_RAMBO_TUFF,
	VOC_RAMBO_YEA,
	VOC_RAMBO_YES,
	VOC_RAMBO_YO,

	VOC_GIRL_OKAY,
	VOC_GIRL_YEAH,
	VOC_GUY_OKAY,
	VOC_GUY_YEAH,

	VOC_2DANGER,
	VOC_ACKNOWL,
	VOC_AFFIRM,
	VOC_AWAIT,
	VOC_MOVEOUT,
	VOC_NEGATIVE,
	VOC_NO_PROB,
	VOC_READY,
	VOC_REPORT,
	VOC_RIGHT_AWAY,
	VOC_ROGER,
	VOC_UGOTIT,
	VOC_UNIT,
	VOC_VEHIC,
	VOC_YESSIR,

	VOC_BAZOOKA,
	VOC_BLEEP,
	VOC_BOMB1,
	VOC_BUTTON,
	VOC_RADAR_ON,
	VOC_CONSTRUCTION,
	VOC_CRUMBLE,
	VOC_FLAMER1,
	VOC_RIFLE,
	VOC_M60,
	VOC_GUN20,
	VOC_M60A,
	VOC_MINI,
	VOC_RELOAD,
	VOC_SLAM,
	VOC_HVYGUN10,
	VOC_ION_CANNON,
	VOC_MGUN11,
	VOC_MGUN2,
	VOC_NUKE_FIRE,
	VOC_NUKE_EXPLODE,
	VOC_LASER,
	VOC_LASER_POWER,
	VOC_RADAR_OFF,
	VOC_SNIPER,
	VOC_ROCKET1,
	VOC_ROCKET2,
	VOC_MOTOR,
	VOC_SCOLD,
	VOC_SIDEBAR_OPEN,
	VOC_SIDEBAR_CLOSE,
	VOC_SQUISH2,
	VOC_TANK1,
	VOC_TANK2,
	VOC_TANK3,
	VOC_TANK4,
	VOC_UP,
	VOC_DOWN,
	VOC_TARGET,
	VOC_SONAR,
	VOC_TOSS,
	VOC_CLOAK,
	VOC_BURN,
	VOC_TURRET,
	VOC_XPLOBIG4,
	VOC_XPLOBIG6,
	VOC_XPLOBIG7,
	VOC_XPLODE,
	VOC_XPLOS,
	VOC_XPLOSML2,

	VOC_SCREAM1,
	VOC_SCREAM3,
	VOC_SCREAM4,
	VOC_SCREAM5,
	VOC_SCREAM6,
	VOC_SCREAM7,
	VOC_SCREAM10,
	VOC_SCREAM11,
	VOC_SCREAM12,
	VOC_YELL1,

	VOC_YES,
	VOC_COMMANDER,
	VOC_HELLO,
	VOC_HMMM,
	VOC_EXCELLENT3,
	VOC_OF_COURSE,
	VOC_YESYES,
	VOC_QUIP1,
	VOC_THANKS,

	VOC_CASHTURN,
	VOC_BLEEPY3,

	VOC_DINOMOUT,
	VOC_DINOYES,
	VOC_DINOATK1,
	VOC_DINODIE1,

	VOC_BEACON,

	VOC_COUNT,
	VOC_BUILD_SELECT=VOC_TARGET
} VocType;

#ifndef SEEK_SET
#define SEEK_SET 0
#define SEEK_CUR 1
#define SEEK_END 2
#endif

/* `WWFILE.H`, de-virtualised to the calls this unit makes. */
class FileClass
{
	public:
		unsigned char const * Data;
		int32_t DataSize;
		int32_t Position;
		int32_t OpenFlag;
		int32_t Rights;

		FileClass(void) : Data(0), DataSize(0), Position(0), OpenFlag(0),
			Rights(0) {};

		int Is_Open(void) const { return(OpenFlag); };

		int Open(int rights = 1) {
			Rights = rights;
			Position = 0;
			OpenFlag = 1;
			return(1);
		};

		int32_t Read(void *buffer, int32_t size) {
			int32_t avail = DataSize - Position;
			if (avail < 0) avail = 0;
			if (size > avail) size = avail;
			if (size > 0 && Data) {
				memcpy(buffer, Data + Position, (size_t)size);
			}
			Position += size;
			return(size);
		};

		int32_t Seek(int32_t pos, int dir = SEEK_CUR) {
			if (dir == SEEK_SET) {
				Position = pos;
			} else if (dir == SEEK_END) {
				Position = DataSize + pos;
			} else {
				Position += pos;
			}
			if (Position < 0) Position = 0;
			return(Position);
		};

		int32_t Size(void) { return(DataSize); };

		int Close(void) {
			OpenFlag = 0;
			return(0);
		};
};

/* `RAWFILE.H:133-210`, de-virtualised to the calls `One_Time` makes. The
** shipped `Is_Available` probes the disk/mixfile; that is asset I/O, so the
** stub reports the file absent and the unit falls to `MixFileClass::Retrieve`,
** which is the shipped missing-file path. */
class RawFileClass : public FileClass
{
	public:
		char const * Filename;

		RawFileClass(char const * filename) : FileClass(), Filename(filename) {};
		RawFileClass(void) : FileClass(), Filename(0) {};

		int Is_Available(int forced = 0) {
			(void)forced;
			return(0);
		};
};

/* `MIXFILE.H:41-56`'s static `Retrieve`, flattened. The returned token is the
** FNV-1a hash of the filename, forced odd so it can never be null; it is not
** a real image and is never dereferenced. */
class MixFileClass
{
	public:
		static void const * Retrieve(char const * filename) {
			unsigned int hash = 2166136261U;
			while (*filename) {
				hash ^= (unsigned char)*filename;
				hash *= 16777619U;
				filename++;
			}
			return (void const *)(size_t)(hash | 1U);
		};
};

/* `FUNCTION.H`: the whole-file allocator the shipped `One_Time` uses on the
** file-available path; `adatastub.cpp` carries the body. */
void * Load_Alloc_Data(FileClass & file);

#endif
