// Differential test: TIBERIANDAWN/WIN32LIB/DIPTHONG.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/dipthong_w32_td -isystem cpp/win32shim \
//   cpp/harness/dipthong_w32_td_diff.cpp cpp/extracted/dipthong_w32_td/dipthong.cpp \
//   cpp/extracted/dipthong_w32_td/dipthongstub.cpp \
//   rust/target/release/libcnc_dipthong_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_dipthong_w32_td_diff
#include <cstdio>
#include <cstring>
#include "dipthong_w32_td.h"
extern "C" {
int cnc_dipthong_w32_td_dip_text(char const *, char *);
int cnc_dipthong_w32_td_undip_text(char const *, char *);
void cnc_dipthong_w32_td_fixup_text(char const *, char *);
char *cnc_dipthong_w32_td_extract_string(void const *, int);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
int main() {
    char buf[512];
    // Dip_Text("the") and ("hello") both sides.
    unsigned char cpp_d[32], rs_d[32];
    std::memset(cpp_d, 0, sizeof cpp_d);
    std::memset(rs_d, 0, sizeof rs_d);
    int cpp_n = Dip_Text("the", (char *)cpp_d);
    int rs_n = cnc_dipthong_w32_td_dip_text("the", (char *)rs_d);
    std::snprintf(buf, sizeof buf, "Dip(the) cpp(n=%d %02x %02x) rs(n=%d %02x %02x)", cpp_n, cpp_d[0], cpp_d[1], rs_n, rs_d[0], rs_d[1]);
    CHECK(cpp_n == 2 && rs_n == 2 && cpp_d[0] == 0x90 && cpp_d[1] == 'e' && std::memcmp(cpp_d, rs_d, 3) == 0, buf);

    std::memset(cpp_d, 0, sizeof cpp_d);
    std::memset(rs_d, 0, sizeof rs_d);
    cpp_n = Dip_Text("hello", (char *)cpp_d);
    rs_n = cnc_dipthong_w32_td_dip_text("hello", (char *)rs_d);
    std::snprintf(buf, sizeof buf, "Dip(hello) cpp(n=%d %02x %02x %02x) rs(n=%d %02x %02x %02x)", cpp_n, cpp_d[0], cpp_d[1], cpp_d[2], rs_n, rs_d[0], rs_d[1], rs_d[2]);
    CHECK(cpp_n == 3 && rs_n == 3 && cpp_d[0] == 0xD0 && cpp_d[1] == 0xC9 && cpp_d[2] == 'o' && std::memcmp(cpp_d, rs_d, 4) == 0, buf);

    // UnDip roundtrip + plain + 0xFF.
    unsigned char cpp_u[32], rs_u[32];
    std::memset(cpp_u, 0, sizeof cpp_u);
    std::memset(rs_u, 0, sizeof rs_u);
    int cpp_un = UnDip_Text((char *)cpp_d, (char *)cpp_u);
    int rs_un = cnc_dipthong_w32_td_undip_text((char *)rs_d, (char *)rs_u);
    CHECK(cpp_un == 5 && rs_un == 5 && std::memcmp(cpp_u, "hello", 6) == 0 && std::memcmp(cpp_u, rs_u, 6) == 0, "UnDip roundtrip hello");
    unsigned char src_ff[2] = {0xFF, 0};
    std::memset(cpp_u, 0, sizeof cpp_u);
    std::memset(rs_u, 0, sizeof rs_u);
    cpp_un = UnDip_Text((char *)src_ff, (char *)cpp_u);
    rs_un = cnc_dipthong_w32_td_undip_text((char *)src_ff, (char *)rs_u);
    CHECK(cpp_un == 2 && rs_un == 2 && std::memcmp(cpp_u, "mm", 3) == 0 && std::memcmp(cpp_u, rs_u, 3) == 0, "UnDip 0xFF -> mm");

    // High byte dip: [200,0,0] -> [0x1B, 73].
    unsigned char src200[3] = {200, 0, 0};
    std::memset(cpp_d, 0, sizeof cpp_d);
    std::memset(rs_d, 0, sizeof rs_d);
    cpp_n = Dip_Text((char *)src200, (char *)cpp_d);
    rs_n = cnc_dipthong_w32_td_dip_text((char *)src200, (char *)rs_d);
    CHECK(cpp_n == 2 && rs_n == 2 && cpp_d[0] == 0x1B && cpp_d[1] == 73 && std::memcmp(cpp_d, rs_d, 3) == 0, "Dip high byte extend prefix");

    // Empty string.
    unsigned char src_empty[2] = {0, 0};
    std::memset(cpp_d, 0xEE, sizeof cpp_d);
    std::memset(rs_d, 0xEE, sizeof rs_d);
    cpp_n = Dip_Text((char *)src_empty, (char *)cpp_d);
    rs_n = cnc_dipthong_w32_td_dip_text((char *)src_empty, (char *)rs_d);
    CHECK(cpp_n == 0 && rs_n == 0 && cpp_d[0] == 0 && rs_d[0] == 0, "Dip empty returns 0");

    // Fixup_Text: dead extend branch + null guards.
    unsigned char src_fix[3] = {0x1B, 65, 0};
    unsigned char cpp_f[8], rs_f[8];
    std::memset(cpp_f, 0, sizeof cpp_f);
    std::memset(rs_f, 0, sizeof rs_f);
    Fixup_Text((char *)src_fix, (char *)cpp_f);
    cnc_dipthong_w32_td_fixup_text((char *)src_fix, (char *)rs_f);
    CHECK(cpp_f[0] == 0x1B && cpp_f[1] == 65 && cpp_f[2] == 0 && std::memcmp(cpp_f, rs_f, 3) == 0, "Fixup extend byte passthrough (dead branch)");
    unsigned char cpp_s[4] = {0xEE, 0xEE, 0xEE, 0xEE};
    Fixup_Text(nullptr, (char *)cpp_s);
    CHECK(cpp_s[0] == 0xEE, "cpp Fixup null source leaves dest");
    unsigned char rs_s[4] = {0xEE, 0xEE, 0xEE, 0xEE};
    cnc_dipthong_w32_td_fixup_text(nullptr, (char *)rs_s);
    CHECK(rs_s[0] == 0xEE, "rs Fixup null source leaves dest");
    Fixup_Text("hi", nullptr);
    cnc_dipthong_w32_td_fixup_text("hi", nullptr);
    CHECK(true, "Fixup null dest no crash both");

    // Extract_String block + internet table.
    unsigned char block[16];
    std::memset(block, 0, sizeof block);
    unsigned short o0 = 6, o1 = 10, o2 = 13;
    std::memcpy(block, &o0, 2);
    std::memcpy(block + 2, &o1, 2);
    std::memcpy(block + 4, &o2, 2);
    std::memcpy(block + 6, "abc", 4);
    std::memcpy(block + 10, "de", 3);
    std::memcpy(block + 13, "f", 2);
    CHECK(std::strcmp(Extract_String(block, 0), "abc") == 0 && std::strcmp(cnc_dipthong_w32_td_extract_string(block, 0), "abc") == 0, "Extract 0 abc both");
    CHECK(std::strcmp(Extract_String(block, 1), "de") == 0 && std::strcmp(cnc_dipthong_w32_td_extract_string(block, 1), "de") == 0, "Extract 1 de both");
    CHECK(std::strcmp(Extract_String(block, 2), "f") == 0 && std::strcmp(cnc_dipthong_w32_td_extract_string(block, 2), "f") == 0, "Extract 2 f both");
    CHECK(Extract_String(block, -1) == nullptr && cnc_dipthong_w32_td_extract_string(block, -1) == nullptr, "Extract negative null");
    CHECK(Extract_String(nullptr, 0) == nullptr && cnc_dipthong_w32_td_extract_string(nullptr, 0) == nullptr, "Extract null data null");
    CHECK(Extract_String(nullptr, 4567) == nullptr && cnc_dipthong_w32_td_extract_string(nullptr, 4567) == nullptr, "Extract null data internet null");
    CHECK(std::strcmp(Extract_String(block, 4567), "Internet H2H") == 0 && std::strcmp(cnc_dipthong_w32_td_extract_string(block, 4567), "Internet H2H") == 0, "Extract internet first");
    CHECK(std::strcmp(Extract_String(block, 4567 + 3), "Guest") == 0 && std::strcmp(cnc_dipthong_w32_td_extract_string(block, 4567 + 3), "Guest") == 0, "Extract TXT_GUEST");
    CHECK(std::strcmp(Extract_String(block, 4567 + 21), "Resolving address of host...") == 0 && std::strcmp(cnc_dipthong_w32_td_extract_string(block, 4567 + 21), "Resolving address of host...") == 0, "Extract internet last");
    std::printf("dipthong_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
