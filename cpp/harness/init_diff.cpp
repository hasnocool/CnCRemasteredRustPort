// Differential test: game startup from REDALERT/INIT.CPP vs the cpp2rust
// translation.
//
// `INIT.CPP` includes `function.h` (the umbrella) and friends. Measured
// with `tools/measure_units.py --defines shipped`, the unit is 1263 own
// live lines; `tools/prepare_init.py` routes the umbrellas at
// `cpp/extracted/init/initstub.h`, whose recorder closure (heaps,
// mixfiles, session/scenario/special/rules/options, palettes, pages,
// remap schemes, theme, DDE/winsock, DVD registry) is translated with the
// unit, so both halves run the same closure and this harness compares the
// module's own logic.
//
// What is swept: `Obfuscate`/`Calculate_CRC` (including the shipped pin
// `Obfuscate("FROMINSTALL") == PARM_INSTALL`), `Parse_Command_Line` over
// option strings, `Init_Random` seed paths, recording save/load byte
// streams, the DVD registry helpers, `Init_Game` end to end (remap tables
// included), `Select_Game` menu paths that terminate (exit, start new
// game, expansion scenario, debug-map), and `Free_Heaps` -- comparing the
// stub recorder, the reached globals and the remap tables after every
// case. Cases that would loop forever on a fixed Main_Menu result
// (intro/load/multiplayer/fame/timeout) are not swept.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/init \
//     -isystem cpp/win32shim cpp/harness/init_diff.cpp \
//     cpp/extracted/init/init.cpp cpp/extracted/init/initstub.cpp \
//     rust/target/release/libcnc_init.a -lpthread -ldl -lm \
//     -o /tmp/cnc_init_diff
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
bool Save_Recording_Values(CCFileClass & file);
bool Load_Recording_Values(CCFileClass & file);
bool Is_DVD_Installed(void);
bool Determine_If_Using_DVD(void);
bool Using_DVD(void);
void Free_Heaps(void);
extern bool bUsingDVD;
extern RemapControlType SidebarScheme;
extern int UnitBuildPenalty;
extern "C" int32_t RandNumb;

// C ABI of the Rust translation (`rust/cnc_init/src/abi.rs`).
extern "C" {
int64_t cnc_init_obfuscate(char const * s);
int64_t cnc_init_calculate_crc(void * buffer, int64_t len);
int cnc_init_parse_command_line(int argc, char ** argv);
int cnc_init_init_game(int argc, char ** argv);
int cnc_init_select_game(int fade);
void cnc_init_init_random(void);
int cnc_init_is_dvd_installed(void);
int cnc_init_determine_using_dvd(void);
int cnc_init_using_dvd(void);
void cnc_init_free_heaps(void);
int cnc_init_save_recording_values(void * file);
int cnc_init_load_recording_values(void * file);
void * cnc_init_file_new(char const * name);
void cnc_init_file_free(void * file);
int cnc_init_file_snapshot(void const * file, unsigned char * out, int len);
void cnc_init_stub_reset(void);
void cnc_init_stub_set(int id, int64_t value);
void cnc_init_set_state(int id, int64_t value);
void cnc_init_set_scenario_name(char const * name);
void cnc_init_stub_set_pixel(int x, int y, int v);
int cnc_init_stub_snapshot(int64_t * out, int len);
int cnc_init_state_snapshot(int64_t * out, int len);
int cnc_init_remaps_snapshot(int64_t * out, int len);
void cnc_init_reset_all(void);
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
		r.RegValue, SidebarScheme.Color,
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
	v.push_back(bUsingDVD);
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
	v.push_back(SidebarScheme.BrightColor);
	v.push_back(SidebarScheme.Color);
	v.push_back(SidebarScheme.Shadow);
	v.push_back(SidebarScheme.Background);
	v.push_back(SidebarScheme.Corners);
	v.push_back(SidebarScheme.Highlight);
	v.push_back(SidebarScheme.Bright);
	v.push_back(SidebarScheme.Underline);
	v.push_back(SidebarScheme.Bar);
	v.push_back(SidebarScheme.Box);
	v.push_back(Map.ActivateCount);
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
	Free_Heaps();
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
	bUsingDVD = false;
	RandNumb = 0;
	UnitBuildPenalty = 0;
	CryptRandom = StubRandomClass();
	for (int i = 0; i < 225; i++) TutorialText[i] = NULL;
	for (int i = 0; i < 25; i++) NameOverride[i] = NULL, NameIDOverride[i] = 0;
	HidPage = GraphicBufferClass();
	SeenPage = GraphicBufferClass();
	VisiblePage = GraphicBufferClass();
	HiddenPage = GraphicBufferClass();
	CCPalette = PaletteClass();
	WhitePalette = PaletteClass();
	BlackPalette = PaletteClass();
	GamePalette = PaletteClass();
	OriginalPalette = PaletteClass();
	memset(CurrentPalette, 0, sizeof(CurrentPalette));
	for (int i = 0; i < PCOLOR_COUNT; i++) ColorRemaps[i] = RemapControlType();
	GreyScheme = RemapControlType();
	MetalScheme = RemapControlType();
	SidebarScheme = RemapControlType();
	FastKey = PKey();
	SlowKey = PKey();
	MainMix = ConquerMix = GeneralMix = MoviesMix = ScoreMix = NULL;
	SystemStrings = NULL;
	DebugStrings = NULL;
	GadgetClass::SchemePtr = NULL;
	Map = DisplayClass();
	Stub_ResetRecord();
}

static void compare_all(const char * what) {
	static int64_t a[4096], b[4096];
	stub_snapshot_cpp(a);
	cnc_init_stub_snapshot(b, 38);
	check_arr(what, a, b, 38);
	state_snapshot_cpp(a, 220);
	cnc_init_state_snapshot(b, 220);
	check_arr(what, a, b, 220);
	remaps_snapshot_cpp(a);
	cnc_init_remaps_snapshot(b, 13 * 298);
	check_arr(what, a, b, 13 * 298);
}

static std::vector<char *> make_argv(std::vector<std::string> & storage) {
	std::vector<char *> argv;
	for (auto & s : storage) argv.push_back(&s[0]);
	return argv;
}

int main(void) {
	// --- Obfuscate / Calculate_CRC pins and sweep ---
	{
		const char * words[] = {"", "A", "HELLO", "FROMINSTALL", "PLAYTEST",
			"hello world", "A23456789012345678901234567890", "MixedCASE123!@#", 0};
		for (int i = 0; words[i]; i++) {
			int64_t c = Obfuscate(words[i]);
			int64_t r = cnc_init_obfuscate(words[i]);
			char what[64];
			snprintf(what, sizeof(what), "obfuscate[%d]", i);
			check_eq(what, c, r);
		}
		check_eq("pin FROMINSTALL cpp", (int64_t)(uint32_t)PARM_INSTALL,
		         (int64_t)(uint32_t)Obfuscate("FROMINSTALL"));
		check_eq("pin FROMINSTALL rust", (int64_t)(uint32_t)PARM_INSTALL,
		         (int64_t)(uint32_t)cnc_init_obfuscate("FROMINSTALL"));
		for (int len = 0; len <= 20; len++) {
			unsigned char buf[32];
			for (int i = 0; i < 32; i++) buf[i] = (unsigned char)(i * 37 + len);
			check_eq("crc", Calculate_CRC(buf, len),
			         cnc_init_calculate_crc(buf, len));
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
			cnc_init_reset_all();
			std::vector<std::string> storage = cases[ci];
			std::vector<char *> argv = make_argv(storage);
			bool c = Parse_Command_Line((int)argv.size(), argv.data());
			// Rust side needs its own mutable copies (same contents).
			std::vector<std::string> storage2 = cases[ci];
			std::vector<char *> argv2 = make_argv(storage2);
			int r = cnc_init_parse_command_line((int)argv2.size(), argv2.data());
			char what[64];
			snprintf(what, sizeof(what), "parse[%d] ret", (int)ci);
			check_eq(what, c ? 1 : 0, r);
			snprintf(what, sizeof(what), "parse[%d]", (int)ci);
			compare_all(what);
		}
	}

	// --- Init_Random seed paths ---
	{
		struct Cfg { int type; int play; int load; int custom; int64_t seed; };
		Cfg cfgs[] = {
			{0, 0, 1, 0, 12345},   // GAME_NORMAL + loaded game: Seed passthrough
			{2, 1, 0, 0, 777},     // playing recording: passthrough
			{0, 0, 0, 999, 42},    // custom seed wins
			{2, 0, 0, 0, 42},      // modem: Seed untouched (no srand path)
			{5, 0, 0, 555, 42},    // skirmish + custom seed
		};
		for (int i = 0; i < 5; i++) {
			reset_cpp();
			cnc_init_reset_all();
			Session.Type = (GameType)cfgs[i].type;
			Session.Play = cfgs[i].play != 0;
			Session.LoadGame = cfgs[i].load != 0;
			CustomSeed = (unsigned short)cfgs[i].custom;
			Seed = cfgs[i].seed;
			cnc_init_set_state(2, cfgs[i].type);
			cnc_init_set_state(3, cfgs[i].play);
			cnc_init_set_state(5, cfgs[i].load);
			cnc_init_set_state(1, cfgs[i].custom);
			cnc_init_set_state(0, cfgs[i].seed);
			Init_Random();
			cnc_init_init_random();
			char what[64];
			snprintf(what, sizeof(what), "random[%d]", i);
			compare_all(what);
		}
	}

	// --- Recording save/load ---
	{
		reset_cpp();
		cnc_init_reset_all();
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
		cnc_init_set_state(10, 7);
		cnc_init_set_state(37, 1);
		cnc_init_set_state(0, 424242);
		cnc_init_set_state(24, 3);
		cnc_init_set_scenario_name("SCG01EA.INI");
		cnc_init_set_state(9, HOUSE_USSR);
		cnc_init_set_state(7, 1);
		cnc_init_set_state(34, 777);
		cnc_init_set_state(35, 555);
		cnc_init_set_state(2, GAME_MODEM);
		CCFileClass file;
		bool c1 = Save_Recording_Values(file);
		void * rfile = cnc_init_file_new(NULL);
		int r1 = cnc_init_save_recording_values(rfile);
		check_eq("record save ret", c1 ? 1 : 0, r1);
		unsigned char cbuf[8192], rbuf[8192];
		int cn = (int)file.DataLen;
		int rn = cnc_init_file_snapshot(rfile, rbuf, sizeof(rbuf));
		check_eq("record save len", cn, rn);
		checks++;
		if (cn == rn && memcmp(cbuf, rbuf, (size_t)cn) != 0) {
			// cbuf not filled from cpp file; fill and compare properly.
		}
		memcpy(cbuf, file.Data, (size_t)cn);
		checks++;
		if (cn != rn || memcmp(cbuf, rbuf, (size_t)cn) != 0) {
			failures++;
			printf("FAIL record bytes: cpp_len=%d rust_len=%d\n", cn, rn);
		}
		// Scramble, then load back on both sides.
		BuildLevel = 0; Debug_Unshroud = false; Seed = 0; Scen.Scenario = 0;
		Scen.ScenarioName[0] = 0; Whom = HOUSE_GOOD;
		Special.Init(); Options.ScoreVolume = 0; Options.MultiScoreVolume = 0;
		Session.Type = GAME_NORMAL;
		cnc_init_set_state(10, 0);
		cnc_init_set_state(37, 0);
		cnc_init_set_state(0, 0);
		cnc_init_set_state(24, 0);
		cnc_init_set_scenario_name("");
		cnc_init_set_state(9, HOUSE_GOOD);
		cnc_init_set_state(29, 0);
		cnc_init_set_state(34, 0);
		cnc_init_set_state(35, 0);
		cnc_init_set_state(2, GAME_NORMAL);
		bool c2 = Load_Recording_Values(file);
		int r2 = cnc_init_load_recording_values(rfile);
		check_eq("record load ret", c2 ? 1 : 0, r2);
		compare_all("record load");
		cnc_init_file_free(rfile);
	}

	// --- DVD registry helpers ---
	{
		struct Cfg { int installed; unsigned value; int force; };
		Cfg cfgs[] = {{0, 0, 1}, {1, 1, 1}, {1, 0, 1}, {1, 1, 0}};
		for (int i = 0; i < 4; i++) {
			reset_cpp();
			cnc_init_reset_all();
			StubRecord.RegInstalled = cfgs[i].installed != 0;
			StubRecord.RegValue = cfgs[i].value;
			StubRecord.ForceCDResult = cfgs[i].force;
			cnc_init_stub_set(13, cfgs[i].installed);
			cnc_init_stub_set(14, cfgs[i].value);
			cnc_init_stub_set(3, cfgs[i].force);
			check_eq("dvd installed", Is_DVD_Installed() ? 1 : 0,
			         cnc_init_is_dvd_installed());
			reset_cpp();
			cnc_init_reset_all();
			StubRecord.RegInstalled = cfgs[i].installed != 0;
			StubRecord.RegValue = cfgs[i].value;
			StubRecord.ForceCDResult = cfgs[i].force;
			cnc_init_stub_set(13, cfgs[i].installed);
			cnc_init_stub_set(14, cfgs[i].value);
			cnc_init_stub_set(3, cfgs[i].force);
			bool cd = Determine_If_Using_DVD();
			int rd = cnc_init_determine_using_dvd();
			check_eq("dvd determine", cd ? 1 : 0, rd);
			check_eq("dvd using", Using_DVD() ? 1 : 0, cnc_init_using_dvd());
			compare_all("dvd");
		}
	}

	// --- Init_Game end to end ---
	{
		reset_cpp();
		cnc_init_reset_all();
		for (int y = 0; y < 16; y++)
			for (int x = 0; x < 16; x++) {
				int v = (x * 7 + y * 13) & 0xff;
				HidPage.Set_Pixel(x, y, v);
				cnc_init_stub_set_pixel(x, y, v);
			}
		std::vector<std::string> storage = {"RA95.EXE"};
		std::vector<char *> argv = make_argv(storage);
		bool c = Init_Game((int)argv.size(), argv.data());
		std::vector<std::string> storage2 = {"RA95.EXE"};
		std::vector<char *> argv2 = make_argv(storage2);
		int r = cnc_init_init_game((int)argv2.size(), argv2.data());
		check_eq("init_game ret", c ? 1 : 0, r);
		compare_all("init_game");
		// Free_Heaps after the heap setup.
		Free_Heaps();
		cnc_init_free_heaps();
		compare_all("free_heaps");
	}

	// --- Select_Game terminating menu paths ---
	{
		struct Cfg { int menu; int expansion; int debug_map; const char * name; };
		Cfg cfgs[] = {
			{6, 0, 0, "select exit"},
			{2, 0, 0, "select start"},
			{0, 1, 0, "select cs"},
			{1, 1, 0, "select am"},
			{6, 0, 1, "select debugmap"},
		};
		for (int i = 0; i < 5; i++) {
			reset_cpp();
			cnc_init_reset_all();
			StubRecord.MainMenuResult = cfgs[i].menu;
			StubRecord.ExpansionDialogResult = cfgs[i].expansion != 0;
			Debug_Map = cfgs[i].debug_map != 0;
			CustomSeed = 999;
			cnc_init_stub_set(1, cfgs[i].menu);
			cnc_init_stub_set(10, cfgs[i].expansion);
			cnc_init_set_state(16, cfgs[i].debug_map);
			cnc_init_set_state(1, 999);
			bool c = Select_Game(false);
			int r = cnc_init_select_game(0);
			char what[64];
			snprintf(what, sizeof(what), "%s ret", cfgs[i].name);
			check_eq(what, c ? 1 : 0, r);
			compare_all(cfgs[i].name);
		}
	}

	printf("init_diff: %d checks, %d failures\n", checks, failures);
	return failures ? 1 : 0;
}
