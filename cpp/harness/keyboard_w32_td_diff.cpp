// Differential test: TIBERIANDAWN/WIN32LIB/KEYBOARD.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/keyboard_w32_td -isystem cpp/win32shim \
//   cpp/harness/keyboard_w32_td_diff.cpp cpp/extracted/keyboard_w32_td/keyboard.cpp \
//   cpp/extracted/keyboard_w32_td/keyboardstub.cpp \
//   rust/target/release/libcnc_keyboard_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_keyboard_w32_td_diff
#include <cstdio>
#include "keyboard_w32_td.h"
extern "C" {
WWKeyboardClass *cnc_keyboard_w32_td_new(void);
int cnc_keyboard_w32_td_check(WWKeyboardClass *);
int cnc_keyboard_w32_td_get(WWKeyboardClass *);
int cnc_keyboard_w32_td_put(WWKeyboardClass *, int);
int cnc_keyboard_w32_td_put_key_message(WWKeyboardClass *, unsigned int, int, int);
void cnc_keyboard_w32_td_clear(WWKeyboardClass *);
int cnc_keyboard_w32_td_to_ascii(WWKeyboardClass *, int);
int cnc_keyboard_w32_td_down(WWKeyboardClass *, int);
void cnc_keyboard_w32_td_split(WWKeyboardClass *, int *, int *, int *, int *, int *, int *);
int cnc_keyboard_w32_td_is_mouse_key(WWKeyboardClass *, int);
void cnc_keyboard_w32_td_message_handler(WWKeyboardClass *, void *, unsigned int, unsigned int, long);
int cnc_keyboard_w32_td_mouse_qx(WWKeyboardClass *);
int cnc_keyboard_w32_td_mouse_qy(WWKeyboardClass *);
unsigned char cnc_keyboard_w32_td_vk_remap(WWKeyboardClass *, unsigned long);
void cnc_keyboard_w32_td_message_loop(void);
int cnc_keyboard_w32_td_check_key(void);
void cnc_keyboard_w32_td_clear_key_buffer(void);
int cnc_keyboard_w32_td_check_key_num(void);
int cnc_keyboard_w32_td_get_key_num(void);
int cnc_keyboard_w32_td_kn_to_ka(int);
int cnc_keyboard_w32_td_kn_to_vk(int);
int cnc_keyboard_w32_td_key_down(int);
int cnc_keyboard_w32_td_get_key(void);
void cnc_keyboard_w32_td_reset(void);
void cnc_keyboard_w32_td_set_key_state(int, short);
short cnc_keyboard_w32_td_get_key_state(int);
void cnc_keyboard_w32_td_set_async_key_state(int, short);
int cnc_keyboard_w32_td_peek_count(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
int main() {
    char buf[512];
    const int SHIFT_BIT = 0x100, VK_BIT = 0x1000, RLS_BIT = 0x800;

    // C++ side.
    CNC_KEYBOARD_W32_TD_Reset();
    WWKeyboardClass kbd;
    std::snprintf(buf, sizeof buf, "cpp ctor VKRemap A=%d a=%d", (int)kbd.VKRemap[65], (int)kbd.VKRemap[97]);
    CHECK(kbd.VKRemap[65] == 65 && kbd.VKRemap[97] == 97 && kbd.VKRemap[0] == 0, buf);
    CHECK(kbd.Check() == 0, "cpp empty check");
    CHECK(kbd.Put(97) == TRUE && kbd.Check() == 97, "cpp put/check a");
    CHECK(Check_Key() == 97, "cpp Check_Key via _Kbd");
    CHECK(kbd.Get() == 97 && kbd.Check() == 0, "cpp get a");
    CNC_KEYBOARD_W32_TD_SetKeyState(VK_SHIFT, (short)0x8000);
    CHECK(kbd.Put_Key_Message(97) == TRUE && kbd.Check() == (97 | SHIFT_BIT | VK_BIT), "cpp shift put_key_message");
    CHECK(kbd.Get() == (97 | SHIFT_BIT | VK_BIT), "cpp shift get");
    CNC_KEYBOARD_W32_TD_SetKeyState(VK_SHIFT, 0);
    CHECK(kbd.Put_Key_Message(VK_LBUTTON) == TRUE && kbd.Put(10) == TRUE && kbd.Put(20) == TRUE, "cpp mouse puts");
    CHECK(kbd.Get() == (VK_LBUTTON | VK_BIT) && kbd.MouseQX == 10 && kbd.MouseQY == 20, "cpp mouse get coords");
    CNC_KEYBOARD_W32_TD_SetAsyncKeyState(0x41, (short)0x8000);
    CHECK(kbd.Down(0x41) == -32768 && Key_Down(0x41) == -32768, "cpp down");
    int skey = 97 | SHIFT_BIT | 0x200 | RLS_BIT | 0x2000, sh = 0, ct = 0, al = 0, rl = 0, db = 0;
    kbd.Split(skey, sh, ct, al, rl, db);
    CHECK(skey == 97 && sh == 1 && ct == 1 && al == 0 && rl == 1 && db == 1, "cpp split");
    CHECK(kbd.To_ASCII(65) == 0 && kbd.To_ASCII(0) == 0, "cpp to_ascii quirk");
    CHECK(KN_To_KA(VK_BIT | VK_NUMPAD0) == 48 && KN_To_KA(RLS_BIT | 97) == 0 && KN_To_KA(97 | SHIFT_BIT) == 65, "cpp KN_To_KA");
    CHECK(KN_To_VK(97) == 97 && KN_To_VK(RLS_BIT | 97) == 0, "cpp KN_To_VK");
    CHECK(kbd.Put(65) == TRUE && Check_Key_Num() == (97 | SHIFT_BIT) && Get_Key_Num() == (97 | SHIFT_BIT), "cpp key num");
    CNC_KEYBOARD_W32_TD_Reset();
    Message_Loop();
    CHECK(CNC_KEYBOARD_W32_TD_PeekCount() == 1, "cpp message loop peek once");
    kbd.Message_Handler(nullptr, 0x0100, 97, 0);
    CHECK(kbd.Check() == 0, "cpp handler noop");
    Clear_KeyBuffer();

    // Rust side, same sequence.
    cnc_keyboard_w32_td_reset();
    WWKeyboardClass *rk = cnc_keyboard_w32_td_new();
    std::snprintf(buf, sizeof buf, "rs ctor VKRemap A=%d a=%d", (int)cnc_keyboard_w32_td_vk_remap(rk, 65), (int)cnc_keyboard_w32_td_vk_remap(rk, 97));
    CHECK(cnc_keyboard_w32_td_vk_remap(rk, 65) == 65 && cnc_keyboard_w32_td_vk_remap(rk, 97) == 97 && cnc_keyboard_w32_td_vk_remap(rk, 0) == 0, buf);
    CHECK(cnc_keyboard_w32_td_check(rk) == 0, "rs empty check");
    CHECK(cnc_keyboard_w32_td_put(rk, 97) == 1 && cnc_keyboard_w32_td_check(rk) == 97, "rs put/check a");
    CHECK(cnc_keyboard_w32_td_check_key() == 97, "rs Check_Key via _Kbd");
    CHECK(cnc_keyboard_w32_td_get(rk) == 97 && cnc_keyboard_w32_td_check(rk) == 0, "rs get a");
    cnc_keyboard_w32_td_set_key_state(VK_SHIFT, (short)0x8000);
    CHECK(cnc_keyboard_w32_td_put_key_message(rk, 97, 0, 0) == 1 && cnc_keyboard_w32_td_check(rk) == (97 | SHIFT_BIT | VK_BIT), "rs shift put_key_message");
    CHECK(cnc_keyboard_w32_td_get(rk) == (97 | SHIFT_BIT | VK_BIT), "rs shift get");
    cnc_keyboard_w32_td_set_key_state(VK_SHIFT, 0);
    CHECK(cnc_keyboard_w32_td_put_key_message(rk, VK_LBUTTON, 0, 0) == 1 && cnc_keyboard_w32_td_put(rk, 10) == 1 && cnc_keyboard_w32_td_put(rk, 20) == 1, "rs mouse puts");
    CHECK(cnc_keyboard_w32_td_get(rk) == (VK_LBUTTON | VK_BIT) && cnc_keyboard_w32_td_mouse_qx(rk) == 10 && cnc_keyboard_w32_td_mouse_qy(rk) == 20, "rs mouse get coords");
    cnc_keyboard_w32_td_set_async_key_state(0x41, (short)0x8000);
    CHECK(cnc_keyboard_w32_td_down(rk, 0x41) == -32768 && cnc_keyboard_w32_td_key_down(0x41) == -32768, "rs down");
    skey = 97 | SHIFT_BIT | 0x200 | RLS_BIT | 0x2000; sh = ct = al = rl = db = 0;
    cnc_keyboard_w32_td_split(rk, &skey, &sh, &ct, &al, &rl, &db);
    CHECK(skey == 97 && sh == 1 && ct == 1 && al == 0 && rl == 1 && db == 1, "rs split");
    CHECK(cnc_keyboard_w32_td_to_ascii(rk, 65) == 0 && cnc_keyboard_w32_td_to_ascii(rk, 0) == 0, "rs to_ascii quirk");
    CHECK(cnc_keyboard_w32_td_kn_to_ka(VK_BIT | VK_NUMPAD0) == 48 && cnc_keyboard_w32_td_kn_to_ka(RLS_BIT | 97) == 0 && cnc_keyboard_w32_td_kn_to_ka(97 | SHIFT_BIT) == 65, "rs KN_To_KA");
    CHECK(cnc_keyboard_w32_td_kn_to_vk(97) == 97 && cnc_keyboard_w32_td_kn_to_vk(RLS_BIT | 97) == 0, "rs KN_To_VK");
    CHECK(cnc_keyboard_w32_td_put(rk, 65) == 1 && cnc_keyboard_w32_td_check_key_num() == (97 | SHIFT_BIT) && cnc_keyboard_w32_td_get_key_num() == (97 | SHIFT_BIT), "rs key num");
    cnc_keyboard_w32_td_reset();
    cnc_keyboard_w32_td_message_loop();
    CHECK(cnc_keyboard_w32_td_peek_count() == 1, "rs message loop peek once");
    cnc_keyboard_w32_td_message_handler(rk, nullptr, 0x0100, 97, 0);
    CHECK(cnc_keyboard_w32_td_check(rk) == 0, "rs handler noop");
    cnc_keyboard_w32_td_clear_key_buffer();
    std::printf("keyboard_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
