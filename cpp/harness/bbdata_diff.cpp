// Differential harness for the Red Alert bullet-type table.
//
// `REDALERT/BBDATA.CPP` owns the constructor, the two heap operators,
// `Init_Heap`, `One_Time`, `As_Reference` and `Read_INI`. The C++ side is the
// shipped source over its shipped declaration plus the flattened closure in
// `bbdatastub.h`; the Rust side is `rust/cnc_bbdata`. Both are driven through
// the same cases and every field is compared, along with the heap
// index/Ptr mapping, the image token and the boolean return of `Read_INI`.
//
// Every value is also checked against a pinned literal read off
// `BBDATA.CPP:60-296`, `TYPE.H:1366-1528` and `DEFINES.H:1334-1360`, so a
// changed shipped default fails even if both sides change together.
//
// The flattened `MFCD::Retrieve` returns the FNV-1a hash of the `_makepath`
// name (forced odd), so `ImageData` is a name token, never a real image and
// never dereferenced.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "bbdata.h"

// The shipped global (`GLOBALS.CPP:84`), owned by the extraction TU.
extern TFixedIHeapClass BulletTypes;

// C ABI of the Rust translation.
extern "C" {
void *cnc_bbdata_create(char const *name);
void cnc_bbdata_destroy(void *bullet);
char const *cnc_bbdata_name(void const *bullet);
char const *cnc_bbdata_graphic_name(void const *bullet);
size_t cnc_bbdata_snapshot(void const *bullet, int64_t *out, size_t length);
int cnc_bbdata_read_ini(void *bullet, void *ini);
void *cnc_bbdata_as_reference(signed char bullet);
void cnc_bbdata_init_heap(void);
void cnc_bbdata_one_time(void);
int cnc_bbdata_heap_count(void);
int cnc_bbdata_heap_capacity(void);
void *cnc_bbdata_heap_ptr(int index);
int cnc_bbdata_heap_id(void const *bullet);
void cnc_bbdata_free_all(void);
size_t cnc_bbdata_size(void);
void *cnc_bbdata_ini_create(void);
void cnc_bbdata_ini_destroy(void *ini);
int cnc_bbdata_ini_put(void *ini, char const *section, char const *entry,
                       char const *value);
}

namespace {

int failures = 0;
int checks = 0;

void check_eq(long long c, long long r, char const *what)
{
	checks++;
	if (c != r) {
		std::printf("FAIL %s: C++ %lld vs Rust %lld\n", what, c, r);
		failures++;
	}
}

void check_true(bool ok, char const *what)
{
	checks++;
	if (!ok) {
		std::printf("FAIL %s\n", what);
		failures++;
	}
}

void check_pinned(long long got, long long want, char const *what)
{
	checks++;
	if (got != want) {
		std::printf("FAIL %s: got %lld, the shipped value is %lld\n",
			what, got, want);
		failures++;
	}
}

// `TYPE.H:50-260` then `TYPE.H:1366-1528`, the observable values in shipped
// declaration order. `ImageData` is carried as its integer token.
const int SNAPSHOT_LEN = 36;

void cpp_snapshot(BulletTypeClass const *bullet, int64_t out[SNAPSHOT_LEN])
{
	out[0] = bullet->RTTI;
	out[1] = bullet->ID;
	out[2] = bullet->FullName;
	out[3] = bullet->IsCrushable;
	out[4] = bullet->IsStealthy;
	out[5] = bullet->IsSelectable;
	out[6] = bullet->IsLegalTarget;
	out[7] = bullet->IsInsignificant;
	out[8] = bullet->IsImmune;
	out[9] = bullet->IsSentient;
	out[10] = bullet->IsFootprint;
	out[11] = bullet->Armor;
	out[12] = bullet->MaxStrength;
	out[13] = (int64_t)(uintptr_t)bullet->ImageData;
	out[14] = bullet->IsHigh;
	out[15] = bullet->IsShadow;
	out[16] = bullet->IsArcing;
	out[17] = bullet->IsDropping;
	out[18] = bullet->IsInvisible;
	out[19] = bullet->IsProximityArmed;
	out[20] = bullet->IsFlameEquipped;
	out[21] = bullet->IsFueled;
	out[22] = bullet->IsFaceless;
	out[23] = bullet->IsInaccurate;
	out[24] = bullet->IsTranslucent;
	out[25] = bullet->IsAntiAircraft;
	out[26] = bullet->IsAntiGround;
	out[27] = bullet->IsAntiSub;
	out[28] = bullet->IsDegenerate;
	out[29] = bullet->IsSubSurface;
	out[30] = bullet->IsParachuted;
	out[31] = bullet->IsGigundo;
	out[32] = bullet->Type;
	out[33] = bullet->ROT;
	out[34] = bullet->Arming;
	out[35] = bullet->Tumble;
}

bool rust_snapshot(void const *bullet, int64_t out[SNAPSHOT_LEN])
{
	return cnc_bbdata_snapshot(bullet, out, SNAPSHOT_LEN) == (size_t)SNAPSHOT_LEN;
}

void compare(int64_t const *cpp, int64_t const *rust, char const *what)
{
	for (int index = 0; index < SNAPSHOT_LEN; index++) {
		checks++;
		if (cpp[index] != rust[index]) {
			std::printf("FAIL %s[%d]: C++ %lld vs Rust %lld\n",
				what, index, (long long)cpp[index], (long long)rust[index]);
			failures++;
		}
	}
}

void reset_heaps()
{
	while (BulletTypes.Count() > 0) {
		BulletTypes.Free(BulletTypes.Ptr(0));
	}
	cnc_bbdata_free_all();
}

void build_heaps()
{
	reset_heaps();
	BulletTypeClass::Init_Heap();
	cnc_bbdata_init_heap();
}

BulletTypeClass *make_cpp(char const *name)
{
	return new BulletTypeClass(name);
}

void *make_rust(char const *name)
{
	void *bullet = cnc_bbdata_create(name);
	check_true(bullet != 0, "the Rust heap refused an allocation");
	return bullet;
}

struct IniPair {
	CCINIClass cpp;
	void *rust;
	IniPair() : rust(cnc_bbdata_ini_create()) {}
	~IniPair() { cnc_bbdata_ini_destroy(rust); }
	void put(char const *section, char const *entry, char const *value)
	{
		check_true(cpp.Put_String(section, entry, value), "C++ Put_String");
		check_true(cnc_bbdata_ini_put(rust, section, entry, value) != 0,
			"Rust ini_put");
	}
};

// `BulletTypeClass::BulletTypeClass` (`BBDATA.CPP:60-100`).
void case_fresh()
{
	reset_heaps();
	BulletTypeClass *cpp = make_cpp("Cannon");
	void *rust = make_rust("Cannon");
	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(cpp, c);
	check_true(rust_snapshot(rust, r), "the Rust snapshot failed");

	check_pinned(c[0], 8, "fresh RTTI_BULLETTYPE");
	check_pinned(c[1], 0, "fresh ID");
	check_pinned(c[2], 0, "fresh TXT_NONE");
	check_pinned(c[3], 0, "fresh IsCrushable");
	check_pinned(c[4], 1, "fresh IsStealthy");
	check_pinned(c[5], 0, "fresh IsSelectable");
	check_pinned(c[6], 0, "fresh IsLegalTarget");
	check_pinned(c[7], 1, "fresh IsInsignificant");
	check_pinned(c[8], 1, "fresh IsImmune");
	check_pinned(c[9], 1, "fresh IsSentient");
	check_pinned(c[10], 0, "fresh IsFootprint");
	check_pinned(c[11], 0, "fresh ARMOR_NONE");
	check_pinned(c[12], 0, "fresh MaxStrength");
	check_pinned(c[13], 0, "fresh ImageData");
	check_pinned(c[14], 0, "fresh IsHigh");
	check_pinned(c[15], 1, "fresh IsShadow");
	check_pinned(c[16], 0, "fresh IsArcing");
	check_pinned(c[17], 0, "fresh IsDropping");
	check_pinned(c[18], 0, "fresh IsInvisible");
	check_pinned(c[19], 0, "fresh IsProximityArmed");
	check_pinned(c[20], 0, "fresh IsFlameEquipped");
	check_pinned(c[21], 0, "fresh IsFueled");
	check_pinned(c[22], 1, "fresh IsFaceless");
	check_pinned(c[23], 0, "fresh IsInaccurate");
	check_pinned(c[24], 0, "fresh IsTranslucent");
	check_pinned(c[25], 0, "fresh IsAntiAircraft");
	check_pinned(c[26], 1, "fresh IsAntiGround");
	check_pinned(c[27], 0, "fresh IsAntiSub");
	check_pinned(c[28], 0, "fresh IsDegenerate");
	check_pinned(c[29], 0, "fresh IsSubSurface");
	check_pinned(c[30], 0, "fresh IsParachuted");
	check_pinned(c[31], 0, "fresh IsGigundo");
	check_pinned(c[32], 0, "fresh Type = BulletType(ID)");
	check_pinned(c[33], 0, "fresh ROT");
	check_pinned(c[34], 0, "fresh Arming");
	check_pinned(c[35], 0, "fresh Tumble");
	compare(c, r, "fresh");

	check_eq(std::strcmp(cpp->Name(), "Cannon"), 0, "C++ Name");
	check_eq(std::strcmp(cnc_bbdata_name(rust), "Cannon"), 0, "Rust Name");
	check_eq(std::strcmp(cpp->GraphicName, ""), 0, "C++ fresh GraphicName");
	check_eq(std::strcmp(cnc_bbdata_graphic_name(rust), ""), 0,
		"Rust fresh GraphicName");
	check_eq(cnc_bbdata_heap_count(), BulletTypes.Count(), "heap count");
	check_pinned(BulletTypes.Count(), 1, "C++ heap count");
	check_pinned(cnc_bbdata_heap_capacity(), BULLET_HEAP_CAPACITY,
		"heap capacity");

	delete cpp;
	cnc_bbdata_destroy(rust);
}

// `BulletTypeClass::Init_Heap` (`BBDATA.CPP:150-190`) and `As_Reference`
// (`BBDATA.CPP:245-252`).
void case_init_heap()
{
	static char const *const NAMES[18] = {
		"Invisible", "Cannon", "Ack", "Torpedo", "FROG", "HeatSeeker",
		"LaserGuided", "Lobbed", "Bomblet", "Ballistic", "Parachute",
		"Fireball", "LeapDog", "Catapult", "AAMissile", "GPSSatellite",
		"NukeUp", "NukeDown",
	};
	build_heaps();

	check_eq(BulletTypes.Count(), 18, "C++ Init_Heap count");
	check_eq(cnc_bbdata_heap_count(), 18, "Rust Init_Heap count");
	check_pinned(BULLET_COUNT, 18, "the eighteen BULLET_COUNT");

	for (int index = 0; index < 18; index++) {
		BulletTypeClass *cpp = BulletTypes.Ptr(index);
		void *rust = cnc_bbdata_heap_ptr(index);
		check_true(cpp != 0, "the C++ slot is not empty");
		check_true(rust != 0, "the Rust slot is not empty");
		check_eq(BulletTypes.ID(cpp), index, "C++ heap ID");
		check_eq(cnc_bbdata_heap_id(rust), index, "Rust heap ID");
		check_eq(std::strcmp(cpp->Name(), NAMES[index]), 0, "C++ Init name");
		check_eq(std::strcmp(cnc_bbdata_name(rust), NAMES[index]), 0,
			"Rust Init name");
		check_eq(std::strcmp(cpp->GraphicName, ""), 0, "C++ empty graphic name");

		int64_t c[SNAPSHOT_LEN];
		int64_t r[SNAPSHOT_LEN];
		cpp_snapshot(cpp, c);
		check_true(rust_snapshot(rust, r), "the Rust snapshot failed");
		check_pinned(c[1], index, "Init_Heap ID is the enumerator");
		check_pinned(c[32], index, "Init_Heap Type is the heap index");
		check_pinned(c[13], 0, "Init_Heap loads no image");
		compare(c, r, "Init_Heap slot");
	}

	BulletType type = BULLET_CANNON;
	check_true(&BulletTypeClass::As_Reference(type) == BulletTypes.Ptr(1),
		"C++ As_Reference(Cannon)");
	check_true(cnc_bbdata_as_reference(type) == cnc_bbdata_heap_ptr(1),
		"Rust As_Reference(Cannon)");
	type = BULLET_DOG;
	check_true(&BulletTypeClass::As_Reference(type) == BulletTypes.Ptr(12),
		"C++ As_Reference(Dog)");
	check_true(cnc_bbdata_as_reference(type) == cnc_bbdata_heap_ptr(12),
		"Rust As_Reference(Dog)");

	reset_heaps();
}

// `BBDATA.CPP:100-145`: `operator new`/`operator delete` over the heap.
void case_heap()
{
	reset_heaps();
	BulletTypeClass *c0 = make_cpp("Cannon");
	BulletTypeClass *c1 = make_cpp("Ack");
	BulletTypeClass *c2 = make_cpp("Torpedo");
	void *r0 = make_rust("Cannon");
	void *r1 = make_rust("Ack");
	void *r2 = make_rust("Torpedo");

	check_eq(BulletTypes.ID(c0), 0, "C++ first ID");
	check_eq(BulletTypes.ID(c1), 1, "C++ second ID");
	check_eq(cnc_bbdata_heap_id(r0), 0, "Rust first ID");
	check_eq(cnc_bbdata_heap_id(r1), 1, "Rust second ID");
	check_true(BulletTypes.Ptr(0) == c0, "C++ Ptr(0)");
	check_true(BulletTypes.Ptr(1) == c1, "C++ Ptr(1)");
	check_true(cnc_bbdata_heap_ptr(0) == r0, "Rust Ptr(0)");
	check_true(cnc_bbdata_heap_ptr(1) == r1, "Rust Ptr(1)");

	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(c2, c);
	check_true(rust_snapshot(r2, r), "the Rust snapshot failed");
	check_pinned(c[1], 2, "third ID");
	check_pinned(c[32], 2, "third Type");
	compare(c, r, "heap types");

	delete c1;
	cnc_bbdata_destroy(r1);
	check_eq(BulletTypes.Count(), 2, "C++ count after free");
	check_eq(cnc_bbdata_heap_count(), 2, "Rust count after free");
	check_true(BulletTypes.Ptr(1) == c2, "C++ tail shifted down");
	check_true(cnc_bbdata_heap_ptr(1) == r2, "Rust tail shifted down");

	BulletTypeClass *c3 = make_cpp("FROG");
	void *r3 = make_rust("FROG");
	check_eq(BulletTypes.ID(c3), 1, "C++ reused the lowest free slot");
	check_eq(cnc_bbdata_heap_id(r3), 1, "Rust reused the lowest free slot");
	check_true(BulletTypes.Ptr(2) == c3, "C++ appended the pointer");
	check_true(cnc_bbdata_heap_ptr(2) == r3, "Rust appended the pointer");

	delete c0;
	delete c2;
	delete c3;
	cnc_bbdata_destroy(r0);
	cnc_bbdata_destroy(r2);
	cnc_bbdata_destroy(r3);
	check_eq(BulletTypes.Count(), 0, "C++ heap drained");
	check_eq(cnc_bbdata_heap_count(), 0, "Rust heap drained");
}

// `BulletTypeClass::Read_INI` (`BBDATA.CPP:262-296`).
void case_read_ini_absent()
{
	reset_heaps();
	BulletTypeClass *cpp = make_cpp("Cannon");
	void *rust = make_rust("Cannon");
	IniPair ini;
	ini.put("OTHER", "Arm", "9");

	check_eq(cpp->Read_INI(ini.cpp), 0, "C++ absent section");
	check_eq(cnc_bbdata_read_ini(rust, ini.rust), 0, "Rust absent section");

	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(cpp, c);
	check_true(rust_snapshot(rust, r), "the Rust snapshot failed");
	check_pinned(c[34], 0, "absent section leaves Arming");
	check_pinned(c[33], 0, "absent section leaves ROT");
	compare(c, r, "absent section");

	delete cpp;
	cnc_bbdata_destroy(rust);
}

void case_read_ini_full()
{
	reset_heaps();
	BulletTypeClass *cpp = make_cpp("Cannon");
	void *rust = make_rust("Cannon");
	IniPair ini;
	ini.put("Cannon", "Arm", "7");
	ini.put("Cannon", "ROT", "9");
	ini.put("Cannon", "Frames", "5");
	ini.put("Cannon", "High", "yes");
	ini.put("Cannon", "Shadow", "no");
	ini.put("Cannon", "Arcing", "1");
	ini.put("Cannon", "Dropping", "0");
	ini.put("Cannon", "Inviso", "yes");
	ini.put("Cannon", "Proximity", "yes");
	ini.put("Cannon", "Animates", "yes");
	ini.put("Cannon", "Ranged", "yes");
	ini.put("Cannon", "Inaccuate", "yes");
	ini.put("Cannon", "AA", "yes");
	ini.put("Cannon", "AG", "no");
	ini.put("Cannon", "ASW", "yes");
	ini.put("Cannon", "Degenerates", "yes");
	ini.put("Cannon", "UnderWater", "yes");
	ini.put("Cannon", "Parachuted", "yes");
	ini.put("Cannon", "Rotates", "no");
	ini.put("Cannon", "Translucent", "yes");
	ini.put("Cannon", "Gigundo", "yes");
	ini.put("Cannon", "Image", "  CANNONX  ");

	check_eq(cpp->Read_INI(ini.cpp), 1, "C++ full read");
	check_eq(cnc_bbdata_read_ini(rust, ini.rust), 1, "Rust full read");

	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(cpp, c);
	check_true(rust_snapshot(rust, r), "the Rust snapshot failed");
	check_pinned(c[34], 7, "Arm");
	check_pinned(c[33], 9, "ROT");
	check_pinned(c[35], 5, "Frames");
	check_pinned(c[14], 1, "High");
	check_pinned(c[15], 0, "Shadow");
	check_pinned(c[16], 1, "Arcing");
	check_pinned(c[17], 0, "Dropping");
	check_pinned(c[18], 1, "Inviso");
	check_pinned(c[19], 1, "Proximity");
	check_pinned(c[20], 1, "Animates");
	check_pinned(c[21], 1, "Ranged");
	check_pinned(c[23], 1, "Inaccuate (the shipped spelling)");
	check_pinned(c[25], 1, "AA");
	check_pinned(c[26], 0, "AG");
	check_pinned(c[27], 1, "ASW");
	check_pinned(c[28], 1, "Degenerates");
	check_pinned(c[29], 1, "UnderWater");
	check_pinned(c[30], 1, "Parachuted");
	check_pinned(c[22], 1, "Rotates no -> IsFaceless true");
	check_pinned(c[24], 1, "Translucent");
	check_pinned(c[31], 1, "Gigundo");
	check_eq(std::strcmp(cpp->GraphicName, "CANNONX"), 0, "C++ Image trim");
	check_eq(std::strcmp(cnc_bbdata_graphic_name(rust), "CANNONX"), 0,
		"Rust Image trim");
	compare(c, r, "full read");

	delete cpp;
	cnc_bbdata_destroy(rust);
}

void case_read_ini_hex_defaults()
{
	reset_heaps();
	BulletTypeClass *cpp = make_cpp("Cannon");
	void *rust = make_rust("Cannon");
	IniPair ini;
	ini.put("Cannon", "ROT", "$A");
	ini.put("Cannon", "Frames", "10h");
	ini.put("Cannon", "Arm", "B");

	check_eq(cpp->Read_INI(ini.cpp), 1, "C++ hex read");
	check_eq(cnc_bbdata_read_ini(rust, ini.rust), 1, "Rust hex read");

	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(cpp, c);
	check_true(rust_snapshot(rust, r), "the Rust snapshot failed");
	check_pinned(c[33], 10, "$A is hexadecimal");
	check_pinned(c[35], 16, "10h is hexadecimal");
	check_pinned(c[34], 0, "B is atoi's decimal branch");
	check_pinned(c[14], 0, "omitted High stayed false");
	check_pinned(c[15], 1, "omitted Shadow stayed true");
	check_pinned(c[22], 1, "omitted Rotates kept IsFaceless");
	check_pinned(c[26], 1, "omitted AG stayed true");
	compare(c, r, "hex read");

	delete cpp;
	cnc_bbdata_destroy(rust);
}

void case_read_ini_replace()
{
	reset_heaps();
	BulletTypeClass *cpp = make_cpp("Cannon");
	void *rust = make_rust("Cannon");
	IniPair ini;
	ini.put("Cannon", "Arm", "4");
	ini.put("Cannon", "High", "yes");
	check_eq(cpp->Read_INI(ini.cpp), 1, "C++ first read");
	check_eq(cnc_bbdata_read_ini(rust, ini.rust), 1, "Rust first read");
	check_pinned(cpp->Arming, 4, "first Arm");

	ini.put("Cannon", "Arm", "7");
	ini.put("Cannon", "High", "no");
	check_eq(cpp->Read_INI(ini.cpp), 1, "C++ second read");
	check_eq(cnc_bbdata_read_ini(rust, ini.rust), 1, "Rust second read");

	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(cpp, c);
	check_true(rust_snapshot(rust, r), "the Rust snapshot failed");
	check_pinned(c[34], 7, "replaced Arm");
	check_pinned(c[14], 0, "replaced High");
	compare(c, r, "replaced keys");

	delete cpp;
	cnc_bbdata_destroy(rust);
}

// `BulletTypeClass::One_Time` (`BBDATA.CPP:200-240`).
void case_one_time()
{
	build_heaps();
	IniPair ini;

	ini.put("Cannon", "Image", "Cannon");
	ini.put("Ack", "Inviso", "yes");
	BulletTypeClass *cannon = &BulletTypeClass::As_Reference(BULLET_CANNON);
	void *rcannon = cnc_bbdata_as_reference(BULLET_CANNON);
	BulletTypeClass *ack = &BulletTypeClass::As_Reference(BULLET_ACK);
	void *rack = cnc_bbdata_as_reference(BULLET_ACK);
	check_eq(cannon->Read_INI(ini.cpp), 1, "C++ Cannon image");
	check_eq(cnc_bbdata_read_ini(rcannon, ini.rust), 1, "Rust Cannon image");
	check_eq(ack->Read_INI(ini.cpp), 1, "C++ Ack invisible");
	check_eq(cnc_bbdata_read_ini(rack, ini.rust), 1, "Rust Ack invisible");

	BulletTypeClass::One_Time();
	cnc_bbdata_one_time();

	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(cannon, c);
	check_true(rust_snapshot(rcannon, r), "the Rust snapshot failed");
	check_pinned(c[13], 97220223, "Cannon.SHP token");
	compare(c, r, "One_Time Cannon");

	cpp_snapshot(ack, c);
	check_true(rust_snapshot(rack, r), "the Rust snapshot failed");
	check_pinned(c[13], 0, "invisible Ack keeps its previous ImageData");
	compare(c, r, "One_Time Ack");

	BulletTypeClass *invisible = &BulletTypeClass::As_Reference(BULLET_INVISIBLE);
	void *rinvisible = cnc_bbdata_as_reference(BULLET_INVISIBLE);
	cpp_snapshot(invisible, c);
	check_true(rust_snapshot(rinvisible, r), "the Rust snapshot failed");
	check_pinned(c[13], 1235754863, ".SHP token for the empty GraphicName");
	compare(c, r, "One_Time Invisible");

	reset_heaps();
}

} // namespace

int main()
{
	// The C++ declaration is the shipped flattened layout on this host; the
	// translation expands every `unsigned:1` to a `u32`, so its size is the
	// translated one. Both are pinned on their own side, never compared.
	check_pinned((long long)sizeof(ObjectTypeClass), 320,
		"sizeof(ObjectTypeClass)");
	check_pinned((long long)sizeof(BulletTypeClass), 336,
		"sizeof(BulletTypeClass)");
	check_pinned(cnc_bbdata_size(), 440, "Rust size_of::<BulletTypeClass>()");
	check_pinned(BULLET_HEAP_CAPACITY, 18, "the flattened heap capacity");
	check_pinned(BULLET_HEAP_SLOT, 512, "the flattened heap slot");

	case_fresh();
	case_init_heap();
	case_heap();
	case_read_ini_absent();
	case_read_ini_full();
	case_read_ini_hex_defaults();
	case_read_ini_replace();
	case_one_time();

	if (failures) {
		std::printf("FAILURES: %d\n", failures);
		return 1;
	}
	std::printf("all ok: %d checks, 0 failures\n", checks);
	return 0;
}
