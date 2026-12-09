// Differential test: `BaseClass` from TIBERIANDAWN/BASE.CPP vs the
// cpp2rust translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/base_td/`; the Rust side is `rust/cnc_base_td`. Both are
// driven with the same INI buffers, the same map cells, the same building and
// house type tables and the same save stream, and every observable -- the
// house, the node list, the lookup answers and the saved bytes -- is compared
// field by field.
//
// What is worth pinning, read off the shipped functions:
//
//   * `Read_INI` sets the *opposite* house of the human player and reads
//     `Count` then the `%03d` `BUILDING,COORD` entries;
//   * `Write_INI` erases the section, writes `Count` and the type table's
//     `IniName`;
//   * `Load`/`Save` write the class size, the house, the count and each node
//     in list order; a wrong size or a truncated stream fails;
//   * `Get_Building` checks the cell building and the three overlappers for
//     coordinate, `RTTI_BUILDING` and `Class->Type`;
//   * `Get_Node`/`Next_Buildable` match the type and coordinate, and
//     `STRUCT_NONE` walks the first un-built hole;
//   * the node `==`/`!=` compare `Type` and `Coord`, and `>` is
//     unconditionally true.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "base.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_base_td_new(void);
void cnc_base_td_destroy(void *base);
int cnc_base_td_sizeof(void);
int cnc_base_td_house(const void *base);
void cnc_base_td_set_house(void *base, int house);
void cnc_base_td_clear(void *base);
int cnc_base_td_node_count(const void *base);
int cnc_base_td_node_type(const void *base, int index);
unsigned cnc_base_td_node_coord(const void *base, int index);
int cnc_base_td_add_node(void *base, int kind, unsigned coord);
void cnc_base_td_read_ini(void *base, char *buffer);
void cnc_base_td_write_ini(void *base, char *buffer);
bool cnc_base_td_is_built(void *base, int index);
int cnc_base_td_building_id(void *base, int index);
bool cnc_base_td_is_node(void *base, void *building);
int cnc_base_td_node_index(void *base, void *building);
int cnc_base_td_next_buildable(void *base, int kind);
int cnc_base_td_save(void *base, unsigned char *buffer, int capacity);
bool cnc_base_td_load(void *base, unsigned char *buffer, int length);
void *cnc_base_td_building_new(int kind, unsigned coord, int id);
void cnc_base_td_building_destroy(void *building);
void *cnc_base_td_object_new(int rtti, unsigned coord);
void cnc_base_td_object_destroy(void *object);
void cnc_base_td_map_clear(void);
void cnc_base_td_map_set_building(int cell, void *building);
void cnc_base_td_map_set_overlapper(int cell, int slot, void *object);
void cnc_base_td_set_building_ini(int kind, const char *name);
const char *cnc_base_td_building_ini_name(int kind);
int cnc_base_td_building_from_name(const char *name);
void cnc_base_td_set_house_ini(int house, const char *name);
int cnc_base_td_house_from_name(const char *name);
int cnc_base_td_coord_cell(unsigned coord);
int cnc_base_td_node_eq(int, unsigned, int, unsigned);
int cnc_base_td_node_ne(int, unsigned, int, unsigned);
int cnc_base_td_node_gt(int, unsigned, int, unsigned);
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

const int BUFFER_SIZE = 4096;

void seed(char *buffer, const char *text)
{
	std::memset(buffer, 0, BUFFER_SIZE);
	std::memcpy(buffer, text, std::strlen(text));
}

const char *buffer_text(const char *buffer)
{
	return buffer;
}

// ---------------------------------------------------------------------------
// The same observation of one base on both sides.
// ---------------------------------------------------------------------------

struct Observation {
	int house;
	int count;
	int types[16];
	unsigned coords[16];
};

static Observation observe_cpp(BaseClass & base)
{
	Observation o;
	o.house = (int)base.House;
	o.count = base.Nodes.Count();
	for (int i = 0; i < o.count && i < 16; i++) {
		o.types[i] = (int)base.Nodes[i].Type;
		o.coords[i] = (unsigned)base.Nodes[i].Coord;
	}
	return o;
}

static Observation observe_rust(void * base)
{
	Observation o;
	o.house = cnc_base_td_house(base);
	o.count = cnc_base_td_node_count(base);
	for (int i = 0; i < o.count && i < 16; i++) {
		o.types[i] = cnc_base_td_node_type(base, i);
		o.coords[i] = cnc_base_td_node_coord(base, i);
	}
	return o;
}

static void check_observation(BaseClass & cpp, void * rust, const char *what)
{
	Observation a = observe_cpp(cpp);
	Observation b = observe_rust(rust);
	check_same(a.house, b.house, what);
	check_same(a.count, b.count, what);
	for (int i = 0; i < a.count && i < 16; i++) {
		check_same(a.types[i], b.types[i], what);
		check_same(a.coords[i], b.coords[i], what);
	}
}

// ---------------------------------------------------------------------------
// The save stream. The first word is each side's own `sizeof`, so it is
// compared against that side's size and then skipped; the rest is decoded
// field by field, because the node's three padding bytes are not observable.
// ---------------------------------------------------------------------------

struct Saved {
	int size_word;
	int house;
	int count;
	int types[16];
	unsigned coords[16];
};

static int read_i32(unsigned char const * p)
{
	int32_t value;
	std::memcpy(&value, p, 4);
	return value;
}

static unsigned read_u32(unsigned char const * p)
{
	uint32_t value;
	std::memcpy(&value, p, 4);
	return value;
}

static bool decode(unsigned char const * buffer, int length, Saved & saved)
{
	if (length < 9) {
		return false;
	}
	saved.size_word = read_i32(buffer);
	saved.house = (int)(signed char)buffer[4];
	saved.count = read_i32(buffer + 5);
	int offset = 9;
	if (saved.count < 0 || saved.count > 16) {
		return false;
	}
	if (offset + saved.count * 8 > length) {
		return false;
	}
	for (int i = 0; i < saved.count; i++) {
		saved.types[i] = (int)(signed char)buffer[offset];
		saved.coords[i] = read_u32(buffer + offset + 4);
		offset += 8;
	}
	return true;
}

static int cpp_save(BaseClass & base, unsigned char * buffer, int capacity)
{
	FileClass file;
	file.Data = buffer;
	file.DataSize = capacity;
	file.Length = 0;
	file.Position = 0;
	if (!base.Save(file)) {
		return -1;
	}
	return file.Length;
}

static bool cpp_load(BaseClass & base, unsigned char * buffer, int length)
{
	FileClass file;
	file.Data = buffer;
	file.DataSize = length;
	file.Length = length;
	file.Position = 0;
	return base.Load(file);
}

// ---------------------------------------------------------------------------
// Map and type-table fixtures.
// ---------------------------------------------------------------------------

static void clear_cpp_map(void)
{
	for (int i = 0; i < 4096; i++) {
		Map.Cells[i] = CellClass();
	}
}

static void set_cpp_cell(int cell, BuildingClass * building,
                         ObjectClass * o0, ObjectClass * o1, ObjectClass * o2)
{
	Map.Cells[cell].Building = building;
	Map.Cells[cell].Overlapper[0] = o0;
	Map.Cells[cell].Overlapper[1] = o1;
	Map.Cells[cell].Overlapper[2] = o2;
}

static void set_rust_cell(int cell, void * building,
                          void * o0, void * o1, void * o2)
{
	cnc_base_td_map_set_building(cell, building);
	cnc_base_td_map_set_overlapper(cell, 0, o0);
	cnc_base_td_map_set_overlapper(cell, 1, o1);
	cnc_base_td_map_set_overlapper(cell, 2, o2);
}

// ---------------------------------------------------------------------------
// Cases.
// ---------------------------------------------------------------------------

void case_enumerations(void)
{
	case_index++;
	check_eq(-1, (int)STRUCT_NONE, "STRUCT_NONE");
	check_eq(0, (int)STRUCT_WEAP, "STRUCT_WEAP");
	check_eq(12, (int)STRUCT_POWER, "STRUCT_POWER");
	check_eq(65, (int)STRUCT_COUNT, "STRUCT_COUNT");
	check_eq(-1, (int)HOUSE_NONE, "HOUSE_NONE");
	check_eq(0, (int)HOUSE_GOOD, "HOUSE_GOOD");
	check_eq(1, (int)HOUSE_BAD, "HOUSE_BAD");
	check_eq(7, (int)RTTI_BUILDING, "RTTI_BUILDING");

	const unsigned coords[] = {0, 0x100, 0x200, 0x04000000u, 0x04000100u,
	                           0x12345678u, 0xFFFFFFFFu};
	for (unsigned i = 0; i < sizeof(coords) / sizeof(coords[0]); i++) {
		check_same((int)Coord_Cell(coords[i]),
		           cnc_base_td_coord_cell(coords[i]), "Coord_Cell");
	}
}

void case_operators(void)
{
	case_index++;
	const int types[] = {-1, 0, 1, 5};
	const unsigned coords[] = {0, 0x100, 0x200};
	for (unsigned a = 0; a < 4; a++) {
		for (unsigned b = 0; b < 4; b++) {
			for (unsigned ca = 0; ca < 3; ca++) {
				for (unsigned cb = 0; cb < 3; cb++) {
					BaseNodeClass left;
					BaseNodeClass right;
					left.Type = (StructType)types[a];
					left.Coord = coords[ca];
					right.Type = (StructType)types[b];
					right.Coord = coords[cb];
					check_same(left == right,
					           cnc_base_td_node_eq(types[a], coords[ca],
					                               types[b], coords[cb]),
					           "operator ==");
					check_same(left != right,
					           cnc_base_td_node_ne(types[a], coords[ca],
					                               types[b], coords[cb]),
					           "operator !=");
					check_same(left > right,
					           cnc_base_td_node_gt(types[a], coords[ca],
					                               types[b], coords[cb]),
					           "operator >");
				}
			}
		}
	}
}

void case_read_ini(const char * text, int want_house)
{
	case_index++;
	BaseClass cpp;
	void * rust = cnc_base_td_new();
	char cpp_buffer[BUFFER_SIZE];
	char rust_buffer[BUFFER_SIZE];
	seed(cpp_buffer, text);
	seed(rust_buffer, text);
	cpp.Read_INI(cpp_buffer);
	cnc_base_td_read_ini(rust, rust_buffer);
	check_eq(want_house, (int)cpp.House, "Read_INI house");
	check_observation(cpp, rust, "Read_INI nodes");
	check_text(buffer_text(cpp_buffer), buffer_text(rust_buffer),
	           "Read_INI buffer");
	cnc_base_td_destroy(rust);
}

void case_write_ini(void)
{
	case_index++;
	BaseClass cpp;
	void * rust = cnc_base_td_new();
	cpp.House = HOUSE_BAD;
	cnc_base_td_set_house(rust, HOUSE_BAD);
	const int types[] = {STRUCT_WEAP, STRUCT_POWER, STRUCT_GTOWER};
	const unsigned coords[] = {1234, 5678, 9012};
	for (int i = 0; i < 3; i++) {
		BaseNodeClass node;
		node.Type = (StructType)types[i];
		node.Coord = coords[i];
		cpp.Nodes.Add(node);
		cnc_base_td_add_node(rust, types[i], coords[i]);
	}

	char cpp_buffer[BUFFER_SIZE];
	char rust_buffer[BUFFER_SIZE];
	seed(cpp_buffer, "[BASIC]\r\nPlayer=GoodGuy\r\n[Base]\r\nCount=9\r\n000=OLD,1\r\n");
	seed(rust_buffer, "[BASIC]\r\nPlayer=GoodGuy\r\n[Base]\r\nCount=9\r\n000=OLD,1\r\n");
	cpp.Write_INI(cpp_buffer);
	cnc_base_td_write_ini(rust, rust_buffer);
	check_text(buffer_text(cpp_buffer), buffer_text(rust_buffer),
	           "Write_INI buffer");

	// Both sides must read back what they wrote.
	BaseClass reloaded;
	reloaded.Read_INI(cpp_buffer);
	check_observation(cpp, rust, "Write_INI nodes");
	check_observation(reloaded, rust, "Write_INI round trip");
	cnc_base_td_destroy(rust);
}

void case_save_load(void)
{
	case_index++;
	BaseClass cpp;
	void * rust = cnc_base_td_new();
	cpp.House = HOUSE_BAD;
	cnc_base_td_set_house(rust, HOUSE_BAD);
	const int types[] = {STRUCT_WEAP, STRUCT_POWER};
	const unsigned coords[] = {1234, 5678};
	for (int i = 0; i < 2; i++) {
		BaseNodeClass node;
		node.Type = (StructType)types[i];
		node.Coord = coords[i];
		cpp.Nodes.Add(node);
		cnc_base_td_add_node(rust, types[i], coords[i]);
	}

	unsigned char cpp_buffer[BUFFER_SIZE];
	unsigned char rust_buffer[BUFFER_SIZE];
	int cpp_length = cpp_save(cpp, cpp_buffer, BUFFER_SIZE);
	int rust_length = cnc_base_td_save(rust, rust_buffer, BUFFER_SIZE);
	check_same(cpp_length, rust_length, "Save length");
	check_eq((long long)sizeof(BaseClass), (long long)read_i32(cpp_buffer),
	         "Save class size (cpp)");
	check_eq((long long)cnc_base_td_sizeof(), (long long)read_i32(rust_buffer),
	         "Save class size (rust)");

	Saved cpp_saved;
	Saved rust_saved;
	check_eq(1, decode(cpp_buffer, cpp_length, cpp_saved), "decode cpp");
	check_eq(1, decode(rust_buffer, rust_length, rust_saved), "decode rust");
	check_same(cpp_saved.house, rust_saved.house, "Save house");
	check_same(cpp_saved.count, rust_saved.count, "Save count");
	for (int i = 0; i < cpp_saved.count && i < 16; i++) {
		check_same(cpp_saved.types[i], rust_saved.types[i], "Save node type");
		check_same(cpp_saved.coords[i], rust_saved.coords[i], "Save node coord");
	}

	BaseClass cpp_loaded;
	void * rust_loaded = cnc_base_td_new();
	check_eq(1, cpp_load(cpp_loaded, cpp_buffer, cpp_length), "cpp load");
	check_eq(1, cnc_base_td_load(rust_loaded, rust_buffer, rust_length),
	         "rust load");
	check_observation(cpp, rust, "Save state");
	check_observation(cpp_loaded, rust_loaded, "Load state");

	// A wrong class size and a truncated stream both fail.
	cpp_buffer[0] ^= 0x01;
	rust_buffer[0] ^= 0x01;
	BaseClass cpp_bad;
	void * rust_bad = cnc_base_td_new();
	check_eq(0, cpp_load(cpp_bad, cpp_buffer, cpp_length), "cpp wrong size");
	check_eq(0, cnc_base_td_load(rust_bad, rust_buffer, rust_length),
	         "rust wrong size");
	unsigned char short_buffer[4] = {0, 0, 0, 0};
	check_eq(0, cpp_load(cpp_bad, short_buffer, 4), "cpp truncated");
	check_eq(0, cnc_base_td_load(rust_bad, short_buffer, 4), "rust truncated");

	cnc_base_td_destroy(rust);
	cnc_base_td_destroy(rust_loaded);
	cnc_base_td_destroy(rust_bad);
}

void case_get_building(void)
{
	case_index++;
	const unsigned coord = 0x100; // cell 1
	BaseClass cpp;
	void * rust = cnc_base_td_new();
	BaseNodeClass node;
	node.Type = STRUCT_WEAP;
	node.Coord = coord;
	cpp.Nodes.Add(node);
	cnc_base_td_add_node(rust, STRUCT_WEAP, coord);

	BuildingClass cpp_building;
	cpp_building.Coord = coord;
	cpp_building.Class = &BuildingTypes[STRUCT_WEAP];
	cpp_building.Id = 77;
	void * rust_building = cnc_base_td_building_new(STRUCT_WEAP, coord, 77);

	clear_cpp_map();
	cnc_base_td_map_clear();
	set_cpp_cell(1, &cpp_building, 0, 0, 0);
	set_rust_cell(1, rust_building, 0, 0, 0);
	check_same(cpp.Is_Built(0), cnc_base_td_is_built(rust, 0), "Is_Built cell");
	check_same(cpp.Get_Building(0)->Id, cnc_base_td_building_id(rust, 0),
	           "Get_Building cell");

	// The three overlapper slots are the fallback.
	set_cpp_cell(1, 0, &cpp_building, 0, 0);
	set_rust_cell(1, 0, rust_building, 0, 0);
	check_same(cpp.Get_Building(0)->Id, cnc_base_td_building_id(rust, 0),
	           "Get_Building overlapper 0");
	set_cpp_cell(1, 0, 0, &cpp_building, 0);
	set_rust_cell(1, 0, 0, rust_building, 0);
	check_same(cpp.Get_Building(0)->Id, cnc_base_td_building_id(rust, 0),
	           "Get_Building overlapper 1");
	set_cpp_cell(1, 0, 0, 0, &cpp_building);
	set_rust_cell(1, 0, 0, 0, rust_building);
	check_same(cpp.Get_Building(0)->Id, cnc_base_td_building_id(rust, 0),
	           "Get_Building overlapper 2");

	// A wrong coordinate, a wrong rtti and a wrong type all answer NULL.
	BuildingClass wrong_coord;
	wrong_coord.Coord = 0x200;
	wrong_coord.Class = &BuildingTypes[STRUCT_WEAP];
	wrong_coord.Id = 1;
	BuildingClass wrong_type;
	wrong_type.Coord = coord;
	wrong_type.Class = &BuildingTypes[STRUCT_POWER];
	wrong_type.Id = 2;
	ObjectClass wrong_rtti;
	wrong_rtti.Coord = coord;
	wrong_rtti.RTTI = RTTI_UNIT;

	void * rust_wrong_coord = cnc_base_td_building_new(STRUCT_WEAP, 0x200, 1);
	void * rust_wrong_type = cnc_base_td_building_new(STRUCT_POWER, coord, 2);
	void * rust_wrong_rtti = cnc_base_td_object_new(RTTI_UNIT, coord);

	set_cpp_cell(1, &wrong_coord, 0, 0, 0);
	set_rust_cell(1, rust_wrong_coord, 0, 0, 0);
	check_same(cpp.Get_Building(0) == 0, cnc_base_td_building_id(rust, 0) == -1,
	           "Get_Building wrong coord");
	set_cpp_cell(1, &wrong_type, 0, 0, 0);
	set_rust_cell(1, rust_wrong_type, 0, 0, 0);
	check_same(cpp.Get_Building(0) == 0, cnc_base_td_building_id(rust, 0) == -1,
	           "Get_Building wrong type");
	set_cpp_cell(1, 0, &wrong_rtti, 0, 0);
	set_rust_cell(1, 0, rust_wrong_rtti, 0, 0);
	check_same(cpp.Get_Building(0) == 0, cnc_base_td_building_id(rust, 0) == -1,
	           "Get_Building wrong rtti");

	clear_cpp_map();
	cnc_base_td_map_clear();
	cnc_base_td_building_destroy(rust_building);
	cnc_base_td_building_destroy(rust_wrong_coord);
	cnc_base_td_building_destroy(rust_wrong_type);
	cnc_base_td_object_destroy(rust_wrong_rtti);
	cnc_base_td_destroy(rust);
}

void case_get_node(void)
{
	case_index++;
	BaseClass cpp;
	void * rust = cnc_base_td_new();
	BaseNodeClass node;
	node.Type = STRUCT_POWER;
	node.Coord = 0x200;
	cpp.Nodes.Add(node);
	cnc_base_td_add_node(rust, STRUCT_POWER, 0x200);

	BuildingClass good;
	good.Coord = 0x200;
	good.Class = &BuildingTypes[STRUCT_POWER];
	good.Id = 5;
	BuildingClass wrong_coord;
	wrong_coord.Coord = 0x300;
	wrong_coord.Class = &BuildingTypes[STRUCT_POWER];
	wrong_coord.Id = 6;
	BuildingClass wrong_type;
	wrong_type.Coord = 0x200;
	wrong_type.Class = &BuildingTypes[STRUCT_WEAP];
	wrong_type.Id = 7;

	void * rust_good = cnc_base_td_building_new(STRUCT_POWER, 0x200, 5);
	void * rust_wrong_coord = cnc_base_td_building_new(STRUCT_POWER, 0x300, 6);
	void * rust_wrong_type = cnc_base_td_building_new(STRUCT_WEAP, 0x200, 7);

	check_same(cpp.Is_Node(&good), cnc_base_td_is_node(rust, rust_good),
	           "Is_Node good");
	check_same(cpp.Get_Node(&good) != 0, cnc_base_td_node_index(rust, rust_good) == 0,
	           "Get_Node good");
	check_same(cpp.Is_Node(&wrong_coord),
	           cnc_base_td_is_node(rust, rust_wrong_coord),
	           "Is_Node wrong coord");
	check_same(cpp.Get_Node(&wrong_coord) == 0,
	           cnc_base_td_node_index(rust, rust_wrong_coord) == -1,
	           "Get_Node wrong coord");
	check_same(cpp.Is_Node(&wrong_type),
	           cnc_base_td_is_node(rust, rust_wrong_type),
	           "Is_Node wrong type");
	check_same(cpp.Get_Node(&wrong_type) == 0,
	           cnc_base_td_node_index(rust, rust_wrong_type) == -1,
	           "Get_Node wrong type");

	cnc_base_td_building_destroy(rust_good);
	cnc_base_td_building_destroy(rust_wrong_coord);
	cnc_base_td_building_destroy(rust_wrong_type);
	cnc_base_td_destroy(rust);
}

void case_next_buildable(void)
{
	case_index++;
	BaseClass cpp;
	void * rust = cnc_base_td_new();
	const int types[] = {STRUCT_WEAP, STRUCT_WEAP, STRUCT_POWER};
	const unsigned coords[] = {0x100, 0x200, 0x300};
	for (int i = 0; i < 3; i++) {
		BaseNodeClass node;
		node.Type = (StructType)types[i];
		node.Coord = coords[i];
		cpp.Nodes.Add(node);
		cnc_base_td_add_node(rust, types[i], coords[i]);
	}

	BuildingClass built;
	built.Coord = 0x100;
	built.Class = &BuildingTypes[STRUCT_WEAP];
	built.Id = 1;
	void * rust_built = cnc_base_td_building_new(STRUCT_WEAP, 0x100, 1);
	clear_cpp_map();
	cnc_base_td_map_clear();
	set_cpp_cell(1, &built, 0, 0, 0);
	set_rust_cell(1, rust_built, 0, 0, 0);

	const int kinds[] = {STRUCT_NONE, STRUCT_WEAP, STRUCT_POWER, STRUCT_GTOWER};
	for (unsigned i = 0; i < sizeof(kinds) / sizeof(kinds[0]); i++) {
		BaseNodeClass * node = cpp.Next_Buildable((StructType)kinds[i]);
		int cpp_index = node ? (int)(node - &cpp.Nodes[0]) : -1;
		check_same(cpp_index, cnc_base_td_next_buildable(rust, kinds[i]),
		           "Next_Buildable");
	}

	BuildingClass second;
	second.Coord = 0x200;
	second.Class = &BuildingTypes[STRUCT_WEAP];
	second.Id = 2;
	BuildingClass third;
	third.Coord = 0x300;
	third.Class = &BuildingTypes[STRUCT_POWER];
	third.Id = 3;
	void * rust_second = cnc_base_td_building_new(STRUCT_WEAP, 0x200, 2);
	void * rust_third = cnc_base_td_building_new(STRUCT_POWER, 0x300, 3);
	set_cpp_cell(2, &second, 0, 0, 0);
	set_rust_cell(2, rust_second, 0, 0, 0);
	set_cpp_cell(3, &third, 0, 0, 0);
	set_rust_cell(3, rust_third, 0, 0, 0);
	check_same(cpp.Next_Buildable(STRUCT_NONE) == 0,
	           cnc_base_td_next_buildable(rust, STRUCT_NONE) == -1,
	           "Next_Buildable all built");

	clear_cpp_map();
	cnc_base_td_map_clear();
	cnc_base_td_building_destroy(rust_built);
	cnc_base_td_building_destroy(rust_second);
	cnc_base_td_building_destroy(rust_third);
	cnc_base_td_destroy(rust);
}

void case_names(void)
{
	case_index++;
	const char * names[] = {"WEAP", "weap", "NUKE", "GTWR", "MISS", "NOPE", ""};
	for (unsigned i = 0; i < sizeof(names) / sizeof(names[0]); i++) {
		check_same((int)BuildingTypeClass::From_Name(names[i]),
		           cnc_base_td_building_from_name(names[i]),
		           "BuildingTypeClass::From_Name");
	}
	const int types[] = {STRUCT_WEAP, STRUCT_POWER, STRUCT_GTOWER, STRUCT_MISSION};
	for (unsigned i = 0; i < sizeof(types) / sizeof(types[0]); i++) {
		check_text(BuildingTypeClass::As_Reference((StructType)types[i]).IniName,
		           cnc_base_td_building_ini_name(types[i]),
		           "BuildingTypeClass::IniName");
	}

	const char * houses[] = {"GoodGuy", "badguy", "Neutral", "Special",
	                         "Multi6", "Nope", ""};
	for (unsigned i = 0; i < sizeof(houses) / sizeof(houses[0]); i++) {
		check_same((int)HouseTypeClass::From_Name(houses[i]),
		           cnc_base_td_house_from_name(houses[i]),
		           "HouseTypeClass::From_Name");
	}
}

void case_set_tables(void)
{
	case_index++;
	// The harness may overwrite a slot; both sides must follow.
	cnc_base_td_set_building_ini(STRUCT_WEAP, "TESTWEAP");
	BuildingTypes[STRUCT_WEAP].IniName = "TESTWEAP";
	check_text(BuildingTypeClass::As_Reference(STRUCT_WEAP).IniName,
	           cnc_base_td_building_ini_name(STRUCT_WEAP),
	           "overwritten building name");
	check_same((int)BuildingTypeClass::From_Name("testweap"),
	           cnc_base_td_building_from_name("testweap"),
	           "overwritten building lookup");

	cnc_base_td_set_house_ini(HOUSE_GOOD, "TESTHOUSE");
	HouseTypes[HOUSE_GOOD].IniName = "TESTHOUSE";
	check_same((int)HouseTypeClass::From_Name("testhouse"),
	           cnc_base_td_house_from_name("testhouse"),
	           "overwritten house lookup");

	// Restore the shipped names for any later case.
	cnc_base_td_set_building_ini(STRUCT_WEAP, "WEAP");
	BuildingTypes[STRUCT_WEAP].IniName = "WEAP";
	cnc_base_td_set_house_ini(HOUSE_GOOD, "GoodGuy");
	HouseTypes[HOUSE_GOOD].IniName = "GoodGuy";
}

} // namespace

int main(void)
{
	case_enumerations();
	case_operators();
	case_read_ini(
		"[BASIC]\r\nPlayer=GoodGuy\r\n[Base]\r\nCount=3\r\n"
		"000=WEAP,1234\r\n001=NUKE,5678\r\n002=GTWR,9012\r\n",
		HOUSE_BAD);
	case_read_ini(
		"[BASIC]\r\nPlayer=BadGuy\r\n[Base]\r\nCount=1\r\n000=WEAP,42\r\n",
		HOUSE_GOOD);
	case_read_ini(
		"[BASIC]\r\nPlayer=Neutral\r\n[Base]\r\nCount=0\r\n",
		HOUSE_GOOD);
	case_write_ini();
	case_save_load();
	case_get_building();
	case_get_node();
	case_next_buildable();
	case_names();
	case_set_tables();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
