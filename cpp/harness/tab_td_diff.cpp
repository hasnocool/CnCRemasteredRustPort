// Differential harness for the Tiberian Dawn `TabClass`.
//
// The C++ side is the shipped `TabClass` over the closure stub; the Rust side
// is `rust/cnc_tab_td`. Both are driven with the same inputs, and both record
// what they asked the display and dialog layer to do. Every recorded value is
// checked against the shipped arguments and against the other side.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/tab_td/tabstub.cpp`; the Rust recorder layout is the
// `#[repr(C)] DrawRecord` in that crate.

#define protected public
#include "tab.h"
#undef protected

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the C++ recorder (defined in tabstub.cpp) ---------------------------

struct CNC_Tab_Record {
	int BaseDrawItCalls;
	int BaseDrawItComplete[4];

	int ShapeCalls;
	int ShapeNum[4];
	int ShapeX[4];
	int ShapeY[4];
	int ShapeWindow[4];
	int ShapeFlags[4];

	int TextCalls;
	int TextNum[4];
	int TextX[4];
	int TextY[4];
	int TextFore[4];
	int TextBack[4];
	int TextFlag[4];

	int BaseAICalls;
	int BaseAIInput[4];
	int BaseAIX[4];
	int BaseAIY[4];

	int CreditsAICalls;
	int OneTimeCalls;

	int QueueOptionsCalls;

	int ActivateCalls;
	int ActivateControl[4];

	int MouseShapeCalls;
	int MouseShapeType[4];
	int MouseShapeSmall[4];

	int HiresRetrieveCalls;
	char HiresRetrieveName[32];

	int TheWidth;
};

extern "C" const CNC_Tab_Record *CNC_Tab_Record_Get(void);
extern "C" void CNC_Tab_Record_Reset(void);
extern "C" void CNC_Tab_Record_SetWidth(int width);

// --- the Rust recorder (`DrawRecord`) ------------------------------------

struct RustTabRecord {
	int32_t BaseDrawItCalls;
	int32_t BaseDrawItComplete[4];

	int32_t ShapeCalls;
	int32_t ShapeNum[4];
	int32_t ShapeX[4];
	int32_t ShapeY[4];
	int32_t ShapeWindow[4];
	int32_t ShapeFlags[4];

	int32_t TextCalls;
	int32_t TextNum[4];
	int32_t TextX[4];
	int32_t TextY[4];
	int32_t TextFore[4];
	int32_t TextBack[4];
	int32_t TextFlag[4];

	int32_t BaseAICalls;
	int32_t BaseAIInput[4];
	int32_t BaseAIX[4];
	int32_t BaseAIY[4];

	int32_t CreditsAICalls;
	int32_t OneTimeCalls;

	int32_t QueueOptionsCalls;

	int32_t ActivateCalls;
	int32_t ActivateControl[4];

	int32_t MouseShapeCalls;
	int32_t MouseShapeType[4];
	int32_t MouseShapeSmall[4];

	int32_t HiresRetrieveCalls;
	char HiresRetrieveName[32];

	int32_t TheWidth;
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_tab_td_create(void);
void cnc_tab_td_destroy(void *tab);
void cnc_tab_td_draw_it(void *tab, int complete);
void cnc_tab_td_draw_credits_tab(void);
void cnc_tab_td_hilite_tab(int tab);
uint32_t cnc_tab_td_ai(void *tab, uint32_t input, int x, int y);
void cnc_tab_td_one_time(void *tab);
void cnc_tab_td_redraw_tab(void *tab);
int cnc_tab_td_get_tab_height(void *tab);
int cnc_tab_td_get_eva_width(void *tab);
int cnc_tab_td_get_to_redraw(void *tab);
void cnc_tab_td_set_tab_height(void *tab, int height);
void cnc_tab_td_set_width(int width);
void cnc_tab_td_set_debug_map(int on);
void cnc_tab_td_set_scroll_mod(int on);
void cnc_tab_td_draw_reset(void);
const RustTabRecord *cnc_tab_td_draw_record(void);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

struct Snapshot {
	int base_draw_calls, base_draw_complete[4];
	int shape_calls, shape_num[4], shape_x[4], shape_y[4], shape_window[4], shape_flags[4];
	int text_calls, text_num[4], text_x[4], text_y[4], text_fore[4], text_back[4], text_flag[4];
	int base_ai_calls, base_ai_input[4], base_ai_x[4], base_ai_y[4];
	int credits_ai_calls, one_time_calls, queue_options_calls;
	int activate_calls, activate_control[4];
	int mouse_shape_calls, mouse_shape_type[4], mouse_shape_small[4];
	int hires_retrieve_calls;
	char hires_retrieve_name[32];
	int the_width;
};

Snapshot from_cpp(void)
{
	const CNC_Tab_Record *r = CNC_Tab_Record_Get();
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.base_draw_calls = r->BaseDrawItCalls;
	s.shape_calls = r->ShapeCalls;
	s.text_calls = r->TextCalls;
	s.base_ai_calls = r->BaseAICalls;
	s.credits_ai_calls = r->CreditsAICalls;
	s.one_time_calls = r->OneTimeCalls;
	s.queue_options_calls = r->QueueOptionsCalls;
	s.activate_calls = r->ActivateCalls;
	s.mouse_shape_calls = r->MouseShapeCalls;
	s.hires_retrieve_calls = r->HiresRetrieveCalls;
	s.the_width = r->TheWidth;
	for (int i = 0; i < 4; i++) {
		s.base_draw_complete[i] = r->BaseDrawItComplete[i];
		s.shape_num[i] = r->ShapeNum[i];
		s.shape_x[i] = r->ShapeX[i];
		s.shape_y[i] = r->ShapeY[i];
		s.shape_window[i] = r->ShapeWindow[i];
		s.shape_flags[i] = r->ShapeFlags[i];
		s.text_num[i] = r->TextNum[i];
		s.text_x[i] = r->TextX[i];
		s.text_y[i] = r->TextY[i];
		s.text_fore[i] = r->TextFore[i];
		s.text_back[i] = r->TextBack[i];
		s.text_flag[i] = r->TextFlag[i];
		s.base_ai_input[i] = r->BaseAIInput[i];
		s.base_ai_x[i] = r->BaseAIX[i];
		s.base_ai_y[i] = r->BaseAIY[i];
		s.activate_control[i] = r->ActivateControl[i];
		s.mouse_shape_type[i] = r->MouseShapeType[i];
		s.mouse_shape_small[i] = r->MouseShapeSmall[i];
	}
	std::memcpy(s.hires_retrieve_name, r->HiresRetrieveName, 32);
	return s;
}

Snapshot from_rust(void)
{
	const RustTabRecord *r = cnc_tab_td_draw_record();
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.base_draw_calls = r->BaseDrawItCalls;
	s.shape_calls = r->ShapeCalls;
	s.text_calls = r->TextCalls;
	s.base_ai_calls = r->BaseAICalls;
	s.credits_ai_calls = r->CreditsAICalls;
	s.one_time_calls = r->OneTimeCalls;
	s.queue_options_calls = r->QueueOptionsCalls;
	s.activate_calls = r->ActivateCalls;
	s.mouse_shape_calls = r->MouseShapeCalls;
	s.hires_retrieve_calls = r->HiresRetrieveCalls;
	s.the_width = r->TheWidth;
	for (int i = 0; i < 4; i++) {
		s.base_draw_complete[i] = r->BaseDrawItComplete[i];
		s.shape_num[i] = r->ShapeNum[i];
		s.shape_x[i] = r->ShapeX[i];
		s.shape_y[i] = r->ShapeY[i];
		s.shape_window[i] = r->ShapeWindow[i];
		s.shape_flags[i] = r->ShapeFlags[i];
		s.text_num[i] = r->TextNum[i];
		s.text_x[i] = r->TextX[i];
		s.text_y[i] = r->TextY[i];
		s.text_fore[i] = r->TextFore[i];
		s.text_back[i] = r->TextBack[i];
		s.text_flag[i] = r->TextFlag[i];
		s.base_ai_input[i] = r->BaseAIInput[i];
		s.base_ai_x[i] = r->BaseAIX[i];
		s.base_ai_y[i] = r->BaseAIY[i];
		s.activate_control[i] = r->ActivateControl[i];
		s.mouse_shape_type[i] = r->MouseShapeType[i];
		s.mouse_shape_small[i] = r->MouseShapeSmall[i];
	}
	std::memcpy(s.hires_retrieve_name, r->HiresRetrieveName, 32);
	return s;
}

void check_eq(int expected, int actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %d, got %d)\n",
			case_index, what, expected, actual);
	}
}

void check_snapshot_same(const Snapshot &cpp, const Snapshot &rust)
{
	check_eq(cpp.base_draw_calls, rust.base_draw_calls, "base Draw_It calls agree");
	check_eq(cpp.shape_calls, rust.shape_calls, "CC_Draw_Shape calls agree");
	check_eq(cpp.text_calls, rust.text_calls, "Fancy_Text_Print calls agree");
	check_eq(cpp.base_ai_calls, rust.base_ai_calls, "base AI calls agree");
	check_eq(cpp.credits_ai_calls, rust.credits_ai_calls, "CreditClass::AI calls agree");
	check_eq(cpp.one_time_calls, rust.one_time_calls, "base One_Time calls agree");
	check_eq(cpp.queue_options_calls, rust.queue_options_calls, "Queue_Options calls agree");
	check_eq(cpp.activate_calls, rust.activate_calls, "SidebarClass::Activate calls agree");
	check_eq(cpp.mouse_shape_calls, rust.mouse_shape_calls, "Override_Mouse_Shape calls agree");
	check_eq(cpp.hires_retrieve_calls, rust.hires_retrieve_calls, "Hires_Retrieve calls agree");
	check_eq(cpp.the_width, rust.the_width, "the seen-buffer width input agrees");
	for (int i = 0; i < 4; i++) {
		check_eq(cpp.base_draw_complete[i], rust.base_draw_complete[i],
			"the base Draw_It argument agrees");
		check_eq(cpp.shape_num[i], rust.shape_num[i], "the shape number agrees");
		check_eq(cpp.shape_x[i], rust.shape_x[i], "the shape x agrees");
		check_eq(cpp.shape_y[i], rust.shape_y[i], "the shape y agrees");
		check_eq(cpp.shape_window[i], rust.shape_window[i], "the shape window agrees");
		check_eq(cpp.shape_flags[i], rust.shape_flags[i], "the shape flags agree");
		check_eq(cpp.text_num[i], rust.text_num[i], "the printed text id agrees");
		check_eq(cpp.text_x[i], rust.text_x[i], "the printed x agrees");
		check_eq(cpp.text_y[i], rust.text_y[i], "the printed y agrees");
		check_eq(cpp.text_fore[i], rust.text_fore[i], "the printed foreground agrees");
		check_eq(cpp.text_back[i], rust.text_back[i], "the printed background agrees");
		check_eq(cpp.text_flag[i], rust.text_flag[i], "the print flags agree");
		check_eq(cpp.base_ai_input[i], rust.base_ai_input[i],
			"the base AI input agrees");
		check_eq(cpp.base_ai_x[i], rust.base_ai_x[i], "the base AI x agrees");
		check_eq(cpp.base_ai_y[i], rust.base_ai_y[i], "the base AI y agrees");
		check_eq(cpp.activate_control[i], rust.activate_control[i],
			"the Activate control agrees");
		check_eq(cpp.mouse_shape_type[i], rust.mouse_shape_type[i],
			"the mouse shape agrees");
		check_eq(cpp.mouse_shape_small[i], rust.mouse_shape_small[i],
			"the mouse shape size agrees");
	}
	checks++;
	if (std::memcmp(cpp.hires_retrieve_name, rust.hires_retrieve_name, 32) != 0) {
		failures++;
		std::printf("FAIL case %d: the retrieved shape name agrees (\"%s\" vs \"%s\")\n",
			case_index, cpp.hires_retrieve_name, rust.hires_retrieve_name);
	}
}

void compare_state(TabClass &cpp, void *rust)
{
	check_eq(cpp.Tab_Height, cnc_tab_td_get_tab_height(rust), "Tab_Height agrees");
	check_eq(cpp.Eva_Width, cnc_tab_td_get_eva_width(rust), "Eva_Width agrees");
	check_eq(cpp.IsToRedraw ? 1 : 0, cnc_tab_td_get_to_redraw(rust),
		"IsToRedraw agrees");
}

/* Both recorders cleared, both widths set, both closure inputs reset. */
void reset_case(int width, int debug_map, int scroll_mod)
{
	CNC_Tab_Record_Reset();
	CNC_Tab_Record_SetWidth(width);
	cnc_tab_td_set_width(width);
	cnc_tab_td_draw_reset();

	Debug_Map = debug_map != 0;
	Special.IsScrollMod = scroll_mod != 0;
	cnc_tab_td_set_debug_map(debug_map);
	cnc_tab_td_set_scroll_mod(scroll_mod);
}

/* Clear only the recorders and keep the width and inputs. */
void clear_records(int width)
{
	CNC_Tab_Record_Reset();
	CNC_Tab_Record_SetWidth(width);
	cnc_tab_td_set_width(width);
	cnc_tab_td_draw_reset();
}

struct Pair {
	TabClass cpp;
	void *rust;

	Pair() : rust(cnc_tab_td_create()) {}
	~Pair() { cnc_tab_td_destroy(rust); }
};

} // namespace

int main()
{
	// --- the constructor ---------------------------------------------------
	std::printf("==> the constructor clears only the redraw flag\n");
	{
		case_index++;
		reset_case(640, 0, 0);
		Pair p;
		check_eq(0, p.cpp.IsToRedraw ? 1 : 0, "C++ clears IsToRedraw");
		check_eq(0, cnc_tab_td_get_to_redraw(p.rust), "Rust clears IsToRedraw");
	}

	// --- One_Time ----------------------------------------------------------
	std::printf("==> One_Time sizes the tab from the narrowed display\n");
	{
		case_index++;
		reset_case(320, 0, 0);
		Pair p;
		p.cpp.One_Time();
		cnc_tab_td_one_time(p.rust);
		check_eq(80, p.cpp.Eva_Width, "the 320-wide Eva_Width is 80");
		check_eq(0, p.cpp.Tab_Height, "the shipped Tab_Height is 0");
		compare_state(p.cpp, p.rust);
		Snapshot c = from_cpp();
		Snapshot r = from_rust();
		check_eq(1, c.one_time_calls, "the base One_Time is called once");
		check_eq(1, c.hires_retrieve_calls, "TABS.SHP is retrieved once");
		check_eq(0, std::strcmp(c.hires_retrieve_name, "TABS.SHP"),
			"the retrieved name is TABS.SHP");
		check_eq(0, c.shape_calls, "One_Time draws no shape");
		check_snapshot_same(c, r);
	}

	std::printf("==> One_Time sizes the tab from the wide display\n");
	{
		case_index++;
		reset_case(640, 0, 0);
		Pair p;
		p.cpp.One_Time();
		cnc_tab_td_one_time(p.rust);
		check_eq(160, p.cpp.Eva_Width, "the 640-wide Eva_Width is 160");
		check_eq(0, p.cpp.Tab_Height, "the shipped Tab_Height is 0");
		compare_state(p.cpp, p.rust);
		check_snapshot_same(from_cpp(), from_rust());
	}

	// --- Draw_It -----------------------------------------------------------
	std::printf("==> Draw_It calls the base and clears the flag\n");
	{
		case_index++;
		reset_case(640, 0, 0);
		Pair p;
		p.cpp.One_Time();
		cnc_tab_td_one_time(p.rust);
		clear_records(640);
		p.cpp.IsToRedraw = true;
		p.cpp.Draw_It(false);
		cnc_tab_td_redraw_tab(p.rust);
		cnc_tab_td_draw_it(p.rust, 0);
		Snapshot c = from_cpp();
		check_eq(1, c.base_draw_calls, "the base Draw_It runs once");
		check_eq(0, c.base_draw_complete[0], "the base gets complete=false");
		compare_state(p.cpp, p.rust);
		check_snapshot_same(c, from_rust());
	}

	std::printf("==> Draw_It(complete) passes the forced argument\n");
	{
		case_index++;
		reset_case(640, 0, 0);
		Pair p;
		p.cpp.One_Time();
		cnc_tab_td_one_time(p.rust);
		clear_records(640);
		p.cpp.IsToRedraw = true;
		p.cpp.Draw_It(true);
		cnc_tab_td_redraw_tab(p.rust);
		cnc_tab_td_draw_it(p.rust, 1);
		Snapshot c = from_cpp();
		check_eq(1, c.base_draw_complete[0], "the base gets complete=true");
		compare_state(p.cpp, p.rust);
		check_snapshot_same(c, from_rust());
	}

	std::printf("==> Debug_Map short-circuits the flag clear\n");
	{
		case_index++;
		reset_case(640, 1, 0);
		Pair p;
		p.cpp.One_Time();
		cnc_tab_td_one_time(p.rust);
		clear_records(640);
		p.cpp.IsToRedraw = true;
		p.cpp.Draw_It(false);
		cnc_tab_td_redraw_tab(p.rust);
		cnc_tab_td_draw_it(p.rust, 0);
		Snapshot c = from_cpp();
		check_eq(1, c.base_draw_calls, "the base Draw_It still runs");
		check_eq(1, p.cpp.IsToRedraw ? 1 : 0, "C++ leaves the flag set");
		compare_state(p.cpp, p.rust);
		check_snapshot_same(c, from_rust());
	}

	// --- Draw_Credits_Tab --------------------------------------------------
	std::printf("==> Draw_Credits_Tab draws shape 0 at 320\n");
	{
		case_index++;
		reset_case(640, 0, 0);
		TabClass::Draw_Credits_Tab();
		cnc_tab_td_draw_credits_tab();
		Snapshot c = from_cpp();
		check_eq(1, c.shape_calls, "one shape is drawn");
		check_eq(0, c.shape_num[0], "the credits shape is number 0");
		check_eq(320, c.shape_x[0], "the credits shape is drawn at x=320");
		check_eq(0, c.shape_y[0], "the credits shape is drawn at y=0");
		check_eq(0, c.shape_window[0], "the credits shape is in WINDOW_MAIN");
		check_eq(0, c.shape_flags[0], "the credits shape uses SHAPE_NORMAL");
		check_snapshot_same(c, from_rust());
	}

	// --- Hilite_Tab --------------------------------------------------------
	std::printf("==> Hilite_Tab draws shape 1 and prints the label\n");
	{
		case_index++;
		reset_case(640, 0, 0);
		TabClass::Hilite_Tab(0);
		cnc_tab_td_hilite_tab(0);
		Snapshot c = from_cpp();
		check_eq(1, c.shape_calls, "one shape is drawn");
		check_eq(1, c.shape_num[0], "the highlighted shape is number 1");
		check_eq(0, c.shape_x[0], "the highlighted shape starts at x=0");
		check_eq(1, c.text_calls, "one label is printed");
		check_eq(179, c.text_num[0], "TXT_TAB_BUTTON_CONTROLS is 179");
		check_eq(80, c.text_x[0], "the label is printed at x=80");
		check_eq(0, c.text_y[0], "the label is printed at y=0");
		check_eq(11, c.text_fore[0], "the label foreground is 11");
		check_eq(0, c.text_back[0], "TBLACK is 0");
		check_eq(0x4108, c.text_flag[0],
			"TPF_GREEN12|TPF_CENTER|TPF_USE_GRAD_PAL is 0x4108");
		check_snapshot_same(c, from_rust());
	}

	// --- AI ---------------------------------------------------------------
	struct AiCase {
		int width;
		int tab_height;
		int scroll_mod;
		uint32_t input;
		int x;
		int y;
	};
	const AiCase cases[] = {
		{640, 8, 0, 0x01, 10, 4},		// left tab
		{640, 8, 0, 0x01, 500, 4},		// right tab
		{640, 8, 0, 0x01, 300, 4},		// between the tabs
		{640, 8, 0, 0x01, 10, 0},		// top row, no modification
		{640, 8, 1, 0x01, 10, 0},		// top row, modified, left
		{640, 8, 1, 0x01, 500, 0},		// top row, modified, right
		{640, 8, 0, 0x1026, 10, 4},	// a non-mouse key
		{640, 8, 0, 0x01, 10, 8},		// y == Tab_Height
		{640, 8, 0, 0x01, 639, 4},		// x == width-1
		{640, 8, 0, 0x01, 0, 4},		// x == 0
		{640, 8, 0, 0x01, 638, 4},		// x == width-2, right tab
		{640, 1, 0, 0x01, 10, 1},		// a one-pixel tab strip
		{640, 0, 0, 0x01, 10, 4},		// the shipped disabled height
		{320, 8, 0, 0x01, 10, 4},		// narrow, left tab
		{320, 8, 0, 0x01, 300, 4},		// narrow, right tab
		{320, 8, 0, 0x01, 100, 4},		// narrow, between the tabs
	};
	const int case_count = (int)(sizeof(cases) / sizeof(cases[0]));

	for (int i = 0; i < case_count; i++) {
		case_index++;
		const AiCase &c = cases[i];
		reset_case(c.width, 0, c.scroll_mod);
		Pair p;
		p.cpp.One_Time();
		cnc_tab_td_one_time(p.rust);
		p.cpp.Tab_Height = c.tab_height;
		cnc_tab_td_set_tab_height(p.rust, c.tab_height);
		clear_records(c.width);
		Debug_Map = false;
		cnc_tab_td_set_debug_map(0);
		Special.IsScrollMod = c.scroll_mod != 0;
		cnc_tab_td_set_scroll_mod(c.scroll_mod != 0);

		KeyNumType cpp_key = (KeyNumType)c.input;
		p.cpp.AI(cpp_key, c.x, c.y);
		uint32_t rust_key = cnc_tab_td_ai(p.rust, c.input, c.x, c.y);

		check_eq((int)cpp_key, (int)rust_key, "the rewritten input key agrees");
		compare_state(p.cpp, p.rust);
		check_snapshot_same(from_cpp(), from_rust());
	}

	std::printf("==> the scroll modification gates the top row\n");
	{
		case_index++;
		reset_case(640, 0, 0);
		Pair p;
		p.cpp.One_Time();
		cnc_tab_td_one_time(p.rust);
		p.cpp.Tab_Height = 8;
		cnc_tab_td_set_tab_height(p.rust, 8);
		clear_records(640);

		KeyNumType cpp_key = (KeyNumType)0x01;
		p.cpp.AI(cpp_key, 10, 0);
		uint32_t rust_key = cnc_tab_td_ai(p.rust, 0x01, 10, 0);
		check_eq(0, from_cpp().mouse_shape_calls,
			"y == 0 without the modification is dead");
		check_eq((int)cpp_key, (int)rust_key, "the dead top row leaves the key");
		check_snapshot_same(from_cpp(), from_rust());

		clear_records(640);
		Special.IsScrollMod = true;
		cnc_tab_td_set_scroll_mod(1);
		cpp_key = (KeyNumType)0x01;
		p.cpp.AI(cpp_key, 10, 0);
		rust_key = cnc_tab_td_ai(p.rust, 0x01, 10, 0);
		Snapshot c = from_cpp();
		check_eq(1, c.mouse_shape_calls, "the modification opens the top row");
		check_eq(1, c.queue_options_calls, "the left tab is selected");
		check_eq(0, (int)cpp_key, "the click is consumed");
		check_eq((int)cpp_key, (int)rust_key, "the opened row agrees");
		check_snapshot_same(c, from_rust());
	}

	// --- Redraw_Tab --------------------------------------------------------
	std::printf("==> Redraw_Tab flags the next draw\n");
	{
		case_index++;
		reset_case(640, 0, 0);
		Pair p;
		p.cpp.One_Time();
		cnc_tab_td_one_time(p.rust);
		clear_records(640);
		p.cpp.Redraw_Tab();
		cnc_tab_td_redraw_tab(p.rust);
		check_eq(1, p.cpp.IsToRedraw ? 1 : 0, "C++ flags the redraw");
		compare_state(p.cpp, p.rust);
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
