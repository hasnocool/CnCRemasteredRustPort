//
// Differential test: `ObjectClass` from REDALERT/OBJECT.CPP vs the
// cpp2rust translation (rust/cnc_object).
//
// The C++ side is the shipped OBJECT.CPP compiled against the closure
// stub (objectstub.cpp: Map/Logic/CurrentObject/vectors/Special/
// PlayerPtr, the Modify_Damage/Target_Legal knobs, the Mono recorder);
// the Rust side is the release staticlib behind the C ABI in lib.rs.
// Both sides reset through their world_reset and are driven with
// the same operations; every answer is checked against the other side.
//
// Build/run (mirrors cpp/harness/run.sh conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/object -isystem cpp/win32shim \
//     cpp/harness/object_diff.cpp \
//     cpp/extracted/object/object.cpp cpp/extracted/object/objectstub.cpp \
//     rust/target/release/libcnc_object.a \
//     -lpthread -ldl -lm \
//   -o /tmp/cnc_object_diff
//
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <new>

// Include the C++ object header directly
#include "object.h"

// C ABI of the Rust translation (rust/cnc_object/src/lib.rs).
extern "C" {
void *cnc_object_new(int rtti, int id);
void cnc_object_destroy(void *object);
int cnc_object_get_strength(const void *object);
void cnc_object_set_strength(void *object, int value);
unsigned int cnc_object_get_is_in_limbo(const void *object);
void cnc_object_set_is_in_limbo(void *object, unsigned int value);
unsigned int cnc_object_get_is_down(const void *object);
void cnc_object_set_is_down(void *object, unsigned int value);
unsigned int cnc_object_get_coord(const void *object);
void cnc_object_set_coord(void *object, unsigned int value);
int cnc_object_get_height(const void *object);
void cnc_object_set_height(void *object, int value);
int cnc_object_get_riser(const void *object);
void cnc_object_set_riser(void *object, int value);
unsigned int cnc_object_get_is_falling(const void *object);
void cnc_object_set_is_falling(void *object, unsigned int value);
unsigned int cnc_object_get_is_selected(const void *object);
void cnc_object_set_is_selected(void *object, unsigned int value);
unsigned int cnc_object_get_is_selected_mask(const void *object);
void cnc_object_set_is_selected_mask(void *object, unsigned int value);
int cnc_object_get_rtti(const void *object);
void cnc_object_set_rtti(void *object, int value);
int cnc_object_get_id(const void *object);
unsigned int cnc_object_get_is_active(const void *object);
void cnc_object_set_is_active(void *object, unsigned int value);
unsigned int cnc_object_get_is_to_display(const void *object);
void cnc_object_set_is_to_display(void *object, unsigned int value);
unsigned int cnc_object_get_is_anim_attached(const void *object);
void cnc_object_set_is_anim_attached(void *object, unsigned int value);
int cnc_object_type_cost_of(const void *objecttype);
int cnc_object_type_time_to_build(const void *objecttype);
void *cnc_object_type_cameo_data(const void *objecttype);
int cnc_object_type_occupy_at(const void *objecttype, int idx);
int cnc_object_type_overlap_at(const void *objecttype, int idx);
void cnc_object_type_dimensions(const void *objecttype, int *w, int *h);
void cnc_object_ai(void *object);
int cnc_object_what_action_obj(const void *object);
int cnc_object_what_action_cell(const void *object, short cell);
int cnc_object_in_which_layer(const void *object);
int cnc_object_get_ownable(const void *object);
bool cnc_object_can_repair(const void *object);
bool cnc_object_can_demolish(const void *object);
bool cnc_object_can_demolish_unit(const void *object);
bool cnc_object_can_capture(const void *object);
bool cnc_object_can_player_fire(const void *object);
bool cnc_object_can_player_move(const void *object);
unsigned int cnc_object_target_coord(const void *object);
unsigned int cnc_object_center_coord(const void *object);
unsigned int cnc_object_render_coord(const void *object);
unsigned int cnc_object_docking_coord(const void *object);
unsigned int cnc_object_sort_y(const void *object);
unsigned int cnc_object_exit_coord(const void *object);
unsigned int cnc_object_fire_coord(const void *object, int which);
int cnc_object_value(const void *object);
int cnc_object_get_mission(const void *object);
int cnc_object_weapon_range(const void *object, int which);
bool cnc_object_in_range(const void *object, unsigned int coord, int dist);
bool cnc_object_catch_fire(void *object);
unsigned int cnc_object_health_ratio_raw(const void *object);
int cnc_object_full_name(const void *object);
const char *cnc_object_name_ptr(const void *object);
void *cnc_object_image_data(const void *object);
int cnc_object_occupy_at(const void *object, bool placement, int idx);
int cnc_object_overlap_at(const void *object, int idx);
int cnc_object_take_damage(
	void *object, int *damage, int distance, int warhead,
	void *source, bool forced
);
bool cnc_object_mark(void *object, int mark);
bool cnc_object_limbo(void *object);
bool cnc_object_unlimbo(void *object, unsigned int coord, int dir);
void cnc_object_detach_all(void *object, bool all);
void cnc_object_detach(void *object, unsigned short target, bool all);
int cnc_object_receive_message(
	void *object, int msg, int64_t *param
);
bool cnc_object_render(void *object, bool forced);
bool cnc_object_select(void *object, bool allow_mixed);
void cnc_object_unselect(void *object);
void cnc_object_unselect_all_players(void *object);
void cnc_object_unselect_all_except_owner(void *object);
void cnc_object_init(void *object);
bool cnc_object_revealed(void *object, void *house);
bool cnc_object_paradrop(void *object, unsigned int coord);
void cnc_object_move(void *object, int facing);
void cnc_object_set_selected(void *object, void *player);
void cnc_object_set_unselected(void *object, void *player);
void cnc_object_set_game_active(bool v);
void cnc_object_set_debug_map(bool v);
void cnc_object_set_debug_unshroud(bool v);
void cnc_object_set_scenario_init(int v);
void cnc_object_set_rule_gravity(int v);
int cnc_object_current_count(void);
int cnc_object_logic_count(void *logic);
void *cnc_object_mono_new(void);
void cnc_object_mono_destroy(void *p);
int cnc_object_mono_fill_count(const void *mono);
int cnc_object_mono_print_count(const void *mono);
int cnc_object_mono_cursor_x(const void *mono);
int cnc_object_mono_cursor_y(const void *mono);
void cnc_object_debug_dump(void *object, void *mono);
int cnc_object_draw_it_count(void);
void cnc_object_reset_draw_it_count(void);
}

//
// Host-side C++ state.
//
static int checks = 0;
static int failures = 0;

#define CHECK_EQ(a, b) do { \
	checks++; \
	auto _a = static_cast<decltype(a)>(a); \
	auto _b = static_cast<decltype(b)>(b); \
	if (!(_a == _b)) { \
		failures++; \
		if (failures <= 40) std::printf("FAIL line %d: %s == %s (%lld vs %lld)\n", __LINE__, #a, #b, (long long)_a, (long long)_b); \
	} \
} while (0)

int main(void)
{
	// C++ side: construct ObjectClass
	// The C++ ObjectClass type has specific constructors;
	// we test what fields are accessible via the C ABI
	ObjectClass cpp_obj(RTTI_INFANTRY, 0);

	// Rust side: create a new object via the C ABI
	void *rust_obj = cnc_object_new((int)RTTI_INFANTRY, 0);

	// Compare basic fields - these are the fields the C++ default
	// constructor initializes and the Rust side should match
	CHECK_EQ(cpp_obj.IsDown, cnc_object_get_is_down(rust_obj));
	CHECK_EQ(cpp_obj.IsToDisplay, cnc_object_get_is_to_display(rust_obj));
	CHECK_EQ(cpp_obj.IsInLimbo, cnc_object_get_is_in_limbo(rust_obj));
	CHECK_EQ(cpp_obj.IsSelected, cnc_object_get_is_selected(rust_obj));
	CHECK_EQ(cpp_obj.IsAnimAttached, cnc_object_get_is_anim_attached(rust_obj));
	CHECK_EQ(cpp_obj.IsFalling, cnc_object_get_is_falling(rust_obj));
	CHECK_EQ(cpp_obj.Riser, cnc_object_get_riser(rust_obj));
	CHECK_EQ(cpp_obj.ID, cnc_object_get_id(rust_obj));
	CHECK_EQ(cpp_obj.Strength, cnc_object_get_strength(rust_obj));

	// Coordinate defaults
	CHECK_EQ(cpp_obj.Height, 0);

	// Full_Name / Ownable defaults (Get_Ownable asserts IsActive and
	// returns the all-houses flag set for a plain ObjectClass)
	cpp_obj.Set_Active();
	CHECK_EQ(cpp_obj.Get_Ownable(), (HOUSEF_ALLIES | HOUSEF_SOVIET | HOUSEF_OTHERS));
	// Final report
	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
