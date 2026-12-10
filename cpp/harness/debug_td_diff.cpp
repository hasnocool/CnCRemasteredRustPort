// Differential test: Debug_Key / Self_Regulate from TIBERIANDAWN/DEBUG.CPP
// vs the cpp2rust translation.
//
// DEBUG.CPP includes "function.h", the umbrella that pulls in the whole
// object model. Measured with tools/measure_units.py, the Tiberian Dawn
// unit is 240 own live lines: the whole file sits under
// `#ifdef CHEAT_KEYS`, which TIBERIANDAWN/DEFINES.H:88 defines
// unconditionally (the Red Alert copy gates it on
// INTERNAL_VERSION/PLAYTEST_VERSION, absent from the shipped build, so
// the RA unit is compiled out). tools/prepare_debug_td.py routes the
// umbrella at debugtdstub.h -- recorder stand-ins for the globals and
// classes the two functions touch -- and proves the #ifdef NEVER /
// #if (0) names never reach the preprocessed output. Both halves compile
// the same extraction over that closure, and this harness compares the
// module's own logic: which cheat fires for which key code, and what it
// does to the globals.
//
// Case order matters, and is deliberate: function-local statics cannot be
// reset from outside on the C++ side. The map-cell case runs save+restore
// pairs (net statics restored), the KN_P case sets Keyboard::Check() to
// answer immediately so Self_Regulate is never entered there, and the
// Self_Regulate case runs once, last -- its countdown timer is spent by
// the first call on both sides, which the second-call comparison pins.
//
// `new AircraftClass`/`new AnimClass` leak on both sides (the game leaks
// them too), so the stub constructors record into globals; `delete` of
// the selected object / team frees on both sides (the Rust pools are Box
// allocations), leaving Map.Recalc as the shared observable.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/debug_td -isystem cpp/win32shim \
//     cpp/harness/debug_td_diff.cpp cpp/extracted/debug_td/debug.cpp \
//     cpp/extracted/debug_td/debugtdstub.cpp \
//     rust/target/release/libcnc_debug_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_debug_td_diff
#include <cstdio>
#include <cstdint>

#include "debugtdstub.h"

// C ABI of the Rust translation.
extern "C" {
void cnc_debug_td_reset();
void cnc_debug_td_debug_key(unsigned int input);
void cnc_debug_td_self_regulate();
void cnc_debug_td_set_debug_flag(int v);
int cnc_debug_td_debug_flag();
int cnc_debug_td_debug_cheat();
int cnc_debug_td_debug_find_path();
int cnc_debug_td_debug_icon();
int cnc_debug_td_debug_unshroud();
int cnc_debug_td_debug_instant_build();
int cnc_debug_td_screen_recording();
int cnc_debug_td_net_mono_mode();
int cnc_debug_td_new_mono_mode();
void cnc_debug_td_set_net_mono_mode(int v);
void cnc_debug_td_set_scenario_init(int v);
void cnc_debug_td_set_game_to_play(int v);
void cnc_debug_td_set_mono_page(int v);
void cnc_debug_td_set_mono_enabled(int v);
int cnc_debug_td_mono_enabled();
int cnc_debug_td_mono_enable_calls();
int cnc_debug_td_mono_disable_calls();
void cnc_debug_td_set_mouse(int x, int y);
void cnc_debug_td_set_keyboard_check_result(int v);
int cnc_debug_td_keyboard_clear_calls();
int cnc_debug_td_keyboard_check_calls();
int cnc_debug_td_sound_calls();
void cnc_debug_td_set_heap(long heap, long ram_free, long total);
void cnc_debug_td_set_player(int house);
int cnc_debug_td_player_nuke_pieces();
int cnc_debug_td_player_win_calls();
int cnc_debug_td_player_lose_calls();
int cnc_debug_td_player_is_recalc_needed();
void cnc_debug_td_set_map_cells(int x, int y, int w, int h);
int cnc_debug_td_map_cell_x();
int cnc_debug_td_map_cell_y();
int cnc_debug_td_map_cell_width();
int cnc_debug_td_map_cell_height();
void cnc_debug_td_set_map_pixel_coord(unsigned int v);
void cnc_debug_td_set_map_coord_pixel_result(int v);
int cnc_debug_td_map_recalc_calls();
int cnc_debug_td_map_redraw_calls();
int cnc_debug_td_map_cursor_pos_calls();
int cnc_debug_td_map_cursor_shape_calls();
int cnc_debug_td_map_last_cursor_shape();
int cnc_debug_td_map_pending_object_is_null();
int cnc_debug_td_map_pending_house();
int cnc_debug_td_map_pending_ptr_is_null();
void cnc_debug_td_setup_current(int count);
int cnc_debug_td_current_count();
void cnc_debug_td_current_set_active(int index, int v);
void cnc_debug_td_current_set_techno(int index, int v);
void cnc_debug_td_current_set_type(int index, int sight, int primary);
void cnc_debug_td_current_set_center(int index, unsigned int v);
void cnc_debug_td_current_set_fire(int index, unsigned int v);
void cnc_debug_td_current_set_owner(int index, int v);
void cnc_debug_td_current_set_create_result(int index, int nonnull);
void cnc_debug_td_current_set_occupy(int index, int v);
int cnc_debug_td_current_is_cloakable(int index);
int cnc_debug_td_current_create_calls(int index);
int cnc_debug_td_current_occupy_calls(int index);
int cnc_debug_td_current_take_damage_calls(int index);
int cnc_debug_td_current_last_damage(int index);
int cnc_debug_td_current_last_warhead(int index);
int cnc_debug_td_current_debug_dump_calls(int index);
void cnc_debug_td_set_as_pointer_result(int nonnull);
int cnc_debug_td_as_pointer_calls();
int cnc_debug_td_last_as_pointer_house();
void cnc_debug_td_setup_buildings(int count);
int cnc_debug_td_buildings_count();
int cnc_debug_td_building_update_calls(int index);
void cnc_debug_td_setup_teams(int count);
int cnc_debug_td_teams_count();
void cnc_debug_td_set_weapon_range(int index, int range);
int cnc_debug_td_aircraft_construct_calls();
int cnc_debug_td_last_aircraft_type();
int cnc_debug_td_last_aircraft_house();
int cnc_debug_td_aircraft_unlimbo_calls();
unsigned int cnc_debug_td_last_unlimbo_coord();
int cnc_debug_td_last_unlimbo_dir();
int cnc_debug_td_anim_calls();
int cnc_debug_td_last_anim();
unsigned int cnc_debug_td_last_anim_coord();
int cnc_debug_td_explosion_calls();
unsigned int cnc_debug_td_explosion_strength();
unsigned int cnc_debug_td_explosion_coord();
int cnc_debug_td_explosion_warhead();
int cnc_debug_td_gdi_ending_calls();
int cnc_debug_td_set_logic_page_calls();
int cnc_debug_td_logic_page_is_seenbuff();
int cnc_debug_td_seenbuff_draw_line_calls();
int cnc_debug_td_seenbuff_last_color();
int cnc_debug_td_logic_debug_dump_calls();
int cnc_debug_td_mono_array0_clear_calls();
int cnc_debug_td_mono_array0_printf_calls();
int cnc_debug_td_mono_array0_cursor_calls();
long cnc_debug_td_mono_array0_last_printf_a();
long cnc_debug_td_mono_array0_last_printf_b();
long cnc_debug_td_mono_array0_last_printf_c();
long cnc_debug_td_mono_array0_last_printf_d();
int cnc_debug_td_mono_current_last_attrib();
int cnc_debug_td_mono_current_cursor_calls();
int cnc_debug_td_mono_current_clear_calls();
}

namespace {

int failures = 0;
int checks = 0;

void check_eq(long cpp, long rust, char const *what, int index) {
	checks++;
	if (cpp != rust) {
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n", what, index, cpp, rust);
		failures++;
	}
}

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

void reset_cpp() {
	Debug_Flag = false;
	Debug_Cheat = false;
	Debug_Find_Path = false;
	Debug_Icon = false;
	Debug_Unshroud = false;
	Debug_Instant_Build = false;
	ScreenRecording = false;
	NetMonoMode = 0;
	NewMonoMode = 0;
	MonoPage = 0;
	for (int i = 0; i < 16; i++) MonoArray[i] = MonoClass();
	ScenarioInit = 0;
	PlayerPtr = 0;
	Map = MapClass();
	CurrentObject = SelectedObjectsClass();
	Buildings = BuildingHeapClass();
	Teams = TeamHeapClass();
	Logic = LogicClass();
	SeenBuff = GraphicBufferClass();
	LogicPage = 0;
	GameToPlay = GAME_NORMAL;
	for (int i = 0; i < WEAPON_COUNT; i++) Weapons[i].Range = 0;
	StubMouseX = 0;
	StubMouseY = 0;
	StubSoundCalls = 0;
	StubExplosionCalls = 0;
	StubExplosionStrength = 0;
	StubExplosionCoord = 0;
	StubExplosionWarhead = WARHEAD_NONE;
	StubGdiEndingCalls = 0;
	StubHeapSize = 0;
	StubRamFree = 0;
	StubTotalRamFree = 0;
	StubSetLogicPageCalls = 0;
	StubAircraftConstructCalls = 0;
	StubLastAircraftType = AIRCRAFT_NONE;
	StubLastAircraftHouse = HOUSE_NONE;
	StubAircraftUnlimboCalls = 0;
	StubLastUnlimboCoord = 0;
	StubLastUnlimboDir = DIR_N;
	StubAnimCalls = 0;
	StubLastAnim = ANIM_NONE;
	StubLastAnimCoord = 0;
	MonoClass::Enabled = 0;
	MonoClass::EnableCalls = 0;
	MonoClass::DisableCalls = 0;
	for (int i = 0; i < 16; i++) MonoClass::PageUsage[i] = 0;
	MonoClass::PageUsage[0] = new MonoClass();
	HouseClass::AsPointerResult = 0;
	HouseClass::AsPointerCalls = 0;
	HouseClass::LastAsPointerHouse = HOUSE_NONE;
	Keyboard::ClearCalls = 0;
	Keyboard::CheckCalls = 0;
	Keyboard::GetCalls = 0;
	Keyboard::CheckResult = 0;
	Keyboard::GetResult = 0;
}

void reset_both() {
	reset_cpp();
	cnc_debug_td_reset();
}

void set_player_cpp(HousesType house) {
	HouseTypeClass * ty = new HouseTypeClass();
	ty->House = house;
	HouseClass * h = new HouseClass();
	h->Class = ty;
	PlayerPtr = h;
}

void setup_current_cpp(int count) {
	for (int i = 0; i < count; i++) CurrentObject.Items[i] = new ObjectClass();
	CurrentObject.ItemCount = count;
}

void call_both(unsigned int input) {
	Debug_Key(input);
	cnc_debug_td_debug_key(input);
}

} // namespace

int main() {
	int index = 0;

	std::printf("==> early returns\n");
	{
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		call_both(0);
		check_eq(NetMonoMode, cnc_debug_td_net_mono_mode(), "input 0 is ignored", index++);
		call_both((unsigned int)KN_BUTTON | (unsigned int)KN_L);
		check_eq(NetMonoMode, cnc_debug_td_net_mono_mode(), "button bits are ignored", index++);
		reset_both();
		call_both(KN_F);
		check_eq(Debug_Find_Path ? 1 : 0, cnc_debug_td_debug_find_path(),
		         "Debug_Flag off means no cheat fires", index++);
	}

	std::printf("==> KN_L mono-mode toggle, KN_K screen recording\n");
	{
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		call_both(KN_L);
		check_eq(NetMonoMode, cnc_debug_td_net_mono_mode(), "KN_L sets NetMonoMode", index++);
		check_eq(NewMonoMode, cnc_debug_td_new_mono_mode(), "KN_L sets NewMonoMode", index++);
		check_eq(1, cnc_debug_td_net_mono_mode(), "and it is 1", index++);
		call_both(KN_L);
		check_eq(NetMonoMode, cnc_debug_td_net_mono_mode(), "KN_L again clears it", index++);
		check_eq(0, cnc_debug_td_net_mono_mode(), "and it is 0", index++);
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		call_both((unsigned int)((int)KN_K | (int)KN_CTRL_BIT));
		check_eq(ScreenRecording ? 1 : 0, cnc_debug_td_screen_recording(),
		         "KN_K|CTRL starts screen recording", index++);
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		call_both(KN_K);
		check_eq(ScreenRecording ? 1 : 0, cnc_debug_td_screen_recording(),
		         "plain KN_K is the compiled-out screenshot path", index++);
	}

	std::printf("==> KN_P pause (Check answers at once)\n");
	{
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		Keyboard::CheckResult = 1;
		cnc_debug_td_set_keyboard_check_result(1);
		call_both(KN_P);
		check_eq(Keyboard::ClearCalls, cnc_debug_td_keyboard_clear_calls(),
		         "KN_P clears the keyboard around the pause", index++);
		check_eq(2, cnc_debug_td_keyboard_clear_calls(), "and it is twice", index++);
		check_eq(Keyboard::CheckCalls, cnc_debug_td_keyboard_check_calls(),
		         "one Check, loop never entered", index++);
		check_eq(StubSoundCalls, cnc_debug_td_sound_calls(), "no sound callbacks", index++);
	}

	std::printf("==> aircraft spawns\n");
	{
		struct SpawnCase { unsigned int key; AircraftType type; char const *name; };
		SpawnCase cases[] = {
			{ KN_O, AIRCRAFT_ORCA, "KN_O spawns an Orca" },
			{ KN_B, AIRCRAFT_HELICOPTER, "KN_B spawns a Helicopter" },
			{ KN_T, AIRCRAFT_TRANSPORT, "KN_T spawns a Transport" },
		};
		for (int c = 0; c < 3; c++) {
			reset_both();
			Debug_Flag = true;
			cnc_debug_td_set_debug_flag(1);
			set_player_cpp(HOUSE_BAD);
			cnc_debug_td_set_player(HOUSE_BAD);
			StubMouseX = 10; StubMouseY = 20;
			cnc_debug_td_set_mouse(10, 20);
			Map.PixelCoord = 0x00090007;
			cnc_debug_td_set_map_pixel_coord(0x00090007);
			call_both(cases[c].key);
			check_eq(StubAircraftConstructCalls, cnc_debug_td_aircraft_construct_calls(),
			         cases[c].name, index++);
			check_eq(StubLastAircraftType, cnc_debug_td_last_aircraft_type(),
			         "with the shipped type", index++);
			check_eq(cases[c].type, cnc_debug_td_last_aircraft_type(),
			         "and the type is the case's", index++);
			check_eq(StubLastAircraftHouse, cnc_debug_td_last_aircraft_house(),
			         "in the player's house", index++);
			check_eq(StubAircraftUnlimboCalls, cnc_debug_td_aircraft_unlimbo_calls(),
			         "unlimboed once", index++);
			check_eq((long)StubLastUnlimboCoord, (long)cnc_debug_td_last_unlimbo_coord(),
			         "at the pixel coordinate", index++);
			check_eq(StubLastUnlimboDir, cnc_debug_td_last_unlimbo_dir(),
			         "facing north", index++);
		}
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		call_both((unsigned int)((int)KN_B | (int)KN_ALT_BIT));
		check_eq(Debug_Instant_Build ? 1 : 0, cnc_debug_td_debug_instant_build(),
		         "KN_B|ALT toggles instant build", index++);
		call_both((unsigned int)((int)KN_B | (int)KN_ALT_BIT));
		check_eq(Debug_Instant_Build ? 1 : 0, cnc_debug_td_debug_instant_build(),
		         "and back", index++);
	}

	std::printf("==> KN_GRAVE explosion, KN_Z ending\n");
	{
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		Map.PixelCoord = 0x00050003;
		cnc_debug_td_set_map_pixel_coord(0x00050003);
		call_both(KN_GRAVE);
		check_eq(StubAnimCalls, cnc_debug_td_anim_calls(), "KN_GRAVE makes one anim", index++);
		check_eq(StubLastAnim, cnc_debug_td_last_anim(), "the artillery explosion anim", index++);
		check_eq(ANIM_ART_EXP1, cnc_debug_td_last_anim(), "and it is ANIM_ART_EXP1", index++);
		check_eq((long)StubLastAnimCoord, (long)cnc_debug_td_last_anim_coord(),
		         "at the mouse", index++);
		check_eq(StubExplosionCalls, cnc_debug_td_explosion_calls(), "and one explosion", index++);
		check_eq((long)StubExplosionStrength, (long)cnc_debug_td_explosion_strength(),
		         "strength 250", index++);
		check_eq(StubExplosionWarhead, cnc_debug_td_explosion_warhead(), "HE warhead", index++);
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		call_both(KN_Z);
		check_eq(StubGdiEndingCalls, cnc_debug_td_gdi_ending_calls(), "KN_Z runs the GDI ending", index++);
	}

	std::printf("==> KN_C nuke pieces\n");
	{
		for (int scenario = 0; scenario < 2; scenario++) {
			reset_both();
			Debug_Flag = true;
			cnc_debug_td_set_debug_flag(1);
			set_player_cpp(HOUSE_GOOD);
			cnc_debug_td_set_player(HOUSE_GOOD);
			for (int i = 0; i < 2; i++) Buildings.Items[i] = new BuildingClass();
			Buildings.ItemCount = 2;
			cnc_debug_td_setup_buildings(2);
			ScenarioInit = scenario;
			cnc_debug_td_set_scenario_init(scenario);
			call_both(KN_C);
			check_eq(Debug_Cheat ? 1 : 0, cnc_debug_td_debug_cheat(), "KN_C toggles the cheat flag", index++);
			check_eq(PlayerPtr->NukePieces, cnc_debug_td_player_nuke_pieces(), "three nuke pieces", index++);
			check_eq(3, cnc_debug_td_player_nuke_pieces(), "and it is three", index++);
			check_eq(PlayerPtr->IsRecalcNeeded ? 1 : 0, cnc_debug_td_player_is_recalc_needed(),
			         "buildables need a recalc", index++);
			check_eq(Map.RecalcCalls, cnc_debug_td_map_recalc_calls(),
			         scenario ? "ScenarioInit skips the recalc" : "and the recalc runs", index++);
			check_eq(Buildings.Items[0]->UpdateBuildablesCalls, cnc_debug_td_building_update_calls(0),
			         "building 0 updated when recalc runs", index++);
			check_eq(Buildings.Items[1]->UpdateBuildablesCalls, cnc_debug_td_building_update_calls(1),
			         "building 1 updated when recalc runs", index++);
		}
	}

	std::printf("==> KN_Z|ALT map-cell save/restore\n");
	{
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		Map.MapCellX = 5; Map.MapCellY = 6; Map.MapCellWidth = 20; Map.MapCellHeight = 21;
		cnc_debug_td_set_map_cells(5, 6, 20, 21);
		unsigned int key = (unsigned int)((int)KN_Z | (int)KN_ALT_BIT);
		call_both(key);
		check_eq(Map.MapCellX, cnc_debug_td_map_cell_x(), "cells saved, view shrinks to 1,1", index++);
		check_eq(Map.MapCellWidth, cnc_debug_td_map_cell_width(), "width 62", index++);
		check_eq(62, cnc_debug_td_map_cell_width(), "and it is 62", index++);
		call_both(key);
		check_eq(Map.MapCellX, cnc_debug_td_map_cell_x(), "second press restores x", index++);
		check_eq(Map.MapCellY, cnc_debug_td_map_cell_y(), "restores y", index++);
		check_eq(Map.MapCellWidth, cnc_debug_td_map_cell_width(), "restores width", index++);
		check_eq(Map.MapCellHeight, cnc_debug_td_map_cell_height(), "restores height", index++);
		check_eq(5, cnc_debug_td_map_cell_x(), "and the saved values are the originals", index++);
	}

	std::printf("==> KN_R cloak, KN_M mono, KN_W|ALT / KN_L|ALT win-lose\n");
	{
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		setup_current_cpp(1);
		cnc_debug_td_setup_current(1);
		call_both(KN_R);
		check_eq(CurrentObject.Items[0]->IsCloakable ? 1 : 0, cnc_debug_td_current_is_cloakable(0),
		         "KN_R makes the selected object cloakable", index++);
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		call_both(KN_M);
		check_eq(MonoClass::Enabled, cnc_debug_td_mono_enabled(), "KN_M enables mono", index++);
		check_eq(MonoClass::EnableCalls, cnc_debug_td_mono_enable_calls(), "one enable", index++);
		call_both(KN_M);
		check_eq(MonoClass::Enabled, cnc_debug_td_mono_enabled(), "KN_M again disables it", index++);
		check_eq(MonoClass::DisableCalls, cnc_debug_td_mono_disable_calls(), "one disable", index++);
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		set_player_cpp(HOUSE_GOOD);
		cnc_debug_td_set_player(HOUSE_GOOD);
		call_both((unsigned int)((int)KN_W | (int)KN_ALT_BIT));
		check_eq(PlayerPtr->WinCalls, cnc_debug_td_player_win_calls(), "KN_W|ALT flags the win", index++);
		call_both((unsigned int)((int)KN_L | (int)KN_ALT_BIT));
		check_eq(PlayerPtr->LoseCalls, cnc_debug_td_player_lose_calls(), "KN_L|ALT flags the lose", index++);
	}

	std::printf("==> KN_F find-path toggle\n");
	{
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		call_both(KN_F);
		check_eq(Debug_Find_Path ? 1 : 0, cnc_debug_td_debug_find_path(), "KN_F toggles find-path", index++);
		call_both(KN_F);
		check_eq(Debug_Find_Path ? 1 : 0, cnc_debug_td_debug_find_path(), "and back", index++);
	}

	std::printf("==> KN_DELETE, KN_D, KN_DELETE|SHIFT\n");
	{
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		setup_current_cpp(1);
		cnc_debug_td_setup_current(1);
		call_both(KN_DELETE);
		check_eq(Map.RecalcCalls, cnc_debug_td_map_recalc_calls(), "KN_DELETE recalcs after deleting", index++);
		check_eq(CurrentObject.ItemCount, cnc_debug_td_current_count(), "the count itself is untouched", index++);
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		call_both(KN_DELETE);
		check_eq(Map.RecalcCalls, cnc_debug_td_map_recalc_calls(), "KN_DELETE with nothing selected is a no-op", index++);
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		Teams.Items[0] = new TeamClass();
		Teams.ItemCount = 1;
		cnc_debug_td_setup_teams(1);
		call_both(KN_D);
		check_eq(Teams.ItemCount, cnc_debug_td_teams_count(), "KN_D deletes team 0 (count untouched)", index++);
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		setup_current_cpp(1);
		cnc_debug_td_setup_current(1);
		call_both((unsigned int)((int)KN_DELETE | (int)KN_SHIFT_BIT));
		check_eq(CurrentObject.Items[0]->TakeDamageCalls, cnc_debug_td_current_take_damage_calls(0),
		         "KN_DELETE|SHIFT damages the selected object", index++);
		check_eq(CurrentObject.Items[0]->LastDamage, cnc_debug_td_current_last_damage(0),
		         "for 50", index++);
		check_eq(CurrentObject.Items[0]->LastWarhead, cnc_debug_td_current_last_warhead(0),
		         "small-arms warhead", index++);
	}

	std::printf("==> KN_INSERT placement\n");
	{
		for (int nonnull = 1; nonnull >= 0; nonnull--) {
			reset_both();
			Debug_Flag = true;
			cnc_debug_td_set_debug_flag(1);
			setup_current_cpp(1);
			cnc_debug_td_setup_current(1);
			CurrentObject.Items[0]->OwnerHouse = HOUSE_BAD;
			cnc_debug_td_current_set_owner(0, HOUSE_BAD);
			CurrentObject.Items[0]->Type.OccupyValue = 7;
			cnc_debug_td_current_set_occupy(0, 7);
			if (nonnull) {
				CurrentObject.Items[0]->Type.CreateResult = new ObjectClass();
				HouseTypeClass * ty = new HouseTypeClass();
				HouseClass * h = new HouseClass();
				h->Class = ty;
				HouseClass::AsPointerResult = h;
			}
			cnc_debug_td_current_set_create_result(0, nonnull);
			cnc_debug_td_set_as_pointer_result(nonnull);
			call_both(KN_INSERT);
			check_eq(Map.PendingObject ? 0 : 1, cnc_debug_td_map_pending_object_is_null(),
			         "pending object is the selected type", index++);
			check_eq(Map.PendingHouse, cnc_debug_td_map_pending_house(), "pending house is the owner", index++);
			check_eq(Map.PendingObjectPtr ? 0 : 1, cnc_debug_td_map_pending_ptr_is_null(),
			         nonnull ? "created object placed" : "null create, nothing placed", index++);
			check_eq(Map.CursorPosCalls, cnc_debug_td_map_cursor_pos_calls(), "cursor positioned", index++);
			check_eq(Map.CursorShapeCalls, cnc_debug_td_map_cursor_shape_calls(), "cursor shaped", index++);
			check_eq(Map.LastCursorShape, cnc_debug_td_map_last_cursor_shape(), "with the occupy list", index++);
			check_eq(CurrentObject.Items[0]->Type.CreateCalls, cnc_debug_td_current_create_calls(0),
			         "Create_One_Of called once", index++);
			check_eq(HouseClass::AsPointerCalls, cnc_debug_td_as_pointer_calls(),
			         "As_Pointer called once", index++);
			check_eq(HouseClass::LastAsPointerHouse, cnc_debug_td_last_as_pointer_house(),
			         "for the pending house", index++);
		}
	}

	std::printf("==> KN_F3 icon, KN_F4 unshroud\n");
	{
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		call_both(KN_F3);
		check_eq(Debug_Icon ? 1 : 0, cnc_debug_td_debug_icon(), "KN_F3 toggles the icon debug", index++);
		check_eq(Map.RedrawCalls, cnc_debug_td_map_redraw_calls(), "and redraws", index++);
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		call_both(KN_F4);
		check_eq(Debug_Unshroud ? 1 : 0, cnc_debug_td_debug_unshroud(), "KN_F4 unshrouds in a normal game", index++);
		check_eq(Map.RedrawCalls, cnc_debug_td_map_redraw_calls(), "and redraws", index++);
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		GameToPlay = GAME_MODEM;
		cnc_debug_td_set_game_to_play(GAME_MODEM);
		call_both(KN_F4);
		check_eq(Debug_Unshroud ? 1 : 0, cnc_debug_td_debug_unshroud(), "KN_F4 does nothing in a modem game", index++);
		check_eq(Map.RedrawCalls, cnc_debug_td_map_redraw_calls(), "and does not redraw", index++);
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		GameToPlay = GAME_MODEM;
		cnc_debug_td_set_game_to_play(GAME_MODEM);
		call_both((unsigned int)((int)KN_F4 | (int)KN_CTRL_BIT));
		check_eq(Debug_Unshroud ? 1 : 0, cnc_debug_td_debug_unshroud(), "KN_F4|CTRL unshrouds regardless", index++);
		check_eq(Map.RedrawCalls, cnc_debug_td_map_redraw_calls(), "and redraws", index++);
	}

	std::printf("==> KN_F7 range circles\n");
	{
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		setup_current_cpp(1);
		cnc_debug_td_setup_current(1);
		CurrentObject.Items[0]->IsTechnoFlag = true;
		cnc_debug_td_current_set_techno(0, 1);
		CurrentObject.Items[0]->Type.SightRange = 2;
		CurrentObject.Items[0]->Type.Primary = WEAPON_RIFLE;
		cnc_debug_td_current_set_type(0, 2, WEAPON_RIFLE);
		CurrentObject.Items[0]->Center = 0x00100020;
		CurrentObject.Items[0]->Fire = 0x00200030;
		cnc_debug_td_current_set_center(0, 0x00100020);
		cnc_debug_td_current_set_fire(0, 0x00200030);
		Weapons[WEAPON_RIFLE].Range = 3;
		cnc_debug_td_set_weapon_range(WEAPON_RIFLE, 3);
		call_both(KN_F7);
		check_eq(StubSetLogicPageCalls, cnc_debug_td_set_logic_page_calls(), "logic page set to SeenBuff", index++);
		check_eq(LogicPage == &SeenBuff ? 1 : 0, cnc_debug_td_logic_page_is_seenbuff(), "and it is SeenBuff", index++);
		check_eq(SeenBuff.DrawLineCalls, cnc_debug_td_seenbuff_draw_line_calls(),
		         "26 steps, two circles each", index++);
		check_eq(52, cnc_debug_td_seenbuff_draw_line_calls(), "and it is 52 lines", index++);
		check_eq(SeenBuff.LastColor, cnc_debug_td_seenbuff_last_color(), "last line is the fire circle", index++);
		check_eq(RED, cnc_debug_td_seenbuff_last_color(), "and RED is 8", index++);
		reset_both();
		Debug_Flag = true;
		cnc_debug_td_set_debug_flag(1);
		setup_current_cpp(1);
		cnc_debug_td_setup_current(1);
		call_both(KN_F7);
		check_eq(SeenBuff.DrawLineCalls, cnc_debug_td_seenbuff_draw_line_calls(),
		         "KN_F7 with a non-techno selection draws nothing", index++);
	}

	std::printf("==> Self_Regulate (once, last: its timer is spent by call one)\n");
	{
		reset_both();
		MonoClass::Enabled = 1;
		cnc_debug_td_set_mono_enabled(1);
		cnc_debug_td_set_mono_page(0);
		setup_current_cpp(1);
		cnc_debug_td_setup_current(1);
		CurrentObject.Items[0]->IsActive = true;
		cnc_debug_td_current_set_active(0, 1);
		StubHeapSize = 1000;
		StubRamFree = 300;
		StubTotalRamFree = 500;
		cnc_debug_td_set_heap(1000, 300, 500);
		Self_Regulate();
		cnc_debug_td_self_regulate();
		check_eq(MonoArray[0].ClearCalls, cnc_debug_td_mono_array0_clear_calls(), "page 0 cleared", index++);
		check_eq(MonoArray[0].PrintfCalls, cnc_debug_td_mono_array0_printf_calls(), "heap line printed", index++);
		check_eq(MonoArray[0].CursorCalls, cnc_debug_td_mono_array0_cursor_calls(), "cursor parked at 0,20", index++);
		check_eq((long)MonoArray[0].LastPrintfA, (long)cnc_debug_td_mono_array0_last_printf_a(), "Heap_Size argument", index++);
		check_eq((long)MonoArray[0].LastPrintfB, (long)cnc_debug_td_mono_array0_last_printf_b(), "Ram_Free argument", index++);
		check_eq((long)MonoArray[0].LastPrintfC, (long)cnc_debug_td_mono_array0_last_printf_c(), "Total_Ram_Free argument", index++);
		check_eq((long)MonoArray[0].LastPrintfD, (long)cnc_debug_td_mono_array0_last_printf_d(),
		         "fragmentation is total minus free", index++);
		check_eq(200, (long)cnc_debug_td_mono_array0_last_printf_d(), "and it is 200", index++);
		check_eq(Logic.DebugDumpCalls, cnc_debug_td_logic_debug_dump_calls(), "logic dumped", index++);
		check_eq(CurrentObject.Items[0]->DebugDumpCalls, cnc_debug_td_current_debug_dump_calls(0),
		         "selected object dumped", index++);
		check_eq(MonoClass::PageUsage[0]->LastAttrib, cnc_debug_td_mono_current_last_attrib(),
		         "current page after the page-0 copy", index++);
		check_eq(MonoClass::PageUsage[0]->CursorCalls, cnc_debug_td_mono_current_cursor_calls(),
		         "page 0 copied over the current page", index++);
		Self_Regulate();
		cnc_debug_td_self_regulate();
		check_eq(MonoArray[0].PrintfCalls, cnc_debug_td_mono_array0_printf_calls(),
		         "second call: timer spent, nothing printed", index++);
		check_eq(Logic.DebugDumpCalls, cnc_debug_td_logic_debug_dump_calls(),
		         "and nothing dumped again", index++);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
