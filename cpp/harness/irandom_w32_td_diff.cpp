// Differential test: TIBERIANDAWN/WIN32LIB/IRANDOM.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/irandom_w32_td -isystem cpp/win32shim \
//   cpp/harness/irandom_w32_td_diff.cpp cpp/extracted/irandom_w32_td/irandom.cpp \
//   rust/target/release/libcnc_irandom_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_irandom_w32_td_diff
#include <cstdio>
#include <cstdlib>
#include <cstdint>
#include "irandom_w32_td.h"
extern "C" {
int cnc_irandom_w32_td_irandom(int, int);
unsigned char cnc_irandom_w32_td_random(void);
int cnc_irandom_w32_td_get_random_mask(int);
unsigned int cnc_irandom_w32_td_randnumb(void);
void cnc_irandom_w32_td_set_randnumb(unsigned int);
void cnc_irandom_w32_td_reset_randnumb(void);
void cnc_irandom_w32_td_srand(unsigned int);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
int main() {
    char buf[512];
    // Get_Random_Mask table both sides.
    static const int cases[][2] = {{0,1},{1,1},{2,3},{3,3},{4,7},{5,7},{7,7},{8,15},{61,63},{255,255},{256,511},{2147483647,2147483647},{-1,0},{-2147483647-1,0}};
    for (auto &c : cases) {
        int cm = Get_Random_Mask(c[0]);
        int rm = cnc_irandom_w32_td_get_random_mask(c[0]);
        std::snprintf(buf, sizeof buf, "mask(%d) cpp=%d rs=%d want=%d", c[0], cm, rm, c[1]);
        CHECK(cm == c[1] && rm == c[1], buf);
    }
    // Random() sequence from the shipped seed both sides (independent states).
    RandNumb = 0x12349876u;
    cnc_irandom_w32_td_reset_randnumb();
    static const unsigned char want_ret[8] = {0x8b, 0x3d, 0x6f, 0x54, 0x6d, 0x38, 0x80, 0xf9};
    static const unsigned int want_state[8] = {0x126930bb, 0x12d3605d, 0x12a6c1ae, 0x124d83d7, 0x129b066b, 0x12370d35, 0x126e1a9a, 0x12dd34cd};
    for (int i = 0; i < 8; i++) {
        unsigned char cr = Random();
        unsigned int cs = RandNumb;
        unsigned char rr = cnc_irandom_w32_td_random();
        unsigned int rs = cnc_irandom_w32_td_randnumb();
        std::snprintf(buf, sizeof buf, "Random[%d] cpp(%02x,%08x) rs(%02x,%08x) want(%02x,%08x)", i, cr, cs, rr, rs, want_ret[i], want_state[i]);
        CHECK(cr == want_ret[i] && rr == want_ret[i] && cs == want_state[i] && rs == want_state[i], buf);
    }
    // IRandom glibc sequences: srand before each side (shared libc state).
    static const int want42[8] = {70, 100, 49, 41, 100, 6, 28, 87};
    std::srand(42);
    int cpp_seq[8];
    for (int i = 0; i < 8; i++) cpp_seq[i] = IRandom(0, 100);
    cnc_irandom_w32_td_srand(42);
    int rs_seq[8];
    for (int i = 0; i < 8; i++) rs_seq[i] = cnc_irandom_w32_td_irandom(0, 100);
    bool seq_ok = true;
    for (int i = 0; i < 8; i++) seq_ok = seq_ok && cpp_seq[i] == want42[i] && rs_seq[i] == want42[i];
    std::snprintf(buf, sizeof buf, "IRandom42 cpp=%d,%d,%d rs=%d,%d,%d", cpp_seq[0], cpp_seq[1], cpp_seq[2], rs_seq[0], rs_seq[1], rs_seq[2]);
    CHECK(seq_ok, buf);

    static const int want_swap[5] = {16, 46, 46, 16, 38};
    std::srand(42);
    bool swap_ok = true;
    for (int i = 0; i < 5; i++) swap_ok = swap_ok && IRandom(50, 10) == want_swap[i];
    cnc_irandom_w32_td_srand(42);
    for (int i = 0; i < 5; i++) swap_ok = swap_ok && cnc_irandom_w32_td_irandom(50, 10) == want_swap[i];
    CHECK(swap_ok, "IRandom swapped bounds sequence both");

    std::srand(42);
    int cpp55 = IRandom(5, 5);
    cnc_irandom_w32_td_srand(42);
    int rs55 = cnc_irandom_w32_td_irandom(5, 5);
    CHECK(cpp55 == 5 && rs55 == 5, "IRandom degenerate range");
    std::printf("irandom_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
