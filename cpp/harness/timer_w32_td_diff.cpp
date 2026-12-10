// Differential test: TIBERIANDAWN/WIN32LIB/TIMER.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/timer_w32_td -isystem cpp/win32shim \
//   cpp/harness/timer_w32_td_diff.cpp cpp/extracted/timer_w32_td/timer.cpp \
//   cpp/extracted/timer_w32_td/timerstub.cpp \
//   rust/target/release/libcnc_timer_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_timer_w32_td_diff
#include <cstdio>
#include "timer_w32_td.h"
extern "C" {
void *cnc_timer_w32_td_new(unsigned int, int);
long cnc_timer_w32_td_time(void *);
long cnc_timer_w32_td_set(void *, long, int);
long cnc_timer_w32_td_start(void *);
long cnc_timer_w32_td_stop(void *);
long cnc_timer_w32_td_reset_obj(void *, int);
void cnc_timer_w32_td_reset(void);
void cnc_timer_w32_td_set_sys_tick(unsigned);
void cnc_timer_w32_td_set_user_tick(unsigned);
void cnc_timer_w32_td_set_system_on(int);
void cnc_timer_w32_td_set_windows_timer_null(int);
}
static int checks = 0, failures = 0;
#define CHECK2(cppv, rsv, msg) do { checks++; long _c = (long)(cppv), _r = (long)(rsv); if (_c != _r) { failures++; std::printf("FAIL %s:%d %s cpp=%ld rs=%ld\n", __FILE__, __LINE__, msg, _c, _r); } } while (0)
int main() {
    // System timer sequence with tick settings in lockstep.
    CNC_TIMER_W32_TD_Reset();
    TimerClass t(BT_SYSTEM, TRUE);
    long c1 = t.Time();
    CNC_TIMER_W32_TD_SetSysTick(1010);
    long c2 = t.Time();
    CNC_TIMER_W32_TD_SetSysTick(1025);
    long c3 = t.Stop();
    CNC_TIMER_W32_TD_SetSysTick(2000);
    long c4 = t.Time();
    long c5 = t.Start();
    CNC_TIMER_W32_TD_SetSysTick(2005);
    long c6 = t.Time();
    long c7 = t.Set(42, FALSE);
    long c8 = t.Reset(TRUE);
    long c9 = t.Time();

    cnc_timer_w32_td_reset();
    void *rt = cnc_timer_w32_td_new(0, 1);
    long r1 = cnc_timer_w32_td_time(rt);
    cnc_timer_w32_td_set_sys_tick(1010);
    long r2 = cnc_timer_w32_td_time(rt);
    cnc_timer_w32_td_set_sys_tick(1025);
    long r3 = cnc_timer_w32_td_stop(rt);
    cnc_timer_w32_td_set_sys_tick(2000);
    long r4 = cnc_timer_w32_td_time(rt);
    long r5 = cnc_timer_w32_td_start(rt);
    cnc_timer_w32_td_set_sys_tick(2005);
    long r6 = cnc_timer_w32_td_time(rt);
    long r7 = cnc_timer_w32_td_set(rt, 42, 0);
    long r8 = cnc_timer_w32_td_reset_obj(rt, 1);
    long r9 = cnc_timer_w32_td_time(rt);
    CHECK2(c1, r1, "sys Time at start");
    CHECK2(c2, r2, "sys Time at 1010");
    CHECK2(c3, r3, "sys Stop at 1025");
    CHECK2(c4, r4, "sys Time frozen after Stop");
    CHECK2(c5, r5, "sys Start resumes");
    CHECK2(c6, r6, "sys Time at 2005");
    CHECK2(c7, r7, "sys Set(42,FALSE)");
    CHECK2(c8, r8, "sys Reset(TRUE)");
    CHECK2(c9, r9, "sys Time after Reset");
    CHECK2(c2, 10, "sys Time at 1010 is shipped 10");
    CHECK2(c3, 25, "sys Stop at 1025 is shipped 25");
    CHECK2(c6, 30, "sys Time at 2005 is shipped 30");

    // User timer.
    CNC_TIMER_W32_TD_Reset();
    TimerClass u(BT_USER, TRUE);
    long cu1 = u.Time();
    CNC_TIMER_W32_TD_SetUserTick(560);
    long cu2 = u.Time();
    cnc_timer_w32_td_reset();
    void *ru = cnc_timer_w32_td_new(1, 1);
    long ru1 = cnc_timer_w32_td_time(ru);
    cnc_timer_w32_td_set_user_tick(560);
    long ru2 = cnc_timer_w32_td_time(ru);
    CHECK2(cu1, ru1, "user Time at start");
    CHECK2(cu2, ru2, "user Time at 560");
    CHECK2(cu2, 60, "user Time at 560 is shipped 60");

    // TimerSystemOn off: ctor on ignored.
    CNC_TIMER_W32_TD_Reset();
    CNC_TIMER_W32_TD_SetTimerSystemOn(0);
    TimerClass v(BT_SYSTEM, TRUE);
    CNC_TIMER_W32_TD_SetSysTick(5000);
    long cv = v.Time();
    cnc_timer_w32_td_reset();
    cnc_timer_w32_td_set_system_on(0);
    void *rv = cnc_timer_w32_td_new(0, 1);
    cnc_timer_w32_td_set_sys_tick(5000);
    long rv2 = cnc_timer_w32_td_time(rv);
    CHECK2(cv, rv2, "system-off Time");
    CHECK2(cv, 0, "system-off Time is 0");

    // No WindowsTimer: Get_Ticks returns 0.
    CNC_TIMER_W32_TD_Reset();
    CNC_TIMER_W32_TD_SetWindowsTimerNull(1);
    TimerClass w(BT_SYSTEM, TRUE);
    CNC_TIMER_W32_TD_SetSysTick(5000);
    long cw = w.Time();
    cnc_timer_w32_td_reset();
    cnc_timer_w32_td_set_windows_timer_null(1);
    void *rw = cnc_timer_w32_td_new(0, 1);
    cnc_timer_w32_td_set_sys_tick(5000);
    long rw2 = cnc_timer_w32_td_time(rw);
    CHECK2(cw, rw2, "no-windows-timer Time");
    CHECK2(cw, 0, "no-windows-timer Time is 0");
    std::printf("timer_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
