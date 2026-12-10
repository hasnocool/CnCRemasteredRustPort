// Differential test: CONQUER from REDALERT/CONQUER.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/conquer -isystem cpp/win32shim \
//   cpp/harness/conquer_diff.cpp cpp/extracted/conquer/conquer.cpp \
//   cpp/extracted/conquer/conquerstub.cpp \
//   rust/target/release/libcnc_conquer.a -lpthread -ldl -lm -o /tmp/cnc_conquer_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include "conquer.h"

void Main_Game(int argc, char * argv[]);
void Keyboard_Process(KeyNumType & input);
void Color_Cycle(void);
char const * Language_Name(char const * basename);
SourceType Source_From_Name(char const * name);
char const * Name_From_Source(SourceType source);
TheaterType Theater_From_Name(char const * name);
FacingType KN_To_Facing(int input);
void Play_Movie(char const * name, ThemeType theme, bool clrscrn, bool immediate);
void Play_Movie(VQType name, ThemeType theme, bool clrscrn, bool immediate);
char const * Fading_Table_Name(char const * base, TheaterType theater);
void const * Get_Radar_Icon(void const * shapefile, int shapenum, int frames, int zoomfactor);
void CC_Draw_Shape(ObjectClass const * object, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, ShapeFlags_Type flags, void const * fadingdata, void const * ghostdata, DirType rotation, long virtualscale, int width, int height);
Rect const Shape_Dimensions(void const * shapedata, int shapenum);
TechnoTypeClass const * Fetch_Techno_Type(RTTIType type, int id);
int Get_CD_Index(int cd_drive, int timeout);
bool Force_CD_Available(int cd);
unsigned long Disk_Space_Available(void);
void * Hires_Load(char * name);
CrateType Crate_From_Name(char const * name);
int Owner_From_Name(char const * text);
void Shake_The_Screen(int shakes, HousesType house);
void List_Copy(short const * source, int len, short * dest);
char const * Game_Registry_Key(void);
bool Is_Counterstrike_Installed(void);
int Load_Interpolated_Palettes(char const * filename, BOOL add);
void Rebuild_Interpolated_Palette(unsigned char * interpal);

extern int CNC_InitGame_Result;
extern int CNC_SelectGame_Count;
extern int PalettesRead;
extern int CNC_Rec_Select, CNC_Rec_Unselect, CNC_Rec_CenterMap, CNC_Rec_FlagRedraw;
extern int CNC_Rec_OutListAdd, CNC_Rec_HelpText, CNC_Rec_ScrollMap, CNC_Rec_PaletteSet;
extern int CNC_Rec_ThemeStop, CNC_Rec_ThemeAI, CNC_Rec_QueueAI, CNC_Rec_SoundCallback;
extern int CNC_Rec_SpeakAI, CNC_Rec_RecordWrite, CNC_Rec_RecordRead, CNC_Rec_PlayMovieGlyphX;
extern int CNC_Rec_DLLDraw, CNC_Rec_GlyphDebug, CNC_Rec_MouseErase, CNC_Rec_SetTactical;
extern int CNC_Rec_SelectThese, CNC_Rec_SidebarScroll, CNC_Rec_PrevNext, CNC_Rec_Mark;
extern int CNC_Rec_MonoCursor, CNC_Rec_Bench;

extern "C" {
void cnc_conquer_init(void);
int cnc_conquer_rec_get(int);
void cnc_conquer_rec_reset(void);
int cnc_conquer_kn_to_facing(int);
int cnc_conquer_source_from_name(const char *);
const char *cnc_conquer_name_from_source(int);
int cnc_conquer_theater_from_name(const char *);
const char *cnc_conquer_language_name(const char *);
const char *cnc_conquer_fading_table_name(const char *, int);
int cnc_conquer_crate_from_name(const char *);
int cnc_conquer_owner_from_name(const char *);
const void *cnc_conquer_fetch_techno_type(int, int);
unsigned long cnc_conquer_disk_space_available(void);
const char *cnc_conquer_game_registry_key(void);
int cnc_conquer_is_counterstrike_installed(void);
void cnc_conquer_list_copy(const short *, int, short *);
void cnc_conquer_rebuild_palette(unsigned char *);
int cnc_conquer_load_palettes(const char *, int);
void cnc_conquer_free_palettes(void);
void *cnc_conquer_hires_load(char *);
int cnc_conquer_get_cd_index(int, int);
int cnc_conquer_force_cd_available(int);
void cnc_conquer_shake_screen(int, int);
void cnc_conquer_play_movie_named(const char *, int, int, int);
void cnc_conquer_play_movie_vq(int, int, int, int);
void cnc_conquer_unselect_all(void);
void cnc_conquer_unselect_all_except(void *);
void cnc_conquer_handle_team(int, int);
void cnc_conquer_handle_view(int, int);
void cnc_conquer_keyboard_process(int *);
void cnc_conquer_color_cycle(void);
void cnc_conquer_toggle_formation(void);
void cnc_conquer_main_game(int, char **);
void cnc_conquer_session_set(int, int, int, int, int);
void cnc_conquer_session_set2(int, int, int, int, unsigned long);
void cnc_conquer_messages_set(int, int);
void cnc_conquer_recordfile_set_available(int);
void cnc_conquer_options_set(int, int);
void cnc_conquer_options_set_key(int, unsigned int);
void cnc_conquer_map_set_tactical(unsigned long);
unsigned long cnc_conquer_map_get_tactical(void);
unsigned long cnc_conquer_map_get_desired(void);
void cnc_conquer_scen_set_view(int, unsigned long);
unsigned long cnc_conquer_scen_get_view(int);
void cnc_conquer_set_player_ptr(void *);
void cnc_conquer_set_allow_voice(int);
int cnc_conquer_get_allow_voice(void);
void cnc_conquer_set_init_game_result(int);
void cnc_conquer_set_select_game_count(int);
void cnc_conquer_frame_set(unsigned long);
void cnc_conquer_framerate_globals_set(int, unsigned long, int, int);
void cnc_conquer_debug_set(int, int, int, int);
void *cnc_conquer_obj_new(int);
void cnc_conquer_obj_set_group(void *, int);
int cnc_conquer_obj_get_group(const void *);
void cnc_conquer_obj_set_target(void *, long long);
void cnc_conquer_obj_set_coord(void *, unsigned long);
void cnc_conquer_obj_set_house(void *, void *);
void cnc_conquer_obj_set_class(void *, void *);
void cnc_conquer_obj_set_inlimbo(void *, int);
void cnc_conquer_obj_set_selected(void *, int);
int cnc_conquer_obj_get_selected(const void *);
int cnc_conquer_obj_get_xform(const void *);
int cnc_conquer_obj_get_yform(const void *);
void *cnc_conquer_house_new(void);
void *cnc_conquer_house_type_new(int);
void cnc_conquer_house_set_class(void *, void *);
void cnc_conquer_house_set_flags(void *, int, int, int, int, int, int);
void cnc_conquer_house_set_center(void *, unsigned long);
void cnc_conquer_house_set_difficulty(void *, int);
int cnc_conquer_house_get_shake(const void *);
void *cnc_conquer_house_table_ptr(int);
void *cnc_conquer_unit_type_ptr(int);
void *cnc_conquer_vessel_type_ptr(int);
void *cnc_conquer_building_type_ptr(int);
void *cnc_conquer_infantry_type_ptr(int);
void *cnc_conquer_aircraft_type_ptr(int);
void cnc_conquer_techno_set_speeds(void *, int, int);
int cnc_conquer_techno_get_itype(const void *);
int cnc_conquer_techno_get_rtti(const void *);
void cnc_conquer_palette_set(int, int, int, int, int);
int cnc_conquer_palette_get(int, int);
void cnc_conquer_units_set(int, void *);
void cnc_conquer_vessels_set(int, void *);
void cnc_conquer_infantry_set(int, void *);
void cnc_conquer_aircraft_set(int, void *);
void cnc_conquer_buildings_set(int, void *);
void cnc_conquer_heap_clear_all(void);
void cnc_conquer_current_add(void *);
void cnc_conquer_current_clear(void);
int cnc_conquer_current_count(void);
void cnc_conquer_outlist_clear(void);
int cnc_conquer_outlist_count(void);
void cnc_conquer_outlist_get(int, int *, long long *, int *, int *);
void cnc_conquer_teamform_set(int, int, int, int);
int cnc_conquer_teamform_get_maxspeed(int, int);
int cnc_conquer_teamform_get_speed(int, int);
void cnc_conquer_cc_draw_shape_virtual(const void *, const void *, int, int, int, int, int, long long, int, int);
const void *cnc_conquer_get_radar_icon(const void *, int, int, int);
void cnc_conquer_shape_dimensions(const void *, int, int *);
int cnc_conquer_palettes_read(void);
}

static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
#define CHECK_EQ(a, b, msg) do { long long _a = (long long)(a), _b = (long long)(b); checks++; if (_a != _b) { failures++; std::printf("FAIL %s:%d %s cpp=%lld rs=%lld\n", __FILE__, __LINE__, msg, _a, _b); } } while (0)
#define CHECK_REC(idx, cppvar, msg) CHECK_EQ(cppvar, cnc_conquer_rec_get(idx), msg)

enum { R_SELECT=0, R_UNSELECT=1, R_CENTERMAP=2, R_FLAGREDRAW=3, R_OUTLISTADD=4, R_HELPTEXT=5,
       R_SCROLLMAP=6, R_PALETTESET=7, R_THEMESTOP=8, R_THEMEAI=9, R_QUEUEAI=10, R_SOUND=11,
       R_SPEAK=12, R_RECWRITE=13, R_RECREAD=14, R_PLAYMOVIE=15, R_DLLDRAW=16, R_GLYPH=17,
       R_MOUSE=18, R_SETTACT=19, R_SELECTTHESE=20, R_SIDEBAR=21, R_PREVNEXT=22, R_MARK=23,
       R_MONO=24, R_BENCH=25 };

static void reset_both(void) {
    CNC_Conquer_RecReset();
    Units.ActiveCount = Vessels.ActiveCount = Infantry.ActiveCount = 0;
    Aircraft.ActiveCount = Buildings.ActiveCount = 0;
    CNC_Conquer_Current_Clear();
    CNC_Conquer_OutList_Clear();
    Session = SessionClass();
    Options = OptionsClass();
    Map = DisplayClass();
    Scen = ScenarioClass();
    PlayerPtr = NULL;
    AllowVoice = true;
    GamePalette = PaletteClass();
    InGamePalette = PaletteClass();
    std::memset(TeamFormData, 0, sizeof(TeamFormData));
    cnc_conquer_rec_reset();
    cnc_conquer_heap_clear_all();
    cnc_conquer_current_clear();
    cnc_conquer_outlist_clear();
    cnc_conquer_session_set(0, 0, GAME_NORMAL, 0, 0);
    cnc_conquer_messages_set(0, 0);
    cnc_conquer_options_set(0, 0);
    for (int i = 0; i < 36; i++) cnc_conquer_options_set_key(i, KN_NONE);
    cnc_conquer_map_set_tactical(0);
    for (int i = 0; i < 4; i++) cnc_conquer_scen_set_view(i, 0);
    cnc_conquer_set_player_ptr(NULL);
    cnc_conquer_set_allow_voice(1);
    for (int i = 0; i < 256; i++) { cnc_conquer_palette_set(0, i, 0, 0, 0); cnc_conquer_palette_set(1, i, 0, 0, 0); }
    for (int h = 0; h < HOUSE_COUNT; h++) for (int t = 0; t < 10; t++) cnc_conquer_teamform_set(h, t, 0, 0);
}

static HouseClass *mk_house_cpp(HousesType ht, bool pc) {
    HouseClass *h = new HouseClass();
    HouseTypeClass *t = new HouseTypeClass();
    t->House = ht;
    h->Class = t;
    h->IsPlayerControl = pc;
    return h;
}
static void *mk_house_rs(HousesType ht, bool pc) {
    void *h = cnc_conquer_house_new();
    void *t = cnc_conquer_house_type_new((int)ht);
    cnc_conquer_house_set_class(h, t);
    cnc_conquer_house_set_flags(h, pc ? 1 : 0, 0, 0, 0, 0, 0);
    return h;
}

int main(void) {
    CNC_Conquer_TablesInit();
    cnc_conquer_init();

    // --- pure name/facing functions ---
    {
        struct F { int in; FacingType want; };
        F cases[] = {{KN_LEFT, FACING_W}, {KN_RIGHT, FACING_E}, {KN_UP, FACING_N}, {KN_DOWN, FACING_S},
                     {KN_UPLEFT, FACING_NW}, {KN_UPRIGHT, FACING_NE}, {KN_DOWNLEFT, FACING_SW},
                     {KN_DOWNRIGHT, FACING_SE}, {KN_NONE, FACING_NONE}, {KN_ESC, FACING_NONE}};
        for (auto &c : cases) {
            CHECK_EQ((int)KN_To_Facing(c.in), (int)c.want, "KN_To_Facing cpp");
            CHECK_EQ(cnc_conquer_kn_to_facing(c.in), (int)c.want, "KN_To_Facing rs");
        }
        CHECK_EQ((int)KN_To_Facing(KN_LEFT | KN_ALT_BIT), (int)FACING_W, "KN mask alt cpp");
        CHECK_EQ(cnc_conquer_kn_to_facing(KN_LEFT | KN_ALT_BIT), (int)FACING_W, "KN mask alt rs");
        CHECK_EQ((int)KN_To_Facing(KN_UP | KN_SHIFT_BIT | KN_CTRL_BIT), (int)FACING_N, "KN mask sc cpp");
        CHECK_EQ(cnc_conquer_kn_to_facing(KN_UP | KN_SHIFT_BIT | KN_CTRL_BIT), (int)FACING_N, "KN mask sc rs");
    }
    {
        const char *names[] = {"North", "East", "South", "West", "Air"};
        for (int i = 0; i < 5; i++) {
            CHECK_EQ((int)Source_From_Name(names[i]), i, "Source_From_Name cpp");
            CHECK_EQ(cnc_conquer_source_from_name(names[i]), i, "Source_From_Name rs");
            CHECK(std::strcmp(Name_From_Source((SourceType)i), names[i]) == 0, "Name_From_Source cpp");
            CHECK(std::strcmp(cnc_conquer_name_from_source(i), names[i]) == 0, "Name_From_Source rs");
        }
        CHECK_EQ((int)Source_From_Name("north"), (int)SOURCE_NORTH, "Source lower cpp");
        CHECK_EQ(cnc_conquer_source_from_name("north"), (int)SOURCE_NORTH, "Source lower rs");
        CHECK_EQ((int)Source_From_Name(NULL), (int)SOURCE_NONE, "Source null cpp");
        CHECK_EQ(cnc_conquer_source_from_name(NULL), (int)SOURCE_NONE, "Source null rs");
        CHECK_EQ((int)Source_From_Name("Bogus"), (int)SOURCE_NONE, "Source bogus cpp");
        CHECK_EQ(cnc_conquer_source_from_name("Bogus"), (int)SOURCE_NONE, "Source bogus rs");
        CHECK(std::strcmp(Name_From_Source(SOURCE_NONE), "None") == 0, "Name_From_Source none cpp");
        CHECK(std::strcmp(cnc_conquer_name_from_source(SOURCE_NONE), "None") == 0, "Name_From_Source none rs");
        CHECK(std::strcmp(Name_From_Source(SOURCE_COUNT), "None") == 0, "Name_From_Source count cpp");
        CHECK(std::strcmp(cnc_conquer_name_from_source(SOURCE_COUNT), "None") == 0, "Name_From_Source count rs");
    }
    {
        CHECK_EQ((int)Theater_From_Name("TEMPERATE"), (int)THEATER_TEMPERATE, "Theater cpp");
        CHECK_EQ(cnc_conquer_theater_from_name("TEMPERATE"), (int)THEATER_TEMPERATE, "Theater rs");
        CHECK_EQ((int)Theater_From_Name("snow"), (int)THEATER_SNOW, "Theater snow cpp");
        CHECK_EQ(cnc_conquer_theater_from_name("snow"), (int)THEATER_SNOW, "Theater snow rs");
        CHECK_EQ((int)Theater_From_Name("INTERIOR"), (int)THEATER_INTERIOR, "Theater int cpp");
        CHECK_EQ(cnc_conquer_theater_from_name("INTERIOR"), (int)THEATER_INTERIOR, "Theater int rs");
        CHECK_EQ((int)Theater_From_Name(NULL), (int)THEATER_NONE, "Theater null cpp");
        CHECK_EQ(cnc_conquer_theater_from_name(NULL), (int)THEATER_NONE, "Theater null rs");
        CHECK_EQ((int)Theater_From_Name("Bogus"), (int)THEATER_NONE, "Theater bogus cpp");
        CHECK_EQ(cnc_conquer_theater_from_name("Bogus"), (int)THEATER_NONE, "Theater bogus rs");
        CHECK(std::strcmp(Language_Name("foo"), "foo.ENG") == 0, "Language cpp");
        CHECK(std::strcmp(cnc_conquer_language_name("foo"), "foo.ENG") == 0, "Language rs");
        CHECK(Language_Name(NULL) == NULL, "Language null cpp");
        CHECK(cnc_conquer_language_name(NULL) == NULL, "Language null rs");
        CHECK(std::strcmp(Fading_Table_Name("base", THEATER_TEMPERATE), "Tbase.MRF") == 0, "Fading temp cpp");
        CHECK(std::strcmp(cnc_conquer_fading_table_name("base", THEATER_TEMPERATE), "Tbase.MRF") == 0, "Fading temp rs");
        CHECK(std::strcmp(Fading_Table_Name("base", THEATER_SNOW), "Sbase.MRF") == 0, "Fading snow cpp");
        CHECK(std::strcmp(cnc_conquer_fading_table_name("base", THEATER_SNOW), "Sbase.MRF") == 0, "Fading snow rs");
        CHECK(std::strcmp(Fading_Table_Name("base", THEATER_INTERIOR), "Ibase.MRF") == 0, "Fading int cpp");
        CHECK(std::strcmp(cnc_conquer_fading_table_name("base", THEATER_INTERIOR), "Ibase.MRF") == 0, "Fading int rs");
    }
    {
        CHECK_EQ((int)Crate_From_Name("Money"), (int)CRATE_MONEY, "Crate money cpp");
        CHECK_EQ(cnc_conquer_crate_from_name("Money"), (int)CRATE_MONEY, "Crate money rs");
        CHECK_EQ((int)Crate_From_Name("ChronalVortex"), (int)CRATE_VORTEX, "Crate vortex cpp");
        CHECK_EQ(cnc_conquer_crate_from_name("ChronalVortex"), (int)CRATE_VORTEX, "Crate vortex rs");
        CHECK_EQ((int)Crate_From_Name(NULL), (int)CRATE_MONEY, "Crate null cpp");
        CHECK_EQ(cnc_conquer_crate_from_name(NULL), (int)CRATE_MONEY, "Crate null rs");
        CHECK_EQ((int)Crate_From_Name("Bogus"), (int)CRATE_MONEY, "Crate bogus cpp");
        CHECK_EQ(cnc_conquer_crate_from_name("Bogus"), (int)CRATE_MONEY, "Crate bogus rs");
        CHECK_EQ(Owner_From_Name("soviet"), HOUSEF_SOVIET, "Owner soviet cpp");
        CHECK_EQ(cnc_conquer_owner_from_name("soviet"), HOUSEF_SOVIET, "Owner soviet rs");
        CHECK_EQ(Owner_From_Name("allies"), HOUSEF_ALLIES, "Owner allies cpp");
        CHECK_EQ(cnc_conquer_owner_from_name("allies"), HOUSEF_ALLIES, "Owner allies rs");
        CHECK_EQ(Owner_From_Name("allied"), HOUSEF_ALLIES, "Owner allied cpp");
        CHECK_EQ(cnc_conquer_owner_from_name("allied"), HOUSEF_ALLIES, "Owner allied rs");
        CHECK_EQ(Owner_From_Name("Spain"), (1 << HOUSE_SPAIN), "Owner spain cpp");
        CHECK_EQ(cnc_conquer_owner_from_name("Spain"), (1 << HOUSE_SPAIN), "Owner spain rs");
        CHECK_EQ(Owner_From_Name("USSR"), (1 << HOUSE_USSR), "Owner ussr cpp");
        CHECK_EQ(cnc_conquer_owner_from_name("USSR"), (1 << HOUSE_USSR), "Owner ussr rs");
        CHECK_EQ(Owner_From_Name("Multi1"), 0, "Owner multi cpp");
        CHECK_EQ(cnc_conquer_owner_from_name("Multi1"), 0, "Owner multi rs");
        CHECK_EQ(Owner_From_Name("Bogus"), 0, "Owner bogus cpp");
        CHECK_EQ(cnc_conquer_owner_from_name("Bogus"), 0, "Owner bogus rs");
    }
    {
        struct FT { RTTIType t; int id; int itype; int rtti; };
        FT cases[] = {{RTTI_UNITTYPE, UNIT_MCV, UNIT_MCV, RTTI_UNITTYPE},
                      {RTTI_BUILDING, STRUCT_CONST, STRUCT_CONST, RTTI_BUILDINGTYPE},
                      {RTTI_INFANTRYTYPE, INFANTRY_E1, INFANTRY_E1, RTTI_INFANTRYTYPE},
                      {RTTI_VESSEL, VESSEL_SS, VESSEL_SS, RTTI_VESSELTYPE},
                      {RTTI_AIRCRAFT, AIRCRAFT_MIG, AIRCRAFT_MIG, RTTI_AIRCRAFTTYPE}};
        for (auto &c : cases) {
            TechnoTypeClass const *p = Fetch_Techno_Type(c.t, c.id);
            CHECK(p != NULL, "Fetch cpp nonnull");
            if (p) { CHECK_EQ(p->IType, c.itype, "Fetch cpp itype"); CHECK_EQ((int)p->IRTTI, c.rtti, "Fetch cpp rtti"); }
            const void *q = cnc_conquer_fetch_techno_type((int)c.t, c.id);
            CHECK(q != NULL, "Fetch rs nonnull");
            if (q) { CHECK_EQ(cnc_conquer_techno_get_itype(q), c.itype, "Fetch rs itype"); CHECK_EQ(cnc_conquer_techno_get_rtti(q), c.rtti, "Fetch rs rtti"); }
        }
        CHECK(Fetch_Techno_Type(RTTI_NONE, 0) == NULL, "Fetch none cpp");
        CHECK(cnc_conquer_fetch_techno_type(RTTI_NONE, 0) == NULL, "Fetch none rs");
        CHECK(Fetch_Techno_Type(RTTI_HOUSE, 0) == NULL, "Fetch house cpp");
        CHECK(cnc_conquer_fetch_techno_type(RTTI_HOUSE, 0) == NULL, "Fetch house rs");
    }
    {
        CHECK_EQ(Disk_Space_Available(), 0x7fffffffUL, "Disk cpp");
        CHECK_EQ(cnc_conquer_disk_space_available(), 0x7fffffffUL, "Disk rs");
        CHECK(std::strcmp(Game_Registry_Key(), "SOFTWARE\\Westwood\\Red Alert Windows 95 Edition") == 0, "RegKey cpp");
        CHECK(std::strcmp(cnc_conquer_game_registry_key(), "SOFTWARE\\Westwood\\Red Alert Windows 95 Edition") == 0, "RegKey rs");
        CHECK(Is_Counterstrike_Installed(), "CS cpp");
        CHECK(cnc_conquer_is_counterstrike_installed(), "CS rs");
        short src[4] = {1, 2, REFRESH_EOL, 9};
        short dst_cpp[4] = {0, 0, 0, 0}, dst_rs[4] = {0, 0, 0, 0};
        List_Copy(src, 4, dst_cpp);
        cnc_conquer_list_copy(src, 4, dst_rs);
        CHECK(dst_cpp[0] == 1 && dst_cpp[1] == 2 && dst_cpp[2] == REFRESH_EOL && dst_cpp[3] == 0, "ListCopy cpp");
        CHECK(dst_rs[0] == 1 && dst_rs[1] == 2 && dst_rs[2] == REFRESH_EOL && dst_rs[3] == 0, "ListCopy rs");
        List_Copy(src, 4, NULL);
        cnc_conquer_list_copy(src, 4, NULL);
        CHECK(true, "ListCopy null survived");
        static unsigned char buf_cpp[65536], buf_rs[65536];
        std::memset(buf_cpp, 0, sizeof(buf_cpp));
        std::memset(buf_rs, 0, sizeof(buf_rs));
        buf_cpp[256 * 5 + 3] = 77;
        buf_rs[256 * 5 + 3] = 77;
        Rebuild_Interpolated_Palette(buf_cpp);
        cnc_conquer_rebuild_palette(buf_rs);
        CHECK_EQ(buf_cpp[3 * 256 + 5], 77, "Rebuild cpp");
        CHECK_EQ(buf_rs[3 * 256 + 5], 77, "Rebuild rs");
        CHECK_EQ(Load_Interpolated_Palettes("nope.vqp", FALSE), 0, "LoadPal cpp");
        CHECK_EQ(cnc_conquer_load_palettes("nope.vqp", 0), 0, "LoadPal rs");
        CHECK_EQ(PalettesRead, 0, "PalettesRead cpp");
        CHECK_EQ(cnc_conquer_palettes_read(), 0, "PalettesRead rs");
        char nm[] = "nope";
        CHECK(Hires_Load(nm) == NULL, "Hires cpp");
        CHECK(cnc_conquer_hires_load(nm) == NULL, "Hires rs");
        CHECK_EQ(Get_CD_Index(25, 3), -1, "GetCD cpp");
        CHECK_EQ(cnc_conquer_get_cd_index(25, 3), -1, "GetCD rs");
        CHECK(Get_Radar_Icon(NULL, 0, -1, 1) == NULL, "RadarIcon cpp");
        CHECK(cnc_conquer_get_radar_icon(NULL, 0, -1, 1) == NULL, "RadarIcon rs");
        Rect r1 = Shape_Dimensions(NULL, 0);
        int out_rs[4] = {-1, -1, -1, -1};
        cnc_conquer_shape_dimensions(NULL, 0, out_rs);
        CHECK(r1.X == 0 && r1.Y == 0 && r1.Width == 0 && r1.Height == 0, "ShapeDims cpp");
        CHECK(out_rs[0] == 0 && out_rs[1] == 0 && out_rs[2] == 0 && out_rs[3] == 0, "ShapeDims rs");
    }

    // --- Play_Movie / CC_Draw virtual ---
    {
        reset_both();
        Play_Movie("x", THEME_NONE, true, true);
        cnc_conquer_play_movie_named("x", THEME_NONE, 1, 1);
        CHECK_REC(R_PLAYMOVIE, CNC_Rec_PlayMovieGlyphX, "PlayMovie x rec");
        Play_Movie("INTRO", THEME_NONE, true, true);
        cnc_conquer_play_movie_named("INTRO", THEME_NONE, 1, 1);
        CHECK_REC(R_PLAYMOVIE, CNC_Rec_PlayMovieGlyphX, "PlayMovie named rec");
        CHECK_EQ(CNC_Rec_PlayMovieGlyphX, 1, "PlayMovie named count");
        Play_Movie(VQ_REDINTRO, THEME_NONE, true, true);
        cnc_conquer_play_movie_vq((int)VQ_REDINTRO, THEME_NONE, 1, 1);
        CHECK_REC(R_PLAYMOVIE, CNC_Rec_PlayMovieGlyphX, "PlayMovie vq rec");
        CHECK_EQ(CNC_Rec_PlayMovieGlyphX, 2, "PlayMovie vq count");
        ObjectClass *dummy = new ObjectClass();
        CC_Draw_Shape(dummy, (void const *)(uintptr_t)1, 3, 10, 20, WINDOW_VIRTUAL, SHAPE_NORMAL, NULL, NULL, DIR_N, 0x100, 0, 0);
        cnc_conquer_cc_draw_shape_virtual(dummy, (void const *)(uintptr_t)1, 3, 10, 20, SHAPE_NORMAL, DIR_N, 0x100, 0, 0);
        CHECK_REC(R_DLLDRAW, CNC_Rec_DLLDraw, "CCDraw virtual rec");
        CHECK_EQ(CNC_Rec_DLLDraw, 1, "CCDraw virtual count");
    }

    // --- Unselect_All / Except ---
    {
        reset_both();
        UnitClass *a = new UnitClass(), *b = new UnitClass(), *c = new UnitClass();
        a->IsSelected = b->IsSelected = c->IsSelected = true;
        CNC_Conquer_Current_Add(a); CNC_Conquer_Current_Add(b); CNC_Conquer_Current_Add(c);
        void *ra = cnc_conquer_obj_new(2), *rb = cnc_conquer_obj_new(2), *rc = cnc_conquer_obj_new(2);
        cnc_conquer_obj_set_selected(ra, 1); cnc_conquer_obj_set_selected(rb, 1); cnc_conquer_obj_set_selected(rc, 1);
        cnc_conquer_current_add(ra); cnc_conquer_current_add(rb); cnc_conquer_current_add(rc);
        Unselect_All();
        cnc_conquer_unselect_all();
        CHECK_EQ(CurrentObject.Count(), 0, "UnselectAll count cpp");
        CHECK_EQ(cnc_conquer_current_count(), 0, "UnselectAll count rs");
        CHECK_REC(R_UNSELECT, CNC_Rec_Unselect, "UnselectAll rec");
        CHECK_EQ(CNC_Rec_Unselect, 3, "UnselectAll rec count");
        CHECK(!a->IsSelected && !b->IsSelected && !c->IsSelected, "UnselectAll flags cpp");
        CHECK(!cnc_conquer_obj_get_selected(ra) && !cnc_conquer_obj_get_selected(rb) && !cnc_conquer_obj_get_selected(rc), "UnselectAll flags rs");

        reset_both();
        UnitClass *a2 = new UnitClass(), *b2 = new UnitClass(), *c2 = new UnitClass();
        a2->IsSelected = b2->IsSelected = c2->IsSelected = true;
        CNC_Conquer_Current_Add(a2); CNC_Conquer_Current_Add(b2); CNC_Conquer_Current_Add(c2);
        void *ra2 = cnc_conquer_obj_new(2), *rb2 = cnc_conquer_obj_new(2), *rc2 = cnc_conquer_obj_new(2);
        cnc_conquer_obj_set_selected(ra2, 1); cnc_conquer_obj_set_selected(rb2, 1); cnc_conquer_obj_set_selected(rc2, 1);
        cnc_conquer_current_add(ra2); cnc_conquer_current_add(rb2); cnc_conquer_current_add(rc2);
        Unselect_All_Except(b2);
        cnc_conquer_unselect_all_except(rb2);
        CHECK_EQ(CurrentObject.Count(), 1, "UnselectExcept count cpp");
        CHECK_EQ(cnc_conquer_current_count(), 1, "UnselectExcept count rs");
        CHECK(CurrentObject[0] == b2, "UnselectExcept keep cpp");
        CHECK(!a2->IsSelected && b2->IsSelected && !c2->IsSelected, "UnselectExcept flags cpp");
        CHECK(!cnc_conquer_obj_get_selected(ra2) && cnc_conquer_obj_get_selected(rb2) && !cnc_conquer_obj_get_selected(rc2), "UnselectExcept flags rs");
    }

    // --- Handle_Team ---
    {
        reset_both();
        HouseClass *ph = mk_house_cpp(HOUSE_SPAIN, true);
        PlayerPtr = ph;
        void *pr = mk_house_rs(HOUSE_SPAIN, true);
        cnc_conquer_set_player_ptr(pr);
        // action 0: select group-0 members
        UnitClass *u0 = new UnitClass(); u0->Group = 0; u0->House = ph;
        VesselClass *v0 = new VesselClass(); v0->Group = 0; v0->House = ph;
        InfantryClass *i0 = new InfantryClass(); i0->Group = 0; i0->House = ph;
        AircraftClass *a0 = new AircraftClass(); a0->Group = 0; a0->House = ph;
        CNC_Conquer_Units_Set(0, u0); CNC_Conquer_Vessels_Set(0, v0);
        CNC_Conquer_Infantry_Set(0, i0); CNC_Conquer_Aircraft_Set(0, a0);
        void *ru0 = cnc_conquer_obj_new(2), *rv0 = cnc_conquer_obj_new(3), *ri0 = cnc_conquer_obj_new(4), *ra0 = cnc_conquer_obj_new(5);
        cnc_conquer_obj_set_group(ru0, 0); cnc_conquer_obj_set_house(ru0, pr);
        cnc_conquer_obj_set_group(rv0, 0); cnc_conquer_obj_set_house(rv0, pr);
        cnc_conquer_obj_set_group(ri0, 0); cnc_conquer_obj_set_house(ri0, pr);
        cnc_conquer_obj_set_group(ra0, 0); cnc_conquer_obj_set_house(ra0, pr);
        cnc_conquer_units_set(0, ru0); cnc_conquer_vessels_set(0, rv0);
        cnc_conquer_infantry_set(0, ri0); cnc_conquer_aircraft_set(0, ra0);
        Handle_Team(0, 0);
        cnc_conquer_handle_team(0, 0);
        CHECK(u0->Is_Selected_By_Player() && v0->Is_Selected_By_Player() && i0->Is_Selected_By_Player() && a0->Is_Selected_By_Player(), "Team0 selected cpp");
        CHECK(cnc_conquer_obj_get_selected(ru0) && cnc_conquer_obj_get_selected(rv0) && cnc_conquer_obj_get_selected(ri0) && cnc_conquer_obj_get_selected(ra0), "Team0 selected rs");
        CHECK_REC(R_SELECT, CNC_Rec_Select, "Team0 select rec");
        CHECK_EQ(CNC_Rec_Select, 4, "Team0 select count");
        CHECK_EQ(AllowVoice, 1, "Team0 voice cpp");
        CHECK_EQ(cnc_conquer_get_allow_voice(), 1, "Team0 voice rs");

        // action 2: assign selected to team 0, clear unselected group members
        reset_both();
        ph = mk_house_cpp(HOUSE_SPAIN, true); PlayerPtr = ph;
        pr = mk_house_rs(HOUSE_SPAIN, true); cnc_conquer_set_player_ptr(pr);
        CNC_UnitTypeTable[UNIT_HTANK].Speed = SPEED_WHEEL; CNC_UnitTypeTable[UNIT_HTANK].MaxSpeed = MPH_FAST;
        CNC_UnitTypeTable[UNIT_MTANK].Speed = SPEED_TRACK; CNC_UnitTypeTable[UNIT_MTANK].MaxSpeed = MPH_VERY_FAST;
        CNC_VesselTypeTable[VESSEL_SS].Speed = SPEED_FLOAT; CNC_VesselTypeTable[VESSEL_SS].MaxSpeed = MPH_ROCKET;
        CNC_InfantryTypeTable[INFANTRY_E1].Speed = SPEED_FOOT; CNC_InfantryTypeTable[INFANTRY_E1].MaxSpeed = MPH_MEDIUM;
        cnc_conquer_techno_set_speeds(cnc_conquer_unit_type_ptr(UNIT_HTANK), SPEED_WHEEL, MPH_FAST);
        cnc_conquer_techno_set_speeds(cnc_conquer_unit_type_ptr(UNIT_MTANK), SPEED_TRACK, MPH_VERY_FAST);
        cnc_conquer_techno_set_speeds(cnc_conquer_vessel_type_ptr(VESSEL_SS), SPEED_FLOAT, MPH_ROCKET);
        cnc_conquer_techno_set_speeds(cnc_conquer_infantry_type_ptr(INFANTRY_E1), SPEED_FOOT, MPH_MEDIUM);
        TeamFormData[HOUSE_SPAIN].TeamMaxSpeed[0] = MPH_LIGHT_SPEED;
        TeamFormData[HOUSE_SPAIN].TeamSpeed[0] = SPEED_NONE;
        cnc_conquer_teamform_set(HOUSE_SPAIN, 0, MPH_LIGHT_SPEED, SPEED_NONE);
        COORDINATE coord = XY_Coord(300, 400);
        UnitClass *u0b = new UnitClass(); u0b->Group = 1; u0b->House = ph; u0b->Class = &CNC_UnitTypeTable[UNIT_HTANK]; u0b->Coord = coord; u0b->IsSelected = true;
        UnitClass *u1b = new UnitClass(); u1b->Group = 1; u1b->House = ph; u1b->Class = &CNC_UnitTypeTable[UNIT_MTANK]; u1b->Coord = coord; u1b->IsSelected = true;
        UnitClass *u2b = new UnitClass(); u2b->Group = 0; u2b->House = ph; u2b->Class = &CNC_UnitTypeTable[UNIT_HTANK];
        VesselClass *v0b = new VesselClass(); v0b->Group = 1; v0b->House = ph; v0b->Class = &CNC_VesselTypeTable[VESSEL_SS]; v0b->Coord = coord; v0b->IsSelected = true;
        VesselClass *v1b = new VesselClass(); v1b->Group = 0; v1b->House = ph; v1b->Class = &CNC_VesselTypeTable[VESSEL_SS];
        InfantryClass *i0b = new InfantryClass(); i0b->Group = 1; i0b->House = ph; i0b->Class = &CNC_InfantryTypeTable[INFANTRY_E1]; i0b->Coord = coord; i0b->IsSelected = true;
        InfantryClass *i1b = new InfantryClass(); i1b->Group = 0; i1b->House = ph; i1b->Class = &CNC_InfantryTypeTable[INFANTRY_E1];
        AircraftClass *a0b = new AircraftClass(); a0b->Group = 1; a0b->House = ph; a0b->IsSelected = true;
        CNC_Conquer_Units_Set(0, u0b); CNC_Conquer_Units_Set(1, u1b); CNC_Conquer_Units_Set(2, u2b);
        CNC_Conquer_Vessels_Set(0, v0b); CNC_Conquer_Vessels_Set(1, v1b);
        CNC_Conquer_Infantry_Set(0, i0b); CNC_Conquer_Infantry_Set(1, i1b);
        CNC_Conquer_Aircraft_Set(0, a0b);
        void *ru0b = cnc_conquer_obj_new(2), *ru1b = cnc_conquer_obj_new(2), *ru2b = cnc_conquer_obj_new(2);
        void *rv0b = cnc_conquer_obj_new(3), *rv1b = cnc_conquer_obj_new(3);
        void *ri0b = cnc_conquer_obj_new(4), *ri1b = cnc_conquer_obj_new(4);
        void *ra0b = cnc_conquer_obj_new(5);
        struct ObjSetup { void *o; int g; void *cls; bool sel; };
        // (class ptrs set individually below)
        cnc_conquer_obj_set_group(ru0b, 1); cnc_conquer_obj_set_house(ru0b, pr); cnc_conquer_obj_set_class(ru0b, cnc_conquer_unit_type_ptr(UNIT_HTANK)); cnc_conquer_obj_set_coord(ru0b, coord); cnc_conquer_obj_set_selected(ru0b, 1);
        cnc_conquer_obj_set_group(ru1b, 1); cnc_conquer_obj_set_house(ru1b, pr); cnc_conquer_obj_set_class(ru1b, cnc_conquer_unit_type_ptr(UNIT_MTANK)); cnc_conquer_obj_set_coord(ru1b, coord); cnc_conquer_obj_set_selected(ru1b, 1);
        cnc_conquer_obj_set_group(ru2b, 0); cnc_conquer_obj_set_house(ru2b, pr); cnc_conquer_obj_set_class(ru2b, cnc_conquer_unit_type_ptr(UNIT_HTANK));
        cnc_conquer_obj_set_group(rv0b, 1); cnc_conquer_obj_set_house(rv0b, pr); cnc_conquer_obj_set_class(rv0b, cnc_conquer_vessel_type_ptr(VESSEL_SS)); cnc_conquer_obj_set_coord(rv0b, coord); cnc_conquer_obj_set_selected(rv0b, 1);
        cnc_conquer_obj_set_group(rv1b, 0); cnc_conquer_obj_set_house(rv1b, pr); cnc_conquer_obj_set_class(rv1b, cnc_conquer_vessel_type_ptr(VESSEL_SS));
        cnc_conquer_obj_set_group(ri0b, 1); cnc_conquer_obj_set_house(ri0b, pr); cnc_conquer_obj_set_class(ri0b, cnc_conquer_infantry_type_ptr(INFANTRY_E1)); cnc_conquer_obj_set_coord(ri0b, coord); cnc_conquer_obj_set_selected(ri0b, 1);
        cnc_conquer_obj_set_group(ri1b, 0); cnc_conquer_obj_set_house(ri1b, pr); cnc_conquer_obj_set_class(ri1b, cnc_conquer_infantry_type_ptr(INFANTRY_E1));
        cnc_conquer_obj_set_group(ra0b, 1); cnc_conquer_obj_set_house(ra0b, pr); cnc_conquer_obj_set_selected(ra0b, 1);
        cnc_conquer_units_set(0, ru0b); cnc_conquer_units_set(1, ru1b); cnc_conquer_units_set(2, ru2b);
        cnc_conquer_vessels_set(0, rv0b); cnc_conquer_vessels_set(1, rv1b);
        cnc_conquer_infantry_set(0, ri0b); cnc_conquer_infantry_set(1, ri1b);
        cnc_conquer_aircraft_set(0, ra0b);
        Handle_Team(0, 2);
        cnc_conquer_handle_team(0, 2);
        CHECK_EQ(u0b->Group, 0, "Team2 u0 group cpp");
        CHECK_EQ(cnc_conquer_obj_get_group(ru0b), 0, "Team2 u0 group rs");
        CHECK_EQ(u2b->Group, 0xFF, "Team2 u2 cleared cpp");
        CHECK_EQ(cnc_conquer_obj_get_group(ru2b), 0xFF, "Team2 u2 cleared rs");
        CHECK_EQ(v1b->Group, -1, "Team2 v1 vessel quirk cpp");
        CHECK_EQ(cnc_conquer_obj_get_group(rv1b), -1, "Team2 v1 vessel quirk rs");
        CHECK_EQ(i1b->Group, 0xFF, "Team2 i1 cleared cpp");
        CHECK_EQ(cnc_conquer_obj_get_group(ri1b), 0xFF, "Team2 i1 cleared rs");
        CHECK_EQ((int)TeamFormData[HOUSE_SPAIN].TeamMaxSpeed[0], (int)MPH_MEDIUM, "Team2 maxspeed cpp");
        CHECK_EQ(cnc_conquer_teamform_get_maxspeed(HOUSE_SPAIN, 0), (int)MPH_MEDIUM, "Team2 maxspeed rs");
        CHECK_EQ((int)TeamFormData[HOUSE_SPAIN].TeamSpeed[0], (int)SPEED_WHEEL, "Team2 speed cpp");
        CHECK_EQ(cnc_conquer_teamform_get_speed(HOUSE_SPAIN, 0), (int)SPEED_WHEEL, "Team2 speed rs");
        CHECK_EQ(u0b->XFormOffset, (int)0x80000000, "Team2 u0 xform cpp");
        CHECK_EQ(cnc_conquer_obj_get_xform(ru0b), (int)0x80000000, "Team2 u0 xform rs");
        CHECK_EQ(i0b->XFormOffset, (int)0x80000000, "Team2 i0 xform cpp");
        CHECK_EQ(cnc_conquer_obj_get_xform(ri0b), (int)0x80000000, "Team2 i0 xform rs");
        CHECK_EQ(v0b->XFormOffset, 0, "Team2 v0 xform cpp");
        CHECK_EQ(cnc_conquer_obj_get_xform(rv0b), 0, "Team2 v0 xform rs");
        CHECK_REC(R_MARK, CNC_Rec_Mark, "Team2 mark rec");
        CHECK_EQ(CNC_Rec_Mark, 5, "Team2 mark count");
    }

    // --- Handle_View ---
    {
        reset_both();
        COORDINATE tac = XY_Coord(1000, 2000);
        Map.TacticalCoord = tac;
        cnc_conquer_map_set_tactical(tac);
        Handle_View(2, 1);
        cnc_conquer_handle_view(2, 1);
        CHECK_EQ((long long)Scen.Views[2], (long long)cnc_conquer_scen_get_view(2), "View store eq");
        long long expect_view = (long long)Coord_Cell(tac) + (MAP_CELL_W * 4 * RESFACTOR) + (5 * RESFACTOR);
        CHECK_EQ((long long)Scen.Views[2], expect_view, "View store cpp expect");
        CHECK_EQ((long long)cnc_conquer_scen_get_view(2), expect_view, "View store rs expect");
        Handle_View(2, 0);
        cnc_conquer_handle_view(2, 0);
        CHECK_EQ((long long)Map.TacticalCoord, (long long)cnc_conquer_map_get_tactical(), "View restore tac eq");
        CHECK_REC(R_SETTACT, CNC_Rec_SetTactical, "View restore rec");
        CHECK_REC(R_FLAGREDRAW, CNC_Rec_FlagRedraw, "View restore redraw rec");
        COORDINATE before = Scen.Views[2];
        Handle_View(9, 1);
        cnc_conquer_handle_view(9, 1);
        CHECK_EQ((long long)Scen.Views[2], (long long)before, "View oob cpp");
        CHECK_EQ((long long)cnc_conquer_scen_get_view(2), (long long)before, "View oob rs");
    }

    // --- Keyboard_Process ---
    {
        reset_both();
        KeyNumType in1 = KN_NONE;
        Keyboard_Process(in1);
        int in1r = KN_NONE;
        cnc_conquer_keyboard_process(&in1r);
        CHECK_EQ((int)in1, KN_NONE, "Keys none cpp");
        CHECK_EQ(in1r, KN_NONE, "Keys none rs");
        Options.KeyNext = KN_ESC;
        cnc_conquer_options_set_key(0, KN_ESC);
        KeyNumType in2 = KN_ESC;
        Keyboard_Process(in2);
        int in2r = KN_ESC;
        cnc_conquer_keyboard_process(&in2r);
        CHECK_EQ((int)in2, KN_NONE, "Keys next cpp");
        CHECK_EQ(in2r, KN_NONE, "Keys next rs");
        CHECK_REC(R_PREVNEXT, CNC_Rec_PrevNext, "Keys next rec");
        CHECK_EQ(CNC_Rec_PrevNext, 1, "Keys next rec count");

        reset_both();
        Options.KeyHome1 = KN_HOME;
        Options.KeyBase = KN_ESC;
        cnc_conquer_options_set_key(5, KN_HOME);
        cnc_conquer_options_set_key(7, KN_ESC);
        KeyNumType in3 = KN_HOME;
        Keyboard_Process(in3);
        int in3r = KN_HOME;
        cnc_conquer_keyboard_process(&in3r);
        CHECK_EQ((int)in3, (int)KN_ESC, "Keys home->base cpp");
        CHECK_EQ(in3r, (int)KN_ESC, "Keys home->base rs");

        reset_both();
        HouseClass *ph = mk_house_cpp(HOUSE_SPAIN, true); PlayerPtr = ph;
        void *pr = mk_house_rs(HOUSE_SPAIN, true); cnc_conquer_set_player_ptr(pr);
        UnitClass *u = new UnitClass(); u->Group = 0; u->House = ph;
        CNC_Conquer_Units_Set(0, u);
        void *ru = cnc_conquer_obj_new(2);
        cnc_conquer_obj_set_group(ru, 0); cnc_conquer_obj_set_house(ru, pr);
        cnc_conquer_units_set(0, ru);
        KeyNumType in4 = KN_1;
        Keyboard_Process(in4);
        int in4r = KN_1;
        cnc_conquer_keyboard_process(&in4r);
        CHECK_EQ((int)in4, KN_NONE, "Keys team1 input cpp");
        CHECK_EQ(in4r, KN_NONE, "Keys team1 input rs");
        CHECK(u->Is_Selected_By_Player(), "Keys team1 selected cpp");
        CHECK(cnc_conquer_obj_get_selected(ru), "Keys team1 selected rs");
    }

    // --- Color_Cycle (once; static timers) ---
    {
        reset_both();
        Options.IsPaletteScroll = true;
        cnc_conquer_options_set(1, 0);
        GamePalette[WHITE] = RGBClass(255, 255, 255);
        cnc_conquer_palette_set(0, WHITE, 255, 255, 255);
        for (int i = CYCLE_COLOR_START; i < CYCLE_COLOR_START + CYCLE_COLOR_COUNT; i++) {
            InGamePalette[i] = RGBClass((i * 10) & 0xFF, (i * 10) & 0xFF, (i * 10) & 0xFF);
            cnc_conquer_palette_set(1, i, (i * 10) & 0xFF, (i * 10) & 0xFF, (i * 10) & 0xFF);
        }
        unsigned char old96 = InGamePalette[CYCLE_COLOR_START].R;
        Color_Cycle();
        cnc_conquer_color_cycle();
        CHECK_REC(R_PALETTESET, CNC_Rec_PaletteSet, "ColorCycle pal rec");
        CHECK_EQ(CNC_Rec_PaletteSet, 1, "ColorCycle pal count");
        auto packed = [](RGBClass const &c) { return (int)c.R | ((int)c.G << 8) | ((int)c.B << 16); };
        CHECK_EQ(packed(InGamePalette[CC_PULSE_COLOR]), cnc_conquer_palette_get(1, CC_PULSE_COLOR), "ColorCycle pulse eq");
        CHECK_EQ(packed(InGamePalette[CC_PULSE_COLOR]), 235 | (235 << 8) | (235 << 16), "ColorCycle pulse expect cpp");
        CHECK_EQ(cnc_conquer_palette_get(1, CC_PULSE_COLOR), 235 | (235 << 8) | (235 << 16), "ColorCycle pulse expect rs");
        CHECK_EQ(packed(InGamePalette[CC_EMBER_COLOR]), cnc_conquer_palette_get(1, CC_EMBER_COLOR), "ColorCycle ember eq");
        CHECK_EQ(packed(InGamePalette[CC_EMBER_COLOR]), 235 | (73 << 8) | (73 << 16), "ColorCycle ember expect cpp");
        CHECK_EQ(cnc_conquer_palette_get(1, CC_EMBER_COLOR), 235 | (73 << 8) | (73 << 16), "ColorCycle ember expect rs");
        CHECK_EQ(packed(InGamePalette[CYCLE_COLOR_START]), cnc_conquer_palette_get(1, CYCLE_COLOR_START), "ColorCycle rot eq");
        CHECK_EQ(InGamePalette[CYCLE_COLOR_START].R, (CYCLE_COLOR_START + CYCLE_COLOR_COUNT - 1) * 10 & 0xFF, "ColorCycle rot expect cpp");
        CHECK_EQ(InGamePalette[CYCLE_COLOR_START + 1].R, old96, "ColorCycle rot2 cpp");
        CHECK_EQ(cnc_conquer_palette_get(1, CYCLE_COLOR_START), packed(InGamePalette[CYCLE_COLOR_START]), "ColorCycle rot rs");
    }

    // --- Force_CD_Available (once sequence; static _last) ---
    {
        reset_both();
        CHECK(Force_CD_Available(1), "ForceCD cpp ret");
        CHECK(cnc_conquer_force_cd_available(1), "ForceCD rs ret");
        CHECK_REC(R_THEMESTOP, CNC_Rec_ThemeStop, "ForceCD stop1 rec");
        CHECK_EQ(CNC_Rec_ThemeStop, 1, "ForceCD stop1 count");
        CHECK(MainMix != NULL && MoviesMix != NULL && GeneralMix != NULL && ScoreMix != NULL, "ForceCD mixes cpp");
        Force_CD_Available(1);
        cnc_conquer_force_cd_available(1);
        CHECK_EQ(CNC_Rec_ThemeStop, 1, "ForceCD same cd cpp");
        CHECK_EQ(cnc_conquer_rec_get(R_THEMESTOP), 1, "ForceCD same cd rs");
        Force_CD_Available(ALWAYS_RELOAD_CD);
        cnc_conquer_force_cd_available(ALWAYS_RELOAD_CD);
        CHECK_EQ(CNC_Rec_ThemeStop, 2, "ForceCD reload cpp");
        CHECK_EQ(cnc_conquer_rec_get(R_THEMESTOP), 2, "ForceCD reload rs");
        Force_CD_Available(2);
        cnc_conquer_force_cd_available(2);
        CHECK_EQ(CNC_Rec_ThemeStop, 3, "ForceCD cd2 cpp");
        CHECK_EQ(cnc_conquer_rec_get(R_THEMESTOP), 3, "ForceCD cd2 rs");
    }

    // --- Shake_The_Screen ---
    {
        reset_both();
        HouseClass *h0 = &CNC_HouseTable[HOUSE_SPAIN];
        HouseClass *h1 = &CNC_HouseTable[HOUSE_GREECE];
        HouseClass *h2 = &CNC_HouseTable[HOUSE_USSR];
        h0->IsActive = true; h0->IsHuman = true;
        h1->IsActive = true; h1->IsHuman = false;
        h2->IsActive = false; h2->IsHuman = true;
        void *r0 = cnc_conquer_house_table_ptr(HOUSE_SPAIN);
        void *r1 = cnc_conquer_house_table_ptr(HOUSE_GREECE);
        void *r2 = cnc_conquer_house_table_ptr(HOUSE_USSR);
        cnc_conquer_house_set_flags(r0, 0, 0, 1, 1, 0, 0);
        cnc_conquer_house_set_flags(r1, 0, 0, 1, 0, 0, 0);
        cnc_conquer_house_set_flags(r2, 0, 0, 0, 1, 0, 0);
        Shake_The_Screen(5, HOUSE_NONE);
        cnc_conquer_shake_screen(5, HOUSE_NONE);
        CHECK_EQ(h0->ScreenShakeTime.Value, 10, "Shake h0 cpp");
        CHECK_EQ(cnc_conquer_house_get_shake(r0), 10, "Shake h0 rs");
        CHECK_EQ(h1->ScreenShakeTime.Value, 0, "Shake h1 cpp");
        CHECK_EQ(cnc_conquer_house_get_shake(r1), 0, "Shake h1 rs");
        CHECK_EQ(h2->ScreenShakeTime.Value, 0, "Shake h2 cpp");
        CHECK_EQ(cnc_conquer_house_get_shake(r2), 0, "Shake h2 rs");
        Shake_The_Screen(3, HOUSE_SPAIN);
        cnc_conquer_shake_screen(3, HOUSE_SPAIN);
        CHECK_EQ(h0->ScreenShakeTime.Value, 16, "Shake h0b cpp");
        CHECK_EQ(cnc_conquer_house_get_shake(r0), 16, "Shake h0b rs");
    }

    // --- Main_Game + Toggle_Formation ---
    {
        reset_both();
        CNC_InitGame_Result = 1; CNC_SelectGame_Count = 0;
        cnc_conquer_set_init_game_result(1); cnc_conquer_set_select_game_count(0);
        Main_Game(0, NULL);
        cnc_conquer_main_game(0, NULL);
        CHECK(true, "MainGame init-ok select-none survived");
        CNC_InitGame_Result = 0;
        cnc_conquer_set_init_game_result(0);
        Main_Game(0, NULL);
        cnc_conquer_main_game(0, NULL);
        CHECK(true, "MainGame init-fail survived");
        CNC_InitGame_Result = 1;
        cnc_conquer_set_init_game_result(1);
        Toggle_Formation();
        cnc_conquer_toggle_formation();
        CHECK(true, "ToggleFormation survived");
    }

    std::printf("conquer_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
