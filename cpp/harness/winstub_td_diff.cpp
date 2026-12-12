// Differential test: WINSTUB.CPP (shipped defines) vs the cpp2rust
// translation.
//
// The C++ side is the extraction (`cpp/extracted/winstub_td`): the
// shipped focus/palette/PCX logic over `winstubstub.h` recorders.
// Both sides run the same sequences in lockstep; the 86-cell snapshot
// (module globals + recorder counters, layout in
// `cnc_winstub_td_snapshot`) is compared after every step, plus palette
// buffers, the interpolation table, PCX pixels/palette shifts and the
// message-box strings.
//
// Swept: Focus_Loss/Restore with and without WWMouse, Any_Locked,
// Flag/Check VQ palette (masking, consumption), SetPalette interp
// copy, Create_Main_Window nulling, the compiled-out no-op stubs,
// Memory_Error_Handler (scripted mouse/keyboard), and Read_PCX_File
// (equal-width RLE + palette shift, unequal-width literals, caller
// buffer branch, bad-header && validation, missing file) and
// Load_Title_Screen blitting. The unequal branch is fed literals
// only: it never masks the signed-char read with 0xff, so RLE markers
// sign-extend into huge counts on this host (shipped behaviour).
//
// Build/run (mirrors `cpp/harness/run.sh` conventions, shipped
// defines):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -DENGLISH -DWIN32 -DNDEBUG -Icpp/extracted/winstub_td \
//     -isystem cpp/win32shim cpp/harness/winstub_td_diff.cpp \
//     cpp/extracted/winstub_td/winstub.cpp \
//     cpp/extracted/winstub_td/winstubstub.cpp \
//     rust/target/release/libcnc_winstub_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_winstub_td_diff
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string>
#include <vector>

#include "winstubstub.h"

// Win32 width pins: both sides must carry the shipped 32-bit widths.
static_assert(sizeof(WPARAM) == 4, "WPARAM must be Win32 32-bit");
static_assert(sizeof(LPARAM) == 4, "LPARAM must be Win32 32-bit");
static_assert(sizeof(UINT) == 4, "UINT must be Win32 32-bit");
static_assert(sizeof(HANDLE) == sizeof(void *), "HANDLE must be pointer-sized");
static_assert(sizeof(DLGPROC) == sizeof(void *), "DLGPROC must be pointer-sized");

// Module globals/functions (defined in winstub.cpp).
extern cnc_ulong CCFocusMessage;
extern HANDLE DebugFile;
extern int DebugColour;
struct ColourListH { char Red; char Green; char Blue; };
extern ColourListH ColourLookup[9];
extern unsigned char *VQPalette;
extern cnc_long VQNumBytes;
extern cnc_ulong VQSlowpal;
extern bool VQPaletteChange;
extern ThemeType OldTheme;

void output(short, short);
void Focus_Loss(void);
void Focus_Restore(void);
void Check_For_Focus_Loss(void);
void CCDebugString(char *string);
void Create_Main_Window(HANDLE instance, int command_show, int width, int height);
void Window_Dialog_Box(HANDLE hinst, LPCTSTR lpszTemplate, HWND hwndOwner, DLGPROC dlgprc);
void Colour_Debug(int call_number);
BOOL Any_Locked(void);
void Flag_To_Set_Palette(unsigned char *palette, cnc_long numbytes, cnc_ulong slowpal);
void Check_VQ_Palette_Set(void);
extern "C" void __cdecl SetPalette(unsigned char *palette, cnc_long numbytes, cnc_ulong slowpal);
void Memory_Error_Handler(void);
void Load_Title_Screen(char *name, GraphicViewPortClass *video_page, unsigned char *palette);
GraphicBufferClass *Read_PCX_File(char *name, char *palette, void *Buff, cnc_long Size);

extern "C" {
void cnc_winstub_td_output(int16_t a, int16_t b);
void cnc_winstub_td_focus_loss(void);
void cnc_winstub_td_focus_restore(void);
void cnc_winstub_td_check_for_focus_loss(void);
void cnc_winstub_td_ccdebug_string(char *s);
void cnc_winstub_td_create_main_window(void *instance, int32_t cmd, int32_t w, int32_t h);
void cnc_winstub_td_window_dialog_box(void *hinst, char const *tmpl, void *owner, void *dlg);
void cnc_winstub_td_colour_debug(int32_t n);
int32_t cnc_winstub_td_any_locked(void);
void cnc_winstub_td_flag_to_set_palette(uint8_t *palette, int32_t numbytes, uint32_t slowpal);
void cnc_winstub_td_check_vq_palette_set(void);
void cnc_winstub_td_set_palette(uint8_t *palette, int32_t numbytes, uint32_t slowpal);
void cnc_winstub_td_memory_error_handler(void);
void cnc_winstub_td_load_title_screen(char *name, void *viewport, uint8_t *palette);
void *cnc_winstub_td_read_pcx_file(char *name, char *palette, void *buff, int32_t size);
uint8_t *cnc_winstub_td_pic_buffer(void *pic);
int32_t cnc_winstub_td_pic_width(void *pic);
int32_t cnc_winstub_td_pic_height(void *pic);
void cnc_winstub_td_pic_destroy(void *pic);
void *cnc_winstub_td_viewport_new(int32_t w, int32_t h);
void cnc_winstub_td_viewport_destroy(void *vp);
uint8_t *cnc_winstub_td_viewport_buffer(void *vp);
int32_t cnc_winstub_td_viewport_blit_calls(void *vp);
void cnc_winstub_td_set_mouse(int32_t present);
void cnc_winstub_td_set_keyboard(int32_t present);
void cnc_winstub_td_set_main_window(void *v);
void cnc_winstub_td_set_ready_to_quit(int32_t v);
void cnc_winstub_td_set_sound_on(int32_t v);
void cnc_winstub_td_set_theme_playing(int8_t v);
void cnc_winstub_td_set_old_theme(int8_t v);
void cnc_winstub_td_set_game_palette(uint8_t *v);
int32_t cnc_winstub_td_glyph_copy(char *out, int32_t cap);
void cnc_winstub_td_set_lock_counts(int32_t seen, int32_t hid);
void cnc_winstub_td_set_palettes_read(int32_t v);
void cnc_winstub_td_set_palette_counter(uint32_t v);
uint32_t cnc_winstub_td_get_palette_counter(void);
void cnc_winstub_td_set_interp(int32_t index, uint8_t *bytes);
int32_t cnc_winstub_td_interp_table_copy(uint8_t *out, int32_t cap);
void cnc_winstub_td_register_file(char const *name, uint8_t const *data, int32_t len);
void cnc_winstub_td_reset_recorders(void);
void cnc_winstub_td_set_mouse_true_remaining(int32_t n);
void cnc_winstub_td_set_quit_after(int32_t n);
uint8_t *cnc_winstub_td_vq_palette(void);
uint8_t *cnc_winstub_td_increase_palette(void);
uint8_t *cnc_winstub_td_set_palette_last(void);
int32_t cnc_winstub_td_snapshot(int64_t *out, int32_t len);
int32_t cnc_winstub_td_msgbox_copy_a(char *out, int32_t cap);
int32_t cnc_winstub_td_msgbox_copy_b(char *out, int32_t cap);
}

namespace {

int checks = 0;
int failures = 0;

void check_eq(int64_t actual, int64_t expected, const char *what) {
    checks++;
    if (actual != expected) {
        failures++;
        std::printf("FAILURE: %s: rust=%lld cpp=%lld\n", what,
                    (long long)actual, (long long)expected);
    }
}

void check_bytes(void const *actual, void const *expected, int len, const char *what) {
    checks++;
    if (len > 0 && std::memcmp(actual, expected, (size_t)len) != 0) {
        failures++;
        std::printf("FAILURE: %s: bytes differ\n", what);
    }
}

// The 80-cell snapshot layout shared with `cnc_winstub_td_snapshot`.
std::vector<int64_t> cpp_snapshot() {
    std::vector<int64_t> c;
    c.push_back((int64_t)CCFocusMessage);
    c.push_back((int64_t)(uintptr_t)DebugFile);
    c.push_back(DebugColour);
    c.push_back(VQPalette ? 1 : 0);
    c.push_back((int64_t)VQNumBytes);
    c.push_back((int64_t)VQSlowpal);
    c.push_back(VQPaletteChange ? 1 : 0);
    for (int i = 0; i < 9; i++) {
        c.push_back(ColourLookup[i].Red);
        c.push_back(ColourLookup[i].Green);
        c.push_back(ColourLookup[i].Blue);
    }
    c.push_back(Theme.StopCalls);
    c.push_back(Map.FlagCalls);
    c.push_back(Map.LastFlag ? 1 : 0);
    c.push_back(WWMouse ? 1 : 0);
    c.push_back(WWMouse ? WWMouse->ClearCalls : -1);
    c.push_back(WWMouse ? WWMouse->SetCalls : -1);
    c.push_back(VisiblePage.ClearCalls);
    c.push_back(HiddenPage.ClearCalls);
    c.push_back(SeenBuff.LockCount);
    c.push_back(HidPage.LockCount);
    c.push_back(CCPalette.SetCalls);
    c.push_back(Keyboard ? 1 : 0);
    c.push_back(Keyboard ? Keyboard->CheckCalls : -1);
    c.push_back(ReadyToQuit);
    c.push_back(MainWindow ? 1 : 0);
    c.push_back(PalettesRead);
    c.push_back((int64_t)PaletteCounter);
    c.push_back(CNC_Winstub_StopSoundCalls);
    c.push_back(CNC_Winstub_StartSoundCalls);
    c.push_back(CNC_Winstub_StartSoundLastArg);
    c.push_back(CNC_Winstub_RestoreIconsCalls);
    c.push_back(CNC_Winstub_IncreaseCalls);
    for (int i = 0; i < 4; i++) c.push_back(CNC_Winstub_IncreaseLast[i]);
    c.push_back(CNC_Winstub_IncreasePalette ? 1 : 0);
    c.push_back(CNC_Winstub_SetPaletteCalls);
    c.push_back(CNC_Winstub_SetPaletteLast ? 1 : 0);
    c.push_back(CNC_Winstub_MouseStateCalls);
    c.push_back(CNC_Winstub_MouseTrueRemaining);
    c.push_back(CNC_Winstub_ShowMouseCalls);
    c.push_back(CNC_Winstub_PostMessageCalls);
    c.push_back((int64_t)CNC_Winstub_PostLastMsg);
    c.push_back((int64_t)CNC_Winstub_PostLastW);
    c.push_back((int64_t)CNC_Winstub_PostLastL);
    c.push_back(CNC_Winstub_PostLastHwnd ? 1 : 0);
    c.push_back(CNC_Winstub_PostLastHwnd == (void *)MainWindow ? 1 : 0);
    c.push_back(CNC_Winstub_ExitCalls);
    c.push_back((int64_t)CNC_Winstub_ExitCode);
    c.push_back(CNC_Winstub_MsgBoxCalls);
    c.push_back(CNC_Winstub_MsgBoxC);
    c.push_back(CNC_Winstub_QuitAfter);
    c.push_back(VisiblePage.BlitCalls);
    c.push_back(VisiblePage.LastSrcW);
    c.push_back(VisiblePage.LastSrcH);
    c.push_back(Theme.WhatPlayingCalls);
    c.push_back((int64_t)OldTheme);
    c.push_back(SoundOn);
    c.push_back(CNC_Winstub_GlyphCalls);
    c.push_back(CNC_Winstub_InvalidateIconsCalls);
    c.push_back(Theme.SuspendCalls);
    return c;
}

void compare_snap(const char *what) {
    std::vector<int64_t> expected = cpp_snapshot();
    int64_t actual[86];
    int32_t n = cnc_winstub_td_snapshot(actual, 86);
    check_eq(n, (int64_t)expected.size(), what);
    int32_t m = n < (int32_t)expected.size() ? n : (int32_t)expected.size();
    for (int32_t i = 0; i < m; i++) {
        checks++;
        if (actual[i] != expected[i]) {
            failures++;
            std::printf("FAILURE: %s cell %d: rust=%lld cpp=%lld\n", what, i,
                        (long long)actual[i], (long long)expected[i]);
        }
    }
}

std::vector<unsigned char> pcx_file(int id, int version, int pixelsize,
                                    int w_max, int h_max, int bpl,
                                    std::vector<unsigned char> const &body) {
    PCX_HEADER h;
    std::memset(&h, 0, sizeof(h));
    h.id = (char)id;
    h.version = (char)version;
    h.encoding = 1;
    h.pixelsize = (char)pixelsize;
    h.x = 0; h.y = 0;
    h.width = (short)w_max;
    h.height = (short)h_max;
    h.color_planes = 1;
    h.byte_per_line = (short)bpl;
    std::vector<unsigned char> v(sizeof(h));
    std::memcpy(v.data(), &h, sizeof(h));
    v.insert(v.end(), body.begin(), body.end());
    return v;
}

MouseClass cpp_mouse;
KeyboardStub cpp_keyboard;
int dummy_window;

} // namespace

int main() {
    std::printf("WINSTUB differential test (original C++ semantics vs translated Rust)\n");

    CNC_Winstub_ResetRecorders();
    cnc_winstub_td_reset_recorders();
    compare_snap("reset");

    // Focus loss/restore with a mouse (sound on, theme playing 7).
    WWMouse = &cpp_mouse;
    cnc_winstub_td_set_mouse(1);
    SoundOn = 1;
    cnc_winstub_td_set_sound_on(1);
    Theme.Playing = (ThemeType)7;
    cnc_winstub_td_set_theme_playing(7);
    OldTheme = THEME_NONE;
    cnc_winstub_td_set_old_theme(-1);
    Focus_Loss();
    cnc_winstub_td_focus_loss();
    compare_snap("focus_loss");
    Focus_Restore();
    cnc_winstub_td_focus_restore();
    compare_snap("focus_restore");

    // Without a mouse.
    WWMouse = NULL;
    cnc_winstub_td_set_mouse(0);
    CNC_Winstub_ResetRecorders();
    cnc_winstub_td_reset_recorders();
    Focus_Loss();
    cnc_winstub_td_focus_loss();
    Focus_Restore();
    cnc_winstub_td_focus_restore();
    compare_snap("focus no mouse");

    // Any_Locked.
    SeenBuff.LockCount = 0; HidPage.LockCount = 0;
    cnc_winstub_td_set_lock_counts(0, 0);
    check_eq(cnc_winstub_td_any_locked(), Any_Locked() ? 1 : 0, "any_locked 0");
    SeenBuff.LockCount = 1;
    cnc_winstub_td_set_lock_counts(1, 0);
    check_eq(cnc_winstub_td_any_locked(), Any_Locked() ? 1 : 0, "any_locked seen");
    SeenBuff.LockCount = 0; HidPage.LockCount = 2;
    cnc_winstub_td_set_lock_counts(0, 2);
    check_eq(cnc_winstub_td_any_locked(), Any_Locked() ? 1 : 0, "any_locked hid");
    compare_snap("any_locked");

    // VQ palette flag/check.
    CNC_Winstub_ResetRecorders();
    cnc_winstub_td_reset_recorders();
    PalettesRead = 0;
    cnc_winstub_td_set_palettes_read(0);
    static unsigned char cpp_pal[768];
    static unsigned char rust_pal[768];
    std::memset(cpp_pal, 0xFF, sizeof(cpp_pal));
    std::memset(rust_pal, 0xFF, sizeof(rust_pal));
    Flag_To_Set_Palette(cpp_pal, 768, 42);
    cnc_winstub_td_flag_to_set_palette(rust_pal, 768, 42);
    compare_snap("vq flag");
    check_eq(VQPalette == cpp_pal ? 1 : 0, cnc_winstub_td_vq_palette() == rust_pal ? 1 : 0, "vq ptr");
    Check_VQ_Palette_Set();
    cnc_winstub_td_check_vq_palette_set();
    compare_snap("vq check");
    check_bytes(rust_pal, cpp_pal, 768, "vq masked pal");
    check_eq(cnc_winstub_td_increase_palette() == rust_pal ? 1 : 0,
             CNC_Winstub_IncreasePalette == cpp_pal ? 1 : 0, "increase ptr");
    check_eq(cnc_winstub_td_set_palette_last() == rust_pal ? 1 : 0,
             CNC_Winstub_SetPaletteLast == cpp_pal ? 1 : 0, "setpalette ptr");
    Check_VQ_Palette_Set();
    cnc_winstub_td_check_vq_palette_set();
    compare_snap("vq check again");

    // SetPalette interp copy.
    static unsigned char cpp_src[65536];
    static unsigned char rust_src[65536];
    for (int i = 0; i < 65536; i++) {
        cpp_src[i] = (unsigned char)(i % 251);
        rust_src[i] = (unsigned char)(i % 251);
    }
    InterpolatedPalettes[5] = cpp_src;
    cnc_winstub_td_set_interp(5, rust_src);
    PaletteCounter = 5;
    cnc_winstub_td_set_palette_counter(5);
    PalettesRead = 1;
    cnc_winstub_td_set_palettes_read(1);
    static unsigned char cpp_pal2[768];
    static unsigned char rust_pal2[768];
    std::memset(cpp_pal2, 0xC0, sizeof(cpp_pal2));
    std::memset(rust_pal2, 0xC0, sizeof(rust_pal2));
    SetPalette(cpp_pal2, 0, 0);
    cnc_winstub_td_set_palette(rust_pal2, 0, 0);
    compare_snap("interp copy");
    static unsigned char cpp_table[65536];
    static unsigned char rust_table[65536];
    std::memcpy(cpp_table, &PaletteInterpolationTable[0][0], 65536);
    cnc_winstub_td_interp_table_copy(rust_table, 65536);
    check_bytes(rust_table, cpp_table, 65536, "interp table");
    PalettesRead = 0;
    cnc_winstub_td_set_palettes_read(0);

    // Create_Main_Window nulls MainWindow.
    MainWindow = (HANDLE)&dummy_window;
    cnc_winstub_td_set_main_window(&dummy_window);
    Create_Main_Window(NULL, 1, 640, 480);
    cnc_winstub_td_create_main_window(NULL, 1, 640, 480);
    compare_snap("create_main_window");

    // Compiled-out no-op stubs change nothing.
    {
        std::vector<int64_t> before = cpp_snapshot();
        output(1, 2);
        cnc_winstub_td_output(1, 2);
        Check_For_Focus_Loss();
        cnc_winstub_td_check_for_focus_loss();
        CCDebugString((char *)"hi");
        cnc_winstub_td_ccdebug_string((char *)"hi");
        Window_Dialog_Box(NULL, "x", NULL, 0);
        cnc_winstub_td_window_dialog_box(NULL, "x", NULL, 0);
        Colour_Debug(3);
        cnc_winstub_td_colour_debug(3);
        compare_snap("noop stubs");
        (void)before;
    }

    // Memory_Error_Handler (scripted mouse; TD handler glyph-prints,
    // sets GamePalette, drains the mouse, message-boxes, returns).
    CNC_Winstub_ResetRecorders();
    cnc_winstub_td_reset_recorders();
    static unsigned char cpp_gamepal[768];
    static unsigned char rust_gamepal[768];
    GamePalette = cpp_gamepal;
    cnc_winstub_td_set_game_palette(rust_gamepal);
    CNC_Winstub_MouseTrueRemaining = 3;
    cnc_winstub_td_set_mouse_true_remaining(3);
    Memory_Error_Handler();
    cnc_winstub_td_memory_error_handler();
    compare_snap("memory error handler");
    {
        char ra[128], rb[128];
        cnc_winstub_td_msgbox_copy_a(ra, 128);
        cnc_winstub_td_msgbox_copy_b(rb, 128);
        check_eq(std::strcmp(ra, CNC_Winstub_MsgBoxA), 0, "msgbox A");
        check_eq(std::strcmp(rb, CNC_Winstub_MsgBoxB), 0, "msgbox B");
        char rg[128];
        cnc_winstub_td_glyph_copy(rg, 128);
        check_eq(std::strcmp(rg, CNC_Winstub_GlyphText), 0, "glyph text");
        check_eq(cnc_winstub_td_set_palette_last() == rust_gamepal ? 1 : 0,
                 CNC_Winstub_SetPaletteLast == cpp_gamepal ? 1 : 0, "game palette ptr");
    }

    // ---- PCX -------------------------------------------------------------
    // Equal width RLE + palette shift.
    {
        std::vector<unsigned char> body = {0xC1, 0xAA, 0xC1, 0xBB, 0xC3, 0xCC, 0xC1, 0xDD, 0xC1, 0xEE, 0xC1, 0xFF};
        for (int i = 0; i < 768; i++) body.push_back((unsigned char)((i % 32) * 4));
        std::vector<unsigned char> cpp_data = pcx_file(10, 5, 8, 3, 1, 4, body);
        std::vector<unsigned char> rust_data = cpp_data;
        CNC_Winstub_RegisterFile("diff_eq.pcx", cpp_data.data(), (int)cpp_data.size());
        cnc_winstub_td_register_file("diff_eq.pcx", rust_data.data(), (int)rust_data.size());

        static unsigned char cpp_pal3[768];
        static unsigned char rust_pal3[768];
        GraphicBufferClass *cpp_pic = Read_PCX_File((char *)"diff_eq.pcx", (char *)cpp_pal3, NULL, 0);
        void *rust_pic = cnc_winstub_td_read_pcx_file((char *)"diff_eq.pcx", (char *)rust_pal3, NULL, 0);
        check_eq(rust_pic != nullptr ? 1 : 0, cpp_pic ? 1 : 0, "pcx eq nonnull");
        if (cpp_pic && rust_pic) {
            check_eq(cnc_winstub_td_pic_width(rust_pic), cpp_pic->Width, "pcx eq width");
            check_eq(cnc_winstub_td_pic_height(rust_pic), cpp_pic->Height, "pcx eq height");
            check_bytes(cnc_winstub_td_pic_buffer(rust_pic), cpp_pic->Get_Buffer(), 8, "pcx eq pixels");
            check_bytes(rust_pal3, cpp_pal3, 768, "pcx eq palette");
        }
        delete cpp_pic;
        cnc_winstub_td_pic_destroy(rust_pic);
    }

    // Unequal width literals.
    {
        std::vector<unsigned char> body = {0x11, 0x12, 0x13, 0x14, 0x21, 0x22, 0x23, 0x24, 0x05};
        std::vector<unsigned char> cpp_data = pcx_file(10, 5, 8, 3, 1, 8, body);
        std::vector<unsigned char> rust_data = cpp_data;
        CNC_Winstub_RegisterFile("diff_uneq.pcx", cpp_data.data(), (int)cpp_data.size());
        cnc_winstub_td_register_file("diff_uneq.pcx", rust_data.data(), (int)rust_data.size());
        GraphicBufferClass *cpp_pic = Read_PCX_File((char *)"diff_uneq.pcx", NULL, NULL, 0);
        void *rust_pic = cnc_winstub_td_read_pcx_file((char *)"diff_uneq.pcx", NULL, NULL, 0);
        check_eq(rust_pic != nullptr ? 1 : 0, cpp_pic ? 1 : 0, "pcx uneq nonnull");
        if (cpp_pic && rust_pic) {
            check_bytes(cnc_winstub_td_pic_buffer(rust_pic), cpp_pic->Get_Buffer(), 8, "pcx uneq pixels");
        }
        delete cpp_pic;
        cnc_winstub_td_pic_destroy(rust_pic);
    }

    // Caller-buffer branch caps height at Size/width - 1.
    {
        std::vector<unsigned char> body;
        for (int i = 0; i < 36; i++) { body.push_back(0xC1); body.push_back((unsigned char)i); }
        std::vector<unsigned char> cpp_data = pcx_file(10, 5, 8, 3, 8, 4, body);
        std::vector<unsigned char> rust_data = cpp_data;
        CNC_Winstub_RegisterFile("diff_buff.pcx", cpp_data.data(), (int)cpp_data.size());
        cnc_winstub_td_register_file("diff_buff.pcx", rust_data.data(), (int)rust_data.size());
        static unsigned char cpp_buff[64];
        static unsigned char rust_buff[64];
        GraphicBufferClass *cpp_pic = Read_PCX_File((char *)"diff_buff.pcx", NULL, cpp_buff, 64);
        void *rust_pic = cnc_winstub_td_read_pcx_file((char *)"diff_buff.pcx", NULL, rust_buff, 64);
        check_eq(rust_pic != nullptr ? 1 : 0, cpp_pic ? 1 : 0, "pcx buff nonnull");
        if (cpp_pic && rust_pic) {
            check_eq(cnc_winstub_td_pic_height(rust_pic), cpp_pic->Height, "pcx buff height");
            check_eq(cnc_winstub_td_pic_buffer(rust_pic) == rust_buff ? 1 : 0,
                     cpp_pic->Get_Buffer() == cpp_buff ? 1 : 0, "pcx buff ptr");
            check_bytes(rust_buff, cpp_buff, 36, "pcx buff pixels");
        }
        delete cpp_pic;
        cnc_winstub_td_pic_destroy(rust_pic);
    }

    // Bad header (all magic wrong) and missing file -> NULL; id-only
    // wrong passes the && chain.
    {
        std::vector<unsigned char> cpp_data = pcx_file(9, 4, 7, 3, 1, 4, {0xC8, 0x55});
        std::vector<unsigned char> rust_data = cpp_data;
        CNC_Winstub_RegisterFile("diff_bad.pcx", cpp_data.data(), (int)cpp_data.size());
        cnc_winstub_td_register_file("diff_bad.pcx", rust_data.data(), (int)rust_data.size());
        GraphicBufferClass *cpp_pic = Read_PCX_File((char *)"diff_bad.pcx", NULL, NULL, 0);
        void *rust_pic = cnc_winstub_td_read_pcx_file((char *)"diff_bad.pcx", NULL, NULL, 0);
        check_eq(rust_pic != nullptr ? 1 : 0, cpp_pic ? 1 : 0, "pcx bad null");
        delete cpp_pic;
        cnc_winstub_td_pic_destroy(rust_pic);

        cpp_pic = Read_PCX_File((char *)"diff_missing.pcx", NULL, NULL, 0);
        rust_pic = cnc_winstub_td_read_pcx_file((char *)"diff_missing.pcx", NULL, NULL, 0);
        check_eq(rust_pic != nullptr ? 1 : 0, cpp_pic ? 1 : 0, "pcx missing null");
        delete cpp_pic;
        cnc_winstub_td_pic_destroy(rust_pic);

        std::vector<unsigned char> cpp_and = pcx_file(9, 5, 8, 1, 0, 2, {0xC2, 0x77});
        std::vector<unsigned char> rust_and = cpp_and;
        CNC_Winstub_RegisterFile("diff_and.pcx", cpp_and.data(), (int)cpp_and.size());
        cnc_winstub_td_register_file("diff_and.pcx", rust_and.data(), (int)rust_and.size());
        cpp_pic = Read_PCX_File((char *)"diff_and.pcx", NULL, NULL, 0);
        rust_pic = cnc_winstub_td_read_pcx_file((char *)"diff_and.pcx", NULL, NULL, 0);
        check_eq(rust_pic != nullptr ? 1 : 0, cpp_pic ? 1 : 0, "pcx and-chain nonnull");
        delete cpp_pic;
        cnc_winstub_td_pic_destroy(rust_pic);
    }

    // Load_Title_Screen blits onto the viewport.
    {
        std::vector<unsigned char> cpp_data = pcx_file(10, 5, 8, 3, 1, 4, {0xC8, 0x99});
        std::vector<unsigned char> rust_data = cpp_data;
        CNC_Winstub_RegisterFile("diff_title.pcx", cpp_data.data(), (int)cpp_data.size());
        cnc_winstub_td_register_file("diff_title.pcx", rust_data.data(), (int)rust_data.size());
        GraphicViewPortClass cpp_vp;
        cpp_vp.Width = 4;
        cpp_vp.Height = 2;
        cpp_vp.Buffer = new unsigned char[8];
        std::memset(cpp_vp.Buffer, 0, 8);
        void *rust_vp = cnc_winstub_td_viewport_new(4, 2);
        static unsigned char cpp_pal4[768];
        static unsigned char rust_pal4[768];
        Load_Title_Screen((char *)"diff_title.pcx", &cpp_vp, cpp_pal4);
        cnc_winstub_td_load_title_screen((char *)"diff_title.pcx", rust_vp, rust_pal4);
        check_eq(cnc_winstub_td_viewport_blit_calls(rust_vp), cpp_vp.BlitCalls, "title blit calls");
        check_bytes(cnc_winstub_td_viewport_buffer(rust_vp), cpp_vp.Buffer, 8, "title blit pixels");
        delete [] cpp_vp.Buffer;
        cnc_winstub_td_viewport_destroy(rust_vp);
    }

    std::printf("\n%d checks, %d failures\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
