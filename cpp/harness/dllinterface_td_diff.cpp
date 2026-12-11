// Differential test: TIBERIANDAWN/DLLInterface.cpp (extracted, umbrella
// headers routed at the stub closure) vs the cnc_dllinterface_td Rust
// translation.
//
// Both sides run the identical stub closure (dllinterfacestub_td.cpp,
// translated with the unit): zero-initialised game-core recorders and
// the deterministic rand/srand LCG. Each case drives the shipped body
// on both sides and compares return codes and out-parameters.
//
// Covered exports (9 of 32): CNC_Version, CNC_Get_Palette,
// CNC_Set_Difficulty, CNC_Get_Visible_Page, CNC_Set_Multiplayer_Data
// (invalid-argument paths), CNC_Clear_Object_Selection,
// CNC_Select_Object (empty object lists), CNC_Get_Game_State
// (default/invalid state paths), CNC_Handle_Human_Team_Wins.
// CNC_Set_Home_Cell is driven on both sides and pinned on the Rust
// side against the shipped XY_Cell formula (its result lands in the
// class-private static DLLExportClass::MultiplayerStartPositions,
// which has no C++-side readback here). The pack(1) wire-struct
// sizes/offsets are also compared against the Rust side.
//
// Excluded exports, with reasons:
// - CNC_Init, CNC_Config, CNC_Add_Mod_Path: drive DLLExportClass
//   init/config state (content directory, rules processing) beyond
//   the stub recorders; no shipped out-parameter to compare.
// - CNC_Start_Instance, CNC_Start_Instance_Variation,
//   CNC_Start_Custom_Instance, CNC_Advance_Instance, CNC_Read_INI:
//   scenario load / file IO / game-loop advance; the stub scenario
//   surface returns fixed defaults, so there is no deterministic
//   observable state in harness scope.
// - CNC_Save_Load: file IO; excluded to avoid filesystem effects.
// - CNC_Handle_Game_Request: shipped body is an empty switch arm;
//   no observable state.
// - CNC_Handle_Game_Settings_Request: observable only through stub
//   Rule recorder fields, not a shipped out-parameter.
// - CNC_Handle_Input, CNC_Handle_Structure_Request,
//   CNC_Handle_Unit_Request, CNC_Handle_Sidebar_Request,
//   CNC_Handle_SuperWeapon_Request, CNC_Handle_ControlGroup_Request,
//   CNC_Handle_Debug_Request, CNC_Handle_Beacon_Request: require a
//   live PlayerPtr and populated object lists, which the stub
//   closure does not set up (the shipped bodies dereference them).
// - CNC_Handle_Player_Switch_To_AI: early-returns in GAME_NORMAL
//   after a debug print; no observable state in harness scope.
// - CNC_Start_Mission_Timer: shipped body is a no-op in the stub
//   closure (GameActive false); no observable state.
// - CNC_Get_Start_Game_Info: Set_Player_Context succeeds in
//   GAME_NORMAL but PlayerPtr is null in the stub closure, and the
//   shipped body dereferences it; needs a PlayerPtr fixture.
// - CNC_Restore_Carryover_Objects (RA export): no TD equivalent in
//   TIBERIANDAWN/DLLInterface.cpp (TD only emits the
//   StoreCarryoverObjects event callback); nothing to wrap.
//
// Standalone:
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 \
//     -Icpp/extracted/dllinterface_td -isystem cpp/win32shim cpp/harness/dllinterface_td_diff.cpp \
//     cpp/extracted/dllinterface_td/dllinterface_td.cpp \
//     cpp/extracted/dllinterface_td/dllinterfacestub_td.cpp \
//     rust/target/release/libcnc_dllinterface_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_dllinterface_td_diff && /tmp/cnc_dllinterface_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstddef>
#include <utility>

#include "dllinterface_td.h"

// Shipped definitions under test (declared in the .cpp itself).
// The shipped TU typedefs uint64 itself; mirror it here for the
// declarations below.
typedef unsigned long long uint64;

// Stub recorder readback (dllinterfacestub_td.cpp global).
extern int Stub_SetDifficultyLast;

// Shipped definitions under test (declared in the .cpp itself).
extern "C" {
unsigned int CNC_Version(unsigned int version_in);
bool CNC_Get_Palette(unsigned char (&palette_in)[256][3]);
void CNC_Set_Difficulty(int difficulty);
bool CNC_Get_Visible_Page(unsigned char *buffer_in, unsigned int &width, unsigned int &height);
bool CNC_Set_Multiplayer_Data(int scenario_index, CNCMultiplayerOptionsStruct &game_options, int num_players, CNCPlayerInfoStruct *player_list, int max_players);
bool CNC_Clear_Object_Selection(uint64 player_id);
bool CNC_Select_Object(uint64 player_id, int object_type_id, int object_to_select_id);
void CNC_Set_Home_Cell(int x, int y, uint64 player_id);
bool CNC_Get_Game_State(GameStateRequestEnum state_type, uint64 player_id, unsigned char *buffer_in, unsigned int buffer_size);
void CNC_Handle_Human_Team_Wins(uint64 quitting_player_id);
}

// Rust C ABI (cnc_dllinterface_td_* in rust/cnc_dllinterface_td/src/lib.rs).
extern "C" {
unsigned int cnc_dllinterface_td_version(unsigned int version_in);
bool cnc_dllinterface_td_get_palette(unsigned char (*palette_in)[256][3]);
void cnc_dllinterface_td_set_difficulty(int difficulty);
bool cnc_dllinterface_td_get_visible_page(unsigned char *buffer_in, unsigned int *width, unsigned int *height);
bool cnc_dllinterface_td_set_multiplayer_data(int scenario_index, CNCMultiplayerOptionsStruct *game_options, int num_players, CNCPlayerInfoStruct *player_list, int max_players);
bool cnc_dllinterface_td_clear_object_selection(uint64 player_id);
bool cnc_dllinterface_td_select_object(uint64 player_id, int object_type_id, int object_to_select_id);
void cnc_dllinterface_td_set_home_cell(int x, int y, uint64 player_id);
bool cnc_dllinterface_td_get_game_state(unsigned int state_type, uint64 player_id, unsigned char *buffer_in, unsigned int buffer_size);
void cnc_dllinterface_td_handle_human_team_wins(uint64 quitting_player_id);
void cnc_dllinterface_td_set_current_palette(unsigned char *palette);
int cnc_dllinterface_td_stub_set_difficulty_last();
int cnc_dllinterface_td_multiplayer_start_position0();
bool cnc_dllinterface_td_player_wins();
unsigned long cnc_dllinterface_td_wire_size(unsigned int index);
unsigned long cnc_dllinterface_td_wire_offset(unsigned int index);
}

static int failures = 0;
static int checks = 0;

#define CHECK(cond, ...) do { \
	++checks; \
	if (!(cond)) { ++failures; std::printf("FAIL %s:%d: ", __FILE__, __LINE__); std::printf(__VA_ARGS__); std::printf("\n"); } \
} while (0)

int main()
{
	// CNC_Version: ignores its argument, returns CNC_DLL_API_VERSION (258).
	const unsigned int versions[] = {0u, 1u, 0x100u, 0x102u, 258u, 0xFFFFFFFFu, 12345u};
	for (unsigned int v : versions) {
		unsigned int cpp = CNC_Version(v);
		unsigned int rs = cnc_dllinterface_td_version(v);
		CHECK(cpp == rs, "CNC_Version(%u): cpp=%u rs=%u", v, cpp, rs);
		CHECK(cpp == 258u, "CNC_Version(%u): cpp=%u want 258", v, cpp);
	}

	// CNC_Get_Palette: copies the 256x3 CurrentPalette. Point both
	// sides' CurrentPalette at the same pattern buffer, then compare
	// return values and the copied bytes.
	{
		static unsigned char pattern[256][3];
		static unsigned char cpp_out[256][3];
		static unsigned char rs_out[256][3];
		for (int i = 0; i < 256; ++i) {
			for (int j = 0; j < 3; ++j) {
				pattern[i][j] = (unsigned char)((i * 7 + j * 13 + 3) & 0xFF);
			}
		}
		std::memset(cpp_out, 0xAA, sizeof(cpp_out));
		std::memset(rs_out, 0x55, sizeof(rs_out));
		CurrentPalette = &pattern[0][0];
		cnc_dllinterface_td_set_current_palette(&pattern[0][0]);
		bool cpp_ok = CNC_Get_Palette(cpp_out);
		bool rs_ok = cnc_dllinterface_td_get_palette(&rs_out);
		CHECK(cpp_ok == rs_ok, "CNC_Get_Palette: cpp=%d rs=%d", (int)cpp_ok, (int)rs_ok);
		CHECK(cpp_ok, "CNC_Get_Palette: cpp returned false");
		CHECK(std::memcmp(cpp_out, rs_out, sizeof(cpp_out)) == 0,
			"CNC_Get_Palette: cpp/rs palette bytes differ");
		CHECK(std::memcmp(cpp_out, pattern, sizeof(pattern)) == 0,
			"CNC_Get_Palette: cpp palette != pattern");
		CHECK(std::memcmp(rs_out, pattern, sizeof(pattern)) == 0,
			"CNC_Get_Palette: rs palette != pattern");
	}

	// CNC_Set_Difficulty: in GAME_NORMAL the shipped body calls
	// Set_Scenario_Difficulty, whose stub recorder stores into
	// Stub_SetDifficultyLast on both sides. Compare the round-trip.
	for (int d = -1; d <= 3; ++d) {
		CNC_Set_Difficulty(d);
		cnc_dllinterface_td_set_difficulty(d);
		int cpp_d = Stub_SetDifficultyLast;
		int rs_d = cnc_dllinterface_td_stub_set_difficulty_last();
		CHECK(cpp_d == rs_d, "CNC_Set_Difficulty(%d): cpp Stub_SetDifficultyLast=%d rs=%d", d, cpp_d, rs_d);
		CHECK(cpp_d == d, "CNC_Set_Difficulty(%d): cpp Stub_SetDifficultyLast=%d want %d", d, cpp_d, d);
	}

	// CNC_Get_Visible_Page: null buffer returns false without
	// touching width/height; with a buffer the stub graphic buffer
	// has no backing store (Get_Graphic_Buffer() == NULL), so it also
	// returns false and leaves everything untouched.
	{
		unsigned int cpp_w = 111u, cpp_h = 222u, rs_w = 111u, rs_h = 222u;
		bool cpp_ok = CNC_Get_Visible_Page(NULL, cpp_w, cpp_h);
		bool rs_ok = cnc_dllinterface_td_get_visible_page(NULL, &rs_w, &rs_h);
		CHECK(cpp_ok == rs_ok, "CNC_Get_Visible_Page(NULL): cpp=%d rs=%d", (int)cpp_ok, (int)rs_ok);
		CHECK(!cpp_ok && cpp_w == 111u && cpp_h == 222u,
			"CNC_Get_Visible_Page(NULL): cpp ok=%d w=%u h=%u", (int)cpp_ok, cpp_w, cpp_h);
		CHECK(rs_w == cpp_w && rs_h == cpp_h,
			"CNC_Get_Visible_Page(NULL): rs w/h=%u/%u cpp=%u/%u", rs_w, rs_h, cpp_w, cpp_h);

		unsigned char cpp_buf[64], rs_buf[64];
		std::memset(cpp_buf, 0xAA, sizeof(cpp_buf));
		std::memset(rs_buf, 0xAA, sizeof(rs_buf));
		cpp_w = 333u; cpp_h = 444u; rs_w = 333u; rs_h = 444u;
		cpp_ok = CNC_Get_Visible_Page(cpp_buf, cpp_w, cpp_h);
		rs_ok = cnc_dllinterface_td_get_visible_page(rs_buf, &rs_w, &rs_h);
		CHECK(cpp_ok == rs_ok, "CNC_Get_Visible_Page(buf): cpp=%d rs=%d", (int)cpp_ok, (int)rs_ok);
		CHECK(!cpp_ok && cpp_w == 333u && cpp_h == 444u,
			"CNC_Get_Visible_Page(buf): cpp ok=%d w=%u h=%u", (int)cpp_ok, cpp_w, cpp_h);
		CHECK(rs_w == cpp_w && rs_h == cpp_h,
			"CNC_Get_Visible_Page(buf): rs w/h=%u/%u cpp=%u/%u", rs_w, rs_h, cpp_w, cpp_h);
		CHECK(std::memcmp(cpp_buf, rs_buf, sizeof(cpp_buf)) == 0,
			"CNC_Get_Visible_Page(buf): buffers differ");
	}

	// CNC_Set_Multiplayer_Data: invalid player counts are rejected
	// before any state is touched.
	{
		CNCMultiplayerOptionsStruct options;
		std::memset(&options, 0, sizeof(options));
		CNCPlayerInfoStruct players[1];
		std::memset(players, 0, sizeof(players));
		const int bad_counts[][2] = {{0, 8}, {-3, 8}, {9, 8}, {1, 0}};
		for (const auto &bc : bad_counts) {
			bool cpp_ok = CNC_Set_Multiplayer_Data(0, options, bc[0], players, bc[1]);
			bool rs_ok = cnc_dllinterface_td_set_multiplayer_data(0, &options, bc[0], players, bc[1]);
			CHECK(cpp_ok == rs_ok && !cpp_ok,
				"CNC_Set_Multiplayer_Data(num=%d,max=%d): cpp=%d rs=%d want false",
				bc[0], bc[1], (int)cpp_ok, (int)rs_ok);
		}
	}

	// CNC_Clear_Object_Selection / CNC_Select_Object: in
	// GAME_NORMAL the player context always resolves; with empty
	// stub object lists selection finds nothing.
	{
		const uint64 ids[] = {0u, 1u, 12345u, 0xFFFFFFFFFFFFFFFFull};
		for (uint64 id : ids) {
			bool cpp_ok = CNC_Clear_Object_Selection(id);
			bool rs_ok = cnc_dllinterface_td_clear_object_selection(id);
			CHECK(cpp_ok == rs_ok && cpp_ok,
				"CNC_Clear_Object_Selection(%llu): cpp=%d rs=%d want true",
				(unsigned long long)id, (int)cpp_ok, (int)rs_ok);
		}
		const int types[] = {INFANTRY, UNIT, AIRCRAFT, BUILDING, VESSEL, 999};
		for (int t : types) {
			bool cpp_ok = CNC_Select_Object(0, t, 42);
			bool rs_ok = cnc_dllinterface_td_select_object(0, t, 42);
			CHECK(cpp_ok == rs_ok && !cpp_ok,
				"CNC_Select_Object(type=%d): cpp=%d rs=%d want false",
				t, (int)cpp_ok, (int)rs_ok);
		}
	}

	// CNC_Set_Home_Cell: in GAME_NORMAL the shipped body stores
	// XY_Cell(x, y) into MultiplayerStartPositions[0] (and Views[0]).
	// The C++ static is class-private with no readback here, so pin
	// the Rust side against the shipped XY_Cell formula (stub inline).
	{
		const int homes[][2] = {{0, 0}, {3, 7}, {63, 63}, {10, 20}};
		for (const auto &h : homes) {
			CNC_Set_Home_Cell(h[0], h[1], 0);
			cnc_dllinterface_td_set_home_cell(h[0], h[1], 0);
			int rs_cell = cnc_dllinterface_td_multiplayer_start_position0();
			int want = (int)XY_Cell(h[0], h[1]);
			CHECK(rs_cell == want,
				"CNC_Set_Home_Cell(%d,%d): rs startpos0=%d want XY_Cell=%d",
				h[0], h[1], rs_cell, want);
		}
	}

	// CNC_Get_Game_State: GAME_STATE_NONE and unknown states fall
	// to the default arm: false, buffer untouched.
	{
		unsigned char cpp_buf[32], rs_buf[32];
		std::memset(cpp_buf, 0xAA, sizeof(cpp_buf));
		std::memset(rs_buf, 0xAA, sizeof(rs_buf));
		bool cpp_ok = CNC_Get_Game_State(GAME_STATE_NONE, 0, cpp_buf, sizeof(cpp_buf));
		bool rs_ok = cnc_dllinterface_td_get_game_state(GAME_STATE_NONE, 0, rs_buf, sizeof(rs_buf));
		CHECK(cpp_ok == rs_ok && !cpp_ok,
			"CNC_Get_Game_State(NONE): cpp=%d rs=%d want false", (int)cpp_ok, (int)rs_ok);
		CHECK(std::memcmp(cpp_buf, rs_buf, sizeof(cpp_buf)) == 0,
			"CNC_Get_Game_State(NONE): buffers differ");

		std::memset(cpp_buf, 0xAA, sizeof(cpp_buf));
		std::memset(rs_buf, 0xAA, sizeof(rs_buf));
		cpp_ok = CNC_Get_Game_State((GameStateRequestEnum)999, 0, cpp_buf, sizeof(cpp_buf));
		rs_ok = cnc_dllinterface_td_get_game_state(999u, 0, rs_buf, sizeof(rs_buf));
		CHECK(cpp_ok == rs_ok && !cpp_ok,
			"CNC_Get_Game_State(999): cpp=%d rs=%d want false", (int)cpp_ok, (int)rs_ok);
		CHECK(std::memcmp(cpp_buf, rs_buf, sizeof(cpp_buf)) == 0,
			"CNC_Get_Game_State(999): buffers differ");
	}

	// CNC_Handle_Human_Team_Wins: with no MPlayerCount the shipped
	// body only sets PlayerWins = true (stub global).
	{
		CHECK(!PlayerWins && !cnc_dllinterface_td_player_wins(),
			"precondition: PlayerWins cpp=%d rs=%d want false",
			(int)PlayerWins, (int)cnc_dllinterface_td_player_wins());
		CNC_Handle_Human_Team_Wins(0);
		cnc_dllinterface_td_handle_human_team_wins(0);
		CHECK(PlayerWins == cnc_dllinterface_td_player_wins() && PlayerWins,
			"CNC_Handle_Human_Team_Wins: cpp PlayerWins=%d rs=%d want true",
			(int)PlayerWins, (int)cnc_dllinterface_td_player_wins());
	}

	// pack(1) wire layout: sizeof/offsetof on the C++ side vs the
	// Rust side (index order shared with lib.rs wire_size/wire_offset).
	{
		const unsigned long cpp_sizes[] = {
			sizeof(CNCStaticCellStruct), sizeof(CNCMapDataStruct),
			sizeof(CNCObjectLineStruct), sizeof(CNCObjectStruct),
			sizeof(CNCObjectListStruct), sizeof(CNCPlacementCellInfoStruct),
			sizeof(CNCPlacementInfoStruct), sizeof(CNCSidebarEntryStruct),
			sizeof(CNCSidebarStruct), sizeof(CNCDynamicMapEntryStruct),
			sizeof(CNCDynamicMapStruct), sizeof(GameOverMultiPlayerStatsStruct),
			sizeof(EventCallbackStruct),
			sizeof(std::declval<EventCallbackStruct>().SoundEffect),
			sizeof(std::declval<EventCallbackStruct>().Speech),
			sizeof(std::declval<EventCallbackStruct>().GameOver),
			sizeof(std::declval<EventCallbackStruct>().DebugPrint),
			sizeof(std::declval<EventCallbackStruct>().Movie),
			sizeof(std::declval<EventCallbackStruct>().Message),
			sizeof(std::declval<EventCallbackStruct>().UpdateMapCell),
			sizeof(std::declval<EventCallbackStruct>().Achievement),
			sizeof(std::declval<EventCallbackStruct>().StoreCarryoverObjects),
			sizeof(std::declval<EventCallbackStruct>().SpecialWeaponTargetting),
			sizeof(std::declval<EventCallbackStruct>().CenterCamera),
			sizeof(std::declval<EventCallbackStruct>().Ping),
			sizeof(CNCMultiplayerOptionsStruct),
			sizeof(CNCSpiedInfoStruct), sizeof(CNCPlayerInfoStruct),
			sizeof(CNCDifficultyDataStruct), sizeof(CNCRulesDataStruct),
			sizeof(CNCShroudEntryStruct), sizeof(CNCShroudStruct),
			sizeof(CNCOccupierObjectStruct), sizeof(CNCOccupierEntryHeaderStruct),
			sizeof(CNCOccupierHeaderStruct), sizeof(CarryoverObjectStruct),
		};
		for (unsigned int i = 0; i < sizeof(cpp_sizes) / sizeof(cpp_sizes[0]); ++i) {
			unsigned long rs = cnc_dllinterface_td_wire_size(i);
			CHECK(cpp_sizes[i] == rs, "wire_size[%u]: cpp=%lu rs=%lu", i, cpp_sizes[i], rs);
		}
		const unsigned long cpp_offsets[] = {
			offsetof(EventCallbackStruct, EventType),
			offsetof(EventCallbackStruct, GlyphXPlayerID),
			offsetof(EventCallbackStruct, Movie),
			offsetof(EventCallbackStruct, Movie.Theme),
			offsetof(EventCallbackStruct, Movie.Immediate),
			offsetof(CNCPlayerInfoStruct, House),
			offsetof(CNCPlayerInfoStruct, ColorIndex),
			offsetof(CNCPlayerInfoStruct, GlyphxPlayerID),
			offsetof(CNCPlayerInfoStruct, Team),
			offsetof(CNCPlayerInfoStruct, HomeCellX),
			offsetof(CNCPlayerInfoStruct, AllyFlags),
			offsetof(CNCPlayerInfoStruct, SpiedInfo),
			offsetof(CNCPlayerInfoStruct, SelectedID),
			offsetof(CNCPlayerInfoStruct, ActionWithSelected),
			offsetof(CNCPlayerInfoStruct, ActionWithSelectedCount),
			offsetof(CNCPlayerInfoStruct, IsRadarJammed),
			offsetof(CarryoverObjectStruct, Next),
			offsetof(CarryoverObjectStruct, RTTI),
		};
		for (unsigned int i = 0; i < sizeof(cpp_offsets) / sizeof(cpp_offsets[0]); ++i) {
			unsigned long rs = cnc_dllinterface_td_wire_offset(i);
			CHECK(cpp_offsets[i] == rs, "wire_offset[%u]: cpp=%lu rs=%lu", i, cpp_offsets[i], rs);
		}
	}

	std::printf("dllinterface_td_diff: %d checks, %d failures\n", checks, failures);
	return failures ? 1 : 0;
}
