// Differential test: `BaseClass`/`BaseNodeClass` from REDALERT/BASE.CPP vs the
// cpp2rust translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/base/`; the Rust side is `rust/cnc_base`. Both are driven with
// the same map cell, type tables, local player and INI fixture, and every
// observable -- the node list, the comparison answers, the built/node
// lookups, the save/load words, the INI round trip and the mono counter -- is
// compared.
//
// What is worth pinning, read off the shipped function:
//
//   * `BaseNodeClass`'s equality is `Type && Cell`; inequality is its
//     negation; greater-than always answers true;
//   * `Add` appends and `Count` is the active count;
//   * `Get_Building` scans the cell building and then the six overlappers,
//     keeping only `Coord_Cell(Coord) == node.Cell`, `RTTI_BUILDING` and the
//     matching `Class->Type`;
//   * `Get_Node(BuildingClass *)` is the type/coordinate pair test and
//     `Get_Node(CELL)` the cell test;
//   * `Next_Buildable(STRUCT_NONE)` is the first unbuilt node and a concrete
//     type is the first unbuilt node of that type;
//   * `Load` reads the size word, the house, the count and each node; `Save`
//     writes them in that order;
//   * `Read_INI` clears the mono screen, defaults the house to the local
//     player, reads `Count`, then `000`, `001`, ... as `TYPE,CELL`;
//   * `Write_INI` clears the section first, writes the house and count, then
//     `TYPE,CELL` entries only when the house is not `HOUSE_NONE`.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>

#include "base.h"

// The C++ fixture TU (`cpp/extracted/base/basestub.cpp`).
extern "C" {
void CNC_BaseCpp_Reset(void);
void CNC_BaseCpp_Ini_Set(const char *section, const char *entry,
                         const char *value);
int CNC_BaseCpp_Ini_Get_Int(const char *section, const char *entry,
                            int defvalue);
int CNC_BaseCpp_Ini_Get_String(const char *section, const char *entry,
                               char *buffer, int size);
int CNC_BaseCpp_Ini_Get_Houses(const char *section, const char *entry,
                               int defvalue);
void CNC_BaseCpp_Set_Player_House(int house);
int CNC_BaseCpp_Get_Player_House(void);
void CNC_BaseCpp_Set_Building_Type(int type, const char *name);
int CNC_BaseCpp_Building_From_Name(const char *name);
int CNC_BaseCpp_Mono_Count(void);
void CNC_BaseCpp_Set_Occupier(int cell, int rtti, int type, unsigned coord);
void CNC_BaseCpp_Set_Overlapper(int cell, int slot, int rtti, int type,
                                unsigned coord);
void CNC_BaseCpp_Clear_Map(void);
}

// The Rust translation's C ABI.
extern "C" {
void cnc_base_reset(void);
void cnc_base_ini_reset(void);
void cnc_base_ini_set(const char *section, const char *entry,
                      const char *value);
int cnc_base_ini_get_int(const char *section, const char *entry, int defvalue);
int cnc_base_ini_get_string(const char *section, const char *entry, char *buffer,
                            int size);
int cnc_base_ini_get_houses(const char *section, const char *entry,
                            int defvalue);
void cnc_base_set_player_house(int house);
int cnc_base_player_house(void);
void cnc_base_set_building_type(int type, const char *name);
int cnc_base_building_from_name(const char *name);
int cnc_base_mono_count(void);
void cnc_base_set_occupier(int cell, int rtti, int type, unsigned coord);
void cnc_base_set_overlapper(int cell, int slot, int rtti, int type,
                             unsigned coord);
void cnc_base_clear_map(void);

void *cnc_base_new(void);
void cnc_base_free(void *base);
void cnc_base_init(void *base);
void cnc_base_add_node(void *base, int type, int cell);
int cnc_base_node_count(const void *base);
int cnc_base_node_type(const void *base, int index);
int cnc_base_node_cell(const void *base, int index);
int cnc_base_house(const void *base);
void cnc_base_set_house(void *base, int house);
int cnc_base_is_built(const void *base, int index);
int cnc_base_get_building_type(const void *base, int index);
unsigned cnc_base_get_building_coord(const void *base, int index);
int cnc_base_get_node_by_index(void *base, int index);
int cnc_base_get_node_by_cell(void *base, int cell);
int cnc_base_get_node_by_building(void *base, int rtti, int type, unsigned coord);
int cnc_base_next_buildable(void *base, int type);
int cnc_base_is_node(void *base, int rtti, int type, unsigned coord);
int cnc_base_node_eq(int type_a, int cell_a, int type_b, int cell_b);
int cnc_base_node_ne(int type_a, int cell_a, int type_b, int cell_b);
int cnc_base_node_gt(int type_a, int cell_a, int type_b, int cell_b);
int cnc_base_save(const void *base, unsigned char *buffer, int capacity);
int cnc_base_load(void *base, const unsigned char *buffer, int length);
void cnc_base_read_ini(void *base);
void cnc_base_write_ini(void *base);
int cnc_base_sizeof(void);
}

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void check_eq(long long want, long long got, const char *what)
{
	checks++;
	if (got != want) {
		failures++;
		if (failures <= 40) {
			std::printf("FAIL [case %d] %s: got %lld, want %lld\n",
			            case_index, what, got, want);
		}
	}
}

void check_same(long long cpp, long long rust, const char *what)
{
	checks++;
	if (cpp != rust) {
		failures++;
		if (failures <= 40) {
			std::printf("FAIL [case %d] %s: cpp %lld, rust %lld\n",
			            case_index, what, cpp, rust);
		}
	}
}

void check_text(const char *cpp, const char *rust, const char *what)
{
	checks++;
	if (std::strcmp(cpp, rust) != 0) {
		failures++;
		if (failures <= 40) {
			std::printf("FAIL [case %d] %s: cpp \"%s\", rust \"%s\"\n",
			            case_index, what, cpp, rust);
		}
	}
}

unsigned coord_for_cell(int cell)
{
	unsigned x = (unsigned)cell & 0x7F;
	unsigned y = ((unsigned)cell >> 7) & 0x7F;
	return (y << 24) | (x << 8);
}

void reset_world()
{
	CNC_BaseCpp_Reset();
	cnc_base_reset();
}

void set_type(int type, const char *name)
{
	CNC_BaseCpp_Set_Building_Type(type, name);
	cnc_base_set_building_type(type, name);
}

void set_cell(int cell, int rtti, int type)
{
	unsigned coord = coord_for_cell(cell);
	CNC_BaseCpp_Set_Occupier(cell, rtti, type, coord);
	cnc_base_set_occupier(cell, rtti, type, coord);
}

void set_overlap(int cell, int slot, int rtti, int type)
{
	unsigned coord = coord_for_cell(cell);
	CNC_BaseCpp_Set_Overlapper(cell, slot, rtti, type, coord);
	cnc_base_set_overlapper(cell, slot, rtti, type, coord);
}

void ini_set(const char *section, const char *entry, const char *value)
{
	CNC_BaseCpp_Ini_Set(section, entry, value);
	cnc_base_ini_set(section, entry, value);
}

struct Pair {
	BaseClass cpp;
	void *rust;

	Pair()
	{
		cpp.Init();
		rust = cnc_base_new();
		cnc_base_init(rust);
	}

	~Pair() { cnc_base_free(rust); }
};

int cpp_node_index(BaseClass &base, BaseNodeClass *node)
{
	if (node == NULL) return -1;
	for (int i = 0; i < base.Nodes.Count(); i++) {
		if (&base.Nodes[i] == node) return i;
	}
	return -1;
}

void compare_base(Pair &pair, const char *what)
{
	check_same(pair.cpp.House, cnc_base_house(pair.rust), what);
	check_same(pair.cpp.Nodes.Count(), cnc_base_node_count(pair.rust), what);
	for (int i = 0; i < pair.cpp.Nodes.Count(); i++) {
		check_same(pair.cpp.Nodes[i].Type, cnc_base_node_type(pair.rust, i),
		           what);
		check_same(pair.cpp.Nodes[i].Cell, cnc_base_node_cell(pair.rust, i),
		           what);
	}
}

void case_comparisons()
{
	case_index++;
	BaseNodeClass a(STRUCT_GAP, 10);
	BaseNodeClass same(STRUCT_GAP, 10);
	BaseNodeClass other(STRUCT_POWER, 10);
	BaseNodeClass other_cell(STRUCT_GAP, 11);

	check_same((int)(a == same), cnc_base_node_eq(STRUCT_GAP, 10, STRUCT_GAP, 10),
	           "eq");
	check_same((int)(a == other), cnc_base_node_eq(STRUCT_GAP, 10, STRUCT_POWER, 10),
	           "eq type");
	check_same((int)(a != same), cnc_base_node_ne(STRUCT_GAP, 10, STRUCT_GAP, 10),
	           "ne");
	check_same((int)(a != other_cell), cnc_base_node_ne(STRUCT_GAP, 10, STRUCT_GAP, 11),
	           "ne cell");
	check_same((int)(a > same), cnc_base_node_gt(STRUCT_GAP, 10, STRUCT_GAP, 10),
	           "gt");
	check_same((int)(a > other), cnc_base_node_gt(STRUCT_GAP, 10, STRUCT_POWER, 10),
	           "gt other");
}

void case_list()
{
	case_index++;
	reset_world();
	Pair pair;
	pair.cpp.Nodes.Add(BaseNodeClass(STRUCT_GAP, 100));
	pair.cpp.Nodes.Add(BaseNodeClass(STRUCT_POWER, 200));
	cnc_base_add_node(pair.rust, STRUCT_GAP, 100);
	cnc_base_add_node(pair.rust, STRUCT_POWER, 200);
	compare_base(pair, "list");

	check_same(pair.cpp.Nodes.Count(), cnc_base_node_count(pair.rust), "count");
	check_same(cpp_node_index(pair.cpp, pair.cpp.Get_Node((CELL)100)),
	           cnc_base_get_node_by_cell(pair.rust, 100), "cell node");
	check_same(cpp_node_index(pair.cpp, pair.cpp.Get_Node((CELL)101)),
	           cnc_base_get_node_by_cell(pair.rust, 101), "missing cell node");
	check_same(cpp_node_index(pair.cpp, pair.cpp.Get_Node(0)),
	           cnc_base_get_node_by_index(pair.rust, 0), "index zero");

	BaseNodeClass *by_index = pair.cpp.Get_Node(0);
	check_eq(0, cpp_node_index(pair.cpp, by_index), "cpp index zero");
}

void case_get_building()
{
	case_index++;
	reset_world();
	set_type(STRUCT_GAP, "GAP");
	set_type(STRUCT_POWER, "POWER");
	set_cell(100, RTTI_BUILDING, STRUCT_POWER);
	set_overlap(100, 0, RTTI_BUILDING, STRUCT_GAP);

	Pair pair;
	pair.cpp.Nodes.Add(BaseNodeClass(STRUCT_GAP, 100));
	cnc_base_add_node(pair.rust, STRUCT_GAP, 100);

	BuildingClass *cpp_building = pair.cpp.Get_Building(0);
	check_eq(cpp_building != NULL, true, "cpp finds overlapper");
	check_eq((int)cpp_building->Class->Type, cnc_base_get_building_type(pair.rust, 0),
	         "overlapper type");
	check_eq((long long)cpp_building->Coord,
	         (long long)cnc_base_get_building_coord(pair.rust, 0),
	         "overlapper coord");
	check_same((int)pair.cpp.Is_Built(0), cnc_base_is_built(pair.rust, 0),
	           "is built");

	// The cell building with the matching type is also found.
	set_cell(101, RTTI_BUILDING, STRUCT_GAP);
	pair.cpp.Nodes.Add(BaseNodeClass(STRUCT_GAP, 101));
	cnc_base_add_node(pair.rust, STRUCT_GAP, 101);
	check_eq((int)pair.cpp.Get_Building(1)->Class->Type,
	         cnc_base_get_building_type(pair.rust, 1), "cell building type");

	// A non-building rtti is ignored.
	set_cell(102, RTTI_UNIT, STRUCT_GAP);
	pair.cpp.Nodes.Add(BaseNodeClass(STRUCT_GAP, 102));
	cnc_base_add_node(pair.rust, STRUCT_GAP, 102);
	check_eq(pair.cpp.Get_Building(2) != 0,
	         cnc_base_get_building_type(pair.rust, 2) != -100, "rtti filter");
	check_eq(0, pair.cpp.Get_Building(2) != 0, "cpp rejects unit");
	check_eq(-100, cnc_base_get_building_type(pair.rust, 2), "rust rejects unit");
}

void case_is_node_and_next()
{
	case_index++;
	reset_world();
	set_type(STRUCT_GAP, "GAP");
	set_cell(100, RTTI_BUILDING, STRUCT_GAP);
	unsigned coord = coord_for_cell(100);

	Pair pair;
	pair.cpp.Nodes.Add(BaseNodeClass(STRUCT_GAP, 100));
	pair.cpp.Nodes.Add(BaseNodeClass(STRUCT_POWER, 200));
	cnc_base_add_node(pair.rust, STRUCT_GAP, 100);
	cnc_base_add_node(pair.rust, STRUCT_POWER, 200);

	BuildingClass building;
	BuildingTypeClass type;
	type.Type = STRUCT_GAP;
	building.Class = &type;
	building.Coord = coord;
	building.RTTI = RTTI_BUILDING;

	check_same((int)pair.cpp.Is_Node(&building),
	           cnc_base_is_node(pair.rust, RTTI_BUILDING, STRUCT_GAP, coord),
	           "is node");
	check_same(cpp_node_index(pair.cpp, pair.cpp.Get_Node(&building)),
	           cnc_base_get_node_by_building(pair.rust, RTTI_BUILDING, STRUCT_GAP,
	                                         coord),
	           "node by building");

	check_same(cpp_node_index(pair.cpp, pair.cpp.Next_Buildable(STRUCT_NONE)),
	           cnc_base_next_buildable(pair.rust, STRUCT_NONE), "next any");
	check_same(cpp_node_index(pair.cpp, pair.cpp.Next_Buildable(STRUCT_GAP)),
	           cnc_base_next_buildable(pair.rust, STRUCT_GAP), "next gap");
	check_same(cpp_node_index(pair.cpp, pair.cpp.Next_Buildable(STRUCT_POWER)),
	           cnc_base_next_buildable(pair.rust, STRUCT_POWER), "next power");
	check_same(cpp_node_index(pair.cpp, pair.cpp.Next_Buildable(STRUCT_CONST)),
	           cnc_base_next_buildable(pair.rust, STRUCT_CONST), "next missing");
}

void case_save_load()
{
	case_index++;
	reset_world();
	set_type(STRUCT_GAP, "GAP");
	Pair pair;
	pair.cpp.House = HOUSE_USSR;
	cnc_base_set_house(pair.rust, HOUSE_USSR);
	pair.cpp.Nodes.Add(BaseNodeClass(STRUCT_GAP, 100));
	pair.cpp.Nodes.Add(BaseNodeClass(STRUCT_POWER, 200));
	cnc_base_add_node(pair.rust, STRUCT_GAP, 100);
	cnc_base_add_node(pair.rust, STRUCT_POWER, 200);

	unsigned char cpp_buffer[4096];
	Pipe pipe;
	pipe.Buffer = cpp_buffer;
	pipe.Capacity = sizeof(cpp_buffer);
	pipe.Length = 0;
	check_eq(1, (int)pair.cpp.Save(pipe), "cpp save");
	unsigned char rust_buffer[4096];
	int rust_length = cnc_base_save(pair.rust, rust_buffer, sizeof(rust_buffer));
	check_eq(rust_length > 0, true, "rust save");
	check_eq((int)pipe.Length, rust_length, "same written length");

	BaseClass cpp_loaded;
	cpp_loaded.Init();
	void *rust_loaded = cnc_base_new();
	cnc_base_init(rust_loaded);

	Straw straw;
	straw.Buffer = cpp_buffer;
	straw.Length = pipe.Length;
	straw.Offset = 0;
	check_eq(1, (int)cpp_loaded.Load(straw), "cpp load");
	check_eq(1, cnc_base_load(rust_loaded, rust_buffer, rust_length), "rust load");
	check_same(cpp_loaded.House, cnc_base_house(rust_loaded), "loaded house");
	check_same(cpp_loaded.Nodes.Count(), cnc_base_node_count(rust_loaded),
	           "loaded count");
	for (int i = 0; i < cpp_loaded.Nodes.Count(); i++) {
		check_same(cpp_loaded.Nodes[i].Type, cnc_base_node_type(rust_loaded, i),
		           "loaded type");
		check_same(cpp_loaded.Nodes[i].Cell, cnc_base_node_cell(rust_loaded, i),
		           "loaded cell");
	}

	// A wrong size word is rejected by both.
	unsigned char bad[64] = {0};
	int wrong = 1234;
	std::memcpy(bad, &wrong, sizeof(wrong));
	BaseClass cpp_bad;
	cpp_bad.Init();
	void *rust_bad = cnc_base_new();
	cnc_base_init(rust_bad);
	Straw bad_straw;
	bad_straw.Buffer = bad;
	bad_straw.Length = sizeof(bad);
	bad_straw.Offset = 0;
	check_eq(0, (int)cpp_bad.Load(bad_straw), "cpp rejects wrong size");
	check_eq(0, cnc_base_load(rust_bad, bad, sizeof(bad)), "rust rejects wrong size");
	cnc_base_free(rust_bad);
	cnc_base_free(rust_loaded);
}

void case_read_ini()
{
	case_index++;
	reset_world();
	set_type(STRUCT_GAP, "GAP");
	set_type(STRUCT_POWER, "POWER");
	CNC_BaseCpp_Set_Player_House(HOUSE_USSR);
	cnc_base_set_player_house(HOUSE_USSR);
	ini_set("Base", "Player", "USSR");
	ini_set("Base", "Count", "2");
	ini_set("Base", "000", "GAP,100");
	ini_set("Base", "001", "POWER,200");

	Pair pair;
	CCINIClass cpp_ini;
	pair.cpp.Read_INI(cpp_ini);
	cnc_base_read_ini(pair.rust);
	compare_base(pair, "read ini");
	check_same(HOUSE_USSR, pair.cpp.House, "cpp house");
	check_same(HOUSE_USSR, cnc_base_house(pair.rust), "rust house");
	check_same(CNC_BaseCpp_Mono_Count(), cnc_base_mono_count(), "mono count");

	// No Player entry: the default is the local player's house.
	reset_world();
	CNC_BaseCpp_Set_Player_House(HOUSE_GERMANY);
	cnc_base_set_player_house(HOUSE_GERMANY);
	ini_set("Base", "Count", "0");
	Pair defaults;
	CCINIClass default_ini;
	defaults.cpp.Read_INI(default_ini);
	cnc_base_read_ini(defaults.rust);
	check_same(HOUSE_GERMANY, defaults.cpp.House, "cpp default house");
	check_same(HOUSE_GERMANY, cnc_base_house(defaults.rust), "rust default house");
}

void case_write_ini()
{
	case_index++;
	reset_world();
	set_type(STRUCT_GAP, "GAP");
	set_type(STRUCT_POWER, "POWER");
	ini_set("Base", "Player", "USSR");
	ini_set("Base", "Count", "9");
	ini_set("Base", "000", "GAP,100");

	Pair pair;
	pair.cpp.House = HOUSE_USSR;
	cnc_base_set_house(pair.rust, HOUSE_USSR);
	pair.cpp.Nodes.Add(BaseNodeClass(STRUCT_GAP, 100));
	pair.cpp.Nodes.Add(BaseNodeClass(STRUCT_POWER, 200));
	cnc_base_add_node(pair.rust, STRUCT_GAP, 100);
	cnc_base_add_node(pair.rust, STRUCT_POWER, 200);

	CCINIClass cpp_ini;
	pair.cpp.Write_INI(cpp_ini);
	cnc_base_write_ini(pair.rust);

	char cpp_buffer[128];
	char rust_buffer[128];
	check_eq(2, CNC_BaseCpp_Ini_Get_Int("Base", "Count", -1), "cpp count");
	check_eq(2, cnc_base_ini_get_int("Base", "Count", -1), "rust count");
	check_eq(CNC_BaseCpp_Ini_Get_String("Base", "000", cpp_buffer,
	                                    sizeof(cpp_buffer)) > 0,
	         cnc_base_ini_get_string("Base", "000", rust_buffer,
	                                 sizeof(rust_buffer)) > 0,
	         "entry written");
	check_text(cpp_buffer, rust_buffer, "entry text");
	check_eq(CNC_BaseCpp_Ini_Get_String("Base", "001", cpp_buffer,
	                                    sizeof(cpp_buffer)) > 0,
	         cnc_base_ini_get_string("Base", "001", rust_buffer,
	                                 sizeof(rust_buffer)) > 0,
	         "second entry written");
	check_text(cpp_buffer, rust_buffer, "second entry text");

	// HOUSE_NONE clears the section and writes nothing.
	reset_world();
	ini_set("Base", "Player", "USSR");
	Pair none;
	none.cpp.House = HOUSE_NONE;
	cnc_base_set_house(none.rust, HOUSE_NONE);
	CCINIClass none_ini;
	none.cpp.Write_INI(none_ini);
	cnc_base_write_ini(none.rust);
	check_eq(0, CNC_BaseCpp_Ini_Get_String("Base", "Player", cpp_buffer,
	                                       sizeof(cpp_buffer)),
	         "cpp clears player");
	check_eq(0, cnc_base_ini_get_string("Base", "Player", rust_buffer,
	                                    sizeof(rust_buffer)),
	         "rust clears player");
}

void case_ini_readers()
{
	case_index++;
	reset_world();
	set_type(STRUCT_GAP, "GAP");
	ini_set("S", "decimal", "42");
	ini_set("S", "padded", "  43");
	ini_set("S", "dollar", "$1F");
	ini_set("S", "suffix", "2Ah");
	ini_set("S", "spaces", "  hello  ");
	ini_set("S", "house", "USSR");

	CCINIClass cpp_ini;
	check_same(cpp_ini.Get_Int("S", "decimal", -1),
	           cnc_base_ini_get_int("S", "decimal", -1), "decimal");
	check_same(cpp_ini.Get_Int("S", "padded", -1),
	           cnc_base_ini_get_int("S", "padded", -1), "padded");
	check_same(cpp_ini.Get_Int("S", "dollar", -1),
	           cnc_base_ini_get_int("S", "dollar", -1), "dollar");
	check_same(cpp_ini.Get_Int("S", "suffix", -1),
	           cnc_base_ini_get_int("S", "suffix", -1), "suffix");
	check_same(cpp_ini.Get_Int("S", "missing", -7),
	           cnc_base_ini_get_int("S", "missing", -7), "missing");

	char cpp_buffer[128];
	char rust_buffer[128];
	cpp_ini.Get_String("S", "spaces", "", cpp_buffer, sizeof(cpp_buffer));
	cnc_base_ini_get_string("S", "spaces", rust_buffer, sizeof(rust_buffer));
	check_text(cpp_buffer, rust_buffer, "trimmed string");

	check_same(cpp_ini.Get_HousesType("S", "house", HOUSE_NONE),
	           cnc_base_ini_get_houses("S", "house", HOUSE_NONE), "house");
	check_same(cpp_ini.Get_HousesType("S", "missing", HOUSE_NONE),
	           cnc_base_ini_get_houses("S", "missing", HOUSE_NONE),
	           "missing house");
	check_same(CNC_BaseCpp_Building_From_Name("gap"),
	           cnc_base_building_from_name("gap"), "building name");
}

void case_init()
{
	case_index++;
	reset_world();
	Pair pair;
	pair.cpp.House = HOUSE_USSR;
	cnc_base_set_house(pair.rust, HOUSE_USSR);
	pair.cpp.Nodes.Add(BaseNodeClass(STRUCT_GAP, 100));
	cnc_base_add_node(pair.rust, STRUCT_GAP, 100);
	pair.cpp.Init();
	cnc_base_init(pair.rust);
	compare_base(pair, "init");
	check_eq(HOUSE_NONE, pair.cpp.House, "cpp init house");
	check_eq(HOUSE_NONE, cnc_base_house(pair.rust), "rust init house");
}

} // namespace

int main()
{
	case_comparisons();
	case_list();
	case_get_building();
	case_is_node_and_next();
	case_save_load();
	case_read_ini();
	case_write_ini();
	case_ini_readers();
	case_init();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
