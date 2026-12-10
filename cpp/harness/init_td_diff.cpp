// Differential test: game startup from TIBERIANDAWN/INIT.CPP vs the cpp2rust
// translation.
//
// `INIT.CPP` includes `function.h` (the umbrella) and friends. Measured
// with `tools/measure_units.py --defines shipped`, the unit is 1192 own
// live lines; `tools/prepare_init_td.py` routes the umbrellas at
// `cpp/extracted/init_td/initstub.h`, whose recorder closure (heaps,
// mixfiles, session/scenario/special/rules/options, palettes, pages,
// remap schemes, theme, DDE/winsock, DVD registry) is translated with the
// unit, so both halves run the same closure and this harness compares the
// module's own logic.
//
// What is swept: `Obfuscate`/`Calculate_CRC` (including the shipped pin
// `Obfuscate("FROMINSTALL") == PARM_INSTALL`), `Parse_Command_Line` over
// option strings, recording save/load byte streams, `Init_Game` end to
// end (remap tables included), `Uninit_Game`, and `Select_Game` menu
// paths that terminate (exit, start new game, new scenario, bonus,
// debug-map) -- comparing the stub recorder, the reached globals and
// the remap tables after every case. Cases that would loop forever on
// a fixed Main_Menu result (intro/load/multiplayer/fame/timeout) are
// not swept.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/init_td \
//     -isystem cpp/win32shim cpp/harness/init_diff.cpp \
//     cpp/extracted/init_td/init_td.cpp cpp/extracted/init_td/initstub.cpp \
//     rust/target/release/libcnc_init_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_init_td_diff
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string>
#include <vector>

#include "initstub.h"

cnc_long Obfuscate(char const * s);
bool Parse_Command_Line(int argc, char * argv[]);
bool Init_Game(int argc, char * argv[]);
bool Select_Game(bool fade);
void Init_Random(void);
void Save_Recording_Values(void);
void Load_Recording_Values(void);
void Uninit_Game(void);
extern int UnitBuildPenalty;
extern "C" int32_t RandNumb;

// C ABI of the Rust translation (`rust/cnc_init_td/src/abi.rs`).
extern "C" {
int64_t cnc_init_td_obfuscate(char const * s);
int64_t cnc_init_td_calculate_crc(void * buffer, int64_t len);
int cnc_init_td_parse_command_line(int argc, char ** argv);
int cnc_init_td_init_game(int argc, char ** argv);
int cnc_init_td_select_game(int fade);
int cnc_init_td_save_recording_values(void * file);
int cnc_init_td_load_recording_values(void * file);
void cnc_init_td_uninit_game(void);
void cnc_init_td_set_record_file(void const * file);
int cnc_init_td_record_snapshot(unsigned char * out, int len);
void * cnc_init_td_file_new(char const * name);
void cnc_init_td_file_free(void * file);
int cnc_init_td_file_snapshot(void const * file, unsigned char * out, int len);
void cnc_init_td_stub_reset(void);
void cnc_init_td_stub_set(int id, int64_t value);
void cnc_init_td_set_state(int id, int64_t value);
void cnc_init_td_set_scenario_name(char const * name);
void cnc_init_td_stub_set_pixel(int x, int y, int v);
int cnc_init_td_stub_snapshot(int64_t * out, int len);
int cnc_init_td_state_snapshot(int64_t * out, int len);
int cnc_init_td_remaps_snapshot(int64_t * out, int len);
void cnc_init_td_reset_all(void);
}

static int failures = 0;
static int checks = 0;

static void check_eq(const char * what, int64_t cpp_v, int64_t rs_v) {
	checks++;
	if (cpp_v != rs_v) {
		failures++;
		printf("FAIL %s: cpp=%lld rust=%lld\n", what,
		       (long long)cpp_v, (long long)rs_v);
	}
}

static void check_arr(const char * what, int64_t const * a, int64_t const * b, int n) {
	for (int i = 0; i < n; i++) {
		checks++;
		if (a[i] != b[i]) {
			failures++;
			printf("FAIL %s[%d]: cpp=%lld rust=%lld\n", what, i,
			       (long long)a[i], (long long)b[i]);
			if (failures > 40) return;
		}
	}
}

static void scheme_values_cpp(RemapControlType const & s, std::vector<int64_t> & v) {
	for (int i = 0; i < 256; i++) v.push_back(s.RemapTable[i]);
	for (int i = 0; i < 32; i++) v.push_back(s.FontRemap[i]);
	v.push_back(s.BrightColor);
	v.push_back(s.Color);
	v.push_back(s.Shadow);
	v.push_back(s.Background);
	v.push_back(s.Corners);
	v.push_back(s.Highlight);
	v.push_back(s.Bright);
	v.push_back(s.Underline);
	v.push_back(s.Bar);
	v.push_back(s.Box);
}

static void stub_snapshot_cpp(int64_t * out) {
	InitStubRecord const & r = StubRecord;
	int64_t v[] = {
		r.MFCDNews, r.MFCDCache, r.ThemeQueue, r.ThemeFade, r.MsgBox,
		r.PlayMovie, r.HeapSet, r.HeapClear, r.CCPtrSet, r.InitHeap,
		r.OneTime, r.ForceCD, r.LastMovie, r.LastTheme, r.LastMsg1,
		r.LastMsg2, r.LastMsg3, r.LastHeapSize, r.SetSocketCount,
		r.LastSocket, r.EmergencyExitCount, r.ProgEndCount,
		r.MessageBoxResult, r.MainMenuResult, r.DifficultyResult,
		r.ForceCDResult, r.AftermathInstalled, r.CounterstrikeInstalled,
		r.WinsockInitResult, r.DDEInfo, r.LoadOptionsResult,
		r.StartScenarioResult, r.ExpansionDialogResult,
		r.InitNetworkResult, r.RemoteConnectResult, r.RegInstalled,
		r.RegValue,
	};
	memcpy(out, v, sizeof(v));
}

static void state_snapshot_cpp(int64_t * out, int len) {
	std::vector<int64_t> v;
	SessionClass const & s = Session;
	v.push_back(s.Type);
	v.push_back(s.MaxPlayers);
	v.push_back(s.GamesPlayed);
	v.push_back(s.NumScores);
	v.push_back(s.CurGame);
	for (int i = 0; i < MAX_MULTI_NAMES; i++) {
		v.push_back(s.Score[i].Wins);
		int nl = 0;
		while (s.Score[i].Name[nl] && nl < 32) nl++;
		v.push_back(nl);
		for (int k = 0; k < MAX_MULTI_GAMES; k++) v.push_back(s.Score[i].Kills[k]);
	}
	v.push_back(s.ObiWan);
	v.push_back(s.ProcessTicks);
	v.push_back(s.ProcessFrames);
	v.push_back(s.DesiredFrameRate);
	v.push_back(s.Play);
	v.push_back(s.Record);
	v.push_back(s.LoadGame);
	v.push_back(s.Attract);
	v.push_back(s.IsBridge);
	v.push_back(s.NetStealth);
	v.push_back(s.NetProtect);
	v.push_back(s.AllowSolo);
	v.push_back(s.ModemType);
	for (int i = 0; i < 4; i++) v.push_back(s.BridgeNet.Net[i]);
	for (int i = 0; i < 6; i++) v.push_back(s.BridgeNet.Node[i]);
	v.push_back(s.ScenarioIsOfficial);
	ScenarioClass const & sc = Scen;
	v.push_back(sc.Theater);
	v.push_back(sc.CDifficulty);
	v.push_back(sc.Difficulty);
	v.push_back(sc.CarryOverMoney);
	v.push_back(sc.Scenario);
	v.push_back(sc.RandomNumber);
	v.push_back(sc.MissionTimer.Remaining);
	for (int i = 0; i < 16; i++) v.push_back((int64_t)sc.ScenarioName[i]);
	v.push_back(Special.IsShadowGrow);
	v.push_back(Special.IsSpeedBuild);
	v.push_back(Special.IsFromInstall);
	v.push_back(Special.IsCaptureTheFlag);
	v.push_back(Special.IsInert);
	v.push_back(Special.IsThreePoint);
	v.push_back(Special.IsTGrowth);
	v.push_back(Special.IsTSpread);
	v.push_back(Special.IsFromWChat);
	v.push_back(Rule.MaxPlayers);
	v.push_back(Rule.VesselMax);
	v.push_back(Rule.UnitMax);
	v.push_back(Rule.FactoryMax);
	v.push_back(Rule.TerrainMax);
	v.push_back(Rule.TemplateMax);
	v.push_back(Rule.SmudgeMax);
	v.push_back(Rule.OverlayMax);
	v.push_back(Rule.InfantryMax);
	v.push_back(Rule.BulletMax);
	v.push_back(Rule.BuildingMax);
	v.push_back(Rule.AnimMax);
	v.push_back(Rule.AircraftMax);
	v.push_back(Rule.TriggerMax);
	v.push_back(Rule.TeamTypeMax);
	v.push_back(Rule.TeamMax);
	v.push_back(Rule.TrigTypeMax);
	v.push_back(Rule.ProcessCount);
	v.push_back(Options.ScoreVolume);
	v.push_back(Options.MultiScoreVolume);
	v.push_back(Options.ScenarioIndex);
	v.push_back(Debug_Map);
	v.push_back(Debug_Unshroud);
	v.push_back(Debug_Flag);
	v.push_back(Debug_Quiet);
	v.push_back(Debug_Playtest);
	v.push_back(GameActive);
	v.push_back(Frame);
	v.push_back(PlayerWins);
	v.push_back(PlayerLoses);
	v.push_back(IsTanyaDead);
	v.push_back(SaveTanya);
	v.push_back(BuildLevel);
	v.push_back(Seed);
	v.push_back(CustomSeed);
	v.push_back(Whom);
	v.push_back(AntsEnabled);
	v.push_back(NewUnitsEnabled);
	v.push_back(SecretUnitsEnabled);
	v.push_back(bAftermathMultiplayer);
	v.push_back(RequiredCD);
	v.push_back(ScreenHeight);
	v.push_back(CurrentCD);
	v.push_back(ScoresPresent);
	v.push_back(SampleType);
	v.push_back(MouseInstalled);
	v.push_back(RunningAsDLL);
	v.push_back(RunningFromEditor);
	v.push_back(SpawnedFromWChat);
	v.push_back(Server);
	v.push_back(NewMaxAheadFrame1);
	v.push_back(NewMaxAheadFrame2);
	v.push_back(RandNumb);
	v.push_back(UnitBuildPenalty);
	v.push_back(CryptRandom.ByteCount);
	v.push_back(CryptRandom.BitCount);
	v.push_back(CryptRandom.Accum);
	int tut = 0;
	for (int i = 0; i < 225; i++) if (TutorialText[i]) tut++;
	v.push_back(tut);
	int nm = 0;
	for (int i = 0; i < 25; i++) if (NameOverride[i]) nm++;
	v.push_back(nm);
	v.push_back(NameIDOverride[0]);
	v.push_back(FastKey.Value);
	v.push_back(GameToPlay);
	v.push_back(ModemGameToPlay);
	v.push_back(CommProtocol);
	v.push_back(PlaybackGame);
	v.push_back(RecordGame);
	v.push_back(AllowAttract);
	v.push_back((int64_t)FrameSendRate);
	v.push_back((int64_t)MPlayerMaxAhead);
	v.push_back(MPlayerPrefColor);
	v.push_back(MPlayerColorIdx);
	v.push_back(MPlayerHouse);
	v.push_back(MPlayerLocalID);
	v.push_back(MPlayerCount);
	v.push_back(MPlayerCredits);
	v.push_back(MPlayerSolo);
	v.push_back(MPlayerUnitCount);
	v.push_back(MPlayerBlitz);
	v.push_back(MPlayerObiWan);
	v.push_back(MPlayerGamesPlayed);
	v.push_back(MPlayerNumScores);
	v.push_back(MPlayerWinner);
	v.push_back(MPlayerCurGame);
	v.push_back(GameInFocus);
	v.push_back(BreakoutAllowed);
	v.push_back(DesiredFrameRate);
	v.push_back(CarryOverMoney);
	v.push_back(IsV107);
	v.push_back(IsBridge);
	v.push_back(NetProtect);
	v.push_back(MMXAvailable);
	v.push_back(SuperRecord);
	v.push_back(NetStealth);
	v.push_back(ProcessTicks);
	v.push_back(ProcessFrames);
	v.push_back(AreThingiesEnabled);
	v.push_back(ScenarioInit);
	v.push_back(ScenPlayer);
	v.push_back(ScenDir);
	v.push_back((int64_t)Scenario);
	for (int i = 0; i < 4; i++) v.push_back(BridgeNet.Net[i]);
	for (int i = 0; i < 6; i++) v.push_back(BridgeNet.Node[i]);
	for (int i = 0; i < 16; i++) v.push_back((int64_t)ScenarioName[i]);
	v.push_back(RecordFile.DataLen);
	v.push_back(RecordFile.Pos);
	v.resize((size_t)len, 0);
	memcpy(out, v.data(), sizeof(int64_t) * (size_t)len);
}

static void remaps_snapshot_cpp(int64_t * out) {
	std::vector<int64_t> v;
	for (int i = 0; i < PCOLOR_COUNT; i++) scheme_values_cpp(ColorRemaps[i], v);
	scheme_values_cpp(GreyScheme, v);
	scheme_values_cpp(MetalScheme, v);
	memcpy(out, v.data(), sizeof(int64_t) * v.size());
}

static void reset_cpp(void) {
	Session = SessionClass();
	Scen = ScenarioClass();
	memset(Scen.ScenarioName, 0, sizeof(Scen.ScenarioName));  // ctor clears only [0]
	Special.Init();
	Rule = RulesClass();
	Options = GameOptionsClass();
	Debug_Map = Debug_Unshroud = Debug_Flag = Debug_Quiet = Debug_Playtest = false;
	GameActive = false;
	Frame = 0;
	PlayerWins = PlayerLoses = false;
	IsTanyaDead = SaveTanya = false;
	BuildLevel = 0;
	Seed = 0;
	CustomSeed = 0;
	Whom = HOUSE_GOOD;
	AntsEnabled = NewUnitsEnabled = SecretUnitsEnabled = false;
	bAftermathMultiplayer = false;
	RequiredCD = 0;
	ScreenHeight = 400;
	CurrentCD = 0;
	ScoresPresent = false;
	SampleType = 0;
	MouseInstalled = true;
	RunningAsDLL = RunningFromEditor = SpawnedFromWChat = false;
	Server = false;
	NewMaxAheadFrame1 = NewMaxAheadFrame2 = 0;
	RandNumb = 0;
	UnitBuildPenalty = 0;
	CryptRandom = StubRandomClass();
	for (int i = 0; i < 225; i++) TutorialText[i] = NULL;
	for (int i = 0; i < 25; i++) NameOverride[i] = NULL, NameIDOverride[i] = 0;
	HidPage = GraphicBufferClass();
	SeenPage = GraphicBufferClass();
	VisiblePage = GraphicBufferClass();
	HiddenPage = GraphicBufferClass();
	CCPalette = (unsigned char *)malloc(768);
	memset(CCPalette, 0, 768);
	WhitePalette = (unsigned char *)malloc(768);
	memset(WhitePalette, 0, 768);
	BlackPalette = (unsigned char *)malloc(768);
	memset(BlackPalette, 0, 768);
	GamePalette = (unsigned char *)malloc(768);
	memset(GamePalette, 0, 768);
	OriginalPalette = (unsigned char *)malloc(768);
	memset(OriginalPalette, 0, 768);
	Palette = (unsigned char *)malloc(768);
	memset(Palette, 0, 768);
	memset(CurrentPalette, 0, sizeof(CurrentPalette));
	for (int i = 0; i < PCOLOR_COUNT; i++) ColorRemaps[i] = RemapControlType();
	GreyScheme = RemapControlType();
	MetalScheme = RemapControlType();
	FastKey = PKey();
	SlowKey = PKey();
	MainMix = ConquerMix = GeneralMix = MoviesMix = ScoreMix = NULL;
	SystemStrings = NULL;
	DebugStrings = NULL;
	GadgetClass::SchemePtr = NULL;
	Map = DisplayClass();
	GameToPlay = GAME_NORMAL;
	ModemGameToPlay = MODEM_NULL_HOST;
	CommProtocol = COMM_PROTOCOL_SINGLE_NO_COMP;
	PlaybackGame = RecordGame = AllowAttract = 0;
	FrameSendRate = 0;
	MPlayerMaxAhead = 0;
	MPlayerPrefColor = MPlayerColorIdx = 0;
	MPlayerHouse = HOUSE_NONE;
	MPlayerLocalID = 0;
	MPlayerCount = MPlayerBases = MPlayerCredits = MPlayerTiberium = MPlayerGoodies = MPlayerGhosts = MPlayerSolo = MPlayerUnitCount = 0;
	MPlayerBlitz = MPlayerObiWan = MPlayerGamesPlayed = MPlayerNumScores = MPlayerWinner = MPlayerCurGame = 0;
	GameInFocus = BreakoutAllowed = IsV107 = NetProtect = MMXAvailable = NetStealth = AreThingiesEnabled = false;
	DesiredFrameRate = CarryOverMoney = IsBridge = SuperRecord = ProcessTicks = ProcessFrames = ScenarioInit = 0;
	ScenPlayer = SCEN_PLAYER_NONE;
	ScenDir = SCEN_DIR_NONE;
	Scenario = 0;
	BridgeNet = IPXAddressClass();
	ScenarioName[0] = 0;
	RecordFile = CCFileClass();
	Stub_ResetRecord();
}

static void compare_all(const char * what) {
	static int64_t a[4096], b[4096];
	stub_snapshot_cpp(a);
	cnc_init_td_stub_snapshot(b, 37);
	check_arr(what, a, b, 37);
	state_snapshot_cpp(a, 284);
	cnc_init_td_state_snapshot(b, 284);
	check_arr(what, a, b, 284);
	remaps_snapshot_cpp(a);
	cnc_init_td_remaps_snapshot(b, 13 * 298);
	check_arr(what, a, b, 13 * 298);
}

static std::vector<char *> make_argv(std::vector<std::string> & storage) {
	std::vector<char *> argv;
	for (auto & s : storage) argv.push_back(&s[0]);
	return argv;
}

int main(void) {
	setvbuf(stdout, NULL, _IONBF, 0);
	// --- Obfuscate / Calculate_CRC pins and sweep ---
	{
		const char * words[] = {"", "A", "HELLO", "FROMINSTALL", "PLAYTEST",
			"hello world", "A23456789012345678901234567890", "MixedCASE123!@#", 0};
		for (int i = 0; words[i]; i++) {
			int64_t c = Obfuscate(words[i]);
			int64_t r = cnc_init_td_obfuscate(words[i]);
			char what[64];
			snprintf(what, sizeof(what), "obfuscate[%d]", i);
			check_eq(what, c, r);
		}
		check_eq("pin FROMINSTALL cpp", (int64_t)(uint32_t)PARM_INSTALL,
		         (int64_t)(uint32_t)Obfuscate("FROMINSTALL"));
		check_eq("pin FROMINSTALL rust", (int64_t)(uint32_t)PARM_INSTALL,
		         (int64_t)(uint32_t)cnc_init_td_obfuscate("FROMINSTALL"));
		for (int len = 0; len <= 20; len++) {
			unsigned char buf[32];
			for (int i = 0; i < 32; i++) buf[i] = (unsigned char)(i * 37 + len);
			check_eq("crc", Calculate_CRC(buf, len),
			         cnc_init_td_calculate_crc(buf, len));
		}
	}

	// --- Parse_Command_Line ---
	{
		std::vector<std::vector<std::string>> cases = {
			{"RA95.EXE"},
			{"RA95.EXE", "-480"},
			{"RA95.EXE", "-STEALTH"},
			{"RA95.EXE", "-ATTRACT"},
			{"RA95.EXE", "-MESSAGES"},
			{"RA95.EXE", "-SOCKET5"},
			{"RA95.EXE", "-SOCKET0"},
			{"RA95.EXE", "-DESTNET:1.2.3.4.5.6"},
			{"RA95.EXE", "-XQ"},
			{"RA95.EXE", "-X?"},
			{"RA95.EXE", "-?"},
			{"RA95.EXE", "/h"},
			{"RA95.EXE", "FROMINSTALL"},
			{"RA95.EXE", "\"-480\""},
			{"RA95.EXE", "-CDX:\\"},
			{"RA95.EXE", "-480", "-STEALTH", "-ATTRACT"},
		};
		for (size_t ci = 0; ci < cases.size(); ci++) {
			reset_cpp();
			cnc_init_td_reset_all();
			std::vector<std::string> storage = cases[ci];
			std::vector<char *> argv = make_argv(storage);
			bool c = Parse_Command_Line((int)argv.size(), argv.data());
			// Rust side needs its own mutable copies (same contents).
			std::vector<std::string> storage2 = cases[ci];
			std::vector<char *> argv2 = make_argv(storage2);
			int r = cnc_init_td_parse_command_line((int)argv2.size(), argv2.data());
			char what[64];
			snprintf(what, sizeof(what), "parse[%d] ret", (int)ci);
			check_eq(what, c ? 1 : 0, r);
			snprintf(what, sizeof(what), "parse[%d]", (int)ci);
			compare_all(what);
		}
	}

	// --- Recording save/load (TD global RecordFile) ---
	{
		reset_cpp();
		cnc_init_td_reset_all();
		BuildLevel = 7;
		Debug_Unshroud = true;
		Seed = 424242;
		Scen.Scenario = 3;
		strcpy(Scen.ScenarioName, "SCG01EA.INI");
		Whom = HOUSE_USSR;
		Special.IsFromInstall = true;
		Options.ScoreVolume = 777;
		Options.MultiScoreVolume = 555;
		Session.Type = GAME_MODEM;
		GameToPlay = GAME_MODEM;
		MPlayerPrefColor = 5;
		MPlayerColorIdx = 2;
		MPlayerHouse = HOUSE_BAD;
		MPlayerLocalID = 9;
		MPlayerCount = 4;
		MPlayerBases = 1;
		MPlayerCredits = 9000;
		MPlayerTiberium = 3;
		MPlayerGoodies = 1;
		MPlayerGhosts = 0;
		MPlayerUnitCount = 44;
		cnc_init_td_set_state(10, 7);
		cnc_init_td_set_state(37, 1);
		cnc_init_td_set_state(0, 424242);
		cnc_init_td_set_state(24, 3);
		cnc_init_td_set_scenario_name("SCG01EA.INI");
		cnc_init_td_set_state(9, HOUSE_USSR);
		cnc_init_td_set_state(7, 1);
		cnc_init_td_set_state(34, 777);
		cnc_init_td_set_state(35, 555);
		cnc_init_td_set_state(2, GAME_MODEM);
		cnc_init_td_set_state(40, GAME_MODEM);
		cnc_init_td_set_state(42, 5);
		cnc_init_td_set_state(43, 2);
		cnc_init_td_set_state(44, HOUSE_BAD);
		cnc_init_td_set_state(45, 9);
		cnc_init_td_set_state(46, 4);
		cnc_init_td_set_state(47, 9000);
		cnc_init_td_set_state(48, 3);
		cnc_init_td_set_state(49, 1);
		cnc_init_td_set_state(50, 0);
		cnc_init_td_set_state(51, 44);
		cnc_init_td_set_state(53, 1);
		RecordFile.DataLen = 0;
		RecordFile.Pos = 0;
		void * rfile = cnc_init_td_file_new(NULL);
		cnc_init_td_set_record_file(rfile);
		Save_Recording_Values();
		int r1 = cnc_init_td_save_recording_values(rfile);
		check_eq("record save ret", 1, r1);
		unsigned char cbuf[8192], rbuf[8192];
		int cn = (int)RecordFile.DataLen;
		int rn = cnc_init_td_record_snapshot(rbuf, sizeof(rbuf));
		check_eq("record save len", cn, rn);
		memcpy(cbuf, RecordFile.Data, (size_t)cn);
		checks++;
		if (cn != rn || memcmp(cbuf, rbuf, (size_t)cn) != 0) {
			failures++;
			printf("FAIL record bytes: cpp_len=%d rust_len=%d\n", cn, rn);
		}
		// Scramble, then load back on both sides from the saved bytes.
		BuildLevel = 0; Debug_Unshroud = false; Seed = 0; Scen.Scenario = 0;
		Scen.ScenarioName[0] = 0; Whom = HOUSE_GOOD;
		Special.Init(); Options.ScoreVolume = 0; Options.MultiScoreVolume = 0;
		Session.Type = GAME_NORMAL;
		GameToPlay = GAME_NORMAL;
		MPlayerPrefColor = MPlayerColorIdx = 0;
		MPlayerHouse = HOUSE_NONE;
		MPlayerLocalID = 0;
		MPlayerCount = MPlayerBases = MPlayerCredits = MPlayerTiberium = MPlayerGoodies = MPlayerGhosts = MPlayerUnitCount = 0;
		cnc_init_td_set_state(10, 0);
		cnc_init_td_set_state(37, 0);
		cnc_init_td_set_state(0, 0);
		cnc_init_td_set_state(24, 0);
		cnc_init_td_set_scenario_name("");
		cnc_init_td_set_state(9, HOUSE_GOOD);
		cnc_init_td_set_state(29, 0);
		cnc_init_td_set_state(34, 0);
		cnc_init_td_set_state(35, 0);
		cnc_init_td_set_state(2, GAME_NORMAL);
		cnc_init_td_set_state(40, GAME_NORMAL);
		cnc_init_td_set_state(42, 0);
		cnc_init_td_set_state(43, 0);
		cnc_init_td_set_state(44, HOUSE_NONE);
		cnc_init_td_set_state(45, 0);
		cnc_init_td_set_state(46, 0);
		cnc_init_td_set_state(47, 0);
		cnc_init_td_set_state(48, 0);
		cnc_init_td_set_state(49, 0);
		cnc_init_td_set_state(50, 0);
		cnc_init_td_set_state(51, 0);
		cnc_init_td_set_state(53, 0);
		memcpy(RecordFile.Data, cbuf, (size_t)cn);
		RecordFile.DataLen = cn;
		RecordFile.Pos = 0;
		memcpy(((CCFileClass *)rfile)->Data, cbuf, (size_t)cn);
		((CCFileClass *)rfile)->DataLen = cn;
		((CCFileClass *)rfile)->Pos = 0;
		cnc_init_td_set_record_file(rfile);
		Load_Recording_Values();
		int r2 = cnc_init_td_load_recording_values(rfile);
		check_eq("record load ret", 1, r2);
		compare_all("record load");
		cnc_init_td_file_free(rfile);
	}

	// --- Init_Game end to end ---
	{
		reset_cpp();
		cnc_init_td_reset_all();
		for (int y = 0; y < 16; y++)
			for (int x = 0; x < 16; x++) {
				int v = (x * 7 + y * 13) & 0xff;
				HidPage.Set_Pixel(x, y, v);
				cnc_init_td_stub_set_pixel(x, y, v);
			}
		GameInFocus = true;
		cnc_init_td_set_state(52, 1);
		std::vector<std::string> storage = {"RA95.EXE"};
		std::vector<char *> argv = make_argv(storage);
		bool c = Init_Game((int)argv.size(), argv.data());
		std::vector<std::string> storage2 = {"RA95.EXE"};
		std::vector<char *> argv2 = make_argv(storage2);
		int r = cnc_init_td_init_game((int)argv2.size(), argv2.data());
		check_eq("init_game ret", c ? 1 : 0, r);
		compare_all("init_game");
		// Uninit_Game after the heap setup.
		Uninit_Game();
		cnc_init_td_uninit_game();
		compare_all("uninit_game");
	}

	// --- Select_Game terminating menu paths ---
	{
		struct Cfg { int menu; int expansion; int debug_map; const char * name; };
		Cfg cfgs[] = {
			{5, 0, 0, "select exit"},
			{0, 0, 0, "select start"},
			{5, 0, 1, "select debugmap"},
		};
		for (int i = 0; i < 3; i++) {
			reset_cpp();
			cnc_init_td_reset_all();
			StubRecord.MainMenuResult = cfgs[i].menu;
			StubRecord.ExpansionDialogResult = cfgs[i].expansion != 0;
			Debug_Map = cfgs[i].debug_map != 0;
			CustomSeed = 999;
			cnc_init_td_stub_set(1, cfgs[i].menu);
			cnc_init_td_stub_set(10, cfgs[i].expansion);
			cnc_init_td_set_state(16, cfgs[i].debug_map);
			cnc_init_td_set_state(1, 999);
			bool c = Select_Game(false);
			int r = cnc_init_td_select_game(0);
			char what[64];
			snprintf(what, sizeof(what), "%s ret", cfgs[i].name);
			check_eq(what, c ? 1 : 0, r);
			compare_all(cfgs[i].name);
		}
	}

	printf("init_td_diff: %d checks, %d failures\n", checks, failures);
	return failures ? 1 : 0;
}
