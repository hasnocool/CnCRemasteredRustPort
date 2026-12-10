// Differential test: CONQUER from TIBERIANDAWN/CONQUER.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/conquer_td -isystem cpp/win32shim \
//   cpp/harness/conquer_td_diff.cpp cpp/extracted/conquer_td/conquer_td.cpp \
//   cpp/extracted/conquer_td/conquer_tdstub.cpp \
//   rust/target/release/libcnc_conquer_td.a -lpthread -ldl -lm -o /tmp/cnc_conquer_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include "conquer_td.h"

void Main_Game(int argc, char *argv[]);
void Keyboard_Process(KeyNumType &input);
bool Color_Cycle(void);
char const *Language_Name(char const *basename);
SourceType Source_From_Name(char const *name);
char const *Name_From_Source(SourceType source);
TheaterType Theater_From_Name(char const *name);
FacingType KN_To_Facing(int input);
void Play_Movie(char const * name, ThemeType theme, bool clrscrn);
char const * Fading_Table_Name(char const * base, TheaterType theater);
void const * Get_Radar_Icon(void const * shapefile, int shapenum, int frames, int zoomfactor);
void CC_Draw_Shape(ObjectClass *object, void const * shapefile, int shapenum, int x, int y, WindowNumberType window, ShapeFlags_Type flags, void const * fadingdata, void const * ghostdata, int scale, int width, int height);
void CC_Draw_Line(int x, int y, int x1, int y1, unsigned char color, int frame, WindowNumberType window);
void CC_Texture_Fill(void const *shapefile, int shapenum, int xpos, int ypos, int width, int height);
TechnoTypeClass const * Fetch_Techno_Type(RTTIType type, int id);
void Trap_Object(void);
int Get_CD_Index(int cd_drive, int timeout);
bool Force_CD_Available(int cd);
unsigned long Disk_Space_Available(void);
void const * Hires_Retrieve(char *name);
int Get_Resolution_Factor(void);
void Blit_Hid_Page_To_Seen_Buff(void);
long MixFileHandler(void **vqa, long action, void *buffer, long nbytes);
void Validate_Error(char *name);
void Shake_The_Screen(int shakes, HousesType house);
int Load_Interpolated_Palettes(char const *filename, BOOL add);
void Rebuild_Interpolated_Palette(unsigned char *interpal);

extern int CNC_InitGame_Result;
extern int CNC_SelectGame_Count;
extern int PalettesRead;
extern int CNC_Rec_Select, CNC_Rec_Unselect, CNC_Rec_CenterMap, CNC_Rec_FlagRedraw;
extern int CNC_Rec_OutListAdd, CNC_Rec_HelpText, CNC_Rec_ThemeStop, CNC_Rec_ThemeAI;
extern int CNC_Rec_QueueAI, CNC_Rec_SpeakAI, CNC_Rec_RecordWrite, CNC_Rec_RecordRead;
extern int CNC_Rec_PlayMovieGlyphX, CNC_Rec_DLLDraw, CNC_Rec_GlyphDebug, CNC_Rec_MouseErase;
extern int CNC_Rec_SetTactical, CNC_Rec_PrevNext, CNC_Rec_PaletteSet, CNC_Rec_FadePalette;
extern int CNC_Rec_Blit, CNC_Rec_TextureFill, CNC_Rec_DrawLine, CNC_Rec_CCDebug;
extern int CNC_Rec_ShutdownNetwork, CNC_Rec_UninitGame, CNC_Rec_FreeScen;

extern "C" {
void cnc_conquer_td_init(void);
int cnc_conquer_td_rec_get(int);
void cnc_conquer_td_rec_reset(void);
int cnc_conquer_td_kn_to_facing(int);
int cnc_conquer_td_kn_to_vk(int);
int cnc_conquer_td_source_from_name(const char *);
const char *cnc_conquer_td_name_from_source(int);
int cnc_conquer_td_theater_from_name(const char *);
const char *cnc_conquer_td_language_name(const char *);
const char *cnc_conquer_td_fading_table_name(const char *, int);
const void *cnc_conquer_td_fetch_techno_type(int, int);
unsigned long cnc_conquer_td_disk_space_available(void);
int cnc_conquer_td_get_cd_index(int, int);
int cnc_conquer_td_force_cd_available(int);
void cnc_conquer_td_shake_screen(int, int);
void cnc_conquer_td_play_movie_named(const char *, int, int);
void cnc_conquer_td_unselect_all(void);
void cnc_conquer_td_unselect_all_except(void *);
void cnc_conquer_td_handle_team(int, int);
void cnc_conquer_td_handle_view(int, int);
void cnc_conquer_td_keyboard_process(int *);
int cnc_conquer_td_color_cycle(void);
void cnc_conquer_td_main_game(int, char **);
void cnc_conquer_td_rebuild_palette(unsigned char *);
int cnc_conquer_td_load_palettes(const char *, int);
void cnc_conquer_td_free_palettes(void);
const void *cnc_conquer_td_hires_retrieve(char *);
int cnc_conquer_td_get_resolution_factor(void);
void cnc_conquer_td_blit_hid_page(void);
void cnc_conquer_td_validate_error(char *);
long long cnc_conquer_td_mixfile_handler(void *, long long, void *, long long);
void cnc_conquer_td_trap_object(void);
const void *cnc_conquer_td_get_radar_icon(const void *, int, int, int);
void cnc_conquer_td_cc_draw_virtual(void *, const void *, int, int, int, int, int, int, int);
void cnc_conquer_td_cc_draw_line_virtual(int, int, int, int, int, int);
void cnc_conquer_td_cc_texture_fill(const void *, int, int, int, int, int);
int cnc_conquer_td_palettes_read(void);
void cnc_conquer_td_set_game_to_play(int);
void cnc_conquer_td_messages_set(int, int, int);
void cnc_conquer_td_recordfile_set_available(int);
void cnc_conquer_td_options_set_game_speed(int);
void cnc_conquer_td_map_set_tactical(unsigned long);
unsigned long cnc_conquer_td_map_get_tactical(void);
void cnc_conquer_td_views_set(int, unsigned long);
unsigned long cnc_conquer_td_views_get(int);
void cnc_conquer_td_set_player_ptr(void *);
void cnc_conquer_td_set_allow_voice(int);
int cnc_conquer_td_get_allow_voice(void);
void cnc_conquer_td_set_init_game_result(int);
void cnc_conquer_td_set_select_game_count(int);
void cnc_conquer_td_frame_set(unsigned long);
void cnc_conquer_td_debug_set(int, int, int);
void cnc_conquer_td_sample_special_set(int, int);
void cnc_conquer_td_seen_width_set(int);
void cnc_conquer_td_palette_byte_set(int, int, int);
int cnc_conquer_td_palette_byte_get(int, int);
void cnc_conquer_td_trap_set(int, unsigned long, void *);
void *cnc_conquer_td_trap_get(int);
int cnc_conquer_td_trap_type_get(void);
void *cnc_conquer_td_obj_new(int);
void cnc_conquer_td_obj_set_group(void *, int);
int cnc_conquer_td_obj_get_group(const void *);
void cnc_conquer_td_obj_set_target(void *, long long);
void cnc_conquer_td_obj_set_coord(void *, unsigned long);
void cnc_conquer_td_obj_set_house(void *, void *);
void cnc_conquer_td_obj_set_class(void *, void *);
void cnc_conquer_td_obj_set_inlimbo(void *, int);
void cnc_conquer_td_obj_set_selected(void *, int);
int cnc_conquer_td_obj_get_selected(const void *);
void cnc_conquer_td_obj_set_rtti(void *, int);
void *cnc_conquer_td_house_new(void);
void *cnc_conquer_td_house_type_new(int);
void cnc_conquer_td_house_set_class(void *, void *);
void cnc_conquer_td_house_set_flags(void *, int, int, int, int);
int cnc_conquer_td_house_get_shake(const void *);
void *cnc_conquer_td_house_table_ptr(int);
void *cnc_conquer_td_unit_type_ptr(int);
void *cnc_conquer_td_building_type_ptr(int);
void *cnc_conquer_td_infantry_type_ptr(int);
void *cnc_conquer_td_aircraft_type_ptr(int);
int cnc_conquer_td_techno_get_itype(const void *);
int cnc_conquer_td_techno_get_rtti(const void *);
void cnc_conquer_td_units_set(int, void *);
void cnc_conquer_td_infantry_set(int, void *);
void cnc_conquer_td_aircraft_set(int, void *);
void cnc_conquer_td_buildings_set(int, void *);
void cnc_conquer_td_anims_set(int, void *);
void cnc_conquer_td_bullets_set(int, void *);
void cnc_conquer_td_heap_clear_all(void);
void cnc_conquer_td_current_add(void *);
void cnc_conquer_td_current_clear(void);
int cnc_conquer_td_current_count(void);
void cnc_conquer_td_outlist_clear(void);
int cnc_conquer_td_outlist_count(void);
void cnc_conquer_td_outlist_get(int, int *, long long *, int *, int *);
}

static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
#define CHECK_EQ(a, b, msg) do { long long _a = (long long)(a), _b = (long long)(b); checks++; if (_a != _b) { failures++; std::printf("FAIL %s:%d %s cpp=%lld rs=%lld\n", __FILE__, __LINE__, msg, _a, _b); } } while (0)
#define CHECK_REC(idx, cppvar, msg) CHECK_EQ(cppvar, cnc_conquer_td_rec_get(idx), msg)

enum { R_SELECT=0, R_UNSELECT=1, R_CENTERMAP=2, R_FLAGREDRAW=3, R_OUTLISTADD=4, R_HELPTEXT=5,
       R_THEMESTOP=6, R_THEMEAI=7, R_QUEUEAI=8, R_SPEAKAI=9, R_RECWRITE=10, R_RECREAD=11,
       R_PLAYMOVIE=12, R_DLLDRAW=13, R_GLYPH=14, R_MOUSE=15, R_SETTACT=16, R_PREVNEXT=17,
       R_PALETTESET=18, R_FADEPALETTE=19, R_BLIT=20, R_TEXTUREFILL=21, R_DRAWLINE=22,
       R_CCDDEBUG=23, R_SHUTDOWNNET=24, R_UNINITGAME=25, R_FREESCEN=26 };

static void reset_both(void) {
    CNC_ConquerTD_RecReset();
    Units.ActiveCount = Infantry.ActiveCount = Aircraft.ActiveCount = 0;
    Buildings.ActiveCount = Anims.ActiveCount = Bullets.ActiveCount = 0;
    CNC_ConquerTD_Current_Clear();
    CNC_ConquerTD_OutList_Clear();
    Messages = MessageClass();
    RecordFile = CCFileClass();
    Map = DisplayClass();
    Options = OptionsClass();
    PlayerPtr = NULL;
    AllowVoice = true;
    GameToPlay = GAME_NORMAL;
    PlaybackGame = RecordGame = SuperRecord = false;
    std::memset(GamePalette, 0, sizeof(GamePalette));
    std::memset(BlackPalette, 0, sizeof(BlackPalette));
    std::memset(Views, 0, sizeof(Views));
    TrapObject.Ptr = TrapPtrStruct();
    TrapObjType = RTTI_NONE;
    TrapCoord = 0;
    TrapThis = NULL;
    SeenBuff.W = 320;
    cnc_conquer_td_rec_reset();
    cnc_conquer_td_heap_clear_all();
    cnc_conquer_td_current_clear();
    cnc_conquer_td_outlist_clear();
    cnc_conquer_td_messages_set(0, 0, 0);
    cnc_conquer_td_recordfile_set_available(0);
    cnc_conquer_td_options_set_game_speed(0);
    cnc_conquer_td_map_set_tactical(0);
    for (int i = 0; i < 4; i++) cnc_conquer_td_views_set(i, 0);
    cnc_conquer_td_set_player_ptr(NULL);
    cnc_conquer_td_set_allow_voice(1);
    cnc_conquer_td_set_game_to_play(GAME_NORMAL);
    cnc_conquer_td_seen_width_set(320);
    for (int i = 0; i < 768; i++) { cnc_conquer_td_palette_byte_set(0, i, 0); cnc_conquer_td_palette_byte_set(1, i, 0); }
    cnc_conquer_td_trap_set(RTTI_NONE, 0, NULL);
}

static HouseClass *mk_house_cpp(HousesType ht) {
    HouseClass *h = new HouseClass();
    HouseTypeClass *t = new HouseTypeClass();
    t->House = ht;
    h->Class = t;
    return h;
}
static void *mk_house_rs(HousesType ht) {
    void *h = cnc_conquer_td_house_new();
    void *t = cnc_conquer_td_house_type_new((int)ht);
    cnc_conquer_td_house_set_class(h, t);
    return h;
}

int main(void) {
    CNC_ConquerTD_TablesInit();
    cnc_conquer_td_init();
    SeenBuff.W = 320;
    cnc_conquer_td_seen_width_set(320);

    // --- pure functions ---
    {
        struct F { int in; FacingType want; };
        F cases[] = {{KN_LEFT, FACING_W}, {KN_RIGHT, FACING_E}, {KN_UP, FACING_N}, {KN_DOWN, FACING_S},
                     {KN_UPLEFT, FACING_NW}, {KN_UPRIGHT, FACING_NE}, {KN_DOWNLEFT, FACING_SW},
                     {KN_DOWNRIGHT, FACING_SE}, {KN_NONE, FACING_NONE}, {KN_ESC, FACING_NONE}};
        for (auto &c : cases) {
            CHECK_EQ((int)KN_To_Facing(c.in), (int)c.want, "KN_To_Facing cpp");
            CHECK_EQ(cnc_conquer_td_kn_to_facing(c.in), (int)c.want, "KN_To_Facing rs");
        }
        CHECK_EQ(KN_To_VK(KN_LEFT), VK_LEFT, "KN_To_VK left cpp");
        CHECK_EQ(cnc_conquer_td_kn_to_vk(KN_LEFT), VK_LEFT, "KN_To_VK left rs");
        CHECK_EQ(KN_To_VK(KN_F1), VK_F1, "KN_To_VK f1 cpp");
        CHECK_EQ(cnc_conquer_td_kn_to_vk(KN_F1), VK_F1, "KN_To_VK f1 rs");
        CHECK_EQ(KN_To_VK(KN_N), VK_N, "KN_To_VK n cpp");
        CHECK_EQ(cnc_conquer_td_kn_to_vk(KN_N), VK_N, "KN_To_VK n rs");
        CHECK_EQ(KN_To_VK(KN_1), VK_1, "KN_To_VK 1 cpp");
        CHECK_EQ(cnc_conquer_td_kn_to_vk(KN_1), VK_1, "KN_To_VK 1 rs");
        CHECK_EQ(KN_To_VK(KN_LEFT | WWKEY_RLS_BIT), VK_NONE, "KN_To_VK rls cpp");
        CHECK_EQ(cnc_conquer_td_kn_to_vk(KN_LEFT | WWKEY_RLS_BIT), VK_NONE, "KN_To_VK rls rs");
    }
    {
        const char *names[] = {"North", "East", "South", "West", "Shipping", "Beach",
                               "Air", "Visible", "EnemyBase", "HomeBase", "Ocean"};
        for (int i = 0; i < SOURCE_COUNT; i++) {
            CHECK_EQ((int)Source_From_Name(names[i]), i, "Source_From_Name cpp");
            CHECK_EQ(cnc_conquer_td_source_from_name(names[i]), i, "Source_From_Name rs");
            CHECK(std::strcmp(Name_From_Source((SourceType)i), names[i]) == 0, "Name_From_Source cpp");
            CHECK(std::strcmp(cnc_conquer_td_name_from_source(i), names[i]) == 0, "Name_From_Source rs");
        }
        CHECK_EQ((int)Source_From_Name(NULL), (int)SOURCE_NONE, "Source null cpp");
        CHECK_EQ(cnc_conquer_td_source_from_name(NULL), (int)SOURCE_NONE, "Source null rs");
        CHECK_EQ((int)Source_From_Name("Bogus"), (int)SOURCE_NONE, "Source bogus cpp");
        CHECK_EQ(cnc_conquer_td_source_from_name("Bogus"), (int)SOURCE_NONE, "Source bogus rs");
        CHECK(std::strcmp(Name_From_Source(SOURCE_NONE), "None") == 0, "Name none cpp");
        CHECK(std::strcmp(cnc_conquer_td_name_from_source(SOURCE_NONE), "None") == 0, "Name none rs");
        CHECK(std::strcmp(Name_From_Source(SOURCE_COUNT), "None") == 0, "Name count cpp");
        CHECK(std::strcmp(cnc_conquer_td_name_from_source(SOURCE_COUNT), "None") == 0, "Name count rs");
        CHECK_EQ((int)Theater_From_Name("DESERT"), (int)THEATER_DESERT, "Theater desert cpp");
        CHECK_EQ(cnc_conquer_td_theater_from_name("DESERT"), (int)THEATER_DESERT, "Theater desert rs");
        CHECK_EQ((int)Theater_From_Name("TEMPERATE"), (int)THEATER_TEMPERATE, "Theater temp cpp");
        CHECK_EQ(cnc_conquer_td_theater_from_name("TEMPERATE"), (int)THEATER_TEMPERATE, "Theater temp rs");
        CHECK_EQ((int)Theater_From_Name("winter"), (int)THEATER_WINTER, "Theater winter cpp");
        CHECK_EQ(cnc_conquer_td_theater_from_name("winter"), (int)THEATER_WINTER, "Theater winter rs");
        CHECK_EQ((int)Theater_From_Name(NULL), (int)THEATER_NONE, "Theater null cpp");
        CHECK_EQ(cnc_conquer_td_theater_from_name(NULL), (int)THEATER_NONE, "Theater null rs");
        CHECK(std::strcmp(Language_Name("foo"), "foo.ENG") == 0, "Language cpp");
        CHECK(std::strcmp(cnc_conquer_td_language_name("foo"), "foo.ENG") == 0, "Language rs");
        CHECK(std::strcmp(Fading_Table_Name("base", THEATER_DESERT), "Dbase.MRF") == 0, "Fading desert cpp");
        CHECK(std::strcmp(cnc_conquer_td_fading_table_name("base", THEATER_DESERT), "Dbase.MRF") == 0, "Fading desert rs");
        CHECK(std::strcmp(Fading_Table_Name("base", THEATER_TEMPERATE), "Tbase.MRF") == 0, "Fading temp cpp");
        CHECK(std::strcmp(cnc_conquer_td_fading_table_name("base", THEATER_TEMPERATE), "Tbase.MRF") == 0, "Fading temp rs");
        CHECK(std::strcmp(Fading_Table_Name("base", THEATER_WINTER), "Wbase.MRF") == 0, "Fading winter cpp");
        CHECK(std::strcmp(cnc_conquer_td_fading_table_name("base", THEATER_WINTER), "Wbase.MRF") == 0, "Fading winter rs");
    }
    {
        struct FT { RTTIType t; int id; int itype; int rtti; };
        FT cases[] = {{RTTI_UNITTYPE, UNIT_MCV, UNIT_MCV, RTTI_UNITTYPE},
                      {RTTI_BUILDING, STRUCT_CONST, STRUCT_CONST, RTTI_BUILDINGTYPE},
                      {RTTI_INFANTRYTYPE, INFANTRY_E1, INFANTRY_E1, RTTI_INFANTRYTYPE},
                      {RTTI_AIRCRAFT, AIRCRAFT_ORCA, AIRCRAFT_ORCA, RTTI_AIRCRAFTTYPE}};
        for (auto &c : cases) {
            TechnoTypeClass const *p = Fetch_Techno_Type(c.t, c.id);
            CHECK(p != NULL, "Fetch cpp nonnull");
            if (p) { CHECK_EQ(p->IType, c.itype, "Fetch cpp itype"); CHECK_EQ((int)p->IRTTI, c.rtti, "Fetch cpp rtti"); }
            const void *q = cnc_conquer_td_fetch_techno_type((int)c.t, c.id);
            CHECK(q != NULL, "Fetch rs nonnull");
            if (q) { CHECK_EQ(cnc_conquer_td_techno_get_itype(q), c.itype, "Fetch rs itype"); CHECK_EQ(cnc_conquer_td_techno_get_rtti(q), c.rtti, "Fetch rs rtti"); }
        }
        CHECK(Fetch_Techno_Type(RTTI_TERRAIN, 0) == NULL, "Fetch terrain null cpp");
        CHECK(cnc_conquer_td_fetch_techno_type(RTTI_TERRAIN, 0) == NULL, "Fetch terrain null rs");
        CHECK(Fetch_Techno_Type(RTTI_NONE, 0) == NULL, "Fetch none cpp");
        CHECK(cnc_conquer_td_fetch_techno_type(RTTI_NONE, 0) == NULL, "Fetch none rs");
        CHECK_EQ(Disk_Space_Available(), 0x7fffffffUL, "Disk cpp");
        CHECK_EQ(cnc_conquer_td_disk_space_available(), 0x7fffffffUL, "Disk rs");
        CHECK_EQ(Get_CD_Index(25, 3), -1, "GetCD cpp");
        CHECK_EQ(cnc_conquer_td_get_cd_index(25, 3), -1, "GetCD rs");
        static unsigned char buf_cpp[65536], buf_rs[65536];
        std::memset(buf_cpp, 0, sizeof(buf_cpp));
        std::memset(buf_rs, 0, sizeof(buf_rs));
        buf_cpp[256 * 5 + 3] = 77;
        buf_rs[256 * 5 + 3] = 77;
        Rebuild_Interpolated_Palette(buf_cpp);
        cnc_conquer_td_rebuild_palette(buf_rs);
        CHECK_EQ(buf_cpp[3 * 256 + 5], 77, "Rebuild cpp");
        CHECK_EQ(buf_rs[3 * 256 + 5], 77, "Rebuild rs");
        CHECK_EQ(Load_Interpolated_Palettes("nope.vqp", FALSE), 0, "LoadPal cpp");
        CHECK_EQ(cnc_conquer_td_load_palettes("nope.vqp", 0), 0, "LoadPal rs");
        CHECK_EQ(PalettesRead, TRUE, "PalettesRead cpp");
        CHECK_EQ(cnc_conquer_td_palettes_read(), TRUE, "PalettesRead rs");
        char nm[] = "nope";
        CHECK(Hires_Retrieve(nm) == NULL, "Hires cpp");
        CHECK(cnc_conquer_td_hires_retrieve(nm) == NULL, "Hires rs");
        CHECK_EQ(Get_Resolution_Factor(), 0, "ResFactor 320 cpp");
        CHECK_EQ(cnc_conquer_td_get_resolution_factor(), 0, "ResFactor 320 rs");
        SeenBuff.W = 640;
        cnc_conquer_td_seen_width_set(640);
        CHECK_EQ(Get_Resolution_Factor(), 1, "ResFactor 640 cpp");
        CHECK_EQ(cnc_conquer_td_get_resolution_factor(), 1, "ResFactor 640 rs");
        SeenBuff.W = 320;
        cnc_conquer_td_seen_width_set(320);
        CHECK_EQ(MixFileHandler(NULL, 0, NULL, 0), 0, "MixHandler cpp");
        CHECK_EQ(cnc_conquer_td_mixfile_handler(NULL, 0, NULL, 0), 0, "MixHandler rs");
        CHECK(Get_Radar_Icon(NULL, 0, -1, 1) == NULL, "RadarIcon cpp");
        CHECK(cnc_conquer_td_get_radar_icon(NULL, 0, -1, 1) == NULL, "RadarIcon rs");
    }

    // --- Play_Movie / draws / validate / blit ---
    {
        reset_both();
        Play_Movie("x", THEME_NONE, true);
        cnc_conquer_td_play_movie_named("x", THEME_NONE, 1);
        CHECK_REC(R_PLAYMOVIE, CNC_Rec_PlayMovieGlyphX, "PlayMovie x rec");
        Play_Movie("INTRO", THEME_NONE, true);
        cnc_conquer_td_play_movie_named("INTRO", THEME_NONE, 1);
        CHECK_REC(R_PLAYMOVIE, CNC_Rec_PlayMovieGlyphX, "PlayMovie named rec");
        CHECK_EQ(CNC_Rec_PlayMovieGlyphX, 1, "PlayMovie named count");
        ObjectClass *dummy = new ObjectClass();
        CC_Draw_Shape(dummy, (void const *)(uintptr_t)1, 3, 10, 20, WINDOW_VIRTUAL, SHAPE_NORMAL, NULL, NULL, 0x100, 0, 0);
        cnc_conquer_td_cc_draw_virtual(dummy, (void const *)(uintptr_t)1, 3, 10, 20, SHAPE_NORMAL, 0x100, 0, 0);
        CHECK_REC(R_DLLDRAW, CNC_Rec_DLLDraw, "CCDraw virtual rec");
        CHECK_EQ(CNC_Rec_DLLDraw, 1, "CCDraw virtual count");
        CC_Draw_Line(1, 2, 3, 4, 7, 9, WINDOW_VIRTUAL);
        cnc_conquer_td_cc_draw_line_virtual(1, 2, 3, 4, 7, 9);
        CHECK_REC(R_DLLDRAW, CNC_Rec_DLLDraw, "CCLine virtual rec");
        CHECK_EQ(CNC_Rec_DLLDraw, 2, "CCLine virtual count");
        CC_Texture_Fill((void const *)(uintptr_t)1, 3, 0, 0, 10, 10);
        cnc_conquer_td_cc_texture_fill((void const *)(uintptr_t)1, 3, 0, 0, 10, 10);
        CHECK_REC(R_TEXTUREFILL, CNC_Rec_TextureFill, "TextureFill rec");
        char vn[] = "obj";
        Validate_Error(vn);
        cnc_conquer_td_validate_error(vn);
        CHECK_REC(R_GLYPH, CNC_Rec_GlyphDebug, "Validate rec");
        CHECK_EQ(CNC_Rec_GlyphDebug, 2, "Validate glyph count");
        Blit_Hid_Page_To_Seen_Buff();
        cnc_conquer_td_blit_hid_page();
        CHECK_REC(R_BLIT, CNC_Rec_Blit, "Blit rec");
        CHECK_EQ(CNC_Rec_Blit, 1, "Blit count");
    }

    // --- Unselect_All / Except ---
    {
        reset_both();
        UnitClass *a = new UnitClass(), *b = new UnitClass(), *c = new UnitClass();
        a->IsSelected = b->IsSelected = c->IsSelected = true;
        CNC_ConquerTD_Current_Add(a); CNC_ConquerTD_Current_Add(b); CNC_ConquerTD_Current_Add(c);
        void *ra = cnc_conquer_td_obj_new(2), *rb = cnc_conquer_td_obj_new(2), *rc = cnc_conquer_td_obj_new(2);
        cnc_conquer_td_obj_set_selected(ra, 1); cnc_conquer_td_obj_set_selected(rb, 1); cnc_conquer_td_obj_set_selected(rc, 1);
        cnc_conquer_td_current_add(ra); cnc_conquer_td_current_add(rb); cnc_conquer_td_current_add(rc);
        Unselect_All();
        cnc_conquer_td_unselect_all();
        CHECK_EQ(CurrentObject.Count(), 0, "UnselectAll count cpp");
        CHECK_EQ(cnc_conquer_td_current_count(), 0, "UnselectAll count rs");
        CHECK_REC(R_UNSELECT, CNC_Rec_Unselect, "UnselectAll rec");
        CHECK_EQ(CNC_Rec_Unselect, 3, "UnselectAll rec count");

        reset_both();
        UnitClass *a2 = new UnitClass(), *b2 = new UnitClass(), *c2 = new UnitClass();
        a2->IsSelected = b2->IsSelected = c2->IsSelected = true;
        CNC_ConquerTD_Current_Add(a2); CNC_ConquerTD_Current_Add(b2); CNC_ConquerTD_Current_Add(c2);
        void *ra2 = cnc_conquer_td_obj_new(2), *rb2 = cnc_conquer_td_obj_new(2), *rc2 = cnc_conquer_td_obj_new(2);
        cnc_conquer_td_obj_set_selected(ra2, 1); cnc_conquer_td_obj_set_selected(rb2, 1); cnc_conquer_td_obj_set_selected(rc2, 1);
        cnc_conquer_td_current_add(ra2); cnc_conquer_td_current_add(rb2); cnc_conquer_td_current_add(rc2);
        Unselect_All_Except(b2);
        cnc_conquer_td_unselect_all_except(rb2);
        CHECK_EQ(CurrentObject.Count(), 1, "UnselectExcept count cpp");
        CHECK_EQ(cnc_conquer_td_current_count(), 1, "UnselectExcept count rs");
        CHECK(CurrentObject[0] == b2, "UnselectExcept keep cpp");
        CHECK(!cnc_conquer_td_obj_get_selected(ra2) && cnc_conquer_td_obj_get_selected(rb2) && !cnc_conquer_td_obj_get_selected(rc2), "UnselectExcept flags rs");
    }

    // --- Handle_Team TD ---
    {
        reset_both();
        HouseClass *ph = mk_house_cpp(HOUSE_GOOD);
        PlayerPtr = ph;
        void *pr = mk_house_rs(HOUSE_GOOD);
        cnc_conquer_td_set_player_ptr(pr);
        UnitClass *u0 = new UnitClass(); u0->Group = 0; u0->House = ph;
        InfantryClass *i0 = new InfantryClass(); i0->Group = 0; i0->House = ph;
        AircraftClass *a0 = new AircraftClass(); a0->Group = 0; a0->House = ph;
        CNC_ConquerTD_Units_Set(0, u0); CNC_ConquerTD_Infantry_Set(0, i0); CNC_ConquerTD_Aircraft_Set(0, a0);
        void *ru0 = cnc_conquer_td_obj_new(2), *ri0 = cnc_conquer_td_obj_new(3), *ra0 = cnc_conquer_td_obj_new(4);
        cnc_conquer_td_obj_set_group(ru0, 0); cnc_conquer_td_obj_set_house(ru0, pr);
        cnc_conquer_td_obj_set_group(ri0, 0); cnc_conquer_td_obj_set_house(ri0, pr);
        cnc_conquer_td_obj_set_group(ra0, 0); cnc_conquer_td_obj_set_house(ra0, pr);
        cnc_conquer_td_units_set(0, ru0); cnc_conquer_td_infantry_set(0, ri0); cnc_conquer_td_aircraft_set(0, ra0);
        Handle_Team(0, 0);
        cnc_conquer_td_handle_team(0, 0);
        CHECK(u0->Is_Selected_By_Player() && i0->Is_Selected_By_Player() && a0->Is_Selected_By_Player(), "Team0 selected cpp");
        CHECK(cnc_conquer_td_obj_get_selected(ru0) && cnc_conquer_td_obj_get_selected(ri0) && cnc_conquer_td_obj_get_selected(ra0), "Team0 selected rs");
        CHECK_REC(R_SELECT, CNC_Rec_Select, "Team0 select rec");
        CHECK_EQ(CNC_Rec_Select, 3, "Team0 select count");

        reset_both();
        ph = mk_house_cpp(HOUSE_GOOD); PlayerPtr = ph;
        pr = mk_house_rs(HOUSE_GOOD); cnc_conquer_td_set_player_ptr(pr);
        UnitClass *u0b = new UnitClass(); u0b->Group = 1; u0b->House = ph; u0b->IsSelected = true;
        UnitClass *u1b = new UnitClass(); u1b->Group = 0; u1b->House = ph;
        InfantryClass *i0b = new InfantryClass(); i0b->Group = 1; i0b->House = ph; i0b->IsSelected = true;
        InfantryClass *i1b = new InfantryClass(); i1b->Group = 0; i1b->House = ph;
        AircraftClass *a0b = new AircraftClass(); a0b->Group = 1; a0b->House = ph; a0b->IsSelected = true;
        AircraftClass *a1b = new AircraftClass(); a1b->Group = 0; a1b->House = ph;
        CNC_ConquerTD_Units_Set(0, u0b); CNC_ConquerTD_Units_Set(1, u1b);
        CNC_ConquerTD_Infantry_Set(0, i0b); CNC_ConquerTD_Infantry_Set(1, i1b);
        CNC_ConquerTD_Aircraft_Set(0, a0b); CNC_ConquerTD_Aircraft_Set(1, a1b);
        void *ru0b = cnc_conquer_td_obj_new(2), *ru1b = cnc_conquer_td_obj_new(2);
        void *ri0b = cnc_conquer_td_obj_new(3), *ri1b = cnc_conquer_td_obj_new(3);
        void *ra0b = cnc_conquer_td_obj_new(4), *ra1b = cnc_conquer_td_obj_new(4);
        cnc_conquer_td_obj_set_group(ru0b, 1); cnc_conquer_td_obj_set_house(ru0b, pr); cnc_conquer_td_obj_set_selected(ru0b, 1);
        cnc_conquer_td_obj_set_group(ru1b, 0); cnc_conquer_td_obj_set_house(ru1b, pr);
        cnc_conquer_td_obj_set_group(ri0b, 1); cnc_conquer_td_obj_set_house(ri0b, pr); cnc_conquer_td_obj_set_selected(ri0b, 1);
        cnc_conquer_td_obj_set_group(ri1b, 0); cnc_conquer_td_obj_set_house(ri1b, pr);
        cnc_conquer_td_obj_set_group(ra0b, 1); cnc_conquer_td_obj_set_house(ra0b, pr); cnc_conquer_td_obj_set_selected(ra0b, 1);
        cnc_conquer_td_obj_set_group(ra1b, 0); cnc_conquer_td_obj_set_house(ra1b, pr);
        cnc_conquer_td_units_set(0, ru0b); cnc_conquer_td_units_set(1, ru1b);
        cnc_conquer_td_infantry_set(0, ri0b); cnc_conquer_td_infantry_set(1, ri1b);
        cnc_conquer_td_aircraft_set(0, ra0b); cnc_conquer_td_aircraft_set(1, ra1b);
        Handle_Team(0, 2);
        cnc_conquer_td_handle_team(0, 2);
        CHECK_EQ(u0b->Group, 0, "Team2 u0 cpp");
        CHECK_EQ(cnc_conquer_td_obj_get_group(ru0b), 0, "Team2 u0 rs");
        CHECK_EQ(u1b->Group, -1, "Team2 u1 quirk cpp");
        CHECK_EQ(cnc_conquer_td_obj_get_group(ru1b), -1, "Team2 u1 quirk rs");
        CHECK_EQ(i1b->Group, -1, "Team2 i1 quirk cpp");
        CHECK_EQ(cnc_conquer_td_obj_get_group(ri1b), -1, "Team2 i1 quirk rs");
        CHECK_EQ(a1b->Group, -1, "Team2 a1 quirk cpp");
        CHECK_EQ(cnc_conquer_td_obj_get_group(ra1b), -1, "Team2 a1 quirk rs");
        CHECK_EQ(cnc_conquer_td_obj_get_group(ra0b), 0, "Team2 a0 rs");
    }

    // --- Handle_View TD ---
    {
        reset_both();
        COORDINATE tac = XY_Coord(1000, 2000);
        Map.TacticalCoord = tac;
        cnc_conquer_td_map_set_tactical(tac);
        Handle_View(2, 1);
        cnc_conquer_td_handle_view(2, 1);
        CHECK_EQ((long long)Views[2], (long long)cnc_conquer_td_views_get(2), "View store eq");
        CHECK_EQ((long long)Views[2], (long long)Coord_Cell(tac), "View store cpp expect");
        CHECK_EQ((long long)cnc_conquer_td_views_get(2), 451, "View store rs expect 451");
        Handle_View(2, 0);
        cnc_conquer_td_handle_view(2, 0);
        CHECK_EQ((long long)Map.TacticalCoord, (long long)cnc_conquer_td_map_get_tactical(), "View restore eq");
        CHECK_REC(R_SETTACT, CNC_Rec_SetTactical, "View restore rec");
        CHECK_REC(R_FLAGREDRAW, CNC_Rec_FlagRedraw, "View restore redraw rec");
        COORDINATE before = Views[2];
        Handle_View(9, 1);
        cnc_conquer_td_handle_view(9, 1);
        CHECK_EQ((long long)Views[2], (long long)before, "View oob cpp");
        CHECK_EQ((long long)cnc_conquer_td_views_get(2), (long long)before, "View oob rs");
    }

    // --- Keyboard_Process TD ---
    {
        reset_both();
        KeyNumType in1 = KN_NONE;
        Keyboard_Process(in1);
        int in1r = KN_NONE;
        cnc_conquer_td_keyboard_process(&in1r);
        CHECK_EQ(in1, KN_NONE, "Keys none cpp");
        CHECK_EQ(in1r, KN_NONE, "Keys none rs");

        KeyNumType in2 = KN_N;
        Keyboard_Process(in2);
        int in2r = KN_N;
        cnc_conquer_td_keyboard_process(&in2r);
        CHECK_EQ(in2, KN_N, "Keys N input cpp");
        CHECK_EQ(in2r, KN_N, "Keys N input rs");
        CHECK_REC(R_PREVNEXT, CNC_Rec_PrevNext, "Keys N rec");
        CHECK_EQ(CNC_Rec_PrevNext, 1, "Keys N rec count");

        reset_both();
        KeyNumType in3 = KN_HOME;
        Keyboard_Process(in3);
        int in3r = KN_HOME;
        cnc_conquer_td_keyboard_process(&in3r);
        CHECK_EQ(in3, KN_HOME, "Keys home input cpp");
        CHECK_EQ(in3r, KN_HOME, "Keys home input rs");
        CHECK_REC(R_CENTERMAP, CNC_Rec_CenterMap, "Keys home fallthrough center rec");
        CHECK_EQ(CNC_Rec_CenterMap, 1, "Keys home center count");
        CHECK_REC(R_FLAGREDRAW, CNC_Rec_FlagRedraw, "Keys home redraw rec");

        reset_both();
        HouseClass *ph = mk_house_cpp(HOUSE_GOOD); PlayerPtr = ph;
        void *pr = mk_house_rs(HOUSE_GOOD); cnc_conquer_td_set_player_ptr(pr);
        UnitClass *u = new UnitClass(); u->Group = 0; u->House = ph;
        CNC_ConquerTD_Units_Set(0, u);
        void *ru = cnc_conquer_td_obj_new(2);
        cnc_conquer_td_obj_set_group(ru, 0); cnc_conquer_td_obj_set_house(ru, pr);
        cnc_conquer_td_units_set(0, ru);
        KeyNumType in4 = KN_1;
        Keyboard_Process(in4);
        int in4r = KN_1;
        cnc_conquer_td_keyboard_process(&in4r);
        CHECK_EQ(in4, KN_1, "Keys team input cpp");
        CHECK_EQ(in4r, KN_1, "Keys team input rs");
        CHECK(u->Is_Selected_By_Player(), "Keys team selected cpp");
        CHECK(cnc_conquer_td_obj_get_selected(ru), "Keys team selected rs");

        reset_both();
        KeyNumType in5 = KN_ESC;
        Keyboard_Process(in5);
        int in5r = KN_ESC;
        cnc_conquer_td_keyboard_process(&in5r);
        CHECK_EQ(in5, KN_NONE, "Keys esc input cpp");
        CHECK_EQ(in5r, KN_NONE, "Keys esc input rs");
        CHECK_REC(R_HELPTEXT, CNC_Rec_HelpText, "Keys esc help rec");
        CHECK_EQ(CNC_Rec_HelpText, 1, "Keys esc help count");
    }

    // --- Trap_Object TD ---
    {
        reset_both();
        UnitClass *u0 = new UnitClass(); u0->Coord = XY_Coord(100, 200);
        InfantryClass *i0 = new InfantryClass(); i0->Coord = XY_Coord(500, 600);
        AnimClass *an0 = new AnimClass(); an0->Coord = XY_Coord(300, 400);
        CNC_ConquerTD_Units_Set(0, u0); CNC_ConquerTD_Infantry_Set(0, i0); CNC_ConquerTD_Anims_Set(0, an0);
        void *ru0 = cnc_conquer_td_obj_new(2), *ri0 = cnc_conquer_td_obj_new(3), *ran0 = cnc_conquer_td_obj_new(5);
        cnc_conquer_td_obj_set_coord(ru0, XY_Coord(100, 200));
        cnc_conquer_td_obj_set_coord(ri0, XY_Coord(500, 600));
        cnc_conquer_td_obj_set_coord(ran0, XY_Coord(300, 400));
        cnc_conquer_td_units_set(0, ru0); cnc_conquer_td_infantry_set(0, ri0); cnc_conquer_td_anims_set(0, ran0);
        TrapObjType = RTTI_UNIT; TrapCoord = u0->Coord; TrapThis = NULL;
        cnc_conquer_td_trap_set(RTTI_UNIT, XY_Coord(100, 200), NULL);
        Trap_Object();
        cnc_conquer_td_trap_object();
        CHECK(TrapObject.Ptr.Unit == u0, "Trap unit cpp");
        CHECK(cnc_conquer_td_trap_get(5) == ru0, "Trap unit rs");
        TrapObjType = RTTI_ANIM; TrapCoord = an0->Coord;
        cnc_conquer_td_trap_set(RTTI_ANIM, XY_Coord(300, 400), NULL);
        Trap_Object();
        cnc_conquer_td_trap_object();
        CHECK(TrapObject.Ptr.Anim == an0, "Trap anim cpp");
        CHECK(cnc_conquer_td_trap_get(1) == ran0, "Trap anim rs");
        TrapObjType = RTTI_NONE; TrapCoord = i0->Coord;
        cnc_conquer_td_trap_set(RTTI_NONE, XY_Coord(500, 600), NULL);
        Trap_Object();
        cnc_conquer_td_trap_object();
        CHECK(TrapObject.Ptr.Infantry == i0, "Trap none infantry cpp");
        CHECK(cnc_conquer_td_trap_get(4) == ri0, "Trap none infantry rs");
        CHECK_EQ((int)TrapObjType, (int)RTTI_INFANTRY, "Trap none type cpp");
        CHECK_EQ(cnc_conquer_td_trap_type_get(), (int)RTTI_INFANTRY, "Trap none type rs");
    }

    // --- Color_Cycle TD (once) ---
    {
        reset_both();
        for (int i = 0; i < 768; i++) {
            GamePalette[i] = (unsigned char)(i & 0xFF);
            cnc_conquer_td_palette_byte_set(0, i, i & 0xFF);
        }
        GamePalette[765] = GamePalette[766] = GamePalette[767] = 32;
        cnc_conquer_td_palette_byte_set(0, 765, 32);
        cnc_conquer_td_palette_byte_set(0, 766, 32);
        cnc_conquer_td_palette_byte_set(0, 767, 32);
        unsigned char old_first = GamePalette[CYCLE_COLOR_START * 3];
        unsigned char old_last = GamePalette[(CYCLE_COLOR_START + CYCLE_COLOR_COUNT - 1) * 3];
        bool rc1 = Color_Cycle();
        int rc2 = cnc_conquer_td_color_cycle();
        CHECK(rc1, "ColorCycle ret cpp");
        CHECK_EQ(rc2, 1, "ColorCycle ret rs");
        CHECK_REC(R_PALETTESET, CNC_Rec_PaletteSet, "ColorCycle pal rec");
        CHECK_EQ(CNC_Rec_PaletteSet, 1, "ColorCycle pal count");
        CHECK_EQ(GamePalette[767], 252, "ColorCycle byte767 cpp");
        CHECK_EQ(cnc_conquer_td_palette_byte_get(0, 767), 252, "ColorCycle byte767 rs");
        CHECK_EQ(GamePalette[CYCLE_COLOR_START * 3], 27, "ColorCycle rot cpp");
        CHECK_EQ(cnc_conquer_td_palette_byte_get(0, CYCLE_COLOR_START * 3), 27, "ColorCycle rot rs");
        CHECK_EQ(GamePalette[CYCLE_COLOR_START * 3 + 3], old_first, "ColorCycle rot2 cpp");
        CHECK_EQ(cnc_conquer_td_palette_byte_get(0, CYCLE_COLOR_START * 3 + 3), (int)old_first, "ColorCycle rot2 rs");
    }

    // --- Force_CD_Available TD (once sequence) ---
    {
        reset_both();
        CHECK(Force_CD_Available(1), "ForceCD cpp ret");
        CHECK(cnc_conquer_td_force_cd_available(1), "ForceCD rs ret");
        CHECK_REC(R_THEMESTOP, CNC_Rec_ThemeStop, "ForceCD stop1 rec");
        CHECK_EQ(CNC_Rec_ThemeStop, 1, "ForceCD stop1 count");
        CHECK(MoviesMix != NULL && GeneralMix != NULL && ScoreMix != NULL, "ForceCD mixes cpp");
        Force_CD_Available(1);
        cnc_conquer_td_force_cd_available(1);
        CHECK_EQ(CNC_Rec_ThemeStop, 1, "ForceCD same cpp");
        CHECK_EQ(cnc_conquer_td_rec_get(R_THEMESTOP), 1, "ForceCD same rs");
        Force_CD_Available(2);
        cnc_conquer_td_force_cd_available(2);
        CHECK_EQ(CNC_Rec_ThemeStop, 2, "ForceCD cd2 cpp");
        CHECK_EQ(cnc_conquer_td_rec_get(R_THEMESTOP), 2, "ForceCD cd2 rs");
    }

    // --- Shake_The_Screen TD ---
    {
        reset_both();
        HouseClass *h0 = &CNC_HouseTable[HOUSE_GOOD];
        HouseClass *h1 = &CNC_HouseTable[HOUSE_BAD];
        h0->IsActive = true; h0->IsHuman = true;
        h1->IsActive = true; h1->IsHuman = false;
        void *r0 = cnc_conquer_td_house_table_ptr(HOUSE_GOOD);
        void *r1 = cnc_conquer_td_house_table_ptr(HOUSE_BAD);
        cnc_conquer_td_house_set_flags(r0, 0, 0, 1, 1);
        cnc_conquer_td_house_set_flags(r1, 0, 0, 1, 0);
        Shake_The_Screen(5, HOUSE_NONE);
        cnc_conquer_td_shake_screen(5, HOUSE_NONE);
        CHECK_EQ(h0->ScreenShakeTime, 10, "Shake h0 cpp");
        CHECK_EQ(cnc_conquer_td_house_get_shake(r0), 10, "Shake h0 rs");
        CHECK_EQ(h1->ScreenShakeTime, 0, "Shake h1 cpp");
        CHECK_EQ(cnc_conquer_td_house_get_shake(r1), 0, "Shake h1 rs");
        Shake_The_Screen(3, HOUSE_GOOD);
        cnc_conquer_td_shake_screen(3, HOUSE_GOOD);
        CHECK_EQ(h0->ScreenShakeTime, 16, "Shake h0b cpp");
        CHECK_EQ(cnc_conquer_td_house_get_shake(r0), 16, "Shake h0b rs");
    }

    // --- Main_Game TD ---
    {
        reset_both();
        CNC_InitGame_Result = 1; CNC_SelectGame_Count = 0;
        cnc_conquer_td_set_init_game_result(1); cnc_conquer_td_set_select_game_count(0);
        Main_Game(0, NULL);
        cnc_conquer_td_main_game(0, NULL);
        CHECK_REC(R_CCDDEBUG, CNC_Rec_CCDebug, "MainGame ccdebug rec");
        CHECK_EQ(CNC_Rec_CCDebug, 1, "MainGame ccdebug count");
        CHECK_REC(R_FREESCEN, CNC_Rec_FreeScen, "MainGame freescen rec");
        CHECK_REC(R_UNINITGAME, CNC_Rec_UninitGame, "MainGame uninit rec");
        CNC_InitGame_Result = 0;
        cnc_conquer_td_set_init_game_result(0);
        Main_Game(0, NULL);
        cnc_conquer_td_main_game(0, NULL);
        CHECK_EQ(CNC_Rec_CCDebug, 1, "MainGame initfail ccdebug cpp");
        CHECK_EQ(cnc_conquer_td_rec_get(R_CCDDEBUG), 1, "MainGame initfail ccdebug rs");
        CNC_InitGame_Result = 1;
        cnc_conquer_td_set_init_game_result(1);
    }

    std::printf("conquer_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
