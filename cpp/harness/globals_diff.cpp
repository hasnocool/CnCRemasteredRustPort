// Differential test: the Red Alert globals from REDALERT/GLOBALS.CPP
// vs the cpp2rust translation.
//
// `GLOBALS.CPP` includes `function.h`, the umbrella that pulls in the whole
// object model. Measured with `tools/measure_units.py --defines shipped`,
// the unit is 208 own live lines (228 with the umbrella on); every live
// line is a namespace-scope variable definition and the unit owns no
// functions. `tools/prepare_globals.py` routes the umbrella at
// `cpp/extracted/globals/globalsstub.h`, whose closure (the shipped build
// defines, the enumerations and counts, `fixed`, and every instantiated
// class narrowed to its reached surface) is translated with the unit, so
// both halves run the same closure and this harness compares the shipped
// definitions: every scalar initialiser, the heap/array/queue globals, the
// argument-built globals (`SysMemPage`, the palettes, the viewports, `Ipx`,
// `TickCount`) and the `MissionControl` table the stub constructor fills.
//
// What is swept: the full live-set snapshot (4916 slots, `GLOBALS.CPP`
// declaration order -- see `rust/cnc_globals/src/abi.rs`), then a mutation
// round-trip (frame, seed, debug flag, screen width, build level, speech
// queue, a WindowList cell, a TeamFormData speed, a remap color, the
// OutList counter, one heap counter and one MissionControl rate) applied
// identically on both sides and re-snapshotted. Every value is also pinned
// against the shipped initialiser spelling or enum value where one is
// known.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/globals -isystem cpp/win32shim \
//     cpp/harness/globals_diff.cpp \
//     cpp/extracted/globals/globals.cpp cpp/extracted/globals/fixed.cpp \
//     rust/target/release/libcnc_globals.a -lpthread -ldl -lm \
//     -o /tmp/cnc_globals_diff
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>

#include "globalsstub.h"

// C ABI of the Rust translation (`rust/cnc_globals/src/abi.rs`).
extern "C" {
int cnc_globals_snapshot_len();
int cnc_globals_snapshot(int64_t *out, int len);
void cnc_globals_set_frame(int64_t value);
void cnc_globals_set_seed(int value);
void cnc_globals_set_debug_cheat(int value);
void cnc_globals_set_screen_width(int value);
void cnc_globals_set_build_level(int value);
void cnc_globals_set_speak_queue(int value);
int cnc_globals_set_window_list(int row, int col, int value);
int cnc_globals_set_team_speed(int house, int index, int value);
int cnc_globals_set_color_remap_color(int index, int value);
void cnc_globals_set_outlist_active(int value);
int cnc_globals_set_heap_active(int index, int value);
int cnc_globals_set_mission_rate(int index, char const *ascii);
}

// The globals the unit defines (`REDALERT/GLOBALS.CPP`), spelled against
// the stub closure both halves share.
extern bool IsVQ640;
extern unsigned long GameVersion;
extern bool Debug_MotionCapture, Debug_Rotate, Debug_Quiet, Debug_Cheat;
extern bool Debug_Remap, Debug_Icon, Debug_Flag, Debug_Lose, Debug_Win;
extern bool Debug_Map, Debug_Passable, Debug_Unshroud, Debug_Threat;
extern bool Debug_Find_Path, Debug_Check_Map, Debug_Playtest;
extern bool Debug_Heap_Dump, Debug_Smart_Print, Debug_Trap_Check_Heap;
extern bool Debug_Modem_Dump, Debug_Print_Events, Debug_Force_Crash;
extern bool FormMove;
extern SpeedType FormSpeed;
extern MPHType FormMaxSpeed;
extern TeamFormDataStruct TeamFormData[HOUSE_COUNT];
extern bool IsTanyaDead, SaveTanya, AntsEnabled, NewUnitsEnabled;
extern bool SecretUnitsEnabled, OverrideNewUnitsEnabled;
extern int MTankDistance, CarrierLaunchDelay, NewINIFormat;
extern bool TimeQuake, PendingTimeQuake;
extern TARGET TimeQuakeCenter;
extern fixed QuakeUnitDamage, QuakeBuildingDamage, ChronoTankDuration;
extern int QuakeInfantryDamage, QuakeDelay;
extern fixed EngineerDamage, EngineerCaptureLevel;
extern unsigned short Hard_Error_Occured;
extern WWMouseClass *WWMouse;
extern GraphicBufferClass SysMemPage, ModeXBuff;
extern WinTimerClass *WindowsTimer;
extern int ScreenWidth, ScreenHeight, AllDone;
extern bool InMovie, GameInFocus;
extern HANDLE hInstance;
extern PKey FastKey;
extern char const *NameOverride[25];
extern int NameIDOverride[25];
extern MissionControlClass MissionControl[MISSION_COUNT];
extern char const *TutorialText[225];
extern CCINIClass RuleINI, AftermathINI;
extern RulesClass Rule;
extern KeyboardClass *Keyboard;
extern RemapControlType ColorRemaps[PCOLOR_COUNT];
extern RemapControlType MetalScheme, GreyScheme;
extern RandomClass NonCriticalRandomNumber;
extern RandomStraw CryptRandom;
extern SelectedObjectsType CurrentObject;
extern int PreserveVQAScreen;
extern bool BreakoutAllowed, Brokeout, SlowPalette;
extern ScenarioClass Scen;
extern VoxType SpeakQueue;
extern bool ScoresPresent, AllowVoice;
extern long Frame;
extern bool PlayerWins, PlayerLoses, PlayerRestarts, PlayerAborts;
extern void *SpeechBuffer[2];
extern VoxType SpeechRecord[2];
extern Buffer *TheaterBuffer;
extern long SpareTicks, PathCount, CellCount, TargetScan, SidebarRedraws;
extern MonoClass MonoArray[DMONO_COUNT];
extern DMonoType MonoPage;
extern MFCD *TheaterData, *MoviesMix, *GeneralMix, *ScoreMix, *MainMix;
extern MFCD *ConquerMix;
extern GameOptionsClass Options;
extern LogicClass Logic;
extern ThemeClass Theme;
extern MouseClass Map;
extern ScoreClass Score;
extern CreditClass CreditDisplay;
extern SpecialClass Special;
extern bool PassedProximity, SpecialFlag;
extern HousesType Whom;
extern int ScenarioInit, BuildLevel;
extern char const *SystemStrings, *DebugStrings;
extern bool GameActive;
extern long LParam;
extern void const *Metal12FontPtr, *MapFontPtr, *TypeFontPtr, *Font3Ptr;
extern void const *Font6Ptr, *EditorFont, *Font8Ptr, *FontLEDPtr;
extern void const *VCRFontPtr, *ScoreFontPtr, *GradFont6Ptr;
extern HouseClass *PlayerPtr;
extern PaletteClass CCPalette, GamePalette, BlackPalette, WhitePalette;
extern PaletteClass OriginalPalette, ScorePalette;
extern QueueClass<EventClass, MAX_EVENTS> OutList;
extern QueueClass<EventClass, (MAX_EVENTS * 64)> DoList;
extern DynamicVectorClass<TriggerClass *> HouseTriggers[HOUSE_COUNT];
extern DynamicVectorClass<TriggerClass *> MapTriggers, LogicTriggers;
extern int MapTriggerID, LogicTriggerID;
extern BaseClass Base;
extern CarryoverClass *Carryover;
extern unsigned long ScenarioCRC;
extern SessionClass Session;
extern int NewMaxAheadFrame1, NewMaxAheadFrame2;
extern bool bAftermathMultiplayer;
extern IPXManagerClass Ipx;
extern int Seed, CustomSeed;
extern int WindowList[9][9];
extern int MenuList[1][8];
extern GraphicBufferClass VisiblePage, HiddenPage;
extern GraphicViewPortClass SeenBuff, HidPage;
extern int SoundOn;
extern CDTimerClass<SystemTimerClass> FrameTimer, CountDownTimer;
extern NewConfigType NewConfig;
extern TheaterType LastTheater;
extern SpecialDialogType SpecialDialog;
extern int RequiredCD, CurrentCD, MouseInstalled;
extern int LogLevel;
extern unsigned long LogLevelTime[MAX_LOG_LEVEL];
extern unsigned long LogLastTime;
extern bool LogDump_Print;
extern TTimerClass<SystemTimerClass> TickCount;
extern bool InDebugger;
extern int ReadyToQuit, UnitBuildPenalty;
extern bool bAutoSonarPulse, MMXAvailable, RunningAsDLL, RunningFromEditor;
extern TFixedIHeapClass<AircraftClass> Aircraft;
extern TFixedIHeapClass<AnimClass> Anims;
extern TFixedIHeapClass<BuildingClass> Buildings;
extern TFixedIHeapClass<BulletClass> Bullets;
extern TFixedIHeapClass<FactoryClass> Factories;
extern TFixedIHeapClass<HouseClass> Houses;
extern TFixedIHeapClass<InfantryClass> Infantry;
extern TFixedIHeapClass<OverlayClass> Overlays;
extern TFixedIHeapClass<SmudgeClass> Smudges;
extern TFixedIHeapClass<TeamClass> Teams;
extern TFixedIHeapClass<TeamTypeClass> TeamTypes;
extern TFixedIHeapClass<TemplateClass> Templates;
extern TFixedIHeapClass<TerrainClass> Terrains;
extern TFixedIHeapClass<TriggerClass> Triggers;
extern TFixedIHeapClass<UnitClass> Units;
extern TFixedIHeapClass<VesselClass> Vessels;
extern TFixedIHeapClass<TriggerTypeClass> TriggerTypes;
extern TFixedIHeapClass<HouseTypeClass> HouseTypes;
extern TFixedIHeapClass<BuildingTypeClass> BuildingTypes;
extern TFixedIHeapClass<AircraftTypeClass> AircraftTypes;
extern TFixedIHeapClass<InfantryTypeClass> InfantryTypes;
extern TFixedIHeapClass<BulletTypeClass> BulletTypes;
extern TFixedIHeapClass<AnimTypeClass> AnimTypes;
extern TFixedIHeapClass<UnitTypeClass> UnitTypes;
extern TFixedIHeapClass<VesselTypeClass> VesselTypes;
extern TFixedIHeapClass<TemplateTypeClass> TemplateTypes;
extern TFixedIHeapClass<TerrainTypeClass> TerrainTypes;
extern TFixedIHeapClass<OverlayTypeClass> OverlayTypes;
extern TFixedIHeapClass<SmudgeTypeClass> SmudgeTypes;
extern char _staging_buffer[32000];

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

static void push_palette(std::vector<int64_t> &v, PaletteClass const &p) {
	v.push_back(p.Red);
	v.push_back(p.Green);
	v.push_back(p.Blue);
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

static void push_remap(std::vector<int64_t> &v, RemapControlType const &r) {
	v.push_back(r.BrightColor);
	v.push_back(r.Color);
	for (int i = 0; i < 256; i++) v.push_back(r.RemapTable[i]);
	for (int i = 0; i < 16; i++) v.push_back(r.FontRemap[i]);
	v.push_back(r.Shadow);
	v.push_back(r.Background);
	v.push_back(r.Corners);
	v.push_back(r.Highlight);
	v.push_back(r.Box);
	v.push_back(r.Bright);
	v.push_back(r.Underline);
	v.push_back(r.Bar);
}


// `fixed`'s `Data` union is private; its raw 32-bit value is the first
// (only) word of the object, read back the way `rules_diff.cpp` does.
static unsigned int fixed_raw_of(fixed const &v) {
	unsigned int raw;
	std::memcpy(&raw, &v, sizeof(raw));
	return raw;
}

// The C++ half of the snapshot: `GLOBALS.CPP` declaration order, identical
// to `snapshot_values` in `rust/cnc_globals/src/abi.rs`.
static std::vector<int64_t> cpp_snapshot() {
	std::vector<int64_t> v;
	v.reserve(4916);
	push_bool(v, IsVQ640);
	v.push_back((int64_t)GameVersion);
	push_bool(v, Debug_MotionCapture);
	push_bool(v, Debug_Rotate);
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
	push_bool(v, Debug_Heap_Dump);
	push_bool(v, Debug_Smart_Print);
	push_bool(v, Debug_Trap_Check_Heap);
	push_bool(v, Debug_Modem_Dump);
	push_bool(v, Debug_Print_Events);
	push_bool(v, Debug_Force_Crash);

	push_bool(v, FormMove);
	v.push_back(FormSpeed);
	v.push_back(FormMaxSpeed);
	for (int h = 0; h < HOUSE_COUNT; h++) {
		for (int i = 0; i < MAX_TEAMS; i++) v.push_back(TeamFormData[h].TeamMaxSpeed[i]);
		for (int i = 0; i < MAX_TEAMS; i++) v.push_back(TeamFormData[h].TeamSpeed[i]);
	}

	push_bool(v, IsTanyaDead);
	push_bool(v, SaveTanya);
	push_bool(v, AntsEnabled);
	push_bool(v, NewUnitsEnabled);
	push_bool(v, SecretUnitsEnabled);
	v.push_back(MTankDistance);
	push_bool(v, OverrideNewUnitsEnabled);
	v.push_back(CarrierLaunchDelay);
	v.push_back(NewINIFormat);
	push_bool(v, TimeQuake);
	push_bool(v, PendingTimeQuake);
	v.push_back((int64_t)TimeQuakeCenter);
	v.push_back(fixed_raw_of(QuakeUnitDamage));
	v.push_back(fixed_raw_of(QuakeBuildingDamage));
	v.push_back(QuakeInfantryDamage);
	v.push_back(QuakeDelay);
	v.push_back(fixed_raw_of(ChronoTankDuration));
	v.push_back(fixed_raw_of(EngineerDamage));
	v.push_back(fixed_raw_of(EngineerCaptureLevel));

	v.push_back(Hard_Error_Occured);
	push_ptr(v, WWMouse);
	push_buffer(v, SysMemPage);
	push_ptr(v, WindowsTimer);
	v.push_back(ScreenWidth);
	v.push_back(ScreenHeight);
	push_buffer(v, ModeXBuff);
	push_bool(v, InMovie);
	push_ptr(v, (void *)hInstance);
	v.push_back(AllDone);
	push_bool(v, GameInFocus);

	v.push_back(FastKey._stub);

	for (int i = 0; i < 25; i++) push_ptr(v, (void *)NameOverride[i]);
	for (int i = 0; i < 25; i++) v.push_back(NameIDOverride[i]);

	for (int i = 0; i < MISSION_COUNT; i++) {
		v.push_back(MissionControl[i].Mission);
		push_bool(v, MissionControl[i].IsNoThreat);
		push_bool(v, MissionControl[i].IsZombie);
		push_bool(v, MissionControl[i].IsRecruitable);
		push_bool(v, MissionControl[i].IsParalyzed);
		push_bool(v, MissionControl[i].IsRetaliate);
		push_bool(v, MissionControl[i].IsScatter);
		v.push_back(fixed_raw_of(MissionControl[i].Rate));
		v.push_back(fixed_raw_of(MissionControl[i].AARate));
	}

	for (int i = 0; i < 225; i++) push_ptr(v, (void *)TutorialText[i]);

	v.push_back(RuleINI._stub);
	v.push_back(AftermathINI._stub);
	v.push_back(Rule._stub);
	push_ptr(v, Keyboard);

	for (int i = 0; i < PCOLOR_COUNT; i++) push_remap(v, ColorRemaps[i]);
	push_remap(v, MetalScheme);
	push_remap(v, GreyScheme);

	v.push_back(NonCriticalRandomNumber._stub);
	v.push_back(CryptRandom._stub);
	v.push_back(CurrentObject._stub);

	v.push_back(PreserveVQAScreen);
	push_bool(v, BreakoutAllowed);
	push_bool(v, Brokeout);
	push_bool(v, SlowPalette);

	v.push_back(Scen._stub);
	v.push_back(SpeakQueue);
	push_bool(v, ScoresPresent);
	push_bool(v, AllowVoice);
	v.push_back((int64_t)Frame);

	push_bool(v, PlayerWins);
	push_bool(v, PlayerLoses);
	push_bool(v, PlayerRestarts);
	push_bool(v, PlayerAborts);

	for (int i = 0; i < 2; i++) push_ptr(v, SpeechBuffer[i]);
	for (int i = 0; i < 2; i++) v.push_back(SpeechRecord[i]);

	push_ptr(v, TheaterBuffer);
	v.push_back((int64_t)SpareTicks);
	v.push_back((int64_t)PathCount);
	v.push_back((int64_t)CellCount);
	v.push_back((int64_t)TargetScan);
	v.push_back((int64_t)SidebarRedraws);

	for (int i = 0; i < DMONO_COUNT; i++) v.push_back(MonoArray[i]._stub);
	v.push_back(MonoPage);

	push_ptr(v, TheaterData);
	push_ptr(v, MoviesMix);
	push_ptr(v, GeneralMix);
	push_ptr(v, ScoreMix);
	push_ptr(v, MainMix);
	push_ptr(v, ConquerMix);

	v.push_back(Options._stub);
	v.push_back(Logic._stub);
	v.push_back(Theme._stub);
	v.push_back(Map._stub);
	v.push_back(Score._stub);
	v.push_back(CreditDisplay._stub);
	v.push_back(Special._stub);

	push_bool(v, PassedProximity);
	v.push_back(Whom);
	v.push_back(ScenarioInit);
	push_bool(v, SpecialFlag);
	v.push_back(BuildLevel);

	push_ptr(v, (void *)SystemStrings);
	push_ptr(v, (void *)DebugStrings);
	push_bool(v, GameActive);
	v.push_back((int64_t)LParam);

	push_ptr(v, (void *)Metal12FontPtr);
	push_ptr(v, (void *)MapFontPtr);
	push_ptr(v, (void *)TypeFontPtr);
	push_ptr(v, (void *)Font3Ptr);
	push_ptr(v, (void *)Font6Ptr);
	push_ptr(v, (void *)EditorFont);
	push_ptr(v, (void *)Font8Ptr);
	push_ptr(v, (void *)FontLEDPtr);
	push_ptr(v, (void *)VCRFontPtr);
	push_ptr(v, (void *)ScoreFontPtr);
	push_ptr(v, (void *)GradFont6Ptr);

	push_ptr(v, PlayerPtr);

	push_palette(v, CCPalette);
	push_palette(v, GamePalette);
	push_palette(v, BlackPalette);
	push_palette(v, WhitePalette);
	push_palette(v, OriginalPalette);
	push_palette(v, ScorePalette);

	v.push_back(OutList.ActiveCount);
	v.push_back(DoList.ActiveCount);

	for (int i = 0; i < HOUSE_COUNT; i++) v.push_back(HouseTriggers[i].ActiveCount);
	v.push_back(MapTriggers.ActiveCount);
	v.push_back(MapTriggerID);
	v.push_back(LogicTriggers.ActiveCount);
	v.push_back(LogicTriggerID);

	v.push_back(Base._stub);
	push_ptr(v, Carryover);
	v.push_back((int64_t)ScenarioCRC);
	v.push_back(Session._stub);

	v.push_back(NewMaxAheadFrame1);
	v.push_back(NewMaxAheadFrame2);
	push_bool(v, bAftermathMultiplayer);

	v.push_back(Ipx.Arg1);
	v.push_back(Ipx.Arg2);
	v.push_back(Ipx.Arg3);
	v.push_back(Ipx.Arg4);
	v.push_back(Ipx.Arg5);
	v.push_back(Ipx.Arg6);

	v.push_back(Seed);
	v.push_back(CustomSeed);

	for (int r = 0; r < 9; r++)
		for (int c = 0; c < 9; c++) v.push_back(WindowList[r][c]);
	for (int r = 0; r < 1; r++)
		for (int c = 0; c < 8; c++) v.push_back(MenuList[r][c]);

	push_buffer(v, VisiblePage);
	push_buffer(v, HiddenPage);
	push_viewport(v, SeenBuff);
	push_viewport(v, HidPage);

	v.push_back(SoundOn);
	v.push_back(FrameTimer._stub);
	v.push_back(CountDownTimer._stub);

	v.push_back(NewConfig.DigitCard);
	v.push_back(NewConfig.Port);
	v.push_back(NewConfig.IRQ);
	v.push_back(NewConfig.DMA);
	v.push_back(NewConfig.BitsPerSample);
	v.push_back(NewConfig.Channels);
	v.push_back(NewConfig.Speed);
	push_bool(v, NewConfig.Reverse);
	for (int i = 0; i < 4; i++) v.push_back(NewConfig.Language[i]);

	v.push_back(LastTheater);
	v.push_back(SpecialDialog);
	v.push_back(RequiredCD);
	v.push_back(CurrentCD);
	v.push_back(MouseInstalled);

	v.push_back(LogLevel);
	for (int i = 0; i < MAX_LOG_LEVEL; i++) v.push_back((int64_t)LogLevelTime[i]);
	v.push_back((int64_t)LogLastTime);
	push_bool(v, LogDump_Print);

	v.push_back(TickCount._stub);
	push_bool(v, InDebugger);
	v.push_back(ReadyToQuit);
	v.push_back(UnitBuildPenalty);
	push_bool(v, bAutoSonarPulse);
	push_bool(v, MMXAvailable);
	push_bool(v, RunningAsDLL);
	push_bool(v, RunningFromEditor);

	v.push_back(Aircraft.ActiveCount);
	v.push_back(Anims.ActiveCount);
	v.push_back(Buildings.ActiveCount);
	v.push_back(Bullets.ActiveCount);
	v.push_back(Factories.ActiveCount);
	v.push_back(Houses.ActiveCount);
	v.push_back(Infantry.ActiveCount);
	v.push_back(Overlays.ActiveCount);
	v.push_back(Smudges.ActiveCount);
	v.push_back(Teams.ActiveCount);
	v.push_back(TeamTypes.ActiveCount);
	v.push_back(Templates.ActiveCount);
	v.push_back(Terrains.ActiveCount);
	v.push_back(Triggers.ActiveCount);
	v.push_back(Units.ActiveCount);
	v.push_back(Vessels.ActiveCount);
	v.push_back(TriggerTypes.ActiveCount);
	v.push_back(HouseTypes.ActiveCount);
	v.push_back(BuildingTypes.ActiveCount);
	v.push_back(AircraftTypes.ActiveCount);
	v.push_back(InfantryTypes.ActiveCount);
	v.push_back(BulletTypes.ActiveCount);
	v.push_back(AnimTypes.ActiveCount);
	v.push_back(UnitTypes.ActiveCount);
	v.push_back(VesselTypes.ActiveCount);
	v.push_back(TemplateTypes.ActiveCount);
	v.push_back(TerrainTypes.ActiveCount);
	v.push_back(OverlayTypes.ActiveCount);
	v.push_back(SmudgeTypes.ActiveCount);

	int64_t staging_sum = 0;
	int64_t staging_nonzero = 0;
	for (int i = 0; i < 32000; i++) {
		staging_sum += (int64_t)_staging_buffer[i];
		if (_staging_buffer[i] != 0) staging_nonzero++;
	}
	v.push_back(32000);
	v.push_back(staging_sum);
	v.push_back(staging_nonzero);
	return v;
}

static std::vector<int64_t> rust_snapshot() {
	std::vector<int64_t> out(8192, -999999);
	int written = cnc_globals_snapshot(out.data(), (int)out.size());
	expect_true("rust snapshot written positive", written > 0);
	expect_eq("rust snapshot len fn", cnc_globals_snapshot_len(), written);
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
	expect_eq("IsVQ640", IsVQ640, 0);
	expect_eq("GameVersion", (long long)GameVersion, 0);
	expect_eq("MTankDistance", MTankDistance, 15);
	expect_eq("CarrierLaunchDelay", CarrierLaunchDelay, 60);
	expect_eq("NewINIFormat", NewINIFormat, 0);
	expect_eq("QuakeUnitDamage raw", (long long)fixed_raw_of(QuakeUnitDamage), 0x03000000);
	expect_eq("QuakeBuildingDamage raw", (long long)fixed_raw_of(QuakeBuildingDamage), 0x03000000);
	expect_eq("ChronoTankDuration raw", (long long)fixed_raw_of(ChronoTankDuration), 0x03000000);
	expect_eq("QuakeInfantryDamage", QuakeInfantryDamage, 25);
	expect_eq("EngineerDamage raw", (long long)fixed_raw_of(EngineerDamage), 0x00550000);
	expect_eq("EngineerCaptureLevel raw", (long long)fixed_raw_of(EngineerCaptureLevel), 0x00400000);
	expect_eq("ScreenWidth", ScreenWidth, 3072);
	expect_eq("ScreenHeight", ScreenHeight, 3072);
	expect_eq("SysMemPage.Width", SysMemPage.Width, 356);
	expect_eq("SysMemPage.Height", SysMemPage.Height, 200);
	expect_true("SysMemPage.Ptr null", SysMemPage.Ptr == NULL);
	expect_eq("BreakoutAllowed", BreakoutAllowed, 1);
	expect_eq("AllowVoice", AllowVoice, 1);
	expect_eq("SpeakQueue", SpeakQueue, VOX_NONE);
	expect_eq("Frame", (long long)Frame, 0);
	expect_eq("MonoPage", MonoPage, DMONO_STRESS);
	expect_eq("BuildLevel", BuildLevel, 10);
	expect_eq("BlackPalette.Red", BlackPalette.Red, 0);
	expect_eq("WhitePalette.Red", WhitePalette.Red, 255);
	expect_eq("WhitePalette.Green", WhitePalette.Green, 255);
	expect_eq("WhitePalette.Blue", WhitePalette.Blue, 255);
	expect_eq("Ipx.Arg1", Ipx.Arg1, 4);
	expect_eq("Ipx.Arg2", Ipx.Arg2, 540);
	expect_eq("Ipx.Arg3", Ipx.Arg3, 160);
	expect_eq("Ipx.Arg4", Ipx.Arg4, 32);
	expect_eq("Ipx.Arg5 VIRGIN_SOCKET", Ipx.Arg5, 0x8813);
	expect_eq("Ipx.Arg6 COMMAND_AND_CONQUER0", Ipx.Arg6, 0xaa00);
	expect_eq("Seed", Seed, 0);
	expect_eq("CustomSeed", CustomSeed, 0);
	expect_eq("WindowList[0][2]", WindowList[0][2], 640);
	expect_eq("WindowList[0][3]", WindowList[0][3], 400);
	expect_eq("WindowList[0][4] WHITE", WindowList[0][4], WHITE);
	expect_eq("WindowList[0][5] BLACK", WindowList[0][5], BLACK);
	expect_eq("WindowList[0][8] pad", WindowList[0][8], 0);
	expect_eq("WindowList[2][5] LTGREY", WindowList[2][5], LTGREY);
	expect_eq("WindowList[3][4] LTGREY", WindowList[3][4], LTGREY);
	expect_eq("WindowList[3][5] DKGREY", WindowList[3][5], DKGREY);
	expect_eq("MenuList[0][5] WHITE", MenuList[0][5], WHITE);
	expect_eq("MenuList[0][6] PINK", MenuList[0][6], PINK);
	expect_true("SeenBuff.Buffer is VisiblePage", SeenBuff.Buffer == &VisiblePage);
	expect_true("HidPage.Buffer is HiddenPage", HidPage.Buffer == &HiddenPage);
	expect_eq("SeenBuff.Width", SeenBuff.Width, 3072);
	expect_eq("HidPage.Height", HidPage.Height, 3072);
	expect_eq("LastTheater", LastTheater, THEATER_NONE);
	expect_eq("SpecialDialog", SpecialDialog, SDLG_NONE);
	expect_eq("RequiredCD", RequiredCD, -1);
	expect_eq("CurrentCD", CurrentCD, -1);
	expect_eq("LogLevel", LogLevel, 0);
	expect_eq("UnitBuildPenalty", UnitBuildPenalty, 100);
	expect_eq("MissionControl[0].Mission", MissionControl[0].Mission, MISSION_NONE);
	expect_eq("MissionControl[0].IsRecruitable", MissionControl[0].IsRecruitable, 1);
	expect_eq("MissionControl[0].IsRetaliate", MissionControl[0].IsRetaliate, 1);
	expect_eq("MissionControl[0].IsScatter", MissionControl[0].IsScatter, 1);
	expect_eq("MissionControl[0].Rate raw .016", (long long)fixed_raw_of(MissionControl[0].Rate), 1048);
	expect_eq("MissionControl[0].AARate raw .016", (long long)fixed_raw_of(MissionControl[0].AARate), 1048);
	expect_eq("MissionControl[22].IsRecruitable", MissionControl[22].IsRecruitable, 1);
	expect_eq("TickCount stub", TickCount._stub, 0);
	expect_eq("Aircraft heap count", Aircraft.ActiveCount, 0);
	expect_eq("OutList count", OutList.ActiveCount, 0);
	expect_eq("DoList count", DoList.ActiveCount, 0);
	expect_true("TutorialText[0] null", TutorialText[0] == NULL);
	expect_true("TutorialText[224] null", TutorialText[224] == NULL);
	expect_true("NameOverride[24] null", NameOverride[24] == NULL);
	expect_true("WWMouse null", WWMouse == NULL);
	expect_true("Keyboard null", Keyboard == NULL);
	expect_true("PlayerPtr null", PlayerPtr == NULL);
	expect_true("TheaterData null", TheaterData == NULL);
	expect_eq("staging[0]", _staging_buffer[0], 0);
	expect_eq("staging[31999]", _staging_buffer[31999], 0);
}

int main() {
	pin_shipped_values();
	compare_snapshots("initial");

	// Mutation round-trip: identical writes on both sides.
	Frame = 12345;
	cnc_globals_set_frame(12345);
	Seed = -7;
	cnc_globals_set_seed(-7);
	Debug_Cheat = true;
	cnc_globals_set_debug_cheat(1);
	ScreenWidth = 800;
	cnc_globals_set_screen_width(800);
	BuildLevel = 4;
	cnc_globals_set_build_level(4);
	SpeakQueue = (VoxType)3;
	cnc_globals_set_speak_queue(3);
	WindowList[2][3] = 999;
	expect_eq("rust set_window_list", cnc_globals_set_window_list(2, 3, 999), 1);
	TeamFormData[3].TeamSpeed[4] = (SpeedType)2;
	expect_eq("rust set_team_speed", cnc_globals_set_team_speed(3, 4, 2), 1);
	ColorRemaps[1].Color = 9;
	expect_eq("rust set_color_remap_color", cnc_globals_set_color_remap_color(1, 9), 1);
	OutList.ActiveCount = 5;
	cnc_globals_set_outlist_active(5);
	Aircraft.ActiveCount = 3;
	expect_eq("rust set_heap_active", cnc_globals_set_heap_active(0, 3), 1);
	MissionControl[3].Rate = fixed(".5");
	expect_eq("rust set_mission_rate", cnc_globals_set_mission_rate(3, ".5"), 1);

	expect_eq("rust window out of range", cnc_globals_set_window_list(9, 0, 1), 0);
	expect_eq("rust team speed out of range", cnc_globals_set_team_speed(20, 0, 1), 0);
	expect_eq("rust heap out of range", cnc_globals_set_heap_active(29, 1), 0);
	expect_eq("rust mission rate out of range", cnc_globals_set_mission_rate(23, ".5"), 0);

	expect_eq("mutated Frame", (long long)Frame, 12345);
	expect_eq("mutated Seed", Seed, -7);
	expect_eq("mutated WindowList[2][3]", WindowList[2][3], 999);
	// fixed(".5"): frac 5, base 10 -> 5*65536/10 = 32768.
	expect_eq("mutated MissionControl[3].Rate raw", (long long)fixed_raw_of(MissionControl[3].Rate), 32768);

	compare_snapshots("mutated");

	std::printf("globals_diff: %d checks, %d failures\n", checks, failures);
	return failures ? 1 : 0;
}
