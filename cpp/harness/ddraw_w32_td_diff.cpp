// Differential test: TIBERIANDAWN/WIN32LIB/DDRAW.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/ddraw_w32_td -isystem cpp/win32shim \
//   cpp/harness/ddraw_w32_td_diff.cpp cpp/extracted/ddraw_w32_td/ddraw.cpp \
//   cpp/extracted/ddraw_w32_td/ddrawstub.cpp \
//   rust/target/release/libcnc_ddraw_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_ddraw_w32_td_diff
#include <cstdio>
#include <cstring>
#include "ddraw_w32_td.h"
extern LPDIRECTDRAW DirectDrawObject;
extern LPDIRECTDRAWSURFACE PaletteSurface;
extern LPDIRECTDRAWPALETTE PalettePtr;
extern BOOL FirstPaletteSet;
extern BOOL CanVblankSync;
extern BOOL OverlappedVideoBlits;
extern SurfaceMonitorClass AllSurfaces;
extern void (*Misc_Focus_Loss_Function)(void);
extern void (*Misc_Focus_Restore_Function)(void);
extern PALETTEENTRY PaletteEntries[256];
extern "C" {
void cnc_ddraw_w32_td_reset_state(void);
void cnc_ddraw_w32_td_process_dd_result(long, int);
void cnc_ddraw_w32_td_check_overlapped(void);
int cnc_ddraw_w32_td_set_video_mode(void *, int, int, int);
void cnc_ddraw_w32_td_reset_video_mode(void);
unsigned int cnc_ddraw_w32_td_get_free_video_memory(void);
unsigned int cnc_ddraw_w32_td_get_video_hardware_capabilities(void);
void cnc_ddraw_w32_td_wait_vert_blank(void);
void cnc_ddraw_w32_td_set_dd_palette(void *);
void cnc_ddraw_w32_td_wait_blit(void);
void cnc_ddraw_w32_td_set_direct_draw_object(void *);
void *cnc_ddraw_w32_td_direct_draw_object(void);
void cnc_ddraw_w32_td_set_palette_surface(void *);
void cnc_ddraw_w32_td_set_palette_ptr(void *);
int cnc_ddraw_w32_td_first_palette_set(void);
int cnc_ddraw_w32_td_can_vblank_sync(void);
int cnc_ddraw_w32_td_overlapped(void);
void cnc_ddraw_w32_td_monitor_add(void *);
void cnc_ddraw_w32_td_monitor_remove(void *);
int cnc_ddraw_w32_td_monitor_got(void *);
void cnc_ddraw_w32_td_monitor_restore(void);
void cnc_ddraw_w32_td_monitor_set_focus(int);
void cnc_ddraw_w32_td_monitor_release(void);
int cnc_ddraw_w32_td_monitor_in_focus(void);
int cnc_ddraw_w32_td_monitor_restored(void);
unsigned long cnc_ddraw_w32_td_monitor_count(void);
void *cnc_ddraw_w32_td_monitor_slot(unsigned long);
void cnc_ddraw_w32_td_recorder_reset(void);
void *cnc_ddraw_w32_td_new_surface(void);
void *cnc_ddraw_w32_td_new_palette(void);
void *cnc_ddraw_w32_td_dd(void);
void cnc_ddraw_w32_td_set_get_caps_result(long);
void cnc_ddraw_w32_td_set_caps(unsigned long, unsigned long);
void cnc_ddraw_w32_td_set_wait_result(long);
void cnc_ddraw_w32_td_set_restore_result(long);
void cnc_ddraw_w32_td_set_blt_busy(long);
void cnc_ddraw_w32_td_set_blt_lost(int);
void cnc_ddraw_w32_td_set_blit_smear(int);
void cnc_ddraw_w32_td_set_screen_width(int);
int cnc_ddraw_w32_td_message_box_calls(void);
void cnc_ddraw_w32_td_message_box_text(char *, int);
void cnc_ddraw_w32_td_message_box_caption(char *, int);
unsigned int cnc_ddraw_w32_td_message_box_type(void);
int cnc_ddraw_w32_td_restore_display_mode_calls(void);
int cnc_ddraw_w32_td_release_calls(void);
int cnc_ddraw_w32_td_get_caps_calls(void);
int cnc_ddraw_w32_td_wait_calls(void);
unsigned long cnc_ddraw_w32_td_wait_flags(void);
int cnc_ddraw_w32_td_set_palette_calls(void);
int cnc_ddraw_w32_td_set_entries_calls(void);
void cnc_ddraw_w32_td_set_entries_last(PALETTEENTRY *);
long cnc_ddraw_w32_td_blt_status_calls(void);
PALETTEENTRY cnc_ddraw_w32_td_palette_entry(unsigned long);
void cnc_ddraw_w32_td_set_focus_loss_fn(void (*)(void));
void cnc_ddraw_w32_td_set_focus_restore_fn(void (*)(void));
void cnc_ddraw_w32_td_current_palette_set(unsigned char *);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static int loss_calls = 0, restore_calls = 0;
static void on_loss(void) { loss_calls++; }
static void on_restore(void) { restore_calls++; }
static void cpp_reset(void)
{
	CNC_DDRAW_W32_TD_Reset();
	DirectDrawObject = NULL;
	PaletteSurface = NULL;
	PalettePtr = NULL;
	FirstPaletteSet = FALSE;
	CanVblankSync = TRUE;
	OverlappedVideoBlits = TRUE;
	AllSurfaces = SurfaceMonitorClass();
	Misc_Focus_Loss_Function = NULL;
	Misc_Focus_Restore_Function = NULL;
	memset(CurrentPalette, 0, sizeof(CurrentPalette));
	memset(PaletteEntries, 0, sizeof(PaletteEntries));
	loss_calls = 0;
	restore_calls = 0;
}
int main(void)
{
	char buf[640];
	char txt[512];
	unsigned char pal[768];
	PALETTEENTRY last[256];
	// Process_DD_Result: silent ok, shown ok, named, unknown.
	cpp_reset();
	Process_DD_Result(DD_OK, 0);
	CHECK(CNC_DDRAW_W32_TD_MessageBoxCalls() == 0, "cpp DD_OK silent");
	Process_DD_Result(DD_OK, 1);
	CNC_DDRAW_W32_TD_MessageBoxLastText(txt, sizeof(txt));
	CHECK(CNC_DDRAW_W32_TD_MessageBoxCalls() == 1 && strcmp(txt, "Direct Draw request went ok.") == 0 && CNC_DDRAW_W32_TD_MessageBoxLastType() == 48, "cpp DD_OK shown");
	Process_DD_Result(DDERR_GENERIC, 0);
	CNC_DDRAW_W32_TD_MessageBoxLastText(txt, sizeof(txt));
	CHECK(strcmp(txt, "Generic failure.") == 0, "cpp GENERIC text");
	Process_DD_Result(MAKE_DDHRESULT(100), 0);
	CNC_DDRAW_W32_TD_MessageBoxLastText(txt, sizeof(txt));
	CHECK(strcmp(txt, "One or more of the caps bits passed to the callback are incorrect.") == 0, "cpp INVALIDCAPS text");
	Process_DD_Result(0x1234, 0);
	CNC_DDRAW_W32_TD_MessageBoxLastText(txt, sizeof(txt));
	CHECK(strcmp(txt, "Unrecognised Direct Draw result code: 4660") == 0, "cpp unknown text");
	cnc_ddraw_w32_td_reset_state();
	cnc_ddraw_w32_td_process_dd_result(DD_OK, 0);
	CHECK(cnc_ddraw_w32_td_message_box_calls() == 0, "rs DD_OK silent");
	cnc_ddraw_w32_td_process_dd_result(DD_OK, 1);
	cnc_ddraw_w32_td_message_box_text(txt, sizeof(txt));
	CHECK(cnc_ddraw_w32_td_message_box_calls() == 1 && strcmp(txt, "Direct Draw request went ok.") == 0 && cnc_ddraw_w32_td_message_box_type() == 48, "rs DD_OK shown");
	cnc_ddraw_w32_td_process_dd_result(DDERR_GENERIC, 0);
	cnc_ddraw_w32_td_message_box_text(txt, sizeof(txt));
	CHECK(strcmp(txt, "Generic failure.") == 0, "rs GENERIC text");
	cnc_ddraw_w32_td_process_dd_result(0x1234, 0);
	cnc_ddraw_w32_td_message_box_text(txt, sizeof(txt));
	CHECK(strcmp(txt, "Unrecognised Direct Draw result code: 4660") == 0, "rs unknown text");
	// Set_Video_Mode always TRUE, no DD object created.
	cpp_reset();
	CHECK(Set_Video_Mode(NULL, 320, 200, 8) == TRUE && DirectDrawObject == NULL, "cpp Set_Video_Mode TRUE");
	CHECK(cnc_ddraw_w32_td_set_video_mode(NULL, 800, 600, 16) == 1 && cnc_ddraw_w32_td_direct_draw_object() == NULL, "rs Set_Video_Mode TRUE");
	// Caps + free memory.
	cpp_reset();
	CHECK(Get_Video_Hardware_Capabilities() == 0 && Get_Free_Video_Memory() == 0 && CNC_DDRAW_W32_TD_GetCapsCalls() == 0, "cpp caps no DD");
	DirectDrawObject = CNC_DDRAW_W32_TD_GetDD();
	CNC_DDRAW_W32_TD_SetCaps(0x40 | 0x80 | 0x10000 | 0x08000000 | 0x04000000 | 0x02000000, 777);
	std::snprintf(buf, sizeof buf, "cpp caps=%u free=%u calls=%d", Get_Video_Hardware_Capabilities(), Get_Free_Video_Memory(), CNC_DDRAW_W32_TD_GetCapsCalls());
	CHECK(Get_Video_Hardware_Capabilities() == 63 && Get_Free_Video_Memory() == 777, buf);
	cnc_ddraw_w32_td_reset_state();
	CHECK(cnc_ddraw_w32_td_get_video_hardware_capabilities() == 0 && cnc_ddraw_w32_td_get_free_video_memory() == 0, "rs caps no DD");
	cnc_ddraw_w32_td_set_direct_draw_object(cnc_ddraw_w32_td_dd());
	cnc_ddraw_w32_td_set_caps(0x40 | 0x80 | 0x10000 | 0x08000000 | 0x04000000 | 0x02000000, 777);
	CHECK(cnc_ddraw_w32_td_get_video_hardware_capabilities() == 63 && cnc_ddraw_w32_td_get_free_video_memory() == 777, "rs caps 63/777");
	CNC_DDRAW_W32_TD_SetGetCapsResult(DDERR_GENERIC);
	CHECK(Get_Video_Hardware_Capabilities() == 0 && Get_Free_Video_Memory() == 0, "cpp caps fail");
	cnc_ddraw_w32_td_set_get_caps_result(DDERR_GENERIC);
	CHECK(cnc_ddraw_w32_td_get_video_hardware_capabilities() == 0 && cnc_ddraw_w32_td_get_free_video_memory() == 0, "rs caps fail");
	// Reset_Video_Mode.
	cpp_reset();
	Reset_Video_Mode();
	CHECK(CNC_DDRAW_W32_TD_RestoreDisplayModeCalls() == 0, "cpp reset no DD");
	DirectDrawObject = CNC_DDRAW_W32_TD_GetDD();
	Reset_Video_Mode();
	CHECK(CNC_DDRAW_W32_TD_RestoreDisplayModeCalls() == 1 && CNC_DDRAW_W32_TD_ReleaseCalls() == 1 && DirectDrawObject == NULL, "cpp reset with DD");
	cnc_ddraw_w32_td_reset_state();
	cnc_ddraw_w32_td_set_direct_draw_object(cnc_ddraw_w32_td_dd());
	cnc_ddraw_w32_td_reset_video_mode();
	CHECK(cnc_ddraw_w32_td_restore_display_mode_calls() == 1 && cnc_ddraw_w32_td_release_calls() == 1 && cnc_ddraw_w32_td_direct_draw_object() == NULL, "rs reset with DD");
	// Wait_Vert_Blank.
	cpp_reset();
	Wait_Vert_Blank();
	CHECK(CNC_DDRAW_W32_TD_WaitCalls() == 0, "cpp vblank no DD");
	DirectDrawObject = CNC_DDRAW_W32_TD_GetDD();
	CNC_DDRAW_W32_TD_SetScreenWidth(320);
	Wait_Vert_Blank();
	CHECK(CNC_DDRAW_W32_TD_WaitCalls() == 0, "cpp vblank 320 skip");
	CNC_DDRAW_W32_TD_SetScreenWidth(640);
	CNC_DDRAW_W32_TD_SetWaitResult(E_NOTIMPL);
	Wait_Vert_Blank();
	CHECK(CNC_DDRAW_W32_TD_WaitCalls() == 1 && CNC_DDRAW_W32_TD_WaitFlags() == 1 && CanVblankSync == FALSE, "cpp vblank NOTIMPL clears sync");
	cnc_ddraw_w32_td_reset_state();
	cnc_ddraw_w32_td_set_direct_draw_object(cnc_ddraw_w32_td_dd());
	cnc_ddraw_w32_td_set_screen_width(640);
	cnc_ddraw_w32_td_set_wait_result(E_NOTIMPL);
	cnc_ddraw_w32_td_wait_vert_blank();
	CHECK(cnc_ddraw_w32_td_wait_calls() == 1 && cnc_ddraw_w32_td_wait_flags() == 1 && cnc_ddraw_w32_td_can_vblank_sync() == 0, "rs vblank NOTIMPL clears sync");
	// Set_DD_Palette.
	memset(pal, 0, sizeof(pal));
	pal[0] = 10; pal[1] = 20; pal[2] = 30; pal[765] = 63; pal[766] = 64; pal[767] = 255;
	cpp_reset();
	Set_DD_Palette(NULL);
	Set_DD_Palette(pal);
	CHECK(CNC_DDRAW_W32_TD_SetEntriesCalls() == 0, "cpp palette no surface");
	DirectDrawObject = CNC_DDRAW_W32_TD_GetDD();
	PaletteSurface = CNC_DDRAW_W32_TD_NewSurface();
	PalettePtr = new DirectDrawPaletteStub();
	Set_DD_Palette(pal);
	std::snprintf(buf, sizeof buf, "cpp pal set=%d entries=%d e0=%d,%d,%d e255=%d,%d,%d", CNC_DDRAW_W32_TD_SetPaletteCalls(), CNC_DDRAW_W32_TD_SetEntriesCalls(), PaletteEntries[0].peRed, PaletteEntries[0].peGreen, PaletteEntries[0].peBlue, PaletteEntries[255].peRed, PaletteEntries[255].peGreen, PaletteEntries[255].peBlue);
	CHECK(CNC_DDRAW_W32_TD_SetPaletteCalls() == 1 && CNC_DDRAW_W32_TD_SetEntriesCalls() == 1 && FirstPaletteSet == TRUE, buf);
	CHECK(PaletteEntries[0].peRed == 40 && PaletteEntries[0].peGreen == 80 && PaletteEntries[0].peBlue == 120, buf);
	CHECK(PaletteEntries[255].peRed == 252 && PaletteEntries[255].peGreen == 0 && PaletteEntries[255].peBlue == 252, buf);
	Set_DD_Palette(pal);
	CHECK(CNC_DDRAW_W32_TD_SetPaletteCalls() == 1 && CNC_DDRAW_W32_TD_SetEntriesCalls() == 2, "cpp palette second set");
	cnc_ddraw_w32_td_reset_state();
	cnc_ddraw_w32_td_set_direct_draw_object(cnc_ddraw_w32_td_dd());
	cnc_ddraw_w32_td_set_palette_surface(cnc_ddraw_w32_td_new_surface());
	cnc_ddraw_w32_td_set_palette_ptr(cnc_ddraw_w32_td_new_palette());
	cnc_ddraw_w32_td_set_dd_palette(pal);
	CHECK(cnc_ddraw_w32_td_set_palette_calls() == 1 && cnc_ddraw_w32_td_set_entries_calls() == 1 && cnc_ddraw_w32_td_first_palette_set() == 1, "rs palette first set");
	PALETTEENTRY e0 = cnc_ddraw_w32_td_palette_entry(0);
	PALETTEENTRY e255 = cnc_ddraw_w32_td_palette_entry(255);
	CHECK(e0.peRed == 40 && e0.peGreen == 80 && e0.peBlue == 120 && e255.peRed == 252 && e255.peGreen == 0 && e255.peBlue == 252, "rs palette entries");
	cnc_ddraw_w32_td_set_entries_last(last);
	CHECK(last[0].peRed == 40 && last[255].peBlue == 252, "rs palette last entries");
	cnc_ddraw_w32_td_set_dd_palette(pal);
	CHECK(cnc_ddraw_w32_td_set_palette_calls() == 1 && cnc_ddraw_w32_td_set_entries_calls() == 2, "rs palette second set");
	// Wait_Blit.
	cpp_reset();
	PaletteSurface = CNC_DDRAW_W32_TD_NewSurface();
	CNC_DDRAW_W32_TD_SetBltStatusBusy(2);
	Wait_Blit();
	CHECK(CNC_DDRAW_W32_TD_MessageBoxCalls() == 0, "cpp waitblit ran");
	cnc_ddraw_w32_td_reset_state();
	cnc_ddraw_w32_td_set_palette_surface(cnc_ddraw_w32_td_new_surface());
	cnc_ddraw_w32_td_set_blt_busy(2);
	cnc_ddraw_w32_td_wait_blit();
	CHECK(cnc_ddraw_w32_td_blt_status_calls() == 3, "rs waitblit busy x2 then ok");
	cpp_reset();
	PaletteSurface = CNC_DDRAW_W32_TD_NewSurface();
	CNC_DDRAW_W32_TD_SetBltStatusBusy(1);
	CNC_DDRAW_W32_TD_SetBltStatusLost(1);
	Wait_Blit();
	cnc_ddraw_w32_td_reset_state();
	cnc_ddraw_w32_td_set_palette_surface(cnc_ddraw_w32_td_new_surface());
	cnc_ddraw_w32_td_set_blt_busy(1);
	cnc_ddraw_w32_td_set_blt_lost(1);
	cnc_ddraw_w32_td_wait_blit();
	CHECK(cnc_ddraw_w32_td_blt_status_calls() == 2, "rs waitblit lost stops");
	// Overlapped blit capability.
	cpp_reset();
	CNC_DDRAW_W32_TD_SetBlitSmear(0);
	Check_Overlapped_Blit_Capability();
	CHECK(OverlappedVideoBlits == TRUE, "cpp overlapped clean");
	CNC_DDRAW_W32_TD_SetBlitSmear(1);
	Check_Overlapped_Blit_Capability();
	CHECK(OverlappedVideoBlits == FALSE, "cpp overlapped smear");
	cnc_ddraw_w32_td_reset_state();
	cnc_ddraw_w32_td_set_blit_smear(0);
	cnc_ddraw_w32_td_check_overlapped();
	CHECK(cnc_ddraw_w32_td_overlapped() == 1, "rs overlapped clean");
	cnc_ddraw_w32_td_set_blit_smear(1);
	cnc_ddraw_w32_td_check_overlapped();
	CHECK(cnc_ddraw_w32_td_overlapped() == 0, "rs overlapped smear");
	// Surface monitor list.
	cpp_reset();
	DirectDrawSurfaceStub *sa = CNC_DDRAW_W32_TD_NewSurface();
	DirectDrawSurfaceStub *sb = CNC_DDRAW_W32_TD_NewSurface();
	CHECK(AllSurfaces.Got_Surface_Already(NULL) == TRUE, "cpp monitor got NULL quirk");
	AllSurfaces.Add_DD_Surface(NULL);
	AllSurfaces.Add_DD_Surface(sa);
	AllSurfaces.Add_DD_Surface(sa);
	AllSurfaces.Add_DD_Surface(sb);
	CHECK(AllSurfaces.Surface[0] == sa && AllSurfaces.Surface[1] == sb && AllSurfaces.Surface[2] == NULL, "cpp monitor add/dup");
	AllSurfaces.Remove_DD_Surface(sa);
	CHECK(AllSurfaces.Surface[0] == NULL && AllSurfaces.Surface[1] == sb, "cpp monitor remove");
	AllSurfaces.Release();
	CHECK(AllSurfaces.Surface[1] == NULL && CNC_DDRAW_W32_TD_ReleaseCalls() == 1, "cpp monitor release");
	cnc_ddraw_w32_td_reset_state();
	void *ra = cnc_ddraw_w32_td_new_surface();
	void *rb = cnc_ddraw_w32_td_new_surface();
	CHECK(cnc_ddraw_w32_td_monitor_got(NULL) == 1, "rs monitor got NULL quirk");
	cnc_ddraw_w32_td_monitor_add(NULL);
	cnc_ddraw_w32_td_monitor_add(ra);
	cnc_ddraw_w32_td_monitor_add(ra);
	cnc_ddraw_w32_td_monitor_add(rb);
	CHECK(cnc_ddraw_w32_td_monitor_count() == 2 && cnc_ddraw_w32_td_monitor_slot(0) == ra && cnc_ddraw_w32_td_monitor_slot(1) == rb, "rs monitor add/dup");
	cnc_ddraw_w32_td_monitor_remove(ra);
	CHECK(cnc_ddraw_w32_td_monitor_slot(0) == NULL && cnc_ddraw_w32_td_monitor_slot(1) == rb, "rs monitor remove");
	cnc_ddraw_w32_td_monitor_release();
	CHECK(cnc_ddraw_w32_td_monitor_count() == 0 && cnc_ddraw_w32_td_release_calls() == 1, "rs monitor release");
	// Restore_Surfaces focus paths.
	cpp_reset();
	Misc_Focus_Loss_Function = on_loss;
	Misc_Focus_Restore_Function = on_restore;
	AllSurfaces.Add_DD_Surface(CNC_DDRAW_W32_TD_NewSurface());
	AllSurfaces.Restore_Surfaces();
	CHECK(AllSurfaces.SurfacesRestored == FALSE && restore_calls == 0, "cpp restore unfocused no-op");
	AllSurfaces.Set_Surface_Focus(TRUE);
	CNC_DDRAW_W32_TD_SetRestoreResult(DDERR_GENERIC);
	AllSurfaces.Restore_Surfaces();
	CHECK(loss_calls == 1 && AllSurfaces.SurfacesRestored == FALSE, "cpp restore fail calls loss fn");
	CNC_DDRAW_W32_TD_SetRestoreResult(DD_OK);
	AllSurfaces.Restore_Surfaces();
	CHECK(restore_calls == 1 && AllSurfaces.SurfacesRestored == TRUE, "cpp restore ok");
	cnc_ddraw_w32_td_reset_state();
	loss_calls = 0;
	restore_calls = 0;
	cnc_ddraw_w32_td_set_focus_loss_fn(on_loss);
	cnc_ddraw_w32_td_set_focus_restore_fn(on_restore);
	cnc_ddraw_w32_td_monitor_add(cnc_ddraw_w32_td_new_surface());
	cnc_ddraw_w32_td_monitor_restore();
	CHECK(cnc_ddraw_w32_td_monitor_restored() == 0 && restore_calls == 0, "rs restore unfocused no-op");
	cnc_ddraw_w32_td_monitor_set_focus(1);
	cnc_ddraw_w32_td_set_restore_result(DDERR_GENERIC);
	cnc_ddraw_w32_td_monitor_restore();
	CHECK(loss_calls == 1 && cnc_ddraw_w32_td_monitor_restored() == 0, "rs restore fail calls loss fn");
	cnc_ddraw_w32_td_set_restore_result(DD_OK);
	cnc_ddraw_w32_td_monitor_restore();
	CHECK(restore_calls == 1 && cnc_ddraw_w32_td_monitor_restored() == 1, "rs restore ok");
	std::printf("ddraw_w32_td_diff: %d checks, %d failures\n", checks, failures);
	return(failures ? 1 : 0);
}
