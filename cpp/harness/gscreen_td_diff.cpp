// Differential harness for `GScreenClass` (`TIBERIANDAWN/GSCREEN.CPP`).
//
// The C++ side is the shipped `GScreenClass` over the closure stub in
// `cpp/extracted/gscreen_td`; the Rust side is `rust/cnc_gscreen_td`. Both are
// driven with the same method sequence and the same scripted key sources, and
// both record every page clear, logic-page swap, gadget link/draw/visit,
// keyboard read and blit. The harness checks the two records word for word,
// then pins the shipped arithmetic on the C++ side:
//
//   `One_Time` allocates the shadow page at 320x200 and clears it and the
//   hidden page (`GSCREEN.CPP:108-123`);
//   `Init` runs `Init_Clear`/`Init_IO`/`Init_Theater` (`:140-147`);
//   `Flag_To_Redraw(false)` only sets `IsToUpdate`, `true` sets both
//   (`:223-231`), and `Render` passes `IsToRedraw` to `Draw_It` (`:404-444`);
//   `Input` dispatches through the button list and restores the logic page
//   (`:250-302`);
//   `Add_A_Button` unlinks then links at the tail (`:317-362`);
//   `Blit_Display` blits only when the seen width is not 320 (`:496-521`).
//
// The record layout is `CNC_GScreen_Record` from `gscreenstub.h`, repeated in
// `gscreenstub.cpp` and the crate.
#include "gscreen.h"

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_gscreen_td_create(void);
void cnc_gscreen_td_destroy(void *page);
void *cnc_gscreen_td_make_gadget(unsigned id, unsigned kind, int x, int y,
	int w, int h);
void cnc_gscreen_td_destroy_gadget(void *gadget);
void cnc_gscreen_td_one_time(void *page);
void cnc_gscreen_td_init(void *page, int theater);
void cnc_gscreen_td_init_clear(void *page);
void cnc_gscreen_td_init_io(void *page);
void cnc_gscreen_td_init_theater(void *page, int theater);
void cnc_gscreen_td_flag_to_redraw(void *page, bool complete);
void cnc_gscreen_td_input(void *page, int *key, int *x, int *y);
void cnc_gscreen_td_add_button(void *page, void *gadget);
void cnc_gscreen_td_remove_button(void *page, void *gadget);
void cnc_gscreen_td_render(void *page);
void cnc_gscreen_td_blit_display(void);
void cnc_gscreen_td_record_reset(void);
const CNC_GScreen_Record *cnc_gscreen_td_record(void);
void cnc_gscreen_td_push_key(int key);
void cnc_gscreen_td_push_input(int key);
void cnc_gscreen_td_set_seen_width(int width);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;

void expect_int(char const *what, int index, int actual, int expected)
{
	++checks;
	if (actual != expected) {
		++failures;
		std::printf("FAIL %s[%d]: got %d, expected %d\n", what, index, actual,
			expected);
	}
}

struct Fixture {
	GScreenClass cpp;
	void *rust;

	Fixture(void) : rust(cnc_gscreen_td_create()) {}
	~Fixture(void) { cnc_gscreen_td_destroy(rust); }
};

// Prepare both recorders and the page fixtures.
void begin(void)
{
	CNC_GScreen_Record_Reset();
	cnc_gscreen_td_record_reset();
}

void compare(char const *name)
{
	const CNC_GScreen_Record *cpp = CNC_GScreen_Record_Get();
	const CNC_GScreen_Record *rust = cnc_gscreen_td_record();
	const int *a = reinterpret_cast<const int *>(cpp);
	const int *b = reinterpret_cast<const int *>(rust);
	int words = (int)(sizeof(CNC_GScreen_Record) / sizeof(int));
	std::printf("==> %s\n", name);
	for (int index = 0; index < words; ++index) {
		expect_int("record", index, b[index], a[index]);
	}
}

void cpp_make_add(GScreenClass &page, int id, int kind, int x, int y, int w,
	int h, GadgetClass *gadget)
{
	gadget->CNC_ID = id;
	gadget->CNC_Kind = kind;
	gadget->X = x;
	gadget->Y = y;
	gadget->Width = w;
	gadget->Height = h;
	page.Add_A_Button(*gadget);
}

void rust_make_add(void *page, int id, int kind, int x, int y, int w, int h,
	void **gadget)
{
	*gadget = cnc_gscreen_td_make_gadget(id, kind, x, y, w, h);
	cnc_gscreen_td_add_button(page, *gadget);
}

} // namespace

int main(void)
{
	// The shipped constants.
	expect_int("THEATER_NONE", 0, THEATER_NONE, -1);
	expect_int("KN_NONE", 0, KN_NONE, 0);
	expect_int("KN_BUTTON", 0, KN_BUTTON, 0x8000);
	expect_int("LEFTPRESS", 0, (int)GadgetClass::LEFTPRESS, 1);
	expect_int("LEFTRELEASE", 0, (int)GadgetClass::LEFTRELEASE, 4);
	expect_int("RIGHTPRESS", 0, (int)GadgetClass::RIGHTPRESS, 0x10);
	expect_int("ICON_PIXEL_W", 0, ICON_PIXEL_W, 24);

	// 1. One_Time allocates and clears the shadow page.
	{
		begin();
		Fixture f;
		f.cpp.One_Time();
		cnc_gscreen_td_one_time(f.rust);
		compare("one time");

		const CNC_GScreen_Record *record = CNC_GScreen_Record_Get();
		expect_int("NewShadowCalls", 0, record->NewShadowCalls, 1);
		expect_int("ShadowW", 0, record->ShadowW, 320);
		expect_int("ShadowH", 0, record->ShadowH, 200);
		expect_int("ShadowClears", 0, record->ShadowClears, 1);
		expect_int("HiddenClears", 0, record->HiddenClears, 1);
	}

	// 2. Init clears and resets the button list.
	{
		begin();
		Fixture f;
		f.cpp.One_Time();
		cnc_gscreen_td_one_time(f.rust);
		GadgetClass gadget;
		void *rust_gadget = cnc_gscreen_td_make_gadget(7, 1, 0, 0, 0, 0);
		gadget.CNC_ID = 7;
		gadget.CNC_Kind = 1;
		f.cpp.Add_A_Button(gadget);
		cnc_gscreen_td_add_button(f.rust, rust_gadget);
		CNC_GScreen_Record_Reset();
		cnc_gscreen_td_record_reset();
		f.cpp.Init(THEATER_NONE);
		cnc_gscreen_td_init(f.rust, THEATER_NONE);
		compare("init");
		cnc_gscreen_td_destroy_gadget(rust_gadget);
	}

	// 3. Flag_To_Redraw and Render's forced flag.
	{
		begin();
		Fixture f;
		f.cpp.One_Time();
		cnc_gscreen_td_one_time(f.rust);
		f.cpp.Flag_To_Redraw(false);
		cnc_gscreen_td_flag_to_redraw(f.rust, false);
		f.cpp.Render();
		cnc_gscreen_td_render(f.rust);
		// A clean render does nothing; a complete redraw forces Draw_It.
		f.cpp.Render();
		cnc_gscreen_td_render(f.rust);
		f.cpp.Flag_To_Redraw(true);
		cnc_gscreen_td_flag_to_redraw(f.rust, true);
		f.cpp.Render();
		cnc_gscreen_td_render(f.rust);
		compare("flag and render");

		const CNC_GScreen_Record *record = CNC_GScreen_Record_Get();
		expect_int("DrawItCalls", 0, record->DrawItCalls, 2);
		expect_int("DrawItForced[0]", 0, record->DrawItForced[0], 1);
		expect_int("DrawItForced[1]", 1, record->DrawItForced[1], 1);
		expect_int("SetLogicCalls", 0, record->SetLogicCalls, 4);
		expect_int("SetLogicPages[0]", 0, record->SetLogicPages[0], 1);
		expect_int("SetLogicPages[1]", 1, record->SetLogicPages[1], 0);
	}

	// 4. Input without a button list consumes one keyboard key.
	{
		begin();
		Fixture f;
		f.cpp.One_Time();
		cnc_gscreen_td_one_time(f.rust);
		CNC_GScreen_Record_Reset();
		cnc_gscreen_td_record_reset();
		CNC_GScreen_Push_Key(0x100D);
		cnc_gscreen_td_push_key(0x100D);
		int cpp_key = 0, cpp_x = 0, cpp_y = 0;
		int rust_key = 0, rust_x = 0, rust_y = 0;
		f.cpp.Input(cpp_key, cpp_x, cpp_y);
		cnc_gscreen_td_input(f.rust, &rust_key, &rust_x, &rust_y);
		compare("input without buttons");
		expect_int("key", 0, rust_key, cpp_key);
		expect_int("x", 0, rust_x, cpp_x);
		expect_int("y", 0, rust_y, cpp_y);
		const CNC_GScreen_Record *record = CNC_GScreen_Record_Get();
		expect_int("KeyCheckCalls", 0, record->KeyCheckCalls, 1);
		expect_int("KeyGetCalls", 0, record->KeyGetCalls, 1);
		expect_int("AICalls", 0, record->AICalls, 1);
	}

	// 5. Input with the button list: page swap, dispatch and AI.
	{
		begin();
		Fixture f;
		f.cpp.One_Time();
		cnc_gscreen_td_one_time(f.rust);
		GadgetClass g1(0, 0, 0, 0, 0);
		GadgetClass g2(0, 0, 0, 0, 0);
		void *r1;
		void *r2;
		cpp_make_add(f.cpp, 7, 1, 0, 0, 0, 0, &g1);
		rust_make_add(f.rust, 7, 1, 0, 0, 0, 0, &r1);
		cpp_make_add(f.cpp, 8, 1, 0, 0, 0, 0, &g2);
		rust_make_add(f.rust, 8, 1, 0, 0, 0, 0, &r2);
		CNC_GScreen_Push_Input(100 | KN_BUTTON);
		cnc_gscreen_td_push_input(100 | KN_BUTTON);
		int cpp_key = 0, cpp_x = 0, cpp_y = 0;
		int rust_key = 0, rust_x = 0, rust_y = 0;
		f.cpp.Input(cpp_key, cpp_x, cpp_y);
		cnc_gscreen_td_input(f.rust, &rust_key, &rust_x, &rust_y);
		compare("input with buttons");
		expect_int("key", 0, rust_key, cpp_key);
		const CNC_GScreen_Record *record = CNC_GScreen_Record_Get();
		expect_int("AddTailCalls", 0, record->AddTailCalls, 1);
		expect_int("InputCalls", 0, record->InputCalls, 1);
		expect_int("SetLogicCalls", 0, record->SetLogicCalls, 2);
		expect_int("SetLogicPages[0]", 0, record->SetLogicPages[0], 1);
		expect_int("SetLogicPages[1]", 0, record->SetLogicPages[1], 0);

		// Removing the first button returns the tail as the new head.
		f.cpp.Remove_A_Button(g1);
		cnc_gscreen_td_remove_button(f.rust, r1);
		compare("remove the head");
		cnc_gscreen_td_destroy_gadget(r1);
		cnc_gscreen_td_destroy_gadget(r2);
	}

	// 6. Render draws the button list.
	{
		begin();
		Fixture f;
		f.cpp.One_Time();
		cnc_gscreen_td_one_time(f.rust);
		GadgetClass gadget(0, 0, 0, 0, 0);
		void *rust_gadget;
		cpp_make_add(f.cpp, 7, 1, 0, 0, 0, 0, &gadget);
		rust_make_add(f.rust, 7, 1, 0, 0, 0, 0, &rust_gadget);
		CNC_GScreen_Record_Reset();
		cnc_gscreen_td_record_reset();
		f.cpp.Render();
		cnc_gscreen_td_render(f.rust);
		compare("render with a button list");
		const CNC_GScreen_Record *record = CNC_GScreen_Record_Get();
		expect_int("DrawAllCalls", 0, record->DrawAllCalls, 1);
		expect_int("DrawAllForced", 0, record->DrawAllForced[0], 0);
		expect_int("MsgWidth", 0, record->MsgWidth, 0);
		expect_int("MsgDrawCalls", 0, record->MsgDrawCalls, 1);
		cnc_gscreen_td_destroy_gadget(rust_gadget);
	}

	// 7. Blit_Display branches on the seen width.
	{
		begin();
		Fixture f;
		f.cpp.One_Time();
		cnc_gscreen_td_one_time(f.rust);
		CNC_GScreen_Record_Reset();
		cnc_gscreen_td_record_reset();
		f.cpp.Blit_Display();
		cnc_gscreen_td_blit_display();
		expect_int("BlitCalls off 320", 0,
			CNC_GScreen_Record_Get()->BlitCalls, 0);
		SeenBuff.Width = 640;
		cnc_gscreen_td_set_seen_width(640);
		f.cpp.Blit_Display();
		cnc_gscreen_td_blit_display();
		compare("blit");
		const CNC_GScreen_Record *record = CNC_GScreen_Record_Get();
		expect_int("BlitCalls", 0, record->BlitCalls, 1);
		expect_int("BlitSrc", 0, record->BlitSrc, 1);
		expect_int("BlitDst", 0, record->BlitDst, 0);
		expect_int("MouseDrawCalls", 0, record->MouseDrawCalls, 1);
		expect_int("MouseEraseCalls", 0, record->MouseEraseCalls, 1);
	}

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILED: %d of %d checks\n", failures, checks);
	return 1;
}
