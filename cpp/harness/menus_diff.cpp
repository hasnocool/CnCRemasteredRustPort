// Differential test: the Red Alert menu system from REDALERT/MENUS.CPP vs the
// cpp2rust translation.
//
// Both halves compile the same extraction, `cpp/extracted/menus`: the module
// plus `menusstub.cpp`, which carries the recorder, the scripted keyboard and
// gadget input, the menu tables and the globals. The C++ half reads its record
// directly; the Rust half reads its own through `cnc_menus_record`. The two
// records are compared field for field, and so are the `MenuList`/`WindowList`
// cells the unit mutates and `UnknownKey`.
//
// Scenarios:
//   * `Setup_Menu` with three entries: the initial clear print, the per-row
//     prints with the highlight on the selected row, and `Keyboard->Clear`;
//   * `Check_Menu` with `KN_DOWN`, `KN_RETURN`, a first-letter key and a mouse
//     hover;
//   * `Do_Menu` with ESC: the sizing arithmetic in `MenuList`/`WindowList` and
//     the window changes;
//   * `Main_Menu` with EXIT, with and without the expansion button, including
//     the `KN_DOWN` navigation in the expansion case.
//
// Build/run manually:
//
//   clang++ -std=c++14 -O2 -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG \
//     -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS \
//     -Icpp/extracted/menus -Icpp/win32shim \
//     cpp/harness/menus_diff.cpp cpp/extracted/menus/menus.cpp \
//     cpp/extracted/menus/menusstub.cpp rust/target/release/libcnc_menus.a \
//     -lpthread -ldl -lm -o /tmp/cnc_menus_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>

#include "menusstub.h"

void Setup_Menu(int menu, char const * text[], unsigned long field, int index,
                int skip);
int Check_Menu(int menu, char const * text[], char * selection, long field,
               int index);
int Do_Menu(char const ** strings, bool blue);
int Main_Menu(unsigned long timeout);

extern int UnknownKey;

extern "C" {
void cnc_menus_reset();
void cnc_menus_record(CNC_Menus_Record * out);
void cnc_menus_push_input(int key);
void cnc_menus_set_mouse(int x, int y);
void cnc_menus_set_expansions(int on);
void cnc_menus_set_running_as_dll(int on);
void cnc_menus_set_required_cd(int cd);
void cnc_menus_set_options_volume(int volume);
void cnc_menus_set_tick_count(uint64_t value);
void cnc_menus_set_origin(uint32_t x, uint32_t y);
void cnc_menus_set_fonts(int width, int height, int spacing);
void cnc_menus_set_menu_entry(int menu, int index, int value);
int cnc_menus_menu_entry(int menu, int index);
void cnc_menus_set_window_entry(int window, int index, int value);
int cnc_menus_window_entry(int window, int index);
int cnc_menus_unknown_key();
void cnc_menus_setup_menu(int menu, char const ** text, uint64_t field,
                          int index, int skip);
int cnc_menus_check_menu(int menu, char const ** text, char * selection,
                         int64_t field, int index);
int cnc_menus_do_menu(char const ** text);
int cnc_menus_main_menu(uint64_t timeout);
}

namespace {

int checks = 0;
int failures = 0;

const int MENUX = 0;
const int MENUY = 1;
const int ITEMWIDTH = 2;
const int ITEMSHIGH = 3;
const int MSELECTED = 4;
const int NORMCOL = 5;
const int HILITE = 6;

void check(int ok, char const * what) {
	checks++;
	if (!ok) {
		std::printf("FAIL %s\n", what);
		failures++;
	}
}

void reset_both() {
	CNC_Menus_Record_Reset();
	cnc_menus_reset();
}

void set_menu(int menu, int index, int value) {
	MenuList[menu][index] = value;
	cnc_menus_set_menu_entry(menu, index, value);
}

void set_window(int window, int index, int value) {
	WindowList[window][index] = value;
	cnc_menus_set_window_entry(window, index, value);
}

void set_origin(int x, int y) {
	WinX = (unsigned)x;
	WinY = (unsigned)y;
	cnc_menus_set_origin((uint32_t)x, (uint32_t)y);
}

void set_fonts(int w, int h, int spacing) {
	FontWidth = w;
	FontHeight = h;
	FontYSpacing = spacing;
	cnc_menus_set_fonts(w, h, spacing);
}

void push_both(int key) {
	CNC_Menus_Push_Input(key);
	cnc_menus_push_input(key);
}

void mouse_both(int x, int y) {
	CNC_Menus_Set_Mouse(x, y);
	cnc_menus_set_mouse(x, y);
}

void expansions_both(int on) {
	CNC_Menus_Set_Expansions(on);
	cnc_menus_set_expansions(on);
}

void compare(char const * what) {
	CNC_Menus_Record cpp = *CNC_Menus_Record_Get();
	CNC_Menus_Record rust;
	std::memset(&rust, 0, sizeof(rust));
	cnc_menus_record(&rust);
	checks++;
	if (std::memcmp(&cpp, &rust, sizeof(cpp)) != 0) {
		char const * a = (char const *)&cpp;
		char const * b = (char const *)&rust;
		std::size_t at = 0;
		while (at < sizeof(cpp) && a[at] == b[at]) at++;
		std::printf("FAIL record %s at byte %lu\n", what, (unsigned long)at);
		failures++;
	}

	for (int m = 0; m < 8; m++) {
		for (int i = 0; i < 8; i++) {
			if (MenuList[m][i] != cnc_menus_menu_entry(m, i)) {
				std::printf("FAIL menu[%d][%d] %s: cpp=%d rust=%d\n", m, i,
				            what, MenuList[m][i], cnc_menus_menu_entry(m, i));
				failures++;
				checks++;
			}
		}
	}
	for (int w = 0; w < 9; w++) {
		for (int i = 0; i < 9; i++) {
			if (WindowList[w][i] != cnc_menus_window_entry(w, i)) {
				std::printf("FAIL window[%d][%d] %s\n", w, i, what);
				failures++;
			}
		}
	}
	if (UnknownKey != cnc_menus_unknown_key()) {
		std::printf("FAIL UnknownKey %s: cpp=%d rust=%d\n", what, UnknownKey,
		            cnc_menus_unknown_key());
		failures++;
	}
}

void fill_menu() {
	set_origin(0, 0);
	set_fonts(8, 8, 2);
	set_menu(0, MENUX, 5);
	set_menu(0, MENUY, 10);
	set_menu(0, ITEMWIDTH, 10);
	set_menu(0, ITEMSHIGH, 3);
	set_menu(0, MSELECTED, 1);
	set_menu(0, NORMCOL, 3);
	set_menu(0, HILITE, 7);
}

void drive_setup() {
	reset_both();
	fill_menu();
	char const * items[] = {"Alpha", "Beta", "Gamma"};
	Setup_Menu(0, items, 0xFF, 0, 4);
	cnc_menus_setup_menu(0, items, 0xFF, 0, 4);
	compare("setup");
}

void drive_check(int key, char const * what) {
	reset_both();
	fill_menu();
	char const * items[] = {"Alpha", "Beta", "Gamma"};
	Setup_Menu(0, items, 0xFF, 0, 0);
	cnc_menus_setup_menu(0, items, 0xFF, 0, 0);
	push_both(key);
	int cpp = Check_Menu(0, items, 0, 0xFF, 0);
	int rust = cnc_menus_check_menu(0, items, 0, 0xFF, 0);
	checks++;
	if (cpp != rust) {
		std::printf("FAIL %s return: cpp=%d rust=%d\n", what, cpp, rust);
		failures++;
	}
	compare(what);
}

void drive_hover() {
	reset_both();
	set_origin(0, 0);
	set_fonts(8, 8, 2);
	set_menu(0, MENUX, 1);
	set_menu(0, MENUY, 1);
	set_menu(0, ITEMWIDTH, 10);
	set_menu(0, ITEMSHIGH, 3);
	set_menu(0, MSELECTED, 0);
	set_menu(0, NORMCOL, 3);
	set_menu(0, HILITE, 7);
	char const * items[] = {"Alpha", "Beta", "Gamma"};
	Setup_Menu(0, items, 0xFF, 0, 0);
	cnc_menus_setup_menu(0, items, 0xFF, 0, 0);
	mouse_both(40, 17);
	int cpp = Check_Menu(0, items, 0, 0xFF, 0);
	int rust = cnc_menus_check_menu(0, items, 0, 0xFF, 0);
	checks++;
	if (cpp != rust) {
		std::printf("FAIL hover return: cpp=%d rust=%d\n", cpp, rust);
		failures++;
	}
	compare("hover");
}

void drive_do_menu() {
	reset_both();
	char const * items[] = {"Alpha", "Beta", 0};
	push_both(KN_ESC);
	int cpp = Do_Menu(items, false);
	int rust = cnc_menus_do_menu(items);
	checks++;
	if (cpp != rust) {
		std::printf("FAIL do_menu return: cpp=%d rust=%d\n", cpp, rust);
		failures++;
	}
	compare("do_menu");
}

void drive_main(const char * tag) {
	reset_both();
	push_both(106 | KN_BUTTON); // exit
	int cpp = Main_Menu(0);
	int rust = cnc_menus_main_menu(0);
	checks++;
	if (cpp != rust) {
		std::printf("FAIL %s return: cpp=%d rust=%d\n", tag, cpp, rust);
		failures++;
	}
	compare(tag);
}

void drive_main_expansion() {
	reset_both();
	expansions_both(1);
	push_both(KN_DOWN);
	push_both(106 | KN_BUTTON);
	int cpp = Main_Menu(0);
	int rust = cnc_menus_main_menu(0);
	checks++;
	if (cpp != rust) {
		std::printf("FAIL expansion return: cpp=%d rust=%d\n", cpp, rust);
		failures++;
	}
	compare("main expansion");
}

} // namespace

int main() {
	drive_setup();
	drive_check(KN_DOWN, "down");
	drive_check(KN_RETURN, "return");
	drive_check('B', "letter");
	drive_hover();
	drive_do_menu();
	drive_main("main exit");
	drive_main_expansion();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("%d checks, %d failures\n", checks, failures);
	return 1;
}
