// Differential harness: the Red Alert `CCINIClass` from `REDALERT/CCINI.CPP`
// vs the `cnc_ccini` Rust translation.
//
// The unit is the typed INI database: the `Get_*`/`Put_*` conversions, the
// owner/building bitfields, and the SHA message digest. The C++ side is the
// shipped `ccini.cpp` over the `cnc_ini` database and the synthetic type
// tables in `ccinistub.cpp`; the Rust side implements the same tables in
// `rust/cnc_ccini/src/lib.rs`. Both sides are driven through the same inputs
// and the saved text, every typed value and the digest results are compared.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string>

#include "ccini.h"
#include "xpipe.h"
#include "xstraw.h"


// The MISCASM.CPP `strtrim` the INI reader trims its lines with; the Rust
// translation carries the same trim, so the harness spells it identically.
void strtrim(char *buffer) {
	if (!buffer || !*buffer) return;
	char *p = buffer;
	while (*p == ' ' || *p == '\t' || *p == '\v' || *p == '\f' || *p == '\r' || *p == '\n') p++;
	if (p != buffer) std::memmove(buffer, p, std::strlen(p) + 1);
	for (int i = (int)std::strlen(buffer) - 1; i >= 0; i--) {
		if (buffer[i] == ' ' || buffer[i] == '\t' || buffer[i] == '\v'
			|| buffer[i] == '\f' || buffer[i] == '\r' || buffer[i] == '\n') {
			buffer[i] = '\0';
		} else {
			break;
		}
	}
}

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_ccini_new();
void cnc_ccini_free(void *handle);
int32_t cnc_ccini_load(void *handle, const void *data, int32_t len, int32_t withdigest);
int32_t cnc_ccini_save(const void *handle, void *sink, int32_t withdigest);
int32_t cnc_ccini_unique_id(const void *handle);
int64_t cnc_ccini_get_int(const void *handle, int32_t kind, const char *section,
                          const char *entry, int64_t def);
int32_t cnc_ccini_put_int(void *handle, int32_t kind, const char *section,
                          const char *entry, int64_t value);
void *cnc_ccini_get_trigger(const void *handle, const char *section, const char *entry);
void *cnc_ccini_trigger_from_name(const char *name);
const char *cnc_ccini_trigger_name(const void *trigger);
int32_t cnc_ccini_put_trigger(void *handle, const char *section, const char *entry,
                              void *value);
void *cnc_ccini_sink_create();
void cnc_ccini_sink_destroy(void *sink);
int32_t cnc_ccini_sink_stored(const void *sink);
int32_t cnc_ccini_sink_copy(const void *sink, void *dest, int32_t capacity);
}

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void begin(char const *what)
{
	case_index++;
	std::printf("case %d: %s\n", case_index, what);
}

template <typename A, typename B>
void check_eq(A const &a, B const &b, char const *what)
{
	checks++;
	if (!(a == b)) {
		std::printf("FAIL %s (case %d): cpp=%lld rust=%lld\n", what, case_index,
		            static_cast<long long>(a), static_cast<long long>(b));
		failures++;
	}
}

void check_text(char const *a, char const *b, char const *what)
{
	checks++;
	if (std::strcmp(a, b) != 0) {
		std::printf("FAIL %s (case %d)\n  cpp=%s\n  rust=%s\n", what, case_index,
		            a, b);
		failures++;
	}
}

enum Kind {
	K_BUILDINGS = 0,
	K_UNIT = 1,
	K_ANIM = 2,
	K_ARMOR = 3,
	K_BULLET = 4,
	K_HOUSE = 5,
	K_LEPTON = 6,
	K_MPH = 7,
	K_OVERLAY = 8,
	K_SOURCE = 9,
	K_TERRAIN = 10,
	K_THEATER = 11,
	K_THEME = 12,
	K_VQ = 13,
	K_VOC = 14,
	K_WARHEAD = 15,
	K_WEAPON = 16,
	K_OWNERS = 17,
	K_CRATE = 18,
	K_COUNT = 19
};

char const *const KIND_NAMES[K_COUNT] = {
	"Buildings", "Unit", "Anim", "Armor", "Bullet", "House", "Lepton", "MPH",
	"Overlay", "Source", "Terrain", "Theater", "Theme", "VQ", "Voc", "Warhead",
	"Weapon", "Owners", "Crate"
};

struct Result {
	int load_rc;
	int save_len;
	int signed_load_rc;
	int corrupt_load_rc;
	int unique_id;
	int trigger_ok;
	char trigger_name[32];
	char saved[8192];
	char signed_text[8192];
	long long get[K_COUNT];
};

void zero(Result &r)
{
	std::memset(&r, 0, sizeof(r));
}

// --- the C++ side ---------------------------------------------------------

int cpp_save(CCINIClass &ini, bool withdigest, char *out, int cap)
{
	unsigned char *buffer = new unsigned char[cap];
	BufferPipe pipe(buffer, cap);
	int len = ini.Save(pipe, withdigest);
	if (len > cap - 1) len = cap - 1;
	if (len > 0) std::memcpy(out, buffer, len);
	out[len] = '\0';
	delete[] buffer;
	return len;
}

long long cpp_get(CCINIClass const &ini, int kind, char const *section,
                  char const *entry, long long def)
{
	switch (kind) {
	case K_BUILDINGS: return ini.Get_Buildings(section, entry, (int32_t)def);
	case K_UNIT: return ini.Get_UnitType(section, entry, (UnitType)def);
	case K_ANIM: return ini.Get_AnimType(section, entry, (AnimType)def);
	case K_ARMOR: return ini.Get_ArmorType(section, entry, (ArmorType)def);
	case K_BULLET: return ini.Get_BulletType(section, entry, (BulletType)def);
	case K_HOUSE: return ini.Get_HousesType(section, entry, (HousesType)def);
	case K_LEPTON: return ini.Get_Lepton(section, entry, (LEPTON)def);
	case K_MPH: return ini.Get_MPHType(section, entry, (MPHType)def);
	case K_OVERLAY: return ini.Get_OverlayType(section, entry, (OverlayType)def);
	case K_SOURCE: return ini.Get_SourceType(section, entry, (SourceType)def);
	case K_TERRAIN: return ini.Get_TerrainType(section, entry, (TerrainType)def);
	case K_THEATER: return ini.Get_TheaterType(section, entry, (TheaterType)def);
	case K_THEME: return ini.Get_ThemeType(section, entry, (ThemeType)def);
	case K_VQ: return ini.Get_VQType(section, entry, (VQType)def);
	case K_VOC: return ini.Get_VocType(section, entry, (VocType)def);
	case K_WARHEAD: return ini.Get_WarheadType(section, entry, (WarheadType)def);
	case K_WEAPON: return ini.Get_WeaponType(section, entry, (WeaponType)def);
	case K_OWNERS: return ini.Get_Owners(section, entry, (int32_t)def);
	case K_CRATE: return ini.Get_CrateType(section, entry, (CrateType)def);
	default: return def;
	}
}

bool cpp_put(CCINIClass &ini, int kind, char const *section, char const *entry,
             long long value)
{
	switch (kind) {
	case K_BUILDINGS: return ini.Put_Buildings(section, entry, (int32_t)value);
	case K_UNIT: return ini.Put_UnitType(section, entry, (UnitType)value);
	case K_ANIM: return ini.Put_AnimType(section, entry, (AnimType)value);
	case K_ARMOR: return ini.Put_ArmorType(section, entry, (ArmorType)value);
	case K_BULLET: return ini.Put_BulletType(section, entry, (BulletType)value);
	case K_HOUSE: return ini.Put_HousesType(section, entry, (HousesType)value);
	case K_LEPTON: return ini.Put_Lepton(section, entry, (LEPTON)value);
	case K_MPH: return ini.Put_MPHType(section, entry, (MPHType)value);
	case K_OVERLAY: return ini.Put_OverlayType(section, entry, (OverlayType)value);
	case K_SOURCE: return ini.Put_SourceType(section, entry, (SourceType)value);
	case K_TERRAIN: return ini.Put_TerrainType(section, entry, (TerrainType)value);
	case K_THEATER: return ini.Put_TheaterType(section, entry, (TheaterType)value);
	case K_THEME: return ini.Put_ThemeType(section, entry, (ThemeType)value);
	case K_VQ: return ini.Put_VQType(section, entry, (VQType)value);
	case K_VOC: return ini.Put_VocType(section, entry, (VocType)value);
	case K_WARHEAD: return ini.Put_WarheadType(section, entry, (WarheadType)value);
	case K_WEAPON: return ini.Put_WeaponType(section, entry, (WeaponType)value);
	case K_OWNERS: return ini.Put_Owners(section, entry, (int32_t)value);
	case K_CRATE: return ini.Put_CrateType(section, entry, (CrateType)value);
	default: return false;
	}
}

Result run_cpp(int scenario)
{
	Result r;
	zero(r);
	CCINIClass ini;

	if (scenario == 0) {
		long long values[K_COUNT] = {
			0b10101, 1, 1, 3, 2, 2, 128, 100, 1, 1, 1, 0, 0, 1, 2, 5, 3, 0b11, 2
		};
		for (int k = 0; k < K_COUNT; k++) {
			r.trigger_ok += cpp_put(ini, k, "Test", KIND_NAMES[k], values[k]);
		}
		TriggerTypeClass *trigger = Trigger_From_Name("TRIGGER2");
		r.trigger_ok += ini.Put_TriggerType("Test", "Trigger", trigger);
		r.save_len = cpp_save(ini, false, r.saved, sizeof(r.saved));
		for (int k = 0; k < K_COUNT; k++) {
			r.get[k] = cpp_get(ini, k, "Test", KIND_NAMES[k], -7);
		}
		TriggerTypeClass *back = ini.Get_TriggerType("Test", "Trigger");
		r.trigger_ok += back != nullptr;
		std::strcpy(r.trigger_name, Trigger_Name((TriggerTypeClass *)back));
	} else if (scenario == 1) {
		char const *text =
			"[Data]\r\n"
			"Buildings=GAP,WEAP\r\n"
			"Unit=HTANK\r\n"
			"Anim=MOVE_FLASH\r\n"
			"Armor=CONCRETE\r\n"
			"Bullet=CANNON\r\n"
			"House=ENGLAND\r\n"
			"Lepton=1.5\r\n"
			"MPH=100\r\n"
			"Overlay=WOOD_WALL\r\n"
			"Source=AIR\r\n"
			"Terrain=CLUMP1\r\n"
			"Theater=SNOW\r\n"
			"Theme=FAC1\r\n"
			"VQ=BATTLE\r\n"
			"Voc=AFFIRM\r\n"
			"Warhead=NUKE\r\n"
			"Weapon=SCUD\r\n"
			"Owners=allies,soviet\r\n"
			"Crate=ARMOR\r\n"
			"Trigger=TRIGGER3\r\n";
		BufferStraw straw(text, (int)std::strlen(text));
		r.load_rc = ini.Load(straw, false);
		for (int k = 0; k < K_COUNT; k++) {
			r.get[k] = cpp_get(ini, k, "Data", KIND_NAMES[k], -7);
		}
		TriggerTypeClass *back = ini.Get_TriggerType("Data", "Trigger");
		r.trigger_ok = back != nullptr;
		std::strcpy(r.trigger_name, Trigger_Name((TriggerTypeClass *)back));
		r.save_len = cpp_save(ini, false, r.saved, sizeof(r.saved));
	} else if (scenario == 2) {
		int32_t allies = (1 << 3) | (1 << 0) | (1 << 1) | (1 << 5) | (1 << 6) | (1 << 7) | (1 << 8);
		int32_t soviet = (1 << 2) | (1 << 4) | (1 << 9);
		cpp_put(ini, K_OWNERS, "Test", "Owners", allies | soviet);
		cpp_put(ini, K_BUILDINGS, "Test", "B", 0b11111);
		cpp_put(ini, K_BUILDINGS, "Test", "C", 1 << 9);
		r.save_len = cpp_save(ini, false, r.saved, sizeof(r.saved));
	} else if (scenario == 3) {
		cpp_put(ini, K_UNIT, "Test", "Unit", 3);
		r.save_len = cpp_save(ini, true, r.signed_text, sizeof(r.signed_text));
		BufferStraw straw(r.signed_text, (int)std::strlen(r.signed_text));
		r.signed_load_rc = ini.Load(straw, true);
		std::string corrupt(r.signed_text);
		std::string::size_type at = corrupt.find("Unit=MCV");
		if (at != std::string::npos) corrupt.replace(at, 8, "Unit=JEEP");
		CCINIClass bad;
		BufferStraw cstraw(corrupt.c_str(), (int)corrupt.size());
		r.corrupt_load_rc = bad.Load(cstraw, true);
		CCINIClass fresh;
		cpp_put(fresh, K_UNIT, "Test", "Unit", 3);
		r.unique_id = fresh.Get_Unique_ID();
	} else if (scenario == 4) {
		char const *text = "[Data]\r\n";
		BufferStraw straw(text, (int)std::strlen(text));
		r.load_rc = ini.Load(straw, false);
		for (int k = 0; k < K_COUNT; k++) {
			r.get[k] = cpp_get(ini, k, "Data", "Missing", 42);
		}
	}
	return r;
}

// --- the Rust side --------------------------------------------------------

int rust_save(void *ini, bool withdigest, char *out, int cap)
{
	void *sink = cnc_ccini_sink_create();
	int len = cnc_ccini_save(ini, sink, withdigest ? 1 : 0);
	int stored = cnc_ccini_sink_stored(sink);
	if (len < stored) len = stored;
	if (len > cap - 1) len = cap - 1;
	cnc_ccini_sink_copy(sink, out, cap);
	out[len] = '\0';
	cnc_ccini_sink_destroy(sink);
	return len;
}

long long rust_get(void *ini, int kind, char const *section, char const *entry,
                   long long def)
{
	return cnc_ccini_get_int(ini, kind, section, entry, def);
}

bool rust_put(void *ini, int kind, char const *section, char const *entry,
              long long value)
{
	return cnc_ccini_put_int(ini, kind, section, entry, value) != 0;
}

Result run_rust(int scenario)
{
	Result r;
	zero(r);
	void *ini = cnc_ccini_new();

	if (scenario == 0) {
		long long values[K_COUNT] = {
			0b10101, 1, 1, 3, 2, 2, 128, 100, 1, 1, 1, 0, 0, 1, 2, 5, 3, 0b11, 2
		};
		for (int k = 0; k < K_COUNT; k++) {
			r.trigger_ok += rust_put(ini, k, "Test", KIND_NAMES[k], values[k]);
		}
		void *trigger = cnc_ccini_trigger_from_name("TRIGGER2");
		r.trigger_ok += cnc_ccini_put_trigger(ini, "Test", "Trigger", trigger);
		r.save_len = rust_save(ini, false, r.saved, sizeof(r.saved));
		for (int k = 0; k < K_COUNT; k++) {
			r.get[k] = rust_get(ini, k, "Test", KIND_NAMES[k], -7);
		}
		void *back = cnc_ccini_get_trigger(ini, "Test", "Trigger");
		r.trigger_ok += back != nullptr;
		std::strcpy(r.trigger_name, cnc_ccini_trigger_name(back));
	} else if (scenario == 1) {
		char const *text =
			"[Data]\r\n"
			"Buildings=GAP,WEAP\r\n"
			"Unit=HTANK\r\n"
			"Anim=MOVE_FLASH\r\n"
			"Armor=CONCRETE\r\n"
			"Bullet=CANNON\r\n"
			"House=ENGLAND\r\n"
			"Lepton=1.5\r\n"
			"MPH=100\r\n"
			"Overlay=WOOD_WALL\r\n"
			"Source=AIR\r\n"
			"Terrain=CLUMP1\r\n"
			"Theater=SNOW\r\n"
			"Theme=FAC1\r\n"
			"VQ=BATTLE\r\n"
			"Voc=AFFIRM\r\n"
			"Warhead=NUKE\r\n"
			"Weapon=SCUD\r\n"
			"Owners=allies,soviet\r\n"
			"Crate=ARMOR\r\n"
			"Trigger=TRIGGER3\r\n";
		r.load_rc = cnc_ccini_load(ini, text, (int)std::strlen(text), 0);
		for (int k = 0; k < K_COUNT; k++) {
			r.get[k] = rust_get(ini, k, "Data", KIND_NAMES[k], -7);
		}
		void *back = cnc_ccini_get_trigger(ini, "Data", "Trigger");
		r.trigger_ok = back != nullptr;
		std::strcpy(r.trigger_name, cnc_ccini_trigger_name(back));
		r.save_len = rust_save(ini, false, r.saved, sizeof(r.saved));
	} else if (scenario == 2) {
		int32_t allies = (1 << 3) | (1 << 0) | (1 << 1) | (1 << 5) | (1 << 6) | (1 << 7) | (1 << 8);
		int32_t soviet = (1 << 2) | (1 << 4) | (1 << 9);
		rust_put(ini, K_OWNERS, "Test", "Owners", allies | soviet);
		rust_put(ini, K_BUILDINGS, "Test", "B", 0b11111);
		rust_put(ini, K_BUILDINGS, "Test", "C", 1 << 9);
		r.save_len = rust_save(ini, false, r.saved, sizeof(r.saved));
	} else if (scenario == 3) {
		rust_put(ini, K_UNIT, "Test", "Unit", 3);
		r.save_len = rust_save(ini, true, r.signed_text, sizeof(r.signed_text));
		r.signed_load_rc = cnc_ccini_load(ini, r.signed_text, (int)std::strlen(r.signed_text), 1);
		std::string corrupt(r.signed_text);
		std::string::size_type at = corrupt.find("Unit=MCV");
		if (at != std::string::npos) corrupt.replace(at, 8, "Unit=JEEP");
		void *bad = cnc_ccini_new();
		r.corrupt_load_rc = cnc_ccini_load(bad, corrupt.c_str(), (int)corrupt.size(), 1);
		cnc_ccini_free(bad);
		void *fresh = cnc_ccini_new();
		rust_put(fresh, K_UNIT, "Test", "Unit", 3);
		r.unique_id = cnc_ccini_unique_id(fresh);
		cnc_ccini_free(fresh);
	} else if (scenario == 4) {
		char const *text = "[Data]\r\n";
		r.load_rc = cnc_ccini_load(ini, text, (int)std::strlen(text), 0);
		for (int k = 0; k < K_COUNT; k++) {
			r.get[k] = rust_get(ini, k, "Data", "Missing", 42);
		}
	}
	cnc_ccini_free(ini);
	return r;
}

void compare(Result const &cpp, Result const &rust)
{
	check_eq(cpp.load_rc, rust.load_rc, "load rc");
	check_eq(cpp.save_len, rust.save_len, "save length");
	check_eq(cpp.signed_load_rc, rust.signed_load_rc, "signed load rc");
	check_eq(cpp.corrupt_load_rc, rust.corrupt_load_rc, "corrupt load rc");
	check_eq(cpp.unique_id, rust.unique_id, "unique id");
	check_eq(cpp.trigger_ok, rust.trigger_ok, "trigger ok");
	check_text(cpp.trigger_name, rust.trigger_name, "trigger name");
	check_text(cpp.saved, rust.saved, "saved text");
	check_text(cpp.signed_text, rust.signed_text, "signed text");
	for (int k = 0; k < K_COUNT; k++) {
		check_eq(cpp.get[k], rust.get[k], KIND_NAMES[k]);
	}
}

} // namespace

int main()
{
	for (int scenario = 0; scenario < 5; scenario++) {
		begin("scenario");
		Result cpp = run_cpp(scenario);
		Result rust = run_rust(scenario);
		compare(cpp, rust);
	}
	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
