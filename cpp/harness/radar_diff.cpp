// Differential harness: the shipped `REDALERT/RADAR.CPP` against the
// Rust translation of the same shipped source.
//
// The C++ side is `RADAR.CPP` compiled over `radarstub.h` -- the
// display base with the shipped coordinate arithmetic, real pixel
// pages, and the scripted house/session/object pools in
// `radarstub.cpp`. The Rust side is `cnc_radar` generated from the
// same source over the translated stub. Both are driven with the
// same setup and every recorded event, getter and plotted pixel is
// compared.
//
//   `One_Time` dims (`RADAR.CPP:148`), the activation state machine
//   (`:244`) and its `AI` counters (`:1649`), zoom geometry (`:870`,
//   `:986`), click conversion (`:1185`, `:1234`), pixel plotting
//   (`:1022`) with its renderers (`:646`, `:743`, `:803`), jam state
//   (`:1397`, `:1439`, `:2642`), the tactical button (`:1744`), and
//   the player-name/spy plates (`:2267`, `:2294`, `:2356`, `:2462`).
#include "radar.h"

#include <cstdio>
#include <new>
#include <cstring>

extern "C" {
const CNC_Radar_Record *CNC_Radar_Record_Get(void);
void CNC_Radar_Record_Reset(void);
void CNC_Radar_Set_Seen_Width(int width);
void CNC_Radar_Set_Map_Dims(int x, int y, int w, int h);
void CNC_Radar_Set_Tac_Leptons(int w, int h);
void CNC_Radar_Set_Tac_Pixel(int x, int y);
void CNC_Radar_Set_Tactical_Cell(int cell);
void CNC_Radar_Set_Desired_Cell(int cell);
void CNC_Radar_Set_Sidebar_Active(int active);
void CNC_Radar_Set_Debug_Unshroud(int value);
void CNC_Radar_Set_Display_Map_Result(int value);
void CNC_Radar_Set_Mouse(int x, int y);
void CNC_Radar_Set_Mouse_Q(int x, int y);
void CNC_Radar_Set_Logic_Pos(int x, int y);
void CNC_Radar_Set_Session_Type(int type);
void CNC_Radar_Set_Max_Players(int count);
void CNC_Radar_Add_Session_Player(int house);
void CNC_Radar_Add_House_List(int house);
void CNC_Radar_Set_Player(int house);
void CNC_Radar_Set_House_Active(int house, int value);
void CNC_Radar_Set_House_Spied(int house, int mask);
void CNC_Radar_Set_House_Name(int house, char const * name);
void CNC_Radar_Set_House_Counts(int house, int buildings, int units, int infantry);
void CNC_Radar_Set_House_Kills(int house, int other, int units, int buildings);
void CNC_Radar_Set_House_Flags(int house, int human, int defeated, int gps);
void CNC_Radar_Set_House_Ally_Mask(int house, int mask);
void CNC_Radar_Set_House_Remap(int house, int index);
void CNC_Radar_Set_Remap_Bar(int index, int value);
void CNC_Radar_Set_Cell_Color(int cell, int true_color, int false_color);
void CNC_Radar_Set_Cell_Mapped(int cell, int value);
void CNC_Radar_Set_Cell_Jammed(int cell, int mask);
void CNC_Radar_Set_Cell_Overlay(int cell, int overlay, int data);
void CNC_Radar_Set_Cell_TType(int cell, int ttype, int icon);
void CNC_Radar_Set_Cell_Clear_Icon(int cell, int icon);
void CNC_Radar_Set_Occupier(int cell, void * object);
void CNC_Radar_Set_Overlapper(int cell, int slot, void * object);
void CNC_Radar_Set_Cell_Object(void * object);
void *CNC_Radar_Make_Terrain(int sort_y, int icon_id);
void *CNC_Radar_Make_Infantry(int type, int house, int coord, int visible);
void *CNC_Radar_Make_Techno(int rtti, int coord, int visible, int selected);
void CNC_Radar_Set_Next(void * object, void * next);
void CNC_Radar_Set_Object_Action(void * object, int action);
void CNC_Radar_Set_Current_Object(void * object);
void CNC_Radar_Set_Overlay_Icon(int overlay, int icon_id);
void CNC_Radar_Set_Overlay_Flags(int overlay, int visible, int tiberium);
void CNC_Radar_Set_Template_Iconset(int ttype, int icon_id);
void CNC_Radar_Set_Template_Map(int ttype, int icon, int value);
void CNC_Radar_Clear_Logic(void);
int CNC_Radar_Logic_Pixel(int x, int y);
int CNC_Radar_Cell_Jammed(int cell);
int CNC_Radar_Cell_Is_Plot(int cell);
int CNC_Radar_Cell_Is_Cursor(int cell);
int CNC_Radar_Cell_Is_Mapped(int cell);
}

extern "C" {
const CNC_Radar_Record *cnc_radar_record(void);
void cnc_radar_record_reset(void);
void cnc_radar_one_time(void);
void cnc_radar_init_clear(void);
void cnc_radar_draw_it(int forced);
int cnc_radar_radar_activate(int control);
void cnc_radar_zoom_mode(int cell);
int cnc_radar_is_zoomable(void);
void cnc_radar_plot_radar_pixel(int cell);
void cnc_radar_radar_pixel(int cell);
int cnc_radar_click_in_radar(int *x, int *y, int change);
int cnc_radar_click_cell_calc(int x, int y);
int cnc_radar_cell_on_radar(int cell);
void cnc_radar_cell_xy_to_radar_pixel(int cellx, int celly, int *x, int *y);
void cnc_radar_mark_radar(int x1, int y1, int x2, int y2, int value, int barlen);
void cnc_radar_cursor_cell(int cell, int value);
int cnc_radar_jam_cell(int cell, int house);
int cnc_radar_unjam_cell(int cell, int house);
int cnc_radar_map_cell(int cell, int house, int check, int allies);
void cnc_radar_radar_cursor(int forced);
void cnc_radar_radar_anim(void);
void cnc_radar_ai(int *input, int x, int y);
int cnc_radar_rtactical_action(unsigned flags, int *key);
void cnc_radar_refresh_cells(int cell, short const *list);
void cnc_radar_set_radar_position(int cell);
int cnc_radar_radar_position(void);
void cnc_radar_set_map_dimensions(int x, int y, int w, int h);
void cnc_radar_set_tactical_position(unsigned coord);
void cnc_radar_render_terrain(int cell, int x, int y, int size);
void cnc_radar_render_infantry(int cell, int x, int y, int size);
void cnc_radar_render_overlay(int cell, int x, int y, int size);
void cnc_radar_player_names(int on);
int cnc_radar_spy_next_house(void);
int cnc_radar_draw_house_info(void);
void cnc_radar_draw_names(void);
void cnc_radar_activate_pulse(void);
int cnc_radar_is_radar_active(void);
int cnc_radar_is_radar_activating(void);
int cnc_radar_is_radar_existing(void);
int cnc_radar_get_jammed_house(int house);
int cnc_radar_get_jammed_player(int house);
void cnc_radar_set_jammed_house(int house, int jam);
void cnc_radar_set_jammed_player(int house, int jam);
void cnc_radar_flag_cell(int cell);
void cnc_radar_set_seen_width(int width);
void cnc_radar_set_map_dims(int x, int y, int w, int h);
void cnc_radar_set_tac_leptons(int w, int h);
void cnc_radar_set_tac_pixel(int x, int y);
void cnc_radar_set_tactical_cell(int cell);
void cnc_radar_set_desired_cell(int cell);
void cnc_radar_set_sidebar_active(int active);
void cnc_radar_set_debug_unshroud(int value);
void cnc_radar_set_display_map_result(int value);
void cnc_radar_set_mouse(int x, int y);
void cnc_radar_set_mouse_q(int x, int y);
void cnc_radar_set_logic_pos(int x, int y);
void cnc_radar_set_session_type(int type);
void cnc_radar_set_max_players(int count);
void cnc_radar_add_session_player(int house);
void cnc_radar_add_house_list(int house);
void cnc_radar_set_player(int house);
void cnc_radar_set_house_active(int house, int value);
void cnc_radar_set_house_spied(int house, int mask);
void cnc_radar_set_house_name(int house, char const *name);
void cnc_radar_set_house_counts(int house, int buildings, int units, int infantry);
void cnc_radar_set_house_kills(int house, int other, int units, int buildings);
void cnc_radar_set_house_flags(int house, int human, int defeated, int gps);
void cnc_radar_set_house_ally_mask(int house, int mask);
void cnc_radar_set_house_remap(int house, int index);
void cnc_radar_reset_state(void);
void cnc_radar_set_remap_bar(int index, int value);
void cnc_radar_set_cell_color(int cell, int true_color, int false_color);
void cnc_radar_set_cell_mapped(int cell, int value);
void cnc_radar_set_cell_jammed(int cell, int mask);
void cnc_radar_set_cell_overlay(int cell, int overlay, int data);
void cnc_radar_set_cell_ttype(int cell, int ttype, int icon);
void cnc_radar_set_cell_clear_icon(int cell, int icon);
void cnc_radar_set_occupier(int cell, void *object);
void cnc_radar_set_overlapper(int cell, int slot, void *object);
void cnc_radar_set_cell_object(void *object);
void *cnc_radar_make_terrain(int sort_y, int icon_id);
void *cnc_radar_make_infantry(int type, int house, unsigned coord, int visible);
void *cnc_radar_make_techno(int rtti, unsigned coord, int visible, int selected);
void cnc_radar_set_next(void *object, void *next);
void cnc_radar_set_object_action(void *object, int action);
void cnc_radar_set_current_object(void *object);
void cnc_radar_set_overlay_icon(int overlay, int icon_id);
void cnc_radar_set_overlay_flags(int overlay, int visible, int tiberium);
void cnc_radar_set_template_iconset(int ttype, int icon_id);
void cnc_radar_set_template_map(int ttype, int icon, int value);
void cnc_radar_clear_logic(void);
int cnc_radar_logic_pixel(int x, int y);
int cnc_radar_cell_jammed(int cell);
int cnc_radar_cell_is_plot(int cell);
int cnc_radar_cell_is_cursor(int cell);
int cnc_radar_cell_is_mapped(int cell);
void cnc_radar_set_radar_view(unsigned x, unsigned y, unsigned cell_w,
	unsigned cell_h, unsigned cell, int zoom, unsigned base_x,
	unsigned base_y, unsigned width, unsigned height, int zoomed);
unsigned cnc_radar_radar_x(void);
unsigned cnc_radar_radar_y(void);
unsigned cnc_radar_radar_cell(void);
unsigned cnc_radar_base_x(void);
unsigned cnc_radar_base_y(void);
int cnc_radar_zoom_factor(void);
int cnc_radar_is_zoomed(void);
int cnc_radar_is_player_names(void);
int cnc_radar_is_house_spy(void);
int cnc_radar_spying_on(void);
unsigned cnc_radar_pixel_ptr(void);
int cnc_radar_special_frame(void);
int cnc_radar_anim_frame(void);
int cnc_radar_pulse_frame(void);
unsigned cnc_radar_jammed_mask(void);
unsigned cnc_radar_display_is_to_redraw(void);
void cnc_radar_set_anim_frame(int frame);
void cnc_radar_set_special_frame(int frame);
int cnc_radar_rad_x(void);
int cnc_radar_rad_y(void);
int cnc_radar_rad_width(void);
int cnc_radar_rad_height(void);
int cnc_radar_rad_iwidth(void);
int cnc_radar_rad_iheight(void);
int cnc_radar_rad_off_x(void);
int cnc_radar_rad_off_y(void);
int cnc_radar_xy_cell(int x, int y);
int cnc_radar_cell_x(int cell);
int cnc_radar_cell_y(int cell);
int cnc_radar_coord_cell(unsigned coord);
unsigned cnc_radar_cell_coord(int cell);
int cnc_radar_lepton_to_cell(int lepton);
}

static int Checks = 0;
static int Failures = 0;
static int CaseIndex = 0;
static const char *CurrentStep = "";

static void Check(const char *field, long long cpp_value, long long rust_value)
{
	Checks++;
	if (cpp_value != rust_value) {
		Failures++;
		std::printf("FAIL case %d %s: %s C++=%lld Rust=%lld\n",
			CaseIndex, CurrentStep, field, cpp_value, rust_value);
	}
}

static void CheckExpected(const char *field, long long value, long long expected)
{
	Checks++;
	if (value != expected) {
		Failures++;
		std::printf("FAIL case %d %s: %s value=%lld expected=%lld\n",
			CaseIndex, CurrentStep, field, value, expected);
	}
}

static CNC_Radar_Record CppRecord(void)
{
	CNC_Radar_Record copy;
	std::memcpy(&copy, CNC_Radar_Record_Get(), sizeof(copy));
	return copy;
}

static CNC_Radar_Record RustRecord(void)
{
	CNC_Radar_Record copy;
	std::memcpy(&copy, cnc_radar_record(), sizeof(copy));
	return copy;
}

static void CompareRecords(const CNC_Radar_Record &cpp,
	const CNC_Radar_Record &rust)
{
	Check("overflow", cpp.Overflow, rust.Overflow);
	Check("events_count", cpp.EventsCount, rust.EventsCount);
	if (cpp.EventsCount != rust.EventsCount) {
		for (int i = 0; i < cpp.EventsCount && i < 64; i++) {
			const CNC_Radar_Event &a = cpp.Events[i];
			std::printf("  cpp event %d {%d,%d,%d,%d,%d,%d}\n", i,
				a.Code, a.A, a.B, a.C, a.D, a.E);
		}
		for (int i = 0; i < rust.EventsCount && i < 64; i++) {
			const CNC_Radar_Event &b = rust.Events[i];
			std::printf("  rust event %d {%d,%d,%d,%d,%d,%d}\n", i,
				b.Code, b.A, b.B, b.C, b.D, b.E);
		}
	}
	int common = cpp.EventsCount < rust.EventsCount
		? cpp.EventsCount : rust.EventsCount;
	if (common > 8192) common = 8192;
	for (int i = 0; i < common; i++) {
		const CNC_Radar_Event &a = cpp.Events[i];
		const CNC_Radar_Event &b = rust.Events[i];
		if (a.Code != b.Code || a.A != b.A || a.B != b.B || a.C != b.C ||
			a.D != b.D || a.E != b.E) {
			Checks++;
			Failures++;
			std::printf(
				"FAIL case %d %s: event %d C++={%d,%d,%d,%d,%d,%d} "
				"Rust={%d,%d,%d,%d,%d,%d}\n",
				CaseIndex, CurrentStep, i, a.Code, a.A, a.B, a.C, a.D,
				a.E, b.Code, b.A, b.B, b.C, b.D, b.E);
			return;
		}
	}
	Checks++;
}

static void BeginCase(const char *step)
{
	CaseIndex++;
	CurrentStep = step;
	new (&Map) MapClass();
	CNC_Radar_Record_Reset();
	cnc_radar_reset_state();
}

// The common setup both sides receive, in the same order.
static void SetupCommon(void)
{
	CNC_Radar_Set_Seen_Width(640);
	cnc_radar_set_seen_width(640);
	CNC_Radar_Set_Map_Dims(0, 0, 128, 128);
	cnc_radar_set_map_dims(0, 0, 128, 128);
	CNC_Radar_Set_Sidebar_Active(1);
	cnc_radar_set_sidebar_active(1);
	CNC_Radar_Set_Session_Type(GAME_NORMAL);
	cnc_radar_set_session_type(GAME_NORMAL);
	CNC_Radar_Set_Player(HOUSE_SPAIN);
	cnc_radar_set_player(HOUSE_SPAIN);
	CNC_Radar_Clear_Logic();
	cnc_radar_clear_logic();
}

static void CompareRadFields(void)
{
	Check("rad_x", Map.RadX, cnc_radar_rad_x());
	Check("rad_y", Map.RadY, cnc_radar_rad_y());
	Check("rad_width", Map.RadWidth, cnc_radar_rad_width());
	Check("rad_height", Map.RadHeight, cnc_radar_rad_height());
	Check("rad_iwidth", Map.RadIWidth, cnc_radar_rad_iwidth());
	Check("rad_iheight", Map.RadIHeight, cnc_radar_rad_iheight());
	Check("rad_off_x", Map.RadOffX, cnc_radar_rad_off_x());
	Check("rad_off_y", Map.RadOffY, cnc_radar_rad_off_y());
}

static void CompareRecordsNow(const char *step)
{
	CurrentStep = step;
	CompareRecords(CppRecord(), RustRecord());
}

// --- One_Time / Init_Clear / Draw_It ---------------------------------------

static void RunOneTime(void)
{
	BeginCase("one_time");
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	CompareRadFields();
	CheckExpected("rad_x", Map.RadX, 480);
	CheckExpected("rad_y", Map.RadY, 14);
	CheckExpected("rad_width", Map.RadWidth, 160);
	CheckExpected("rad_height", Map.RadHeight, 140);
	CheckExpected("rad_iwidth", Map.RadIWidth, 146);
	CheckExpected("rad_iheight", Map.RadIHeight, 130);
	Check("radar_position", Map.Radar_Position(),
		cnc_radar_radar_position());
	CompareRecordsNow("one_time");
}

static void RunInitClearDrawIt(void)
{
	BeginCase("init_clear_draw_it");
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	CNC_Radar_Set_Tactical_Cell(0);
	cnc_radar_set_tactical_cell(0);
	Map.Init_Clear();
	cnc_radar_init_clear();
	Check("is_zoomed", Map.Is_Zoomed(), cnc_radar_is_zoomed());
	CheckExpected("is_zoomed", Map.Is_Zoomed(), 1);
	Map.Draw_It(true);
	cnc_radar_draw_it(1);
	CompareRecordsNow("init_clear_draw_it");
}

// --- Radar_Activate + AI ----------------------------------------------------

static void RunActivateAI(void)
{
	BeginCase("activate_ai");
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	// Turn on: activating from frame 0 (radar does not exist yet).
	Map.Radar_Activate(1);
	cnc_radar_radar_activate(1);
	int key_cpp = 0;
	int key_rust = 0;
	for (int i = 0; i < 25; i++) {
		Map.AI(key_cpp, 0, 0);
		cnc_radar_ai(&key_rust, 0, 0);
	}
	CheckExpected("anim_frame", cnc_radar_anim_frame(), 22);
	Check("existing", Map.Is_Radar_Existing() ? 1 : 0,
		cnc_radar_is_radar_existing());
	Check("active", Map.Is_Radar_Active() ? 1 : 0,
		cnc_radar_is_radar_active());
	Check("activating", Map.Is_Radar_Activating() ? 1 : 0,
		cnc_radar_is_radar_activating());
	CheckExpected("existing", Map.Is_Radar_Existing() ? 1 : 0, 1);
	// Turn off and run the deactivation animation out.
	Map.Radar_Activate(0);
	cnc_radar_radar_activate(0);
	for (int i = 0; i < 25; i++) {
		Map.AI(key_cpp, 0, 0);
		cnc_radar_ai(&key_rust, 0, 0);
	}
	CheckExpected("anim_frame_off", cnc_radar_anim_frame(), 24);
	Check("active_off", Map.Is_Radar_Active() ? 1 : 0,
		cnc_radar_is_radar_active());
	CompareRecordsNow("activate_ai");
}

static void RunActivateModes(void)
{
	BeginCase("activate_modes");
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	// Sidebar inactive: activate(1) routes to activate(3).
	CNC_Radar_Set_Sidebar_Active(0);
	cnc_radar_set_sidebar_active(0);
	Map.Radar_Activate(1);
	cnc_radar_radar_activate(1);
	Check("active_sidebar_off", Map.Is_Radar_Active() ? 1 : 0,
		cnc_radar_is_radar_active());
	// Mode 2 with a normal session disables the zoom button.
	CNC_Radar_Set_Sidebar_Active(1);
	cnc_radar_set_sidebar_active(1);
	CNC_Radar_Set_Session_Type(GAME_NORMAL);
	cnc_radar_set_session_type(GAME_NORMAL);
	Map.Radar_Activate(2);
	cnc_radar_radar_activate(2);
	Check("active_mode2", Map.Is_Radar_Active() ? 1 : 0,
		cnc_radar_is_radar_active());
	// Mode 4 removes the radar entirely.
	Map.Radar_Activate(3);
	cnc_radar_radar_activate(3);
	Map.Radar_Activate(4);
	cnc_radar_radar_activate(4);
	Check("existing_mode4", Map.Is_Radar_Existing() ? 1 : 0,
		cnc_radar_is_radar_existing());
	// Toggle.
	Map.Radar_Activate(-1);
	cnc_radar_radar_activate(-1);
	Check("active_toggle", Map.Is_Radar_Active() ? 1 : 0,
		cnc_radar_is_radar_active());
	CompareRecordsNow("activate_modes");
}

// --- Geometry ---------------------------------------------------------------

// Drive both sides to the zoomed view through the shipped path:
// map dims 48x43, Zoom_Mode centred on cell (30,40). With the shipped
// One_Time dims (RadIWidth 146, RadIHeight 130) that gives ZoomFactor
// 3, Base (1,0), RadarWidth 144, RadarHeight 129, RadarX/Y confined
// to (0,0) by Confine_Rect against the 48x43 map.
static void SetupZoomedView(void)
{
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	CNC_Radar_Set_Map_Dims(0, 0, 48, 43);
	cnc_radar_set_map_dims(0, 0, 48, 43);
	Map.Zoom_Mode(XY_Cell(30, 40));
	cnc_radar_zoom_mode(XY_Cell(30, 40));
	Map.Radar_Activate(3);
	cnc_radar_radar_activate(3);
	CNC_Radar_Record_Reset();
	cnc_radar_record_reset();
}

static void RunClickGeometry(void)
{
	BeginCase("click_geometry");
	SetupZoomedView();
	Check("zoom_factor", 3, cnc_radar_zoom_factor());
	Check("base_x", 1, cnc_radar_base_x());
	Check("base_y", 0, cnc_radar_base_y());
	Check("radar_x", 0, cnc_radar_radar_x());
	Check("radar_y", 0, cnc_radar_radar_y());

	struct ClickCase { int X; int Y; int Change; };
	static const ClickCase kCases[] = {
		{480 + 6 + 1 + 31, 14 + 7 + 0 + 16, 1},  // inside
		{480 + 6 + 1 + 31, 14 + 7 + 0 + 16, 0},  // inside, no change
		{480 + 6 + 200, 14 + 7, 1},              // outside inner width
		{0, 0, 1},                               // far outside
	};
	for (unsigned i = 0; i < sizeof(kCases) / sizeof(kCases[0]); i++) {
		int cx = kCases[i].X;
		int cy = kCases[i].Y;
		int rx = kCases[i].X;
		int ry = kCases[i].Y;
		int cpp_result = Map.Click_In_Radar(cx, cy, kCases[i].Change != 0);
		int rust_result = cnc_radar_click_in_radar(&rx, &ry, kCases[i].Change);
		Check("click_result", cpp_result, rust_result);
		Check("click_x", cx, rx);
		Check("click_y", cy, ry);
	}
	CheckExpected("click_result0", Map.Click_In_Radar(
		*(new int(480 + 6 + 1 + 31)), *(new int(14 + 7 + 0 + 16)), true), 1);
	int cpp_cell = Map.Click_Cell_Calc(480 + 6 + 1 + 31, 14 + 7 + 0 + 16);
	int rust_cell = cnc_radar_click_cell_calc(480 + 6 + 1 + 31, 14 + 7 + 0 + 16);
	Check("click_cell", cpp_cell, rust_cell);
	CheckExpected("click_cell", cpp_cell, 10 + (5 << 7));
	CompareRecordsNow("click_geometry");
}

static void RunClickMinusOne(void)
{
	BeginCase("click_minus_one");
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	// Map 40x43: zoomed RadarWidth shrinks to 120 with BaseX 13, so a
	// click can be inside RadIWidth yet past RadarWidth+Zoom-1.
	CNC_Radar_Set_Map_Dims(0, 0, 40, 43);
	cnc_radar_set_map_dims(0, 0, 40, 43);
	Map.Zoom_Mode(XY_Cell(0, 0));
	cnc_radar_zoom_mode(0);
	Map.Radar_Activate(3);
	cnc_radar_radar_activate(3);
	CNC_Radar_Record_Reset();
	cnc_radar_record_reset();
	Check("base_x40", 13, cnc_radar_base_x());
	int cx = 480 + 6 + 13 + 125;
	int cy = 14 + 7 + 0 + 5;
	int rx = cx;
	int ry = cy;
	int cpp_result = Map.Click_In_Radar(cx, cy, true);
	int rust_result = cnc_radar_click_in_radar(&rx, &ry, 1);
	Check("minus_one_result", cpp_result, rust_result);
	CheckExpected("minus_one_result", cpp_result, -1);
	Check("minus_one_cell", Map.Click_Cell_Calc(cx, cy),
		cnc_radar_click_cell_calc(rx, ry));
	CheckExpected("minus_one_cell", Map.Click_Cell_Calc(cx, cy), -1);
	CompareRecordsNow("click_minus_one");
}

static void RunClickFallback(void)
{
	BeginCase("click_fallback");
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	// Radar inactive: clicks fall through to Display::Click_Cell_Calc.
	CNC_Radar_Set_Tac_Pixel(0, 0);
	cnc_radar_set_tac_pixel(0, 0);
	CNC_Radar_Set_Tac_Leptons(32767, 32767);
	cnc_radar_set_tac_leptons(32767, 32767);
	CNC_Radar_Set_Tactical_Cell(0);
	cnc_radar_set_tactical_cell(0);
	int cpp_cell = Map.Click_Cell_Calc(24, 24);
	int rust_cell = cnc_radar_click_cell_calc(24, 24);
	Check("fallback_cell", cpp_cell, rust_cell);
	CheckExpected("fallback_cell", cpp_cell, 1 + (1 << 7));
	int cpp_far = Map.Click_Cell_Calc(100000, 24);
	int rust_far = cnc_radar_click_cell_calc(100000, 24);
	Check("fallback_far", cpp_far, rust_far);
	CheckExpected("fallback_far", cpp_far, -1);
	CompareRecordsNow("click_fallback");
}

static void RunZoomMode(void)
{
	BeginCase("zoom_mode");
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	Check("zoomable", Map.Is_Zoomable() ? 1 : 0, cnc_radar_is_zoomable());
	CheckExpected("zoomable", Map.Is_Zoomable() ? 1 : 0, 1);
	// IsZoomed starts true (ctor): first toggle goes to unzoomed.
	Map.Zoom_Mode(XY_Cell(0, 0));
	cnc_radar_zoom_mode(0);
	Check("zoomed1", Map.Is_Zoomed(), cnc_radar_is_zoomed());
	CheckExpected("zoomed1", Map.Is_Zoomed(), 0);
	CheckExpected("zoom_factor1", cnc_radar_zoom_factor(), 1);
	CheckExpected("base_x1", cnc_radar_base_x(), 11);
	CheckExpected("base_y1", cnc_radar_base_y(), 3);
	// Toggle back to zoomed.
	Map.Zoom_Mode(XY_Cell(0, 0));
	cnc_radar_zoom_mode(0);
	Check("zoomed2", Map.Is_Zoomed(), cnc_radar_is_zoomed());
	CheckExpected("zoomed2", Map.Is_Zoomed(), 1);
	CheckExpected("zoom_factor2", cnc_radar_zoom_factor(), 3);
	CheckExpected("base_x2", cnc_radar_base_x(), 1);
	CheckExpected("base_y2", cnc_radar_base_y(), 0);
	CompareRecordsNow("zoom_mode");
}

static void RunCellOnRadarAndPixel(void)
{
	BeginCase("cell_on_radar");
	SetupZoomedView();
	static const int kCells[] = {
		0 + (0 << 7), 48 + (0 << 7), 49 + (0 << 7),
		0 + (43 << 7), 0 + (44 << 7), -1, 20000,
	};
	static const int kExpected[] = {1, 1, 0, 1, 0, 0, 0};
	for (unsigned i = 0; i < sizeof(kCells) / sizeof(kCells[0]); i++) {
		Check("cell_on_radar", Map.Cell_On_Radar(kCells[i]) ? 1 : 0,
			cnc_radar_cell_on_radar(kCells[i]));
		CheckExpected("cell_on_radar", Map.Cell_On_Radar(kCells[i]) ? 1 : 0,
			kExpected[i]);
	}
	int cx = 0, cy = 0, rx = 0, ry = 0;
	Map.Cell_XY_To_Radar_Pixel(15, 25, cx, cy);
	cnc_radar_cell_xy_to_radar_pixel(15, 25, &rx, &ry);
	Check("xy_pixel_x", cx, rx);
	Check("xy_pixel_y", cy, ry);
	CheckExpected("xy_pixel_x", cx, 45);
	CheckExpected("xy_pixel_y", cy, 75);
	Map.Radar_Pixel(0);
	cnc_radar_radar_pixel(0);
	Check("pixel_ptr", 1, cnc_radar_pixel_ptr());
	Check("cell_is_plot", CNC_Radar_Cell_Is_Plot(0), cnc_radar_cell_is_plot(0));
	CheckExpected("cell_is_plot", CNC_Radar_Cell_Is_Plot(0), 1);
	Map.Radar_Pixel(49);
	cnc_radar_radar_pixel(49);
	Check("pixel_ptr_off", 1, cnc_radar_pixel_ptr());
	CompareRecordsNow("cell_on_radar");
}

// --- Plot_Radar_Pixel --------------------------------------------------------

static void SetupPlotView(void)
{
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	Map.Zoom_Mode(XY_Cell(0, 0));
	cnc_radar_zoom_mode(0);
	Map.Radar_Activate(3);
	cnc_radar_radar_activate(3);
	CNC_Radar_Clear_Logic();
	cnc_radar_clear_logic();
	CNC_Radar_Record_Reset();
	cnc_radar_record_reset();
}

static void CompareLogicPixels(int x1, int y1, int x2, int y2)
{
	for (int y = y1; y <= y2; y++) {
		for (int x = x1; x <= x2; x++) {
			Check("logic_pixel", HidPage.Get_Pixel(x, y),
				cnc_radar_logic_pixel(x, y));
		}
	}
}

static void RunPlotMapped(void)
{
	BeginCase("plot_mapped");
	SetupPlotView();
	int cell = XY_Cell(5, 5);
	CNC_Radar_Set_Cell_Mapped(cell, 1);
	cnc_radar_set_cell_mapped(cell, 1);
	CNC_Radar_Set_Cell_Color(cell, 77, 66);
	cnc_radar_set_cell_color(cell, 77, 66);
	Map.Plot_Radar_Pixel(cell);
	cnc_radar_plot_radar_pixel(cell);
	int px = Map.RadX + Map.RadOffX + 11 + 5 * 1;
	int py = Map.RadY + Map.RadOffY + 3 + 5 * 1;
	Check("plot_pixel", HidPage.Get_Pixel(px, py), cnc_radar_logic_pixel(px, py));
	CheckExpected("plot_pixel", HidPage.Get_Pixel(px, py), 77);
	CompareRecordsNow("plot_mapped");
}

static void RunPlotUnmappedAndJammed(void)
{
	BeginCase("plot_unmapped");
	SetupPlotView();
	int cell = XY_Cell(6, 5);
	CNC_Radar_Set_Cell_Mapped(cell, 0);
	cnc_radar_set_cell_mapped(cell, 0);
	CNC_Radar_Set_Cell_Color(cell, 77, 66);
	cnc_radar_set_cell_color(cell, 77, 66);
	Map.Plot_Radar_Pixel(cell);
	cnc_radar_plot_radar_pixel(cell);
	int px = Map.RadX + Map.RadOffX + 11 + 6;
	int py = Map.RadY + Map.RadOffY + 3 + 5;
	CheckExpected("plot_pixel", HidPage.Get_Pixel(px, py), BLACK);
	CompareRecordsNow("plot_unmapped");

	BeginCase("plot_jammed_other");
	SetupPlotView();
	cell = XY_Cell(7, 5);
	CNC_Radar_Set_Cell_Mapped(cell, 1);
	cnc_radar_set_cell_mapped(cell, 1);
	CNC_Radar_Set_Cell_Color(cell, 77, 66);
	cnc_radar_set_cell_color(cell, 77, 66);
	CNC_Radar_Set_Cell_Jammed(cell, 1 << HOUSE_USSR);
	cnc_radar_set_cell_jammed(cell, 1 << HOUSE_USSR);
	Map.Plot_Radar_Pixel(cell);
	cnc_radar_plot_radar_pixel(cell);
	px = Map.RadX + Map.RadOffX + 11 + 7;
	CheckExpected("plot_pixel", HidPage.Get_Pixel(px, py), BLACK);
	CompareRecordsNow("plot_jammed_other");
}

static void RunPlotUsJammingInfantry(void)
{
	BeginCase("plot_us_jamming");
	SetupPlotView();
	int cell = XY_Cell(5, 5);
	CNC_Radar_Set_Cell_Mapped(cell, 1);
	cnc_radar_set_cell_mapped(cell, 1);
	CNC_Radar_Set_Cell_Color(cell, TBLACK, 66);
	cnc_radar_set_cell_color(cell, TBLACK, 66);
	CNC_Radar_Set_Cell_Jammed(cell, 1 << HOUSE_SPAIN);
	cnc_radar_set_cell_jammed(cell, 1 << HOUSE_SPAIN);
	CNC_Radar_Set_Remap_Bar(HOUSE_USSR, 55);
	cnc_radar_set_remap_bar(HOUSE_USSR, 55);
	CNC_Radar_Set_House_Remap(HOUSE_USSR, HOUSE_USSR);
	cnc_radar_set_house_remap(HOUSE_USSR, HOUSE_USSR);
	void *cpp_obj = CNC_Radar_Make_Infantry(INFANTRY_E1, HOUSE_USSR,
		Cell_Coord(cell), 1);
	void *rust_obj = cnc_radar_make_infantry(INFANTRY_E1, HOUSE_USSR,
		cnc_radar_cell_coord(cell), 1);
	CNC_Radar_Set_Occupier(cell, cpp_obj);
	cnc_radar_set_occupier(cell, rust_obj);
	Map.Plot_Radar_Pixel(cell);
	cnc_radar_plot_radar_pixel(cell);
	int px = Map.RadX + Map.RadOffX + 11 + 5;
	int py = Map.RadY + Map.RadOffY + 3 + 5;
	Check("plot_pixel", HidPage.Get_Pixel(px, py), cnc_radar_logic_pixel(px, py));
	CheckExpected("plot_pixel", HidPage.Get_Pixel(px, py), 55);
	CompareRecordsNow("plot_us_jamming");
}

static void RunPlotTemplate(void)
{
	BeginCase("plot_template");
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	CNC_Radar_Set_Map_Dims(0, 0, 48, 43);
	cnc_radar_set_map_dims(0, 0, 48, 43);
	Map.Zoom_Mode(XY_Cell(0, 0));
	cnc_radar_zoom_mode(0);
	Map.Radar_Activate(3);
	cnc_radar_radar_activate(3);
	CNC_Radar_Clear_Logic();
	cnc_radar_clear_logic();
	CNC_Radar_Record_Reset();
	cnc_radar_record_reset();
	int cell = XY_Cell(2, 2);
	CNC_Radar_Set_Cell_Mapped(cell, 1);
	cnc_radar_set_cell_mapped(cell, 1);
	CNC_Radar_Set_Cell_Color(cell, TBLACK, 66);
	cnc_radar_set_cell_color(cell, TBLACK, 66);
	CNC_Radar_Set_Cell_TType(cell, 5, 7);
	cnc_radar_set_cell_ttype(cell, 5, 7);
	CNC_Radar_Set_Cell_Clear_Icon(cell, 3);
	cnc_radar_set_cell_clear_icon(cell, 3);
	CNC_Radar_Set_Template_Iconset(5, 0);
	cnc_radar_set_template_iconset(5, 0);
	CNC_Radar_Set_Template_Map(5, 7, 2);
	cnc_radar_set_template_map(5, 7, 2);
	CNC_Radar_Set_Template_Iconset(TEMPLATE_CLEAR1, 1);
	cnc_radar_set_template_iconset(TEMPLATE_CLEAR1, 1);
	Map.Plot_Radar_Pixel(cell);
	cnc_radar_plot_radar_pixel(cell);
	int px = Map.RadX + Map.RadOffX + 1 + 2 * 3;
	int py = Map.RadY + Map.RadOffY + 0 + 2 * 3;
	CompareLogicPixels(px, py, px + 8, py + 8);
	CompareRecordsNow("plot_template");
}

static void RunRenderTerrainInfantryOverlay(void)
{
	BeginCase("renderers");
	SetupPlotView();
	int cell = XY_Cell(5, 5);
	void *cpp_terr = CNC_Radar_Make_Terrain(10, 1);
	void *rust_terr = cnc_radar_make_terrain(10, 1);
	CNC_Radar_Set_Occupier(cell, cpp_terr);
	cnc_radar_set_occupier(cell, rust_terr);
	Map.Render_Terrain(cell, 100, 100, 1);
	cnc_radar_render_terrain(cell, 100, 100, 1);
	Check("terrain_pixel", HidPage.Get_Pixel(100, 100),
		cnc_radar_logic_pixel(100, 100));
	CheckExpected("terrain_pixel", HidPage.Get_Pixel(100, 100), 21);
	CNC_Radar_Set_Remap_Bar(HOUSE_USSR, 55);
	cnc_radar_set_remap_bar(HOUSE_USSR, 55);
	CNC_Radar_Set_Remap_Bar(HOUSE_SPAIN, 99);
	cnc_radar_set_remap_bar(HOUSE_SPAIN, 99);
	CNC_Radar_Set_House_Remap(HOUSE_USSR, HOUSE_USSR);
	cnc_radar_set_house_remap(HOUSE_USSR, HOUSE_USSR);
	void *cpp_spy = CNC_Radar_Make_Infantry(INFANTRY_SPY, HOUSE_USSR,
		Cell_Coord(cell), 1);
	void *rust_spy = cnc_radar_make_infantry(INFANTRY_SPY, HOUSE_USSR,
		cnc_radar_cell_coord(cell), 1);
	CNC_Radar_Set_Occupier(cell, cpp_spy);
	cnc_radar_set_occupier(cell, rust_spy);
	Map.Render_Infantry(cell, 100, 100, 3);
	cnc_radar_render_infantry(cell, 100, 100, 3);
	Check("spy_pixel", HidPage.Get_Pixel(102, 102),
		cnc_radar_logic_pixel(102, 102));
	CheckExpected("spy_pixel", HidPage.Get_Pixel(102, 102), 99);
	CNC_Radar_Set_Cell_Overlay(cell, OVERLAY_GOLD1, 0);
	cnc_radar_set_cell_overlay(cell, OVERLAY_GOLD1, 0);
	CNC_Radar_Set_Overlay_Flags(OVERLAY_GOLD1, 1, 1);
	cnc_radar_set_overlay_flags(OVERLAY_GOLD1, 1, 1);
	CNC_Radar_Set_Overlay_Icon(OVERLAY_GOLD1, 2);
	cnc_radar_set_overlay_icon(OVERLAY_GOLD1, 2);
	Map.Render_Overlay(cell, 100, 100, 3);
	cnc_radar_render_overlay(cell, 100, 100, 3);
	CompareLogicPixels(100, 100, 108, 108);
	CompareRecordsNow("renderers");
}

// --- Jam state ---------------------------------------------------------------

static void RunJamUnjam(void)
{
	BeginCase("jam_unjam");
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	Map.Radar_Activate(3);
	cnc_radar_radar_activate(3);
	CNC_Radar_Record_Reset();
	cnc_radar_record_reset();
	int cell = XY_Cell(3, 3);
	int cpp_result = Map.Jam_Cell(cell, PlayerPtr) ? 1 : 0;
	int rust_result = cnc_radar_jam_cell(cell, HOUSE_SPAIN);
	Check("jam_result", cpp_result, rust_result);
	Check("jam_mask", CNC_Radar_Cell_Jammed(cell), cnc_radar_cell_jammed(cell));
	CheckExpected("jam_mask", CNC_Radar_Cell_Jammed(cell), 1 << HOUSE_SPAIN);
	Check("jam_plot", CNC_Radar_Cell_Is_Plot(cell), cnc_radar_cell_is_plot(cell));
	cpp_result = Map.Jam_Cell(cell, HouseClass::As_Pointer(HOUSE_USSR)) ? 1 : 0;
	rust_result = cnc_radar_jam_cell(cell, HOUSE_USSR);
	Check("jam_other_result", cpp_result, rust_result);
	CheckExpected("jam_other_mask", CNC_Radar_Cell_Jammed(cell),
		(1 << HOUSE_SPAIN) | (1 << HOUSE_USSR));
	int cpp_unjam = Map.UnJam_Cell(cell, HouseClass::As_Pointer(HOUSE_USSR)) ? 1 : 0;
	int rust_unjam = cnc_radar_unjam_cell(cell, HOUSE_USSR);
	Check("unjam_result", cpp_unjam, rust_unjam);
	CheckExpected("unjam_mask", CNC_Radar_Cell_Jammed(cell), 1 << HOUSE_SPAIN);
	CompareRecordsNow("jam_unjam");
}

static void RunJamGlyphx(void)
{
	BeginCase("jam_glyphx");
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	Map.Radar_Activate(3);
	cnc_radar_radar_activate(3);
	CNC_Radar_Set_Session_Type(GAME_GLYPHX_MULTIPLAYER);
	cnc_radar_set_session_type(GAME_GLYPHX_MULTIPLAYER);
	CNC_Radar_Add_Session_Player(HOUSE_USSR);
	cnc_radar_add_session_player(HOUSE_USSR);
	CNC_Radar_Add_Session_Player(HOUSE_GREECE);
	cnc_radar_add_session_player(HOUSE_GREECE);
	CNC_Radar_Set_House_Flags(HOUSE_USSR, 1, 0, 0);
	cnc_radar_set_house_flags(HOUSE_USSR, 1, 0, 0);
	CNC_Radar_Set_House_Flags(HOUSE_GREECE, 1, 0, 0);
	cnc_radar_set_house_flags(HOUSE_GREECE, 1, 0, 0);
	CNC_Radar_Set_House_Ally_Mask(HOUSE_USSR, 1 << HOUSE_GREECE);
	cnc_radar_set_house_ally_mask(HOUSE_USSR, 1 << HOUSE_GREECE);
	CNC_Radar_Record_Reset();
	cnc_radar_record_reset();
	int cell = XY_Cell(4, 4);
	Map.Jam_Cell(cell, HouseClass::As_Pointer(HOUSE_USSR));
	cnc_radar_jam_cell(cell, HOUSE_USSR);
	CompareRecordsNow("jam_glyphx");
}

static void RunJammedMask(void)
{
	BeginCase("jammed_mask");
	SetupCommon();
	CNC_Radar_Add_House_List(HOUSE_USSR);
	cnc_radar_add_house_list(HOUSE_USSR);
	CNC_Radar_Add_House_List(HOUSE_GREECE);
	cnc_radar_add_house_list(HOUSE_GREECE);
	Map.Set_Jammed(HOUSE_USSR, true);
	cnc_radar_set_jammed_house(HOUSE_USSR, 1);
	Map.Set_Jammed(HouseClass::As_Pointer(HOUSE_GREECE), true);
	cnc_radar_set_jammed_player(HOUSE_GREECE, 1);
	Check("jammed_ussr", Map.Get_Jammed(HOUSE_USSR) ? 1 : 0,
		cnc_radar_get_jammed_house(HOUSE_USSR));
	Check("jammed_greece", Map.Get_Jammed(HouseClass::As_Pointer(HOUSE_GREECE)) ? 1 : 0,
		cnc_radar_get_jammed_player(HOUSE_GREECE));
	Check("jammed_spain", Map.Get_Jammed(HOUSE_SPAIN) ? 1 : 0,
		cnc_radar_get_jammed_house(HOUSE_SPAIN));
	Check("mask", (1 << HOUSE_USSR) | (1 << HOUSE_GREECE), cnc_radar_jammed_mask());
	CNC_Radar_Set_House_Flags(HOUSE_USSR, 0, 0, 1);
	cnc_radar_set_house_flags(HOUSE_USSR, 0, 0, 1);
	Check("jammed_gps", Map.Get_Jammed(HouseClass::As_Pointer(HOUSE_USSR)) ? 1 : 0,
		cnc_radar_get_jammed_player(HOUSE_USSR));
	CheckExpected("jammed_gps", Map.Get_Jammed(HouseClass::As_Pointer(HOUSE_USSR)) ? 1 : 0, 0);
	Map.Set_Jammed(HOUSE_USSR, false);
	cnc_radar_set_jammed_house(HOUSE_USSR, 0);
	Check("mask_cleared", Map.Get_Jammed(HOUSE_USSR) ? 1 : 0,
		cnc_radar_get_jammed_house(HOUSE_USSR));
	CompareRecordsNow("jammed_mask");
}

// --- RTactical action ----------------------------------------------------------

static void RunActionInactive(void)
{
	BeginCase("action_sidebar_off");
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	CNC_Radar_Set_Sidebar_Active(0);
	cnc_radar_set_sidebar_active(0);
	CNC_Radar_Set_Cell_Mapped(XY_Cell(5, 5), 0);
	cnc_radar_set_cell_mapped(XY_Cell(5, 5), 0);
	int key_cpp = 0;
	int key_rust = 0;
	int cpp_result = RadarClass::CNC_Button().CNC_Action(LEFTPRESS, key_cpp);
	int rust_result = cnc_radar_rtactical_action(LEFTPRESS, &key_rust);
	Check("action_result", cpp_result, rust_result);
	CheckExpected("action_result", cpp_result, 0);
	CompareRecordsNow("action_sidebar_off");
}

static void RunActionPlayerNames(void)
{
	BeginCase("action_player_names");
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	Map.Radar_Activate(3);
	cnc_radar_radar_activate(3);
	Map.Player_Names(true);
	cnc_radar_player_names(1);
	CNC_Radar_Record_Reset();
	cnc_radar_record_reset();
	int key_cpp = 7;
	int key_rust = 7;
	int cpp_result = RadarClass::CNC_Button().CNC_Action(0, key_cpp);
	int rust_result = cnc_radar_rtactical_action(0, &key_rust);
	Check("action_result", cpp_result, rust_result);
	CheckExpected("action_result", cpp_result, 1);
	CompareRecordsNow("action_player_names");
}

static void RunActionClickNoSelection(void)
{
	BeginCase("action_click");
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	CNC_Radar_Set_Map_Dims(0, 0, 48, 43);
	cnc_radar_set_map_dims(0, 0, 48, 43);
	Map.Zoom_Mode(XY_Cell(0, 0));
	cnc_radar_zoom_mode(0);
	Map.Radar_Activate(3);
	cnc_radar_radar_activate(3);
	CNC_Radar_Set_Tac_Leptons(12288, 11008);
	cnc_radar_set_tac_leptons(12288, 11008);
	CNC_Radar_Set_Tactical_Cell(0);
	cnc_radar_set_tactical_cell(0);
	CNC_Radar_Record_Reset();
	cnc_radar_record_reset();
	int mx = Map.RadX + Map.RadOffX + 1 + 5 * 3 + 1;
	int my = Map.RadY + Map.RadOffY + 0 + 5 * 3 + 1;
	CNC_Radar_Set_Mouse_Q(mx, my);
	cnc_radar_set_mouse_q(mx, my);
	CNC_Radar_Set_Cell_Mapped(XY_Cell(5, 5), 0);
	cnc_radar_set_cell_mapped(XY_Cell(5, 5), 0);
	int key_cpp = 0;
	int key_rust = 0;
	int cpp_result = RadarClass::CNC_Button().CNC_Action(LEFTPRESS, key_cpp);
	int rust_result = cnc_radar_rtactical_action(LEFTPRESS, &key_rust);
	Check("action_result", cpp_result, rust_result);
	Check("special_frame", 4, cnc_radar_special_frame());
	CompareRecordsNow("action_click");
}

static void RunActionWithSelection(void)
{
	BeginCase("action_selection");
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	CNC_Radar_Set_Map_Dims(0, 0, 48, 43);
	cnc_radar_set_map_dims(0, 0, 48, 43);
	Map.Zoom_Mode(XY_Cell(0, 0));
	cnc_radar_zoom_mode(0);
	Map.Radar_Activate(3);
	cnc_radar_radar_activate(3);
	int cell = XY_Cell(5, 5);
	CNC_Radar_Set_Cell_Mapped(cell, 1);
	cnc_radar_set_cell_mapped(cell, 1);
	void *cpp_obj = CNC_Radar_Make_Infantry(INFANTRY_SPY, HOUSE_USSR,
		Cell_Coord(cell), 1);
	void *rust_obj = cnc_radar_make_infantry(INFANTRY_SPY, HOUSE_USSR,
		cnc_radar_cell_coord(cell), 1);
	CNC_Radar_Set_Cell_Object(cpp_obj);
	cnc_radar_set_cell_object(rust_obj);
	CNC_Radar_Set_Object_Action(cpp_obj, ACTION_MOVE);
	cnc_radar_set_object_action(rust_obj, ACTION_MOVE);
	void *cpp_sel = CNC_Radar_Make_Techno(RTTI_UNIT, Cell_Coord(cell), 1, 1);
	void *rust_sel = cnc_radar_make_techno(RTTI_UNIT, cnc_radar_cell_coord(cell), 1, 1);
	CNC_Radar_Set_Object_Action(cpp_sel, ACTION_MOVE);
	cnc_radar_set_object_action(rust_sel, ACTION_MOVE);
	CNC_Radar_Set_Current_Object(cpp_sel);
	cnc_radar_set_current_object(rust_sel);
	CNC_Radar_Record_Reset();
	cnc_radar_record_reset();
	int mx = Map.RadX + Map.RadOffX + 1 + 5 * 3 + 1;
	int my = Map.RadY + Map.RadOffY + 0 + 5 * 3 + 1;
	CNC_Radar_Set_Mouse(mx, my);
	cnc_radar_set_mouse(mx, my);
	int key_cpp = 0;
	int key_rust = 0;
	int cpp_result = RadarClass::CNC_Button().CNC_Action(LEFTUP, key_cpp);
	int rust_result = cnc_radar_rtactical_action(LEFTUP, &key_rust);
	Check("action_result", cpp_result, rust_result);
	cpp_result = RadarClass::CNC_Button().CNC_Action(RIGHTPRESS, key_cpp);
	rust_result = cnc_radar_rtactical_action(RIGHTPRESS, &key_rust);
	Check("action_result_right", cpp_result, rust_result);
	CompareRecordsNow("action_selection");
}

// --- Names / spy plates ---------------------------------------------------------

static void SetupNames(void)
{
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	Map.Radar_Activate(3);
	cnc_radar_radar_activate(3);
	CNC_Radar_Set_Max_Players(2);
	cnc_radar_set_max_players(2);
	CNC_Radar_Set_House_Name(HOUSE_MULTI1, "ALICE");
	cnc_radar_set_house_name(HOUSE_MULTI1, "ALICE");
	CNC_Radar_Set_House_Flags(HOUSE_MULTI1, 1, 0, 0);
	cnc_radar_set_house_flags(HOUSE_MULTI1, 1, 0, 0);
	CNC_Radar_Set_House_Kills(HOUSE_MULTI1, HOUSE_SPAIN, 3, 2);
	cnc_radar_set_house_kills(HOUSE_MULTI1, HOUSE_SPAIN, 3, 2);
	CNC_Radar_Set_House_Kills(HOUSE_MULTI1, HOUSE_USSR, 1, 0);
	cnc_radar_set_house_kills(HOUSE_MULTI1, HOUSE_USSR, 1, 0);
	CNC_Radar_Set_House_Name(HOUSE_MULTI2, "BOBBYTABLES");
	cnc_radar_set_house_name(HOUSE_MULTI2, "BOBBYTABLES");
	CNC_Radar_Set_House_Flags(HOUSE_MULTI2, 0, 1, 0);
	cnc_radar_set_house_flags(HOUSE_MULTI2, 0, 1, 0);
	CNC_Radar_Record_Reset();
	cnc_radar_record_reset();
}

static void RunDrawNames(void)
{
	BeginCase("draw_names");
	SetupNames();
	Map.Draw_Names();
	cnc_radar_draw_names();
	CompareRecordsNow("draw_names");
}

static void RunPlayerNamesToggle(void)
{
	BeginCase("player_names");
	SetupNames();
	Map.Player_Names(true);
	cnc_radar_player_names(1);
	Check("is_player_names", Map.Is_Player_Names(), cnc_radar_is_player_names());
	CheckExpected("is_player_names", Map.Is_Player_Names(), 1);
	Map.Player_Names(false);
	cnc_radar_player_names(0);
	Check("is_player_names_off", Map.Is_Player_Names(), cnc_radar_is_player_names());
	CompareRecordsNow("player_names");
}

static void RunSpy(void)
{
	BeginCase("spy_house");
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	Map.Radar_Activate(3);
	cnc_radar_radar_activate(3);
	CNC_Radar_Set_House_Active(HOUSE_GREECE, 1);
	cnc_radar_set_house_active(HOUSE_GREECE, 1);
	CNC_Radar_Set_House_Spied(HOUSE_GREECE, 1 << HOUSE_SPAIN);
	cnc_radar_set_house_spied(HOUSE_GREECE, 1 << HOUSE_SPAIN);
	CNC_Radar_Set_House_Name(HOUSE_GREECE, "GREECEHQ");
	cnc_radar_set_house_name(HOUSE_GREECE, "GREECEHQ");
	CNC_Radar_Set_House_Counts(HOUSE_GREECE, 4, 5, 6);
	cnc_radar_set_house_counts(HOUSE_GREECE, 4, 5, 6);
	CNC_Radar_Set_Remap_Bar(PCOLOR_GREY, 42);
	cnc_radar_set_remap_bar(PCOLOR_GREY, 42);
	CNC_Radar_Record_Reset();
	cnc_radar_record_reset();
	int cpp_result = Map.Spy_Next_House() ? 1 : 0;
	int rust_result = cnc_radar_spy_next_house();
	Check("spy_result", cpp_result, rust_result);
	CheckExpected("spy_result", cpp_result, 1);
	Check("spying_on", Map.Spying_On_House() ? 1 : 0, cnc_radar_is_house_spy());
	Check("spying_on_id", HOUSE_GREECE, cnc_radar_spying_on());
	int cpp_info = Map.Draw_House_Info() ? 1 : 0;
	int rust_info = cnc_radar_draw_house_info();
	Check("house_info", cpp_info, rust_info);
	CheckExpected("house_info", cpp_info, 1);
	cpp_result = Map.Spy_Next_House() ? 1 : 0;
	rust_result = cnc_radar_spy_next_house();
	Check("spy_none", cpp_result, rust_result);
	CompareRecordsNow("spy_house");
}

// --- Cursor / anim / refresh ------------------------------------------------------

static void RunRadarCursor(void)
{
	BeginCase("radar_cursor");
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	CNC_Radar_Set_Map_Dims(0, 0, 48, 43);
	cnc_radar_set_map_dims(0, 0, 48, 43);
	Map.Zoom_Mode(XY_Cell(0, 0));
	cnc_radar_zoom_mode(0);
	Map.Radar_Activate(3);
	cnc_radar_radar_activate(3);
	CNC_Radar_Set_Tac_Leptons(7680, 11008);
	cnc_radar_set_tac_leptons(7680, 11008);
	CNC_Radar_Set_Tactical_Cell(XY_Cell(2, 2));
	cnc_radar_set_tactical_cell(XY_Cell(2, 2));
	CNC_Radar_Record_Reset();
	cnc_radar_record_reset();
	Map.Radar_Cursor(1);
	cnc_radar_radar_cursor(1);
	Map.Radar_Cursor(0);
	cnc_radar_radar_cursor(0);
	Check("cursor_cell", CNC_Radar_Cell_Is_Cursor(XY_Cell(2, 2)),
		cnc_radar_cell_is_cursor(XY_Cell(2, 2)));
	CompareRecordsNow("radar_cursor");
}

static void RunRadarAnimAndRefresh(void)
{
	BeginCase("radar_anim");
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	Map.Radar_Activate(3);
	cnc_radar_radar_activate(3);
	CNC_Radar_Record_Reset();
	cnc_radar_record_reset();
	Map.Radar_Anim();
	cnc_radar_radar_anim();
	CompareRecordsNow("radar_anim");

	BeginCase("refresh_cells");
	SetupCommon();
	short sidebar_list[] = {REFRESH_SIDEBAR, 0};
	short other_list[] = {7, 0};
	Map.Refresh_Cells(0, sidebar_list);
	cnc_radar_refresh_cells(0, sidebar_list);
	Check("display_redraw", 1, cnc_radar_display_is_to_redraw());
	Map.Refresh_Cells(0, other_list);
	cnc_radar_refresh_cells(0, other_list);
	CompareRecordsNow("refresh_cells");
}

// --- Map dimensions / tactical position --------------------------------------------

static void RunMapDimensions(void)
{
	BeginCase("map_dimensions");
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	Map.Set_Map_Dimensions(5, 6, 40, 30);
	cnc_radar_set_map_dimensions(5, 6, 40, 30);
	Check("radar_position", Map.Radar_Position(), cnc_radar_radar_position());
	Map.Set_Tactical_Position(Cell_Coord(XY_Cell(9, 9)));
	cnc_radar_set_tactical_position(cnc_radar_cell_coord(XY_Cell(9, 9)));
	Check("radar_position2", Map.Radar_Position(), cnc_radar_radar_position());
	CompareRecordsNow("map_dimensions");
}

static void RunMapCellAndFlag(void)
{
	BeginCase("map_cell_flag");
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	Map.Radar_Activate(3);
	cnc_radar_radar_activate(3);
	CNC_Radar_Record_Reset();
	cnc_radar_record_reset();
	int cell = XY_Cell(1, 1);
	int cpp_result = Map.Map_Cell(cell, PlayerPtr, true, true) ? 1 : 0;
	int rust_result = cnc_radar_map_cell(cell, HOUSE_SPAIN, 1, 1);
	Check("map_cell_result", cpp_result, rust_result);
	Check("map_cell_plot", CNC_Radar_Cell_Is_Plot(cell), cnc_radar_cell_is_plot(cell));
	CNC_Radar_Set_Display_Map_Result(0);
	cnc_radar_set_display_map_result(0);
	cpp_result = Map.Map_Cell(cell, PlayerPtr, true, true) ? 1 : 0;
	rust_result = cnc_radar_map_cell(cell, HOUSE_SPAIN, 1, 1);
	Check("map_cell_result0", cpp_result, rust_result);
	Map.Flag_Cell(cell);
	cnc_radar_flag_cell(cell);
	CompareRecordsNow("map_cell_flag");
}

// --- Pulse / AI special frame --------------------------------------------------------

static void RunPulseAndSpecial(void)
{
	BeginCase("pulse_special");
	SetupCommon();
	Map.One_Time();
	cnc_radar_one_time();
	Map.Radar_Activate(3);
	cnc_radar_radar_activate(3);
	Map.Activate_Pulse();
	cnc_radar_activate_pulse();
	Check("pulse_frame", 0, cnc_radar_pulse_frame());
	int key_cpp = 0;
	int key_rust = 0;
	Map.AI(key_cpp, 0, 0);
	cnc_radar_ai(&key_rust, 0, 0);
	Map.CNC_Set_Special_Frame(2);
	cnc_radar_set_special_frame(2);
	Map.AI(key_cpp, 0, 0);
	cnc_radar_ai(&key_rust, 0, 0);
	Check("special_frame", 1, cnc_radar_special_frame());
	CompareRecordsNow("pulse_special");
}

// --- Coord helpers ---------------------------------------------------------------------

static void RunCoordHelpers(void)
{
	BeginCase("coord_helpers");
	Check("xy_cell", XY_Cell(5, 7), cnc_radar_xy_cell(5, 7));
	CheckExpected("xy_cell", XY_Cell(5, 7), 5 + (7 << 7));
	Check("cell_x", Cell_X(-1), cnc_radar_cell_x(-1));
	CheckExpected("cell_x_neg", Cell_X(-1), 127);
	Check("cell_y", Cell_Y(-1), cnc_radar_cell_y(-1));
	CheckExpected("cell_y_neg", Cell_Y(-1), 127);
	Check("coord_cell_roundtrip", Coord_Cell(Cell_Coord(XY_Cell(9, 11))),
		cnc_radar_coord_cell(cnc_radar_cell_coord(XY_Cell(9, 11))));
	CheckExpected("coord_cell_roundtrip", Coord_Cell(Cell_Coord(XY_Cell(9, 11))),
		XY_Cell(9, 11));
	Check("lepton_to_cell", Lepton_To_Cell(300), cnc_radar_lepton_to_cell(300));
	CheckExpected("lepton_to_cell", Lepton_To_Cell(300), 1);
	Check("lepton_to_cell2", Lepton_To_Cell(200), cnc_radar_lepton_to_cell(200));
	CheckExpected("lepton_to_cell2", Lepton_To_Cell(200), 1);
	CompareRecordsNow("coord_helpers");
}

int main(void)
{
	RunOneTime();
	RunInitClearDrawIt();
	RunActivateAI();
	RunActivateModes();
	RunClickGeometry();
	RunClickMinusOne();
	RunClickFallback();
	RunZoomMode();
	RunCellOnRadarAndPixel();
	RunPlotMapped();
	RunPlotUnmappedAndJammed();
	RunPlotUsJammingInfantry();
	RunPlotTemplate();
	RunRenderTerrainInfantryOverlay();
	RunJamUnjam();
	RunJamGlyphx();
	RunJammedMask();
	RunActionInactive();
	RunActionPlayerNames();
	RunActionClickNoSelection();
	RunActionWithSelection();
	RunDrawNames();
	RunPlayerNamesToggle();
	RunSpy();
	RunRadarCursor();
	RunRadarAnimAndRefresh();
	RunMapDimensions();
	RunMapCellAndFlag();
	RunPulseAndSpecial();
	RunCoordHelpers();
	std::printf("radar_diff: %d checks, %d failures\n", Checks, Failures);
	return Failures == 0 ? 0 : 1;
}
