// Differential harness for the Red Alert `AbstractClass` unit.
//
// The C++ side is the shipped `REDALERT/ABSTRACT.CPP` compiled against the
// closure stub; the Rust side is `rust/cnc_abstract`. Both are driven with the
// same coordinates, targets, building fixtures and INI names, and every answer
// is checked against the shipped arithmetic and against the other side.
//
// What is pinned:
//   * `Distance` is the shipped `COORD.CPP:121-133` body: unsigned 16-bit
//     lepton accessors, so `Distance(0, (0xFFFF,0))` is 65535 in Red Alert.
//   * The building adjustment is `(Width + Height) * (0x100/4)` = 64 per icon,
//     with the shipped nine-entry tables, `Height`'s `bib=false` default and
//     the `check_active` rule.
//   * `AbstractTypeClass`'s constructor copies 24 INI bytes and forces the
//     last to NUL; `Set_Name` does the same.
//   * `RTTI` is the stored member (Red Alert has no `RTTI_ABSTRACTTYPE`) and
//     `Get_Ownable` is the 0xFFFFF house union.
//   * `Build_Target` puts the RTTI in the high byte and the ID in the low 24
//     bits.

#include "abstract.h"

#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_abstract_create(uint8_t rtti, int32_t id, uint32_t coord);
void cnc_abstract_destroy(void *object);
int32_t cnc_abstract_distance_coord(void *object, uint32_t coord);
int32_t cnc_abstract_distance_object(void *object, void *other);
int32_t cnc_abstract_distance_target(void *object, int32_t target);
uint32_t cnc_abstract_get_coord(void *object);
void cnc_abstract_set_coord(void *object, uint32_t coord);
uint32_t cnc_abstract_center_coord(void *object);
uint32_t cnc_abstract_target_coord(void *object);
int8_t cnc_abstract_owner(void *object);
uint8_t cnc_abstract_can_enter_cell(void *object, int16_t cell);
void cnc_abstract_ai(void *object);
void cnc_abstract_set_active(void *object);
int32_t cnc_abstract_is_active(void *object);
int32_t cnc_abstract_is_recently_created(void *object);
int32_t cnc_abstract_as_target(void *object);
uint8_t cnc_abstract_what_am_i(void *object);
int32_t cnc_abstract_get_height(void *object);
void *cnc_abstract_type_create(uint8_t rtti, int32_t id, int32_t name, const char *ini);
void cnc_abstract_type_destroy(void *object);
uint8_t cnc_abstract_type_rtti(void *object);
int32_t cnc_abstract_type_id(void *object);
int32_t cnc_abstract_type_full_name_field(void *object);
void cnc_abstract_type_ini_name(void *object, uint8_t *out);
void cnc_abstract_type_set_name(void *object, const char *buf);
uint8_t cnc_abstract_type_what_am_i(void *object);
int32_t cnc_abstract_type_as_target(void *object);
uint32_t cnc_abstract_type_coord_fixup(void *object, uint32_t coord);
int32_t cnc_abstract_type_full_name(void *object);
int32_t cnc_abstract_type_get_ownable(void *object);
void cnc_abstract_world_reset(void);
void cnc_abstract_set_coord_target(int32_t slot, int32_t target, uint32_t coord);
void cnc_abstract_set_building_target(
    int32_t slot, int32_t target, int32_t active, int32_t size, uint32_t coord);
}

// --- the compiled C++ layout ----------------------------------------------
//
// The Rust side keeps the de-virtualised layout deliberately (the ABI waiver
// in docs/testing/TEST_WAIVERS.md): no vptr, `IsActive`/`IsRecentlyCreated`
// widened to whole words. Nothing overlays one side's memory onto the other --
// every Rust answer crosses as an `extern "C"` call on an opaque pointer
// above -- so what must hold is this compiled C++ layout itself. These asserts
// turn any drift into a compile error instead of silent divergence. The
// classes are polymorphic, so `offsetof` is formally on non-standard-layout
// types; that is the point being pinned.
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Winvalid-offsetof"
static_assert(offsetof(AbstractClass, RTTI) == sizeof(void *),
	"the shipped vptr slot moved: ABSTRACT.H:91 keeps AbstractClass virtual");
static_assert(offsetof(AbstractClass, ID) == sizeof(void *) + 4,
	"ID is not the shipped second member");
static_assert(offsetof(AbstractClass, Coord) == sizeof(void *) + 8,
	"Coord is not the shipped third member");
static_assert(offsetof(AbstractClass, Height) == sizeof(void *) + 12,
	"Height is not the shipped fourth member");
static_assert(offsetof(AbstractClass, Height) + 4 == sizeof(void *) + 16,
	"the flag word does not follow Height");
static_assert(sizeof(AbstractClass) == sizeof(void *) + 24,
	"AbstractClass is not the shipped vptr + RTTI/ID/Coord/Height/flags shape");
static_assert(offsetof(AbstractTypeClass, RTTI) == sizeof(void *),
	"the type class's shipped vptr slot moved");
static_assert(offsetof(AbstractTypeClass, ID) == sizeof(void *) + 4,
	"the type ID is not the shipped second member");
static_assert(offsetof(AbstractTypeClass, IniName) == sizeof(void *) + 8,
	"IniName is not the shipped third member");
static_assert(offsetof(AbstractTypeClass, FullName) == sizeof(void *) + 32,
	"FullName is not the shipped fourth member");
static_assert(sizeof(AbstractTypeClass) == sizeof(void *) + 40,
	"AbstractTypeClass is not the shipped vptr + RTTI/ID/IniName/FullName shape");
constexpr std::size_t kFlagWordOffset = offsetof(AbstractClass, Height) + 4;
#pragma clang diagnostic pop

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void check_eq(int expected, int actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %d, got %d)\n",
			case_index, what, expected, actual);
	}
}

uint32_t xy(uint32_t x, uint32_t y)
{
	return (y << 16) | (x & 0xFFFFu);
}

void cpp_world_reset()
{
	CNC_AbstractCpp_World_Reset();
}

void cpp_set_coord_target(int slot, TARGET target, COORDINATE coord)
{
	CNC_AbstractCpp_Set_Coord_Target(slot, target, coord);
}

void cpp_set_building_target(int slot, TARGET target, int active, int size, COORDINATE coord)
{
	CNC_AbstractCpp_Set_Building_Target(slot, target, active, size, coord);
}

struct DistPair {
	AbstractClass cpp;
	void *rust;
	explicit DistPair(COORDINATE coord) : cpp(RTTI_UNITTYPE, 0), rust(cnc_abstract_create(RTTI_UNITTYPE, 0, coord))
	{
		cpp.Coord = coord;
		cpp.Height = 0;
		cpp.IsActive = 0;
		cpp.IsRecentlyCreated = 0;
	}
	~DistPair() { cnc_abstract_destroy(rust); }
};

// --- the type class -------------------------------------------------------

void type_case(bool with_strings, RTTIType rtti, int id, int name, const char *ini)
{
	case_index++;
	AbstractTypeClass cpp(rtti, id, name, ini);
	void *rust = cnc_abstract_type_create(rtti, id, name, ini);

	check_eq(static_cast<int>(cpp.RTTI), cnc_abstract_type_rtti(rust), "the type RTTI agrees");
	check_eq(cpp.ID, cnc_abstract_type_id(rust), "the type ID agrees");
	check_eq(cpp.FullName, cnc_abstract_type_full_name_field(rust),
		"the type FullName agrees");
	check_eq(static_cast<int>(cpp.What_Am_I()), cnc_abstract_type_what_am_i(rust),
		"What_Am_I agrees");
	check_eq(static_cast<int>(cpp.As_Target()), cnc_abstract_type_as_target(rust),
		"As_Target agrees");
	check_eq(static_cast<int>(cpp.As_Target()), (static_cast<int>(rtti) << 24) | (id & 0xFFFFFF),
		"As_Target is the shipped exponent/mantissa split");
	check_eq(cpp.Coord_Fixup(0xDEADBEEFu), cnc_abstract_type_coord_fixup(rust, 0xDEADBEEFu),
		"Coord_Fixup agrees");
	check_eq(cpp.Coord_Fixup(0xDEADBEEFu), 0xDEADBEEFu,
		"Coord_Fixup is the identity");
	check_eq(cpp.Full_Name(), cnc_abstract_type_full_name(rust), "Full_Name agrees");
	check_eq(cpp.Get_Ownable(), cnc_abstract_type_get_ownable(rust), "Get_Ownable agrees");
	check_eq(0xFFFFF, cpp.Get_Ownable(),
		"Get_Ownable is the shipped HOUSEF_ALLIES|SOVIET|OTHERS union");

	if (with_strings) {
		check_eq(0, std::strcmp(cpp.Name(), cpp.IniName), "the type name is IniName");
	}

	uint8_t rust_ini[24];
	cnc_abstract_type_ini_name(rust, rust_ini);
	for (int i = 0; i < 24; i++) {
		checks++;
		if (static_cast<uint8_t>(cpp.IniName[i]) != rust_ini[i]) {
			failures++;
			std::printf("FAIL case %d: INI byte %d (C++ %d, Rust %d)\n",
				case_index, i,
				static_cast<int>(static_cast<uint8_t>(cpp.IniName[i])),
				static_cast<int>(rust_ini[i]));
		}
	}

	cnc_abstract_type_destroy(rust);
}

void set_name_case(RTTIType rtti, int id, const char *initial, const char *renamed)
{
	case_index++;
	AbstractTypeClass cpp(rtti, id, 0, initial);
	void *rust = cnc_abstract_type_create(rtti, id, 0, initial);

	cpp.Set_Name(renamed);
	cnc_abstract_type_set_name(rust, renamed);

	uint8_t rust_ini[24];
	cnc_abstract_type_ini_name(rust, rust_ini);
	for (int i = 0; i < 24; i++) {
		checks++;
		if (static_cast<uint8_t>(cpp.IniName[i]) != rust_ini[i]) {
			failures++;
			std::printf("FAIL case %d: renamed INI byte %d (C++ %d, Rust %d)\n",
				case_index, i,
				static_cast<int>(static_cast<uint8_t>(cpp.IniName[i])),
				static_cast<int>(rust_ini[i]));
		}
	}

	cnc_abstract_type_destroy(rust);
}

// --- the base class -------------------------------------------------------

void base_virtuals_case(RTTIType rtti, int id, COORDINATE coord)
{
	case_index++;
	AbstractClass cpp(rtti, id);
	void *rust = cnc_abstract_create(rtti, id, coord);

	check_eq(0xFFFFFFFF, static_cast<int>(cpp.Coord),
		"the shipped constructor writes Coord = 0xFFFFFFFF");
	check_eq(0, cpp.Height, "the shipped constructor writes Height = 0");
	check_eq(0, cnc_abstract_get_height(rust), "Rust starts at Height 0");

	cpp.Coord = coord;
	cnc_abstract_set_coord(rust, coord);
	cpp.Height = 0;
	cpp.IsActive = 0;
	cpp.IsRecentlyCreated = 0;

	check_eq(static_cast<int>(cpp.RTTI), static_cast<int>(cnc_abstract_what_am_i(rust)),
		"What_Am_I is the stored RTTI");
	check_eq(static_cast<int>(cpp.As_Target()), cnc_abstract_as_target(rust),
		"As_Target agrees");
	check_eq(static_cast<int>(cpp.Center_Coord()),
		static_cast<int>(cnc_abstract_center_coord(rust)),
		"Center_Coord agrees");
	check_eq(static_cast<int>(cpp.Target_Coord()),
		static_cast<int>(cnc_abstract_target_coord(rust)),
		"Target_Coord agrees");
	check_eq(static_cast<int>(cpp.Owner()), static_cast<int>(cnc_abstract_owner(rust)),
		"Owner agrees");
	check_eq(-1, static_cast<int>(cpp.Owner()), "the base owner is HOUSE_NONE");
	check_eq(static_cast<int>(cpp.Can_Enter_Cell(0)),
		static_cast<int>(cnc_abstract_can_enter_cell(rust, 0)),
		"Can_Enter_Cell agrees");
	check_eq(0, static_cast<int>(cpp.Can_Enter_Cell(0)), "the base answer is MOVE_OK");
	check_eq(0, std::strcmp(cpp.Name(), ""), "the base name is the empty string");
	check_eq(static_cast<int>(cpp.IsActive), cnc_abstract_is_active(rust),
		"both start inactive");
	check_eq(static_cast<int>(cpp.IsRecentlyCreated),
		cnc_abstract_is_recently_created(rust),
		"both start not recently created");

	cpp.Set_Active();
	cnc_abstract_set_active(rust);
	check_eq(static_cast<int>(cpp.IsActive), cnc_abstract_is_active(rust),
		"Set_Active agrees");
	check_eq(static_cast<int>(cpp.IsRecentlyCreated),
		cnc_abstract_is_recently_created(rust),
		"Set_Active sets the recently-created flag");
	check_eq(1, cnc_abstract_is_active(rust), "Rust is active");
	check_eq(1, cnc_abstract_is_recently_created(rust), "Rust is recently created");

	cpp.AI();
	cnc_abstract_ai(rust);
	check_eq(static_cast<int>(cpp.Center_Coord()),
		static_cast<int>(cnc_abstract_center_coord(rust)),
		"AI leaves the centre coordinate alone");

	cnc_abstract_destroy(rust);
}

// --- distances ------------------------------------------------------------

void coord_distance_case(COORDINATE self, COORDINATE coord, int expected)
{
	case_index++;
	DistPair p(self);
	check_eq(expected, p.cpp.Distance(coord), "C++ coordinate distance");
	check_eq(expected, cnc_abstract_distance_coord(p.rust, coord), "Rust coordinate distance");
	check_eq(p.cpp.Distance(coord), cnc_abstract_distance_coord(p.rust, coord),
		"coordinate distance agrees");
}

void object_distance_case(COORDINATE a, COORDINATE b, int expected)
{
	case_index++;
	DistPair p(a);
	DistPair q(b);
	check_eq(expected, p.cpp.Distance(&q.cpp), "C++ object distance");
	check_eq(expected, cnc_abstract_distance_object(p.rust, q.rust), "Rust object distance");
	check_eq(p.cpp.Distance(&q.cpp), cnc_abstract_distance_object(p.rust, q.rust),
		"object distance agrees");
}

void target_case(COORDINATE self, TARGET target, int expected_after_clamp)
{
	case_index++;
	DistPair p(self);
	check_eq(expected_after_clamp, p.cpp.Distance(target), "C++ target distance");
	check_eq(expected_after_clamp, cnc_abstract_distance_target(p.rust, target),
		"Rust target distance");
	check_eq(p.cpp.Distance(target), cnc_abstract_distance_target(p.rust, target),
		"target distance agrees");
}

} // namespace

int main(void)
{
	std::printf("==> the compiled C++ layout and the shipped one-bit flags\n");
	{
		case_index++;
		AbstractClass probe(RTTI_UNITTYPE, 0);
		probe.IsActive = 1;
		probe.IsRecentlyCreated = 1;
		unsigned flags = 0;
		std::memcpy(&flags,
			reinterpret_cast<const char *>(&probe) + kFlagWordOffset,
			sizeof flags);
		check_eq(3, static_cast<int>(flags & 3u),
			"the shipped flags share one 32-bit word right after Height");
		unsigned ones = 0xFFFFFFFFu;
		std::memcpy(reinterpret_cast<char *>(&probe) + kFlagWordOffset,
			&ones, sizeof ones);
		check_eq(1, static_cast<int>(probe.IsActive),
			"IsActive is one shipped bit");
		check_eq(1, static_cast<int>(probe.IsRecentlyCreated),
			"IsRecentlyCreated is one shipped bit");
	}

	std::printf("==> the type constructor's twenty-four INI bytes\n");
	{
		type_case(true, RTTI_UNITTYPE, 42, 42, "ABC");
		type_case(true, RTTI_UNITTYPE, 1, 1, "ABCDEFGHIJKLMNOPQRSTUVWX");
		type_case(true, RTTI_UNITTYPE, 2, 2, "ABCDEFGHIJKLMNOPQRSTUVWXYZ");
		type_case(true, RTTI_UNITTYPE, 3, 3, "");
		type_case(true, RTTI_BUILDINGTYPE, -7, -7, "SHORT");
	}

	std::printf("==> Set_Name's twenty-four-byte rule\n");
	{
		set_name_case(RTTI_UNITTYPE, 1, "INITIAL", "XYZ");
		set_name_case(RTTI_UNITTYPE, 2, "ABC", "ABCDEFGHIJKLMNOPQRSTUVWXYZ");
	}

	std::printf("==> the base class's one-line virtuals\n");
	{
		base_virtuals_case(RTTI_UNITTYPE, 3, xy(100, 200));
		base_virtuals_case(RTTI_BUILDINGTYPE, 0, 0);
	}

	std::printf("==> the coordinate distance (max + half-min, unsigned leptons)\n");
	{
		coord_distance_case(0, xy(100, 200), 250);
		coord_distance_case(0, xy(0xFFFF, 0), 65535);
		coord_distance_case(0, 0, 0);
		coord_distance_case(xy(100, 200), 0, 250);
		coord_distance_case(xy(1000, 20), xy(3000, 7000), 7980);
		coord_distance_case(xy(10, 10), xy(13, 14), 5);
	}

	std::printf("==> the object distance\n");
	{
		object_distance_case(0, xy(100, 200), 250);
		object_distance_case(xy(100, 200), 0, 250);
	}

	std::printf("==> an active building subtracts the shipped radius\n");
	{
		case_index++;
		cpp_world_reset();
		cnc_abstract_world_reset();
		cpp_set_building_target(0, 7, 1, 8, xy(0, 1000));
		cnc_abstract_set_building_target(0, 7, 1, 8, xy(0, 1000));
		DistPair p(0);
		check_eq(360, p.cpp.Distance(static_cast<TARGET>(7)),
			"BSIZE_55 subtracts (5+5)*64");
		check_eq(360, cnc_abstract_distance_target(p.rust, 7),
			"Rust agrees on BSIZE_55");
	}

	std::printf("==> every building size uses its shipped width and height\n");
	{
		// BDATA.CPP:3528-3542 and BDATA.CPP:3560-3571.
		static const int width[9] = {1, 2, 1, 2, 2, 3, 3, 4, 5};
		static const int height[9] = {1, 1, 2, 2, 3, 2, 3, 2, 5};
		for (int size = 0; size < 9; size++) {
			cpp_world_reset();
			cnc_abstract_world_reset();
			cpp_set_building_target(0, 7, 1, size, xy(0, 1000));
			cnc_abstract_set_building_target(0, 7, 1, size, xy(0, 1000));
			target_case(0, static_cast<TARGET>(7),
				1000 - (width[size] + height[size]) * 64);
		}
	}

	std::printf("==> the building adjustment clamps at zero\n");
	{
		case_index++;
		cpp_world_reset();
		cnc_abstract_world_reset();
		cpp_set_building_target(0, 7, 1, 8, xy(0, 10));
		cnc_abstract_set_building_target(0, 7, 1, 8, xy(0, 10));
		DistPair p(0);
		check_eq(0, p.cpp.Distance(static_cast<TARGET>(7)), "C++ clamps");
		check_eq(0, cnc_abstract_distance_target(p.rust, 7), "Rust clamps");
	}

	std::printf("==> an inactive building is invisible to As_Building\n");
	{
		case_index++;
		cpp_world_reset();
		cnc_abstract_world_reset();
		cpp_set_building_target(0, 7, 0, 8, xy(0, 10));
		cnc_abstract_set_building_target(0, 7, 0, 8, xy(0, 10));
		DistPair p(0);
		check_eq(10, p.cpp.Distance(static_cast<TARGET>(7)),
			"C++ keeps the plain distance");
		check_eq(10, cnc_abstract_distance_target(p.rust, 7),
			"Rust keeps the plain distance");
	}

	std::printf("==> a coordinate target gets no building adjustment\n");
	{
		case_index++;
		cpp_world_reset();
		cnc_abstract_world_reset();
		cpp_set_coord_target(0, 9, xy(100, 200));
		cnc_abstract_set_coord_target(0, 9, xy(100, 200));
		target_case(0, static_cast<TARGET>(9), 250);
	}

	std::printf("==> an unregistered target reads coordinate zero\n");
	{
		case_index++;
		cpp_world_reset();
		cnc_abstract_world_reset();
		target_case(0, static_cast<TARGET>(1234), 0);
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
