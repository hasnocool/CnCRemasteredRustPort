// Differential harness for the Tiberian Dawn scenario flow unit.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DWIN32 -DNDEBUG \
//     -D_WINDOWS -D_USRDLL -DTIBERIANDAWN_EXPORTS -Icpp/extracted/scenario_td \
//     -isystem cpp/win32shim cpp/harness/scenario_td_diff.cpp \
//     cpp/extracted/scenario_td/scenario.cpp cpp/extracted/scenario_td/scenstub.cpp \
//     rust/target/release/libcnc_scenario_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_scenario_td_diff

#include <cstdint>
#include <cstdio>
#include <cstring>

#include "scenstub.h"

void Set_Scenario_Difficulty(int difficulty);
void Do_Win(void);
void Do_Lose(void);
void Do_Restart(void);
bool Restate_Mission(char const * name, int button1, int button2);
void Fixup_Scenario(void);

struct CNC_Scenario_Record {
	int DebugString_Calls;
	char DebugString_Last[128];
	int PlayMovie_Calls;
	char PlayMovie_LastName[32];
	int PlayMovie_LastTheme;
	int PlayMovie_LastHasTheme;
	int ThemeQueue_Calls;
	int ThemeQueue_LastTheme;
	int OptionsSet_Calls;
	int ReadScenarioIni_Calls;
	int ReadScenarioIni_Return;
	char ReadScenarioIni_LastRoot[64];
	int SetScenarioName_Calls;
	unsigned SetScenarioName_LastScenario;
	int SetScenarioName_LastPlayer;
	int SetScenarioName_LastDir;
	int SetScenarioName_LastVar;
	int AssignHandicap_Calls;
	int AssignHandicap_LastDiff;
	int MapSetView_Calls;
	int MapSetView_Last0;
	int MapSetView_Last1;
	int MapSetView_Last2;
	int MapSetView_Last3;
	int MapGetTabHeight_Calls;
	int MapGetTabHeight_Return;
	int MapSetDefaultMouse_Calls;
	int MapSetDefaultMouse_Last;
	int MapFlagRedraw_Calls;
	int MapFlagRedraw_Last;
	int MapPlayerNames_Calls;
	int MapPlayerNames_Last;
	int MapInitClear_Calls;
	int MapRender_Calls;
	int TimerSet_Calls;
	int TimerSet_LastValue;
	int TimerTime_Calls;
	int TimerTime_Return;
	int Speak_Calls;
	int Speak_LastVox;
	int StopSpeaking_Calls;
	int IsSpeaking_Calls;
	int IsSpeaking_Return;
	int CallBack_Calls;
	int FancyText_Calls;
	int FancyText_LastText;
	int FancyText_LastX;
	int FancyText_LastY;
	unsigned FancyText_LastFore;
	unsigned FancyText_LastBack;
	int FancyText_LastFlags;
	int SetLogicPage_Calls;
	int SetLogicPage_IsSeenBuff;
	int HideMouse_Calls;
	int ShowMouse_Calls;
	int GetMouseState_Calls;
	int GetMouseState_Return;
	int SetPalette_Calls;
	int SetPalette_LastNull;
	int FadePalette_Calls;
	int FadePalette_LastSpeed;
	int KeyboardClear_Calls;
	int MsgBox_Calls;
	int MsgBox_LastMsg;
	int MsgBox_LastB1;
	int MsgBox_LastB2;
	char MsgBox_LastText[128];
	int MsgBox_Return;
	int CCFileCtor_Calls;
	int CCFileAvail_Calls;
	int CCFileAvail_Return;
	int GlyphCalls;
	char Glyph_Last[128];
	int ProgEnd_Calls;
	char ProgEnd_Last[128];
	int ExitCalls;
	int Exit_LastCode;
	int EndingGDI_Calls;
	int EndingNod_Calls;
	int MapSelection_Calls;
	int MultiScore_Calls;
	int ScoreInit_Calls;
	int ScorePresentation_Calls;
	int LogicInit_Calls;
	int BaseInit_Calls;
	int BaseNodeDelete_Calls;
	int BaseNodeDelete_LastIndex;
	int CurrentObjectClear_Calls;
	int InvalidateIcons_Calls;
	int BuildingLimbo_Calls;
	int BuildingUpdateBuildables_Calls;
	int InfantryAsRef_Calls;
	int AircraftAsRef_Calls;
	int BuildingAsRef_Calls;
	int UnitAsRef_Calls;
	int ClassInitCalls[16];
};

extern "C" {
const CNC_Scenario_Record *CNC_Scenario_Record_Get(void);
void CNC_Scenario_Record_Reset(void);
void CNC_Scenario_SetReadIniReturn(int);
void CNC_Scenario_SetTimerTimeReturn(int);
void CNC_Scenario_SetIsSpeakingReturn(int);
void CNC_Scenario_SetMouseStateReturn(int);
void CNC_Scenario_SetMsgBoxReturn(int);
void CNC_Scenario_SetCCFileAvailReturn(int);
void CNC_Scenario_SetTabHeightReturn(int);
void CNC_Scenario_SetScenario(unsigned);
void CNC_Scenario_SetScenPlayer(int);
void CNC_Scenario_SetScenDir(int);
void CNC_Scenario_SetScenVar(int);
void CNC_Scenario_SetScenarioName(const char*);
void CNC_Scenario_SetBriefingText(const char*);
void CNC_Scenario_SetIntroMovie(const char*);
void CNC_Scenario_SetBriefMovie(const char*);
void CNC_Scenario_SetActionMovie(const char*);
void CNC_Scenario_SetWinMovie(const char*);
void CNC_Scenario_SetLoseMovie(const char*);
void CNC_Scenario_SetTransitTheme(int);
void CNC_Scenario_SetWhom(int);
void CNC_Scenario_SetAreThingiesEnabled(int);
void CNC_Scenario_SetGameToPlay(int);
void CNC_Scenario_SetGameActive(int);
void CNC_Scenario_SetRequiredCD(int);
void CNC_Scenario_SetTutorFlags(long,long);
void CNC_Scenario_SetSabotagedType(int);
void CNC_Scenario_SetInMainLoop(int);
void CNC_Scenario_SetPlaybackGame(int);
void CNC_Scenario_SetRunningAsDLL(int);
void CNC_Scenario_SetMPlayerGameName(const char*);
void CNC_Scenario_SetMPlayerGamesPlayed(int);
void CNC_Scenario_SetMPlayerCurGame(int);
void CNC_Scenario_SetSpecial(int,int);
void CNC_Scenario_SetPlayerHouse(int);
void CNC_Scenario_SetPlayerActLike(int);
void CNC_Scenario_SetPlayerCredits(int);
void CNC_Scenario_SetPlayerNukePieces(int);
void CNC_Scenario_SetMapTac(int,int,int,int);
void CNC_Scenario_SetMapCellSize(int,int);
int CNC_Scenario_RegisterBuilding(int,int,int);
int CNC_Scenario_BuildingIsInLimbo(int);
int CNC_Scenario_RegisterBaseNode(int);
int CNC_Scenario_BaseNodeCount(void);
void CNC_Scenario_SetInfantryType(int,int,int);
int CNC_Scenario_GetInfantryAvoiding(int);
void CNC_Scenario_SetAircraftPrimary(int,int);
int CNC_Scenario_GetAircraftPrimary(int);
void CNC_Scenario_SetBuildingMaxStrength(int,int);
int CNC_Scenario_GetBuildingMaxStrength(int);
void CNC_Scenario_SetUnitPre(int,unsigned long);
unsigned long CNC_Scenario_GetUnitPre(int);
unsigned CNC_Scenario_GetScenario(void);
int CNC_Scenario_GetRequiredCD(void);
int CNC_Scenario_GetCarryOverMoney(void);
int CNC_Scenario_GetMPlayerGamesPlayed(void);
int CNC_Scenario_GetMPlayerCurGame(void);
int CNC_Scenario_GetGameActive(void);
int CNC_Scenario_GetSabotagedType(void);
long CNC_Scenario_GetTutorFlag(int);
int CNC_Scenario_GetPlayerCredits(void);
int CNC_Scenario_GetPlayerNukePieces(void);
const char *CNC_Scenario_GetScenarioName(void);
const char *CNC_Scenario_GetMPlayerGameName(void);

void cnc_scenario_td_record_reset(void);
const CNC_Scenario_Record *cnc_scenario_td_record_get(void);
unsigned cnc_scenario_td_start_scenario(char*,int);
void cnc_scenario_td_set_scenario_difficulty(int);
unsigned cnc_scenario_td_read_scenario(char*);
void cnc_scenario_td_fill_in_data(void);
void cnc_scenario_td_clear_scenario(void);
void cnc_scenario_td_do_win(void);
void cnc_scenario_td_do_lose(void);
void cnc_scenario_td_do_restart(void);
unsigned cnc_scenario_td_restate_mission(const char*,int,int);
void cnc_scenario_td_fixup_scenario(void);
void cnc_scenario_td_set_read_ini_return(int);
void cnc_scenario_td_set_timer_time_return(int);
void cnc_scenario_td_set_is_speaking_return(int);
void cnc_scenario_td_set_mouse_state_return(int);
void cnc_scenario_td_set_msgbox_return(int);
void cnc_scenario_td_set_ccfile_avail_return(int);
void cnc_scenario_td_set_tab_height_return(int);
void cnc_scenario_td_set_scenario(unsigned);
void cnc_scenario_td_set_scen_player(int8_t);
void cnc_scenario_td_set_scen_dir(int8_t);
void cnc_scenario_td_set_scen_var(int8_t);
void cnc_scenario_td_set_scenario_name(const char*);
void cnc_scenario_td_set_briefing_text(const char*);
void cnc_scenario_td_set_intro_movie(const char*);
void cnc_scenario_td_set_brief_movie(const char*);
void cnc_scenario_td_set_action_movie(const char*);
void cnc_scenario_td_set_win_movie(const char*);
void cnc_scenario_td_set_lose_movie(const char*);
void cnc_scenario_td_set_transit_theme(int8_t);
void cnc_scenario_td_set_whom(int8_t);
void cnc_scenario_td_set_are_thingies_enabled(int);
void cnc_scenario_td_set_game_to_play(unsigned char);
void cnc_scenario_td_set_game_active(int);
void cnc_scenario_td_set_required_cd(int);
void cnc_scenario_td_set_tutor_flags(int64_t,int64_t);
void cnc_scenario_td_set_sabotaged_type(int8_t);
void cnc_scenario_td_set_in_main_loop(int);
void cnc_scenario_td_set_playback_game(int);
void cnc_scenario_td_set_running_as_dll(int);
void cnc_scenario_td_set_mplayer_game_name(const char*);
void cnc_scenario_td_set_mplayer_games_played(int);
void cnc_scenario_td_set_mplayer_cur_game(int);
void cnc_scenario_td_set_special(int,int);
void cnc_scenario_td_set_player_house(int8_t);
void cnc_scenario_td_set_player_actlike(int8_t);
void cnc_scenario_td_set_player_credits(int);
void cnc_scenario_td_set_player_nuke_pieces(int);
void cnc_scenario_td_set_map_tac(int,int,int,int);
void cnc_scenario_td_set_map_cell_size(int,int);
int cnc_scenario_td_register_building(int,int,int8_t);
int cnc_scenario_td_building_is_in_limbo(int);
int cnc_scenario_td_register_base_node(int8_t);
int cnc_scenario_td_base_node_count(void);
void cnc_scenario_td_set_infantry_type(int,int,int);
int cnc_scenario_td_get_infantry_avoiding(int);
void cnc_scenario_td_set_aircraft_primary(int,int8_t);
int8_t cnc_scenario_td_get_aircraft_primary(int);
void cnc_scenario_td_set_building_max_strength(int,int);
int cnc_scenario_td_get_building_max_strength(int);
void cnc_scenario_td_set_unit_pre(int,uint64_t);
uint64_t cnc_scenario_td_get_unit_pre(int);
unsigned cnc_scenario_td_get_scenario(void);
int cnc_scenario_td_get_required_cd(void);
int cnc_scenario_td_get_carry_over_money(void);
int cnc_scenario_td_get_mplayer_games_played(void);
int cnc_scenario_td_get_mplayer_cur_game(void);
int cnc_scenario_td_get_game_active(void);
int8_t cnc_scenario_td_get_sabotaged_type(void);
int64_t cnc_scenario_td_get_tutor_flag(int);
int cnc_scenario_td_get_player_credits(void);
int cnc_scenario_td_get_player_nuke_pieces(void);
const char *cnc_scenario_td_scenario_name(void);
const char *cnc_scenario_td_mplayer_game_name(void);
}

static int Checks = 0;
static int Failures = 0;

#define CHECK_EQ(name, got, want) do { \
	Checks++; \
	long long g_ = (long long)(got); long long w_ = (long long)(want); \
	if (g_ != w_) { Failures++; printf("FAIL %s: got %lld want %lld\n", name, g_, w_); } \
} while (0)

static void ResetBoth(void)
{
	CNC_Scenario_Record_Reset();
	cnc_scenario_td_record_reset();
}

static void CheckRecords(const char *name)
{
	const CNC_Scenario_Record *a = CNC_Scenario_Record_Get();
	const CNC_Scenario_Record *b = cnc_scenario_td_record_get();
	char buf[160];
#define RC(field) do { snprintf(buf,sizeof buf,"%s.%s",name,#field); CHECK_EQ(buf,a->field,b->field); } while(0)
	RC(DebugString_Calls);
	CHECK_EQ("dbg.last",strcmp(a->DebugString_Last,b->DebugString_Last)==0,1);
	RC(PlayMovie_Calls);
	CHECK_EQ("movie.name",strcmp(a->PlayMovie_LastName,b->PlayMovie_LastName)==0,1);
	RC(PlayMovie_LastTheme); RC(PlayMovie_LastHasTheme);
	RC(ThemeQueue_Calls); RC(ThemeQueue_LastTheme); RC(OptionsSet_Calls);
	RC(ReadScenarioIni_Calls); RC(ReadScenarioIni_Return);
	CHECK_EQ("readini.root",strcmp(a->ReadScenarioIni_LastRoot,b->ReadScenarioIni_LastRoot)==0,1);
	RC(SetScenarioName_Calls); RC(SetScenarioName_LastScenario); RC(SetScenarioName_LastPlayer);
	RC(SetScenarioName_LastDir); RC(SetScenarioName_LastVar);
	RC(AssignHandicap_Calls); RC(AssignHandicap_LastDiff);
	RC(MapSetView_Calls); RC(MapSetView_Last0); RC(MapSetView_Last1); RC(MapSetView_Last2); RC(MapSetView_Last3);
	RC(MapGetTabHeight_Calls); RC(MapGetTabHeight_Return);
	RC(MapSetDefaultMouse_Calls); RC(MapSetDefaultMouse_Last);
	RC(MapFlagRedraw_Calls); RC(MapFlagRedraw_Last);
	RC(MapPlayerNames_Calls); RC(MapPlayerNames_Last);
	RC(MapInitClear_Calls); RC(MapRender_Calls);
	RC(TimerSet_Calls); RC(TimerSet_LastValue); RC(TimerTime_Calls); RC(TimerTime_Return);
	RC(Speak_Calls); RC(Speak_LastVox); RC(StopSpeaking_Calls); RC(IsSpeaking_Calls); RC(IsSpeaking_Return);
	RC(CallBack_Calls);
	RC(FancyText_Calls); RC(FancyText_LastText); RC(FancyText_LastX); RC(FancyText_LastY);
	RC(FancyText_LastFore); RC(FancyText_LastBack); RC(FancyText_LastFlags);
	RC(SetLogicPage_Calls); RC(SetLogicPage_IsSeenBuff);
	RC(HideMouse_Calls); RC(ShowMouse_Calls); RC(GetMouseState_Calls); RC(GetMouseState_Return);
	RC(SetPalette_Calls); RC(SetPalette_LastNull);
	RC(FadePalette_Calls); RC(FadePalette_LastSpeed);
	RC(KeyboardClear_Calls);
	RC(MsgBox_Calls); RC(MsgBox_LastMsg); RC(MsgBox_LastB1); RC(MsgBox_LastB2);
	CHECK_EQ("msgbox.text",strcmp(a->MsgBox_LastText,b->MsgBox_LastText)==0,1);
	RC(MsgBox_Return);
	RC(CCFileCtor_Calls); RC(CCFileAvail_Calls); RC(CCFileAvail_Return);
	RC(GlyphCalls);
	CHECK_EQ("glyph.last",strcmp(a->Glyph_Last,b->Glyph_Last)==0,1);
	RC(ProgEnd_Calls);
	CHECK_EQ("progend.last",strcmp(a->ProgEnd_Last,b->ProgEnd_Last)==0,1);
	RC(ExitCalls); RC(Exit_LastCode);
	RC(EndingGDI_Calls); RC(EndingNod_Calls); RC(MapSelection_Calls); RC(MultiScore_Calls);
	RC(ScoreInit_Calls); RC(ScorePresentation_Calls); RC(LogicInit_Calls);
	RC(BaseInit_Calls); RC(BaseNodeDelete_Calls); RC(BaseNodeDelete_LastIndex);
	RC(CurrentObjectClear_Calls); RC(InvalidateIcons_Calls);
	RC(BuildingLimbo_Calls); RC(BuildingUpdateBuildables_Calls);
	RC(InfantryAsRef_Calls); RC(AircraftAsRef_Calls); RC(BuildingAsRef_Calls); RC(UnitAsRef_Calls);
	for (int i = 0; i < 16; i++) {
		snprintf(buf,sizeof buf,"%s.ClassInitCalls[%d]",name,i);
		CHECK_EQ(buf,a->ClassInitCalls[i],b->ClassInitCalls[i]);
	}
#undef RC
}

int main(void)
{
	// --- Set_Scenario_Difficulty ---
	ResetBoth();
	{
		Set_Scenario_Difficulty(0); cnc_scenario_td_set_scenario_difficulty(0);
		Set_Scenario_Difficulty(1); cnc_scenario_td_set_scenario_difficulty(1);
		Set_Scenario_Difficulty(2); cnc_scenario_td_set_scenario_difficulty(2);
		Set_Scenario_Difficulty(7); cnc_scenario_td_set_scenario_difficulty(7);
		CHECK_EQ("diff.calls",CNC_Scenario_Record_Get()->AssignHandicap_Calls,3);
		GameToPlay = GAME_IPX; cnc_scenario_td_set_game_to_play(GAME_IPX);
		Set_Scenario_Difficulty(0); cnc_scenario_td_set_scenario_difficulty(0);
		CHECK_EQ("diff.mp_calls",CNC_Scenario_Record_Get()->AssignHandicap_Calls,3);
	}
	CheckRecords("difficulty");

	// --- Clear_Scenario ---
	ResetBoth();
	{
		Clear_Scenario(); cnc_scenario_td_clear_scenario();
		CHECK_EQ("clear.endcount",EndCountDown,TICKS_PER_SECOND*30);
		CHECK_EQ("clear.endcount_r",cnc_scenario_td_get_scenario(),0);
	}
	CheckRecords("clear");

	// --- Fill_In_Data ---
	ResetBoth();
	{
		CNC_Scenario_RegisterBuilding(0,1,STRUCT_WEAP); cnc_scenario_td_register_building(0,1,STRUCT_WEAP);
		CNC_Scenario_RegisterBuilding(1,0,STRUCT_WEAP); cnc_scenario_td_register_building(1,0,STRUCT_WEAP);
		Fill_In_Data(); cnc_scenario_td_fill_in_data();
		GameToPlay = GAME_IPX; cnc_scenario_td_set_game_to_play(GAME_IPX);
		Fill_In_Data(); cnc_scenario_td_fill_in_data();
	}
	CheckRecords("fillin");

	// --- Read_Scenario success/failure ---
	ResetBoth();
	{
		CNC_Scenario_SetTabHeightReturn(42); cnc_scenario_td_set_tab_height_return(42);
		CNC_Scenario_SetMapCellSize(128,128); cnc_scenario_td_set_map_cell_size(128,128);
		CNC_Scenario_SetScenario(3); cnc_scenario_td_set_scenario(3);
		CNC_Scenario_SetTutorFlags(9,9); cnc_scenario_td_set_tutor_flags(9,9);
		bool okc = Read_Scenario((char *)"SCG03EA");
		unsigned okr = cnc_scenario_td_read_scenario((char *)"SCG03EA");
		CHECK_EQ("read.ok",okr,okc?1:0);
		CHECK_EQ("read.tutor0",TutorFlags[0],0);
		CHECK_EQ("read.tutor0_r",cnc_scenario_td_get_tutor_flag(0),TutorFlags[0]);
		CNC_Scenario_SetReadIniReturn(0); cnc_scenario_td_set_read_ini_return(0);
		bool failc = Read_Scenario((char *)"SCG99EA");
		unsigned failr = cnc_scenario_td_read_scenario((char *)"SCG99EA");
		CHECK_EQ("read.fail",failr,failc?1:0);
		CHECK_EQ("read.glyph",strcmp(CNC_Scenario_Record_Get()->Glyph_Last,"Failed to load scenario SCG99EA")==0,1);
	}
	CheckRecords("read");

	// --- Start_Scenario (scenario 1, good) ---
	ResetBoth();
	{
		CNC_Scenario_SetScenario(1); cnc_scenario_td_set_scenario(1);
		CNC_Scenario_SetWhom(HOUSE_GOOD); cnc_scenario_td_set_whom(HOUSE_GOOD);
		CNC_Scenario_SetIntroMovie("INTRO.VQA"); cnc_scenario_td_set_intro_movie("INTRO.VQA");
		CNC_Scenario_SetBriefMovie("BRIEF.VQA"); cnc_scenario_td_set_brief_movie("BRIEF.VQA");
		CNC_Scenario_SetActionMovie("ACTION.VQA"); cnc_scenario_td_set_action_movie("ACTION.VQA");
		CNC_Scenario_SetMapCellSize(128,128); cnc_scenario_td_set_map_cell_size(128,128);
		bool okc = Start_Scenario((char *)"SCG01EA",true);
		unsigned okr = cnc_scenario_td_start_scenario((char *)"SCG01EA",1);
		CHECK_EQ("start.ok",okr,okc?1:0);
		CHECK_EQ("start.preserve",PreserveVQAScreen,1);
	}
	CheckRecords("start1");

	// --- Start_Scenario (scenario 25, NEWMENU file missing) ---
	ResetBoth();
	{
		CNC_Scenario_SetScenario(25); cnc_scenario_td_set_scenario(25);
		CNC_Scenario_SetWhom(HOUSE_BAD); cnc_scenario_td_set_whom(HOUSE_BAD);
		CNC_Scenario_SetBriefMovie("BRIEF.VQA"); cnc_scenario_td_set_brief_movie("BRIEF.VQA");
		CNC_Scenario_SetActionMovie("ACTION.VQA"); cnc_scenario_td_set_action_movie("ACTION.VQA");
		CNC_Scenario_SetMapCellSize(128,128); cnc_scenario_td_set_map_cell_size(128,128);
		bool okc = Start_Scenario((char *)"SCN25EA",true);
		unsigned okr = cnc_scenario_td_start_scenario((char *)"SCN25EA",1);
		CHECK_EQ("start25.ok",okr,okc?1:0);
	}
	CheckRecords("start25");

	// --- Start_Scenario read failure ---
	ResetBoth();
	{
		CNC_Scenario_SetReadIniReturn(0); cnc_scenario_td_set_read_ini_return(0);
		bool okc = Start_Scenario((char *)"BAD",true);
		unsigned okr = cnc_scenario_td_start_scenario((char *)"BAD",1);
		CHECK_EQ("startfail.ok",okr,okc?1:0);
	}
	CheckRecords("startfail");

	// --- Do_Win single-player ---
	ResetBoth();
	{
		CNC_Scenario_SetScenario(3); cnc_scenario_td_set_scenario(3);
		CNC_Scenario_SetMapTac(100,50,2560,2560); cnc_scenario_td_set_map_tac(100,50,2560,2560);
		CNC_Scenario_SetMapCellSize(128,128); cnc_scenario_td_set_map_cell_size(128,128);
		CNC_Scenario_SetPlayerCredits(12345); cnc_scenario_td_set_player_credits(12345);
		CNC_Scenario_SetPlayerNukePieces(3); cnc_scenario_td_set_player_nuke_pieces(3);
		CNC_Scenario_SetWinMovie("WIN.VQA"); cnc_scenario_td_set_win_movie("WIN.VQA");
		CNC_Scenario_SetRequiredCD(99); cnc_scenario_td_set_required_cd(99);
		CNC_Scenario_SetIntroMovie("INTRO.VQA"); cnc_scenario_td_set_intro_movie("INTRO.VQA");
		CNC_Scenario_SetBriefMovie("BRIEF.VQA"); cnc_scenario_td_set_brief_movie("BRIEF.VQA");
		CNC_Scenario_SetActionMovie("ACTION.VQA"); cnc_scenario_td_set_action_movie("ACTION.VQA");
		Do_Win(); cnc_scenario_td_do_win();
		CHECK_EQ("win.requiredcd",CNC_Scenario_GetRequiredCD(),cnc_scenario_td_get_required_cd());
		CHECK_EQ("win.requiredcd_val",CNC_Scenario_GetRequiredCD(),0);
		CHECK_EQ("win.carry",CNC_Scenario_GetCarryOverMoney(),cnc_scenario_td_get_carry_over_money());
		CHECK_EQ("win.scenario",CNC_Scenario_GetScenario(),cnc_scenario_td_get_scenario());
		CHECK_EQ("win.nuke",CNC_Scenario_GetPlayerNukePieces(),cnc_scenario_td_get_player_nuke_pieces());
		CHECK_EQ("win.name",strcmp(CNC_Scenario_GetScenarioName(),cnc_scenario_td_scenario_name())==0,1);
	}
	CheckRecords("win");

	// --- Do_Win multiplayer ---
	ResetBoth();
	{
		CNC_Scenario_SetScenario(3); cnc_scenario_td_set_scenario(3);
		CNC_Scenario_SetGameToPlay(GAME_IPX); cnc_scenario_td_set_game_to_play(GAME_IPX);
		CNC_Scenario_SetMPlayerGameName("GAMENAME"); cnc_scenario_td_set_mplayer_game_name("GAMENAME");
		CNC_Scenario_SetMPlayerGamesPlayed(0); cnc_scenario_td_set_mplayer_games_played(0);
		CNC_Scenario_SetMPlayerCurGame(3); cnc_scenario_td_set_mplayer_cur_game(3);
		CNC_Scenario_SetMapTac(100,50,2560,2560); cnc_scenario_td_set_map_tac(100,50,2560,2560);
		Do_Win(); cnc_scenario_td_do_win();
		CHECK_EQ("winmp.played",CNC_Scenario_GetMPlayerGamesPlayed(),cnc_scenario_td_get_mplayer_games_played());
		CHECK_EQ("winmp.played_val",CNC_Scenario_GetMPlayerGamesPlayed(),1);
		CHECK_EQ("winmp.cur",CNC_Scenario_GetMPlayerCurGame(),cnc_scenario_td_get_mplayer_cur_game());
		CHECK_EQ("winmp.cur_val",CNC_Scenario_GetMPlayerCurGame(),3);
		CHECK_EQ("winmp.active",CNC_Scenario_GetGameActive(),cnc_scenario_td_get_game_active());
		CHECK_EQ("winmp.name",strcmp(CNC_Scenario_GetMPlayerGameName(),cnc_scenario_td_mplayer_game_name())==0,1);
	}
	CheckRecords("winmp");

	// --- Do_Win GDI ending (scenario 15 good) ---
	ResetBoth();
	{
		CNC_Scenario_SetScenario(15); cnc_scenario_td_set_scenario(15);
		CNC_Scenario_SetMapTac(100,50,2560,2560); cnc_scenario_td_set_map_tac(100,50,2560,2560);
		Do_Win(); cnc_scenario_td_do_win();
		CHECK_EQ("gdi.active",CNC_Scenario_GetGameActive(),cnc_scenario_td_get_game_active());
		CHECK_EQ("gdi.active_val",CNC_Scenario_GetGameActive(),0);
	}
	CheckRecords("gdiending");

	// --- Do_Win jurassic prog-end ---
	ResetBoth();
	{
		CNC_Scenario_SetScenario(5); cnc_scenario_td_set_scenario(5);
		CNC_Scenario_SetSpecial(1,0); cnc_scenario_td_set_special(1,0);
		CNC_Scenario_SetAreThingiesEnabled(1); cnc_scenario_td_set_are_thingies_enabled(1);
		CNC_Scenario_SetRunningAsDLL(1); cnc_scenario_td_set_running_as_dll(1);
		CNC_Scenario_SetMapTac(100,50,2560,2560); cnc_scenario_td_set_map_tac(100,50,2560,2560);
		Do_Win(); cnc_scenario_td_do_win();
		CHECK_EQ("jurassic.exit",CNC_Scenario_Record_Get()->ExitCalls,0);
	}
	CheckRecords("jurassic");

	// --- Do_Lose replay yes / no ---
	ResetBoth();
	{
		CNC_Scenario_SetScenario(3); cnc_scenario_td_set_scenario(3);
		CNC_Scenario_SetScenarioName("SCG03EA"); cnc_scenario_td_set_scenario_name("SCG03EA");
		CNC_Scenario_SetMapTac(100,50,2560,2560); cnc_scenario_td_set_map_tac(100,50,2560,2560);
		CNC_Scenario_SetMapCellSize(128,128); cnc_scenario_td_set_map_cell_size(128,128);
		CNC_Scenario_SetLoseMovie("LOSE.VQA"); cnc_scenario_td_set_lose_movie("LOSE.VQA");
		CNC_Scenario_SetMsgBoxReturn(0); cnc_scenario_td_set_msgbox_return(0);
		Do_Lose(); cnc_scenario_td_do_lose();
	}
	CheckRecords("lose_replay");

	ResetBoth();
	{
		CNC_Scenario_SetScenario(3); cnc_scenario_td_set_scenario(3);
		CNC_Scenario_SetMapTac(100,50,2560,2560); cnc_scenario_td_set_map_tac(100,50,2560,2560);
		CNC_Scenario_SetMsgBoxReturn(1); cnc_scenario_td_set_msgbox_return(1);
		Do_Lose(); cnc_scenario_td_do_lose();
		CHECK_EQ("lose.active",CNC_Scenario_GetGameActive(),cnc_scenario_td_get_game_active());
	}
	CheckRecords("lose_quit");

	// --- Do_Restart ---
	ResetBoth();
	{
		CNC_Scenario_SetScenarioName("SCG03EA"); cnc_scenario_td_set_scenario_name("SCG03EA");
		CNC_Scenario_SetMouseStateReturn(1); cnc_scenario_td_set_mouse_state_return(1);
		CNC_Scenario_SetMapCellSize(128,128); cnc_scenario_td_set_map_cell_size(128,128);
		Do_Restart(); cnc_scenario_td_do_restart();
	}
	CheckRecords("restart");

	// --- Restate_Mission ---
	ResetBoth();
	{
		CNC_Scenario_SetBriefingText("OBJECTIVE TEXT"); cnc_scenario_td_set_briefing_text("OBJECTIVE TEXT");
		CNC_Scenario_SetBriefMovie("BRIEF.VQA"); cnc_scenario_td_set_brief_movie("BRIEF.VQA");
		CNC_Scenario_SetActionMovie("ACTION.VQA"); cnc_scenario_td_set_action_movie("ACTION.VQA");
		CNC_Scenario_SetCCFileAvailReturn(1); cnc_scenario_td_set_ccfile_avail_return(1);
		CNC_Scenario_SetMsgBoxReturn(1); cnc_scenario_td_set_msgbox_return(1);
		bool okc = Restate_Mission("SCG03EA",TXT_OK,TXT_NONE);
		unsigned okr = cnc_scenario_td_restate_mission("SCG03EA",TXT_OK,TXT_NONE);
		CHECK_EQ("restate.yes",okr,okc?1:0);
		CNC_Scenario_SetCCFileAvailReturn(0); cnc_scenario_td_set_ccfile_avail_return(0);
		CNC_Scenario_SetMsgBoxReturn(0); cnc_scenario_td_set_msgbox_return(0);
		bool okc2 = Restate_Mission("SCG03EA",TXT_OK,TXT_NONE);
		unsigned okr2 = cnc_scenario_td_restate_mission("SCG03EA",TXT_OK,TXT_NONE);
		CHECK_EQ("restate.nobrief",okr2,okc2?1:0);
		CHECK_EQ("restate.nobrief_val",okc2?1:0,1);
		CNC_Scenario_SetBriefingText(""); cnc_scenario_td_set_briefing_text("");
		bool okc3 = Restate_Mission("SCG03EA",TXT_OK,TXT_NONE);
		unsigned okr3 = cnc_scenario_td_restate_mission("SCG03EA",TXT_OK,TXT_NONE);
		CHECK_EQ("restate.empty",okr3,okc3?1:0);
	}
	CheckRecords("restate");

	// --- Fixup_Scenario ---
	ResetBoth();
	{
		CNC_Scenario_SetInfantryType(2,1,0); cnc_scenario_td_set_infantry_type(2,1,0);
		CNC_Scenario_SetInfantryType(3,0,0); cnc_scenario_td_set_infantry_type(3,0,0);
		CNC_Scenario_SetPlayerActLike(HOUSE_GOOD); cnc_scenario_td_set_player_actlike(HOUSE_GOOD);
		CNC_Scenario_SetScenario(8); cnc_scenario_td_set_scenario(8);
		CNC_Scenario_SetScenVar(SCEN_VAR_B); cnc_scenario_td_set_scen_var(SCEN_VAR_B);
		CNC_Scenario_SetSpecial(0,1); cnc_scenario_td_set_special(0,1);
		Fixup_Scenario(); cnc_scenario_td_fixup_scenario();
		CHECK_EQ("fixup.avoid2",CNC_Scenario_GetInfantryAvoiding(2),cnc_scenario_td_get_infantry_avoiding(2));
		CHECK_EQ("fixup.avoid2_val",CNC_Scenario_GetInfantryAvoiding(2),1);
		CHECK_EQ("fixup.primary",CNC_Scenario_GetAircraftPrimary(AIRCRAFT_ORCA),cnc_scenario_td_get_aircraft_primary(AIRCRAFT_ORCA));
		CHECK_EQ("fixup.primary_val",CNC_Scenario_GetAircraftPrimary(AIRCRAFT_ORCA),WEAPON_DRAGON);
		CHECK_EQ("fixup.weap",CNC_Scenario_GetBuildingMaxStrength(STRUCT_WEAP),cnc_scenario_td_get_building_max_strength(STRUCT_WEAP));
		CHECK_EQ("fixup.weap_val",CNC_Scenario_GetBuildingMaxStrength(STRUCT_WEAP),520);
		CHECK_EQ("fixup.pre",CNC_Scenario_GetUnitPre(UNIT_APC),cnc_scenario_td_get_unit_pre(UNIT_APC));
		CHECK_EQ("fixup.pre_val",CNC_Scenario_GetUnitPre(UNIT_APC),STRUCTF_REPAIR);
	}
	CheckRecords("fixup");

	ResetBoth();
	{
		CNC_Scenario_SetInfantryType(2,1,1); cnc_scenario_td_set_infantry_type(2,1,1);
		CNC_Scenario_SetUnitPre(UNIT_APC,STRUCTF_REPAIR|8); cnc_scenario_td_set_unit_pre(UNIT_APC,STRUCTF_REPAIR|8);
		CNC_Scenario_SetScenario(72); cnc_scenario_td_set_scenario(72);
		Fixup_Scenario(); cnc_scenario_td_fixup_scenario();
		CHECK_EQ("fixup72.avoid2_val",CNC_Scenario_GetInfantryAvoiding(2),0);
		CHECK_EQ("fixup72.primary_val",CNC_Scenario_GetAircraftPrimary(AIRCRAFT_ORCA),WEAPON_OBELISK_LASER);
		CHECK_EQ("fixup72.weap_val",CNC_Scenario_GetBuildingMaxStrength(STRUCT_WEAP),400);
		CHECK_EQ("fixup72.pre_val",CNC_Scenario_GetUnitPre(UNIT_APC),8);
	}
	CheckRecords("fixup72");

	printf("scenario_diff: %d checks, %d failures\n", Checks, Failures);
	return Failures ? 1 : 0;
}
