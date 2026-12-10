// Differential test: TIBERIANDAWN/WIN32LIB/TIMERINI.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/timerini_w32_td -isystem cpp/win32shim \
//   cpp/harness/timerini_w32_td_diff.cpp cpp/extracted/timerini_w32_td/timerini.cpp \
//   cpp/extracted/timerini_w32_td/timerinistub.cpp \
//   rust/target/release/libcnc_timerini_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_timerini_w32_td_diff
#include <cstdio>
#include <cstring>
#include <new>
#include "timerini_w32_td.h"
void Timer_Callback(unsigned int, unsigned int, unsigned long, unsigned long, unsigned long);
extern "C" {
void *cnc_timerini_w32_td_new(unsigned int, int);
void cnc_timerini_w32_td_destroy(void *);
void cnc_timerini_w32_td_update(void *);
unsigned int cnc_timerini_w32_td_sys_ticks(void *);
unsigned int cnc_timerini_w32_td_user_ticks(void *);
int cnc_timerini_w32_td_system_on(void);
void *cnc_timerini_w32_td_windows_timer(void);
int cnc_timerini_w32_td_in_callback(void);
void cnc_timerini_w32_td_callback(unsigned int, unsigned int, unsigned long, unsigned long, unsigned long);
void cnc_timerini_w32_td_reset(void);
int cnc_timerini_w32_td_begin_calls(void);
unsigned int cnc_timerini_w32_td_begin_period(void);
int cnc_timerini_w32_td_end_calls(void);
unsigned int cnc_timerini_w32_td_end_period(void);
int cnc_timerini_w32_td_set_calls(void);
unsigned int cnc_timerini_w32_td_set_delay(void);
unsigned int cnc_timerini_w32_td_set_resolution(void);
unsigned int cnc_timerini_w32_td_set_event(void);
int cnc_timerini_w32_td_kill_calls(void);
unsigned int cnc_timerini_w32_td_kill_id(void);
void cnc_timerini_w32_td_set_next_timer_id(unsigned int);
void cnc_timerini_w32_td_set_last_error(unsigned long);
int cnc_timerini_w32_td_start_calls(void);
void cnc_timerini_w32_td_debug_string(char *, int);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
int main() {
    char buf[640];
    char dbuf[256];
    // Initial global state (before any WinTimerClass on either side).
    CHECK(TimerSystemOn == FALSE, "cpp TimerSystemOn initial FALSE");
    CHECK(cnc_timerini_w32_td_system_on() == 0, "rs TimerSystemOn initial 0");
    CHECK(WindowsTimer == nullptr && cnc_timerini_w32_td_windows_timer() == nullptr, "WindowsTimer initial null both");
    CHECK(InTimerCallback == 0 && cnc_timerini_w32_td_in_callback() == 0, "InTimerCallback initial 0 both");

    // Success full path C++.
    CNC_TIMERINI_W32_TD_Reset();
    // TD ctor does not zero SysTicks/UserTicks (RA does); pin zeroed storage
    // so the absolute tick counts below are deterministic on the C++ side.
    static unsigned char cpp_storage[sizeof(WinTimerClass)];
    std::memset(cpp_storage, 0, sizeof(cpp_storage));
    WinTimerClass *cpp_w = new (cpp_storage) WinTimerClass(60, FALSE);
    std::snprintf(buf, sizeof buf, "cpp ctor begin=%d/%u set=%d/%u/%u/%u syson=%d wt=%d start=%d", CNC_TIMERINI_W32_TD_BeginCalls(), CNC_TIMERINI_W32_TD_BeginPeriod(), CNC_TIMERINI_W32_TD_SetCalls(), CNC_TIMERINI_W32_TD_SetDelay(), CNC_TIMERINI_W32_TD_SetResolution(), CNC_TIMERINI_W32_TD_SetEvent(), (int)TimerSystemOn, WindowsTimer == cpp_w, CNC_TIMERINI_W32_TD_StartCalls());
    CHECK(CNC_TIMERINI_W32_TD_BeginCalls() == 1 && CNC_TIMERINI_W32_TD_BeginPeriod() == 16 && CNC_TIMERINI_W32_TD_SetCalls() == 1 && CNC_TIMERINI_W32_TD_SetDelay() == 16 && CNC_TIMERINI_W32_TD_SetResolution() == 1 && CNC_TIMERINI_W32_TD_SetEvent() == 0x101, buf);
    CHECK(TimerSystemOn == TRUE && WindowsTimer == cpp_w && CNC_TIMERINI_W32_TD_StartCalls() == 1, buf);
    cpp_w->Update_Tick_Count();
    cpp_w->Update_Tick_Count();
    cpp_w->Update_Tick_Count();
    Timer_Callback(0, 0, 0, 0, 0);
    std::snprintf(buf, sizeof buf, "cpp ticks sys=%u user=%u incb=%d", cpp_w->Get_System_Tick_Count(), cpp_w->Get_User_Tick_Count(), InTimerCallback);
    CHECK(cpp_w->Get_System_Tick_Count() == 4 && cpp_w->Get_User_Tick_Count() == 4 && InTimerCallback == 0, buf);

    // Success full path Rust (fresh recorder; note TimerSystemOn global is
    // shared per-side only, each side has its own copy in its TU).
    cnc_timerini_w32_td_reset();
    void *rs_w = cnc_timerini_w32_td_new(60, 0);
    std::snprintf(buf, sizeof buf, "rs ctor begin=%d/%u set=%d/%u/%u/%u syson=%d wt=%d start=%d", cnc_timerini_w32_td_begin_calls(), cnc_timerini_w32_td_begin_period(), cnc_timerini_w32_td_set_calls(), cnc_timerini_w32_td_set_delay(), cnc_timerini_w32_td_set_resolution(), cnc_timerini_w32_td_set_event(), cnc_timerini_w32_td_system_on(), cnc_timerini_w32_td_windows_timer() == rs_w, cnc_timerini_w32_td_start_calls());
    CHECK(cnc_timerini_w32_td_begin_calls() == 1 && cnc_timerini_w32_td_begin_period() == 16 && cnc_timerini_w32_td_set_calls() == 1 && cnc_timerini_w32_td_set_delay() == 16 && cnc_timerini_w32_td_set_resolution() == 1 && cnc_timerini_w32_td_set_event() == 0x101, buf);
    CHECK(cnc_timerini_w32_td_system_on() == 1 && cnc_timerini_w32_td_windows_timer() == rs_w && cnc_timerini_w32_td_start_calls() == 1, buf);
    cnc_timerini_w32_td_update(rs_w);
    cnc_timerini_w32_td_update(rs_w);
    cnc_timerini_w32_td_update(rs_w);
    cnc_timerini_w32_td_callback(0, 0, 0, 0, 0);
    std::snprintf(buf, sizeof buf, "rs ticks sys=%u user=%u incb=%d", cnc_timerini_w32_td_sys_ticks(rs_w), cnc_timerini_w32_td_user_ticks(rs_w), cnc_timerini_w32_td_in_callback());
    CHECK(cnc_timerini_w32_td_sys_ticks(rs_w) == 4 && cnc_timerini_w32_td_user_ticks(rs_w) == 4 && cnc_timerini_w32_td_in_callback() == 0, buf);

    // Destructors (explicit, matching the shipped ~WinTimerClass body).
    cpp_w->~WinTimerClass();
    std::snprintf(buf, sizeof buf, "cpp dtor kill=%d/%u end=%d/%u syson=%d", CNC_TIMERINI_W32_TD_KillCalls(), CNC_TIMERINI_W32_TD_KillId(), CNC_TIMERINI_W32_TD_EndCalls(), CNC_TIMERINI_W32_TD_EndPeriod(), (int)TimerSystemOn);
    CHECK(CNC_TIMERINI_W32_TD_KillCalls() == 1 && CNC_TIMERINI_W32_TD_KillId() == 42 && CNC_TIMERINI_W32_TD_EndCalls() == 1 && CNC_TIMERINI_W32_TD_EndPeriod() == 16 && TimerSystemOn == FALSE, buf);
    cnc_timerini_w32_td_destroy(rs_w);
    std::snprintf(buf, sizeof buf, "rs dtor kill=%d/%u end=%d/%u syson=%d", cnc_timerini_w32_td_kill_calls(), cnc_timerini_w32_td_kill_id(), cnc_timerini_w32_td_end_calls(), cnc_timerini_w32_td_end_period(), cnc_timerini_w32_td_system_on());
    CHECK(cnc_timerini_w32_td_kill_calls() == 1 && cnc_timerini_w32_td_kill_id() == 42 && cnc_timerini_w32_td_end_calls() == 1 && cnc_timerini_w32_td_end_period() == 16 && cnc_timerini_w32_td_system_on() == 0, buf);

    // Partial ctor both sides.
    CNC_TIMERINI_W32_TD_Reset();
    {
        WinTimerClass pw(100, TRUE);
        CHECK(CNC_TIMERINI_W32_TD_BeginPeriod() == 10 && CNC_TIMERINI_W32_TD_SetDelay() == 10 && TimerSystemOn == TRUE && WindowsTimer == nullptr && CNC_TIMERINI_W32_TD_StartCalls() == 0, "cpp partial ctor");
        pw.~WinTimerClass();
        CHECK(CNC_TIMERINI_W32_TD_EndPeriod() == 10, "cpp partial dtor end period");
    }
    cnc_timerini_w32_td_reset();
    void *rs_pw = cnc_timerini_w32_td_new(100, 1);
    CHECK(cnc_timerini_w32_td_begin_period() == 10 && cnc_timerini_w32_td_set_delay() == 10 && cnc_timerini_w32_td_system_on() == 1 && cnc_timerini_w32_td_windows_timer() == nullptr && cnc_timerini_w32_td_start_calls() == 0, "rs partial ctor");
    cnc_timerini_w32_td_destroy(rs_pw);
    CHECK(cnc_timerini_w32_td_end_period() == 10, "rs partial dtor end period");

    // Failure path both sides.
    CNC_TIMERINI_W32_TD_Reset();
    CNC_TIMERINI_W32_TD_SetNextTimerId(0);
    CNC_TIMERINI_W32_TD_SetLastError(123);
    {
        WinTimerClass fw(60, FALSE);
        CNC_TIMERINI_W32_TD_DebugString(dbuf, sizeof dbuf);
        std::snprintf(buf, sizeof buf, "cpp fail syson=%d wt=%p start=%d dbg='%s'", (int)TimerSystemOn, (void *)WindowsTimer, CNC_TIMERINI_W32_TD_StartCalls(), dbuf);
        CHECK(TimerSystemOn == FALSE && WindowsTimer == nullptr && CNC_TIMERINI_W32_TD_StartCalls() == 0, buf);
        CHECK(std::strcmp(dbuf, "Error - timer system failed to start. Error code 123\n") == 0, buf);
        fw.~WinTimerClass();
        CHECK(CNC_TIMERINI_W32_TD_KillCalls() == 0 && CNC_TIMERINI_W32_TD_EndCalls() == 1, "cpp fail dtor skips kill");
    }
    cnc_timerini_w32_td_reset();
    cnc_timerini_w32_td_set_next_timer_id(0);
    cnc_timerini_w32_td_set_last_error(123);
    void *rs_fw = cnc_timerini_w32_td_new(60, 0);
    cnc_timerini_w32_td_debug_string(dbuf, sizeof dbuf);
    std::snprintf(buf, sizeof buf, "rs fail syson=%d wt=%p start=%d dbg='%s'", cnc_timerini_w32_td_system_on(), cnc_timerini_w32_td_windows_timer(), cnc_timerini_w32_td_start_calls(), dbuf);
    CHECK(cnc_timerini_w32_td_system_on() == 0 && cnc_timerini_w32_td_windows_timer() == nullptr && cnc_timerini_w32_td_start_calls() == 0, buf);
    CHECK(std::strcmp(dbuf, "Error - timer system failed to start. Error code 123\n") == 0, buf);
    cnc_timerini_w32_td_destroy(rs_fw);
    CHECK(cnc_timerini_w32_td_kill_calls() == 0 && cnc_timerini_w32_td_end_calls() == 1, "rs fail dtor skips kill");
    std::printf("timerini_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
