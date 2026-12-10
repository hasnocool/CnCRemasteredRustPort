// Differential test: TIBERIANDAWN/DLLInterfaceEditor.cpp (extracted,
// umbrella headers routed at the stub closure) vs the
// cnc_dllinterfaceeditor_td Rust translation.
//
// Both sides run the identical stub closure (dllinterfaceeditorstub_td.cpp,
// translated with the unit): scripted Map/Cell/Template/CCFile/MixFile
// state, the flat GamePalette seam, the placement-new palette allocation,
// the malloc-backed SAFEARRAY surface and the free-function recorders.
// Each case resets both sides to the same scripted state, runs the
// shipped body, and compares return codes, out-parameters, recorder
// counters/logs and SAFEARRAY contents.
//
// Build/run via the proposed cpp/harness/run.sh entry (see
// .omo/evidence/lane-h2-dllinterface.md); standalone:
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DWIN32 \
//     -Icpp/extracted/dllinterfaceeditor_td cpp/harness/dllinterfaceeditor_td_diff.cpp \
//     cpp/extracted/dllinterfaceeditor_td/dllinterfaceeditor_td.cpp \
//     cpp/extracted/dllinterfaceeditor_td/dllinterfaceeditorstub_td.cpp \
//     rust/target/release/libcnc_dllinterfaceeditor_td.a -lpthread -ldl -lm \
//     -o $BIN_DIR/cnc_dllinterfaceeditor_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <string>
#include <vector>

#include "dllinterfaceeditor_td.h"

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
int CNC_Editor_Get_Scenario_Names(char *cncdata_directory, int CD);
int CNC_Editor_Get_Template_Data(int template_type_index, SAFEARRAY *&template_points);
}
void CNC_Editor_Load_Mix_Files();
void CNC_Editor_Setup_Content_Directory(char *cncdata_directory, char *cd_directory);
void CNC_Editor_Setup_Content_Directory(char *cncdata_directory, int CD_index);
extern bool EditorMapInitialized;
extern char EditorMapINIBuffer[SHAPE_BUFFER_SIZE];

// Rust C ABI (cnc_dllinterfaceeditor_td_* in rust/cnc_dllinterfaceeditor_td/src/lib.rs).
extern "C" {
int cnc_dllinterfaceeditor_td_startup();
int cnc_dllinterfaceeditor_td_cleanup();
void cnc_dllinterfaceeditor_td_load_mix_files();
void cnc_dllinterfaceeditor_td_setup_content_directory_named(char *d, char *cd);
void cnc_dllinterfaceeditor_td_setup_content_directory(char *d, int cd_index);
int cnc_dllinterfaceeditor_td_load_map(char *d, char *h, int i, char *ew, char *v);
int cnc_dllinterfaceeditor_td_load_map_by_scenario_name(char *d, char *n);
int cnc_dllinterfaceeditor_td_clear_map();
int cnc_dllinterfaceeditor_td_get_map_stats(int *w, int *h, int *t);
int cnc_dllinterfaceeditor_td_get_cell_data_by_index(int cell_index, char *cell_name, unsigned long cell_name_size, int *template_type, int *template_icon_index);
int cnc_dllinterfaceeditor_td_get_cell_data(int x, int y, char *cell_name, unsigned long cell_name_size, int *template_type, int *template_icon_index);
int cnc_dllinterfaceeditor_td_get_cell_texture_buffer(int x, int y, int *out_width, int *out_height, void **out_texture_array);
int cnc_dllinterfaceeditor_td_get_template_data(int template_type_index, void **template_points);
int cnc_dllinterfaceeditor_td_get_scenario_names(char *cncdata_directory, int cd);
short cnc_dllinterfaceeditor_td_xy_cell(int x, int y);
int cnc_dllinterfaceeditor_td_cell_x(short cell);
int cnc_dllinterfaceeditor_td_cell_y(short cell);
void cnc_dllinterfaceeditor_td_stub_reset();
void cnc_dllinterfaceeditor_td_stub_set_ccfile_available(int v);
void cnc_dllinterfaceeditor_td_stub_set_safe_array_fail_access(int v);
void cnc_dllinterfaceeditor_td_stub_set_map_fields(int x, int y, int w, int h, int theater);
void cnc_dllinterfaceeditor_td_stub_set_editor_map_initialized(int v);
void cnc_dllinterfaceeditor_td_stub_set_cell(int cell, int has_info, const char *name, int icon, int ttype, const void *image_data);
void cnc_dllinterfaceeditor_td_stub_set_template(const void *image_data, const short *occupy);
void cnc_dllinterfaceeditor_td_stub_set_palette_byte(unsigned int index, unsigned char value);
void cnc_dllinterfaceeditor_td_stub_zero_palette();
void cnc_dllinterfaceeditor_td_stub_set_palette_pointers_null();
void cnc_dllinterfaceeditor_td_stub_set_file_read_data(const char *data, int len);
void cnc_dllinterfaceeditor_td_stub_set_map_read_binary_ok(int v);
void cnc_dllinterfaceeditor_td_stub_set_map_read_binary_crc(unsigned long v);
void cnc_dllinterfaceeditor_td_stub_set_read_movies_ok(int v);
void cnc_dllinterfaceeditor_td_stub_set_scen_name_script(const char *s);
void cnc_dllinterfaceeditor_td_stub_set_movie_name(int which, const char *s);
int cnc_dllinterfaceeditor_td_stub_get_editor_map_initialized();
int cnc_dllinterfaceeditor_td_stub_get_scen_player();
void cnc_dllinterfaceeditor_td_stub_set_scenario_crc(unsigned long v);
void cnc_dllinterfaceeditor_td_stub_set_window_list(unsigned long window, unsigned long index, int v);
int cnc_dllinterfaceeditor_td_stub_get_game_to_play();
int cnc_dllinterfaceeditor_td_stub_get_scenario();
int cnc_dllinterfaceeditor_td_stub_get_scen_dir();
unsigned long cnc_dllinterfaceeditor_td_stub_get_scenario_crc();
int cnc_dllinterfaceeditor_td_stub_get_build_level();
void cnc_dllinterfaceeditor_td_stub_get_scenario_name(char *dst, unsigned long cap);
int cnc_dllinterfaceeditor_td_stub_get_theater_data_null();
int cnc_dllinterfaceeditor_td_stub_get_low_theater_data_null();
int cnc_dllinterfaceeditor_td_stub_get_theater_icons_null();
int cnc_dllinterfaceeditor_td_stub_get_black_palette_null();
int cnc_dllinterfaceeditor_td_stub_get_game_palette_null();
int cnc_dllinterfaceeditor_td_stub_get_original_palette_null();
int cnc_dllinterfaceeditor_td_stub_get_white_palette_null();
int cnc_dllinterfaceeditor_td_stub_get_white_palette_byte(unsigned long index);
int cnc_dllinterfaceeditor_td_stub_get_game_palette_byte(unsigned long index);
int cnc_dllinterfaceeditor_td_stub_get_window_list(unsigned long window, unsigned long index);
int cnc_dllinterfaceeditor_td_stub_get_ccfile_ctor_count();
void cnc_dllinterfaceeditor_td_stub_get_ccfile_last_name(char *dst, unsigned long cap);
int cnc_dllinterfaceeditor_td_stub_get_ccfile_is_available_count();
int cnc_dllinterfaceeditor_td_stub_get_clear_search_drives_count();
int cnc_dllinterfaceeditor_td_stub_get_reset_raw_path_count();
int cnc_dllinterfaceeditor_td_stub_get_set_search_drives_count();
void cnc_dllinterfaceeditor_td_stub_get_set_search_drives_last(char *dst, unsigned long cap);
int cnc_dllinterfaceeditor_td_stub_get_file_read_count();
int cnc_dllinterfaceeditor_td_stub_get_file_read_last_size();
int cnc_dllinterfaceeditor_td_stub_get_mixfile_ctor_count();
int cnc_dllinterfaceeditor_td_stub_get_mixfile_cache_count();
int cnc_dllinterfaceeditor_td_stub_get_mixfile_free_count();
void cnc_dllinterfaceeditor_td_stub_get_mixfile_last_ctor(char *dst, unsigned long cap);
void cnc_dllinterfaceeditor_td_stub_get_mixfile_free_log(char *dst, unsigned long cap);
int cnc_dllinterfaceeditor_td_stub_get_template_ref_count();
int cnc_dllinterfaceeditor_td_stub_get_template_last_index();
int cnc_dllinterfaceeditor_td_stub_get_map_one_time_editor_count();
int cnc_dllinterfaceeditor_td_stub_get_map_init_clear_count();
int cnc_dllinterfaceeditor_td_stub_get_map_read_ini_count();
unsigned long cnc_dllinterfaceeditor_td_stub_get_map_read_ini_checksum();
int cnc_dllinterfaceeditor_td_stub_get_map_read_binary_count();
void cnc_dllinterfaceeditor_td_stub_get_map_read_binary_last_root(char *dst, unsigned long cap);
int cnc_dllinterfaceeditor_td_stub_get_set_scenario_name_count();
int cnc_dllinterfaceeditor_td_stub_get_set_scenario_name_last_scenario();
int cnc_dllinterfaceeditor_td_stub_get_set_scenario_name_last_player();
int cnc_dllinterfaceeditor_td_stub_get_set_scenario_name_last_dir();
int cnc_dllinterfaceeditor_td_stub_get_set_scenario_name_last_var();
int cnc_dllinterfaceeditor_td_stub_get_set_palette_count();
int cnc_dllinterfaceeditor_td_stub_get_set_shape_buffer_count();
int cnc_dllinterfaceeditor_td_stub_get_set_shape_buffer_last_size();
int cnc_dllinterfaceeditor_td_stub_get_read_movies_count();
void cnc_dllinterfaceeditor_td_stub_get_read_movies_last_root(char *dst, unsigned long cap);
int cnc_dllinterfaceeditor_td_stub_get_read_movies_last_fresh();
int cnc_dllinterfaceeditor_td_stub_get_draw_stamp_count();
int cnc_dllinterfaceeditor_td_stub_get_draw_stamp_last_icon();
int cnc_dllinterfaceeditor_td_stub_get_safe_array_create_count();
int cnc_dllinterfaceeditor_td_stub_get_safe_array_last_vt();
unsigned long cnc_dllinterfaceeditor_td_stub_get_safe_array_last_elements();
int cnc_dllinterfaceeditor_td_stub_get_safe_array_access_count();
int cnc_dllinterfaceeditor_td_stub_get_safe_array_unaccess_count();
unsigned long cnc_dllinterfaceeditor_td_safearray_elements(const void *arr);
int cnc_dllinterfaceeditor_td_safearray_vt(const void *arr);
int cnc_dllinterfaceeditor_td_safearray_byte(const void *arr, unsigned long index);
int cnc_dllinterfaceeditor_td_safearray_int(const void *arr, unsigned long index);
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

void reset_cpp() {
	Stub_ResetRecorders();
	Stub_CCFileAvailable = 0;
	Stub_SafeArrayFailAccess = 0;
	EditorMapInitialized = false;
	Map.MapCellX = Map.MapCellY = Map.MapCellWidth = Map.MapCellHeight = Map.Theater = 0;
	// Null (leak) the palette pointers: Cleanup may already have freed
	// them, and the stub palette seam reallocates on demand.
	BlackPalette = GamePalette = OriginalPalette = WhitePalette = 0;
	ScenPlayer = SCEN_PLAYER_NONE;
	GameToPlay = GAME_NORMAL;
	Scenario = 0;
	ScenDir = SCEN_DIR_NONE;
	ScenarioName[0] = 0;
	ScenarioCRC = 0;
	BuildLevel = 0;
	IntroMovie[0] = ActionMovie[0] = BriefMovie[0] = WinMovie[0] = LoseMovie[0] = MovieThemeName[0] = 0;
	Stub_SetFileReadData("", 0);
	Stub_ScenarioNameScript[0] = 0;
	Stub_MapReadBinaryOK = 0;
	Stub_MapReadBinaryCRC = 0;
	Stub_ReadMoviesOK = 0;
	std::memset(WindowList, 0, sizeof(WindowList));
	std::memset(EditorMapINIBuffer, 0, sizeof(EditorMapINIBuffer));
	CellClass *cells = Map.Ensure_Cells();
	for (int i = 0; i < 16384; i++) {
		cells[i].TType = TEMPLATE_NONE;
		cells[i].Stub_HasTemplateInfo = false;
		cells[i].Stub_TemplateName[0] = 0;
		cells[i].Stub_TemplateIcon = 0;
		cells[i].Stub_ImageData = 0;
	}
}

void reset_rust() {
	cnc_dllinterfaceeditor_td_stub_reset();
	cnc_dllinterfaceeditor_td_stub_set_ccfile_available(0);
	cnc_dllinterfaceeditor_td_stub_set_safe_array_fail_access(0);
	cnc_dllinterfaceeditor_td_stub_set_editor_map_initialized(0);
	cnc_dllinterfaceeditor_td_stub_set_map_fields(0, 0, 0, 0, 0);
	cnc_dllinterfaceeditor_td_stub_set_palette_pointers_null();
	cnc_dllinterfaceeditor_td_stub_set_file_read_data("", 0);
	cnc_dllinterfaceeditor_td_stub_set_scen_name_script("");
	for (int w = 0; w < 6; w++) {
		cnc_dllinterfaceeditor_td_stub_set_movie_name(w, "");
	}
	cnc_dllinterfaceeditor_td_stub_set_map_read_binary_ok(0);
	cnc_dllinterfaceeditor_td_stub_set_map_read_binary_crc(0);
	cnc_dllinterfaceeditor_td_stub_set_read_movies_ok(0);
	cnc_dllinterfaceeditor_td_stub_set_scenario_crc(0);
	for (int w = 0; w < 16; w++) {
		for (int i = 0; i < 8; i++) {
			cnc_dllinterfaceeditor_td_stub_set_window_list(w, i, 0);
		}
	}
}

void set_cell_cpp(int cell, bool has, const char *name, int icon, int ttype) {
	CellClass &c = Map[cell];
	c.Stub_HasTemplateInfo = has;
	std::strncpy(c.Stub_TemplateName, name, sizeof(c.Stub_TemplateName) - 1);
	c.Stub_TemplateName[sizeof(c.Stub_TemplateName) - 1] = 0;
	c.Stub_TemplateIcon = icon;
	c.TType = ttype;
	c.Stub_ImageData = 0;
}

void set_cell_rust(int cell, int has, const char *name, int icon, int ttype) {
	cnc_dllinterfaceeditor_td_stub_set_cell(cell, has, name, icon, ttype, 0);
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

void set_movies_cpp(const char *intro, const char *brief, const char *win, const char *action, const char *theme) {
	std::strcpy(IntroMovie, intro);
	std::strcpy(BriefMovie, brief);
	std::strcpy(WinMovie, win);
	std::strcpy(ActionMovie, action);
	std::strcpy(MovieThemeName, theme);
}

void set_movies_rust(const char *intro, const char *brief, const char *win, const char *action, const char *theme) {
	cnc_dllinterfaceeditor_td_stub_set_movie_name(0, intro);
	cnc_dllinterfaceeditor_td_stub_set_movie_name(2, brief);
	cnc_dllinterfaceeditor_td_stub_set_movie_name(3, win);
	cnc_dllinterfaceeditor_td_stub_set_movie_name(1, action);
	cnc_dllinterfaceeditor_td_stub_set_movie_name(5, theme);
}

} // namespace

int main() {
	std::printf("dllinterfaceeditor_td differential test (extracted C++ vs translated Rust)\n");

	// Startup / Cleanup (null cleanup first, then the allocating form).
	{
		idx++;
		reset_cpp();
		int c0 = CNC_Editor_Cleanup();
		int r0 = CNC_Editor_Startup();
		bool pal1 = BlackPalette && GamePalette && OriginalPalette && WhitePalette;
		int white0 = WhitePalette ? WhitePalette[0] : -1;
		int white767 = WhitePalette ? WhitePalette[767] : -1;
		int game0 = GamePalette ? GamePalette[0] : -1;
		int setpal = Stub_SetPaletteCount;
		bool theaters_null = !TheaterData && !LowTheaterData && !TheaterIcons;
		int c1 = CNC_Editor_Cleanup();
		reset_rust();
		int cc0 = cnc_dllinterfaceeditor_td_cleanup();
		int rr0 = cnc_dllinterfaceeditor_td_startup();
		check(c0 == cc0, "Cleanup (null) ret");
		check(r0 == rr0, "Startup ret");
		check(pal1 == (cnc_dllinterfaceeditor_td_stub_get_black_palette_null() == 0 &&
		               cnc_dllinterfaceeditor_td_stub_get_game_palette_null() == 0 &&
		               cnc_dllinterfaceeditor_td_stub_get_original_palette_null() == 0 &&
		               cnc_dllinterfaceeditor_td_stub_get_white_palette_null() == 0),
		      "Startup palettes allocated");
		check(white0 == cnc_dllinterfaceeditor_td_stub_get_white_palette_byte(0), "Startup WhitePalette[0]");
		check(white767 == cnc_dllinterfaceeditor_td_stub_get_white_palette_byte(767), "Startup WhitePalette[767]");
		check(game0 == cnc_dllinterfaceeditor_td_stub_get_game_palette_byte(0), "Startup GamePalette[0]");
		check(setpal == cnc_dllinterfaceeditor_td_stub_get_set_palette_count(), "Startup Set_Palette count");
		check(theaters_null == (cnc_dllinterfaceeditor_td_stub_get_theater_data_null() != 0 &&
		                        cnc_dllinterfaceeditor_td_stub_get_low_theater_data_null() != 0 &&
		                        cnc_dllinterfaceeditor_td_stub_get_theater_icons_null() != 0),
		      "Startup theater pointers null");
		check(c1 == cnc_dllinterfaceeditor_td_cleanup(), "Cleanup ret");
	}

	// Setup_Content_Directory: named overload.
	for (const char *cdname : {"CONSOLE_1", "CONSOLE_2", "CD9", ""}) {
		idx++;
		char dir[] = "C:\\CNC";
		char cd_buf[32];
		std::strcpy(cd_buf, cdname);
		reset_cpp();
		CNC_Editor_Setup_Content_Directory(dir, cd_buf);
		std::string last_cpp = Stub_SetSearchDrivesLast;
		int clr_cpp = Stub_ClearSearchDrivesCount;
		reset_rust();
		cnc_dllinterfaceeditor_td_setup_content_directory_named(dir, cd_buf);
		check(last_cpp == rust_str(cnc_dllinterfaceeditor_td_stub_get_set_search_drives_last), "Setup(named) drives");
		check(clr_cpp == cnc_dllinterfaceeditor_td_stub_get_clear_search_drives_count(), "Setup(named) clear count");
	}

	// Setup_Content_Directory: index overload ("CD<i>").
	for (int cdi : {0, 1, 2, 3, 4, 5, -1, 12}) {
		idx++;
		char dir[] = "C:\\CNC";
		reset_cpp();
		CNC_Editor_Setup_Content_Directory(dir, cdi);
		std::string last_cpp = Stub_SetSearchDrivesLast;
		reset_rust();
		cnc_dllinterfaceeditor_td_setup_content_directory(dir, cdi);
		check(last_cpp == rust_str(cnc_dllinterfaceeditor_td_stub_get_set_search_drives_last), "Setup(index) drives");
	}

	// Load_Mix_Files.
	{
		idx++;
		reset_cpp();
		CNC_Editor_Load_Mix_Files();
		std::string log_cpp = Stub_MixFileFreeLog;
		int ctor_cpp = Stub_MixFileCtorCount, cache_cpp = Stub_MixFileCacheCount, free_cpp = Stub_MixFileFreeCount;
		std::string last_cpp = Stub_MixFileLastCtor;
		reset_rust();
		cnc_dllinterfaceeditor_td_load_mix_files();
		check(log_cpp == rust_str(cnc_dllinterfaceeditor_td_stub_get_mixfile_free_log), "Load_Mix_Files free log");
		check(ctor_cpp == cnc_dllinterfaceeditor_td_stub_get_mixfile_ctor_count(), "Load_Mix_Files ctor count");
		check(cache_cpp == cnc_dllinterfaceeditor_td_stub_get_mixfile_cache_count(), "Load_Mix_Files cache count");
		check(free_cpp == cnc_dllinterfaceeditor_td_stub_get_mixfile_free_count(), "Load_Mix_Files free count");
		check(last_cpp == rust_str(cnc_dllinterfaceeditor_td_stub_get_mixfile_last_ctor), "Load_Mix_Files last ctor");
	}

	// Get_Map_Stats + Clear_Map sequences.
	for (int init : {0, 1}) {
		idx++;
		reset_cpp();
		Map.MapCellWidth = 30;
		Map.MapCellHeight = 40;
		Map.Theater = 3;
		EditorMapInitialized = init != 0;
		int w1 = -9, h1 = -9, t1 = -9;
		int r1 = CNC_Editor_Get_Map_Stats(w1, h1, t1);
		int c1 = CNC_Editor_Clear_Map();
		int c2 = CNC_Editor_Clear_Map();
		bool init_after = EditorMapInitialized;
		int clears = Stub_MapInitClearCount;
		int frees = Stub_MixFileFreeCount;
		reset_rust();
		cnc_dllinterfaceeditor_td_stub_set_map_fields(0, 0, 30, 40, 3);
		cnc_dllinterfaceeditor_td_stub_set_editor_map_initialized(init);
		int w2 = -9, h2 = -9, t2 = -9;
		int r2 = cnc_dllinterfaceeditor_td_get_map_stats(&w2, &h2, &t2);
		int cc1 = cnc_dllinterfaceeditor_td_clear_map();
		int cc2 = cnc_dllinterfaceeditor_td_clear_map();
		check(r1 == r2 && w1 == w2 && h1 == h2 && t1 == t2, "Get_Map_Stats");
		check(c1 == cc1 && c2 == cc2, "Clear_Map rets");
		check(init_after == (cnc_dllinterfaceeditor_td_stub_get_editor_map_initialized() != 0), "Clear_Map initialized");
		check(clears == cnc_dllinterfaceeditor_td_stub_get_map_init_clear_count(), "Clear_Map Init_Clear count");
		check(frees == cnc_dllinterfaceeditor_td_stub_get_mixfile_free_count(), "Clear_Map MixFile frees");
	}

	// Get_Cell_Data_By_Index: hit/miss/truncation sizes.
	for (unsigned long sz : {64UL, 5UL, 1UL, 0UL, 12UL}) {
		for (int has : {0, 1}) {
			idx++;
			reset_cpp();
			set_cell_cpp(323, has != 0, "CLEAR1", 7, 42);
			char name_cpp[64];
			std::memset(name_cpp, 'x', sizeof(name_cpp));
			int tt1 = -7, ic1 = -7;
			int r1 = CNC_Editor_Get_Cell_Data_By_Index(323, name_cpp, sz, tt1, ic1);
			reset_rust();
			set_cell_rust(323, has, "CLEAR1", 7, 42);
			char name_rust[64];
			std::memset(name_rust, 'x', sizeof(name_rust));
			int tt2 = -7, ic2 = -7;
			int r2 = cnc_dllinterfaceeditor_td_get_cell_data_by_index(323, name_rust, sz, &tt2, &ic2);
			check(r1 == r2, "Get_Cell_Data_By_Index ret");
			check(std::memcmp(name_cpp, name_rust, sizeof(name_cpp)) == 0, "Get_Cell_Data_By_Index name buffer");
			check(tt1 == tt2 && ic1 == ic2, "Get_Cell_Data_By_Index outs");
		}
	}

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
				cnc_dllinterfaceeditor_td_stub_set_map_fields(c.mx, c.my, c.mw, c.mh, 0);
				cnc_dllinterfaceeditor_td_stub_set_editor_map_initialized(init);
				set_cell_rust(cell, 1, "WALL01", 3, 9);
				char name_rust[64];
				int tt2 = -7, ic2 = -7;
				int r2 = cnc_dllinterfaceeditor_td_get_cell_data(c.x, c.y, name_rust, sizeof(name_rust), &tt2, &ic2);
				check(r1 == r2, "Get_Cell_Data ret");
				if (init) {
					check(std::memcmp(name_cpp, name_rust, sizeof(name_cpp)) == 0, "Get_Cell_Data name");
					check(tt1 == tt2 && ic1 == ic2, "Get_Cell_Data outs");
				}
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
		for (int i = 0; i < 768; i++) {
			Stub_SetPaletteByte((unsigned int)i, (unsigned char)((i * 37 + 11) & 0xFF));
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
		cnc_dllinterfaceeditor_td_stub_set_map_fields(0, 0, 10, 10, 0);
		cnc_dllinterfaceeditor_td_stub_set_editor_map_initialized(1);
		set_cell_rust(0, mode != 1, "CLEAR1", 5, 42);
		for (int i = 0; i < 768; i++) {
			cnc_dllinterfaceeditor_td_stub_set_palette_byte((unsigned int)i, (unsigned char)((i * 37 + 11) & 0xFF));
		}
		if (mode == 2) {
			cnc_dllinterfaceeditor_td_stub_set_safe_array_fail_access(1);
		}
		int w2 = -1, h2 = -1;
		void *arr2 = 0;
		int r2 = cnc_dllinterfaceeditor_td_get_cell_texture_buffer(0, 0, &w2, &h2, &arr2);
		check(r1 == r2, "Get_Cell_Texture_Buffer ret");
		check(w1 == w2 && h1 == h2, "Get_Cell_Texture_Buffer dims");
		check(creates1 == cnc_dllinterfaceeditor_td_stub_get_safe_array_create_count(), "Get_Cell_Texture_Buffer creates");
		check(stamp1 == cnc_dllinterfaceeditor_td_stub_get_draw_stamp_count(), "Get_Cell_Texture_Buffer stamps");
		check(arr1 == 0 || arr2 != 0, "Get_Cell_Texture_Buffer array presence");
		if (arr1 && arr2) {
			check((unsigned long)arr1->cElements == cnc_dllinterfaceeditor_td_safearray_elements(arr2), "Get_Cell_Texture_Buffer elements");
			check(arr1->vt == (unsigned short)cnc_dllinterfaceeditor_td_safearray_vt(arr2), "Get_Cell_Texture_Buffer vt");
			bool same = bytes1.size() == arr1->cElements;
			for (size_t i = 0; same && i < bytes1.size(); i++) {
				same = bytes1[i] == (unsigned char)cnc_dllinterfaceeditor_td_safearray_byte(arr2, i);
			}
			check(same, "Get_Cell_Texture_Buffer bytes");
		}
		for (int i = 0; i < 4; i++) {
			check(wl1[i] == cnc_dllinterfaceeditor_td_stub_get_window_list(WINDOW_CUSTOM, i), "Get_Cell_Texture_Buffer WindowList");
		}
	}

	// Get_Template_Data: bounds, image-null, occupy lists, access failure.
	{
		static short occ_empty[] = {REFRESH_EOL};
		static short occ_one[] = {0, REFRESH_EOL};
		static short occ_mix[] = {0, 1, 64, -1, 4095, REFRESH_EOL};
		struct Case { int index; int image; short *occ; int fail; };
		std::vector<Case> cases = {
			{216, 1, occ_mix, 0}, {255, 1, occ_mix, 0}, {70000, 1, occ_mix, 0},
			{0, 0, occ_mix, 0}, {5, 0, occ_mix, 0},
			{5, 1, occ_empty, 0}, {5, 1, occ_one, 0}, {5, 1, occ_mix, 0},
			{-1, 1, occ_mix, 0}, {215, 1, occ_mix, 0},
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
			cnc_dllinterfaceeditor_td_stub_set_template(c.image ? (const void *)0x1234 : 0, c.occ);
			cnc_dllinterfaceeditor_td_stub_set_safe_array_fail_access(c.fail);
			void *arr2 = 0;
			int r2 = cnc_dllinterfaceeditor_td_get_template_data(c.index, &arr2);
			check(r1 == r2, "Get_Template_Data ret");
			check(refs1 == cnc_dllinterfaceeditor_td_stub_get_template_ref_count(), "Get_Template_Data refs");
			check(last1 == cnc_dllinterfaceeditor_td_stub_get_template_last_index(), "Get_Template_Data last index");
			check(creates1 == cnc_dllinterfaceeditor_td_stub_get_safe_array_create_count(), "Get_Template_Data creates");
			check(acc1 == cnc_dllinterfaceeditor_td_stub_get_safe_array_access_count(), "Get_Template_Data access");
			check(unacc1 == cnc_dllinterfaceeditor_td_stub_get_safe_array_unaccess_count(), "Get_Template_Data unaccess");
			if (arr1 && arr2) {
				check((unsigned long)arr1->cElements == cnc_dllinterfaceeditor_td_safearray_elements(arr2), "Get_Template_Data elements");
				check(arr1->vt == (unsigned short)cnc_dllinterfaceeditor_td_safearray_vt(arr2), "Get_Template_Data vt");
				bool same = ints1.size() == arr1->cElements;
				for (size_t i = 0; same && i < ints1.size(); i++) {
					same = ints1[i] == cnc_dllinterfaceeditor_td_safearray_int(arr2, i);
				}
				check(same, "Get_Template_Data ints");
			}
		}
	}

	// Load_Map_By_Scenario_Name: shipped stub, always FAILURE.
	{
		const char *names[] = {"scg01ea", "sca01ea", "", "x"};
		for (const char *nm : names) {
			idx++;
			char dir[] = "C:\\CNC";
			char name_buf[64];
			std::strcpy(name_buf, nm);
			reset_cpp();
			int r1 = CNC_Editor_Load_Map_By_Scenario_Name(dir, name_buf);
			int cnt1 = Stub_SetScenarioNameCount + Stub_SetSearchDrivesCount;
			reset_rust();
			int r2 = cnc_dllinterfaceeditor_td_load_map_by_scenario_name(dir, name_buf);
			check(r1 == r2, "Load_Map_By_Scenario_Name ret");
			check(cnt1 == cnc_dllinterfaceeditor_td_stub_get_set_scenario_name_count() +
			              cnc_dllinterfaceeditor_td_stub_get_set_search_drives_count(),
			      "Load_Map_By_Scenario_Name no activity");
		}
	}

	// Load_Map matrix (matched house names; success script, then failures).
	{
		const char *houses[] = {"GDI", "NOD", "MULTI", "JUR", "gdi", "Nod"};
		const char *ews[] = {"w", "e", "W", "x"};
		const char *vars[] = {"b", "c", "d", "a", "x"};
		int indices[] = {0, 19, 20, 21, 22, 30, 59, 60, 61, 62, 72, 73, 81, 90, 99};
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
				Stub_SetFileReadData("ABC", 3);
				std::strcpy(Stub_ScenarioNameScript, "scg21ea");
				Stub_MapReadBinaryOK = 1;
				Stub_MapReadBinaryCRC = 0xDEADBEEFUL;
				int r1 = CNC_Editor_Load_Map(dir, house_buf, si, ew_buf, var_buf);
				int player1 = (int)ScenPlayer, game1 = (int)GameToPlay;
				unsigned int scen1 = Scenario;
				int bl1 = BuildLevel, dir1 = (int)ScenDir;
				int cnt1 = Stub_SetScenarioNameCount;
				int ls1 = Stub_SetScenarioNameLastScenario, lp1 = Stub_SetScenarioNameLastPlayer;
				int ld1 = Stub_SetScenarioNameLastDir, lv1 = Stub_SetScenarioNameLastVar;
				std::string sname1 = ScenarioName;
				std::string drives1 = Stub_SetSearchDrivesLast;
				int mix1 = Stub_MixFileCtorCount;
				std::string file1 = Stub_CCFileLastName;
				int frc1 = Stub_FileReadCount, frs1 = Stub_FileReadLastSize;
				int ote1 = Stub_MapOneTimeEditorCount;
				int ri1 = Stub_MapReadINICount;
				unsigned long sum1 = Stub_MapReadINIChecksum;
				int rb1 = Stub_MapReadBinaryCount;
				std::string root1 = Stub_MapReadBinaryLastRoot;
				unsigned long crc1 = ScenarioCRC;
				bool init1 = EditorMapInitialized;
				reset_rust();
				cnc_dllinterfaceeditor_td_stub_set_ccfile_available(1);
				cnc_dllinterfaceeditor_td_stub_set_file_read_data("ABC", 3);
				cnc_dllinterfaceeditor_td_stub_set_scen_name_script("scg21ea");
				cnc_dllinterfaceeditor_td_stub_set_map_read_binary_ok(1);
				cnc_dllinterfaceeditor_td_stub_set_map_read_binary_crc(0xDEADBEEFUL);
				int r2 = cnc_dllinterfaceeditor_td_load_map(dir, house_buf, si, ew_buf, var_buf);
				char sname2[512];
				cnc_dllinterfaceeditor_td_stub_get_scenario_name(sname2, sizeof(sname2));
				check(r1 == r2, "Load_Map ret");
				check(player1 == cnc_dllinterfaceeditor_td_stub_get_scen_player(), "Load_Map ScenPlayer");
				check(game1 == cnc_dllinterfaceeditor_td_stub_get_game_to_play(), "Load_Map GameToPlay");
				check((int)scen1 == cnc_dllinterfaceeditor_td_stub_get_scenario(), "Load_Map Scenario");
				check(bl1 == cnc_dllinterfaceeditor_td_stub_get_build_level(), "Load_Map BuildLevel");
				check(dir1 == cnc_dllinterfaceeditor_td_stub_get_scen_dir(), "Load_Map ScenDir");
				check(cnt1 == cnc_dllinterfaceeditor_td_stub_get_set_scenario_name_count(), "Load_Map SetName count");
				check(ls1 == cnc_dllinterfaceeditor_td_stub_get_set_scenario_name_last_scenario(), "Load_Map SetName scenario");
				check(lp1 == cnc_dllinterfaceeditor_td_stub_get_set_scenario_name_last_player(), "Load_Map SetName player");
				check(ld1 == cnc_dllinterfaceeditor_td_stub_get_set_scenario_name_last_dir(), "Load_Map SetName dir");
				check(lv1 == cnc_dllinterfaceeditor_td_stub_get_set_scenario_name_last_var(), "Load_Map SetName var");
				check(sname1 == sname2, "Load_Map ScenarioName");
				check(drives1 == rust_str(cnc_dllinterfaceeditor_td_stub_get_set_search_drives_last), "Load_Map search drives");
				check(mix1 == cnc_dllinterfaceeditor_td_stub_get_mixfile_ctor_count(), "Load_Map MixFile ctors");
				check(file1 == rust_str(cnc_dllinterfaceeditor_td_stub_get_ccfile_last_name), "Load_Map scenario file");
				check(frc1 == cnc_dllinterfaceeditor_td_stub_get_file_read_count(), "Load_Map Read count");
				check(frs1 == cnc_dllinterfaceeditor_td_stub_get_file_read_last_size(), "Load_Map Read size");
				check(ote1 == cnc_dllinterfaceeditor_td_stub_get_map_one_time_editor_count(), "Load_Map One_Time_Editor");
				check(ri1 == cnc_dllinterfaceeditor_td_stub_get_map_read_ini_count(), "Load_Map Read_INI count");
				check(sum1 == cnc_dllinterfaceeditor_td_stub_get_map_read_ini_checksum(), "Load_Map Read_INI checksum");
				check(rb1 == cnc_dllinterfaceeditor_td_stub_get_map_read_binary_count(), "Load_Map Read_Binary count");
				check(root1 == rust_str(cnc_dllinterfaceeditor_td_stub_get_map_read_binary_last_root), "Load_Map Read_Binary root");
				check(crc1 == cnc_dllinterfaceeditor_td_stub_get_scenario_crc(), "Load_Map ScenarioCRC");
				check(init1 == (cnc_dllinterfaceeditor_td_stub_get_editor_map_initialized() != 0), "Load_Map initialized");
			}
		}
		// Failure variants: file unavailable, then Read_Binary failure.
		for (int mode : {0, 1}) {
			idx++;
			char dir[] = "C:\\CNC";
			char house[] = "GDI";
			char ew[] = "w";
			char var[] = "b";
			reset_cpp();
			Stub_CCFileAvailable = mode == 0 ? 0 : 1;
			Stub_SetFileReadData("ABC", 3);
			std::strcpy(Stub_ScenarioNameScript, "scg21ea");
			Stub_MapReadBinaryOK = mode == 1 ? 0 : 1;
			Stub_MapReadBinaryCRC = 0x1234UL;
			int r1 = CNC_Editor_Load_Map(dir, house, 30, ew, var);
			int ri1 = Stub_MapReadINICount, rb1 = Stub_MapReadBinaryCount;
			bool init1 = EditorMapInitialized;
			unsigned long crc1 = ScenarioCRC;
			reset_rust();
			cnc_dllinterfaceeditor_td_stub_set_ccfile_available(mode == 0 ? 0 : 1);
			cnc_dllinterfaceeditor_td_stub_set_file_read_data("ABC", 3);
			cnc_dllinterfaceeditor_td_stub_set_scen_name_script("scg21ea");
			cnc_dllinterfaceeditor_td_stub_set_map_read_binary_ok(mode == 1 ? 0 : 1);
			cnc_dllinterfaceeditor_td_stub_set_map_read_binary_crc(0x1234UL);
			int r2 = cnc_dllinterfaceeditor_td_load_map(dir, house, 30, ew, var);
			check(r1 == r2, "Load_Map failure ret");
			check(ri1 == cnc_dllinterfaceeditor_td_stub_get_map_read_ini_count(), "Load_Map failure Read_INI");
			check(rb1 == cnc_dllinterfaceeditor_td_stub_get_map_read_binary_count(), "Load_Map failure Read_Binary");
			check(init1 == (cnc_dllinterfaceeditor_td_stub_get_editor_map_initialized() != 0), "Load_Map failure initialized");
			check(crc1 == cnc_dllinterfaceeditor_td_stub_get_scenario_crc(), "Load_Map failure CRC");
		}
	}

	// Get_Scenario_Names: recorder counts, then file contents.
	{
		struct Case { int cd; int avail; int movies; const char *intro, *brief, *win, *action, *theme; };
		std::vector<Case> cases = {
			{2, 0, 0, "", "", "", "", ""},
			{2, 1, 0, "", "", "", "", ""},
			{1, 1, 1, "intro.bik", "x", "win.bik", "act.bik", "theme.aud"},
			{5, 1, 1, "x", "brief.bik", "x", "x", "th.aud"},
		};
		for (auto &c : cases) {
			idx++;
			char dir[] = "C:\\CNC";
			char path[64];
			std::snprintf(path, sizeof(path), "d:\\TD_Disk%d_Names.txt", c.cd);
			reset_cpp();
			Stub_CCFileAvailable = c.avail;
			Stub_ReadMoviesOK = c.movies;
			set_movies_cpp(c.intro, c.brief, c.win, c.action, c.theme);
			std::remove(path);
			int r1 = CNC_Editor_Get_Scenario_Names(dir, c.cd);
			int ctor1 = Stub_CCFileCtorCount, avail1 = Stub_CCFileIsAvailableCount;
			int ssb1 = Stub_SetShapeBufferCount, ssbs1 = Stub_SetShapeBufferLastSize;
			int mix1 = Stub_MixFileCtorCount;
			int rm1 = Stub_ReadMoviesCount;
			std::string drives1 = Stub_SetSearchDrivesLast;
			std::string content1 = read_file(path);
			std::remove(path);
			reset_rust();
			cnc_dllinterfaceeditor_td_stub_set_ccfile_available(c.avail);
			cnc_dllinterfaceeditor_td_stub_set_read_movies_ok(c.movies);
			set_movies_rust(c.intro, c.brief, c.win, c.action, c.theme);
			int r2 = cnc_dllinterfaceeditor_td_get_scenario_names(dir, c.cd);
			std::string content2 = read_file(path);
			std::remove(path);
			check(r1 == r2, "Get_Scenario_Names ret");
			check(ctor1 == cnc_dllinterfaceeditor_td_stub_get_ccfile_ctor_count(), "Get_Scenario_Names ctor count");
			check(avail1 == cnc_dllinterfaceeditor_td_stub_get_ccfile_is_available_count(), "Get_Scenario_Names Is_Available count");
			check(ssb1 == cnc_dllinterfaceeditor_td_stub_get_set_shape_buffer_count(), "Get_Scenario_Names Set_Shape_Buffer count");
			check(ssbs1 == cnc_dllinterfaceeditor_td_stub_get_set_shape_buffer_last_size(), "Get_Scenario_Names Set_Shape_Buffer size");
			check(mix1 == cnc_dllinterfaceeditor_td_stub_get_mixfile_ctor_count(), "Get_Scenario_Names MixFile ctors");
			check(rm1 == cnc_dllinterfaceeditor_td_stub_get_read_movies_count(), "Get_Scenario_Names Read_Movies count");
			check(drives1 == rust_str(cnc_dllinterfaceeditor_td_stub_get_set_search_drives_last), "Get_Scenario_Names drives");
			if (content1 != content2) {
				std::printf("  file sizes cpp=%zu rust=%zu\n", content1.size(), content2.size());
				size_t n = content1.size() < content2.size() ? content1.size() : content2.size();
				for (size_t i = 0; i < n; i++) {
					if (content1[i] != content2[i]) {
						std::printf("  first diff at %zu: cpp=%d rust=%d ctx=%.40s|%.40s\n", i,
							(unsigned char)content1[i], (unsigned char)content2[i],
							content1.c_str() + i, content2.c_str() + i);
						break;
					}
				}
			}
			check(content1 == content2, "Get_Scenario_Names file contents");
		}
	}

	// XY_Cell / Cell_X / Cell_Y grid (TD 6-bit packing).
	{
		int grid[] = {-300, -129, -1, 0, 1, 63, 64, 127, 128, 200, 1000};
		for (int x : grid) {
			for (int y : grid) {
				idx++;
				CELL c1 = XY_Cell(x, y);
				short c2 = cnc_dllinterfaceeditor_td_xy_cell(x, y);
				check(c1 == c2, "XY_Cell");
				check(Cell_X(c1) == cnc_dllinterfaceeditor_td_cell_x(c2), "Cell_X of XY_Cell");
				check(Cell_Y(c1) == cnc_dllinterfaceeditor_td_cell_y(c2), "Cell_Y of XY_Cell");
			}
		}
		for (int v : {-32768, -1000, -1, 0, 1, 63, 64, 323, 4095, 32767}) {
			idx++;
			check(Cell_X((CELL)v) == cnc_dllinterfaceeditor_td_cell_x((short)v), "Cell_X raw");
			check(Cell_Y((CELL)v) == cnc_dllinterfaceeditor_td_cell_y((short)v), "Cell_Y raw");
		}
	}

	std::printf("dllinterfaceeditor_td differential: %ld checks, %d failures\n", checks, failures);
	return failures ? 1 : 0;
}
