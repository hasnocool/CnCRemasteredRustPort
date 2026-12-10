// Differential test: the Tiberian Dawn globals from
// TIBERIANDAWN/GLOBALS.CPP vs the cpp2rust translation.
//
// `GLOBALS.CPP` includes `function.h`, the umbrella that pulls in the whole
// object model. Measured with `tools/measure_units.py --defines shipped`,
// the unit is 392 own live lines (394 with the umbrella on); every live
// line is a namespace-scope variable definition and the unit owns no
// functions. `tools/prepare_globals_td.py` routes the umbrella at
// `cpp/extracted/globals_td/globalsstub.h`, whose closure (the shipped
// build defines, the enumerations and counts, and every instantiated
// class narrowed to its reached surface) is translated with the unit, so
// both halves run the same closure and this harness compares the shipped
// definitions: every scalar initialiser, the heap/array/queue globals,
// the argument-built globals (`RecordFile`, `Ipx`, `SysMemPage`, the
// viewports, the timers) and the packet-name tables.
//
// What is swept: the full live-set snapshot (683 slots, `GLOBALS.CPP`
// declaration order -- see `rust/cnc_globals_td/src/abi.rs`), then a
// mutation round-trip (frame, seed, debug flag, screen width, build
// level, speech queue, a WindowList cell, a MPlayerGColors entry, the
// OutList counter and one heap counter) applied identically on both
// sides and re-snapshotted. Every value is also pinned against the
// shipped initialiser spelling or enum value where one is known.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/globals_td -isystem cpp/win32shim \
//     cpp/harness/globals_td_diff.cpp \
//     cpp/extracted/globals_td/globals.cpp \
//     rust/target/release/libcnc_globals_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_globals_td_diff
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>

#include "globalsstub.h"

// C ABI of the Rust translation (`rust/cnc_globals_td/src/abi.rs`).
extern "C" {
int cnc_globals_td_snapshot_len();
int cnc_globals_td_snapshot(int64_t *out, int len);
void cnc_globals_td_set_frame(int64_t value);
void cnc_globals_td_set_seed(int value);
void cnc_globals_td_set_debug_cheat(int value);
void cnc_globals_td_set_screen_width(int value);
void cnc_globals_td_set_build_level(unsigned int value);
void cnc_globals_td_set_speak_queue(int value);
int cnc_globals_td_set_window_list(int row, int col, int value);
int cnc_globals_td_set_mplayer_gcolor(int index, int value);
void cnc_globals_td_set_outlist_active(int value);
int cnc_globals_td_set_heap_active(int index, int value);
}

// The globals the unit defines (`TIBERIANDAWN/GLOBALS.CPP`), spelled
// against the stub closure both halves share.
extern bool Debug_Quiet, Debug_Cheat, Debug_Remap, Debug_Icon, Debug_Flag;
extern bool Debug_Lose, Debug_Win, Debug_Map, Debug_Passable, Debug_Unshroud;
extern bool Debug_Threat, Debug_Find_Path, Debug_Check_Map, Debug_Playtest;
extern int In_Debugger;
extern bool Debug_Heap_Dump, Debug_Smart_Print, Debug_Trap_Check_Heap;
extern bool Debug_Instant_Build, Debug_Force_Crash;
extern TFixedIHeapClass<UnitClass> Units;
extern TFixedIHeapClass<FactoryClass> Factories;
extern TFixedIHeapClass<TerrainClass> Terrains;
extern TFixedIHeapClass<TemplateClass> Templates;
extern TFixedIHeapClass<SmudgeClass> Smudges;
extern TFixedIHeapClass<OverlayClass> Overlays;
extern TFixedIHeapClass<InfantryClass> Infantry;
extern TFixedIHeapClass<BulletClass> Bullets;
extern TFixedIHeapClass<BuildingClass> Buildings;
extern TFixedIHeapClass<AnimClass> Anims;
extern TFixedIHeapClass<AircraftClass> Aircraft;
extern TFixedIHeapClass<TriggerClass> Triggers;
extern TFixedIHeapClass<TeamTypeClass> TeamTypes;
extern TFixedIHeapClass<TeamClass> Teams;
extern TFixedIHeapClass<HouseClass> Houses;
extern bool IsV107;
extern char OverridePath[128];
extern SelectedObjectsType CurrentObject;
extern char VersionText[16];
extern int PreserveVQAScreen;
extern bool BreakoutAllowed, Brokeout, SlowPalette;
extern char IntroMovie[_MAX_FNAME + _MAX_EXT];
extern char BriefMovie[_MAX_FNAME + _MAX_EXT];
extern char WinMovie[_MAX_FNAME + _MAX_EXT];
extern char WinMovie2[_MAX_FNAME + _MAX_EXT];
extern char WinMovie3[_MAX_FNAME + _MAX_EXT];
extern char WinMovie4[_MAX_FNAME + _MAX_EXT];
extern char LoseMovie[_MAX_FNAME + _MAX_EXT];
extern char ActionMovie[_MAX_FNAME + _MAX_EXT];
extern char MovieThemeName[_MAX_FNAME + _MAX_EXT];
extern char BriefingText[512];
extern ThemeType TransitTheme;
extern CELL Views[4];
extern VoxType SpeakQueue;
extern bool ScoresPresent, AllowVoice;
extern int CrateCount;
extern TCountDownTimerClass CrateTimer;
extern bool CrateMaker;
extern long Frame;
extern bool PlayerWins, PlayerLoses, PlayerRestarts, PlayerAborts;
extern void *SpeechBuffer;
extern long SpareTicks;
extern int EndCountDown;
extern StructType SabotagedType;
extern bool TempleIoned;
extern MonoClass MonoArray[MonoClass::MAX_MONO_PAGES];
extern int MonoPage;
extern bool GameInFocus;
extern MixFileClass *TheaterData, *TheaterIcons, *LowTheaterData;
extern MixFileClass *MoviesMix, *GeneralMix, *ScoreMix;
extern GameOptionsClass Options;
extern LogicClass Logic;
extern ThemeClass Theme;
extern MouseClass Map;
extern ScoreClass Score;
extern CreditClass CreditDisplay;
extern long TutorFlags[2];
extern SpecialClass Special;
extern RulesClass Rule;
extern HousesType Whom;
extern unsigned Scenario;
extern ScenarioPlayerType ScenPlayer;
extern ScenarioDirType ScenDir;
extern ScenarioVarType ScenVar;
extern char ScenarioName[_MAX_FNAME + _MAX_EXT];
extern int CarryOverMoney, CarryOverPercent, CarryOverCap, ScenarioInit;
extern bool SpecialFlag;
extern unsigned BuildLevel;
extern unsigned long ScenarioCRC;
extern char const *SystemStrings;
extern bool GameActive;
extern long LParam;
extern void const *Green12FontPtr, *Green12GradFontPtr, *MapFontPtr;
extern void const *Font3Ptr, *Font6Ptr, *Font8Ptr, *FontLEDPtr;
extern void const *VCRFontPtr, *ScoreFontPtr, *GradFont6Ptr;
extern HouseClass *PlayerPtr;
extern unsigned char *GamePalette, *BlackPalette, *WhitePalette;
extern unsigned char *OriginalPalette, *Palette;
extern QueueClass<EventClass, MAX_EVENTS> OutList;
extern QueueClass<EventClass, (MAX_EVENTS * 8)> DoList;
extern DynamicVectorClass<TriggerClass *> CellTriggers;
extern DynamicVectorClass<TriggerClass *> HouseTriggers[HOUSE_COUNT];
extern CELL Waypoint[WAYPT_COUNT];
extern BaseClass Base;
extern GameType GameToPlay;
extern CommProtocolType CommProtocol;
extern CCFileClass RecordFile;
extern int RecordGame, SuperRecord, PlaybackGame, AllowAttract;
extern ModemGameType ModemGameToPlay;
extern int ScenarioIdx;
extern int ColorUsed[MAX_MPLAYER_COLORS];
extern char MPlayerName[MPLAYER_NAME_MAX];
extern int MPlayerGColors[MAX_MPLAYER_COLORS];
extern int MPlayerTColors[MAX_MPLAYER_COLORS];
extern char MPlayerDescriptions[100][40];
extern DynamicVectorClass<char *> MPlayerScenarios;
extern DynamicVectorClass<int> MPlayerFilenum;
extern int MPlayerMax, MPlayerPrefColor, MPlayerColorIdx;
extern HousesType MPlayerHouse;
extern unsigned char MPlayerLocalID;
extern int MPlayerCount, MPlayerBases, MPlayerCredits, MPlayerTiberium;
extern int MPlayerGoodies, MPlayerGhosts, MPlayerSolo, MPlayerUnitCount;
extern int MPlayerCountMin[2], MPlayerCountMax[2];
extern unsigned long MPlayerMaxAhead, FrameSendRate;
extern unsigned char MPlayerID[MAX_PLAYERS];
extern HousesType MPlayerHouses[MAX_PLAYERS];
extern char MPlayerNames[MAX_PLAYERS][MPLAYER_NAME_MAX];
extern MessageListClass Messages;
extern IPXAddressClass MessageAddress;
extern char LastMessage[MAX_MESSAGE_LENGTH];
extern int MPlayerBlitz, MPlayerObiWan;
extern MPlayerScoreType MPlayerScore[MAX_MULTI_NAMES];
extern int MPlayerGamesPlayed, MPlayerNumScores, MPlayerWinner;
extern int MPlayerCurGame;
extern int TheirProcessTime[MAX_PLAYERS - 1];
extern int DesiredFrameRate;
extern char *GlobalPacketNames[];
extern char *SerialPacketNames[];
extern long TrapFrame;
extern RTTIType TrapObjType;
extern TrapObjectType TrapObject;
extern COORDINATE TrapCoord;
extern void *TrapThis;
extern CellClass *TrapCell;
extern int TrapCheckHeap;
extern IPXManagerClass Ipx;
extern int NewMaxAheadFrame1, NewMaxAheadFrame2;
extern int IsBridge;
extern IPXAddressClass BridgeNet;
extern bool NetStealth, NetProtect, NetOpen;
extern char MPlayerGameName[MPLAYER_NAME_MAX];
extern GlobalPacketType GPacket;
extern int GPacketlen;
extern IPXAddressClass GAddress;
extern unsigned short GProductID;
extern char *MetaPacket;
extern int MetaSize;
extern int Seed;
extern long *RandSeedPtr;
extern int CustomSeed;
extern int WindowList[8][8];
extern int MenuList[1][8];
extern GraphicBufferClass VisiblePage, HiddenPage;
extern GraphicViewPortClass SeenBuff;
extern GraphicBufferClass ModeXBuff;
extern GraphicViewPortClass HidPage;
extern GraphicBufferClass SysMemPage;
extern int SoundOn;
extern CountDownTimerClass FrameTimer, DebugTimer, CountDownTimer;
extern NewConfigType NewConfig;
extern TimerClass ProcessTimer;
extern int ProcessTicks, ProcessFrames;
extern SpecialDialogType SpecialDialog;
extern DynamicVectorClass<NodeNameType *> Games, Players;
extern char *DebugFname;
extern int DebugLine;
extern int RequiredCD, MouseInstalled;
extern int AreThingiesEnabled;
extern WinTimerClass *WindowsTimer;
extern char *Argv[20];
extern int Argc;
extern WWKeyboardClass Kbd;
extern int ScreenWidth, ScreenHeight;
extern WWMouseClass *WWMouse;
extern HANDLE hInstance;
extern int AllDone;
extern BOOL InMovie;
extern bool MMXAvailable, GameStatisticsPacketSent, ConnectionLost;
extern TheaterType LastTheater;
extern bool RunningAsDLL;

static int checks = 0;
static int failures = 0;

static void expect_eq(const char *what, long long got, long long want) {
	checks++;
	if (got != want) {
		failures++;
		std::printf("FAIL %s: got %lld want %lld\n", what, got, want);
	}
}

static void expect_true(const char *what, bool value) {
	expect_eq(what, value ? 1 : 0, 1);
}

static void push_bool(std::vector<int64_t> &v, bool value) {
	v.push_back(value ? 1 : 0);
}

template<class T>
static void push_ptr(std::vector<int64_t> &v, T *value) {
	v.push_back(value ? 1 : 0);
}

// `(len, unsigned byte sum, nonzero count)` for a char-array slot.
template<class T, size_t N>
static void push_summary(std::vector<int64_t> &v, T const (&bytes)[N]) {
	int64_t sum = 0;
	int64_t nonzero = 0;
	for (size_t i = 0; i < N; i++) {
		sum += (unsigned char)bytes[i];
		if (bytes[i] != 0) nonzero++;
	}
	v.push_back((int64_t)N);
	v.push_back(sum);
	v.push_back(nonzero);
}

static void push_summary_cstr(std::vector<int64_t> &v, char const *s) {
	int64_t len = 0;
	int64_t sum = 0;
	int64_t nonzero = 0;
	if (s) {
		for (char const *p = s; *p; p++) {
			len++;
			sum += (unsigned char)*p;
			nonzero++;
		}
	}
	v.push_back(len);
	v.push_back(sum);
	v.push_back(nonzero);
}

static void push_buffer(std::vector<int64_t> &v, GraphicBufferClass const &b) {
	v.push_back(b.Width);
	v.push_back(b.Height);
	push_ptr(v, b.Ptr);
}

static void push_viewport(std::vector<int64_t> &v, GraphicViewPortClass const &p) {
	push_ptr(v, p.Buffer);
	v.push_back(p.X);
	v.push_back(p.Y);
	v.push_back(p.Width);
	v.push_back(p.Height);
}

static void push_countdown(std::vector<int64_t> &v, CountDownTimerClass const &t) {
	v.push_back(t.TimerType);
	v.push_back(t.SetValue);
	v.push_back(t.On);
}

// The C++ half of the snapshot: `GLOBALS.CPP` declaration order, identical
// to `snapshot_values` in `rust/cnc_globals_td/src/abi.rs`.
static std::vector<int64_t> cpp_snapshot() {
	std::vector<int64_t> v;
	push_bool(v, Debug_Quiet);
	push_bool(v, Debug_Cheat);
	push_bool(v, Debug_Remap);
	push_bool(v, Debug_Icon);
	push_bool(v, Debug_Flag);
	push_bool(v, Debug_Lose);
	push_bool(v, Debug_Win);
	push_bool(v, Debug_Map);
	push_bool(v, Debug_Passable);
	push_bool(v, Debug_Unshroud);
	push_bool(v, Debug_Threat);
	push_bool(v, Debug_Find_Path);
	push_bool(v, Debug_Check_Map);
	push_bool(v, Debug_Playtest);
	v.push_back(In_Debugger);
	push_bool(v, Debug_Heap_Dump);
	push_bool(v, Debug_Smart_Print);
	push_bool(v, Debug_Trap_Check_Heap);
	push_bool(v, Debug_Instant_Build);
	push_bool(v, Debug_Force_Crash);

	v.push_back(Units.ActiveCount);
	v.push_back(Factories.ActiveCount);
	v.push_back(Terrains.ActiveCount);
	v.push_back(Templates.ActiveCount);
	v.push_back(Smudges.ActiveCount);
	v.push_back(Overlays.ActiveCount);
	v.push_back(Infantry.ActiveCount);
	v.push_back(Bullets.ActiveCount);
	v.push_back(Buildings.ActiveCount);
	v.push_back(Anims.ActiveCount);
	v.push_back(Aircraft.ActiveCount);
	v.push_back(Triggers.ActiveCount);
	v.push_back(TeamTypes.ActiveCount);
	v.push_back(Teams.ActiveCount);
	v.push_back(Houses.ActiveCount);

	push_bool(v, IsV107);
	push_summary(v, OverridePath);

	v.push_back(CurrentObject._stub);
	push_summary(v, VersionText);

	v.push_back(PreserveVQAScreen);
	push_bool(v, BreakoutAllowed);
	push_bool(v, Brokeout);
	push_bool(v, SlowPalette);

	push_summary(v, IntroMovie);
	push_summary(v, BriefMovie);
	push_summary(v, WinMovie);
	push_summary(v, WinMovie2);
	push_summary(v, WinMovie3);
	push_summary(v, WinMovie4);
	push_summary(v, LoseMovie);
	push_summary(v, ActionMovie);
	push_summary(v, MovieThemeName);
	push_summary(v, BriefingText);

	v.push_back(TransitTheme);
	for (int i = 0; i < 4; i++) v.push_back(Views[i]);
	v.push_back(SpeakQueue);
	push_bool(v, ScoresPresent);
	push_bool(v, AllowVoice);

	v.push_back(CrateCount);
	v.push_back(CrateTimer.Started);
	v.push_back(CrateTimer.DelayTime);
	push_bool(v, CrateMaker);

	v.push_back(Frame);
	push_bool(v, PlayerWins);
	push_bool(v, PlayerLoses);
	push_bool(v, PlayerRestarts);
	push_bool(v, PlayerAborts);

	push_ptr(v, SpeechBuffer);
	v.push_back(SpareTicks);
	v.push_back(EndCountDown);
	v.push_back(SabotagedType);
	push_bool(v, TempleIoned);

	for (int i = 0; i < MonoClass::MAX_MONO_PAGES; i++) v.push_back(MonoArray[i]._stub);
	v.push_back(MonoPage);

	push_bool(v, GameInFocus);
	push_ptr(v, TheaterData);
	push_ptr(v, TheaterIcons);
	push_ptr(v, LowTheaterData);
	push_ptr(v, MoviesMix);
	push_ptr(v, GeneralMix);
	push_ptr(v, ScoreMix);

	v.push_back(Options._stub);
	v.push_back(Logic._stub);
	v.push_back(Theme._stub);
	v.push_back(Map._stub);
	v.push_back(Score._stub);
	v.push_back(CreditDisplay._stub);
	for (int i = 0; i < 2; i++) v.push_back(TutorFlags[i]);
	v.push_back(Special._stub);
	v.push_back(Rule._stub);

	v.push_back(Whom);
	v.push_back(Scenario);
	v.push_back(ScenPlayer);
	v.push_back(ScenDir);
	v.push_back(ScenVar);
	push_summary(v, ScenarioName);
	v.push_back(CarryOverMoney);
	v.push_back(CarryOverPercent);
	v.push_back(CarryOverCap);
	v.push_back(ScenarioInit);
	push_bool(v, SpecialFlag);

	v.push_back(BuildLevel);
	v.push_back((int64_t)ScenarioCRC);
	push_ptr(v, SystemStrings);
	push_bool(v, GameActive);
	v.push_back(LParam);

	push_ptr(v, Green12FontPtr);
	push_ptr(v, Green12GradFontPtr);
	push_ptr(v, MapFontPtr);
	push_ptr(v, Font3Ptr);
	push_ptr(v, Font6Ptr);
	push_ptr(v, Font8Ptr);
	push_ptr(v, FontLEDPtr);
	push_ptr(v, VCRFontPtr);
	push_ptr(v, ScoreFontPtr);
	push_ptr(v, GradFont6Ptr);

	push_ptr(v, PlayerPtr);
	push_ptr(v, GamePalette);
	push_ptr(v, BlackPalette);
	push_ptr(v, WhitePalette);
	push_ptr(v, OriginalPalette);
	push_ptr(v, Palette);

	v.push_back(OutList.ActiveCount);
	v.push_back(DoList.ActiveCount);
	v.push_back(CellTriggers.ActiveCount);
	for (int i = 0; i < HOUSE_COUNT; i++) v.push_back(HouseTriggers[i].ActiveCount);
	for (int i = 0; i < WAYPT_COUNT; i++) v.push_back(Waypoint[i]);

	v.push_back(Base._stub);
	v.push_back(GameToPlay);
	v.push_back(CommProtocol);

	push_ptr(v, RecordFile.Name);
	push_summary_cstr(v, RecordFile.Name);
	v.push_back(RecordGame);
	v.push_back(SuperRecord);
	v.push_back(PlaybackGame);
	v.push_back(AllowAttract);

	v.push_back(ModemGameToPlay);
	v.push_back(ScenarioIdx);
	for (int i = 0; i < MAX_MPLAYER_COLORS; i++) v.push_back(ColorUsed[i]);
	push_summary(v, MPlayerName);
	for (int i = 0; i < MAX_MPLAYER_COLORS; i++) v.push_back(MPlayerGColors[i]);
	for (int i = 0; i < MAX_MPLAYER_COLORS; i++) v.push_back(MPlayerTColors[i]);
	{
		int64_t sum = 0;
		int64_t nonzero = 0;
		for (int r = 0; r < 100; r++) {
			for (int c = 0; c < 40; c++) {
				sum += (unsigned char)MPlayerDescriptions[r][c];
				if (MPlayerDescriptions[r][c] != 0) nonzero++;
			}
		}
		v.push_back(100 * 40);
		v.push_back(sum);
		v.push_back(nonzero);
	}
	v.push_back(MPlayerScenarios.ActiveCount);
	v.push_back(MPlayerFilenum.ActiveCount);

	v.push_back(MPlayerMax);
	v.push_back(MPlayerPrefColor);
	v.push_back(MPlayerColorIdx);
	v.push_back(MPlayerHouse);
	v.push_back(MPlayerLocalID);
	v.push_back(MPlayerCount);
	v.push_back(MPlayerBases);
	v.push_back(MPlayerCredits);
	v.push_back(MPlayerTiberium);
	v.push_back(MPlayerGoodies);
	v.push_back(MPlayerGhosts);
	v.push_back(MPlayerSolo);
	v.push_back(MPlayerUnitCount);
	for (int i = 0; i < 2; i++) v.push_back(MPlayerCountMin[i]);
	for (int i = 0; i < 2; i++) v.push_back(MPlayerCountMax[i]);
	v.push_back((int64_t)MPlayerMaxAhead);
	v.push_back((int64_t)FrameSendRate);
	for (int i = 0; i < MAX_PLAYERS; i++) v.push_back(MPlayerID[i]);
	for (int i = 0; i < MAX_PLAYERS; i++) v.push_back(MPlayerHouses[i]);
	{
		int64_t sum = 0;
		int64_t nonzero = 0;
		for (int r = 0; r < MAX_PLAYERS; r++) {
			for (int c = 0; c < MPLAYER_NAME_MAX; c++) {
				sum += (unsigned char)MPlayerNames[r][c];
				if (MPlayerNames[r][c] != 0) nonzero++;
			}
		}
		v.push_back(MAX_PLAYERS * MPLAYER_NAME_MAX);
		v.push_back(sum);
		v.push_back(nonzero);
	}

	v.push_back(Messages._stub);
	v.push_back(MessageAddress._stub);
	push_summary(v, LastMessage);
	v.push_back(MPlayerBlitz);
	v.push_back(MPlayerObiWan);

	for (int i = 0; i < MAX_MULTI_NAMES; i++) {
		push_summary(v, MPlayerScore[i].Name);
		v.push_back(MPlayerScore[i].Wins);
		for (int k = 0; k < MAX_MULTI_GAMES; k++) v.push_back(MPlayerScore[i].Kills[k]);
		v.push_back(MPlayerScore[i].Color);
	}
	v.push_back(MPlayerGamesPlayed);
	v.push_back(MPlayerNumScores);
	v.push_back(MPlayerWinner);
	v.push_back(MPlayerCurGame);
	for (int i = 0; i < MAX_PLAYERS - 1; i++) v.push_back(TheirProcessTime[i]);
	v.push_back(DesiredFrameRate);

	for (int i = 0; i < 12; i++) push_ptr(v, GlobalPacketNames[i]);
	for (int i = 0; i < 108; i++) push_ptr(v, SerialPacketNames[i]);

	v.push_back(TrapFrame);
	v.push_back(TrapObjType);
	push_ptr(v, TrapObject.Ptr.All);
	v.push_back((int64_t)TrapCoord);
	push_ptr(v, TrapThis);
	push_ptr(v, TrapCell);
	v.push_back(TrapCheckHeap);

	v.push_back(Ipx.Arg1);
	v.push_back(Ipx.Arg2);
	v.push_back(Ipx.Arg3);
	v.push_back(Ipx.Arg4);
	v.push_back(Ipx.Arg5);
	v.push_back(Ipx.Arg6);

	v.push_back(NewMaxAheadFrame1);
	v.push_back(NewMaxAheadFrame2);
	v.push_back(IsBridge);
	v.push_back(BridgeNet._stub);
	push_bool(v, NetStealth);
	push_bool(v, NetProtect);
	push_bool(v, NetOpen);
	push_summary(v, MPlayerGameName);

	v.push_back(GPacket._stub);
	v.push_back(GPacketlen);
	v.push_back(GAddress._stub);
	v.push_back(GProductID);
	push_ptr(v, MetaPacket);
	v.push_back(MetaSize);

	v.push_back(Seed);
	push_ptr(v, RandSeedPtr);
	v.push_back(CustomSeed);

	for (int r = 0; r < 8; r++) {
		for (int c = 0; c < 8; c++) v.push_back(WindowList[r][c]);
	}
	for (int r = 0; r < 1; r++) {
		for (int c = 0; c < 8; c++) v.push_back(MenuList[r][c]);
	}

	push_buffer(v, VisiblePage);
	push_buffer(v, HiddenPage);
	push_viewport(v, SeenBuff);
	push_buffer(v, ModeXBuff);
	push_viewport(v, HidPage);
	push_buffer(v, SysMemPage);

	v.push_back(SoundOn);
	push_countdown(v, FrameTimer);
	push_countdown(v, DebugTimer);
	push_countdown(v, CountDownTimer);

	v.push_back(NewConfig.DigitCard);
	v.push_back(NewConfig.Port);
	v.push_back(NewConfig.IRQ);
	v.push_back(NewConfig.DMA);
	v.push_back(NewConfig.BitsPerSample);
	v.push_back(NewConfig.Channels);
	v.push_back(NewConfig.Speed);
	push_bool(v, NewConfig.Reverse);
	for (int i = 0; i < 4; i++) v.push_back(NewConfig.Language[i]);

	v.push_back(ProcessTimer._stub);
	v.push_back(ProcessTicks);
	v.push_back(ProcessFrames);
	v.push_back(SpecialDialog);

	v.push_back(Games.ActiveCount);
	v.push_back(Players.ActiveCount);
	push_ptr(v, DebugFname);
	v.push_back(DebugLine);
	v.push_back(RequiredCD);
	v.push_back(MouseInstalled);
	v.push_back(AreThingiesEnabled);
	push_ptr(v, WindowsTimer);
	for (int i = 0; i < 20; i++) push_ptr(v, Argv[i]);
	v.push_back(Argc);
	v.push_back(Kbd._stub);

	v.push_back(ScreenWidth);
	v.push_back(ScreenHeight);
	push_ptr(v, WWMouse);
	push_ptr(v, hInstance);
	v.push_back(AllDone);
	v.push_back(InMovie);
	push_bool(v, MMXAvailable);
	push_bool(v, GameStatisticsPacketSent);
	push_bool(v, ConnectionLost);
	v.push_back(LastTheater);
	push_bool(v, RunningAsDLL);

	return v;
}

static std::vector<int64_t> rust_snapshot() {
	std::vector<int64_t> out(8192, -999999);
	int written = cnc_globals_td_snapshot(out.data(), (int)out.size());
	expect_true("rust snapshot written positive", written > 0);
	expect_eq("rust snapshot len fn", cnc_globals_td_snapshot_len(), written);
	out.resize((size_t)written);
	return out;
}

static void compare_snapshots(const char *phase) {
	std::vector<int64_t> cpp = cpp_snapshot();
	std::vector<int64_t> rust = rust_snapshot();
	expect_eq("snapshot length", (long long)rust.size(), (long long)cpp.size());
	size_t n = cpp.size() < rust.size() ? cpp.size() : rust.size();
	for (size_t i = 0; i < n; i++) {
		checks++;
		if (cpp[i] != rust[i]) {
			failures++;
			std::printf("FAIL %s snapshot[%zu]: cpp %lld rust %lld\n",
			            phase, i, (long long)cpp[i], (long long)rust[i]);
			if (failures > 20) return;
		}
	}
}

static void pin_shipped_values() {
	expect_eq("ScreenWidth", ScreenWidth, 1536);
	expect_eq("ScreenHeight", ScreenHeight, 1536);
	expect_eq("SysMemPage.Width", SysMemPage.Width, 768);
	expect_eq("SysMemPage.Height", SysMemPage.Height, 200);
	expect_true("SysMemPage.Ptr null", SysMemPage.Ptr == NULL);
	expect_eq("BreakoutAllowed", BreakoutAllowed, 1);
	expect_eq("SlowPalette", SlowPalette, 1);
	expect_eq("AllowVoice", AllowVoice, 1);
	expect_eq("GameInFocus", GameInFocus, 1);
	expect_eq("TempleIoned", TempleIoned, 0);
	expect_eq("SpecialFlag", SpecialFlag, 0);
	expect_eq("NetProtect", NetProtect, 1);
	expect_eq("NetStealth", NetStealth, 0);
	expect_eq("NetOpen", NetOpen, 0);
	expect_eq("IsV107", IsV107, 0);
	expect_eq("OverridePath[0]", OverridePath[0], '.');
	expect_eq("OverridePath[1]", OverridePath[1], 0);
	expect_eq("OverridePath[127]", OverridePath[127], 0);
	expect_eq("SpeakQueue", SpeakQueue, VOX_NONE);
	expect_eq("Frame", (long long)Frame, 0);
	expect_eq("BuildLevel", (long long)BuildLevel, 3);
	expect_eq("Seed", Seed, 0);
	expect_eq("CustomSeed", CustomSeed, 0);
	expect_eq("LastTheater", LastTheater, THEATER_NONE);
	expect_eq("SpecialDialog", SpecialDialog, SDLG_NONE);
	expect_eq("TransitTheme", TransitTheme, THEME_NONE);
	expect_eq("GameToPlay", GameToPlay, GAME_NORMAL);
	expect_eq("RequiredCD", RequiredCD, -1);
	expect_eq("MPlayerMax", MPlayerMax, 6);
	expect_eq("MPlayerUnitCount", MPlayerUnitCount, 10);
	expect_eq("MPlayerMaxAhead", (long long)MPlayerMaxAhead, 3);
	expect_eq("TrapFrame", (long long)TrapFrame, 0x7fffffff);
	expect_eq("TrapObjType", TrapObjType, RTTI_NONE);
	expect_eq("MetaSize", MetaSize, 540);
	expect_eq("AreThingiesEnabled", AreThingiesEnabled, 0);
	expect_eq("InMovie", InMovie, 0);
	expect_eq("Ipx.Arg1", Ipx.Arg1, 4);
	expect_eq("Ipx.Arg2", Ipx.Arg2, 540);
	expect_eq("Ipx.Arg3", Ipx.Arg3, 10);
	expect_eq("Ipx.Arg4", Ipx.Arg4, 8);
	expect_eq("Ipx.Arg5 VIRGIN_SOCKET", Ipx.Arg5, 0x8813);
	expect_eq("Ipx.Arg6 COMMAND_AND_CONQUER", Ipx.Arg6, 0xaa01);
	expect_eq("RecordFile.Name", std::strcmp(RecordFile.Name, "RECORD.BIN"), 0);
	expect_eq("FrameTimer.TimerType", FrameTimer.TimerType, BT_SYSTEM);
	expect_eq("FrameTimer.SetValue", (long long)FrameTimer.SetValue, 0);
	expect_eq("CrateTimer.Started", (long long)CrateTimer.Started, 0);
	expect_eq("CrateTimer.DelayTime", (long long)CrateTimer.DelayTime, 0);
	expect_true("SeenBuff.Buffer is VisiblePage", SeenBuff.Buffer == &VisiblePage);
	expect_true("HidPage.Buffer is HiddenPage", HidPage.Buffer == &HiddenPage);
	expect_eq("SeenBuff.Width", SeenBuff.Width, 1536);
	expect_eq("HidPage.Height", HidPage.Height, 1536);
	expect_eq("WindowList[0][2]", WindowList[0][2], 40);
	expect_eq("WindowList[0][3]", WindowList[0][3], 200);
	expect_eq("WindowList[0][4] WHITE", WindowList[0][4], WHITE);
	expect_eq("WindowList[0][5] BLACK", WindowList[0][5], BLACK);
	expect_eq("WindowList[2][5] LTGREY", WindowList[2][5], LTGREY);
	expect_eq("WindowList[3][4] LTGREY", WindowList[3][4], LTGREY);
	expect_eq("WindowList[3][5] DKGREY", WindowList[3][5], DKGREY);
	expect_eq("MenuList[0][5] WHITE", MenuList[0][5], WHITE);
	expect_eq("MenuList[0][6] PINK", MenuList[0][6], PINK);
	expect_eq("MPlayerGColors[0]", MPlayerGColors[0], 5);
	expect_eq("MPlayerGColors[1]", MPlayerGColors[1], 127);
	expect_eq("MPlayerGColors[5]", MPlayerGColors[5], 202);
	expect_eq("MPlayerTColors[0] CC_GDI_COLOR", MPlayerTColors[0], CC_GDI_COLOR);
	expect_eq("MPlayerTColors[1] CC_NOD_COLOR", MPlayerTColors[1], CC_NOD_COLOR);
	expect_eq("MPlayerTColors[5] CC_BLUE_GREY", MPlayerTColors[5], CC_BLUE_GREY);
	expect_eq("GlobalPacketNames[0]", std::strcmp(GlobalPacketNames[0], "Game?"), 0);
	expect_true("GlobalPacketNames[11] non-null", GlobalPacketNames[11] != NULL);
	expect_true("SerialPacketNames[0] empty", SerialPacketNames[0][0] == '\0');
	expect_eq("SerialPacketNames[107]", std::strcmp(SerialPacketNames[107], "LAST_COMMAND"), 0);
	expect_eq("Units heap count", Units.ActiveCount, 0);
	expect_eq("OutList count", OutList.ActiveCount, 0);
	expect_eq("DoList count", DoList.ActiveCount, 0);
	expect_true("WWMouse null", WWMouse == NULL);
	expect_true("PlayerPtr null", PlayerPtr == NULL);
	expect_true("TheaterData null", TheaterData == NULL);
	expect_true("MetaPacket null", MetaPacket == NULL);
	expect_true("TrapObject null", TrapObject.Ptr.All == NULL);
	expect_eq("MonoArray count", (long long)(sizeof(MonoArray) / sizeof(MonoArray[0])), MonoClass::MAX_MONO_PAGES);
}

int main() {
	pin_shipped_values();
	compare_snapshots("initial");

	// Mutation round-trip: identical writes on both sides.
	Frame = 12345;
	cnc_globals_td_set_frame(12345);
	Seed = -7;
	cnc_globals_td_set_seed(-7);
	Debug_Cheat = true;
	cnc_globals_td_set_debug_cheat(1);
	ScreenWidth = 800;
	cnc_globals_td_set_screen_width(800);
	BuildLevel = 4;
	cnc_globals_td_set_build_level(4);
	SpeakQueue = (VoxType)3;
	cnc_globals_td_set_speak_queue(3);
	WindowList[2][3] = 999;
	expect_eq("rust set_window_list", cnc_globals_td_set_window_list(2, 3, 999), 1);
	MPlayerGColors[1] = 42;
	expect_eq("rust set_mplayer_gcolor", cnc_globals_td_set_mplayer_gcolor(1, 42), 1);
	OutList.ActiveCount = 5;
	cnc_globals_td_set_outlist_active(5);
	Units.ActiveCount = 3;
	expect_eq("rust set_heap_active", cnc_globals_td_set_heap_active(0, 3), 1);

	expect_eq("rust window out of range", cnc_globals_td_set_window_list(8, 0, 1), 0);
	expect_eq("rust gcolor out of range", cnc_globals_td_set_mplayer_gcolor(6, 1), 0);
	expect_eq("rust heap out of range", cnc_globals_td_set_heap_active(15, 1), 0);

	expect_eq("mutated Frame", (long long)Frame, 12345);
	expect_eq("mutated Seed", Seed, -7);
	expect_eq("mutated WindowList[2][3]", WindowList[2][3], 999);

	compare_snapshots("mutated");

	std::printf("globals_td_diff: %d checks, %d failures\n", checks, failures);
	return failures ? 1 : 0;
}
