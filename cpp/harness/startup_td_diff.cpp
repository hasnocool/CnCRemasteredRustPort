// Differential test: TIBERIANDAWN/STARTUP.CPP vs the cpp2rust translation
// (rust/cnc_startup_td), over the shared closure in
// cpp/extracted/startup_td/startupstub.cpp (recorders over scripted inputs,
// translated with the unit).
//
// Measured with tools/measure_units.py --defines shipped: 322 own live
// lines (WIN32). The GERMAN/FRENCH/JAPANESE branches are compiled out.
//
// Swept: DllMain attach/detach/thread, DLL_Startup over low RAM, the
// already-running refusal, parse failure, low disk space (continues),
// the 640-wide / 320-wide / video-fail successes and failures, config
// unavailable, the DDE spawn check, the intro/SlowPalette INI reads,
// Prog_End, Print_Error_Exit's DLL early return, Delete_Swap_Files and
// Read_Setup_Options (socket, DestNet bridge, defaults). After every
// case the full snapshot (recorder, scripted inputs, game globals,
// bridge/special/options/IPX, WindowList, error handlers, object
// pointers, page geometry) is compared.
//
// Not swept, by design: Prog_End(fatal=true) dereferences null in the
// shipped code (making Print_Error_End_Exit uncallable in-process),
// Print_Error_Exit with RunningAsDLL==false ends in exit(1), and the
// disk-low IDNO refusal (no Rust setter for StubMessageBoxResult).
//
// Build/run (mirrors cpp/harness/run.sh conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DWIN32 \
//     -Icpp/extracted/startup_td -isystem cpp/win32shim \
//     cpp/harness/startup_td_diff.cpp cpp/extracted/startup_td/startup.cpp \
//     cpp/extracted/startup_td/startupstub.cpp \
//     rust/target/release/libcnc_startup_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_startup_td_diff && /tmp/cnc_startup_td_diff
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>

#include "startupstub.h"

// The unit's own entry points (defined in startup.cpp).
bool DllMain(void * instance, unsigned int reason, void * reserved);
int DLL_Startup(char const * command_line_in);
void Prog_End(char const * why, bool fatal);
void Print_Error_End_Exit(char * string);
void Print_Error_Exit(char * string);
void Delete_Swap_Files(void);
void Read_Setup_Options(RawFileClass * config_file);
extern bool ProgEndCalled;
extern bool VideoBackBufferAllowed;
extern void * ProgramInstance;
extern int StubMessageBoxResult;

// C ABI of the Rust translation.
extern "C" {
void cnc_startup_td_reset();
int cnc_startup_td_snapshot(int64_t * out, int len);
void cnc_startup_td_set_ram_free(int64_t value);
void cnc_startup_td_set_parse_result(int value);
void cnc_startup_td_set_disk_free(int64_t value);
void cnc_startup_td_set_config_available(int value);
void cnc_startup_td_set_audio_result(int value);
void cnc_startup_td_set_dde_game_info(int value);
void cnc_startup_td_set_video_results(int const * results, int count);
void cnc_startup_td_set_exe_path(char const * path);
void cnc_startup_td_set_raw_content(char const * text);
void cnc_startup_td_set_screen(int width, int height);
void cnc_startup_td_set_running_as_dll(int value);
void cnc_startup_td_set_spawned_from_wchat(int value);
void cnc_startup_td_set_cc95_already_running(int value);
void cnc_startup_td_set_game_type(int value);
void cnc_startup_td_set_special_from_install(int value);
void cnc_startup_td_set_ready_to_quit(int value);
void cnc_startup_td_set_main_window(void * window);
void cnc_startup_td_alloc_windows_timer(int freq, int partial);
void cnc_startup_td_alloc_wwmouse(int x, int y);
int cnc_startup_td_dll_main(void * instance, unsigned int reason, void * reserved);
int cnc_startup_td_dll_startup(char const * command_line);
void cnc_startup_td_prog_end(char const * why, int fatal);
void cnc_startup_td_print_error_exit(char * text);
void cnc_startup_td_delete_swap_files();
void cnc_startup_td_read_setup_options();
}

namespace {

int failures = 0;
int checks = 0;

void check_eq(long long got, long long want, char const * what)
{
	checks++;
	if (got != want) {
		std::printf("FAIL %s: C++ %lld vs Rust %lld\n", what, got, want);
		failures++;
	}
}

void check_pinned(long long got, long long want, char const * what)
{
	checks++;
	if (got != want) {
		std::printf("FAIL %s: got %lld, the shipped value is %lld\n", what, got, want);
		failures++;
	}
}

int64_t hash_buf(char const * s, size_t n)
{
	uint64_t h = 5381;
	for (size_t i = 0; i < n && s[i]; i++) {
		h = h * 33 + (unsigned char)s[i];
	}
	return (int64_t)h;
}

void cpp_snapshot(int64_t * v, int & n)
{
	n = 0;
	StartupStubRecord & r = StubRecord;
	int ints[] = {
		r.RamFreeCalls, r.ParseCalls, r.DiskCalls, r.ConfigReadCalls,
		r.CreateWindowCalls, r.AudioInitCalls, r.VideoModeCalls,
		r.MainGameCalls, r.SoundEndCalls, r.FreeHeapsCalls,
		r.DLLShutdownCalls, r.MFCDFreeAllCalls, r.GlyphXPrintCalls,
		r.MessageBoxCalls, r.PostMessageCalls, r.GetModuleFileNameCalls,
		r.CheckWChatCalls, r.CompressedShapesCalls, r.KeyboardNews,
		r.TimerNews, r.MouseNews, r.KeyboardChecks, r.KeyboardGets,
		r.IniLoads, r.IniSaves, r.IniPutBools, r.OptionsAdjustCalls,
		r.ClearCalls, r.SeenAttachCalls, r.SetSocketCalls,
		r.LastVideoWidth, r.LastVideoHeight, r.LastCreateWidth,
		r.LastCreateHeight, r.LastMessageBoxType, r.LastPostMessage,
		r.MainGameArgc,
	};
	for (size_t i = 0; i < sizeof(ints) / sizeof(ints[0]); i++) {
		v[n++] = ints[i];
	}
	v[n++] = hash_buf(r.LastGlyphX, sizeof(r.LastGlyphX));
	v[n++] = hash_buf(r.MainGameArgv0, sizeof(r.MainGameArgv0));
	v[n++] = hash_buf(r.ExePathCopy, sizeof(r.ExePathCopy));
	v[n++] = hash_buf(r.LastPutBoolSection, sizeof(r.LastPutBoolSection));
	v[n++] = hash_buf(r.LastPutBoolEntry, sizeof(r.LastPutBoolEntry));
	v[n++] = r.LastPutBoolValue;
	int ints2[] = {
		r.LoadAllocCalls, r.ProfileGetCalls, r.ProfileIntCalls,
		r.ProfileWriteCalls, r.RawSizeCalls, r.RawReadCalls,
		r.RawReadLastLen, r.RawWriteCalls, r.RawWriteLastLen,
	};
	for (size_t i = 0; i < sizeof(ints2) / sizeof(ints2[0]); i++) {
		v[n++] = ints2[i];
	}
	v[n++] = hash_buf(r.RawWriteLastText, sizeof(r.RawWriteLastText));
	int ints3[] = {
		r.FindWindowCalls, r.SetForegroundCalls, r.ShowWindowCalls,
		r.MMXDetectCalls, r.InitMMXCalls, r.MixFreeAllCalls,
		r.UninitGameCalls, r.GetKeyCalls, r.KeyboardCheckCalls,
		r.KeyboardClearCalls, r.ConfigStructCalls,
	};
	for (size_t i = 0; i < sizeof(ints3) / sizeof(ints3[0]); i++) {
		v[n++] = ints3[i];
	}
	v[n++] = hash_buf(r.LastFindWindowClass, sizeof(r.LastFindWindowClass));
	v[n++] = hash_buf(r.LastFindWindowName, sizeof(r.LastFindWindowName));
	v[n++] = r.QuitAfter;
	v[n++] = StubRamFreeValue;
	v[n++] = StubParseResult ? 1 : 0;
	v[n++] = StubDiskFreeValue;
	v[n++] = StubConfigAvailable ? 1 : 0;
	v[n++] = StubAudioResult ? 1 : 0;
	v[n++] = StubDDEGameInfo ? 1 : 0;
	v[n++] = StubVideoResultCount;
	v[n++] = StubVideoResultIndex;
	v[n++] = StubMessageBoxResult;
	v[n++] = (int64_t)(uintptr_t)StubFindWindowResult;
	v[n++] = StubMMXResult ? 1 : 0;
	v[n++] = ScreenWidth;
	v[n++] = ScreenHeight;
	v[n++] = ReadyToQuit ? 1 : 0;
	v[n++] = RunningAsDLL ? 1 : 0;
	v[n++] = SpawnedFromWChat ? 1 : 0;
	v[n++] = SoundOn ? 1 : 0;
	v[n++] = MouseInstalled;
	v[n++] = BreakoutAllowed ? 1 : 0;
	v[n++] = SlowPalette ? 1 : 0;
	v[n++] = AllowHardwareBlitFills ? 1 : 0;
	v[n++] = VideoBackBufferAllowed ? 1 : 0;
	v[n++] = ProgEndCalled ? 1 : 0;
	v[n++] = IsV107 ? 1 : 0;
	v[n++] = IsBridge;
	v[n++] = MMXAvailable ? 1 : 0;
	v[n++] = (int)GameToPlay;
	for (int i = 0; i < 4; i++) {
		v[n++] = BridgeNet.NetworkNumber[i];
	}
	for (int i = 0; i < 6; i++) {
		v[n++] = BridgeNet.NodeAddress[i];
	}
	v[n++] = Special.IsFromInstall;
	v[n++] = Options.GameSpeed;
	v[n++] = Options.AdjustCalls;
	v[n++] = Ipx.Socket;
	v[n++] = Ipx.Active;
	v[n++] = Ipx.SetSocketCalls;
	for (int i = 0; i < 9; i++) {
		v[n++] = WindowList[i][0];
		v[n++] = WindowList[i][1];
	}
	v[n++] = Memory_Error ? 1 : 0;
	v[n++] = (Memory_Error_Exit == &Print_Error_End_Exit) ? 1
		: (Memory_Error_Exit == &Print_Error_Exit) ? 2
		: Memory_Error_Exit ? 3 : 0;
	v[n++] = ProgramInstance == NULL ? 1 : 0;
	v[n++] = WindowsTimer == NULL ? 1 : 0;
	v[n++] = WWMouse == NULL ? 1 : 0;
	v[n++] = 0; // Kbd is a value object in TD; slot kept for layout
	v[n++] = Palette == NULL ? 1 : 0;
	GraphicBufferClass * pages[] = { &VisiblePage, &HiddenPage, &SeenBuff, &HidPage, &ModeXBuff };
	for (int i = 0; i < 5; i++) {
		v[n++] = pages[i]->Width;
		v[n++] = pages[i]->Height;
		v[n++] = pages[i]->Flags;
		v[n++] = pages[i]->InitCalls;
		v[n++] = pages[i]->AttachCalls;
		v[n++] = pages[i]->ClearCalls;
		v[n++] = pages[i]->BlitCalls;
	}
}

void compare_snapshots(char const * what)
{
	static int64_t cppv[512];
	static int64_t rsv[512];
	int cn = 0;
	cpp_snapshot(cppv, cn);
	int rn = cnc_startup_td_snapshot(rsv, 512);
	check_eq(cn, rn, what);
	int lim = cn < rn ? cn : rn;
	for (int i = 0; i < lim; i++) {
		if (cppv[i] != rsv[i]) {
			char buf[128];
			std::snprintf(buf, sizeof(buf), "%s snapshot[%d]", what, i);
			check_eq(cppv[i], rsv[i], buf);
		} else {
			checks++;
		}
	}
}

void reset_cpp()
{
	Stub_Reset();
	memset(&BridgeNet, 0, sizeof(BridgeNet));
	memset(&Special, 0, sizeof(Special));
	memset(&Options, 0, sizeof(Options));
	memset(&Ipx, 0, sizeof(Ipx));
	memset(WindowList, 0, sizeof(WindowList));
	memset(&NewConfig, 0, sizeof(NewConfig));
	Memory_Error = NULL;
	Memory_Error_Exit = NULL;
	WindowsTimer = NULL;
	WWMouse = NULL;
	ProgramInstance = NULL;
	Palette = NULL;
	ProgEndCalled = false;
	VideoBackBufferAllowed = true;
	ScreenWidth = 0;
	ScreenHeight = 0;
	ReadyToQuit = false;
	RunningAsDLL = false;
	SpawnedFromWChat = false;
	SoundOn = false;
	MouseInstalled = 0;
	BreakoutAllowed = false;
	SlowPalette = false;
	AllowHardwareBlitFills = false;
	IsV107 = false;
	IsBridge = 0;
	MMXAvailable = false;
	GameToPlay = GAME_NORMAL;
	MainWindow = NULL;
	CC95AlreadyRunning = false;
	memset(&VisiblePage, 0, sizeof(VisiblePage));
	memset(&HiddenPage, 0, sizeof(HiddenPage));
	memset(&SeenBuff, 0, sizeof(SeenBuff));
	memset(&HidPage, 0, sizeof(HidPage));
	memset(&ModeXBuff, 0, sizeof(ModeXBuff));
}

void reset_both()
{
	reset_cpp();
	cnc_startup_td_reset();
}

void set_video_both(int const * results, int count)
{
	Stub_SetVideoResults(results, count);
	cnc_startup_td_set_video_results(results, count);
}

void set_raw_both(char const * text)
{
	Stub_SetRawContent(text);
	cnc_startup_td_set_raw_content(text);
}

} // namespace

int main()
{
	// DllMain attach.
	reset_both();
	{
		bool c = DllMain((void *)(uintptr_t)0x1234, DLL_PROCESS_ATTACH, NULL);
		int r = cnc_startup_td_dll_main((void *)(uintptr_t)0x1234, DLL_PROCESS_ATTACH, NULL);
		check_eq(c ? 1 : 0, r, "dll_main attach return");
		check_pinned(c ? 1 : 0, 1, "DllMain returns TRUE on attach");
		check_pinned(ProgramInstance == (void *)(uintptr_t)0x1234 ? 1 : 0, 1, "attach stores instance");
		compare_snapshots("dll_main attach");
	}

	// DllMain detach with nothing allocated.
	reset_both();
	{
		bool c = DllMain(NULL, DLL_PROCESS_DETACH, NULL);
		int r = cnc_startup_td_dll_main(NULL, DLL_PROCESS_DETACH, NULL);
		check_eq(c ? 1 : 0, r, "dll_main detach return");
		check_eq(StubRecord.DLLShutdownCalls, 1, "detach DLL_Shutdown");
		check_eq(StubRecord.MixFreeAllCalls, 1, "detach MixFileClass::Free_All");
		check_eq(StubRecord.UninitGameCalls, 1, "detach Uninit_Game");
		compare_snapshots("dll_main detach null");
	}

	// DllMain detach releasing the timer.
	reset_both();
	{
		WindowsTimer = new WinTimerClass(60, 0);
		cnc_startup_td_alloc_windows_timer(60, 0);
		bool c = DllMain(NULL, DLL_PROCESS_DETACH, NULL);
		int r = cnc_startup_td_dll_main(NULL, DLL_PROCESS_DETACH, NULL);
		check_eq(c ? 1 : 0, r, "dll_main detach timer return");
		check_pinned(WindowsTimer == NULL ? 1 : 0, 1, "detach deletes and nulls WindowsTimer");
		compare_snapshots("dll_main detach timer");
	}

	// DllMain thread attach/detach: no-op.
	reset_both();
	{
		bool c = DllMain(NULL, DLL_THREAD_ATTACH, NULL);
		int r = cnc_startup_td_dll_main(NULL, DLL_THREAD_ATTACH, NULL);
		check_eq(c ? 1 : 0, r, "dll_main thread attach return");
		bool c2 = DllMain(NULL, DLL_THREAD_DETACH, NULL);
		int r2 = cnc_startup_td_dll_main(NULL, DLL_THREAD_DETACH, NULL);
		check_eq(c2 ? 1 : 0, r2, "dll_main thread detach return");
		compare_snapshots("dll_main thread");
	}

	// DLL_Startup: insufficient RAM.
	reset_both();
	StubRamFreeValue = 100;
	cnc_startup_td_set_ram_free(100);
	{
		int c = DLL_Startup("");
		int r = cnc_startup_td_dll_startup("");
		check_eq(c, r, "low ram return");
		check_pinned(c, 1, "low RAM returns EXIT_FAILURE");
		compare_snapshots("startup low ram");
	}

	// DLL_Startup: already running, window not found.
	reset_both();
	CC95AlreadyRunning = true;
	cnc_startup_td_set_cc95_already_running(1);
	{
		int c = DLL_Startup("");
		int r = cnc_startup_td_dll_startup("");
		check_eq(c, r, "already running return");
		check_pinned(c, 0, "already running returns EXIT_SUCCESS");
		check_eq(StubRecord.FindWindowCalls, 1, "already running probes FindWindow");
		check_eq(StubRecord.SetForegroundCalls, 0, "no window to foreground");
		compare_snapshots("startup already running");
	}

	// DLL_Startup: command-line parse failure waits on the keyboard.
	reset_both();
	StubParseResult = false;
	cnc_startup_td_set_parse_result(0);
	{
		int c = DLL_Startup("");
		int r = cnc_startup_td_dll_startup("");
		check_eq(c, r, "parse fail return");
		check_pinned(c, 0, "parse failure returns EXIT_SUCCESS");
		check_eq(StubRecord.TimerNews, 0, "parse failure creates no timer");
		check_eq(StubRecord.KeyboardGets, 0, "parse failure never waits");
		compare_snapshots("startup parse fail");
	}

	// DLL_Startup: low disk space, player continues (reply != IDNO).
	reset_both();
	StubDiskFreeValue = 100;
	cnc_startup_td_set_disk_free(100);
	ScreenWidth = 640; ScreenHeight = 400;
	cnc_startup_td_set_screen(640, 400);
	set_video_both((int const []){ 1 }, 1);
	{
		int c = DLL_Startup("");
		int r = cnc_startup_td_dll_startup("");
		check_eq(c, r, "low disk return");
		check_eq(StubRecord.MessageBoxCalls >= 1 ? 1 : 0, 1, "low disk prompts");
		check_eq(StubRecord.MainGameCalls, 1, "low disk continues to Main_Game");
		compare_snapshots("startup low disk");
	}

	// DLL_Startup: full success at 640 wide.
	reset_both();
	ScreenWidth = 640; ScreenHeight = 400;
	cnc_startup_td_set_screen(640, 400);
	set_video_both((int const []){ 1 }, 1);
	{
		int c = DLL_Startup("-one -two");
		int r = cnc_startup_td_dll_startup("-one -two");
		check_eq(c, r, "success return");
		check_pinned(c, 0, "success returns EXIT_SUCCESS");
		check_eq(StubRecord.MainGameCalls, 1, "success runs Main_Game");
		check_eq(StubRecord.LastVideoHeight, 1536, "video height forced by Read_Setup_Options");
		check_eq(WindowList[0][WINDOWWIDTH], 192, "window width 192");
		check_eq(WindowList[0][WINDOWHEIGHT], 1536, "window height 1536");
		check_eq(MouseInstalled ? 1 : 0, 1, "mouse installed");
		check_eq(SlowPalette ? 1 : 0, 1, "SlowPalette defaults true");
		check_eq(Special.IsFromInstall, 1, "intro defaults to install run");
		check_eq(Memory_Error_Exit == &Print_Error_End_Exit ? 1 : 0, 1, "error exit is End_Exit in DLL path");
		compare_snapshots("startup success 640");
	}

	// DLL_Startup: 320-wide success uses ModeXBuff instead of HiddenPage.
	reset_both();
	ScreenWidth = 320; ScreenHeight = 200;
	cnc_startup_td_set_screen(320, 200);
	set_video_both((int const []){ 1 }, 1);
	{
		int c = DLL_Startup("");
		int r = cnc_startup_td_dll_startup("");
		check_eq(c, r, "320 success return");
		check_eq(ModeXBuff.InitCalls, 1, "320 inits ModeXBuff");
		check_eq(HiddenPage.InitCalls, 0, "320 skips HiddenPage");
		compare_snapshots("startup success 320");
	}

	// DLL_Startup: video mode failure (height already forced to 1536,
	// so the 400/480 fallback ladder is not reached: one attempt).
	reset_both();
	ScreenWidth = 640; ScreenHeight = 400;
	cnc_startup_td_set_screen(640, 400);
	set_video_both((int const []){ 0 }, 1);
	{
		int c = DLL_Startup("");
		int r = cnc_startup_td_dll_startup("");
		check_eq(c, r, "video fail return");
		check_pinned(c, 1, "video failure returns EXIT_FAILURE");
		check_eq(StubRecord.VideoModeCalls, 1, "video attempted once at 1536");
		check_eq(StubRecord.MainGameCalls, 0, "video failure never reaches Main_Game");
		check_eq(Palette == NULL ? 1 : 0, 0, "video failure leaves Palette dangling (shipped)");
		compare_snapshots("startup video fail");
	}

	// DLL_Startup: config file unavailable.
	reset_both();
	StubConfigAvailable = false;
	cnc_startup_td_set_config_available(0);
	ScreenWidth = 640; ScreenHeight = 400;
	cnc_startup_td_set_screen(640, 400);
	{
		int c = DLL_Startup("");
		int r = cnc_startup_td_dll_startup("");
		check_eq(c, r, "config unavailable return");
		check_pinned(c, 0, "config unavailable returns EXIT_SUCCESS");
		check_eq(StubRecord.TimerNews, 1, "config unavailable created timer first");
		check_eq(StubRecord.KeyboardGets, 1, "config unavailable waits on Kbd.Get");
		check_eq(StubRecord.MainGameCalls, 0, "config unavailable skips Main_Game");
		compare_snapshots("startup config unavailable");
	}

	// DLL_Startup: DDE spawn packet.
	reset_both();
	StubDDEGameInfo = true;
	cnc_startup_td_set_dde_game_info(1);
	ScreenWidth = 640; ScreenHeight = 400;
	cnc_startup_td_set_screen(640, 400);
	set_video_both((int const []){ 1 }, 1);
	{
		int c = DLL_Startup("");
		int r = cnc_startup_td_dll_startup("");
		check_eq(c, r, "dde success return");
		check_eq(StubRecord.CheckWChatCalls, 1, "DDE packet triggers WChat check");
		compare_snapshots("startup dde");
	}

	// DLL_Startup: intro disabled in the raw profile.
	reset_both();
	set_raw_both("[Intro]\nPlayIntro=No\n");
	ScreenWidth = 640; ScreenHeight = 400;
	cnc_startup_td_set_screen(640, 400);
	set_video_both((int const []){ 1 }, 1);
	{
		int c = DLL_Startup("");
		int r = cnc_startup_td_dll_startup("");
		check_eq(c, r, "intro off return");
		check_eq(Special.IsFromInstall, 0, "intro off clears IsFromInstall");
		check_eq(StubRecord.ProfileWriteCalls >= 1 ? 1 : 0, 1, "intro flag written back");
		compare_snapshots("startup intro off");
	}

	// DLL_Startup: SlowPalette off in the raw profile.
	reset_both();
	set_raw_both("[Options]\nSlowPalette=0\n");
	ScreenWidth = 640; ScreenHeight = 400;
	cnc_startup_td_set_screen(640, 400);
	set_video_both((int const []){ 1 }, 1);
	{
		int c = DLL_Startup("");
		int r = cnc_startup_td_dll_startup("");
		check_eq(c, r, "slow palette off return");
		check_eq(SlowPalette ? 1 : 0, 0, "SlowPalette read false");
		compare_snapshots("startup slow palette off");
	}

	// Prog_End normal: sound end, mouse/timer/palette deleted, flag set.
	reset_both();
	{
		WindowsTimer = new WinTimerClass(60, 0);
		WWMouse = new WWMouseClass(&SeenBuff, 48, 48);
		Palette = new unsigned char[768];
		cnc_startup_td_alloc_windows_timer(60, 0);
		cnc_startup_td_alloc_wwmouse(48, 48);
		Prog_End("bye", false);
		cnc_startup_td_prog_end("bye", 0);
		check_eq(StubRecord.SoundEndCalls, 1, "Prog_End ends sound");
		check_eq(ProgEndCalled ? 1 : 0, 1, "Prog_End flags");
		check_eq(WindowsTimer == NULL ? 1 : 0, 1, "Prog_End deletes timer");
		check_eq(WWMouse == NULL ? 1 : 0, 1, "Prog_End deletes mouse");
		check_eq(Palette == NULL ? 1 : 0, 1, "Prog_End deletes palette");
		check_eq(StubRecord.GlyphXPrintCalls, 2, "Prog_End prints twice");
		compare_snapshots("prog_end normal");
	}

	// Prog_End with null why: one GlyphX print.
	reset_both();
	{
		Prog_End(NULL, false);
		cnc_startup_td_prog_end(NULL, 0);
		check_eq(StubRecord.GlyphXPrintCalls, 1, "Prog_End null why prints once");
		check_eq(ProgEndCalled ? 1 : 0, 1, "Prog_End null why flags");
		compare_snapshots("prog_end null why");
	}

	// Print_Error_Exit as DLL: immediate return.
	reset_both();
	RunningAsDLL = true;
	cnc_startup_td_set_running_as_dll(1);
	{
		Print_Error_Exit((char *)"oops");
		cnc_startup_td_print_error_exit((char *)"oops");
		compare_snapshots("print error exit dll");
	}

	// Delete_Swap_Files: compiled-out body, no observable change.
	reset_both();
	{
		Delete_Swap_Files();
		cnc_startup_td_delete_swap_files();
		compare_snapshots("delete swap files");
	}

	// Read_Setup_Options: full raw profile.
	reset_both();
	set_raw_both("[Options]\nVideoBackBuffer=0\nHardwareFills=0\nSocket=5\nDestNet=1.2.3.4.5.6\n");
	{
		RawFileClass f("CONQUER.INI");
		Read_Setup_Options(&f);
		cnc_startup_td_read_setup_options();
		check_eq(VideoBackBufferAllowed ? 1 : 0, 0, "VideoBackBuffer read false");
		check_eq(AllowHardwareBlitFills ? 1 : 0, 0, "HardwareFills read false");
		check_eq(Ipx.Socket, 0x4005, "socket gains 0x4000");
		check_eq(IsBridge, 1, "DestNet sets bridge");
		check_eq(BridgeNet.NetworkNumber[0], 1, "bridge net byte 0");
		check_eq(BridgeNet.NetworkNumber[3], 4, "bridge net byte 3");
		check_eq(BridgeNet.NodeAddress[5], 0xff, "bridge node broadcast");
		check_eq(ScreenHeight, 1536, "resolution branch height 1536");
		compare_snapshots("read setup options full");
	}

	// Read_Setup_Options: short DestNet never bridges.
	reset_both();
	set_raw_both("[Options]\nDestNet=1.2.3\n");
	{
		RawFileClass f("CONQUER.INI");
		Read_Setup_Options(&f);
		cnc_startup_td_read_setup_options();
		check_eq(IsBridge, 0, "short DestNet does not bridge");
		compare_snapshots("read setup options short net");
	}

	// Read_Setup_Options: empty profile takes defaults.
	reset_both();
	{
		RawFileClass f("CONQUER.INI");
		Read_Setup_Options(&f);
		cnc_startup_td_read_setup_options();
		check_eq(VideoBackBufferAllowed ? 1 : 0, 1, "VideoBackBuffer default true");
		check_eq(Ipx.Socket, 0, "socket default 0 untouched");
		check_eq(ScreenHeight, 1536, "resolution default height 1536");
		compare_snapshots("read setup options defaults");
	}

	// Read_Setup_Options: unavailable config file reads nothing.
	reset_both();
	StubConfigAvailable = false;
	cnc_startup_td_set_config_available(0);
	{
		RawFileClass f("CONQUER.INI");
		Read_Setup_Options(&f);
		cnc_startup_td_read_setup_options();
		check_eq(StubRecord.ProfileIntCalls, 0, "unavailable config reads no ints");
		check_eq(VideoBackBufferAllowed ? 1 : 0, 1, "unavailable config leaves defaults");
		compare_snapshots("read setup options unavailable");
	}

	std::printf("startup_td_diff: %d checks, %d failures\n", checks, failures);
	return failures ? 1 : 0;
}
