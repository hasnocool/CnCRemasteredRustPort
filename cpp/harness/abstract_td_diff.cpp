// Differential harness for the Tiberian Dawn `AbstractClass` unit.
//
// The C++ side is the shipped `ABSTRACT.CPP` compiled against the closure stub;
// the Rust side is `rust/cnc_abstract_td`. Both are driven with the same
// coordinates, targets, building fixtures and INI names, and every answer is
// checked against the shipped arithmetic and against the other side.
//
// What is pinned:
//   * `Distance` is the only C spelling of `Distance_Coord` in the tree -- the
//     `#ifdef NEVER` fallback beside the dead MASM pragma -- so its
//     `max + half-min` arithmetic and the signed 16-bit accessors are pinned.
//   * The building adjustment is `(Width + Height) * (0x100/4)` = 64 per icon,
//     with the shipped nine-entry tables and the `check_active` rule.
//   * `AbstractTypeClass`'s constructor copies nine INI bytes and forces the
//     ninth to NUL; `Set_Name` does the same.
//   * `RTTI_ABSTRACTTYPE` is 10 and `Get_Ownable` is 0xffff.
//   * `Delete_This` must leave the object's first word unchanged.

#include "abstract.h"

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_abstract_td_create(uint32_t coord);
void cnc_abstract_td_destroy(void *object);
int32_t cnc_abstract_td_distance_coord(void *object, uint32_t coord);
int32_t cnc_abstract_td_distance_cell(void *object, int16_t cell);
int32_t cnc_abstract_td_distance_object(void *object, void *other);
int32_t cnc_abstract_td_distance_target(void *object, uint16_t target);
uint32_t cnc_abstract_td_get_coord(void *object);
void cnc_abstract_td_set_coord(void *object, uint32_t coord);
uint32_t cnc_abstract_td_center_coord(void *object);
uint32_t cnc_abstract_td_target_coord(void *object);
int8_t cnc_abstract_td_owner(void *object);
uint8_t cnc_abstract_td_can_enter_cell(void *object, int16_t cell);
void cnc_abstract_td_ai(void *object);
void cnc_abstract_td_set_active(void *object);
int32_t cnc_abstract_td_is_active(void *object);
int32_t cnc_abstract_td_is_recently_created(void *object);
void cnc_abstract_td_delete_this(void *object);
uint32_t cnc_abstract_td_first_word(void *object);
void *cnc_abstract_td_type_create(int32_t name, const char *ini);
void cnc_abstract_td_type_destroy(void *object);
int32_t cnc_abstract_td_type_name(void *object);
void cnc_abstract_td_type_ini_name(void *object, uint8_t *out);
void cnc_abstract_td_type_set_name(void *object, const char *buf);
uint8_t cnc_abstract_td_type_what_am_i(void *object);
uint32_t cnc_abstract_td_type_coord_fixup(void *object, uint32_t coord);
int32_t cnc_abstract_td_type_full_name(void *object);
uint16_t cnc_abstract_td_type_get_ownable(void *object);
void cnc_abstract_td_world_reset(void);
void cnc_abstract_td_set_coord_target(int32_t slot, uint16_t target, uint32_t coord);
void cnc_abstract_td_set_building_target(
    int32_t slot, uint16_t target, int32_t active, int32_t size, uint32_t coord);
int32_t cnc_abstract_td_destruct_calls(void);
void cnc_abstract_td_destruct_reset(void);
}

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

int16_t cell_xy(uint32_t x, uint32_t y)
{
	return static_cast<int16_t>((y << 6) | x);
}

uint32_t cpp_first_word(const AbstractClass &object)
{
	return *reinterpret_cast<const uint32_t *>(&object);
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

void rust_world_reset()
{
	cnc_abstract_td_world_reset();
}

void rust_set_coord_target(int slot, TARGET target, COORDINATE coord)
{
	cnc_abstract_td_set_coord_target(slot, target, coord);
}

void rust_set_building_target(int slot, TARGET target, int active, int size, COORDINATE coord)
{
	cnc_abstract_td_set_building_target(slot, target, active, size, coord);
}

struct DistPair {
	AbstractClass cpp;
	void *rust;
	explicit DistPair(COORDINATE coord) : cpp(), rust(cnc_abstract_td_create(coord))
	{
		cpp.Coord = coord;
	}
	~DistPair() { cnc_abstract_td_destroy(rust); }
};

// --- the type class -------------------------------------------------------

void type_case(int name, const char *ini)
{
	case_index++;
	AbstractTypeClass cpp(name, ini);
	void *rust = cnc_abstract_td_type_create(name, ini);

	check_eq(cpp.Name, cnc_abstract_td_type_name(rust), "the type name agrees");

	uint8_t rust_ini[9];
	cnc_abstract_td_type_ini_name(rust, rust_ini);
	for (int i = 0; i < 9; i++) {
		checks++;
		if (static_cast<uint8_t>(cpp.IniName[i]) != rust_ini[i]) {
			failures++;
			std::printf("FAIL case %d: INI byte %d (C++ %d, Rust %d)\n",
				case_index, i,
				static_cast<int>(static_cast<uint8_t>(cpp.IniName[i])),
				static_cast<int>(rust_ini[i]));
		}
	}

	check_eq(static_cast<int>(cpp.What_Am_I()),
		static_cast<int>(cnc_abstract_td_type_what_am_i(rust)),
		"What_Am_I agrees");
	check_eq(10, static_cast<int>(cpp.What_Am_I()),
		"RTTI_ABSTRACTTYPE is the shipped 10");
	check_eq(static_cast<int>(cpp.Coord_Fixup(0xDEADBEEFu)),
		static_cast<int>(cnc_abstract_td_type_coord_fixup(rust, 0xDEADBEEFu)),
		"Coord_Fixup is the identity on both sides");
	check_eq(cpp.Full_Name(), cnc_abstract_td_type_full_name(rust),
		"Full_Name agrees");
	check_eq(static_cast<int>(cpp.Get_Ownable()),
		static_cast<int>(cnc_abstract_td_type_get_ownable(rust)),
		"Get_Ownable agrees");
	check_eq(0xFFFF, static_cast<int>(cpp.Get_Ownable()),
		"Get_Ownable is the shipped 0xffff");

	cnc_abstract_td_type_destroy(rust);
}

void set_name_case(int name, const char *initial, const char *renamed)
{
	case_index++;
	AbstractTypeClass cpp(name, initial);
	void *rust = cnc_abstract_td_type_create(name, initial);

	cpp.Set_Name(renamed);
	cnc_abstract_td_type_set_name(rust, renamed);

	uint8_t rust_ini[9];
	cnc_abstract_td_type_ini_name(rust, rust_ini);
	for (int i = 0; i < 9; i++) {
		checks++;
		if (static_cast<uint8_t>(cpp.IniName[i]) != rust_ini[i]) {
			failures++;
			std::printf("FAIL case %d: renamed INI byte %d (C++ %d, Rust %d)\n",
				case_index, i,
				static_cast<int>(static_cast<uint8_t>(cpp.IniName[i])),
				static_cast<int>(rust_ini[i]));
		}
	}

	cnc_abstract_td_type_destroy(rust);
}

// --- the base class -------------------------------------------------------

void base_virtuals_case(COORDINATE coord)
{
	case_index++;
	AbstractClass cpp;
	void *rust = cnc_abstract_td_create(coord);
	cpp.Coord = coord;
	// The shipped constructor writes only `Coord`; zero the fixture flags so
	// the hardware does not decide this comparison.
	cpp.IsActive = 0;
	cpp.IsRecentlyCreated = 0;
	cnc_abstract_td_set_coord(rust, coord);

	check_eq(static_cast<int>(cpp.Center_Coord()),
		static_cast<int>(cnc_abstract_td_center_coord(rust)),
		"Center_Coord agrees");
	check_eq(static_cast<int>(cpp.Target_Coord()),
		static_cast<int>(cnc_abstract_td_target_coord(rust)),
		"Target_Coord agrees");
	check_eq(static_cast<int>(cpp.Owner()),
		static_cast<int>(cnc_abstract_td_owner(rust)),
		"Owner agrees");
	check_eq(-1, static_cast<int>(cpp.Owner()),
		"the base owner is HOUSE_NONE");
	check_eq(static_cast<int>(cpp.Can_Enter_Cell(0)),
		static_cast<int>(cnc_abstract_td_can_enter_cell(rust, 0)),
		"Can_Enter_Cell agrees");
	check_eq(0, static_cast<int>(cpp.Can_Enter_Cell(0)),
		"the base answer is MOVE_OK");
	check_eq(static_cast<int>(cpp.IsActive),
		cnc_abstract_td_is_active(rust),
		"both start inactive");
	check_eq(static_cast<int>(cpp.IsRecentlyCreated),
		cnc_abstract_td_is_recently_created(rust),
		"both start not recently created");

	cpp.Set_Active();
	cnc_abstract_td_set_active(rust);
	check_eq(static_cast<int>(cpp.IsActive),
		cnc_abstract_td_is_active(rust),
		"Set_Active agrees");
	check_eq(static_cast<int>(cpp.IsRecentlyCreated),
		cnc_abstract_td_is_recently_created(rust),
		"Set_Active sets the recently-created flag");
	check_eq(1, cnc_abstract_td_is_active(rust), "Rust is active");
	check_eq(1, cnc_abstract_td_is_recently_created(rust),
		"Rust is recently created");

	cpp.AI();
	cnc_abstract_td_ai(rust);
	check_eq(static_cast<int>(cpp.Center_Coord()),
		static_cast<int>(cnc_abstract_td_center_coord(rust)),
		"AI leaves the centre coordinate alone");

	cnc_abstract_td_destroy(rust);
}

// --- distances ------------------------------------------------------------

void coord_distance_case(COORDINATE self, COORDINATE coord, int expected)
{
	case_index++;
	DistPair p(self);
	check_eq(expected, p.cpp.Distance(coord), "C++ coordinate distance");
	check_eq(expected, cnc_abstract_td_distance_coord(p.rust, coord),
		"Rust coordinate distance");
	check_eq(p.cpp.Distance(coord),
		cnc_abstract_td_distance_coord(p.rust, coord),
		"coordinate distance agrees");
}

void cell_distance_case(COORDINATE self, CELL cell, int expected)
{
	case_index++;
	DistPair p(self);
	check_eq(expected, p.cpp.Distance(cell), "C++ cell distance");
	check_eq(expected, cnc_abstract_td_distance_cell(p.rust, cell),
		"Rust cell distance");
	check_eq(p.cpp.Distance(cell),
		cnc_abstract_td_distance_cell(p.rust, cell),
		"cell distance agrees");
}

void object_distance_case(COORDINATE a, COORDINATE b, int expected)
{
	case_index++;
	DistPair p(a);
	DistPair q(b);
	check_eq(expected, p.cpp.Distance(&q.cpp), "C++ object distance");
	check_eq(expected, cnc_abstract_td_distance_object(p.rust, q.rust),
		"Rust object distance");
	check_eq(p.cpp.Distance(&q.cpp),
		cnc_abstract_td_distance_object(p.rust, q.rust),
		"object distance agrees");
}

void target_case(COORDINATE self, TARGET target, int expected_after_clamp)
{
	case_index++;
	DistPair p(self);
	check_eq(expected_after_clamp, p.cpp.Distance(target),
		"C++ target distance");
	check_eq(expected_after_clamp, cnc_abstract_td_distance_target(p.rust, target),
		"Rust target distance");
	check_eq(p.cpp.Distance(target),
		cnc_abstract_td_distance_target(p.rust, target),
		"target distance agrees");
}

} // namespace

int main(void)
{
	std::printf("==> the type constructor's nine INI bytes\n");
	{
		type_case(42, "ABC");
		type_case(1, "ABCDEFGHI");
		type_case(2, "ABCDEFGH");
		type_case(3, "");
		type_case(-7, "SHORT");
	}

	std::printf("==> Set_Name's nine-byte rule\n");
	{
		set_name_case(1, "INITIAL", "XYZ");
		set_name_case(2, "ABC", "ABCDEFGHI");
	}

	std::printf("==> the base class's one-line virtuals\n");
	{
		base_virtuals_case(xy(100, 200));
		base_virtuals_case(0);
	}

	std::printf("==> the coordinate distance (max + half-min)\n");
	{
		coord_distance_case(0, xy(100, 200), 250);
		coord_distance_case(0, xy(0xFFFF, 0), 1);
		coord_distance_case(0, 0, 0);
		coord_distance_case(xy(100, 200), 0, 250);
		coord_distance_case(xy(1000, 20), xy(3000, 7000), 7980);
		coord_distance_case(xy(10, 10), xy(13, 14), 5);
	}

	std::printf("==> the cell distance\n");
	{
		cell_distance_case(0, cell_xy(3, 4), 5);
		cell_distance_case(0, 0, 0);
		cell_distance_case(0, cell_xy(10, 20), 25);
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
		rust_world_reset();
		cpp_set_building_target(0, 7, 1, 8, xy(0, 1000));
		rust_set_building_target(0, 7, 1, 8, xy(0, 1000));
		DistPair p(0);
		check_eq(360, p.cpp.Distance(static_cast<TARGET>(7)),
			"BSIZE_55 subtracts (5+5)*64");
		check_eq(360, cnc_abstract_td_distance_target(p.rust, 7),
			"Rust agrees on BSIZE_55");
	}

	std::printf("==> every building size uses its shipped width and height\n");
	{
		// BDATA.CPP:4702-4717 and BDATA.CPP:4733-4748.
		static const int width[9] = {1, 2, 1, 2, 2, 3, 3, 4, 5};
		static const int height[9] = {1, 1, 2, 2, 3, 2, 3, 2, 5};
		for (int size = 0; size < 9; size++) {
			cpp_world_reset();
			rust_world_reset();
			cpp_set_building_target(0, 7, 1, size, xy(0, 1000));
			rust_set_building_target(0, 7, 1, size, xy(0, 1000));
			target_case(0, static_cast<TARGET>(7),
				1000 - (width[size] + height[size]) * 64);
		}
	}

	std::printf("==> the building adjustment clamps at zero\n");
	{
		case_index++;
		cpp_world_reset();
		rust_world_reset();
		cpp_set_building_target(0, 7, 1, 8, xy(0, 10));
		rust_set_building_target(0, 7, 1, 8, xy(0, 10));
		DistPair p(0);
		check_eq(0, p.cpp.Distance(static_cast<TARGET>(7)), "C++ clamps");
		check_eq(0, cnc_abstract_td_distance_target(p.rust, 7), "Rust clamps");
	}

	std::printf("==> an inactive building is invisible to As_Building\n");
	{
		case_index++;
		cpp_world_reset();
		rust_world_reset();
		cpp_set_building_target(0, 7, 0, 8, xy(0, 10));
		rust_set_building_target(0, 7, 0, 8, xy(0, 10));
		DistPair p(0);
		check_eq(10, p.cpp.Distance(static_cast<TARGET>(7)),
			"C++ keeps the plain distance");
		check_eq(10, cnc_abstract_td_distance_target(p.rust, 7),
			"Rust keeps the plain distance");
	}

	std::printf("==> a coordinate target gets no building adjustment\n");
	{
		case_index++;
		cpp_world_reset();
		rust_world_reset();
		cpp_set_coord_target(0, 9, xy(100, 200));
		rust_set_coord_target(0, 9, xy(100, 200));
		target_case(0, static_cast<TARGET>(9), 250);
	}

	std::printf("==> an unregistered target reads coordinate zero\n");
	{
		case_index++;
		cpp_world_reset();
		rust_world_reset();
		target_case(0, static_cast<TARGET>(1234), 0);
	}

	std::printf("==> Delete_This restores the first word\n");
	{
		case_index++;
		CNC_AbstractCpp_Destruct_Reset();
		cnc_abstract_td_destruct_reset();

		AbstractClass cpp;
		cpp.Coord = 0x11223344u;
		void *rust = cnc_abstract_td_create(0x11223344u);

		uint32_t cpp_before = cpp_first_word(cpp);
		uint32_t rust_before = cnc_abstract_td_first_word(rust);

		cpp.Delete_This();
		cnc_abstract_td_delete_this(rust);

		check_eq(static_cast<int>(cpp_before), static_cast<int>(cpp_first_word(cpp)),
			"C++ restores its first word");
		check_eq(static_cast<int>(rust_before), static_cast<int>(cnc_abstract_td_first_word(rust)),
			"Rust restores its first word");
		check_eq(1, CNC_AbstractCpp_Destruct_Calls(), "C++ ran one closure destructor");
		check_eq(1, cnc_abstract_td_destruct_calls(), "Rust ran one closure destructor");

		// The shipped hack exists so virtual calls still work afterwards.
		check_eq(0x11223344, static_cast<int>(cpp.Center_Coord()),
			"C++ still dispatches after the restore");
		check_eq(0x11223344, static_cast<int>(cnc_abstract_td_center_coord(rust)),
			"Rust still reads the centre coordinate");

		cnc_abstract_td_destroy(rust);
		cnc_abstract_td_destruct_reset();
		CNC_AbstractCpp_Destruct_Reset();
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
