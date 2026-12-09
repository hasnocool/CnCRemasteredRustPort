// Differential harness for the Red Alert warhead table.
//
// `REDALERT/WARHEAD.CPP` owns the constructor, the two heap operators,
// `As_Pointer` and `Read_INI`. The C++ side is the shipped source over its
// shipped header plus the flattened closure in `warheadstub.h`; the Rust side
// is `rust/cnc_warhead`. Both are driven through the same cases and every
// field is compared, along with the heap index/Ptr mapping and the boolean
// return of `Read_INI`.
//
// Every value is also checked against a pinned literal read off
// `WARHEAD.CPP:56-186` and `WARHEAD.H:40-117`, so a changed shipped default
// fails even if both sides change together.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "warhead.h"

// The shipped global (`WARHEAD.CPP:47`), owned by the extraction TU.
extern TFixedIHeapClass Warheads;

// C ABI of the Rust translation.
extern "C" {
void *cnc_warhead_create(char const *name);
void cnc_warhead_destroy(void *warhead);
char const *cnc_warhead_name(void const *warhead);
size_t cnc_warhead_snapshot(void const *warhead, int64_t *out, size_t length);
int cnc_warhead_read_ini(void *warhead, void *ini);
void *cnc_warhead_as_pointer(signed char warhead);
int cnc_warhead_heap_count(void);
int cnc_warhead_heap_capacity(void);
void *cnc_warhead_heap_ptr(int index);
int cnc_warhead_heap_id(void const *warhead);
void cnc_warhead_free_all(void);
size_t cnc_warhead_size(void);
void *cnc_warhead_ini_create(void);
void cnc_warhead_ini_destroy(void *ini);
int cnc_warhead_ini_put(void *ini, char const *section, char const *entry,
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

// `WARHEAD.H:57-116`'s observable values, in declaration order: ID,
// SpreadFactor, the four flags, five raw `fixed` words, ExplosionSet,
// InfantryDeath. The two `fixed` spellings below are `FIXED.CPP:85-148`.
const int SNAPSHOT_LEN = 13;
const long long ONE = 1 << 16;

void cpp_snapshot(WarheadTypeClass const *warhead, int64_t out[SNAPSHOT_LEN])
{
	out[0] = warhead->ID;
	out[1] = warhead->SpreadFactor;
	out[2] = warhead->IsWallDestroyer;
	out[3] = warhead->IsWoodDestroyer;
	out[4] = warhead->IsTiberiumDestroyer;
	out[5] = warhead->IsOrganic;
	for (int index = 0; index < ARMOR_COUNT; index++) {
		out[6 + index] = warhead->Modifier[index].Raw_Bits();
	}
	out[11] = warhead->ExplosionSet;
	out[12] = warhead->InfantryDeath;
}

bool rust_snapshot(void const *warhead, int64_t out[SNAPSHOT_LEN])
{
	return cnc_warhead_snapshot(warhead, out, SNAPSHOT_LEN) == (size_t)SNAPSHOT_LEN;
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
	while (Warheads.Count() > 0) {
		Warheads.Free(Warheads.Ptr(0));
	}
	cnc_warhead_free_all();
}

WarheadTypeClass *make_cpp(char const *name)
{
	return new WarheadTypeClass(name);
}

void *make_rust(char const *name)
{
	void *warhead = cnc_warhead_create(name);
	check_true(warhead != 0, "the Rust heap refused an allocation");
	return warhead;
}

// `WarheadTypeClass::WarheadTypeClass` (`WARHEAD.CPP:56-80`).
void case_fresh()
{
	reset_heaps();
	WarheadTypeClass *cpp = make_cpp("SA");
	void *rust = make_rust("SA");
	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(cpp, c);
	check_true(rust_snapshot(rust, r), "the Rust snapshot failed");

	check_pinned(c[0], 0, "fresh ID");
	check_pinned(c[1], 1, "fresh SpreadFactor");
	check_pinned(c[2], 0, "fresh IsWallDestroyer");
	check_pinned(c[3], 0, "fresh IsWoodDestroyer");
	check_pinned(c[4], 0, "fresh IsTiberiumDestroyer");
	check_pinned(c[5], 0, "fresh IsOrganic");
	for (int index = 0; index < ARMOR_COUNT; index++) {
		check_pinned(c[6 + index], ONE, "fresh Modifier");
	}
	check_pinned(c[11], 0, "fresh ExplosionSet");
	check_pinned(c[12], 0, "fresh InfantryDeath");
	compare(c, r, "fresh");

	check_eq(std::strcmp(cpp->Name(), "SA"), 0, "C++ Name");
	check_eq(std::strcmp(cnc_warhead_name(rust), "SA"), 0, "Rust Name");

	check_eq(cnc_warhead_heap_count(), Warheads.Count(), "heap count");
	check_pinned(Warheads.Count(), 1, "C++ heap count");
	check_pinned(cnc_warhead_heap_capacity(), WARHEAD_HEAP_CAPACITY,
		"heap capacity");

	delete cpp;
	cnc_warhead_destroy(rust);
}

// `TFixedIHeapClass::ID`/`Alloc`/`Ptr` and `As_Pointer` (`WARHEAD.CPP:82-145`).
void case_heap()
{
	reset_heaps();
	WarheadTypeClass *c0 = make_cpp("SA");
	WarheadTypeClass *c1 = make_cpp("HE");
	WarheadTypeClass *c2 = make_cpp("AP");
	void *r0 = make_rust("SA");
	void *r1 = make_rust("HE");
	void *r2 = make_rust("AP");

	check_eq(Warheads.ID(c0), 0, "C++ first ID");
	check_eq(Warheads.ID(c1), 1, "C++ second ID");
	check_eq(Warheads.ID(c2), 2, "C++ third ID");
	check_eq(cnc_warhead_heap_id(r0), 0, "Rust first ID");
	check_eq(cnc_warhead_heap_id(r1), 1, "Rust second ID");
	check_eq(cnc_warhead_heap_id(r2), 2, "Rust third ID");

	check_true(Warheads.Ptr(0) == c0, "C++ Ptr(0)");
	check_true(Warheads.Ptr(1) == c1, "C++ Ptr(1)");
	check_true(cnc_warhead_heap_ptr(0) == r0, "Rust Ptr(0)");
	check_true(cnc_warhead_heap_ptr(1) == r1, "Rust Ptr(1)");

	check_true(WarheadTypeClass::As_Pointer(WARHEAD_SA) == c0,
		"C++ As_Pointer(SA)");
	check_true(WarheadTypeClass::As_Pointer(WARHEAD_HE) == c1,
		"C++ As_Pointer(HE)");
	check_true(cnc_warhead_as_pointer(WARHEAD_SA) == r0,
		"Rust As_Pointer(SA)");
	check_true(cnc_warhead_as_pointer(WARHEAD_HE) == r1,
		"Rust As_Pointer(HE)");
	check_true(WarheadTypeClass::As_Pointer(WARHEAD_NONE) == 0,
		"C++ As_Pointer(NONE)");
	check_true(cnc_warhead_as_pointer(WARHEAD_NONE) == 0,
		"Rust As_Pointer(NONE)");

	delete c1;
	cnc_warhead_destroy(r1);
	check_eq(Warheads.Count(), 2, "C++ count after free");
	check_eq(cnc_warhead_heap_count(), 2, "Rust count after free");
	check_true(Warheads.Ptr(1) == c2, "C++ tail shifted down");
	check_true(cnc_warhead_heap_ptr(1) == r2, "Rust tail shifted down");

	WarheadTypeClass *c3 = make_cpp("FIRE");
	void *r3 = make_rust("FIRE");
	check_eq(Warheads.ID(c3), 1, "C++ reused lowest free index");
	check_eq(cnc_warhead_heap_id(r3), 1, "Rust reused lowest free index");
	check_true(Warheads.Ptr(2) == c3, "C++ appended pointer");
	check_true(cnc_warhead_heap_ptr(2) == r3, "Rust appended pointer");

	delete c0;
	delete c2;
	delete c3;
	cnc_warhead_destroy(r0);
	cnc_warhead_destroy(r2);
	cnc_warhead_destroy(r3);
	check_eq(Warheads.Count(), 0, "C++ heap drained");
	check_eq(cnc_warhead_heap_count(), 0, "Rust heap drained");
}

struct IniPair {
	CCINIClass cpp;
	void *rust;
	IniPair() : rust(cnc_warhead_ini_create()) {}
	~IniPair() { cnc_warhead_ini_destroy(rust); }
	void put(char const *section, char const *entry, char const *value)
	{
		check_true(cpp.Put_String(section, entry, value), "C++ Put_String");
		check_true(cnc_warhead_ini_put(rust, section, entry, value) != 0,
			"Rust ini_put");
	}
};

// `WarheadTypeClass::Read_INI` (`WARHEAD.CPP:165-186`).
void case_read_ini_absent()
{
	reset_heaps();
	WarheadTypeClass *cpp = make_cpp("SA");
	void *rust = make_rust("SA");
	IniPair ini;
	ini.put("OTHER", "Spread", "9");

	check_eq(cpp->Read_INI(ini.cpp), 0, "C++ absent section");
	check_eq(cnc_warhead_read_ini(rust, ini.rust), 0, "Rust absent section");

	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(cpp, c);
	check_true(rust_snapshot(rust, r), "the Rust snapshot failed");
	check_pinned(c[1], 1, "absent section leaves SpreadFactor");
	check_pinned(c[6], ONE, "absent section leaves Modifier");
	compare(c, r, "absent section");

	delete cpp;
	cnc_warhead_destroy(rust);
}

void case_read_ini_full()
{
	reset_heaps();
	WarheadTypeClass *cpp = make_cpp("SA");
	void *rust = make_rust("SA");
	IniPair ini;
	ini.put("SA", "Spread", "9");
	ini.put("SA", "Wall", "yes");
	ini.put("SA", "Wood", "true");
	ini.put("SA", "Ore", "1");
	ini.put("SA", "Explosion", "3");
	ini.put("SA", "InfDeath", "5");
	ini.put("SA", "Verses", "50%,100%,25%,0%,200%");

	check_eq(cpp->Read_INI(ini.cpp), 1, "C++ full read");
	check_eq(cnc_warhead_read_ini(rust, ini.rust), 1, "Rust full read");

	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(cpp, c);
	check_true(rust_snapshot(rust, r), "the Rust snapshot failed");
	check_pinned(c[1], 9, "Spread");
	check_pinned(c[2], 1, "Wall");
	check_pinned(c[3], 1, "Wood");
	check_pinned(c[4], 1, "Ore");
	check_pinned(c[5], 1, "IsOrganic from the 0% steel verse");
	check_pinned(c[6], 32768, "Verses 50%");
	check_pinned(c[7], 65536, "Verses 100%");
	check_pinned(c[8], 16384, "Verses 25%");
	check_pinned(c[9], 0, "Verses 0%");
	check_pinned(c[10], 131072, "Verses 200%");
	check_pinned(c[11], 3, "Explosion");
	check_pinned(c[12], 5, "InfDeath");
	compare(c, r, "full read");

	delete cpp;
	cnc_warhead_destroy(rust);
}

void case_read_ini_defaults()
{
	reset_heaps();
	WarheadTypeClass *cpp = make_cpp("SA");
	void *rust = make_rust("SA");
	IniPair ini;
	ini.put("SA", "Spread", "2");

	check_eq(cpp->Read_INI(ini.cpp), 1, "C++ default Verses read");
	check_eq(cnc_warhead_read_ini(rust, ini.rust), 1, "Rust default Verses read");

	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(cpp, c);
	check_true(rust_snapshot(rust, r), "the Rust snapshot failed");
	check_pinned(c[1], 2, "Spread");
	for (int index = 0; index < ARMOR_COUNT; index++) {
		check_pinned(c[6 + index], ONE, "shipped Verses default");
	}
	check_pinned(c[5], 0, "steel is 100%, so not organic");
	compare(c, r, "default Verses");

	delete cpp;
	cnc_warhead_destroy(rust);
}

void case_read_ini_short()
{
	reset_heaps();
	WarheadTypeClass *cpp = make_cpp("SA");
	void *rust = make_rust("SA");
	IniPair ini;
	ini.put("SA", "Verses", "50%");

	check_eq(cpp->Read_INI(ini.cpp), 1, "C++ short Verses read");
	check_eq(cnc_warhead_read_ini(rust, ini.rust), 1, "Rust short Verses read");

	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(cpp, c);
	check_true(rust_snapshot(rust, r), "the Rust snapshot failed");
	check_pinned(c[6], 32768, "first verse");
	for (int index = 1; index < ARMOR_COUNT; index++) {
		check_pinned(c[6 + index], 0, "missing verse is the null fixed");
	}
	check_pinned(c[5], 1, "steel is 0, so organic");
	compare(c, r, "short Verses");

	delete cpp;
	cnc_warhead_destroy(rust);
}

void case_read_ini_decimal()
{
	reset_heaps();
	WarheadTypeClass *cpp = make_cpp("SA");
	void *rust = make_rust("SA");
	IniPair ini;
	ini.put("SA", "Verses", "25.5,1.0,.5,0%,100%");

	check_eq(cpp->Read_INI(ini.cpp), 1, "C++ decimal Verses read");
	check_eq(cnc_warhead_read_ini(rust, ini.rust), 1, "Rust decimal Verses read");

	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(cpp, c);
	check_true(rust_snapshot(rust, r), "the Rust snapshot failed");
	check_pinned(c[6], 1671168, "25.5");
	check_pinned(c[7], 65536, "1.0");
	check_pinned(c[8], 32768, ".5");
	check_pinned(c[9], 0, "0%");
	check_pinned(c[10], 65536, "100%");
	compare(c, r, "decimal Verses");

	delete cpp;
	cnc_warhead_destroy(rust);
}

void case_read_ini_hex()
{
	reset_heaps();
	WarheadTypeClass *cpp = make_cpp("SA");
	void *rust = make_rust("SA");
	IniPair ini;
	// `INI.CPP:818-825`: `$`-prefix and `h`-suffix are hexadecimal.
	ini.put("SA", "Spread", "$A");
	ini.put("SA", "Explosion", "10h");
	ini.put("SA", "InfDeath", "B");

	check_eq(cpp->Read_INI(ini.cpp), 1, "C++ hex read");
	check_eq(cnc_warhead_read_ini(rust, ini.rust), 1, "Rust hex read");

	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(cpp, c);
	check_true(rust_snapshot(rust, r), "the Rust snapshot failed");
	check_pinned(c[1], 10, "$A");
	check_pinned(c[11], 16, "10h");
	check_pinned(c[12], 0, "B is parsed by atoi, as the shipped decimal branch does");
	compare(c, r, "hex keys");

	delete cpp;
	cnc_warhead_destroy(rust);
}

void case_read_ini_replace()
{
	reset_heaps();
	WarheadTypeClass *cpp = make_cpp("SA");
	void *rust = make_rust("SA");
	IniPair ini;
	ini.put("SA", "Spread", "4");
	ini.put("SA", "Wall", "yes");
	check_eq(cpp->Read_INI(ini.cpp), 1, "C++ first read");
	check_eq(cnc_warhead_read_ini(rust, ini.rust), 1, "Rust first read");

	ini.put("SA", "Spread", "7");
	ini.put("SA", "Wall", "no");
	check_eq(cpp->Read_INI(ini.cpp), 1, "C++ second read");
	check_eq(cnc_warhead_read_ini(rust, ini.rust), 1, "Rust second read");

	int64_t c[SNAPSHOT_LEN];
	int64_t r[SNAPSHOT_LEN];
	cpp_snapshot(cpp, c);
	check_true(rust_snapshot(rust, r), "the Rust snapshot failed");
	check_pinned(c[1], 7, "replaced Spread");
	check_pinned(c[2], 0, "replaced Wall");
	compare(c, r, "replaced keys");

	delete cpp;
	cnc_warhead_destroy(rust);
}

} // namespace

int main()
{
	check_pinned((long long)sizeof(WarheadTypeClass), 56,
		"sizeof(WarheadTypeClass)");
	check_pinned(cnc_warhead_size(), 56, "Rust size_of::<WarheadTypeClass>()");
	check_pinned(WARHEAD_HEAP_CAPACITY, 16, "the flattened heap capacity");
	check_pinned(WARHEAD_HEAP_SLOT, 128, "the flattened heap slot");

	case_fresh();
	case_heap();
	case_read_ini_absent();
	case_read_ini_full();
	case_read_ini_defaults();
	case_read_ini_short();
	case_read_ini_decimal();
	case_read_ini_hex();
	case_read_ini_replace();

	if (failures) {
		std::printf("FAILURES: %d\n", failures);
		return 1;
	}
	std::printf("all ok: %d checks, 0 failures\n", checks);
	return 0;
}
