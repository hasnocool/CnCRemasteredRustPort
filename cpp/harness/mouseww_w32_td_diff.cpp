// Differential test: TIBERIANDAWN/WIN32LIB/MOUSEWW.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/mouseww_w32_td -isystem cpp/win32shim \
//   cpp/harness/mouseww_w32_td_diff.cpp cpp/extracted/mouseww_w32_td/mouseww.cpp \
//   cpp/extracted/mouseww_w32_td/mousewwstub.cpp \
//   rust/target/release/libcnc_mouseww_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_mouseww_w32_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include "mouseww_w32_td.h"
extern "C" {
void *cnc_mouseww_w32_td_new(void *, int, int);
void cnc_mouseww_w32_td_destroy(void *);
void *cnc_mouseww_w32_td_new_viewport(void *, int, int);
void *cnc_mouseww_w32_td_new_graphic_buffer(void);
void *cnc_mouseww_w32_td_mouse_ptr(void);
void cnc_mouseww_w32_td_hide_mouse(void);
void cnc_mouseww_w32_td_show_mouse(void);
void cnc_mouseww_w32_td_conditional_hide_mouse(int, int, int, int);
void cnc_mouseww_w32_td_conditional_show_mouse(void);
int cnc_mouseww_w32_td_get_mouse_state(void);
void *cnc_mouseww_w32_td_set_mouse_cursor(int, int, void *);
int cnc_mouseww_w32_td_get_mouse_x(void);
int cnc_mouseww_w32_td_get_mouse_y(void);
void cnc_mouseww_w32_td_process_callback(unsigned int, unsigned int, uint32_t, uint32_t, uint32_t);
void cnc_mouseww_w32_td_block_mouse(void *);
void cnc_mouseww_w32_td_unblock_mouse(void *);
void cnc_mouseww_w32_td_reset(void);
void cnc_mouseww_w32_td_set_cursor_pos(int32_t, int32_t);
int32_t cnc_mouseww_w32_td_cursor_pos_calls(void);
void cnc_mouseww_w32_td_set_force_x(int);
void cnc_mouseww_w32_td_set_force_y(int);
int cnc_mouseww_w32_td_begin_calls(void);
int cnc_mouseww_w32_td_end_calls(void);
int cnc_mouseww_w32_td_kill_calls(void);
}
void Process_Mouse(unsigned int, unsigned int, uint32_t, uint32_t, uint32_t);
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
int main() {
    CHECK(sizeof(POINT) == 8 && sizeof(RECT) == 16, "win32-point-rect-size");
    char buf[640];
    // No-mouse free-function defaults (fresh process, before any ctor).
    CHECK(Get_Mouse_State() == 0 && cnc_mouseww_w32_td_get_mouse_state() == 0, "no-mouse state 0 both");
    CHECK(Get_Mouse_X() == 0 && cnc_mouseww_w32_td_get_mouse_x() == 0, "no-mouse X 0 both");
    CHECK(Set_Mouse_Cursor(1, 2, nullptr) == nullptr && cnc_mouseww_w32_td_set_mouse_cursor(1, 2, nullptr) == nullptr, "no-mouse set cursor null both");
    Hide_Mouse();
    Show_Mouse();
    Conditional_Hide_Mouse(0, 0, 1, 1);
    Conditional_Show_Mouse();
    cnc_mouseww_w32_td_hide_mouse();
    cnc_mouseww_w32_td_show_mouse();
    cnc_mouseww_w32_td_conditional_hide_mouse(0, 0, 1, 1);
    cnc_mouseww_w32_td_conditional_show_mouse();
    Process_Mouse(0, 0, 0, 0, 0);
    cnc_mouseww_w32_td_process_callback(0, 0, 0, 0, 0);
    CHECK(true, "no-mouse free calls survived both");

    // C++ ctor + hide/show state machine.
    CNC_MOUSEWW_W32_TD_Reset();
    GraphicBufferClass cpp_gb;
    GraphicViewPortClass cpp_vp(&cpp_gb, 200, 200);
    WWMouseClass cpp_m(&cpp_vp, 8, 8);
    cpp_m.TimerHandle = 0; // shipped ctor leaves it uninitialized; pin for dtor
    std::snprintf(buf, sizeof buf, "cpp ctor state=%d maxw=%d buffx=%d begin=%d init=%ld", cpp_m.State, cpp_m.MaxWidth, cpp_m.MouseBuffX, CNC_MOUSEWW_W32_TD_BeginCalls(), cpp_m.MouseCriticalSection.InitCount);
    CHECK(cpp_m.State == 1 && cpp_m.MaxWidth == 8 && cpp_m.MouseBuffX == -1 && CNC_MOUSEWW_W32_TD_BeginCalls() == 1 && cpp_m.MouseCriticalSection.InitCount == 1, buf);
    CHECK(cpp_m.MouseCursor != nullptr && cpp_m.MouseBuffer != nullptr && cpp_m.EraseBuffer != nullptr, "cpp ctor buffers allocated");
    CNC_MOUSEWW_W32_TD_SetCursorPos(10, 20);
    Hide_Mouse();
    int cpp_s1 = cpp_m.State;
    Show_Mouse();
    int cpp_s2 = cpp_m.State;
    Show_Mouse();
    int cpp_s3 = cpp_m.State;
    Show_Mouse();
    int cpp_s4 = cpp_m.State;
    cpp_m.Hide_Mouse();
    int cpp_s5 = cpp_m.State;
    std::snprintf(buf, sizeof buf, "cpp hide/show states %d %d %d %d %d upd=%d", cpp_s1, cpp_s2, cpp_s3, cpp_s4, cpp_s5, cpp_m.MouseUpdate);
    CHECK(cpp_s1 == 2 && cpp_s2 == 1 && cpp_s3 == 0 && cpp_s4 == 0 && cpp_s5 == 1 && cpp_m.MouseUpdate == 0, buf);

    // Rust mirror.
    cnc_mouseww_w32_td_reset();
    void *rs_gb = cnc_mouseww_w32_td_new_graphic_buffer();
    void *rs_vp = cnc_mouseww_w32_td_new_viewport(rs_gb, 200, 200);
    void *rs_m = cnc_mouseww_w32_td_new(rs_vp, 8, 8);
    WWMouseClass *rs_mp = (WWMouseClass *)rs_m;
    rs_mp->TimerHandle = 0;
    std::snprintf(buf, sizeof buf, "rs ctor state=%d maxw=%d buffx=%d begin=%d init=%ld", rs_mp->State, rs_mp->MaxWidth, rs_mp->MouseBuffX, cnc_mouseww_w32_td_begin_calls(), rs_mp->MouseCriticalSection.InitCount);
    CHECK(rs_mp->State == 1 && rs_mp->MaxWidth == 8 && rs_mp->MouseBuffX == -1 && cnc_mouseww_w32_td_begin_calls() == 1 && rs_mp->MouseCriticalSection.InitCount == 1, buf);
    CHECK(cnc_mouseww_w32_td_mouse_ptr() == rs_m, "rs _Mouse global set");
    cnc_mouseww_w32_td_set_cursor_pos(10, 20);
    cnc_mouseww_w32_td_hide_mouse();
    int rs_s1 = rs_mp->State;
    cnc_mouseww_w32_td_show_mouse();
    int rs_s2 = rs_mp->State;
    cnc_mouseww_w32_td_show_mouse();
    int rs_s3 = rs_mp->State;
    cnc_mouseww_w32_td_show_mouse();
    int rs_s4 = rs_mp->State;
    rs_mp->Hide_Mouse();
    int rs_s5 = rs_mp->State;
    std::snprintf(buf, sizeof buf, "rs hide/show states %d %d %d %d %d upd=%d", rs_s1, rs_s2, rs_s3, rs_s4, rs_s5, rs_mp->MouseUpdate);
    CHECK(rs_s1 == cpp_s1 && rs_s2 == cpp_s2 && rs_s3 == cpp_s3 && rs_s4 == cpp_s4 && rs_s5 == cpp_s5 && rs_mp->MouseUpdate == 0, buf);

    // Set_Cursor live stub returns arg unchanged both sides.
    void *fake = (void *)(uintptr_t)0x1234;
    CHECK(cpp_m.Set_Cursor(3, 4, fake) == fake && rs_mp->Set_Cursor(3, 4, fake) == fake, "Set_Cursor returns arg both");
    CHECK(cpp_m.MouseXHot == 0 && rs_mp->MouseXHot == 0, "Set_Cursor ignores hotspots both");

    // Conditional hide/show with hotspot adjustment, both sides in lockstep.
    cpp_m.CursorWidth = 10; cpp_m.CursorHeight = 8; cpp_m.MouseXHot = 2; cpp_m.MouseYHot = 3;
    cpp_m.MouseBuffX = 50; cpp_m.MouseBuffY = 50;
    rs_mp->CursorWidth = 10; rs_mp->CursorHeight = 8; rs_mp->MouseXHot = 2; rs_mp->MouseYHot = 3;
    rs_mp->MouseBuffX = 50; rs_mp->MouseBuffY = 50;
    Conditional_Hide_Mouse(20, 20, 30, 30);
    cnc_mouseww_w32_td_conditional_hide_mouse(20, 20, 30, 30);
    std::snprintf(buf, sizeof buf, "cond1 cpp(L=%d U=%d R=%d Lo=%d flags=%d count=%d state=%d) rs(L=%d U=%d R=%d Lo=%d flags=%d count=%d state=%d)", cpp_m.MouseCXLeft, cpp_m.MouseCYUpper, cpp_m.MouseCXRight, cpp_m.MouseCYLower, (int)cpp_m.MCFlags, (int)cpp_m.MCCount, cpp_m.State, rs_mp->MouseCXLeft, rs_mp->MouseCYUpper, rs_mp->MouseCXRight, rs_mp->MouseCYLower, (int)rs_mp->MCFlags, (int)rs_mp->MCCount, rs_mp->State);
    CHECK(cpp_m.MouseCXLeft == 12 && cpp_m.MouseCYUpper == 15 && cpp_m.MouseCXRight == 32 && cpp_m.MouseCYLower == 33, buf);
    CHECK(rs_mp->MouseCXLeft == 12 && rs_mp->MouseCYUpper == 15 && rs_mp->MouseCXRight == 32 && rs_mp->MouseCYLower == 33 && rs_mp->MCFlags == cpp_m.MCFlags && rs_mp->MCCount == cpp_m.MCCount && rs_mp->State == cpp_m.State, buf);
    cpp_m.MouseBuffX = 20; cpp_m.MouseBuffY = 20;
    rs_mp->MouseBuffX = 20; rs_mp->MouseBuffY = 20;
    Conditional_Hide_Mouse(0, 0, 5, 5);
    cnc_mouseww_w32_td_conditional_hide_mouse(0, 0, 5, 5);
    std::snprintf(buf, sizeof buf, "cond2 cpp(flags=%d count=%d state=%d) rs(flags=%d count=%d state=%d)", (int)cpp_m.MCFlags, (int)cpp_m.MCCount, cpp_m.State, (int)rs_mp->MCFlags, (int)rs_mp->MCCount, rs_mp->State);
    CHECK(cpp_m.MCFlags == 3 && cpp_m.MCCount == 2 && cpp_m.State == 2 && rs_mp->MCFlags == 3 && rs_mp->MCCount == 2 && rs_mp->State == 2, buf);
    Conditional_Show_Mouse();
    cnc_mouseww_w32_td_conditional_show_mouse();
    CHECK(cpp_m.MCCount == 1 && rs_mp->MCCount == 1 && cpp_m.State == 2 && rs_mp->State == 2, "cond show nested both");
    Conditional_Show_Mouse();
    cnc_mouseww_w32_td_conditional_show_mouse();
    CHECK(cpp_m.MCCount == 0 && cpp_m.MCFlags == 0 && cpp_m.State == 1 && rs_mp->MCCount == 0 && rs_mp->MCFlags == 0 && rs_mp->State == 1, "cond show final both");

    // Cursor pos + force both sides.
    CNC_MOUSEWW_W32_TD_SetCursorPos(33, 44);
    cnc_mouseww_w32_td_set_cursor_pos(33, 44);
    CHECK(Get_Mouse_X() == 33 && cnc_mouseww_w32_td_get_mouse_x() == 33 && Get_Mouse_Y() == 44 && cnc_mouseww_w32_td_get_mouse_y() == 44, "cursor pos both");
    CNC_MOUSEWW_W32_TD_SetForceMouseX(77);
    cnc_mouseww_w32_td_set_force_x(77);
    CHECK(Get_Mouse_X() == 77 && cnc_mouseww_w32_td_get_mouse_x() == 77, "force X both");
    CNC_MOUSEWW_W32_TD_SetForceMouseX(-1);
    cnc_mouseww_w32_td_set_force_x(-1);

    // Block/Unblock critical section counts both sides.
    Block_Mouse(&cpp_gb);
    Unblock_Mouse(&cpp_gb);
    Block_Mouse(&cpp_gb);
    cnc_mouseww_w32_td_block_mouse(rs_gb);
    cnc_mouseww_w32_td_unblock_mouse(rs_gb);
    cnc_mouseww_w32_td_block_mouse(rs_gb);
    std::snprintf(buf, sizeof buf, "crit cpp(enter=%ld leave=%ld) rs(enter=%ld leave=%ld)", cpp_m.MouseCriticalSection.EnterCount, cpp_m.MouseCriticalSection.LeaveCount, rs_mp->MouseCriticalSection.EnterCount, rs_mp->MouseCriticalSection.LeaveCount);
    CHECK(cpp_m.MouseCriticalSection.EnterCount == 2 && cpp_m.MouseCriticalSection.LeaveCount == 1 && rs_mp->MouseCriticalSection.EnterCount == 2 && rs_mp->MouseCriticalSection.LeaveCount == 1, buf);
    Unblock_Mouse(&cpp_gb);
    cnc_mouseww_w32_td_unblock_mouse(rs_gb);

    // Process_Mouse callback + Draw/Erase no-ops both sides.
    Process_Mouse(0, 0, 0, 0, 0);
    cnc_mouseww_w32_td_process_callback(0, 0, 0, 0, 0);
    cpp_m.Draw_Mouse(&cpp_vp);
    rs_mp->Draw_Mouse((GraphicViewPortClass *)rs_vp);
    cpp_m.Erase_Mouse(&cpp_vp, TRUE);
    rs_mp->Erase_Mouse((GraphicViewPortClass *)rs_vp, TRUE);
    CHECK(true, "process/draw/erase no-ops survived both");

    // Destructors both sides (TimerHandle pinned 0 above).
    int cpp_upd_before = cpp_m.MouseUpdate;
    cpp_m.~WWMouseClass();
    cpp_m.MouseCursor = nullptr;
    cpp_m.MouseBuffer = nullptr;
    int rs_upd_before = rs_mp->MouseUpdate;
    cnc_mouseww_w32_td_destroy(rs_m);
    std::snprintf(buf, sizeof buf, "dtor cpp(upd %d->%d del=%ld end=%d kill=%d) rs(upd %d->%d del=%ld end=%d kill=%d)", cpp_upd_before, cpp_m.MouseUpdate, cpp_m.MouseCriticalSection.DeleteCount, CNC_MOUSEWW_W32_TD_EndCalls(), CNC_MOUSEWW_W32_TD_KillCalls(), rs_upd_before, rs_mp->MouseUpdate, rs_mp->MouseCriticalSection.DeleteCount, cnc_mouseww_w32_td_end_calls(), cnc_mouseww_w32_td_kill_calls());
    CHECK(cpp_m.MouseUpdate == cpp_upd_before + 1 && rs_mp->MouseUpdate == rs_upd_before + 1, buf);
    CHECK(cpp_m.MouseCriticalSection.DeleteCount == 1 && rs_mp->MouseCriticalSection.DeleteCount == 1 && CNC_MOUSEWW_W32_TD_EndCalls() >= 1 && cnc_mouseww_w32_td_end_calls() >= 1 && CNC_MOUSEWW_W32_TD_KillCalls() == 0 && cnc_mouseww_w32_td_kill_calls() == 0, buf);
    std::printf("mouseww_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
