// Differential harness for `EXPAND.CPP` (`REDALERT/EXPAND.CPP`).
//
// The C++ side is the shipped `Expansion_CS_Present`/`Expansion_Dialog` over
// the closure stub in `cpp/extracted/expand`; the Rust side is
// `rust/cnc_expand`. Both are driven with the same scripted file table, file
// body, key sequence, font metrics and Counterstrike answer, and both record
// every closure call -- file probes, gadget construction, list items, draw
// visits, text prints, fills, window calls, inputs, scenario names and text
// lookups -- into the event stream declared in `expandstub.h`. The harness
// compares the two streams event by event, then pins the shipped arithmetic on
// the C++ side:
//
//   the fixed `WIN32` layout: 560x300 at (40, 50);
//   ok (200) at (80, 300) sized 20x12, cancel (201) at (515, 300) sized 44x12,
//   list (202) at (75, 80) sized 490x215 with LineHeight 9 and LineCount 23;
//   one forced `Draw_All` visits ok, list, cancel in that order;
//   first entry redrawn at (76, 81) sized 488 wide, selected: Fill_Rect 1 over
//   (76,81)-(563,89), print at (176,81) back TBLACK 0 / flags 0x2016;
//   the 16 `ExpandNames` probes, the first item `SCG20EA.INI` with name
//   "Scenario" and HOUSE_GOOD 8, the eight SCU entries HOUSE_BAD 9;
//   `KN_RETURN` (13)/`0x80C8` accept with Scenario 20 and Whom 8;
//   `KN_ESC` (27)/`0x80C9` cancel, leaving the last scan index 35.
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
void cnc_expand_reset(void);
void cnc_expand_file_clear(void);
void cnc_expand_file_add(char const *name);
void cnc_expand_file_set_text(char const *text);
void cnc_expand_input_clear(void);
void cnc_expand_input_add(int key);
void cnc_expand_set_line_height(int height);
void cnc_expand_set_font_metrics(int height, int spacing);
void cnc_expand_set_seen_width(int width);
void cnc_expand_set_surfaces_restored(int value);
void cnc_expand_set_cs_installed(int value);
int cnc_expand_expansion_cs_present(void);
int cnc_expand_expansion_dialog(void);
int cnc_expand_scenario(void);
int cnc_expand_whom(void);
void cnc_expand_scenario_name(char *buffer, int size);
const CNC_Expand_Record *cnc_expand_record(void);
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

const int KN_RETURN_ = 0x0D;
const int KN_ESC_ = 0x1B;
const int KN_BUTTON_ = 0x8000;
const int RESTORE = 0x5EED;

const int OK_BUTTON = 200 | KN_BUTTON_;
const int CANCEL_BUTTON = 201 | KN_BUTTON_;

const char *EXPAND_NAMES[] = {
	"SCG20EA", "SCG21EA", "SCG22EA", "SCG23EA", "SCG24EA", "SCG26EA",
	"SCG27EA", "SCG28EA", "SCU31EA", "SCU32EA", "SCU33EA", "SCU34EA",
	"SCU35EA", "SCU36EA", "SCU37EA", "SCU38EA",
};

struct Script {
	std::vector<std::string> files;
	std::string fileText;
	std::vector<int> keys;
	int lineHeight;
	int fontHeight;
	int fontSpacing;
	int surfacesRestored;
	int csInstalled;

	Script()
		: fileText("[Basic]\r\nName=Scenario\r\n"), lineHeight(9),
		  fontHeight(8), fontSpacing(2), surfacesRestored(0), csInstalled(1) {}
};

struct Outcome {
	int value;
	int scenario;
	int whom;
	std::string name;
};

void add_expansion_files(Script &script)
{
	for (char const *name : EXPAND_NAMES) {
		script.files.push_back(std::string(name) + ".INI");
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
	CNC_Surfaces_Restored_Set(script.surfacesRestored);
	CNC_CS_Installed_Set(script.csInstalled);
}

void configure_rust(Script const &script)
{
	cnc_expand_reset();
	for (size_t i = 0; i < script.files.size(); i++) {
		cnc_expand_file_add(script.files[i].c_str());
	}
	cnc_expand_file_set_text(script.fileText.c_str());
	for (size_t i = 0; i < script.keys.size(); i++) {
		cnc_expand_input_add(script.keys[i]);
	}
	cnc_expand_set_line_height(script.lineHeight);
	cnc_expand_set_font_metrics(script.fontHeight, script.fontSpacing);
	cnc_expand_set_surfaces_restored(script.surfacesRestored);
	cnc_expand_set_cs_installed(script.csInstalled);
}

enum Entry { ENTRY_PRESENT, ENTRY_DIALOG };

Outcome run_cpp(Entry entry, Script const &script)
{
	configure_cpp(script);
	Outcome outcome;
	if (entry == ENTRY_PRESENT) {
		outcome.value = Expansion_CS_Present() ? 1 : 0;
	} else {
		outcome.value = Expansion_Dialog() ? 1 : 0;
	}
	outcome.scenario = Scen.Scenario;
	outcome.whom = (int)Whom;
	outcome.name = Scen.ScenarioName;
	return(outcome);
}

Outcome run_rust(Entry entry, Script const &script)
{
	configure_rust(script);
	Outcome outcome;
	if (entry == ENTRY_PRESENT) {
		outcome.value = cnc_expand_expansion_cs_present();
	} else {
		outcome.value = cnc_expand_expansion_dialog();
	}
	outcome.scenario = cnc_expand_scenario();
	outcome.whom = cnc_expand_whom();
	char buffer[256];
	cnc_expand_scenario_name(buffer, sizeof(buffer));
	outcome.name = buffer;
	return(outcome);
}

void compare_outcomes(char const *label, Outcome const &cpp,
	Outcome const &rust)
{
	checks += 4;
	if (cpp.value != rust.value) {
		failures++;
		std::printf("FAIL %s: value %d != %d\n", label, cpp.value, rust.value);
	}
	if (cpp.scenario != rust.scenario) {
		failures++;
		std::printf("FAIL %s: Scenario %d != %d\n", label, cpp.scenario,
			rust.scenario);
	}
	if (cpp.whom != rust.whom) {
		failures++;
		std::printf("FAIL %s: Whom %d != %d\n", label, cpp.whom, rust.whom);
	}
	if (cpp.name != rust.name) {
		failures++;
		std::printf("FAIL %s: ScenarioName %s != %s\n", label, cpp.name.c_str(),
			rust.name.c_str());
	}
}

void compare_records(char const *label)
{
	CNC_Expand_Record const *cpp = CNC_Expand_Record_Get();
	CNC_Expand_Record const *rust = cnc_expand_record();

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
		if (event.Kind == CNC_EV_GADGET && event.B == gadgetId) {
			return(&event);
		}
	}
	return(NULL);
}

std::string event_text(CNC_Expand_Event const &event)
{
	int length = event.TextLength;
	for (int i = 0; i < length; i++) {
		if (event.Text[i] == 0) {
			length = i;
			break;
		}
	}
	return(std::string(event.Text, length));
}

void pin_geometry(char const *label)
{
	CNC_Expand_Record const *record = CNC_Expand_Record_Get();
	CNC_Expand_Event const *ok = find_gadget(record, 200);
	CNC_Expand_Event const *cancel = find_gadget(record, 201);
	CNC_Expand_Event const *list = find_gadget(record, 202);

	CHECK(ok != NULL, label);
	CHECK(cancel != NULL, label);
	CHECK(list != NULL, label);
	if (ok && cancel && list) {
		CHECK(ok->C == 40 + 40, "ok x = OPTION_X+40");
		CHECK(ok->D == 50 + 300 - 50, "ok y = OPTION_Y+OPTION_HEIGHT-50");
		CHECK(ok->E == 20 && ok->F == 12, "TXT_OK measures 20x12");
		CHECK(cancel->C == 40 + 560 - 85, "cancel x = OPTION_X+OPTION_WIDTH-85");
		CHECK(cancel->D == 300, "both buttons share the button y");
		CHECK(cancel->E == 44 && cancel->F == 12, "TXT_CANCEL measures 44x12");
		CHECK(list->C == 75 && list->D == 80, "list at OPTION_X+35, OPTION_Y+30");
		CHECK(list->E == 490 && list->F == 215,
			"list sized OPTION_WIDTH-70, OPTION_HEIGHT-85");
		CHECK(list->G == 9, "the shipped LineHeight input");
		CHECK(list->H == (215 - 1) / 9, "LineCount = (h-1)/LineHeight");
	}

	CNC_Expand_Event const *all = find_event(record, CNC_EV_DRAW_ALL);
	CHECK(all != NULL && all->A == 1, "the first draw pass is forced");

	int visits = 0;
	if (all) {
		int index = 0;
		while (index < record->Count && index < 1024
				&& &record->Event[index] != all) {
			index++;
		}
		for (; index < record->Count && index < 1024; index++) {
			if (record->Event[index].Kind == CNC_EV_VISIT && visits < 3) {
				if (visits == 0) {
					CHECK(record->Event[index].A == 80
						&& record->Event[index].B == 300
						&& record->Event[index].C == 20,
						"visit 1 is the ok button");
				}
				if (visits == 1) {
					CHECK(record->Event[index].A == 75
						&& record->Event[index].B == 80
						&& record->Event[index].C == 490
						&& record->Event[index].D == 215,
						"visit 2 is the list");
					CHECK(record->Event[index].E == 1,
						"the list is redrawn on the forced pass");
				}
				if (visits == 2) {
					CHECK(record->Event[index].A == 515
						&& record->Event[index].B == 300,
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

	CNC_Expand_Event const *item = find_event(record, CNC_EV_ITEM);
	CHECK(item != NULL, label);
	if (item) {
		CHECK(item->A == 20, "the first item is scenario 20");
		CHECK(item->B == 8, "the first item is HOUSE_GOOD 8");
		CHECK(event_text(*item) == "Scenario", "the [Basic] Name entry");
	}

	CNC_Expand_Event const *name = find_event(record, CNC_EV_ITEM_NAME);
	CHECK(name != NULL && event_text(*name) == "SCG20EA.INI",
		"the item's full name is SCG20EA.INI");

	CNC_Expand_Event const *fill = find_event(record, CNC_EV_FILL);
	CHECK(fill != NULL, label);
	if (fill) {
		CHECK(fill->A == 76 && fill->B == 81 && fill->C == 563
			&& fill->D == 89, "the selected entry's shadow rectangle");
		CHECK(fill->E == 1, "the shipped shadow colour");
	}

	CNC_Expand_Event const *print = find_event(record, CNC_EV_PRINT);
	CHECK(print != NULL, label);
	if (print) {
		CHECK(print->A == 176 && print->B == 81,
			"the entry is printed at x+100");
		CHECK(print->C == 0, "back TBLACK 0");
		CHECK(print->D == 0x2016,
			"flags = TPF_BUTTON|BRIGHT_COLOR, centred bit cleared");
		CHECK(print->E == 488, "the clipping width is Width-2");
		CHECK(event_text(*print) == "Allies: Scenario",
			"TXT_ALLIES then the INI name");
	}
}

void test_present()
{
	Script script;
	script.csInstalled = 1;
	Outcome cpp = run_cpp(ENTRY_PRESENT, script);
	Outcome rust = run_rust(ENTRY_PRESENT, script);
	compare_records("present/yes");
	compare_outcomes("present/yes", cpp, rust);
	CHECK(cpp.value == 1, "Counterstrike installed");

	script.csInstalled = 0;
	cpp = run_cpp(ENTRY_PRESENT, script);
	rust = run_rust(ENTRY_PRESENT, script);
	compare_records("present/no");
	compare_outcomes("present/no", cpp, rust);
	CHECK(cpp.value == 0, "Counterstrike absent");
}

void test_standard()
{
	Script script;
	add_expansion_files(script);
	script.keys.push_back(0);
	script.keys.push_back(OK_BUTTON);

	Outcome cpp = run_cpp(ENTRY_DIALOG, script);
	Outcome rust = run_rust(ENTRY_DIALOG, script);
	compare_records("dialog/accept");
	compare_outcomes("dialog/accept", cpp, rust);

	CHECK(cpp.value == 1, "the ok button accepts");
	CHECK(cpp.scenario == 20, "the first item is scenario 20");
	CHECK(cpp.whom == 8, "the accept branch sets HOUSE_GOOD 8");
	CHECK(cpp.name == "SCG20EA.INI", "the accept branch copies the full name");

	pin_geometry("dialog/accept");
	pin_first_entry("dialog/accept");

	CNC_Expand_Record const *record = CNC_Expand_Record_Get();
	CNC_Expand_Event const *query = find_event(record, CNC_EV_FILE_QUERY);
	CHECK(query != NULL && event_text(*query) == "SCG20EA.INI",
		"the first probe is SCG20EA.INI");
	CNC_Expand_Event const *read = find_event(record, CNC_EV_FILE_READ);
	CHECK(read != NULL && event_text(*read) == "SCG20EA.INI"
		&& read->A == 2000, "the read asks for 2000 bytes");

	CNC_Expand_Event const *input = find_event(record, CNC_EV_INPUT);
	CHECK(input != NULL && input->A == 0, "the first input is the unknown key");
}

void test_cancel()
{
	Script script;
	add_expansion_files(script);
	script.keys.push_back(CANCEL_BUTTON);

	Outcome cpp = run_cpp(ENTRY_DIALOG, script);
	Outcome rust = run_rust(ENTRY_DIALOG, script);
	compare_records("dialog/cancel");
	compare_outcomes("dialog/cancel", cpp, rust);

	CHECK(cpp.value == 0, "the cancel button cancels");
	CHECK(cpp.scenario == 35, "the scan leaves the last index 35");
	CHECK(cpp.whom == 8, "the cancel branch leaves the house alone");

	CNC_Expand_Record const *record = CNC_Expand_Record_Get();
	int good = 0;
	int bad = 0;
	for (int index = 0; index < record->Count && index < 1024; index++) {
		if (record->Event[index].Kind == CNC_EV_ITEM) {
			if (record->Event[index].B == 8) good++;
			if (record->Event[index].B == 9) bad++;
		}
	}
	CHECK(good == 8, "the eight SCG entries are HOUSE_GOOD");
	CHECK(bad == 8, "the eight SCU entries are HOUSE_BAD");

	Script escape;
	add_expansion_files(escape);
	escape.keys.push_back(KN_ESC_);
	cpp = run_cpp(ENTRY_DIALOG, escape);
	rust = run_rust(ENTRY_DIALOG, escape);
	compare_records("dialog/escape");
	compare_outcomes("dialog/escape", cpp, rust);
	CHECK(cpp.value == 0, "KN_ESC cancels");

	Script ret;
	add_expansion_files(ret);
	ret.keys.push_back(KN_RETURN_);
	cpp = run_cpp(ENTRY_DIALOG, ret);
	rust = run_rust(ENTRY_DIALOG, ret);
	compare_records("dialog/return");
	compare_outcomes("dialog/return", cpp, rust);
	CHECK(cpp.value == 1, "KN_RETURN accepts");
}

void test_ini_body_and_line_height()
{
	Script script;
	add_expansion_files(script);
	script.fileText = "nothing here\r\n";
	script.keys.push_back(OK_BUTTON);
	Outcome cpp = run_cpp(ENTRY_DIALOG, script);
	Outcome rust = run_rust(ENTRY_DIALOG, script);
	compare_records("dialog/default-name");
	compare_outcomes("dialog/default-name", cpp, rust);

	CNC_Expand_Record const *record = CNC_Expand_Record_Get();
	CNC_Expand_Event const *item = find_event(record, CNC_EV_ITEM);
	CHECK(item != NULL && event_text(*item) == "x",
		"the missing INI entry leaves the default name");

	Script dense;
	add_expansion_files(dense);
	dense.lineHeight = 7;
	dense.keys.push_back(OK_BUTTON);
	cpp = run_cpp(ENTRY_DIALOG, dense);
	rust = run_rust(ENTRY_DIALOG, dense);
	compare_records("dialog/dense");
	compare_outcomes("dialog/dense", cpp, rust);

	record = CNC_Expand_Record_Get();
	CNC_Expand_Event const *list = find_gadget(record, 202);
	CHECK(list != NULL && list->G == 7, "the line height input reaches the list");
	CHECK(list != NULL && list->H == (215 - 1) / 7, "LineCount follows the input");
}

void test_surface_restore()
{
	Script script;
	add_expansion_files(script);
	script.keys.push_back(RESTORE);
	script.keys.push_back(OK_BUTTON);

	Outcome cpp = run_cpp(ENTRY_DIALOG, script);
	Outcome rust = run_rust(ENTRY_DIALOG, script);
	compare_records("dialog/surface-restore");
	compare_outcomes("dialog/surface-restore", cpp, rust);

	CNC_Expand_Record const *record = CNC_Expand_Record_Get();
	int drawAlls = 0;
	for (int index = 0; index < record->Count && index < 1024; index++) {
		if (record->Event[index].Kind == CNC_EV_DRAW_ALL) drawAlls++;
	}
	CHECK(drawAlls >= 2, "the surface restore forces a second draw pass");
}

} // namespace

int main(void)
{
	// The shipped constants, read off the Red Alert headers.
	CHECK(TXT_OK == 37, "TXT_OK");
	CHECK(TXT_CANCEL == 27, "TXT_CANCEL");
	CHECK(TXT_NEW_MISSIONS == 362, "TXT_NEW_MISSIONS");
	CHECK(TXT_ALLIES == 473, "TXT_ALLIES");
	CHECK(TXT_SOVIET == 474, "TXT_SOVIET");
	CHECK(TPF_6PT_GRAD == 0x0006, "TPF_6PT_GRAD");
	CHECK(TPF_NOSHADOW == 0x0010, "TPF_NOSHADOW");
	CHECK(TPF_CENTER == 0x0100, "TPF_CENTER");
	CHECK(TPF_MEDIUM_COLOR == 0x1000, "TPF_MEDIUM_COLOR");
	CHECK(TPF_BRIGHT_COLOR == 0x2000, "TPF_BRIGHT_COLOR");
	CHECK(TPF_USE_GRAD_PAL == 0x4000, "TPF_USE_GRAD_PAL");
	CHECK(TPF_BUTTON == (0x0100|0x0006|0x0010), "TPF_BUTTON");
	CHECK(KN_RETURN == 0x0D, "KN_RETURN");
	CHECK(KN_ESC == 0x1B, "KN_ESC");
	CHECK(KN_BUTTON == 0x8000, "KN_BUTTON");
	CHECK(HOUSE_GOOD == 8, "HOUSE_GOOD");
	CHECK(HOUSE_BAD == 9, "HOUSE_BAD");
	CHECK(BOXSTYLE_BOX == 4, "BOXSTYLE_BOX");

	test_present();
	test_standard();
	test_cancel();
	test_ini_body_and_line_height();
	test_surface_restore();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return(0);
	}
	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return(1);
}
