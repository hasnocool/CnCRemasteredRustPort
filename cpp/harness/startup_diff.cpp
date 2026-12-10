// Differential test: REDALERT/STARTUP.CPP vs the cpp2rust translation
// (rust/cnc_startup), over the shared closure in
// cpp/extracted/startup/startupstub.cpp (recorders over scripted inputs,
// translated with the unit).
//
// Measured with tools/measure_units.py --defines shipped: 323 own live
// lines (ENGLISH;WIN32). The TEN/MPATH/WOLAPI/MPEGMOVIE branches are
// compiled out of the shipped build and contribute nothing here.
//
// Swept: DllMain attach/detach/thread, DLL_Startup over low RAM, the
// network-path refusal, parse failure, the 640x400 / 320-wide /
// video-fail / video-fallback successes, config-unavailable (game and
// editor), the DDE spawn check, the intro/SlowPalette INI reads,
// InitDDraw, Prog_End (GlyphX early-out, normal, null why),
// Print_Error_Exit, Emergency_Exit's DLL early return,
// Read_Setup_Options (socket, DestNet bridge, defaults) and the empty
// Get_OS_Version. After every case the full snapshot (recorder, scripted
// inputs, game globals, session/special/options/IPX, WindowList, error
// handlers, object pointers, page geometry) is compared.
//
// Not swept, by design: Prog_End(fatal=true) dereferences null in the
// shipped code (making Print_Error_End_Exit uncallable in-process), and
// Emergency_Exit with RunningAsDLL==false ends in exit(code).
//
// Build/run (mirrors cpp/harness/run.sh conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 \
//     -Icpp/extracted/startup -isystem cpp/win32shim \
//     cpp/harness/startup_diff.cpp cpp/extracted/startup/startup.cpp \
//     cpp/extracted/startup/startupstub.cpp \
//     rust/target/release/libcnc_startup.a -lpthread -ldl -lm \
//     -o /tmp/cnc_startup_diff && /tmp/cnc_startup_diff
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>

#include "startupstub.h"

// The unit's own entry points (defined in startup.cpp).
bool DllMain(void * instance, unsigned int reason, void * reserved);
int DLL_Startup(char const * command_line_in);
bool InitDDraw(void);
void Prog_End(char const * why, bool fatal);
void Print_Error_End_Exit(char * string);
void Print_Error_Exit(char * string);
void Emergency_Exit(int code);
void Read_Setup_Options(RawFileClass * config_file);
void Get_OS_Version(void);
extern bool ProgEndCalled;
extern bool VideoBackBufferAllowed;
extern void * ProgramInstance;

// C ABI of the Rust translation.
extern "C" {
void cnc_startup_reset();
int cnc_startup_snapshot(int64_t * out, int len);
void cnc_startup_set_ram_free(int64_t value);
void cnc_startup_set_parse_result(int value);
void cnc_startup_set_disk_free(int64_t value);
void cnc_startup_set_config_available(int value);
void cnc_startup_set_audio_result(int value);
void cnc_startup_set_dde_game_info(int value);
void cnc_startup_set_video_results(int const * results, int count);
void cnc_startup_set_exe_path(char const * path);
void cnc_startup_ini_clear();
void cnc_startup_ini_set(char const * section, char const * entry, char const * value);
void cnc_startup_set_screen(int width, int height);
void cnc_startup_set_running_as_dll(int value);
void cnc_startup_set_running_from_editor(int value);
void cnc_startup_set_session_type(int value);
void cnc_startup_set_special_from_install(int value);
void cnc_startup_set_ready_to_quit(int value);
void cnc_startup_set_main_window(void * window);
void * cnc_startup_alloc_shape_buffer();
void * cnc_startup_alloc_big_buffer();
void * cnc_startup_alloc_theater_buffer();
void cnc_startup_alloc_windows_timer(int freq, int partial);
void cnc_startup_alloc_wwmouse(int x, int y);
int cnc_startup_dll_main(void * instance, unsigned int reason, void * reserved);
int cnc_startup_dll_startup(char const * command_line);
int cnc_startup_init_ddraw();
void cnc_startup_prog_end(char const * why, int fatal);
void cnc_startup_print_error_exit(char * text);
void cnc_startup_emergency_exit(int code);
void cnc_startup_read_setup_options();
void cnc_startup_get_os_version();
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

int64_t hash_str(char const * s)
{
	uint64_t h = 5381;
	for (unsigned char const * p = (unsigned char const *)s; *p; p++) {
		h = h * 33 + *p;
	}
	return (int64_t)h;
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
		r.SetSocketCalls, r.ClearCalls, r.SeenAttachCalls,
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
	v[n++] = StubRamFreeValue;
	v[n++] = StubParseResult ? 1 : 0;
	v[n++] = StubDiskFreeValue;
	v[n++] = StubConfigAvailable ? 1 : 0;
	v[n++] = StubAudioResult ? 1 : 0;
	v[n++] = StubDDEGameInfo ? 1 : 0;
	v[n++] = StubVideoResultCount;
	v[n++] = StubVideoResultIndex;
	v[n++] = ScreenWidth;
	v[n++] = ScreenHeight;
	v[n++] = ReadyToQuit;
	v[n++] = RunningAsDLL ? 1 : 0;
	v[n++] = RunningFromEditor ? 1 : 0;
	v[n++] = SpawnedFromWChat ? 1 : 0;
	v[n++] = SoundOn ? 1 : 0;
	v[n++] = MouseInstalled;
	v[n++] = BreakoutAllowed ? 1 : 0;
	v[n++] = SlowPalette ? 1 : 0;
	v[n++] = AllowHardwareBlitFills ? 1 : 0;
	v[n++] = VideoBackBufferAllowed ? 1 : 0;
	v[n++] = ProgEndCalled ? 1 : 0;
	v[n++] = (int)Session.Type;
	v[n++] = Session.AllowSolo;
	v[n++] = Session.IsBridge;
	for (int i = 0; i < 4; i++) {
		v[n++] = Session.BridgeNet.NetworkNumber[i];
	}
	for (int i = 0; i < 6; i++) {
		v[n++] = Session.BridgeNet.NodeAddress[i];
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
	v[n++] = Keyboard == NULL ? 1 : 0;
	v[n++] = _ShapeBuffer == NULL ? 1 : 0;
	v[n++] = BigShapeBufferStart == NULL ? 1 : 0;
	v[n++] = TheaterShapeBufferStart == NULL ? 1 : 0;
	v[n++] = 0;
	v[n++] = 0;
	v[n++] = 0;
	v[n++] = 0;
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
	v[n++] = BlackPalette.SetCalls;
}

void compare_snapshots(char const * what)
{
	static int64_t cppv[512];
	static int64_t rsv[512];
	int cn = 0;
	cpp_snapshot(cppv, cn);
	int rn = cnc_startup_snapshot(rsv, 512);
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
	memset(&Session, 0, sizeof(Session));
	memset(&Special, 0, sizeof(Special));
	memset(&Options, 0, sizeof(Options));
	memset(&Ipx, 0, sizeof(Ipx));
	memset(WindowList, 0, sizeof(WindowList));
	memset(&NewConfig, 0, sizeof(NewConfig));
	Memory_Error = NULL;
	Memory_Error_Exit = NULL;
	WindowsTimer = NULL;
	WWMouse = NULL;
	Keyboard = NULL;
	_ShapeBuffer = NULL;
	BigShapeBufferStart = NULL;
	TheaterShapeBufferStart = NULL;
	ProgramInstance = NULL;
	ProgEndCalled = false;
	VideoBackBufferAllowed = true;
	ScreenWidth = 0;
	ScreenHeight = 0;
	ReadyToQuit = 0;
	RunningAsDLL = false;
	RunningFromEditor = false;
	SpawnedFromWChat = false;
	SoundOn = false;
	MouseInstalled = 0;
	BreakoutAllowed = false;
	SlowPalette = false;
	AllowHardwareBlitFills = false;
	MainWindow = NULL;
	memset(&VisiblePage, 0, sizeof(VisiblePage));
	memset(&HiddenPage, 0, sizeof(HiddenPage));
	memset(&SeenBuff, 0, sizeof(SeenBuff));
	memset(&HidPage, 0, sizeof(HidPage));
	memset(&ModeXBuff, 0, sizeof(ModeXBuff));
	memset(&BlackPalette, 0, sizeof(BlackPalette));
}

void reset_both()
{
	reset_cpp();
	cnc_startup_reset();
}

void set_video_both(int const * results, int count)
{
	Stub_SetVideoResults(results, count);
	cnc_startup_set_video_results(results, count);
}

void ini_set_both(char const * section, char const * entry, char const * value)
{
	Stub_INI_Set(section, entry, value);
	cnc_startup_ini_set(section, entry, value);
}

} // namespace

int main()
{
	// DllMain attach.
	reset_both();
	{
		bool c = DllMain((void *)(uintptr_t)0x1234, DLL_PROCESS_ATTACH, NULL);
		int r = cnc_startup_dll_main((void *)(uintptr_t)0x1234, DLL_PROCESS_ATTACH, NULL);
		check_eq(c ? 1 : 0, r, "dll_main attach return");
		check_pinned(c ? 1 : 0, 1, "DllMain returns TRUE on attach");
		compare_snapshots("dll_main attach");
	}

	// DllMain detach with nothing allocated.
	reset_both();
	{
		bool c = DllMain(NULL, DLL_PROCESS_DETACH, NULL);
		int r = cnc_startup_dll_main(NULL, DLL_PROCESS_DETACH, NULL);
		check_eq(c ? 1 : 0, r, "dll_main detach return");
		check_eq(StubRecord.MFCDFreeAllCalls, 1, "detach MFCD::Free_All");
		check_eq(StubRecord.DLLShutdownCalls, 1, "detach DLL_Shutdown");
		check_eq(StubRecord.FreeHeapsCalls, 1, "detach Free_Heaps");
		compare_snapshots("dll_main detach null");
	}

	// DllMain detach releasing timer and buffers.
	reset_both();
	{
		WindowsTimer = new WinTimerClass(60, 0);
		_ShapeBuffer = new unsigned char[32];
		BigShapeBufferStart = (char *)malloc(32);
		TheaterShapeBufferStart = (char *)malloc(32);
		cnc_startup_alloc_windows_timer(60, 0);
		cnc_startup_alloc_shape_buffer();
		cnc_startup_alloc_big_buffer();
		cnc_startup_alloc_theater_buffer();
		bool c = DllMain(NULL, DLL_PROCESS_DETACH, NULL);
		int r = cnc_startup_dll_main(NULL, DLL_PROCESS_DETACH, NULL);
		check_eq(c ? 1 : 0, r, "dll_main detach buffers return");
		check_pinned(WindowsTimer == NULL ? 1 : 0, 1, "detach deletes WindowsTimer");
		compare_snapshots("dll_main detach buffers");
	}

	// DllMain thread attach: no-op.
	reset_both();
	{
		bool c = DllMain(NULL, DLL_THREAD_ATTACH, NULL);
		int r = cnc_startup_dll_main(NULL, DLL_THREAD_ATTACH, NULL);
		check_eq(c ? 1 : 0, r, "dll_main thread return");
		compare_snapshots("dll_main thread");
	}

	// DLL_Startup: insufficient RAM.
	reset_both();
	StubRamFreeValue = 100;
	cnc_startup_set_ram_free(100);
	{
		int c = DLL_Startup("");
		int r = cnc_startup_dll_startup("");
		check_eq(c, r, "low ram return");
		check_pinned(c, 1, "low RAM returns EXIT_FAILURE");
		compare_snapshots("startup low ram");
	}

	// DLL_Startup: network-path refusal.
	reset_both();
	{
		char const * cmd = "run f:\\projects\\c&c0 now";
		int c = DLL_Startup(cmd);
		int r = cnc_startup_dll_startup(cmd);
		check_eq(c, r, "network path return");
		check_eq(StubRecord.LastMessageBoxType, MB_OK | MB_ICONSTOP, "network refusal type");
		compare_snapshots("startup network path");
	}

	// DLL_Startup: command-line parse failure.
	reset_both();
	StubParseResult = false;
	cnc_startup_set_parse_result(0);
	{
		int c = DLL_Startup("");
		int r = cnc_startup_dll_startup("");
		check_eq(c, r, "parse fail return");
		check_pinned(c, 0, "parse failure returns EXIT_SUCCESS");
		check_eq(StubRecord.TimerNews, 0, "parse failure creates no timer");
		compare_snapshots("startup parse fail");
	}

	// DLL_Startup: full success at 640x400.
	reset_both();
	ScreenWidth = 640; ScreenHeight = 400;
	cnc_startup_set_screen(640, 400);
	set_video_both((int const []){ 1 }, 1);
	{
		int c = DLL_Startup("-one -two");
		int r = cnc_startup_dll_startup("-one -two");
		check_eq(c, r, "success return");
		check_pinned(c, 0, "success returns EXIT_SUCCESS");
		check_eq(StubRecord.MainGameCalls, 1, "success runs Main_Game");
		check_eq(StubRecord.IniPutBools, 1, "intro flag written back");
		check_eq(StubRecord.LastPutBoolValue, 0, "intro flag cleared");
		check_eq(WindowList[0][WINDOWWIDTH], 3072, "window width 3072");
		check_eq(WindowList[0][WINDOWHEIGHT], 3072, "window height 3072");
		check_eq(Memory_Error_Exit == &Print_Error_End_Exit ? 1 : 0, 1, "error exit is End_Exit in DLL path");
		compare_snapshots("startup success 640x400");
	}

	// DLL_Startup: 320-wide success uses ModeXBuff instead of HiddenPage.
	reset_both();
	ScreenWidth = 320; ScreenHeight = 200;
	cnc_startup_set_screen(320, 200);
	set_video_both((int const []){ 1 }, 1);
	{
		int c = DLL_Startup("");
		int r = cnc_startup_dll_startup("");
		check_eq(c, r, "320 success return");
		check_eq(ModeXBuff.InitCalls, 1, "320 inits ModeXBuff");
		check_eq(HiddenPage.InitCalls, 0, "320 skips HiddenPage");
		compare_snapshots("startup success 320");
	}

	// DLL_Startup: video mode failure. Read_Setup_Options has already
	// forced ScreenHeight to 3072 (both shipped branches spell 3072),
	// so the 400/480 fallback ladder is not reached: one attempt.
	reset_both();
	ScreenWidth = 640; ScreenHeight = 400;
	cnc_startup_set_screen(640, 400);
	set_video_both((int const []){ 0, 0 }, 2);
	{
		int c = DLL_Startup("");
		int r = cnc_startup_dll_startup("");
		check_eq(c, r, "video fail return");
		check_pinned(c, 1, "video failure returns EXIT_FAILURE");
		check_eq(StubRecord.VideoModeCalls, 1, "video attempted once at 3072");
		check_eq(StubRecord.LastVideoHeight, 3072, "video height forced by Read_Setup_Options");
		check_eq(StubRecord.MainGameCalls, 0, "video failure never reaches Main_Game");
		compare_snapshots("startup video fail");
	}

	// DLL_Startup: the single 3072 attempt fails first, queue unused.
	reset_both();
	ScreenWidth = 640; ScreenHeight = 400;
	cnc_startup_set_screen(640, 400);
	set_video_both((int const []){ 0, 1 }, 2);
	{
		int c = DLL_Startup("");
		int r = cnc_startup_dll_startup("");
		check_eq(c, r, "video fallback return");
		check_pinned(c, 1, "first video attempt failure is fatal");
		check_pinned(ScreenHeight, 3072, "ScreenHeight stays 3072");
		compare_snapshots("startup video fallback");
	}

	// DLL_Startup: config file unavailable (game path).
	reset_both();
	StubConfigAvailable = false;
	cnc_startup_set_config_available(0);
	ScreenWidth = 640; ScreenHeight = 400;
	cnc_startup_set_screen(640, 400);
	{
		int c = DLL_Startup("");
		int r = cnc_startup_dll_startup("");
		check_eq(c, r, "config unavailable return");
		check_pinned(c, 0, "config unavailable returns EXIT_SUCCESS");
		check_eq(StubRecord.KeyboardGets, 1, "config unavailable waits on keyboard");
		check_eq(StubRecord.MainGameCalls, 0, "config unavailable skips Main_Game");
		compare_snapshots("startup config unavailable");
	}

	// DLL_Startup: config unavailable from the editor prints nothing.
	reset_both();
	StubConfigAvailable = false;
	cnc_startup_set_config_available(0);
	RunningFromEditor = true;
	cnc_startup_set_running_from_editor(1);
	ScreenWidth = 640; ScreenHeight = 400;
	cnc_startup_set_screen(640, 400);
	{
		int c = DLL_Startup("");
		int r = cnc_startup_dll_startup("");
		check_eq(c, r, "editor config unavailable return");
		check_eq(StubRecord.KeyboardGets, 0, "editor path does not wait");
		compare_snapshots("startup editor unavailable");
	}

	// DLL_Startup: DDE spawn packet.
	reset_both();
	StubDDEGameInfo = true;
	cnc_startup_set_dde_game_info(1);
	ScreenWidth = 640; ScreenHeight = 400;
	cnc_startup_set_screen(640, 400);
	set_video_both((int const []){ 1 }, 1);
	{
		int c = DLL_Startup("");
		int r = cnc_startup_dll_startup("");
		check_eq(c, r, "dde success return");
		check_eq(StubRecord.CheckWChatCalls, 1, "DDE packet triggers WChat check");
		compare_snapshots("startup dde");
	}

	// DLL_Startup: intro disabled in the INI.
	reset_both();
	ini_set_both("Intro", "PlayIntro", "false");
	ScreenWidth = 640; ScreenHeight = 400;
	cnc_startup_set_screen(640, 400);
	set_video_both((int const []){ 1 }, 1);
	{
		int c = DLL_Startup("");
		int r = cnc_startup_dll_startup("");
		check_eq(c, r, "intro off return");
		check_eq(StubRecord.IniPutBools, 0, "intro off writes nothing back");
		check_eq(Special.IsFromInstall, 0, "intro off clears IsFromInstall");
		compare_snapshots("startup intro off");
	}

	// DLL_Startup: SlowPalette INI read.
	reset_both();
	ini_set_both("Options", "SlowPalette", "true");
	ScreenWidth = 640; ScreenHeight = 400;
	cnc_startup_set_screen(640, 400);
	set_video_both((int const []){ 1 }, 1);
	{
		int c = DLL_Startup("");
		int r = cnc_startup_dll_startup("");
		check_eq(c, r, "slow palette return");
		check_eq(SlowPalette ? 1 : 0, 1, "SlowPalette read true");
		compare_snapshots("startup slow palette");
	}

	// InitDDraw.
	reset_both();
	ScreenWidth = 800; ScreenHeight = 600;
	cnc_startup_set_screen(800, 600);
	{
		bool c = InitDDraw();
		int r = cnc_startup_init_ddraw();
		check_eq(c ? 1 : 0, r, "initddraw return");
		check_pinned(c ? 1 : 0, 1, "InitDDraw returns true");
		check_eq(VisiblePage.Flags, GBC_VISIBLE | GBC_VIDEOMEM, "visible page flags");
		check_eq(HiddenPage.Flags, GBC_VIDEOMEM, "hidden page flags");
		compare_snapshots("initddraw");
	}

	// Prog_End under GlyphX multiplayer: early return after debug prints.
	reset_both();
	Session.Type = GAME_GLYPHX_MULTIPLAYER;
	cnc_startup_set_session_type(GAME_GLYPHX_MULTIPLAYER);
	{
		Prog_End("bye", false);
		cnc_startup_prog_end("bye", 0);
		check_eq(StubRecord.SoundEndCalls, 0, "GlyphX Prog_End skips Sound_End");
		check_eq(ProgEndCalled ? 1 : 0, 0, "GlyphX Prog_End does not flag");
		check_eq(StubRecord.GlyphXPrintCalls, 2, "GlyphX Prog_End prints twice");
		compare_snapshots("prog_end glyphx");
	}

	// Prog_End normal: sound end, mouse/timer deleted, flag set.
	reset_both();
	{
		WindowsTimer = new WinTimerClass(60, 0);
		WWMouse = new WWMouseClass(&SeenBuff, 48, 48);
		cnc_startup_alloc_windows_timer(60, 0);
		cnc_startup_alloc_wwmouse(48, 48);
		Prog_End(NULL, false);
		cnc_startup_prog_end(NULL, 0);
		check_eq(StubRecord.SoundEndCalls, 1, "Prog_End ends sound");
		check_eq(ProgEndCalled ? 1 : 0, 1, "Prog_End flags");
		check_eq(WindowsTimer == NULL ? 1 : 0, 1, "Prog_End deletes timer");
		check_eq(WWMouse == NULL ? 1 : 0, 1, "Prog_End deletes mouse");
		compare_snapshots("prog_end normal");
	}

	// Print_Error_Exit as DLL.
	reset_both();
	RunningAsDLL = true;
	cnc_startup_set_running_as_dll(1);
	{
		Print_Error_Exit((char *)"oops");
		cnc_startup_print_error_exit((char *)"oops");
		check_eq(StubRecord.GlyphXPrintCalls, 1, "Print_Error_Exit debug-prints");
		compare_snapshots("print error exit");
	}

	// Emergency_Exit as DLL: immediate return.
	reset_both();
	RunningAsDLL = true;
	ReadyToQuit = 9;
	cnc_startup_set_running_as_dll(1);
	cnc_startup_set_ready_to_quit(9);
	{
		Emergency_Exit(7);
		cnc_startup_emergency_exit(7);
		check_eq(ReadyToQuit, 9, "Emergency_Exit DLL path leaves ReadyToQuit");
		compare_snapshots("emergency exit dll");
	}

	// Read_Setup_Options: full INI.
	reset_both();
	ini_set_both("Options", "VideoBackBuffer", "false");
	ini_set_both("Options", "HardwareFills", "false");
	ini_set_both("Options", "Socket", "5");
	ini_set_both("Options", "DestNet", "1.2.3.4.5.6");
	{
		RawFileClass f("REDALERT.INI");
		Read_Setup_Options(&f);
		cnc_startup_read_setup_options();
		check_eq(VideoBackBufferAllowed ? 1 : 0, 0, "VideoBackBuffer read false");
		check_eq(AllowHardwareBlitFills ? 1 : 0, 0, "HardwareFills read false");
		check_eq(Ipx.Socket, 0x4005, "socket gains 0x4000");
		check_eq(Session.IsBridge, 1, "DestNet sets bridge");
		check_eq(Session.BridgeNet.NetworkNumber[0], 1, "bridge net byte 0");
		check_eq(Session.BridgeNet.NodeAddress[5], 0xff, "bridge node broadcast");
		check_eq(ScreenHeight, 3072, "resolution branch height 3072");
		compare_snapshots("read setup options full");
	}

	// Read_Setup_Options: short DestNet never bridges.
	reset_both();
	ini_set_both("Options", "DestNet", "1.2.3");
	{
		RawFileClass f("REDALERT.INI");
		Read_Setup_Options(&f);
		cnc_startup_read_setup_options();
		check_eq(Session.IsBridge, 0, "short DestNet does not bridge");
		compare_snapshots("read setup options short net");
	}

	// Read_Setup_Options: empty INI takes defaults.
	reset_both();
	{
		RawFileClass f("REDALERT.INI");
		Read_Setup_Options(&f);
		cnc_startup_read_setup_options();
		check_eq(VideoBackBufferAllowed ? 1 : 0, 1, "VideoBackBuffer default true");
		check_eq(Ipx.Socket, 0, "socket default 0 untouched");
		compare_snapshots("read setup options defaults");
	}

	// Get_OS_Version: compiled-out body, no observable change.
	reset_both();
	{
		Get_OS_Version();
		cnc_startup_get_os_version();
		compare_snapshots("get os version");
	}

	std::printf("startup_diff: %d checks, %d failures\n", checks, failures);
	return failures ? 1 : 0;
}
