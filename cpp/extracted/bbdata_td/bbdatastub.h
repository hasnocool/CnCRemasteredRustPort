// The closure `TIBERIANDAWN/BBDATA.CPP` needs from the object model.
//
// BBDATA.CPP includes `function.h`, the umbrella that pulls in the whole
// object model. Measured: 495 own live lines, class set
// `['BulletTypeClass', 'MixFileClass', 'ObjectTypeClass', 'RawFileClass']`.
// `BulletTypeClass` is the module; the other three are reached collaborators:
//
//   * `AbstractTypeClass` (`TYPE.H:232-270`) and `ObjectTypeClass`
//     (`TYPE.H:272-365`) are its base classes; their shipped bodies are in
//     `bbdata.h` and `OBJECT.CPP:113-139` / `ABSTRACT.CPP:99-104`.
//   * `RawFileClass` (`RAWFILE.H:133-210`) is de-virtualised to the two calls
//     `One_Time` makes: the filename constructor and `Is_Available`. The
//     shipped mixfile/shape lookup is asset I/O, so the stub reports the file
//     absent and the unit takes its shipped `MixFileClass::Retrieve` branch.
//   * `MixFileClass::Retrieve` (`MIXFILE.H:55`) returns a name-derived token
//     (FNV-1a, forced odd) instead of a real shape; identical on both sides.
//   * `_makepath`/`_MAX_FNAME`/`_MAX_EXT`: the MSVC CRT path helper.
//   * `Load_Alloc_Data` (`FUNCTION.H`): declared here; `bbdatastub.cpp` carries
//     the shipped `new char[size]; Read` body.
#ifndef BBDATASTUB_TD_H
#define BBDATASTUB_TD_H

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

/* `DEFINES.H:768-802`; `PETROGLYPH_EXAMPLE_MOD` is not defined in the
** shipped build, so `BULLET_NUKE_LOB` is absent and `BULLET_COUNT` is 19. */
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

	BULLET_COUNT,
	BULLET_FIRST=0
} BulletType;

/* `DEFINES.H:1778-1797`, verbatim. */
typedef enum WarheadType : char {
	WARHEAD_NONE=-1,
	WARHEAD_SA,
	WARHEAD_HE,
	WARHEAD_AP,
	WARHEAD_FIRE,
	WARHEAD_LASER,
	WARHEAD_PB,
	WARHEAD_FIST,
	WARHEAD_FOOT,
	WARHEAD_HOLLOW_POINT,
	WARHEAD_SPORE,
	WARHEAD_HEADBUTT,
	WARHEAD_FEEDME,

	WARHEAD_COUNT
} WarheadType;

/* `DEFINES.H:1849-1857`, verbatim. */
typedef enum ArmorType : unsigned char {
	ARMOR_NONE,
	ARMOR_WOOD,
	ARMOR_ALUMINUM,
	ARMOR_STEEL,
	ARMOR_CONCRETE,

	ARMOR_COUNT
} ArmorType;

/* `DEFINES.H:611-625`, verbatim. */
typedef enum MPHType : unsigned char {
	MPH_IMMOBILE=0,
	MPH_VERY_SLOW=5,
	MPH_KINDA_SLOW=6,
	MPH_SLOW=8,
	MPH_SLOW_ISH=10,
	MPH_MEDIUM_SLOW=12,
	MPH_MEDIUM=18,
	MPH_MEDIUM_FAST=30,
	MPH_MEDIUM_FASTER=35,
	MPH_FAST=40,
	MPH_ROCKET=60,
	MPH_VERY_FAST=100,
	MPH_LIGHT_SPEED=255
} MPHType;

/* `DEFINES.H:1414`: the animation enumerators the bullet table spells, with
** the shipped values. */
typedef enum AnimType : signed char {
	ANIM_NONE = -1,
	ANIM_FRAG1 = 2,
	ANIM_VEH_HIT1 = 4,
	ANIM_VEH_HIT2 = 5,
	ANIM_VEH_HIT3 = 6,
	ANIM_ART_EXP1 = 7,
	ANIM_NAPALM2 = 9,
	ANIM_NAPALM3 = 10,
	ANIM_PIFF = 12,
	ANIM_PIFFPIFF = 13,
	ANIM_ATOM_BLAST = 60
} AnimType;

#ifndef SEEK_SET
#define SEEK_SET 0
#define SEEK_CUR 1
#define SEEK_END 2
#endif

/* `WWFILE.H`, de-virtualised to the calls this unit makes: the bytes come
** from the harness mount. */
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
** file-available path; `bbdatastub.cpp` carries the body. */
void * Load_Alloc_Data(FileClass & file);

#endif
