// Differential test: REDALERT/WIN32LIB/DELAY.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/delay_w32 -isystem cpp/win32shim \
//   cpp/harness/delay_w32_diff.cpp cpp/extracted/delay_w32/delay.cpp \
//   cpp/extracted/delay_w32/delaystub.cpp \
//   rust/target/release/libcnc_delay_w32.a -lpthread -ldl -lm -o /tmp/cnc_delay_w32_diff
#include <cstdio>
#include "delay.h"
extern "C" {
void cnc_delay_w32_delay(int);
void cnc_delay_w32_reset(void);
void cnc_delay_w32_set_tick(long);
long cnc_delay_w32_tick(void);
long cnc_delay_w32_time_calls(void);
long cnc_delay_w32_ctor_count(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
int main() {
    char buf[256];
    // Delay(0): one ctor, one Time() poll from Start() inside the ctor.
    CNC_DELAY_W32_Reset();
    Delay(0);
    std::snprintf(buf, sizeof buf, "cpp Delay(0) ctor=%ld calls=%ld", CNC_DELAY_W32_CtorCount(), CNC_DELAY_W32_TimeCalls());
    CHECK(CNC_DELAY_W32_CtorCount() == 1 && CNC_DELAY_W32_TimeCalls() == 1, buf);
    cnc_delay_w32_reset();
    cnc_delay_w32_delay(0);
    std::snprintf(buf, sizeof buf, "rs Delay(0) ctor=%ld calls=%ld", cnc_delay_w32_ctor_count(), cnc_delay_w32_time_calls());
    CHECK(cnc_delay_w32_ctor_count() == 1 && cnc_delay_w32_time_calls() == 1, buf);

    // Delay(3) from the default tick base: identical poll counts and ticks.
    CNC_DELAY_W32_Reset();
    Delay(3);
    long cpp_calls = CNC_DELAY_W32_TimeCalls(), cpp_tick = CNC_DELAY_W32_Tick(), cpp_ctor = CNC_DELAY_W32_CtorCount();
    cnc_delay_w32_reset();
    cnc_delay_w32_delay(3);
    std::snprintf(buf, sizeof buf, "Delay(3) cpp(calls=%ld tick=%ld ctor=%ld) rs(calls=%ld tick=%ld ctor=%ld)", cpp_calls, cpp_tick, cpp_ctor, cnc_delay_w32_time_calls(), cnc_delay_w32_tick(), cnc_delay_w32_ctor_count());
    CHECK(cpp_calls == cnc_delay_w32_time_calls() && cpp_tick == cnc_delay_w32_tick() && cpp_ctor == cnc_delay_w32_ctor_count(), buf);
    CHECK(cpp_calls > 1 && cpp_tick > 1000, "Delay(3) advanced ticks");

    // Custom tick base.
    CNC_DELAY_W32_Reset();
    CNC_DELAY_W32_SetTick(5000);
    Delay(2);
    long cpp2_calls = CNC_DELAY_W32_TimeCalls(), cpp2_tick = CNC_DELAY_W32_Tick();
    cnc_delay_w32_reset();
    cnc_delay_w32_set_tick(5000);
    cnc_delay_w32_delay(2);
    std::snprintf(buf, sizeof buf, "Delay(2)@5000 cpp(calls=%ld tick=%ld) rs(calls=%ld tick=%ld)", cpp2_calls, cpp2_tick, cnc_delay_w32_time_calls(), cnc_delay_w32_tick());
    CHECK(cpp2_calls == cnc_delay_w32_time_calls() && cpp2_tick == cnc_delay_w32_tick(), buf);
    std::printf("delay_w32_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
