// Differential harness for the Red Alert weapon table.
//
// `REDALERT/WEAPON.CPP` owns the constructor, destructor, the two heap
// operators, `As_Pointer`, `Read_INI`, `Weapon_From_Name`, `Armor_From_Name`,
// `Allowed_Threats` and `Is_Wall_Destroyer`. The C++ side is the shipped
// source over its shipped header plus the flattened closure in
// `weaponstub.h`; the Rust side is `rust/cnc_weapon`. Both are driven through
// the same cases and every field is compared, along with the heap index/Ptr
// mapping, the two name lookups and the threat mask.
//
// Every value is also checked against a pinned literal read off
// `WEAPON.CPP:52-329` and `WEAPON.H:47-120`, so a changed shipped default
// fails even if both sides change together.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "weapon.h"

// The shipped global (`WEAPON.CPP:50`), owned by the extraction TU.
extern WeaponHeap Weapons;

// C ABI of the Rust translation.
extern "C" {
void *cnc_weapon_create(char const *name);
void cnc_weapon_destroy(void *weapon);
void cnc_weapon_destruct(void *weapon);
char const *cnc_weapon_name(void const *weapon);
size_t cnc_weapon_snapshot(void const *weapon, int64_t *out, size_t length);
int cnc_weapon_read_ini(void *weapon, void *ini);
void *cnc_weapon_as_pointer(signed char weapon);
int cnc_weapon_allowed_threats(void const *weapon);
int cnc_weapon_is_wall_destroyer(void const *weapon);
signed char cnc_weapon_from_name(char const *name);
unsigned char cnc_armor_from_name(char const *name);
int cnc_weapon_heap_count(void);
int cnc_weapon_heap_capacity(void);
void *cnc_weapon_heap_ptr(int index);
int cnc_weapon_heap_id(void const *weapon);
void cnc_weapon_free_all(void);
size_t cnc_weapon_size(void);
void cnc_weapon_warheads_reset(void);
void cnc_weapon_warhead_add(signed char warhead, char const *name, int wall);
void cnc_weapon_bullets_reset(void);
void cnc_weapon_bullet_add(signed char bullet, char const *name, int anti_air,
                           int anti_ground);
void cnc_weapon_set_speed(void *weapon, unsigned char speed);
void cnc_weapon_set_warhead(void *weapon, signed char warhead);
void cnc_weapon_set_bullet(void *weapon, signed char bullet);
void *cnc_weapon_ini_create(void);
void cnc_weapon_ini_destroy(void *ini);
int cnc_weapon_ini_put(void *ini, char const *section, char const *entry,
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

const int SNAPSHOT_LEN = 14;

// `WEAPON.H:47-120`'s observable values, in declaration order.
void cpp_snapshot(WeaponTypeClass const *weapon, int64_t out[SNAPSHOT_LEN])
{
	out[0] = weapon->ID;
	out[1] = weapon->IsTurboBoosted;
	out[2] = weapon->IsSupressed;
	out[3] = weapon->IsCamera;
	out[4] = weapon->IsElectric;
	out[5] = weapon->Burst;
	out[6] = weapon->Bullet ? weapon->Bullet->ID : -1;
	out[7] = weapon->Attack;
	out[8] = weapon->MaxSpeed;
	out[9] = weapon->WarheadPtr ? weapon->WarheadPtr->ID : -1;
	out[10] = weapon->ROF;
	out[11] = weapon->Range;
	out[12] = weapon->Sound;
	out[13] = weapon->Anim;
}

bool rust_snapshot(void const *weapon, int64_t out[SNAPSHOT_LEN])
{
	return cnc_weapon_snapshot(weapon, out, SNAPSHOT_LEN) == (size_t)SNAPSHOT_LEN;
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

void reset_all()
{
	Weapons = WeaponHeap();
	WarheadTable() = WarheadHeap();
	BulletTable() = BulletHeap();
	cnc_weapon_free_all();
	cnc_weapon_warheads_reset();
	cnc_weapon_bullets_reset();
}

// The eight warheads and eighteen bullets, in the shipped `WEAPON.CPP`
// `Get_WarheadType`/`Get_BulletType` scan order.
char const *const WARHEAD_NAMES[WARHEAD_COUNT] = {
	"SA", "HE", "AP", "FIRE", "HP", "TESLA", "DOG", "NUKE"
};
char const *const BULLET_NAMES[BULLET_COUNT] = {
	"INVISIBLE", "CANNON", "ACK", "TORPEDO", "FROG", "HEAT", "LASER",
	"LOBBED", "BOMBLET", "BALLISTIC", "PARACHUTE", "FIREBALL", "DOG",
	"CATAPULT", "AAMISSILE", "GPS", "NUKEUP", "NUKEDOWN"
};

void seed_all_tables()
{
	for (int index = 0; index < WARHEAD_COUNT; index++) {
		WarheadTypeClass *ptr = WarheadTable().Alloc();
		ptr->ID = index;
		ptr->IniName = WARHEAD_NAMES[index];
		ptr->IsWallDestroyer = false;
		cnc_weapon_warhead_add((signed char)index,
			WARHEAD_NAMES[index], 0);
	}
	for (int index = 0; index < BULLET_COUNT; index++) {
		BulletTypeClass *ptr = BulletTable().Alloc();
		ptr->ID = index;
		ptr->IniName = BULLET_NAMES[index];
		ptr->IsAntiAircraft = false;
		ptr->IsAntiGround = false;
		cnc_weapon_bullet_add((signed char)index,
			BULLET_NAMES[index], 0, 0);
	}
}

WeaponTypeClass *make_cpp(char const *name)
{
	return new WeaponTypeClass(name);
}

void *make_rust(char const *name)
{
	void *weapon = cnc_weapon_create(name);
	check_true(weapon != 0, "the Rust heap refused an allocation");
	return weapon;
}

// `WeaponTypeClass::WeaponTypeClass` (`WEAPON.CPP:52-85`).
void case_fresh()
{
	reset_all();
	WeaponTypeClass *cpp = make_cpp("COLT45");
	void *rust = make_rust("COLT45");
	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(cpp, c);
	check_true(rust_snapshot(rust, r), "the Rust snapshot failed");

	check_pinned(c[0], 0, "fresh ID");
	check_pinned(c[1], 0, "fresh IsTurboBoosted (heap memset)");
	check_pinned(c[2], 0, "fresh IsSupressed");
	check_pinned(c[3], 0, "fresh IsCamera");
	check_pinned(c[4], 0, "fresh IsElectric");
	check_pinned(c[5], 1, "fresh Burst");
	check_pinned(c[6], -1, "fresh Bullet");
	check_pinned(c[7], 0, "fresh Attack");
	check_pinned(c[8], MPH_IMMOBILE, "fresh MaxSpeed");
	check_pinned(c[9], -1, "fresh WarheadPtr");
	check_pinned(c[10], 0, "fresh ROF");
	check_pinned(c[11], 0, "fresh Range");
	check_pinned(c[12], VOC_NONE, "fresh Sound");
	check_pinned(c[13], ANIM_NONE, "fresh Anim");
	compare(c, r, "fresh");

	check_eq(std::strcmp(cpp->Name(), "COLT45"), 0, "C++ Name");
	check_eq(std::strcmp(cnc_weapon_name(rust), "COLT45"), 0, "Rust Name");

	check_eq(cnc_weapon_heap_count(), Weapons.Count(), "heap count");
	check_pinned(Weapons.Count(), 1, "C++ heap count");
	check_pinned(cnc_weapon_heap_capacity(), WEAPON_HEAP_CAPACITY,
		"heap capacity");

	delete cpp;
	cnc_weapon_destroy(rust);
}

// `~WeaponTypeClass` (`WEAPON.CPP:105-111`).
void case_destructor()
{
	reset_all();
	seed_all_tables();
	WeaponTypeClass *cpp = make_cpp("COLT45");
	void *rust = make_rust("COLT45");
	cpp->Bullet = BulletTable().Ptr(BULLET_CANNON);
	cpp->WarheadPtr = WarheadTable().Ptr(WARHEAD_SA);
	cnc_weapon_set_bullet(rust, BULLET_CANNON);
	cnc_weapon_set_warhead(rust, WARHEAD_SA);

	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(cpp, c);
	check_true(rust_snapshot(rust, r), "the Rust snapshot failed");
	compare(c, r, "attached");

	cpp->~WeaponTypeClass();
	cnc_weapon_destruct(rust);
	check_true(rust_snapshot(rust, r), "the Rust snapshot failed");
	check_eq(r[6], -1, "Rust Bullet cleared");
	check_eq(r[9], -1, "Rust WarheadPtr cleared");
	check_true(r[0] == 0 && r[5] == 1, "Rust keeps the non-pointer fields");

	// Reading a member after the explicit destructor is undefined; read the
	// object representation instead. The three writes must be null.
	unsigned char raw[sizeof(WeaponTypeClass)];
	std::memcpy(raw, cpp, sizeof(raw));
	char const *inip = 0;
	BulletTypeClass const *bulletp = 0;
	WarheadTypeClass const *warheadp = 0;
	std::memcpy(&inip, raw + offsetof(WeaponTypeClass, IniName), sizeof(inip));
	std::memcpy(&bulletp, raw + offsetof(WeaponTypeClass, Bullet), sizeof(bulletp));
	std::memcpy(&warheadp, raw + offsetof(WeaponTypeClass, WarheadPtr), sizeof(warheadp));
	check_true(inip == 0, "C++ IniName cleared");
	check_true(bulletp == 0, "C++ Bullet cleared");
	check_true(warheadp == 0, "C++ WarheadPtr cleared");

	cnc_weapon_destroy(rust);
	// The destructor already ran; `delete` runs it again and frees.
	delete cpp;
}

// `WeaponHeap::ID`/`Alloc`/`Ptr` and `As_Pointer` (`WEAPON.CPP:116-160`).
void case_heap()
{
	reset_all();
	WeaponTypeClass *c0 = make_cpp("COLT45");
	WeaponTypeClass *c1 = make_cpp("ACK");
	WeaponTypeClass *c2 = make_cpp("VULCAN");
	void *r0 = make_rust("COLT45");
	void *r1 = make_rust("ACK");
	void *r2 = make_rust("VULCAN");

	check_eq(Weapons.ID(c0), 0, "C++ first ID");
	check_eq(Weapons.ID(c1), 1, "C++ second ID");
	check_eq(Weapons.ID(c2), 2, "C++ third ID");
	check_eq(cnc_weapon_heap_id(r0), 0, "Rust first ID");
	check_eq(cnc_weapon_heap_id(r1), 1, "Rust second ID");
	check_eq(cnc_weapon_heap_id(r2), 2, "Rust third ID");

	check_true(Weapons.Ptr(0) == c0, "C++ Ptr(0)");
	check_true(cnc_weapon_heap_ptr(0) == r0, "Rust Ptr(0)");
	check_true(Weapons.Ptr(1) == c1, "C++ Ptr(1)");
	check_true(cnc_weapon_heap_ptr(1) == r1, "Rust Ptr(1)");

	check_true(WeaponTypeClass::As_Pointer(WEAPON_COLT45) == c0,
		"C++ As_Pointer(COLT45)");
	check_true(WeaponTypeClass::As_Pointer(WEAPON_ACK_ACK) == c1,
		"C++ As_Pointer(ACK_ACK)");
	check_true(cnc_weapon_as_pointer(WEAPON_COLT45) == r0,
		"Rust As_Pointer(COLT45)");
	check_true(cnc_weapon_as_pointer(WEAPON_ACK_ACK) == r1,
		"Rust As_Pointer(ACK_ACK)");
	check_true(WeaponTypeClass::As_Pointer(WEAPON_NONE) == 0,
		"C++ As_Pointer(NONE)");
	check_true(cnc_weapon_as_pointer(WEAPON_NONE) == 0,
		"Rust As_Pointer(NONE)");

	delete c1;
	cnc_weapon_destroy(r1);
	check_eq(Weapons.Count(), 2, "C++ count after free");
	check_eq(cnc_weapon_heap_count(), 2, "Rust count after free");
	check_true(Weapons.Ptr(1) == c2, "C++ tail shifted down");
	check_true(cnc_weapon_heap_ptr(1) == r2, "Rust tail shifted down");

	WeaponTypeClass *c3 = make_cpp("MAVERICK");
	void *r3 = make_rust("MAVERICK");
	check_eq(Weapons.ID(c3), 1, "C++ reused lowest free index");
	check_eq(cnc_weapon_heap_id(r3), 1, "Rust reused lowest free index");
	check_true(Weapons.Ptr(2) == c3, "C++ appended pointer");
	check_true(cnc_weapon_heap_ptr(2) == r3, "Rust appended pointer");

	delete c0;
	delete c2;
	delete c3;
	cnc_weapon_destroy(r0);
	cnc_weapon_destroy(r2);
	cnc_weapon_destroy(r3);
	check_eq(Weapons.Count(), 0, "C++ heap drained");
	check_eq(cnc_weapon_heap_count(), 0, "Rust heap drained");
}

struct IniPair {
	CCINIClass cpp;
	void *rust;
	IniPair() : rust(cnc_weapon_ini_create()) {}
	~IniPair() { cnc_weapon_ini_destroy(rust); }
	void put(char const *section, char const *entry, char const *value)
	{
		check_true(cpp.Put_String(section, entry, value), "C++ Put_String");
		check_true(cnc_weapon_ini_put(rust, section, entry, value) != 0,
			"Rust ini_put");
	}
};

// `WeaponTypeClass::Read_INI` (`WEAPON.CPP:190-236`).
void case_read_ini_absent()
{
	reset_all();
	WeaponTypeClass *cpp = make_cpp("COLT45");
	void *rust = make_rust("COLT45");
	IniPair ini;
	ini.put("OTHER", "Burst", "9");

	check_eq(cpp->Read_INI(ini.cpp), 0, "C++ absent section");
	check_eq(cnc_weapon_read_ini(rust, ini.rust), 0, "Rust absent section");

	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(cpp, c);
	check_true(rust_snapshot(rust, r), "the Rust snapshot failed");
	check_pinned(c[5], 1, "absent section leaves Burst");
	check_pinned(c[7], 0, "absent section leaves Attack");
	compare(c, r, "absent section");

	delete cpp;
	cnc_weapon_destroy(rust);
}

void case_read_ini_full()
{
	reset_all();
	seed_all_tables();
	WeaponTypeClass *cpp = make_cpp("COLT45");
	void *rust = make_rust("COLT45");
	IniPair ini;
	ini.put("COLT45", "Supress", "yes");
	ini.put("COLT45", "Burst", "3");
	ini.put("COLT45", "Damage", "7");
	ini.put("COLT45", "Speed", "50");
	ini.put("COLT45", "ROF", "9");
	ini.put("COLT45", "Range", "1.5");
	ini.put("COLT45", "Report", "ACKNO");
	ini.put("COLT45", "Anim", "FBALL1");
	ini.put("COLT45", "Camera", "yes");
	ini.put("COLT45", "Charges", "1");
	ini.put("COLT45", "TurboBoost", "yes");
	ini.put("COLT45", "Warhead", "HE");
	ini.put("COLT45", "Projectile", "CANNON");

	check_eq(cpp->Read_INI(ini.cpp), 1, "C++ full read");
	check_eq(cnc_weapon_read_ini(rust, ini.rust), 1, "Rust full read");

	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(cpp, c);
	check_true(rust_snapshot(rust, r), "the Rust snapshot failed");
	check_pinned(c[1], 1, "TurboBoost");
	check_pinned(c[2], 1, "Supress");
	check_pinned(c[3], 1, "Camera");
	check_pinned(c[4], 1, "Charges");
	check_pinned(c[5], 3, "Burst");
	check_pinned(c[6], BULLET_CANNON, "Projectile");
	check_pinned(c[7], 7, "Damage");
	check_pinned(c[8], 128, "Speed 50 -> 128");
	check_pinned(c[9], WARHEAD_HE, "Warhead");
	check_pinned(c[10], 9, "ROF");
	check_pinned(c[11], 384, "Range 1.5 -> 384");
	check_pinned(c[12], VOC_ACKNOWL, "Report ACKNO");
	check_pinned(c[13], ANIM_NONE, "Anim is compiled out without VIC");
	compare(c, r, "full read");

	delete cpp;
	cnc_weapon_destroy(rust);
}

void case_typed_defaults()
{
	reset_all();
	WeaponTypeClass *cpp = make_cpp("COLT45");
	void *rust = make_rust("COLT45");
	cpp->MaxSpeed = MPH_MEDIUM;
	cnc_weapon_set_speed(rust, MPH_MEDIUM);
	IniPair ini;
	ini.put("COLT45", "Supress", "no");

	check_eq(cpp->Read_INI(ini.cpp), 1, "C++ default typed read");
	check_eq(cnc_weapon_read_ini(rust, ini.rust), 1, "Rust default typed read");

	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(cpp, c);
	check_true(rust_snapshot(rust, r), "the Rust snapshot failed");
	// `Get_MPHType`'s absent key: ((18 * 100) / 256) = 7, scaled to 17.
	check_pinned(c[8], 17, "MPH_MEDIUM's shipped round trip");
	check_pinned(c[11], 0, "Range default");
	check_pinned(c[12], VOC_NONE, "Sound default");
	check_pinned(c[13], ANIM_NONE, "Anim default");
	compare(c, r, "typed defaults");

	delete cpp;
	cnc_weapon_destroy(rust);
}

void case_allowed_threats()
{
	reset_all();
	// The four flags the shipped `Allowed_Threats` branches on.
	WeaponTypeClass *cpp = make_cpp("COLT45");
	void *rust = make_rust("COLT45");

	BulletTable() = BulletHeap();
	cnc_weapon_bullets_reset();
	bool flags[4][2] = {{true, false}, {false, true}, {true, true},
		{false, false}};
	for (int index = 0; index < 4; index++) {
		BulletTypeClass *ptr = BulletTable().Alloc();
		ptr->ID = index;
		ptr->IniName = "B";
		ptr->IsAntiAircraft = flags[index][0];
		ptr->IsAntiGround = flags[index][1];
		cnc_weapon_bullet_add((signed char)index, "B",
			flags[index][0] ? 1 : 0, flags[index][1] ? 1 : 0);
	}

	for (int index = 0; index < 4; index++) {
		cpp->Bullet = BulletTable().Ptr(index);
		cnc_weapon_set_bullet(rust, (signed char)index);
		long long c = cpp->Allowed_Threats();
		long long r = cnc_weapon_allowed_threats(rust);
		check_eq(c, r, "Allowed_Threats mask");
	}
	cpp->Bullet = BulletTable().Ptr(0);
	cnc_weapon_set_bullet(rust, 0);
	check_pinned(cpp->Allowed_Threats(), THREAT_AIR, "air-only mask");
	cpp->Bullet = BulletTable().Ptr(1);
	cnc_weapon_set_bullet(rust, 1);
	check_pinned(cpp->Allowed_Threats(),
		THREAT_INFANTRY|THREAT_VEHICLES|THREAT_BOATS|THREAT_BUILDINGS,
		"ground mask");
	cpp->Bullet = BulletTable().Ptr(2);
	cnc_weapon_set_bullet(rust, 2);
	check_pinned(cpp->Allowed_Threats(), 188, "both mask");

	delete cpp;
	cnc_weapon_destroy(rust);
}

void case_wall_destroyer()
{
	reset_all();
	WarheadTable() = WarheadHeap();
	cnc_weapon_warheads_reset();
	WarheadTypeClass *wall = WarheadTable().Alloc();
	wall->ID = WARHEAD_SA;
	wall->IniName = "SA";
	wall->IsWallDestroyer = true;
	WarheadTypeClass *soft = WarheadTable().Alloc();
	soft->ID = WARHEAD_HE;
	soft->IniName = "HE";
	soft->IsWallDestroyer = false;
	cnc_weapon_warhead_add(WARHEAD_SA, "SA", 1);
	cnc_weapon_warhead_add(WARHEAD_HE, "HE", 0);

	WeaponTypeClass *cpp = make_cpp("COLT45");
	void *rust = make_rust("COLT45");
	cpp->WarheadPtr = wall;
	cnc_weapon_set_warhead(rust, WARHEAD_SA);
	check_eq(cpp->Is_Wall_Destroyer(), cnc_weapon_is_wall_destroyer(rust),
		"wall destroyer true");
	cpp->WarheadPtr = soft;
	cnc_weapon_set_warhead(rust, WARHEAD_HE);
	check_eq(cpp->Is_Wall_Destroyer(), cnc_weapon_is_wall_destroyer(rust),
		"wall destroyer false");
	cpp->WarheadPtr = 0;
	cnc_weapon_set_warhead(rust, WARHEAD_NONE);
	check_eq(cpp->Is_Wall_Destroyer(), cnc_weapon_is_wall_destroyer(rust),
		"wall destroyer null");

	delete cpp;
	cnc_weapon_destroy(rust);
}

void case_names()
{
	reset_all();
	WeaponTypeClass *first = make_cpp("COLT45");
	WeaponTypeClass *second = make_cpp("RIFLE");
	void *rfirst = make_rust("COLT45");
	void *rsecond = make_rust("RIFLE");

	check_eq(Weapon_From_Name("colt45"), cnc_weapon_from_name("colt45"),
		"case-insensitive first name");
	check_pinned(Weapon_From_Name("colt45"), WEAPON_COLT45, "COLT45 id");
	check_eq(Weapon_From_Name("rifle"), cnc_weapon_from_name("rifle"),
		"second name maps back through the heap ID");
	check_pinned(Weapon_From_Name("rifle"), WEAPON_ACK_ACK,
		"second heap entry's ID");
	check_eq(Weapon_From_Name("UNKNOWN"), cnc_weapon_from_name("UNKNOWN"),
		"unknown name");
	check_pinned(Weapon_From_Name("UNKNOWN"), WEAPON_NONE, "unknown -> NONE");
	check_eq(Weapon_From_Name(0), cnc_weapon_from_name(0), "null name");
	check_pinned(Weapon_From_Name(0), WEAPON_NONE, "null -> NONE");

	for (int index = 0; index < ARMOR_COUNT; index++) {
		check_eq(Armor_From_Name(ArmorName[index]),
			cnc_armor_from_name(ArmorName[index]), "armor name");
		check_pinned(Armor_From_Name(ArmorName[index]), index,
			"shipped armor name maps to its enum");
	}
	check_eq(Armor_From_Name("UNKNOWN"), cnc_armor_from_name("UNKNOWN"),
		"unknown armor");
	check_pinned(Armor_From_Name("UNKNOWN"), ARMOR_NONE,
		"unknown armor -> ARMOR_NONE");

	delete first;
	delete second;
	cnc_weapon_destroy(rfirst);
	cnc_weapon_destroy(rsecond);
}

void case_replace()
{
	reset_all();
	WeaponTypeClass *cpp = make_cpp("COLT45");
	void *rust = make_rust("COLT45");
	IniPair ini;
	ini.put("COLT45", "Burst", "5");
	check_eq(cpp->Read_INI(ini.cpp), 1, "C++ first read");
	check_eq(cnc_weapon_read_ini(rust, ini.rust), 1, "Rust first read");
	check_eq(cpp->Burst, 5, "C++ first Burst");

	ini.put("COLT45", "Burst", "7");
	ini.put("COLT45", "Damage", "9");
	check_eq(cpp->Read_INI(ini.cpp), 1, "C++ second read");
	check_eq(cnc_weapon_read_ini(rust, ini.rust), 1, "Rust second read");

	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(cpp, c);
	check_true(rust_snapshot(rust, r), "the Rust snapshot failed");
	check_pinned(c[5], 7, "replaced Burst");
	check_pinned(c[7], 9, "new Damage");
	compare(c, r, "replaced keys");

	delete cpp;
	cnc_weapon_destroy(rust);
}

} // namespace

int main()
{
	check_pinned((long long)sizeof(WeaponTypeClass), 64,
		"sizeof(WeaponTypeClass)");
	check_pinned(cnc_weapon_size(), 64, "Rust size_of::<WeaponTypeClass>()");
	check_pinned(WEAPON_HEAP_CAPACITY, 64, "the flattened heap capacity");
	check_pinned(WEAPON_HEAP_SLOT, 128, "the flattened heap slot");

	case_fresh();
	case_destructor();
	case_heap();
	case_read_ini_absent();
	case_read_ini_full();
	case_typed_defaults();
	case_allowed_threats();
	case_wall_destroyer();
	case_names();
	case_replace();

	if (failures) {
		std::printf("FAILURES: %d\n", failures);
		return 1;
	}
	std::printf("all ok: %d checks, 0 failures\n", checks);
	return 0;
}
