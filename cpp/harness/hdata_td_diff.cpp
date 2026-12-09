// Differential harness for the Tiberian Dawn `HouseTypeClass` table.
//
// The C++ side is the shipped `HDATA.CPP` over `hdatastub.cpp`; the Rust side
// is `rust/cnc_hdata_td`. Both are driven with the same inputs, and every
// shipped static object, `From_Name` result, `One_Time` paint and constructor
// write is checked against the shipped value and against the other side.
//
// The Rust `HouseTypeClass` is `#[repr(C)]` with the same field order; the
// mirror below is used only to read it, and its layout is checked against the
// shipped class before any field is compared.
//
// Build/run (not part of `run.sh` here):
//   clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/hdata_td cpp/harness/hdata_td_diff.cpp \
//     cpp/extracted/hdata_td/hdata.cpp cpp/extracted/hdata_td/hdatastub.cpp \
//     rust/target/release/libcnc_hdata_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_hdata_td_diff
#include "hdata.h"

#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string>

// --- the Rust view --------------------------------------------------------

struct RustHouse {
	int8_t House;
	const char *IniName;
	int32_t FullName;
	char Suffix[4];
	uint32_t Lemon;
	uint8_t Color;
	uint8_t BrightColor;
	const uint8_t *RemapTable;
	int8_t RemapColor;
	char Prefix;
	float FirepowerBias;
	float GroundspeedBias;
	float AirspeedBias;
	float ArmorBias;
	float ROFBias;
	float CostBias;
	float BuildSpeedBias;
};

static_assert(sizeof(RustHouse) == sizeof(HouseTypeClass),
              "the Rust mirror and the shipped HouseTypeClass differ in size");

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
int cnc_hdata_td_count(void);
size_t cnc_hdata_td_sizeof_house(void);
const void *cnc_hdata_td_house(int index);
int cnc_hdata_td_from_name(const char *name);
void cnc_hdata_td_one_time(void);
const uint8_t *cnc_hdata_td_remap_table(int id);
void cnc_hdata_td_construct(void *out, int house, const char *ini,
                            int fullname, const char *ext, int lemon,
                            int color, int bright_color, int remapcolor,
                            const uint8_t *remap, int8_t prefix);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int scenario = 0;

void check(bool ok, const std::string &what, const std::string &detail)
{
	++checks;
	if (!ok) {
		++failures;
		std::printf("FAIL %s (scenario %d): %s\n", what.c_str(), scenario,
		            detail.c_str());
	}
}

template <typename T>
void check_eq(const std::string &what, T got, T want)
{
	check(got == want, what,
	      "C++ " + std::to_string(static_cast<long long>(got)) +
	          " vs Rust " + std::to_string(static_cast<long long>(want)));
}

void heading(const char *name)
{
	++scenario;
	std::printf("==> %s\n", name);
}

unsigned char const *table_for(int id)
{
	switch (id) {
		case 0: return RemapGold;
		case 1: return RemapRed;
		case 2: return RemapBlue;
		case 3: return RemapOrange;
		case 4: return RemapGreen;
		case 5: return RemapLtBlue;
		case 6: return RemapNone;
		default: return 0;
	}
}

int cpp_table_id(unsigned char const *table)
{
	for (int id = 0; id < 7; ++id) {
		if (table == table_for(id)) {
			return id;
		}
	}
	return -1;
}

int rust_table_id(unsigned char const *table)
{
	for (int id = 0; id < 7; ++id) {
		if (table == cnc_hdata_td_remap_table(id)) {
			return id;
		}
	}
	return -1;
}

void check_layout()
{
	heading("HouseTypeClass layout");
	check_eq<size_t>("sizeof", sizeof(HouseTypeClass), cnc_hdata_td_sizeof_house());
	check_eq<size_t>("mirror sizeof", sizeof(RustHouse), sizeof(HouseTypeClass));
	check(sizeof(HouseTypeClass) == 72, "sizeof is 72",
	      "got " + std::to_string(sizeof(HouseTypeClass)));
	check(offsetof(RustHouse, House) == offsetof(HouseTypeClass, House),
	      "House offset", "mirror and shipped differ");
	check(offsetof(RustHouse, IniName) == offsetof(HouseTypeClass, IniName),
	      "IniName offset", "mirror and shipped differ");
	check(offsetof(RustHouse, FullName) == offsetof(HouseTypeClass, FullName),
	      "FullName offset", "mirror and shipped differ");
	check(offsetof(RustHouse, Suffix) == offsetof(HouseTypeClass, Suffix),
	      "Suffix offset", "mirror and shipped differ");
	check(offsetof(RustHouse, Lemon) == offsetof(HouseTypeClass, Lemon),
	      "Lemon offset", "mirror and shipped differ");
	check(offsetof(RustHouse, Color) == offsetof(HouseTypeClass, Color),
	      "Color offset", "mirror and shipped differ");
	check(offsetof(RustHouse, BrightColor) ==
	          offsetof(HouseTypeClass, BrightColor),
	      "BrightColor offset", "mirror and shipped differ");
	check(offsetof(RustHouse, RemapTable) ==
	          offsetof(HouseTypeClass, RemapTable),
	      "RemapTable offset", "mirror and shipped differ");
	check(offsetof(RustHouse, RemapColor) ==
	          offsetof(HouseTypeClass, RemapColor),
	      "RemapColor offset", "mirror and shipped differ");
	check(offsetof(RustHouse, Prefix) == offsetof(HouseTypeClass, Prefix),
	      "Prefix offset", "mirror and shipped differ");
	check(offsetof(RustHouse, FirepowerBias) ==
	          offsetof(HouseTypeClass, FirepowerBias),
	      "FirepowerBias offset", "mirror and shipped differ");
	check(offsetof(RustHouse, BuildSpeedBias) ==
	          offsetof(HouseTypeClass, BuildSpeedBias),
	      "BuildSpeedBias offset", "mirror and shipped differ");
}

void check_remap_tables()
{
	heading("the seven shipped remap tables");
	for (int id = 0; id < 7; ++id) {
		unsigned char const *cpp = table_for(id);
		unsigned char const *rust = cnc_hdata_td_remap_table(id);
		check(cpp != 0 && rust != 0, "table is present",
		      "id " + std::to_string(id));
		if (cpp == 0 || rust == 0) {
			continue;
		}
		check(std::memcmp(cpp, rust, 256) == 0,
		      "table bytes", "id " + std::to_string(id));
		// The coloured tables differ only in the 176..191 window; the
		// identity tables keep it.
		check_eq<unsigned>(("table[180] id " + std::to_string(id)).c_str(),
		                   (unsigned)rust[180], (unsigned)cpp[180]);
	}
	check(cnc_hdata_td_remap_table(7) == 0, "unknown table id is null",
	      "id 7 answered a table");
	check(cnc_hdata_td_remap_table(-1) == 0, "negative table id is null",
	      "id -1 answered a table");
}

void check_static_houses()
{
	heading("the ten shipped static houses");

	check_eq<int>("count", (int)HOUSE_COUNT, cnc_hdata_td_count());

	for (int index = HOUSE_GOOD; index < HOUSE_COUNT; ++index) {
		HouseTypeClass const &cpp =
		    HouseTypeClass::As_Reference((HousesType)index);
		RustHouse const *rust = static_cast<RustHouse const *>(
		    cnc_hdata_td_house(index));
		check(rust != 0, "house pointer", "index " + std::to_string(index));
		if (!rust) {
			continue;
		}
		const std::string at = "house " + std::to_string(index) + ": ";

		check_eq<int>(at + "House", (int)cpp.House, (int)rust->House);
		check(std::strcmp(cpp.IniName, rust->IniName) == 0,
		      at + "IniName",
		      std::string("C++ \"") + cpp.IniName + "\" vs Rust \"" +
		          rust->IniName + "\"");
		check_eq<int>(at + "FullName", cpp.FullName, rust->FullName);
		check(std::memcmp(cpp.Suffix, rust->Suffix, sizeof(cpp.Suffix)) == 0,
		      at + "Suffix", "suffix bytes differ");
		check_eq<unsigned>(at + "Lemon", cpp.Lemon, rust->Lemon);
		check_eq<unsigned>(at + "Color", cpp.Color, rust->Color);
		check_eq<unsigned>(at + "BrightColor", cpp.BrightColor,
		                   rust->BrightColor);
		check_eq<int>(at + "RemapColor", (int)cpp.RemapColor,
		              (int)rust->RemapColor);
		check_eq<int>(at + "RemapTable", cpp_table_id(cpp.RemapTable),
		              rust_table_id(rust->RemapTable));
		check_eq<int>(at + "Prefix", (int)cpp.Prefix, (int)rust->Prefix);

		check_eq<int>(at + "FirepowerBias", (int)cpp.FirepowerBias,
		              (int)rust->FirepowerBias);
		check_eq<int>(at + "GroundspeedBias", (int)cpp.GroundspeedBias,
		              (int)rust->GroundspeedBias);
		check_eq<int>(at + "AirspeedBias", (int)cpp.AirspeedBias,
		              (int)rust->AirspeedBias);
		check_eq<int>(at + "ArmorBias", (int)cpp.ArmorBias,
		              (int)rust->ArmorBias);
		check_eq<int>(at + "ROFBias", (int)cpp.ROFBias, (int)rust->ROFBias);
		check_eq<int>(at + "CostBias", (int)cpp.CostBias,
		              (int)rust->CostBias);
		check_eq<int>(at + "BuildSpeedBias", (int)cpp.BuildSpeedBias,
		              (int)rust->BuildSpeedBias);
	}

	check(cnc_hdata_td_house(HOUSE_COUNT) == 0, "past the end is null",
	      "HOUSE_COUNT answered");
	check(cnc_hdata_td_house(-1) == 0, "before the start is null",
	      "-1 answered");
}

void check_one_time()
{
	heading("One_Time paints the special house");

	HouseTypeClass::One_Time();
	cnc_hdata_td_one_time();

	HouseTypeClass const &cpp = HouseTypeClass::As_Reference(HOUSE_JP);
	RustHouse const *rust =
	    static_cast<RustHouse const *>(cnc_hdata_td_house(HOUSE_JP));
	check_eq<unsigned>("special colour", cpp.Color, rust->Color);
	check_eq<unsigned>("special bright colour", cpp.BrightColor,
	                   rust->BrightColor);
	// The shipped values `COLOR_BAD` / `COLOR_BRIGHT_BAD`.
	check_eq<unsigned>("pinned special colour", (unsigned)123, cpp.Color);
	check_eq<unsigned>("pinned special bright colour", (unsigned)127,
	                   cpp.BrightColor);

	// The other houses keep their constructor colours.
	struct {
		HousesType house;
		unsigned color;
		unsigned bright;
	} unchanged[] = {
	    {HOUSE_GOOD, 180, 176},
	    {HOUSE_BAD, 123, 127},
	    {HOUSE_NEUTRAL, 205, 202},
	    {HOUSE_MULTI1, 205, 202},
	    {HOUSE_MULTI6, 205, 202},
	};
	for (auto const &entry : unchanged) {
		HouseTypeClass const &object =
		    HouseTypeClass::As_Reference(entry.house);
		check_eq<unsigned>(
		    "unchanged colour " + std::to_string((int)entry.house),
		    object.Color, entry.color);
		check_eq<unsigned>(
		    "unchanged bright colour " + std::to_string((int)entry.house),
		    object.BrightColor, entry.bright);
	}
}

void check_from_name()
{
	heading("From_Name is case-insensitive");

	struct {
		const char *name;
		HousesType expected;
	} cases[] = {
	    {"GoodGuy", HOUSE_GOOD},   {"goodguy", HOUSE_GOOD},
	    {"GDI", HOUSE_NONE},       {"BadGuy", HOUSE_BAD},
	    {"BADGUY", HOUSE_BAD},     {"Neutral", HOUSE_NEUTRAL},
	    {"nEUTRAL", HOUSE_NEUTRAL}, {"Special", HOUSE_JP},
	    {"special", HOUSE_JP},     {"Multi1", HOUSE_MULTI1},
	    {"MULTI6", HOUSE_MULTI6},  {"Multi6", HOUSE_MULTI6},
	    {"nope", HOUSE_NONE},      {"", HOUSE_NONE},
	};

	for (auto const &entry : cases) {
		HousesType cpp = HouseTypeClass::From_Name(entry.name);
		int rust = cnc_hdata_td_from_name(entry.name);
		check_eq<int>(std::string("From_Name(\"") + entry.name + "\")",
		              (int)cpp, rust);
		check_eq<int>(std::string("pinned From_Name(\"") + entry.name + "\")",
		              (int)entry.expected, rust);
	}

	check_eq<int>("From_Name(null)", (int)HouseTypeClass::From_Name(0),
	              cnc_hdata_td_from_name(0));
	check_eq<int>("pinned From_Name(null)", (int)HOUSE_NONE,
	              cnc_hdata_td_from_name(0));
}

void compare_constructed(const std::string &at, HouseTypeClass const &cpp,
                         RustHouse const &rust)
{
	check_eq<int>(at + "House", (int)cpp.House, (int)rust.House);
	check(std::strcmp(cpp.IniName, rust.IniName) == 0, at + "IniName",
	      "name bytes differ");
	check_eq<int>(at + "FullName", cpp.FullName, rust.FullName);
	check(std::memcmp(cpp.Suffix, rust.Suffix, sizeof(cpp.Suffix)) == 0,
	      at + "Suffix", "suffix bytes differ");
	check_eq<unsigned>(at + "Lemon", cpp.Lemon, rust.Lemon);
	check_eq<unsigned>(at + "Color", cpp.Color, rust.Color);
	check_eq<unsigned>(at + "BrightColor", cpp.BrightColor, rust.BrightColor);
	check_eq<int>(at + "RemapColor", (int)cpp.RemapColor,
	              (int)rust.RemapColor);
	check_eq<int>(at + "RemapTable", cpp_table_id(cpp.RemapTable),
	              rust_table_id(rust.RemapTable));
	check_eq<int>(at + "Prefix", (int)cpp.Prefix, (int)rust.Prefix);
	check_eq<int>(at + "FirepowerBias", (int)cpp.FirepowerBias,
	              (int)rust.FirepowerBias);
	check_eq<int>(at + "GroundspeedBias", (int)cpp.GroundspeedBias,
	              (int)rust.GroundspeedBias);
	check_eq<int>(at + "AirspeedBias", (int)cpp.AirspeedBias,
	              (int)rust.AirspeedBias);
	check_eq<int>(at + "ArmorBias", (int)cpp.ArmorBias,
	              (int)rust.ArmorBias);
	check_eq<int>(at + "ROFBias", (int)cpp.ROFBias, (int)rust.ROFBias);
	check_eq<int>(at + "CostBias", (int)cpp.CostBias, (int)rust.CostBias);
	check_eq<int>(at + "BuildSpeedBias", (int)cpp.BuildSpeedBias,
	              (int)rust.BuildSpeedBias);
}

void check_constructor()
{
	heading("the shipped constructor body");

	// A short suffix: the three characters and the forced NUL.
	HouseTypeClass cpp_short((HousesType)7, "Custom", 99, "ABC", 5, 10, 20,
	                         REMAP_LTBLUE, RemapLtBlue, 'Q');
	RustHouse rust_short;
	std::memset(&rust_short, 0, sizeof(rust_short));
	cnc_hdata_td_construct(&rust_short, 7, "Custom", 99, "ABC", 5, 10, 20,
	                       REMAP_LTBLUE, cnc_hdata_td_remap_table(5), 'Q');
	compare_constructed("short suffix: ", cpp_short, rust_short);
	check(std::strcmp(cpp_short.Suffix, "ABC") == 0,
	      "pinned short suffix", cpp_short.Suffix);
	check(cpp_short.Suffix[3] == '\0', "pinned short suffix NUL", "not NUL");

	// A four-character suffix: `strncpy(..., 3)` drops the fourth.
	HouseTypeClass cpp_long((HousesType)2, "Longer", 42, "ABCD", 0, 205, 202,
	                        REMAP_GOLD, RemapNone, 'Z');
	RustHouse rust_long;
	std::memset(&rust_long, 0, sizeof(rust_long));
	cnc_hdata_td_construct(&rust_long, 2, "Longer", 42, "ABCD", 0, 205, 202,
	                       REMAP_GOLD, cnc_hdata_td_remap_table(6), 'Z');
	compare_constructed("long suffix: ", cpp_long, rust_long);
	check(std::strcmp(cpp_long.Suffix, "ABC") == 0,
	      "pinned long suffix drops the fourth", cpp_long.Suffix);
	check(cpp_long.Suffix[3] == '\0', "pinned long suffix NUL", "not NUL");

	// The constructor's biases are all exactly 1.0 on both sides.
	check(cpp_long.FirepowerBias == 1.0f && rust_long.FirepowerBias == 1.0f,
	      "pinned biases", "not 1.0");
	check(cpp_long.BuildSpeedBias == 1.0f &&
	          rust_long.BuildSpeedBias == 1.0f,
	      "pinned build-speed bias", "not 1.0");

	// The table identity survives construction.
	check(cpp_short.RemapTable == RemapLtBlue, "C++ table identity",
	      "not RemapLtBlue");
	check(rust_short.RemapTable == cnc_hdata_td_remap_table(5),
	      "Rust table identity", "not the LtBlue table");
}

} // namespace

int main()
{
	check_layout();
	check_remap_tables();
	check_one_time();
	check_static_houses();
	check_from_name();
	check_constructor();

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
