// Differential test: REDALERT/DLLInterfaceEditor.cpp (extracted, umbrella
// headers routed at the stub closure) vs the cnc_dllinterfaceeditor Rust
// translation.
//
// Both sides run the identical stub closure (dllinterfaceeditorstub.cpp,
// translated with the unit): scripted Map/Scen/Cell/Template/CCFile/CCINI/
// MFCD state, the malloc-backed SAFEARRAY surface and the DLL_Startup
// recorder. Each case resets both sides to the same scripted state, runs
// the shipped body, and compares return codes, out-parameters, recorder
// counters/logs and SAFEARRAY contents.
//
// Build/run via the proposed cpp/harness/run.sh entry (see
// .omo/evidence/lane-h2-dllinterface.md); standalone:
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 \
//     -Icpp/extracted/dllinterfaceeditor cpp/harness/dllinterfaceeditor_diff.cpp \
//     cpp/extracted/dllinterfaceeditor/dllinterfaceeditor.cpp \
//     cpp/extracted/dllinterfaceeditor/dllinterfaceeditorstub.cpp \
//     rust/target/release/libcnc_dllinterfaceeditor.a -lpthread -ldl -lm \
//     -o $BIN_DIR/cnc_dllinterfaceeditor_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <string>
#include <vector>

#include "dllinterfaceeditor.h"

// Shipped definitions under test (declared in the .cpp itself).
extern "C" {
int CNC_Editor_Startup();
int CNC_Editor_Cleanup();
int CNC_Editor_Load_Map(char *cncdata_directory, char *house_name, int scenario_index, char *east_west, char *variant);
int CNC_Editor_Load_Map_By_Scenario_Name(char *cncdata_directory, char *scenario_name);
int CNC_Editor_Clear_Map();
int CNC_Editor_Get_Map_Stats(int &map_width, int &map_height, int &theater);
int CNC_Editor_Get_Cell_Data_By_Index(int cell_index, char *cell_name, unsigned long cell_name_size, int &template_type, int &template_icon_index);
int CNC_Editor_Get_Cell_Data(int x, int y, char *cell_name, unsigned long cell_name_size, int &template_type, int &template_icon_index);
int CNC_Editor_Get_Cell_Texture_Buffer(int x, int y, int &out_width, int &out_height, SAFEARRAY *&out_texture_array);
int CNC_Editor_Get_Scenario_Names(char *cncdata_directory);
int CNC_Editor_Get_Template_Data(int template_type_index, SAFEARRAY *&template_points);
}
void CNC_Editor_Load_Mix_Files();
void CNC_Editor_Setup_Content_Directory(char *cncdata_directory, int CD, char (&content_directory)[_MAX_PATH]);
int LoadScenario();
extern bool EditorMapInitialized;
extern char RedAlertINI[_MAX_PATH];

// Rust C ABI (cnc_dllinterfaceeditor_* in rust/cnc_dllinterfaceeditor/src/lib.rs).
extern "C" {
int cnc_dllinterfaceeditor_startup();
int cnc_dllinterfaceeditor_cleanup();
void cnc_dllinterfaceeditor_load_mix_files();
void cnc_dllinterfaceeditor_setup_content_directory(char *cncdata_directory, int CD, char *out);
int cnc_dllinterfaceeditor_load_map(char *d, char *h, int i, char *ew, char *v);
int cnc_dllinterfaceeditor_load_map_by_scenario_name(char *d, char *n);
int cnc_dllinterfaceeditor_load_scenario();
int cnc_dllinterfaceeditor_clear_map();
int cnc_dllinterfaceeditor_get_map_stats(int *w, int *h, int *t);
int cnc_dllinterfaceeditor_get_cell_data_by_index(int cell_index, char *cell_name, unsigned long cell_name_size, int *template_type, int *template_icon_index);
int cnc_dllinterfaceeditor_get_cell_data(int x, int y, char *cell_name, unsigned long cell_name_size, int *template_type, int *template_icon_index);
int cnc_dllinterfaceeditor_get_cell_texture_buffer(int x, int y, int *out_width, int *out_height, void **out_texture_array);
int cnc_dllinterfaceeditor_get_template_data(int template_type_index, void **template_points);
int cnc_dllinterfaceeditor_get_scenario_names(char *cncdata_directory);
short cnc_dllinterfaceeditor_xy_cell(int x, int y);
int cnc_dllinterfaceeditor_cell_x(short cell);
int cnc_dllinterfaceeditor_cell_y(short cell);
void cnc_dllinterfaceeditor_stub_reset();
void cnc_dllinterfaceeditor_stub_set_ccfile_available(int v);
void cnc_dllinterfaceeditor_stub_set_ini_load_result(int v);
void cnc_dllinterfaceeditor_stub_set_ini_get_int(int v);
void cnc_dllinterfaceeditor_stub_set_scen_name_script(const char *s);
void cnc_dllinterfaceeditor_stub_set_dll_startup_result(int v);
void cnc_dllinterfaceeditor_stub_set_safe_array_fail_access(int v);
void cnc_dllinterfaceeditor_stub_set_map_fields(int x, int y, int w, int h);
void cnc_dllinterfaceeditor_stub_set_scen_theater(int v);
void cnc_dllinterfaceeditor_stub_set_scen_scenario(int v);
void cnc_dllinterfaceeditor_stub_set_scen_name(const char *s);
void cnc_dllinterfaceeditor_stub_set_editor_map_initialized(int v);
void cnc_dllinterfaceeditor_stub_set_cell(int cell, int has_info, const char *name, int icon, int ttype, const void *image_data);
void cnc_dllinterfaceeditor_stub_set_template(const void *image_data, const short *occupy);
void cnc_dllinterfaceeditor_stub_set_palette_rgb(int index, unsigned char r, unsigned char g, unsigned char b);
void cnc_dllinterfaceeditor_stub_set_whom(int v);
void cnc_dllinterfaceeditor_stub_set_build_level(int v);
void cnc_dllinterfaceeditor_stub_set_new_ini_format(int v);
void cnc_dllinterfaceeditor_stub_set_running_from_editor(int v);
void cnc_dllinterfaceeditor_stub_set_window_list(unsigned long window, unsigned long index, int v);
int cnc_dllinterfaceeditor_stub_get_editor_map_initialized();
int cnc_dllinterfaceeditor_stub_get_whom();
int cnc_dllinterfaceeditor_stub_get_build_level();
int cnc_dllinterfaceeditor_stub_get_new_ini_format();
int cnc_dllinterfaceeditor_stub_get_running_from_editor();
int cnc_dllinterfaceeditor_stub_get_scen_scenario();
int cnc_dllinterfaceeditor_stub_get_scen_theater();
void cnc_dllinterfaceeditor_stub_get_scen_name(char *dst, unsigned long cap);
void cnc_dllinterfaceeditor_stub_get_redalert_ini(char *dst, unsigned long cap);
int cnc_dllinterfaceeditor_stub_get_window_list(unsigned long window, unsigned long index);
int cnc_dllinterfaceeditor_stub_get_ccfile_ctor_count();
void cnc_dllinterfaceeditor_stub_get_ccfile_last_name(char *dst, unsigned long cap);
int cnc_dllinterfaceeditor_stub_get_ccfile_is_available_count();
int cnc_dllinterfaceeditor_stub_get_clear_search_drives_count();
int cnc_dllinterfaceeditor_stub_get_reset_raw_path_count();
int cnc_dllinterfaceeditor_stub_get_set_search_drives_count();
void cnc_dllinterfaceeditor_stub_get_set_search_drives_last(char *dst, unsigned long cap);
int cnc_dllinterfaceeditor_stub_get_ini_load_count();
void cnc_dllinterfaceeditor_stub_get_ini_load_last_file(char *dst, unsigned long cap);
int cnc_dllinterfaceeditor_stub_get_ini_get_int_count();
void cnc_dllinterfaceeditor_stub_get_ini_get_int_last_section(char *dst, unsigned long cap);
void cnc_dllinterfaceeditor_stub_get_ini_get_int_last_key(char *dst, unsigned long cap);
int cnc_dllinterfaceeditor_stub_get_ini_get_int_last_def();
int cnc_dllinterfaceeditor_stub_get_mfcd_ctor_count();
int cnc_dllinterfaceeditor_stub_get_mfcd_cache_count();
int cnc_dllinterfaceeditor_stub_get_mfcd_free_count();
void cnc_dllinterfaceeditor_stub_get_mfcd_last_ctor(char *dst, unsigned long cap);
void cnc_dllinterfaceeditor_stub_get_mfcd_free_log(char *dst, unsigned long cap);
int cnc_dllinterfaceeditor_stub_get_template_ref_count();
int cnc_dllinterfaceeditor_stub_get_template_last_index();
int cnc_dllinterfaceeditor_stub_get_map_one_time_count();
int cnc_dllinterfaceeditor_stub_get_map_init_clear_count();
int cnc_dllinterfaceeditor_stub_get_map_read_ini_count();
int cnc_dllinterfaceeditor_stub_get_scen_set_name_count();
int cnc_dllinterfaceeditor_stub_get_scen_set_name_last_scenario();
int cnc_dllinterfaceeditor_stub_get_scen_set_name_last_player();
int cnc_dllinterfaceeditor_stub_get_scen_set_name_last_dir();
int cnc_dllinterfaceeditor_stub_get_scen_set_name_last_var();
int cnc_dllinterfaceeditor_stub_get_draw_stamp_count();
int cnc_dllinterfaceeditor_stub_get_draw_stamp_last_icon();
int cnc_dllinterfaceeditor_stub_get_dll_startup_count();
void cnc_dllinterfaceeditor_stub_get_dll_startup_last(char *dst, unsigned long cap);
int cnc_dllinterfaceeditor_stub_get_safe_array_create_count();
int cnc_dllinterfaceeditor_stub_get_safe_array_last_vt();
unsigned long cnc_dllinterfaceeditor_stub_get_safe_array_last_elements();
int cnc_dllinterfaceeditor_stub_get_safe_array_access_count();
int cnc_dllinterfaceeditor_stub_get_safe_array_unaccess_count();
unsigned long cnc_dllinterfaceeditor_safearray_elements(const void *arr);
int cnc_dllinterfaceeditor_safearray_vt(const void *arr);
int cnc_dllinterfaceeditor_safearray_byte(const void *arr, unsigned long index);
int cnc_dllinterfaceeditor_safearray_int(const void *arr, unsigned long index);
}

namespace {

int failures = 0;
long checks = 0;
long idx = 0;

void check(bool ok, char const *what) {
	checks++;
	if (!ok) {
		std::printf("FAIL %s (case %ld)\n", what, idx);
		failures++;
	}
}

void reset_cpp_cells() {
	CellClass *cells = Map.Ensure_Cells();
	for (int i = 0; i < 16384; i++) {
		cells[i].TType = TEMPLATE_NONE;
		cells[i].Stub_HasTemplateInfo = false;
		cells[i].Stub_TemplateName[0] = 0;
		cells[i].Stub_TemplateIcon = 0;
		cells[i].Stub_ImageData = 0;
	}
}

void reset_cpp() {
	Stub_ResetRecorders();
	Stub_CCFileAvailable = 0;
	Stub_INILoadResult = 1;
	Stub_INIGetIntValue = -999;
	Stub_DLLStartupResult = 0;
	Stub_SafeArrayFailAccess = 0;
	EditorMapInitialized = false;
	Map.MapCellX = Map.MapCellY = Map.MapCellWidth = Map.MapCellHeight = 0;
	Scen.Scenario = 0;
	Scen.Theater = 0;
	Scen.ScenarioName[0] = 0;
	Stub_ScenNameScript[0] = 0;
	Whom = HOUSE_NONE;
	BuildLevel = 0;
	NewINIFormat = 0;
	RunningFromEditor = false;
	std::memset(WindowList, 0, sizeof(WindowList));
	std::memset(RedAlertINI, 0, sizeof(RedAlertINI));
	std::memset(GamePalette.Colors, 0, sizeof(GamePalette.Colors));
	reset_cpp_cells();
}

void reset_rust() {
	cnc_dllinterfaceeditor_stub_reset();
	cnc_dllinterfaceeditor_stub_set_ccfile_available(0);
	cnc_dllinterfaceeditor_stub_set_ini_load_result(1);
	cnc_dllinterfaceeditor_stub_set_ini_get_int(-999);
	cnc_dllinterfaceeditor_stub_set_dll_startup_result(0);
	cnc_dllinterfaceeditor_stub_set_safe_array_fail_access(0);
	cnc_dllinterfaceeditor_stub_set_editor_map_initialized(0);
	cnc_dllinterfaceeditor_stub_set_map_fields(0, 0, 0, 0);
	cnc_dllinterfaceeditor_stub_set_scen_theater(0);
	cnc_dllinterfaceeditor_stub_set_scen_scenario(0);
	cnc_dllinterfaceeditor_stub_set_scen_name("");
	cnc_dllinterfaceeditor_stub_set_scen_name_script("");
	cnc_dllinterfaceeditor_stub_set_whom(-1);
	cnc_dllinterfaceeditor_stub_set_build_level(0);
	cnc_dllinterfaceeditor_stub_set_new_ini_format(0);
	cnc_dllinterfaceeditor_stub_set_running_from_editor(0);
	for (int w = 0; w < 16; w++) {
		for (int i = 0; i < 8; i++) {
			cnc_dllinterfaceeditor_stub_set_window_list(w, i, 0);
		}
	}
	// Zero the Rust palette and clear the cells this harness scripts.
	for (int i = 0; i < 256; i++) {
		cnc_dllinterfaceeditor_stub_set_palette_rgb(i, 0, 0, 0);
	}
}

void set_cell_cpp(int cell, bool has, const char *name, int icon, int ttype) {
	CellClass &c = Map[(CELL)cell];
	c.Stub_HasTemplateInfo = has;
	std::strncpy(c.Stub_TemplateName, name, sizeof(c.Stub_TemplateName) - 1);
	c.Stub_TemplateName[sizeof(c.Stub_TemplateName) - 1] = 0;
	c.Stub_TemplateIcon = icon;
	c.TType = ttype;
	c.Stub_ImageData = 0;
}

void set_cell_rust(int cell, int has, const char *name, int icon, int ttype) {
	cnc_dllinterfaceeditor_stub_set_cell(cell, has, name, icon, ttype, 0);
}

void clear_cell_both(int cell) {
	set_cell_cpp(cell, false, "", 0, TEMPLATE_NONE);
	set_cell_rust(cell, 0, "", 0, TEMPLATE_NONE);
}

std::string rust_str(void (*get)(char *, unsigned long)) {
	char buf[4096];
	get(buf, sizeof(buf));
	return std::string(buf);
}

std::string read_file(const char *path) {
	FILE *f = std::fopen(path, "rb");
	if (!f) {
		return "<missing>";
	}
	std::string out;
	char buf[8192];
	size_t n;
	while ((n = std::fread(buf, 1, sizeof(buf), f)) > 0) {
		out.append(buf, n);
	}
	std::fclose(f);
	return out;
}

} // namespace

int main() {
	std::printf("dllinterfaceeditor differential test (extracted C++ vs translated Rust)\n");

	// Startup / Cleanup.
	{
		idx++;
		reset_cpp();
		int rcpp = CNC_Editor_Startup();
		bool run_cpp = RunningFromEditor;
		reset_rust();
		int rrust = cnc_dllinterfaceeditor_startup();
		check(rcpp == rrust, "Startup ret");
		check(run_cpp == (cnc_dllinterfaceeditor_stub_get_running_from_editor() != 0), "Startup RunningFromEditor");
		check(CNC_Editor_Cleanup() == cnc_dllinterfaceeditor_cleanup(), "Cleanup ret");
	}

	// Setup_Content_Directory over CD values.
	for (int cd : {0, 1, 2, 3, 4, 99, -1}) {
		idx++;
		char dir[] = "C:\\CNC";
		char out_cpp[_MAX_PATH];
		reset_cpp();
		CNC_Editor_Setup_Content_Directory(dir, cd, out_cpp);
		std::string ini_cpp = RedAlertINI;
		int clr_cpp = Stub_ClearSearchDrivesCount;
		int set_cpp = Stub_SetSearchDrivesCount;
		std::string last_cpp = Stub_SetSearchDrivesLast;
		reset_rust();
		char out_rust[_MAX_PATH];
		cnc_dllinterfaceeditor_setup_content_directory(dir, cd, out_rust);
		check(std::strcmp(out_cpp, out_rust) == 0, "Setup content_directory");
		check(ini_cpp == rust_str(cnc_dllinterfaceeditor_stub_get_redalert_ini), "Setup RedAlertINI");
		check(clr_cpp == cnc_dllinterfaceeditor_stub_get_clear_search_drives_count(), "Setup Clear_Search_Drives");
		check(set_cpp == cnc_dllinterfaceeditor_stub_get_set_search_drives_count(), "Setup Set_Search_Drives count");
		check(last_cpp == rust_str(cnc_dllinterfaceeditor_stub_get_set_search_drives_last), "Setup Set_Search_Drives last");
	}

	// Load_Mix_Files.
	{
		idx++;
		reset_cpp();
		CNC_Editor_Load_Mix_Files();
		std::string log_cpp = Stub_MFCDFreeLog;
		int ctor_cpp = Stub_MFCDCtorCount, cache_cpp = Stub_MFCDCacheCount, free_cpp = Stub_MFCDFreeCount;
		std::string last_cpp = Stub_MFCDLastCtor;
		reset_rust();
		cnc_dllinterfaceeditor_load_mix_files();
		check(log_cpp == rust_str(cnc_dllinterfaceeditor_stub_get_mfcd_free_log), "Load_Mix_Files free log");
		check(ctor_cpp == cnc_dllinterfaceeditor_stub_get_mfcd_ctor_count(), "Load_Mix_Files ctor count");
		check(cache_cpp == cnc_dllinterfaceeditor_stub_get_mfcd_cache_count(), "Load_Mix_Files cache count");
		check(free_cpp == cnc_dllinterfaceeditor_stub_get_mfcd_free_count(), "Load_Mix_Files free count");
		check(last_cpp == rust_str(cnc_dllinterfaceeditor_stub_get_mfcd_last_ctor), "Load_Mix_Files last ctor");
	}

	// Get_Map_Stats + Clear_Map sequences.
	for (int init : {0, 1}) {
		idx++;
		reset_cpp();
		Map.MapCellWidth = 30;
		Map.MapCellHeight = 40;
		Scen.Theater = 2;
		EditorMapInitialized = init != 0;
		int w1 = -9, h1 = -9, t1 = -9;
		int r1 = CNC_Editor_Get_Map_Stats(w1, h1, t1);
		int c1 = CNC_Editor_Clear_Map();
		int c2 = CNC_Editor_Clear_Map();
		bool init_after = EditorMapInitialized;
		int clears = Stub_MapInitClearCount;
		reset_rust();
		cnc_dllinterfaceeditor_stub_set_map_fields(0, 0, 30, 40);
		cnc_dllinterfaceeditor_stub_set_scen_theater(2);
		cnc_dllinterfaceeditor_stub_set_editor_map_initialized(init);
		int w2 = -9, h2 = -9, t2 = -9;
		int r2 = cnc_dllinterfaceeditor_get_map_stats(&w2, &h2, &t2);
		int cc1 = cnc_dllinterfaceeditor_clear_map();
		int cc2 = cnc_dllinterfaceeditor_clear_map();
		check(r1 == r2 && w1 == w2 && h1 == h2 && t1 == t2, "Get_Map_Stats");
		check(c1 == cc1 && c2 == cc2, "Clear_Map rets");
		check(init_after == (cnc_dllinterfaceeditor_stub_get_editor_map_initialized() != 0), "Clear_Map initialized");
		check(clears == cnc_dllinterfaceeditor_stub_get_map_init_clear_count(), "Clear_Map Init_Clear count");
	}

	// Get_Cell_Data_By_Index: hit/miss/truncation sizes.
	for (unsigned long sz : {64UL, 5UL, 1UL, 0UL, 12UL}) {
		for (int has : {0, 1}) {
			idx++;
			reset_cpp();
			set_cell_cpp(643, has != 0, "CLEAR1", 7, 42);
			char name_cpp[64];
			std::memset(name_cpp, 'x', sizeof(name_cpp));
			int tt1 = -7, ic1 = -7;
			int r1 = CNC_Editor_Get_Cell_Data_By_Index(643, name_cpp, sz, tt1, ic1);
			reset_rust();
			set_cell_rust(643, has, "CLEAR1", 7, 42);
			char name_rust[64];
			std::memset(name_rust, 'x', sizeof(name_rust));
			int tt2 = -7, ic2 = -7;
			int r2 = cnc_dllinterfaceeditor_get_cell_data_by_index(643, name_rust, sz, &tt2, &ic2);
			check(r1 == r2, "Get_Cell_Data_By_Index ret");
			check(std::memcmp(name_cpp, name_rust, sizeof(name_cpp)) == 0, "Get_Cell_Data_By_Index name buffer");
			check(tt1 == tt2 && ic1 == ic2, "Get_Cell_Data_By_Index outs");
		}
	}
	clear_cell_both(643);

	// Get_Cell_Data: origin/size adjustments.
	{
		struct Case { int mx, my, mw, mh, x, y; };
		std::vector<Case> cases = {
			{0, 0, 10, 10, 3, 5}, {5, 6, 127, 128, 1, 1}, {0, 0, 128, 128, 0, 0},
			{3, 0, 0, 0, 2, 2}, {0, 9, 200, 200, 4, 4}, {1, 1, 1, 1, 0, 0},
		};
		for (auto &c : cases) {
			for (int init : {0, 1}) {
				idx++;
				int cellx = c.mx, celly = c.my, cellw = c.mw, cellh = c.mh;
				if (cellx > 0) { cellx--; cellw++; }
				if (cellw < MAP_MAX_CELL_WIDTH) { cellw++; }
				if (celly > 0) { celly--; cellh++; }
				if (cellh < MAP_MAX_CELL_HEIGHT) { cellh++; }
				CELL cell = XY_Cell(cellx + c.x, celly + c.y);
				reset_cpp();
				Map.MapCellX = c.mx; Map.MapCellY = c.my;
				Map.MapCellWidth = c.mw; Map.MapCellHeight = c.mh;
				EditorMapInitialized = init != 0;
				set_cell_cpp(cell, true, "WALL01", 3, 9);
				char name_cpp[64];
				int tt1 = -7, ic1 = -7;
				int r1 = CNC_Editor_Get_Cell_Data(c.x, c.y, name_cpp, sizeof(name_cpp), tt1, ic1);
				reset_rust();
				cnc_dllinterfaceeditor_stub_set_map_fields(c.mx, c.my, c.mw, c.mh);
				cnc_dllinterfaceeditor_stub_set_editor_map_initialized(init);
				set_cell_rust(cell, 1, "WALL01", 3, 9);
				char name_rust[64];
				int tt2 = -7, ic2 = -7;
				int r2 = cnc_dllinterfaceeditor_get_cell_data(c.x, c.y, name_rust, sizeof(name_rust), &tt2, &ic2);
				check(r1 == r2, "Get_Cell_Data ret");
				if (init) {
					check(std::memcmp(name_cpp, name_rust, sizeof(name_cpp)) == 0, "Get_Cell_Data name");
					check(tt1 == tt2 && ic1 == ic2, "Get_Cell_Data outs");
				}
				clear_cell_both(cell);
			}
		}
	}

	// Get_Cell_Texture_Buffer: full byte compare, miss, access failure.
	for (int mode : {0, 1, 2}) {
		idx++;
		reset_cpp();
		Map.MapCellX = Map.MapCellY = 0;
		Map.MapCellWidth = Map.MapCellHeight = 10;
		EditorMapInitialized = true;
		set_cell_cpp(0, mode != 1, "CLEAR1", 5, 42);
		for (int i = 0; i < 256; i++) {
			GamePalette.Colors[i].Red = (unsigned char)((i * 37 + 11) & 63);
			GamePalette.Colors[i].Green = (unsigned char)((i * 91 + 7) & 63);
			GamePalette.Colors[i].Blue = (unsigned char)((i * 53 + 29) & 63);
		}
		if (mode == 2) {
			Stub_SafeArrayFailAccess = 1;
		}
		int w1 = -1, h1 = -1;
		SAFEARRAY *arr1 = 0;
		int r1 = CNC_Editor_Get_Cell_Texture_Buffer(0, 0, w1, h1, arr1);
		int creates1 = Stub_SafeArrayCreateCount;
		int stamp1 = Stub_DrawStampCount;
		int wl1[4] = {WindowList[WINDOW_CUSTOM][WINDOWX], WindowList[WINDOW_CUSTOM][WINDOWY],
		              WindowList[WINDOW_CUSTOM][WINDOWWIDTH], WindowList[WINDOW_CUSTOM][WINDOWHEIGHT]};
		std::vector<unsigned char> bytes1;
		if (arr1 && arr1->data) {
			unsigned char *d = (unsigned char *)arr1->data;
			bytes1.assign(d, d + arr1->cElements);
		}
		reset_rust();
		cnc_dllinterfaceeditor_stub_set_map_fields(0, 0, 10, 10);
		cnc_dllinterfaceeditor_stub_set_editor_map_initialized(1);
		set_cell_rust(0, mode != 1, "CLEAR1", 5, 42);
		for (int i = 0; i < 256; i++) {
			cnc_dllinterfaceeditor_stub_set_palette_rgb(i,
				(unsigned char)((i * 37 + 11) & 63),
				(unsigned char)((i * 91 + 7) & 63),
				(unsigned char)((i * 53 + 29) & 63));
		}
		if (mode == 2) {
			cnc_dllinterfaceeditor_stub_set_safe_array_fail_access(1);
		}
		int w2 = -1, h2 = -1;
		void *arr2 = 0;
		int r2 = cnc_dllinterfaceeditor_get_cell_texture_buffer(0, 0, &w2, &h2, &arr2);
		check(r1 == r2, "Get_Cell_Texture_Buffer ret");
		check(w1 == w2 && h1 == h2, "Get_Cell_Texture_Buffer dims");
		check(creates1 == cnc_dllinterfaceeditor_stub_get_safe_array_create_count(), "Get_Cell_Texture_Buffer creates");
		check(stamp1 == cnc_dllinterfaceeditor_stub_get_draw_stamp_count(), "Get_Cell_Texture_Buffer stamps");
		check(arr1 == 0 || arr2 != 0, "Get_Cell_Texture_Buffer array presence");
		if (arr1 && arr2) {
			check((unsigned long)arr1->cElements == cnc_dllinterfaceeditor_safearray_elements(arr2), "Get_Cell_Texture_Buffer elements");
			check(arr1->vt == (unsigned short)cnc_dllinterfaceeditor_safearray_vt(arr2), "Get_Cell_Texture_Buffer vt");
			bool same = bytes1.size() == arr1->cElements;
			for (size_t i = 0; same && i < bytes1.size(); i++) {
				same = bytes1[i] == (unsigned char)cnc_dllinterfaceeditor_safearray_byte(arr2, i);
			}
			check(same, "Get_Cell_Texture_Buffer bytes");
		}
		for (int i = 0; i < 4; i++) {
			check(wl1[i] == cnc_dllinterfaceeditor_stub_get_window_list(WINDOW_CUSTOM, i), "Get_Cell_Texture_Buffer WindowList");
		}
	}
	clear_cell_both(0);

	// Get_Template_Data: bounds, image-null, occupy lists, access failure.
	{
		static short occ_empty[] = {REFRESH_EOL};
		static short occ_one[] = {0, REFRESH_EOL};
		static short occ_mix[] = {0, 1, 128, -1, 32767 - 1, REFRESH_EOL};
		struct Case { int index; int image; short *occ; int fail; };
		std::vector<Case> cases = {
			{401, 1, occ_mix, 0}, {65535, 1, occ_mix, 0}, {70000, 1, occ_mix, 0},
			{0, 0, occ_mix, 0}, {5, 0, occ_mix, 0},
			{5, 1, occ_empty, 0}, {5, 1, occ_one, 0}, {5, 1, occ_mix, 0},
			{-1, 1, occ_mix, 0}, {400, 1, occ_mix, 0},
			{5, 1, occ_mix, 1},
		};
		for (auto &c : cases) {
			idx++;
			reset_cpp();
			Stub_TemplateInstance.Stub_ImageData = c.image ? (void *)0x1234 : 0;
			Stub_TemplateInstance.Stub_OccupyList = c.occ;
			Stub_SafeArrayFailAccess = c.fail;
			SAFEARRAY *arr1 = 0;
			int r1 = CNC_Editor_Get_Template_Data(c.index, arr1);
			int refs1 = Stub_TemplateRefCount, last1 = Stub_TemplateLastIndex;
			int creates1 = Stub_SafeArrayCreateCount;
			int acc1 = Stub_SafeArrayAccessCount, unacc1 = Stub_SafeArrayUnaccessCount;
			std::vector<int> ints1;
			if (arr1 && arr1->data) {
				int *d = (int *)arr1->data;
				for (unsigned long i = 0; i < arr1->cElements; i++) {
					ints1.push_back(d[i]);
				}
			}
			reset_rust();
			cnc_dllinterfaceeditor_stub_set_template(c.image ? (const void *)0x1234 : 0, c.occ);
			cnc_dllinterfaceeditor_stub_set_safe_array_fail_access(c.fail);
			void *arr2 = 0;
			int r2 = cnc_dllinterfaceeditor_get_template_data(c.index, &arr2);
			check(r1 == r2, "Get_Template_Data ret");
			check(refs1 == cnc_dllinterfaceeditor_stub_get_template_ref_count(), "Get_Template_Data refs");
			check(last1 == cnc_dllinterfaceeditor_stub_get_template_last_index(), "Get_Template_Data last index");
			check(creates1 == cnc_dllinterfaceeditor_stub_get_safe_array_create_count(), "Get_Template_Data creates");
			check(acc1 == cnc_dllinterfaceeditor_stub_get_safe_array_access_count(), "Get_Template_Data access");
			check(unacc1 == cnc_dllinterfaceeditor_stub_get_safe_array_unaccess_count(), "Get_Template_Data unaccess");
			if (arr1 && arr2) {
				check((unsigned long)arr1->cElements == cnc_dllinterfaceeditor_safearray_elements(arr2), "Get_Template_Data elements");
				check(arr1->vt == (unsigned short)cnc_dllinterfaceeditor_safearray_vt(arr2), "Get_Template_Data vt");
				bool same = ints1.size() == arr1->cElements;
				for (size_t i = 0; same && i < ints1.size(); i++) {
					same = ints1[i] == cnc_dllinterfaceeditor_safearray_int(arr2, i);
				}
				check(same, "Get_Template_Data ints");
			}
		}
	}

	// LoadScenario battery.
	{
		struct Case { int avail; int result; const char *name; int scenario; int getint; };
		std::vector<Case> cases;
		for (int avail : {0, 1}) {
			cases.push_back({avail, 1, "scg15ea.ini", 10, -999});
		}
		for (int result : {0, 1, 2, 3}) {
			cases.push_back({1, result, "scg15ea.ini", 10, -999});
			cases.push_back({1, result, "scM10ea.ini", 10, -999});
			cases.push_back({1, result, "scM10ea.ini", 25, -999});
			cases.push_back({1, result, "scM01ea.ini", 24, 7});
		}
		for (auto &c : cases) {
			idx++;
			reset_cpp();
			Stub_CCFileAvailable = c.avail;
			Stub_INILoadResult = c.result;
			Stub_INIGetIntValue = c.getint;
			std::strcpy(Scen.ScenarioName, c.name);
			Scen.Scenario = c.scenario;
			int r1 = LoadScenario();
			bool init1 = EditorMapInitialized;
			int nif1 = NewINIFormat;
			int loads1 = Stub_INILoadCount, gets1 = Stub_INIGetIntCount;
			int ot1 = Stub_MapOneTimeCount, ri1 = Stub_MapReadINICount;
			std::string file1 = Stub_INILoadLastFile;
			std::string sec1 = Stub_INIGetIntLastSection, key1 = Stub_INIGetIntLastKey;
			int def1 = Stub_INIGetIntLastDef;
			reset_rust();
			cnc_dllinterfaceeditor_stub_set_ccfile_available(c.avail);
			cnc_dllinterfaceeditor_stub_set_ini_load_result(c.result);
			cnc_dllinterfaceeditor_stub_set_ini_get_int(c.getint);
			cnc_dllinterfaceeditor_stub_set_scen_name(c.name);
			cnc_dllinterfaceeditor_stub_set_scen_scenario(c.scenario);
			int r2 = cnc_dllinterfaceeditor_load_scenario();
			check(r1 == r2, "LoadScenario ret");
			check(init1 == (cnc_dllinterfaceeditor_stub_get_editor_map_initialized() != 0), "LoadScenario initialized");
			check(nif1 == cnc_dllinterfaceeditor_stub_get_new_ini_format(), "LoadScenario NewINIFormat");
			check(loads1 == cnc_dllinterfaceeditor_stub_get_ini_load_count(), "LoadScenario ini loads");
			check(gets1 == cnc_dllinterfaceeditor_stub_get_ini_get_int_count(), "LoadScenario Get_Int count");
			check(ot1 == cnc_dllinterfaceeditor_stub_get_map_one_time_count(), "LoadScenario One_Time");
			check(ri1 == cnc_dllinterfaceeditor_stub_get_map_read_ini_count(), "LoadScenario Read_INI");
			check(file1 == rust_str(cnc_dllinterfaceeditor_stub_get_ini_load_last_file), "LoadScenario ini file");
			check(sec1 == rust_str(cnc_dllinterfaceeditor_stub_get_ini_get_int_last_section), "LoadScenario Get_Int section");
			check(key1 == rust_str(cnc_dllinterfaceeditor_stub_get_ini_get_int_last_key), "LoadScenario Get_Int key");
			check(def1 == cnc_dllinterfaceeditor_stub_get_ini_get_int_last_def(), "LoadScenario Get_Int def");
		}
	}

	// Load_Map matrix (matched house names only: the shipped unmatched
	// path reads an uninitialized local).
	{
		const char *houses[] = {"SPAIN", "GREECE", "ALLY", "USSR", "MULTI", "JAPAN", "spain", "UsSr"};
		const char *ews[] = {"w", "e", "W", "x"};
		const char *vars[] = {"b", "c", "d", "a", "x"};
		int indices[] = {0, 14, 15, 24, 25, 39, 40, 99};
		int case_no = 0;
		for (const char *house : houses) {
			for (int si : indices) {
				idx++;
				const char *ew = ews[case_no % 4];
				const char *var = vars[case_no % 5];
				case_no++;
				char dir[] = "C:\\CNC";
				char house_buf[32];
				std::strcpy(house_buf, house);
				char ew_buf[8];
				std::strcpy(ew_buf, ew);
				char var_buf[8];
				std::strcpy(var_buf, var);
				reset_cpp();
				Stub_CCFileAvailable = 1;
				Stub_INILoadResult = 1;
				std::strcpy(Stub_ScenNameScript, "scg15ea");
				int r1 = CNC_Editor_Load_Map(dir, house_buf, si, ew_buf, var_buf);
				int whom1 = (int)Whom;
				int scen1 = Scen.Scenario;
				int bl1 = BuildLevel;
				int cnt1 = Stub_ScenSetNameCount;
				int ls1 = Stub_ScenSetNameLastScenario, lp1 = Stub_ScenSetNameLastPlayer;
				int ld1 = Stub_ScenSetNameLastDir, lv1 = Stub_ScenSetNameLastVar;
				std::string cmd1 = Stub_DLLStartupLast;
				std::string drives1 = Stub_SetSearchDrivesLast;
				std::string sname1 = Scen.ScenarioName;
				bool init1 = EditorMapInitialized;
				reset_rust();
				cnc_dllinterfaceeditor_stub_set_ccfile_available(1);
				cnc_dllinterfaceeditor_stub_set_ini_load_result(1);
				cnc_dllinterfaceeditor_stub_set_scen_name_script("scg15ea");
				int r2 = cnc_dllinterfaceeditor_load_map(dir, house_buf, si, ew_buf, var_buf);
				check(r1 == r2, "Load_Map ret");
				check(whom1 == cnc_dllinterfaceeditor_stub_get_whom(), "Load_Map Whom");
				check(scen1 == cnc_dllinterfaceeditor_stub_get_scen_scenario(), "Load_Map Scenario");
				check(bl1 == cnc_dllinterfaceeditor_stub_get_build_level(), "Load_Map BuildLevel");
				check(cnt1 == cnc_dllinterfaceeditor_stub_get_scen_set_name_count(), "Load_Map SetName count");
				check(ls1 == cnc_dllinterfaceeditor_stub_get_scen_set_name_last_scenario(), "Load_Map SetName scenario");
				check(lp1 == cnc_dllinterfaceeditor_stub_get_scen_set_name_last_player(), "Load_Map SetName player");
				check(ld1 == cnc_dllinterfaceeditor_stub_get_scen_set_name_last_dir(), "Load_Map SetName dir");
				check(lv1 == cnc_dllinterfaceeditor_stub_get_scen_set_name_last_var(), "Load_Map SetName var");
				check(cmd1 == rust_str(cnc_dllinterfaceeditor_stub_get_dll_startup_last), "Load_Map DLL_Startup cmdline");
				check(drives1 == rust_str(cnc_dllinterfaceeditor_stub_get_set_search_drives_last), "Load_Map search drives");
				char sname2[512];
				cnc_dllinterfaceeditor_stub_get_scen_name(sname2, sizeof(sname2));
				check(sname1 == sname2, "Load_Map ScenarioName");
				check(init1 == (cnc_dllinterfaceeditor_stub_get_editor_map_initialized() != 0), "Load_Map initialized");
			}
		}
	}

	// Load_Map_By_Scenario_Name.
	{
		const char *names[] = {"scg01ea", "sca01ea", "scA01ea", "ab", "a", "", "scm25ea"};
		for (const char *nm : names) {
			for (int avail : {0, 1}) {
				idx++;
				char dir[] = "C:\\CNC";
				char name_buf[64];
				std::strcpy(name_buf, nm);
				reset_cpp();
				Stub_CCFileAvailable = avail;
				Stub_INILoadResult = 1;
				int r1 = CNC_Editor_Load_Map_By_Scenario_Name(dir, name_buf);
				std::string cmd1 = Stub_DLLStartupLast;
				std::string sname1 = Scen.ScenarioName;
				reset_rust();
				cnc_dllinterfaceeditor_stub_set_ccfile_available(avail);
				cnc_dllinterfaceeditor_stub_set_ini_load_result(1);
				int r2 = cnc_dllinterfaceeditor_load_map_by_scenario_name(dir, name_buf);
				char sname2[512];
				cnc_dllinterfaceeditor_stub_get_scen_name(sname2, sizeof(sname2));
				check(r1 == r2, "Load_Map_By_Scenario_Name ret");
				check(cmd1 == rust_str(cnc_dllinterfaceeditor_stub_get_dll_startup_last), "Load_Map_By_Scenario_Name cmdline");
				check(sname1 == sname2, "Load_Map_By_Scenario_Name ScenarioName");
			}
		}
	}

	// Get_Scenario_Names: recorder counts with no files, then file contents.
	for (int avail : {0, 1}) {
		idx++;
		char dir[] = "C:\\CNC";
		reset_cpp();
		Stub_CCFileAvailable = avail;
		std::remove("d:\\RA_Disk2.txt");
		int r1 = CNC_Editor_Get_Scenario_Names(dir);
		int ctor1 = Stub_CCFileCtorCount, avail1 = Stub_CCFileIsAvailableCount;
		std::string cmd1 = Stub_DLLStartupLast;
		std::string content1 = read_file("d:\\RA_Disk2.txt");
		std::remove("d:\\RA_Disk2.txt");
		reset_rust();
		cnc_dllinterfaceeditor_stub_set_ccfile_available(avail);
		int r2 = cnc_dllinterfaceeditor_get_scenario_names(dir);
		std::string content2 = read_file("d:\\RA_Disk2.txt");
		std::remove("d:\\RA_Disk2.txt");
		check(r1 == r2, "Get_Scenario_Names ret");
		check(ctor1 == cnc_dllinterfaceeditor_stub_get_ccfile_ctor_count(), "Get_Scenario_Names ctor count");
		check(avail1 == cnc_dllinterfaceeditor_stub_get_ccfile_is_available_count(), "Get_Scenario_Names Is_Available count");
		check(cmd1 == rust_str(cnc_dllinterfaceeditor_stub_get_dll_startup_last), "Get_Scenario_Names cmdline");
		if (content1 != content2) {
			std::printf("  file sizes cpp=%zu rust=%zu\n", content1.size(), content2.size());
			size_t n = content1.size() < content2.size() ? content1.size() : content2.size();
			for (size_t i = 0; i < n; i++) {
				if (content1[i] != content2[i]) {
					std::printf("  first diff at %zu: cpp=%d rust=%d ctx=%.20s|%.20s\n", i,
						(unsigned char)content1[i], (unsigned char)content2[i],
						content1.c_str() + i, content2.c_str() + i);
					break;
				}
			}
		}
		check(content1 == content2, "Get_Scenario_Names file contents");
	}

	// XY_Cell / Cell_X / Cell_Y grid (RA 7+7 composite).
	{
		int grid[] = {-300, -129, -1, 0, 1, 63, 64, 127, 128, 200, 1000};
		for (int x : grid) {
			for (int y : grid) {
				idx++;
				CELL c1 = XY_Cell(x, y);
				short c2 = cnc_dllinterfaceeditor_xy_cell(x, y);
				check(c1 == c2, "XY_Cell");
				check(Cell_X(c1) == cnc_dllinterfaceeditor_cell_x(c2), "Cell_X of XY_Cell");
				check(Cell_Y(c1) == cnc_dllinterfaceeditor_cell_y(c2), "Cell_Y of XY_Cell");
			}
		}
		for (int v : {-32768, -1000, -1, 0, 1, 127, 128, 643, 16383, 32767}) {
			idx++;
			check(Cell_X((CELL)v) == cnc_dllinterfaceeditor_cell_x((short)v), "Cell_X raw");
			check(Cell_Y((CELL)v) == cnc_dllinterfaceeditor_cell_y((short)v), "Cell_Y raw");
		}
	}

	std::printf("dllinterfaceeditor differential: %ld checks, %d failures\n", checks, failures);
	return failures ? 1 : 0;
}
