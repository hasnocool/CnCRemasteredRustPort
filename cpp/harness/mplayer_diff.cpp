// Differential test: REDALERT/MPLAYER.CPP vs the cpp2rust translation
// (rust/cnc_mplayer), over the shared closure in
// cpp/extracted/mplayer/mplayerstub.cpp (flattened gadget hierarchy,
// scripted key/Main_Loop/serial queues, translated with the unit).
//
// Measured with tools/measure_units.py --defines shipped: 417 own live
// lines (ENGLISH;WIN32). The TEN/MPATH readers and the `#ifdef NEVER`
// Computer_Message/Garble_Message bodies are compiled out of the
// shipped build.
//
// Swept: Select_MPlayer_Game over ESC/button cancel (IPX on/off), the
// IPX choice, modem-serial accept/decline, skirmish (which the shipped
// `#if (0)` block leaves looping), arrow-key navigation and wrap,
// surface-restore redraw; Surrender_Dialog over OK/ESC/arrow+Return
// and a scripted Main_Loop abort; Abort_Dialog over YES/NO/ESC;
// Computer_Message's empty body; Clear_Listbox and Clear_Vector over
// populated and empty containers. After every case the full snapshot
// (recorder, last dialog/caption/fancy-text/button geometry, session,
// IPX, surfaces, page state) is compared.
//
// Build/run (mirrors cpp/harness/run.sh conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 \
//     -Icpp/extracted/mplayer -isystem cpp/win32shim \
//     cpp/harness/mplayer_diff.cpp cpp/extracted/mplayer/mplayer.cpp \
//     cpp/extracted/mplayer/mplayerstub.cpp \
//     rust/target/release/libcnc_mplayer.a -lpthread -ldl -lm \
//     -o /tmp/cnc_mplayer_diff && /tmp/cnc_mplayer_diff
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "mplayerstub.h"

GameType Select_MPlayer_Game(void);
void Clear_Listbox(ListClass * list);
void Clear_Vector(DynamicVectorClass<NodeNameType *> * vector);
void Computer_Message(void);
int Surrender_Dialog(int text);
int Abort_Dialog(void);

extern "C" {
void cnc_mplayer_reset();
int cnc_mplayer_snapshot(int64_t * out, int len);
void cnc_mplayer_push_key(int key);
void cnc_mplayer_clear_keys();
void cnc_mplayer_set_main_loop_results(int const * results, int count);
void cnc_mplayer_set_serial_result(int value);
void cnc_mplayer_set_ipx_active(int value);
void cnc_mplayer_set_session_type(int value);
void cnc_mplayer_set_surfaces_restored(int value);
void cnc_mplayer_set_visible_page(int width, int height);
int cnc_mplayer_select_game();
int cnc_mplayer_surrender_dialog(int text);
int cnc_mplayer_abort_dialog();
void cnc_mplayer_computer_message();
void * cnc_mplayer_list_new();
void cnc_mplayer_list_add(void * list, char const * text);
int cnc_mplayer_list_count(void const * list);
void cnc_mplayer_list_free(void * list);
void cnc_mplayer_clear_listbox(void * list);
void * cnc_mplayer_vector_new();
void cnc_mplayer_vector_add(void * vector, char const * name);
int cnc_mplayer_vector_count(void const * vector);
void cnc_mplayer_vector_free(void * vector);
void cnc_mplayer_clear_vector(void * vector);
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
	MplayerStubRecord & r = StubRecord;
	int ints[] = {
		r.SetLogicPageCalls, r.HideMouseCalls, r.ShowMouseCalls,
		r.CallBackCalls, r.MainLoopCalls, r.LoadTitleCalls,
		r.DialogBoxCalls, r.DrawCaptionCalls, r.FancyTextIntCalls,
		r.FancyTextStrCalls, r.TextStringCalls, r.SerialDialogCalls,
		r.TurnOnCalls, r.TurnOffCalls, r.AddTailCalls,
		r.FlagListRedrawCalls, r.FlagRedrawCalls, r.DrawMeCalls,
		r.InputCalls, r.KeyboardClearCalls, r.PaletteSetCalls,
		r.ButtonCtorCalls, r.LastDialogX, r.LastDialogY, r.LastDialogW,
		r.LastDialogH, r.LastCaptionText, r.LastCaptionX,
		r.LastCaptionY, r.LastCaptionW, r.LastFancyTextId,
		r.LastFancyX, r.LastFancyY, r.LastFancyFlags, r.LastTurnOnId,
		r.LastTurnOffId, r.LastDrawMeId, r.LastDrawMeForced,
		r.LastButtonId, r.LastButtonText, r.LastButtonX, r.LastButtonY,
		r.LastButtonW, r.LastButtonH, r.LastAddTailThisId,
		r.LastAddTailObjectId, r.LastTextStringId,
	};
	for (size_t i = 0; i < sizeof(ints) / sizeof(ints[0]); i++) {
		v[n++] = ints[i];
	}
	v[n++] = hash_buf(r.LastFancyText, sizeof(r.LastFancyText));
	v[n++] = (int)Session.Type;
	v[n++] = Ipx.Active;
	v[n++] = AllSurfaces.SurfacesRestored;
	v[n++] = VisiblePage.Width;
	v[n++] = VisiblePage.Height;
	v[n++] = StubSerialResult;
	v[n++] = StubColorScheme;
	v[n++] = StubKeyIndex;
	v[n++] = StubKeyCount;
	v[n++] = StubMainLoopResultIndex;
	v[n++] = Map.FlagRedrawCalls;
	v[n++] = Map.RenderCalls;
	v[n++] = HidPage.ClearCalls;
	v[n++] = CCPalette.SetCalls;
	v[n++] = VisiblePage.BlitCalls;
	v[n++] = SeenBuff.BlitCalls;
	v[n++] = Keyboard ? Keyboard->ClearCalls : -1;
}

void compare_snapshots(char const * what)
{
	static int64_t cppv[512];
	static int64_t rsv[512];
	int cn = 0;
	cpp_snapshot(cppv, cn);
	int rn = cnc_mplayer_snapshot(rsv, 512);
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
	Session.Type = GAME_NORMAL;
	Ipx.Active = 0;
	memset(&Map, 0, sizeof(Map));
	AllSurfaces.SurfacesRestored = 0;
	Keyboard = new KeyboardClass();
	memset(&VisiblePage, 0, sizeof(VisiblePage));
	VisiblePage.Width = 320;
	VisiblePage.Height = 200;
	memset(&SeenBuff, 0, sizeof(SeenBuff));
	memset(&HidPage, 0, sizeof(HidPage));
	memset(&CCPalette, 0, sizeof(CCPalette));
}

void reset_both()
{
	reset_cpp();
	cnc_mplayer_reset();
}

void push_keys_both(int const * keys, int count)
{
	for (int i = 0; i < count; i++) {
		Stub_PushKey(keys[i]);
		cnc_mplayer_push_key(keys[i]);
	}
}

void set_ipx_both(int active)
{
	Ipx.Active = active;
	cnc_mplayer_set_ipx_active(active);
}

void set_session_both(int type)
{
	Session.Type = (GameType)type;
	cnc_mplayer_set_session_type(type);
}

void set_mainloop_both(int const * results, int count)
{
	Stub_SetMainLoopResults(results, count);
	cnc_mplayer_set_main_loop_results(results, count);
}

} // namespace

int main()
{
	// Select_MPlayer_Game: ESC cancels with IPX inactive.
	reset_both();
	push_keys_both((int const []){ KN_ESC }, 1);
	{
		GameType c = Select_MPlayer_Game();
		int r = cnc_mplayer_select_game();
		check_eq((int)c, r, "select esc return");
		check_pinned((int)c, GAME_NORMAL, "ESC returns GAME_NORMAL");
		check_eq(StubRecord.ButtonCtorCalls, 4, "four buttons constructed");
		check_eq(StubRecord.LastDialogW, 380, "dialog width 190*RESFACTOR");
		check_eq(StubRecord.LastDialogH, 138, "dialog height 78*RESFACTOR minus cancel row when IPX inactive");
		check_eq(StubRecord.LastDialogX, 130, "dialog x centred");
		check_eq(StubRecord.LastDialogY, 180, "dialog y 90*RESFACTOR");
		check_eq(StubRecord.LastCaptionText, TXT_SELECT_MPLAYER_GAME, "caption is select-game text");
		compare_snapshots("select esc ipx off");
	}

	// Select_MPlayer_Game: cancel button with IPX active.
	reset_both();
	set_ipx_both(1);
	push_keys_both((int const []){ 103 | KN_BUTTON }, 1);
	{
		GameType c = Select_MPlayer_Game();
		int r = cnc_mplayer_select_game();
		check_eq((int)c, r, "select cancel return");
		check_pinned((int)c, GAME_NORMAL, "cancel returns GAME_NORMAL");
		compare_snapshots("select cancel ipx on");
	}

	// Select_MPlayer_Game: IPX button.
	reset_both();
	set_ipx_both(1);
	push_keys_both((int const []){ 102 | KN_BUTTON }, 1);
	{
		GameType c = Select_MPlayer_Game();
		int r = cnc_mplayer_select_game();
		check_eq((int)c, r, "select ipx return");
		check_pinned((int)c, GAME_IPX, "IPX button returns GAME_IPX");
		compare_snapshots("select ipx button");
	}

	// Select_MPlayer_Game: modem/serial declined back to the dialog.
	reset_both();
	StubSerialResult = GAME_NORMAL;
	cnc_mplayer_set_serial_result(GAME_NORMAL);
	push_keys_both((int const []){ 100 | KN_BUTTON, KN_ESC }, 2);
	{
		GameType c = Select_MPlayer_Game();
		int r = cnc_mplayer_select_game();
		check_eq((int)c, r, "select serial decline return");
		check_pinned((int)c, GAME_NORMAL, "declined serial then ESC is GAME_NORMAL");
		check_eq(StubRecord.SerialDialogCalls, 1, "serial dialog shown once");
		check_eq(StubRecord.DialogBoxCalls, 2, "dialog redrawn after decline");
		compare_snapshots("select serial decline");
	}

	// Select_MPlayer_Game: modem/serial accepted exits the dialog.
	reset_both();
	StubSerialResult = GAME_MODEM;
	cnc_mplayer_set_serial_result(GAME_MODEM);
	push_keys_both((int const []){ 100 | KN_BUTTON }, 1);
	{
		GameType c = Select_MPlayer_Game();
		int r = cnc_mplayer_select_game();
		check_eq((int)c, r, "select serial accept return");
		check_pinned((int)c, GAME_MODEM, "accepted serial returns its GameType");
		compare_snapshots("select serial accept");
	}

	// Select_MPlayer_Game: skirmish sets Session.Type and keeps looping
	// (the shipped #if (0) scenario block is compiled out).
	reset_both();
	set_ipx_both(1);
	push_keys_both((int const []){ 101 | KN_BUTTON, KN_ESC }, 2);
	{
		GameType c = Select_MPlayer_Game();
		int r = cnc_mplayer_select_game();
		check_eq((int)c, r, "select skirmish return");
		check_pinned((int)c, GAME_NORMAL, "skirmish then ESC returns GAME_NORMAL");
		check_eq((int)Session.Type, GAME_SKIRMISH, "skirmish leaves Session.Type GAME_SKIRMISH");
		compare_snapshots("select skirmish");
	}

	// Select_MPlayer_Game: DOWN DOWN RETURN picks IPX.
	reset_both();
	set_ipx_both(1);
	push_keys_both((int const []){ KN_DOWN, KN_DOWN, KN_RETURN }, 3);
	{
		GameType c = Select_MPlayer_Game();
		int r = cnc_mplayer_select_game();
		check_eq((int)c, r, "select down return");
		check_pinned((int)c, GAME_IPX, "DOWN DOWN RETURN returns GAME_IPX");
		check_eq(StubRecord.LastTurnOnId, 102, "IPX button turned on");
		compare_snapshots("select down down return");
	}

	// Select_MPlayer_Game: UP from the first button wraps to cancel.
	reset_both();
	push_keys_both((int const []){ KN_UP, KN_ESC }, 2);
	{
		GameType c = Select_MPlayer_Game();
		int r = cnc_mplayer_select_game();
		check_eq((int)c, r, "select up wrap return");
		check_pinned((int)c, GAME_NORMAL, "UP wrap then ESC is GAME_NORMAL");
		check_eq(StubRecord.LastTurnOnId, 103, "wrap lands on cancel button");
		compare_snapshots("select up wrap");
	}

	// Select_MPlayer_Game: restored surfaces force a redraw.
	reset_both();
	AllSurfaces.SurfacesRestored = 1;
	cnc_mplayer_set_surfaces_restored(1);
	push_keys_both((int const []){ KN_ESC }, 1);
	{
		GameType c = Select_MPlayer_Game();
		int r = cnc_mplayer_select_game();
		check_eq((int)c, r, "select surfaces return");
		check_eq(AllSurfaces.SurfacesRestored, 0, "surfaces flag cleared");
		check_eq(VisiblePage.BlitCalls, 1, "saved page blitted back at setup");
		compare_snapshots("select surfaces restored");
	}

	// Surrender_Dialog: OK button.
	reset_both();
	set_session_both(GAME_SKIRMISH);
	push_keys_both((int const []){ 100 | KN_BUTTON }, 1);
	{
		int c = Surrender_Dialog(42);
		int r = cnc_mplayer_surrender_dialog(42);
		check_eq(c, r, "surrender ok return");
		check_pinned(c, 1, "OK surrenders");
		check_eq(StubRecord.LastDialogW, 480, "surrender dialog width 240*RESFACTOR");
		check_eq(StubRecord.LastDialogX, 80, "surrender dialog centred");
		check_eq(StubRecord.FancyTextStrCalls, 1, "surrender prints string form");
		check_eq(Map.RenderCalls, 1, "map rendered after dialog");
		compare_snapshots("surrender ok");
	}

	// Surrender_Dialog: ESC cancels.
	reset_both();
	set_session_both(GAME_SKIRMISH);
	push_keys_both((int const []){ KN_ESC }, 1);
	{
		int c = Surrender_Dialog(42);
		int r = cnc_mplayer_surrender_dialog(42);
		check_eq(c, r, "surrender esc return");
		check_pinned(c, 0, "ESC cancels surrender");
		compare_snapshots("surrender esc");
	}

	// Surrender_Dialog: RIGHT then RETURN picks cancel.
	reset_both();
	set_session_both(GAME_SKIRMISH);
	push_keys_both((int const []){ KN_RIGHT, KN_RETURN }, 2);
	{
		int c = Surrender_Dialog(42);
		int r = cnc_mplayer_surrender_dialog(42);
		check_eq(c, r, "surrender right return");
		check_pinned(c, 0, "RIGHT RETURN cancels");
		check_eq(StubRecord.LastTurnOnId, 101, "cancel button turned on");
		compare_snapshots("surrender right return");
	}

	// Surrender_Dialog: RIGHT LEFT RETURN picks OK again.
	reset_both();
	set_session_both(GAME_SKIRMISH);
	push_keys_both((int const []){ KN_RIGHT, KN_LEFT, KN_RETURN }, 3);
	{
		int c = Surrender_Dialog(42);
		int r = cnc_mplayer_surrender_dialog(42);
		check_eq(c, r, "surrender right-left return");
		check_pinned(c, 1, "RIGHT LEFT RETURN confirms");
		compare_snapshots("surrender right left return");
	}

	// Surrender_Dialog: scripted Main_Loop abort ends the dialog.
	reset_both();
	set_session_both(GAME_MODEM);
	set_mainloop_both((int const []){ 1 }, 1);
	push_keys_both((int const []){ KN_ESC }, 1);
	{
		int c = Surrender_Dialog(42);
		int r = cnc_mplayer_surrender_dialog(42);
		check_eq(c, r, "surrender mainloop return");
		check_pinned(c, 0, "Main_Loop abort cancels");
		check_eq(StubRecord.MainLoopCalls, 1, "Main_Loop polled once");
		compare_snapshots("surrender mainloop abort");
	}

	// Abort_Dialog: YES button.
	reset_both();
	set_session_both(GAME_SKIRMISH);
	push_keys_both((int const []){ 100 | KN_BUTTON }, 1);
	{
		int c = Abort_Dialog();
		int r = cnc_mplayer_abort_dialog();
		check_eq(c, r, "abort yes return");
		check_pinned(c, 1, "YES confirms abort");
		check_eq(StubRecord.LastDialogW, 340, "abort dialog width 170*RESFACTOR");
		check_eq(StubRecord.LastDialogX, 150, "abort dialog centred");
		compare_snapshots("abort yes");
	}

	// Abort_Dialog: RIGHT RETURN picks NO.
	reset_both();
	set_session_both(GAME_SKIRMISH);
	push_keys_both((int const []){ KN_RIGHT, KN_RETURN }, 2);
	{
		int c = Abort_Dialog();
		int r = cnc_mplayer_abort_dialog();
		check_eq(c, r, "abort right return");
		check_pinned(c, 0, "RIGHT RETURN cancels abort");
		compare_snapshots("abort right return");
	}

	// Abort_Dialog: ESC cancels.
	reset_both();
	set_session_both(GAME_SKIRMISH);
	push_keys_both((int const []){ KN_ESC }, 1);
	{
		int c = Abort_Dialog();
		int r = cnc_mplayer_abort_dialog();
		check_eq(c, r, "abort esc return");
		check_pinned(c, 0, "ESC cancels abort");
		compare_snapshots("abort esc");
	}

	// Computer_Message: shipped body is compiled out.
	reset_both();
	{
		Computer_Message();
		cnc_mplayer_computer_message();
		check_eq(StubRecord.DialogBoxCalls, 0, "Computer_Message does nothing");
		compare_snapshots("computer message");
	}

	// Clear_Listbox over a populated list.
	reset_both();
	{
		ListClass list;
		Stub_ListAdd(&list, "one");
		Stub_ListAdd(&list, "two");
		Stub_ListAdd(&list, "three");
		void * rlist = cnc_mplayer_list_new();
		cnc_mplayer_list_add(rlist, "one");
		cnc_mplayer_list_add(rlist, "two");
		cnc_mplayer_list_add(rlist, "three");
		Clear_Listbox(&list);
		cnc_mplayer_clear_listbox(rlist);
		check_eq(list.Count(), 0, "list emptied");
		check_eq(cnc_mplayer_list_count(rlist), 0, "rust list emptied");
		check_eq(list.RemoveCalls, 3, "three items removed");
		check_eq(list.FlagRedrawCalls, 1, "list flagged to redraw");
		cnc_mplayer_list_free(rlist);
		compare_snapshots("clear listbox");
	}

	// Clear_Listbox over an empty list.
	reset_both();
	{
		ListClass list;
		void * rlist = cnc_mplayer_list_new();
		Clear_Listbox(&list);
		cnc_mplayer_clear_listbox(rlist);
		check_eq(list.Count(), 0, "empty list stays empty");
		check_eq(list.FlagRedrawCalls, 1, "empty list flagged to redraw");
		cnc_mplayer_list_free(rlist);
		compare_snapshots("clear listbox empty");
	}

	// Clear_Vector over a populated vector.
	reset_both();
	{
		DynamicVectorClass<NodeNameType *> vector;
		vector.Add(Stub_NewNodeName("alpha"));
		vector.Add(Stub_NewNodeName("beta"));
		vector.Add(Stub_NewNodeName("gamma"));
		void * rvector = cnc_mplayer_vector_new();
		cnc_mplayer_vector_add(rvector, "alpha");
		cnc_mplayer_vector_add(rvector, "beta");
		cnc_mplayer_vector_add(rvector, "gamma");
		Clear_Vector(&vector);
		cnc_mplayer_clear_vector(rvector);
		check_eq(vector.Count(), 0, "vector emptied");
		check_eq(cnc_mplayer_vector_count(rvector), 0, "rust vector emptied");
		cnc_mplayer_vector_free(rvector);
		compare_snapshots("clear vector");
	}

	// Clear_Vector over an empty vector.
	reset_both();
	{
		DynamicVectorClass<NodeNameType *> vector;
		void * rvector = cnc_mplayer_vector_new();
		Clear_Vector(&vector);
		cnc_mplayer_clear_vector(rvector);
		check_eq(vector.Count(), 0, "empty vector stays empty");
		cnc_mplayer_vector_free(rvector);
		compare_snapshots("clear vector empty");
	}

	std::printf("mplayer_diff: %d checks, %d failures\n", checks, failures);
	return failures ? 1 : 0;
}
