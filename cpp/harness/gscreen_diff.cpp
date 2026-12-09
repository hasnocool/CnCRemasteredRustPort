// Differential harness for `GScreenClass` (`REDALERT/GSCREEN.CPP`).
//
// The C++ side is the shipped `GScreenClass` over the closure stub in
// `cpp/extracted/gscreen`; the Rust side is `rust/cnc_gscreen`. Both are
// driven with the same method sequence and the same scripted key sources, and
// both record every page clear, logic-page swap, gadget link/draw/visit,
// keyboard read, render bracket and shadow blit. The harness checks the two
// records word for word, then pins the shipped arithmetic on the C++ side:
//
//   `One_Time` allocates the shadow page at 320x200 and clears it and
//   `HidPage` (`GSCREEN.CPP:106-116`);
//   `Init` runs `Init_Clear`/`Init_IO`/`Init_Theater`;
//   `Flag_To_Redraw(false)` only sets `IsToUpdate`, `true` sets both;
//   `Render` brackets with BStart/BEnd, copies `SeenPage` to the shadow page
//   only on a full redraw, and restores the logic page (`:386-441`);
//   `Input` dispatches through the button list (`:269-306`);
//   `Add_A_Button` unlinks then links at the tail (`:327-350`);
//   `Blit_Display` always calls `Shadow_Blit` (`:463-482`).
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
void *cnc_gscreen_create(void);
void cnc_gscreen_destroy(void *page);
void *cnc_gscreen_make_gadget(unsigned id, unsigned kind, int x, int y,
	int w, int h);
void cnc_gscreen_destroy_gadget(void *gadget);
void cnc_gscreen_one_time(void *page);
void cnc_gscreen_init(void *page, int theater);
void cnc_gscreen_flag_to_redraw(void *page, bool complete);
void cnc_gscreen_input(void *page, int *key, int *x, int *y);
void cnc_gscreen_add_button(void *page, void *gadget);
void cnc_gscreen_remove_button(void *page, void *gadget);
void cnc_gscreen_render(void *page);
void cnc_gscreen_blit_display(void *page);
void cnc_gscreen_record_reset(void);
const CNC_GScreen_Record *cnc_gscreen_record(void);
void cnc_gscreen_push_key(int key);
void cnc_gscreen_push_input(int key);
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

	Fixture(void) : rust(cnc_gscreen_create()) {}
	~Fixture(void) { cnc_gscreen_destroy(rust); }
};

void begin(void)
{
	CNC_GScreen_Record_Reset();
	cnc_gscreen_record_reset();
}

void compare(char const *name)
{
	const CNC_GScreen_Record *cpp = CNC_GScreen_Record_Get();
	const CNC_GScreen_Record *rust = cnc_gscreen_record();
	const int *a = reinterpret_cast<const int *>(cpp);
	const int *b = reinterpret_cast<const int *>(rust);
	int words = (int)(sizeof(CNC_GScreen_Record) / sizeof(int));
	std::printf("==> %s\n", name);
	for (int index = 0; index < words; ++index) {
		expect_int("record", index, b[index], a[index]);
	}
}

void cpp_make_add(GScreenClass &page, int id, int kind, GadgetClass *gadget)
{
	gadget->CNC_ID = id;
	gadget->CNC_Kind = kind;
	page.Add_A_Button(*gadget);
}

void rust_make_add(void *page, int id, int kind, void **gadget)
{
	*gadget = cnc_gscreen_make_gadget(id, kind, 0, 0, 0, 0);
	cnc_gscreen_add_button(page, *gadget);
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
		cnc_gscreen_one_time(f.rust);
		compare("one time");

		const CNC_GScreen_Record *record = CNC_GScreen_Record_Get();
		expect_int("NewShadowCalls", 0, record->NewShadowCalls, 1);
		expect_int("ShadowW", 0, record->ShadowW, 320);
		expect_int("ShadowH", 0, record->ShadowH, 200);
		expect_int("ShadowClears", 0, record->ShadowClears, 1);
		expect_int("HidClears", 0, record->HidClears, 1);
	}

	// 2. Init clears and resets the button list.
	{
		begin();
		Fixture f;
		f.cpp.One_Time();
		cnc_gscreen_one_time(f.rust);
		GadgetClass gadget;
		void *rust_gadget = cnc_gscreen_make_gadget(7, 1, 0, 0, 0, 0);
		cpp_make_add(f.cpp, 7, 1, &gadget);
		cnc_gscreen_add_button(f.rust, rust_gadget);
		CNC_GScreen_Record_Reset();
		cnc_gscreen_record_reset();
		f.cpp.Init(THEATER_NONE);
		cnc_gscreen_init(f.rust, THEATER_NONE);
		compare("init");
		cnc_gscreen_destroy_gadget(rust_gadget);
	}

	// 3. Flag_To_Redraw and Render's shadow blit / bracket.
	{
		begin();
		Fixture f;
		f.cpp.One_Time();
		cnc_gscreen_one_time(f.rust);
		f.cpp.Flag_To_Redraw(false);
		cnc_gscreen_flag_to_redraw(f.rust, false);
		f.cpp.Render();
		cnc_gscreen_render(f.rust);
		f.cpp.Render();
		cnc_gscreen_render(f.rust);
		f.cpp.Flag_To_Redraw(true);
		cnc_gscreen_flag_to_redraw(f.rust, true);
		f.cpp.Render();
		cnc_gscreen_render(f.rust);
		compare("flag and render");

		const CNC_GScreen_Record *record = CNC_GScreen_Record_Get();
		expect_int("DrawItCalls", 0, record->DrawItCalls, 2);
		expect_int("DrawItForced[0]", 0, record->DrawItForced[0], 1);
		expect_int("DrawItForced[1]", 1, record->DrawItForced[1], 1);
		expect_int("ToBufferCalls", 0, record->ToBufferCalls, 2);
		expect_int("HideMouseCalls", 0, record->HideMouseCalls, 2);
		expect_int("ShowMouseCalls", 0, record->ShowMouseCalls, 2);
		expect_int("BStartCalls", 0, record->BStartCalls, 2);
		expect_int("BEndCalls", 0, record->BEndCalls, 2);
	}

	// 4. Input without a button list consumes one keyboard key.
	{
		begin();
		Fixture f;
		f.cpp.One_Time();
		cnc_gscreen_one_time(f.rust);
		CNC_GScreen_Record_Reset();
		cnc_gscreen_record_reset();
		CNC_GScreen_Push_Key(0x100D);
		cnc_gscreen_push_key(0x100D);
		int cpp_key = 0, cpp_x = 0, cpp_y = 0;
		int rust_key = 0, rust_x = 0, rust_y = 0;
		f.cpp.Input(cpp_key, cpp_x, cpp_y);
		cnc_gscreen_input(f.rust, &rust_key, &rust_x, &rust_y);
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
		cnc_gscreen_one_time(f.rust);
		GadgetClass g1;
		GadgetClass g2;
		void *r1;
		void *r2;
		cpp_make_add(f.cpp, 7, 1, &g1);
		rust_make_add(f.rust, 7, 1, &r1);
		cpp_make_add(f.cpp, 8, 1, &g2);
		rust_make_add(f.rust, 8, 1, &r2);
		CNC_GScreen_Push_Input(100 | KN_BUTTON);
		cnc_gscreen_push_input(100 | KN_BUTTON);
		int cpp_key = 0, cpp_x = 0, cpp_y = 0;
		int rust_key = 0, rust_x = 0, rust_y = 0;
		f.cpp.Input(cpp_key, cpp_x, cpp_y);
		cnc_gscreen_input(f.rust, &rust_key, &rust_x, &rust_y);
		compare("input with buttons");
		expect_int("key", 0, rust_key, cpp_key);
		const CNC_GScreen_Record *record = CNC_GScreen_Record_Get();
		expect_int("AddTailCalls", 0, record->AddTailCalls, 1);
		expect_int("InputCalls", 0, record->InputCalls, 1);
		expect_int("SetLogicCalls", 0, record->SetLogicCalls, 2);
		expect_int("SetLogicPages[0]", 0, record->SetLogicPages[0], 1);
		expect_int("SetLogicPages[1]", 0, record->SetLogicPages[1], 0);

		f.cpp.Remove_A_Button(g1);
		cnc_gscreen_remove_button(f.rust, r1);
		compare("remove the head");
		cnc_gscreen_destroy_gadget(r1);
		cnc_gscreen_destroy_gadget(r2);
	}

	// 6. Render draws the button list.
	{
		begin();
		Fixture f;
		f.cpp.One_Time();
		cnc_gscreen_one_time(f.rust);
		GadgetClass gadget;
		void *rust_gadget;
		cpp_make_add(f.cpp, 7, 1, &gadget);
		rust_make_add(f.rust, 7, 1, &rust_gadget);
		CNC_GScreen_Record_Reset();
		cnc_gscreen_record_reset();
		f.cpp.Render();
		cnc_gscreen_render(f.rust);
		compare("render with a button list");
		const CNC_GScreen_Record *record = CNC_GScreen_Record_Get();
		expect_int("DrawAllCalls", 0, record->DrawAllCalls, 1);
		expect_int("DrawAllForced", 0, record->DrawAllForced[0], 0);
		expect_int("MsgWidth", 0, record->MsgWidth, 0);
		expect_int("MsgDrawCalls", 0, record->MsgDrawCalls, 1);
		cnc_gscreen_destroy_gadget(rust_gadget);
	}

	// 7. Blit_Display always shadow blits.
	{
		begin();
		Fixture f;
		f.cpp.One_Time();
		cnc_gscreen_one_time(f.rust);
		CNC_GScreen_Record_Reset();
		cnc_gscreen_record_reset();
		f.cpp.Blit_Display();
		cnc_gscreen_blit_display(f.rust);
		compare("blit");
		const CNC_GScreen_Record *record = CNC_GScreen_Record_Get();
		expect_int("ShadowBlitCalls", 0, record->ShadowBlitCalls, 1);
		expect_int("BStartCalls", 0, record->BStartCalls, 1);
		expect_int("BEndCalls", 0, record->BEndCalls, 1);
	}

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILED: %d of %d checks\n", failures, checks);
	return 1;
}
