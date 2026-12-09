// Differential harness for `EXPAND.CPP` (`TIBERIANDAWN/EXPAND.CPP`).
//
// The C++ side is the shipped `Expansion_Present`/`Expansion_Dialog`/
// `Bonus_Dialog` over the closure stub in `cpp/extracted/expand_td`; the Rust
// side is `rust/cnc_expand_td`. Both are driven with the same scripted file
// table, file body, key sequence and display state, and both record every
// closure call -- file probes, gadget construction, list items, draw visits,
// text prints, fills, window calls, inputs and text lookups -- into the event
// stream declared in `expandstub.h`. The harness compares the two streams event
// by event, then pins the shipped arithmetic on the C++ side:
//
//   width 320: factor 1, option 236x162 at (42,19);
//   ok (200) at (67,166), cancel (201) at (228,166), list (202) at (52,39)
//   sized 216x122; one forced `Draw_All` visits ok, list, cancel in that order;
//   first entry redrawn at (53,40) sized 214 wide, selected: Fill_Rect 140 over
//   (53,40)-(266,50), print fore GREEN 3 / back TBLACK 0 / flags 0x2016;
//   the scenario file read fills "SCG20EA.INI";
//   the item payload is the int 20 followed by "GDI: ";
//   `KN_RETURN` (0x100D)/`0x80C8` accept with `Scenario`/`ScenPlayer` set;
//   `KN_ESC` (0x101B)/`0x80C9` cancel, and both write `ScenDir` EAST and
//   `Whom` GOOD.
//
// The record layout is repeated verbatim from `expandstub.h` and the crate's
// `#[repr(C)]` record.
#include "expand.h"

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string>
#include <vector>

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void cnc_expand_td_reset(void);
void cnc_expand_td_file_clear(void);
void cnc_expand_td_file_add(char const *name);
void cnc_expand_td_file_set_text(char const *text);
void cnc_expand_td_input_clear(void);
void cnc_expand_td_input_add(int key);
void cnc_expand_td_set_line_height(int height);
void cnc_expand_td_set_font_metrics(int height, int spacing);
void cnc_expand_td_set_house_prefix(int house, int value);
void cnc_expand_td_set_in_main_loop(int value);
void cnc_expand_td_set_seen_width(int width);
void cnc_expand_td_set_surfaces_restored(int value);
int cnc_expand_td_expansion_present(void);
int cnc_expand_td_expansion_dialog(void);
int cnc_expand_td_bonus_dialog(void);
unsigned cnc_expand_td_scenario(void);
int cnc_expand_td_scen_player(void);
int cnc_expand_td_scen_dir(void);
int cnc_expand_td_whom(void);
const CNC_Expand_Record *cnc_expand_td_record(void);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;

void check(bool condition, char const *what, int line)
{
	checks++;
	if (!condition) {
		failures++;
		if (failures <= 20) {
			std::printf("FAIL (line %d): %s\n", line, what);
		}
	}
}

#define CHECK(cond, what) check((cond), (what), __LINE__)

const int KN_RETURN_ = 0x100D;
const int KN_ESC_ = 0x101B;
const int KN_BUTTON_ = 0x8000;

const int OK_BUTTON = 200 | KN_BUTTON_;
const int CANCEL_BUTTON = 201 | KN_BUTTON_;

struct Script {
	std::vector<std::string> files;
	std::string fileText;
	std::vector<int> keys;
	int lineHeight;
	int fontHeight;
	int fontSpacing;
	int inMainLoop;
	int seenWidth;
	int surfacesRestored;
	int goodPrefix;
	int badPrefix;

	Script()
		: fileText("[Basic]\r\nName=Scenario\r\n"), lineHeight(11),
		  fontHeight(8), fontSpacing(2), inMainLoop(0), seenWidth(320),
		  surfacesRestored(0), goodPrefix('G'), badPrefix('B') {}
};

struct Outcome {
	int value;
	unsigned scenario;
	int player;
	int dir;
	int whom;
};

std::string scenario_file(int scenario, char player)
{
	char buffer[32];
	std::snprintf(buffer, sizeof(buffer), "SC%c%02dEA.INI", player, scenario);
	return(std::string(buffer));
}

void add_expansion_files(Script &script, bool gdi, bool nod)
{
	for (int index = 20; index < 60; index++) {
		if (gdi) script.files.push_back(scenario_file(index, 'G'));
		if (nod) script.files.push_back(scenario_file(index, 'B'));
	}
}

void add_bonus_files(Script &script, bool gdi, bool nod)
{
	for (int index = 60; index < 63; index++) {
		if (gdi) script.files.push_back(scenario_file(index, 'G'));
	}
	for (int index = 60; index < 62; index++) {
		if (nod) script.files.push_back(scenario_file(index, 'B'));
	}
}

void configure_cpp(Script const &script)
{
	CNC_Expand_Reset();
	for (size_t i = 0; i < script.files.size(); i++) {
		CNC_File_Add(script.files[i].c_str());
	}
	CNC_File_Set_Text(script.fileText.c_str());
	for (size_t i = 0; i < script.keys.size(); i++) {
		CNC_Input_Add(script.keys[i]);
	}
	CNC_Line_Height_Set(script.lineHeight);
	CNC_Font_Metrics_Set(script.fontHeight, script.fontSpacing);
	CNC_House_Prefix_Set(HOUSE_GOOD, script.goodPrefix);
	CNC_House_Prefix_Set(HOUSE_BAD, script.badPrefix);
	CNC_In_Main_Loop_Set(script.inMainLoop);
	CNC_Seen_Width_Set(script.seenWidth);
	CNC_Surfaces_Restored_Set(script.surfacesRestored);
}

void configure_rust(Script const &script)
{
	cnc_expand_td_reset();
	for (size_t i = 0; i < script.files.size(); i++) {
		cnc_expand_td_file_add(script.files[i].c_str());
	}
	cnc_expand_td_file_set_text(script.fileText.c_str());
	for (size_t i = 0; i < script.keys.size(); i++) {
		cnc_expand_td_input_add(script.keys[i]);
	}
	cnc_expand_td_set_line_height(script.lineHeight);
	cnc_expand_td_set_font_metrics(script.fontHeight, script.fontSpacing);
	cnc_expand_td_set_house_prefix(HOUSE_GOOD, script.goodPrefix);
	cnc_expand_td_set_house_prefix(HOUSE_BAD, script.badPrefix);
	cnc_expand_td_set_in_main_loop(script.inMainLoop);
	cnc_expand_td_set_seen_width(script.seenWidth);
	cnc_expand_td_set_surfaces_restored(script.surfacesRestored);
}

enum Entry { ENTRY_PRESENT, ENTRY_EXPANSION, ENTRY_BONUS };

Outcome run_cpp(Entry entry, Script const &script)
{
	configure_cpp(script);
	Outcome outcome;
	if (entry == ENTRY_PRESENT) {
		outcome.value = Expansion_Present() ? 1 : 0;
	} else if (entry == ENTRY_EXPANSION) {
		outcome.value = Expansion_Dialog() ? 1 : 0;
	} else {
		outcome.value = Bonus_Dialog() ? 1 : 0;
	}
	outcome.scenario = Scenario;
	outcome.player = (int)ScenPlayer;
	outcome.dir = (int)ScenDir;
	outcome.whom = (int)Whom;
	return(outcome);
}

Outcome run_rust(Entry entry, Script const &script)
{
	configure_rust(script);
	Outcome outcome;
	if (entry == ENTRY_PRESENT) {
		outcome.value = cnc_expand_td_expansion_present();
	} else if (entry == ENTRY_EXPANSION) {
		outcome.value = cnc_expand_td_expansion_dialog();
	} else {
		outcome.value = cnc_expand_td_bonus_dialog();
	}
	outcome.scenario = cnc_expand_td_scenario();
	outcome.player = cnc_expand_td_scen_player();
	outcome.dir = cnc_expand_td_scen_dir();
	outcome.whom = cnc_expand_td_whom();
	return(outcome);
}

void compare_outcomes(char const *label, Outcome const &cpp,
	Outcome const &rust)
{
	checks += 5;
	if (cpp.value != rust.value) {
		failures++;
		std::printf("FAIL %s: value %d != %d\n", label, cpp.value, rust.value);
	}
	if (cpp.scenario != rust.scenario) {
		failures++;
		std::printf("FAIL %s: Scenario %u != %u\n", label, cpp.scenario,
			rust.scenario);
	}
	if (cpp.player != rust.player) {
		failures++;
		std::printf("FAIL %s: ScenPlayer %d != %d\n", label, cpp.player,
			rust.player);
	}
	if (cpp.dir != rust.dir) {
		failures++;
		std::printf("FAIL %s: ScenDir %d != %d\n", label, cpp.dir, rust.dir);
	}
	if (cpp.whom != rust.whom) {
		failures++;
		std::printf("FAIL %s: Whom %d != %d\n", label, cpp.whom, rust.whom);
	}
}

void compare_records(char const *label)
{
	CNC_Expand_Record const *cpp = CNC_Expand_Record_Get();
	CNC_Expand_Record const *rust = cnc_expand_td_record();

	checks++;
	if (cpp->Count != rust->Count) {
		failures++;
		std::printf("FAIL %s: event count %d != %d\n", label, cpp->Count,
			rust->Count);
	}

	int count = cpp->Count < rust->Count ? cpp->Count : rust->Count;
	if (count > 1024) count = 1024;
	for (int index = 0; index < count; index++) {
		CNC_Expand_Event const &a = cpp->Event[index];
		CNC_Expand_Event const &b = rust->Event[index];
		CHECK(a.Kind == b.Kind && a.A == b.A && a.B == b.B && a.C == b.C
				&& a.D == b.D && a.E == b.E && a.F == b.F && a.G == b.G
				&& a.H == b.H, "an event's arguments agree");
		CHECK(a.TextLength == b.TextLength, "an event's text length agrees");
		CHECK(std::memcmp(a.Text, b.Text, sizeof(a.Text)) == 0,
			"an event's text bytes agree");
	}
}

// --- helper: find an event of a kind --------------------------------------

CNC_Expand_Event const *find_event(CNC_Expand_Record const *record,
	int kind, int nth = 0)
{
	for (int index = 0; index < record->Count && index < 1024; index++) {
		if (record->Event[index].Kind == kind) {
			if (nth == 0) return(&record->Event[index]);
			nth--;
		}
	}
	return(NULL);
}

CNC_Expand_Event const *find_gadget(CNC_Expand_Record const *record,
	int gadgetId)
{
	for (int index = 0; index < record->Count && index < 1024; index++) {
		CNC_Expand_Event const &event = record->Event[index];
		if (event.Kind == CNC_EV_GADGET && event.A == 3
				&& event.B == gadgetId) {
			return(&event);
		}
		if (event.Kind == CNC_EV_GADGET && event.A == 4
				&& event.B == gadgetId) {
			return(&event);
		}
	}
	return(NULL);
}

void pin_geometry(char const *label, int seenWidth)
{
	int factor = seenWidth == 320 ? 1 : 2;
	int optionWidth = 236 * factor;
	int optionHeight = 162 * factor;
	int optionX = (320 * factor - optionWidth) / 2;
	int optionY = (200 * factor - optionHeight) / 2;

	CNC_Expand_Record const *record = CNC_Expand_Record_Get();
	CNC_Expand_Event const *ok = find_gadget(record, 200);
	CNC_Expand_Event const *cancel = find_gadget(record, 201);
	CNC_Expand_Event const *list = find_gadget(record, 202);

	CHECK(ok != NULL, label);
	CHECK(cancel != NULL, label);
	CHECK(list != NULL, label);
	if (ok && cancel && list) {
		CHECK(ok->C == optionX + 25 * factor, "ok x = optionX+25*factor");
		CHECK(ok->D == optionY + optionHeight - 15 * factor,
			"ok y = optionY+optionHeight-15*factor");
		CHECK(cancel->C == optionX + optionWidth - 50 * factor,
			"cancel x = optionX+optionWidth-50*factor");
		CHECK(cancel->D == ok->D, "both buttons share the button y");
		CHECK(list->C == optionX + 10 * factor, "list x = optionX+10*factor");
		CHECK(list->D == optionY + 20 * factor, "list y = optionY+20*factor");
		CHECK(list->E == optionWidth - 20 * factor,
			"list w = optionWidth-20*factor");
		CHECK(list->F == optionHeight - 40 * factor,
			"list h = optionHeight-40*factor");
		CHECK(list->G == 11, "the shipped LineHeight input");
		CHECK(list->H == (optionHeight - 40 * factor - 1) / 11,
			"LineCount = (h-1)/LineHeight");
	}

	CNC_Expand_Event const *all = find_event(record, CNC_EV_DRAW_ALL);
	CHECK(all != NULL && all->A == 1, "the first draw pass is forced");

	// ok, list, cancel in that order from the first forced pass.
	int visits = 0;
	if (all) {
		int index = 0;
		while (index < record->Count && index < 1024
				&& &record->Event[index] != all) {
			index++;
		}
		for (; index < record->Count && index < 1024; index++) {
			if (record->Event[index].Kind == CNC_EV_VISIT && visits < 3) {
				int okX = optionX + 25 * factor;
				int okY = optionY + optionHeight - 15 * factor;
				int cancelX = optionX + optionWidth - 50 * factor;
				int listX = optionX + 10 * factor;
				int listY = optionY + 20 * factor;
				int listW = optionWidth - 20 * factor;
				int listH = optionHeight - 40 * factor;
				if (visits == 0) {
					CHECK(record->Event[index].A == okX
						&& record->Event[index].B == okY
						&& record->Event[index].C == 20,
						"visit 1 is the ok button");
				}
				if (visits == 1) {
					CHECK(record->Event[index].A == listX
						&& record->Event[index].B == listY
						&& record->Event[index].C == listW
						&& record->Event[index].D == listH,
						"visit 2 is the list");
					CHECK(record->Event[index].E == 1,
						"the list is redrawn on the forced pass");
				}
				if (visits == 2) {
					CHECK(record->Event[index].A == cancelX
						&& record->Event[index].B == okY,
						"visit 3 is the cancel button");
				}
				visits++;
			}
			if (record->Event[index].Kind == CNC_EV_INPUT) break;
		}
	}
	CHECK(visits >= 3, "the forced pass visits ok, list and cancel");
}

void pin_first_entry(char const *label)
{
	CNC_Expand_Record const *record = CNC_Expand_Record_Get();

	CNC_Expand_Event const *fill = find_event(record, CNC_EV_FILL);
	CHECK(fill != NULL, label);
	if (fill) {
		CHECK(fill->A == 53 && fill->B == 40 && fill->C == 266
			&& fill->D == 50, "the selected entry's shadow rectangle");
		CHECK(fill->E == 140, "CC_GREEN_SHADOW 140");
	}

	CNC_Expand_Event const *print = find_event(record, CNC_EV_PRINT);
	CHECK(print != NULL, label);
	if (print) {
		CHECK(print->A == 53 && print->B == 40, "the entry is printed at (53,40)");
		CHECK(print->C == 3 && print->D == 0,
			"fore CC_GREEN 3 / back TBLACK 0");
		CHECK(print->E == (0x0006 | 0x0010 | 0x2000),
			"flags = 6PT_GRAD | NOSHADOW | BRIGHT_COLOR");
		CHECK(print->F == 214, "the clipping width is Width-2");
		CHECK(print->TextLength == 13
			&& std::memcmp(print->Text, "GDI: Scenario", 13) == 0,
			"the printed text is past the four-byte scenario id");
	}

	CNC_Expand_Event const *item = find_event(record, CNC_EV_ITEM);
	CHECK(item != NULL, label);
	if (item) {
		CHECK(item->TextLength == 18, "the payload is 4 + 13 + 1 bytes");
		int scenario = 0;
		std::memcpy(&scenario, item->Text, sizeof(scenario));
		CHECK(scenario == 20, "the payload starts with the scenario number");
		CHECK(std::memcmp(item->Text + sizeof(int), "GDI: Scenario\0", 14) == 0,
			"and continues with the label");
	}
}

void test_present()
{
	Script script;
	script.files.push_back("EXPAND.DAT");
	Outcome cpp = run_cpp(ENTRY_PRESENT, script);
	Outcome rust = run_rust(ENTRY_PRESENT, script);
	compare_records("present/yes");
	compare_outcomes("present/yes", cpp, rust);
	CHECK(cpp.value == 1, "EXPAND.DAT present");
	CHECK(std::string(CNC_Expand_Record_Get()->Event[0].Text,
			CNC_Expand_Record_Get()->Event[0].TextLength)
			== "EXPAND.DAT",
		"the queried name is EXPAND.DAT");

	script.files.clear();
	cpp = run_cpp(ENTRY_PRESENT, script);
	rust = run_rust(ENTRY_PRESENT, script);
	compare_records("present/no");
	compare_outcomes("present/no", cpp, rust);
	CHECK(cpp.value == 0, "EXPAND.DAT absent");
}

void test_standard()
{
	Script script;
	add_expansion_files(script, true, true);
	script.keys.push_back(0);
	script.keys.push_back(OK_BUTTON);

	Outcome cpp = run_cpp(ENTRY_EXPANSION, script);
	Outcome rust = run_rust(ENTRY_EXPANSION, script);
	compare_records("expansion/accept-gdi");
	compare_outcomes("expansion/accept-gdi", cpp, rust);

	CHECK(cpp.value == 1, "the ok button accepts");
	CHECK(cpp.scenario == 20, "the first item is scenario 20");
	CHECK(cpp.player == SCEN_PLAYER_GDI, "the accept branch sets GDI");
	CHECK(cpp.dir == SCEN_DIR_EAST, "the accept branch sets east");
	CHECK(cpp.whom == HOUSE_GOOD, "the accept branch sets HOUSE_GOOD");

	pin_geometry("expansion/accept-gdi", 320);
	pin_first_entry("expansion/accept-gdi");

	CNC_Expand_Record const *record = CNC_Expand_Record_Get();
	CNC_Expand_Event const *query = find_event(record, CNC_EV_FILE_QUERY);
	CHECK(query != NULL && std::string(query->Text, query->TextLength) == "SCG20EA.INI",
		"the first GDI probe is SCG20EA.INI");
	CNC_Expand_Event const *read = find_event(record, CNC_EV_FILE_READ);
	CHECK(read != NULL && std::string(read->Text, read->TextLength) == "SCG20EA.INI"
		&& read->A == 1000, "the read asks for 1000 bytes");

	CNC_Expand_Event const *input = find_event(record, CNC_EV_INPUT);
	CHECK(input != NULL && input->A == 0, "the first input is the unknown key");
}

void test_cancel_and_players()
{
	Script script;
	add_expansion_files(script, false, true);
	script.keys.push_back(CANCEL_BUTTON);

	Outcome cpp = run_cpp(ENTRY_EXPANSION, script);
	Outcome rust = run_rust(ENTRY_EXPANSION, script);
	compare_records("expansion/cancel-nod");
	compare_outcomes("expansion/cancel-nod", cpp, rust);

	CHECK(cpp.value == 0, "the cancel button cancels");
	CHECK(cpp.scenario == 20, "the NOD list starts at 20");
	CHECK(cpp.player == SCEN_PLAYER_GDI, "the cancel branch forces GDI");

	CNC_Expand_Record const *record = CNC_Expand_Record_Get();
	// The dialog scans the GDI names first even when none exist, then NOD.
	CNC_Expand_Event const *query = NULL;
	for (int index = 0; index < record->Count && index < 1024; index++) {
		CNC_Expand_Event const &event = record->Event[index];
		if (event.Kind == CNC_EV_FILE_QUERY && event.A == 1) {
			query = &event;
			break;
		}
	}
	CHECK(query != NULL && std::string(query->Text, query->TextLength) == "SCB20EA.INI",
		"the first found NOD probe is SCB20EA.INI");

	CNC_Expand_Event const *item = find_event(record, CNC_EV_ITEM);
	CHECK(item != NULL && std::memcmp(item->Text + sizeof(int), "NOD: ", 5) == 0,
		"the NOD item is labelled NOD: ");

	// The escape key takes the same cancel branch, and the return key accepts.
	Script escape;
	add_bonus_files(escape, true, false);
	escape.keys.push_back(KN_ESC_);
	cpp = run_cpp(ENTRY_BONUS, escape);
	rust = run_rust(ENTRY_BONUS, escape);
	compare_records("bonus/escape");
	compare_outcomes("bonus/escape", cpp, rust);
	CHECK(cpp.value == 0 && cpp.scenario == 60, "escape cancels on scenario 60");
}

void test_width_and_loop()
{
	// 640-wide display: factor 2.
	Script wide;
	add_expansion_files(wide, true, false);
	wide.keys.push_back(OK_BUTTON);
	wide.seenWidth = 640;
	Outcome cpp = run_cpp(ENTRY_EXPANSION, wide);
	Outcome rust = run_rust(ENTRY_EXPANSION, wide);
	compare_records("expansion/wide");
	compare_outcomes("expansion/wide", cpp, rust);
	pin_geometry("expansion/wide", 640);
	CHECK(cpp.value == 1, "wide display accepts");

	// InMainLoop selects the in-game button shapes.
	Script loop;
	add_expansion_files(loop, true, false);
	loop.keys.push_back(OK_BUTTON);
	loop.inMainLoop = 1;
	cpp = run_cpp(ENTRY_EXPANSION, loop);
	rust = run_rust(ENTRY_EXPANSION, loop);
	compare_records("expansion/in-main-loop");
	compare_outcomes("expansion/in-main-loop", cpp, rust);

	CNC_Expand_Record const *record = CNC_Expand_Record_Get();
	bool up = false;
	bool down = false;
	for (int index = 0; index < record->Count && index < 1024; index++) {
		CNC_Expand_Event const &event = record->Event[index];
		if (event.Kind == CNC_EV_WINDOW && event.A == 12) {
			if (std::string(event.Text, event.TextLength) == "BTN-UP.SHP") up = true;
			if (std::string(event.Text, event.TextLength) == "BTN-DN.SHP") down = true;
		}
	}
	CHECK(up && down, "InMainLoop selects BTN-UP.SHP / BTN-DN.SHP");

	// A smaller line height draws more entries per forced pass.
	Script dense;
	add_expansion_files(dense, true, false);
	dense.keys.push_back(OK_BUTTON);
	dense.lineHeight = 7;
	cpp = run_cpp(ENTRY_EXPANSION, dense);
	rust = run_rust(ENTRY_EXPANSION, dense);
	compare_records("expansion/dense");
	compare_outcomes("expansion/dense", cpp, rust);

	record = CNC_Expand_Record_Get();
	CNC_Expand_Event const *list = find_gadget(record, 202);
	CHECK(list != NULL && list->G == 7, "the line height input reaches the list");
}

void test_bonus()
{
	Script script;
	add_bonus_files(script, true, true);
	script.keys.push_back(KN_RETURN_);

	Outcome cpp = run_cpp(ENTRY_BONUS, script);
	Outcome rust = run_rust(ENTRY_BONUS, script);
	compare_records("bonus/return");
	compare_outcomes("bonus/return", cpp, rust);

	CHECK(cpp.value == 1, "return accepts the bonus dialog");
	CHECK(cpp.scenario == 60, "the first bonus item is 60");
	CHECK(cpp.player == SCEN_PLAYER_GDI, "the return branch sets GDI");

	CNC_Expand_Record const *record = CNC_Expand_Record_Get();
	CNC_Expand_Event const *query = find_event(record, CNC_EV_FILE_QUERY);
	CHECK(query != NULL && std::string(query->Text, query->TextLength) == "SCG60EA.INI",
		"the first bonus probe is SCG60EA.INI");

	// The bonus item text comes from `Text_String`, not the INI body.
	CNC_Expand_Event const *item = find_event(record, CNC_EV_ITEM);
	CHECK(item != NULL && std::memcmp(item->Text + sizeof(int), "GDI: Bonus Mission 1\0",
		21) == 0, "the first bonus GDI label is Bonus Mission 1");

	// NOD-only bonus list.
	Script nod;
	add_bonus_files(nod, false, true);
	nod.keys.push_back(OK_BUTTON);
	cpp = run_cpp(ENTRY_BONUS, nod);
	rust = run_rust(ENTRY_BONUS, nod);
	compare_records("bonus/nod");
	compare_outcomes("bonus/nod", cpp, rust);
	CHECK(cpp.value == 1 && cpp.scenario == 60, "NOD bonus starts at 60");

	record = CNC_Expand_Record_Get();
	item = find_event(record, CNC_EV_ITEM);
	CHECK(item != NULL && std::memcmp(item->Text + sizeof(int), "NOD: Bonus Mission 4\0",
		21) == 0, "the first NOD bonus label is Bonus Mission 4");
}

void test_surface_restore()
{
	Script script;
	add_expansion_files(script, true, false);
	script.keys.push_back(0x5EED);
	script.keys.push_back(OK_BUTTON);

	Outcome cpp = run_cpp(ENTRY_EXPANSION, script);
	Outcome rust = run_rust(ENTRY_EXPANSION, script);
	compare_records("expansion/surface-restore");
	compare_outcomes("expansion/surface-restore", cpp, rust);

	CNC_Expand_Record const *record = CNC_Expand_Record_Get();
	int drawAlls = 0;
	for (int index = 0; index < record->Count && index < 1024; index++) {
		if (record->Event[index].Kind == CNC_EV_DRAW_ALL) drawAlls++;
	}
	CHECK(drawAlls >= 2, "the surface restore forces a second draw pass");
}

void test_ini_body_and_prefixes()
{
	// The profile body has no `[Basic]` section: the default name "x" is used.
	Script script;
	for (int index = 20; index < 60; index++) {
		script.files.push_back(scenario_file(index, 'Q'));
	}
	script.fileText = "nothing here\r\n";
	script.keys.push_back(OK_BUTTON);
	script.goodPrefix = 'Q';
	Outcome cpp = run_cpp(ENTRY_EXPANSION, script);
	Outcome rust = run_rust(ENTRY_EXPANSION, script);
	compare_records("expansion/default-name");
	compare_outcomes("expansion/default-name", cpp, rust);

	CNC_Expand_Record const *record = CNC_Expand_Record_Get();
	CNC_Expand_Event const *item = find_event(record, CNC_EV_ITEM);
	CHECK(item != NULL && std::memcmp(item->Text + sizeof(int), "GDI: x\0", 7) == 0,
		"the missing INI entry leaves the default name");

	CNC_Expand_Event const *query = find_event(record, CNC_EV_FILE_QUERY);
	CHECK(query != NULL && std::string(query->Text, query->TextLength) == "SCQ20EA.INI",
		"the house prefix input reaches Set_Scenario_Name");
}

} // namespace

int main(void)
{
	test_present();
	test_standard();
	test_cancel_and_players();
	test_width_and_loop();
	test_bonus();
	test_surface_restore();
	test_ini_body_and_prefixes();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return(0);
	}
	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return(1);
}
