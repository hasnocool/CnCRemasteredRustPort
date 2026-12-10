// Differential test: TIBERIANDAWN/WIN32LIB/TIMERDWN.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/timerdwn_w32_td -isystem cpp/win32shim \
//   cpp/harness/timerdwn_w32_td_diff.cpp cpp/extracted/timerdwn_w32_td/timerdwn.cpp \
//   cpp/extracted/timerdwn_w32_td/timerdwnstub.cpp \
//   rust/target/release/libcnc_timerdwn_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_timerdwn_w32_td_diff
#include <cstdio>
#include "timerdwn.h"
extern "C" {
void *cnc_timerdwn_w32_td_new_set(unsigned int, long, int);
void *cnc_timerdwn_w32_td_new(unsigned int, int);
long cnc_timerdwn_w32_td_time(void *);
long cnc_timerdwn_w32_td_set(void *, long, int);
long cnc_timerdwn_w32_td_reset_obj(void *, int);
long cnc_timerdwn_w32_td_start(void *);
long cnc_timerdwn_w32_td_stop(void *);
void cnc_timerdwn_w32_td_reset(void);
void cnc_timerdwn_w32_td_set_tick(long);
long cnc_timerdwn_w32_td_tick(void);
}
static int checks = 0, failures = 0;
#define CHECK2(cppv, rsv, msg) do { checks++; long _c = (long)(cppv), _r = (long)(rsv); if (_c != _r) { failures++; std::printf("FAIL %s:%d %s cpp=%ld rs=%ld\n", __FILE__, __LINE__, msg, _c, _r); } } while (0)
int main() {
    // Sequence A: construct with set+on, then Time/Set/Start/Stop/Reset/Time.
    CNC_TIMERDWN_W32_TD_Reset();
    CountDownTimerClass a(BT_SYSTEM, 100, TRUE);
    long cpp_a_time = a.Time();
    long cpp_a_set = a.Set(50, FALSE);
    long cpp_a_time2 = a.Time();
    long cpp_a_start = a.Start();
    long cpp_a_stop = a.Stop();
    long cpp_a_reset = a.Reset(TRUE);
    long cpp_a_time3 = a.Time();
    long cpp_tick = CNC_TIMERDWN_W32_TD_Tick();

    cnc_timerdwn_w32_td_reset();
    void *ra = cnc_timerdwn_w32_td_new_set(0, 100, 1);
    long rs_a_time = cnc_timerdwn_w32_td_time(ra);
    long rs_a_set = cnc_timerdwn_w32_td_set(ra, 50, 0);
    long rs_a_time2 = cnc_timerdwn_w32_td_time(ra);
    long rs_a_start = cnc_timerdwn_w32_td_start(ra);
    long rs_a_stop = cnc_timerdwn_w32_td_stop(ra);
    long rs_a_reset = cnc_timerdwn_w32_td_reset_obj(ra, 1);
    long rs_a_time3 = cnc_timerdwn_w32_td_time(ra);
    long rs_tick = cnc_timerdwn_w32_td_tick();
    CHECK2(cpp_a_time, rs_a_time, "A Time after ctor(set=100,on)");
    CHECK2(cpp_a_set, rs_a_set, "A Set(50,FALSE)");
    CHECK2(cpp_a_time2, rs_a_time2, "A Time after Set(50,FALSE)");
    CHECK2(cpp_a_start, rs_a_start, "A Start");
    CHECK2(cpp_a_stop, rs_a_stop, "A Stop");
    CHECK2(cpp_a_reset, rs_a_reset, "A Reset(TRUE)");
    CHECK2(cpp_a_time3, rs_a_time3, "A Time after Reset");
    CHECK2(cpp_tick, rs_tick, "A tick after sequence");

    // Sequence B: default-style ctor with on, then Time/Start/Stop.
    CNC_TIMERDWN_W32_TD_Reset();
    CountDownTimerClass b(BT_SYSTEM, TRUE);
    long cpp_b_time = b.Time();
    long cpp_b_start = b.Start();
    long cpp_b_stop = b.Stop();
    long cpp_b_tick = CNC_TIMERDWN_W32_TD_Tick();
    cnc_timerdwn_w32_td_reset();
    void *rb = cnc_timerdwn_w32_td_new(0, 1);
    long rs_b_time = cnc_timerdwn_w32_td_time(rb);
    long rs_b_start = cnc_timerdwn_w32_td_start(rb);
    long rs_b_stop = cnc_timerdwn_w32_td_stop(rb);
    long rs_b_tick = cnc_timerdwn_w32_td_tick();
    CHECK2(cpp_b_time, rs_b_time, "B Time after ctor(on)");
    CHECK2(cpp_b_start, rs_b_start, "B Start");
    CHECK2(cpp_b_stop, rs_b_stop, "B Stop");
    CHECK2(cpp_b_tick, rs_b_tick, "B tick after sequence");

    // Sequence C: not started.
    CNC_TIMERDWN_W32_TD_Reset();
    CountDownTimerClass c(BT_SYSTEM, 77, FALSE);
    long cpp_c = c.Time();
    cnc_timerdwn_w32_td_reset();
    void *rc = cnc_timerdwn_w32_td_new_set(0, 77, 0);
    long rs_c = cnc_timerdwn_w32_td_time(rc);
    CHECK2(cpp_c, rs_c, "C Time not started");
    CHECK2(cpp_c, 77, "C Time equals delay when not started");
    std::printf("timerdwn_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
