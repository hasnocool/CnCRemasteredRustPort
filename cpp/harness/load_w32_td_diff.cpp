// Differential test: TIBERIANDAWN/WIN32LIB/LOAD.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/load_w32_td -isystem cpp/win32shim \
//   cpp/harness/load_w32_td_diff.cpp cpp/extracted/load_w32_td/load.cpp \
//   cpp/extracted/load_w32_td/loadstub.cpp \
//   rust/target/release/libcnc_load_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_load_w32_td_diff
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include "load_w32_td.h"
extern "C" {
unsigned long cnc_load_w32_td_load_data(char const *, void *, unsigned long);
unsigned long cnc_load_w32_td_write_data(char const *, void *, unsigned long);
void *cnc_load_w32_td_load_alloc_data(char const *, unsigned int);
unsigned long cnc_load_w32_td_load_uncompress(char const *, BufferClass *, BufferClass *, void *);
unsigned long cnc_load_w32_td_uncompress_data(void const *, void *);
void cnc_load_w32_td_free_block(void const *);
void *cnc_load_w32_td_new_buffer_user(void *, long);
void *cnc_load_w32_td_buffer_ptr(void *);
long cnc_load_w32_td_buffer_size(void *);
void cnc_load_w32_td_reset(void);
int cnc_load_w32_td_lcw_calls(void);
int cnc_load_w32_td_memcopy_calls(void);
int cnc_load_w32_td_open_calls(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static const char *PATH_A = "/tmp/cnc_load_w32_td_a.bin";
static const char *PATH_B = "/tmp/cnc_load_w32_td_b.bin";
static const char *PATH_C = "/tmp/cnc_load_w32_td_c.bin";
static const char *PATH_D = "/tmp/cnc_load_w32_td_d.bin";
static const char *PATH_MISSING = "/tmp/cnc_load_w32_td_missing.bin";
static bool write_file(const char *path, const unsigned char *data, size_t n) {
    FILE *f = std::fopen(path, "wb");
    if (!f) return false;
    size_t w = std::fwrite(data, 1, n, f);
    std::fclose(f);
    return w == n;
}
static bool read_file(const char *path, unsigned char *data, size_t cap, size_t *out_n) {
    FILE *f = std::fopen(path, "rb");
    if (!f) return false;
    size_t r = std::fread(data, 1, cap, f);
    std::fclose(f);
    *out_n = r;
    return true;
}
// Host-layout CompHeaderType fixture: Method@0, Size(i64)@8, Skip(i16)@16, data@24.
static void make_fixture(unsigned char *buf, unsigned char method, long size, short skip, const unsigned char *skip_bytes, const unsigned char *payload, size_t payload_len) {
    std::memset(buf, 0, 24 + (skip > 0 ? skip : 0) + payload_len);
    buf[0] = method;
    std::memcpy(buf + 8, &size, 8);
    std::memcpy(buf + 16, &skip, 2);
    if (skip > 0) std::memcpy(buf + 24, skip_bytes, skip);
    std::memcpy(buf + 24 + (skip > 0 ? skip : 0), payload, payload_len);
}
int main() {
    char buf[512];
    // Load_Data.
    CHECK(write_file(PATH_A, (const unsigned char *)"hello world", 11), "fixture A written");
    unsigned char cpp_buf[64];
    std::memset(cpp_buf, 0, sizeof cpp_buf);
    CNC_LOAD_W32_TD_Reset();
    unsigned long cpp_n = Load_Data(PATH_A, cpp_buf, 64);
    int cpp_open = CNC_LOAD_W32_TD_OpenCalls();
    std::memset(cpp_buf + 11, 0, 4);
    unsigned char rs_buf[64];
    std::memset(rs_buf, 0, sizeof rs_buf);
    cnc_load_w32_td_reset();
    unsigned long rs_n = cnc_load_w32_td_load_data(PATH_A, rs_buf, 64);
    std::snprintf(buf, sizeof buf, "Load_Data cpp(n=%lu open=%d) rs(n=%lu open=%d)", cpp_n, cpp_open, rs_n, cnc_load_w32_td_open_calls());
    CHECK(cpp_n == 11 && rs_n == 11 && std::memcmp(cpp_buf, "hello world", 11) == 0 && std::memcmp(rs_buf, "hello world", 11) == 0 && cpp_open == 1 && cnc_load_w32_td_open_calls() == 1, buf);
    std::remove(PATH_MISSING);
    CHECK(Load_Data(PATH_MISSING, cpp_buf, 64) == 0, "cpp Load_Data missing returns 0");
    CHECK(cnc_load_w32_td_load_data(PATH_MISSING, rs_buf, 64) == 0, "rs Load_Data missing returns 0");

    // Write_Data roundtrip both sides.
    unsigned char pattern[32];
    for (int i = 0; i < 32; i++) pattern[i] = (unsigned char)i;
    std::remove(PATH_B);
    unsigned long cpp_w = Write_Data(PATH_B, pattern, 32);
    unsigned char back[32];
    size_t back_n = 0;
    bool ok_r = read_file(PATH_B, back, sizeof back, &back_n);
    CHECK(cpp_w == 32 && ok_r && back_n == 32 && std::memcmp(back, pattern, 32) == 0, "cpp Write_Data roundtrip");
    std::remove(PATH_B);
    unsigned long rs_w = cnc_load_w32_td_write_data(PATH_B, pattern, 32);
    ok_r = read_file(PATH_B, back, sizeof back, &back_n);
    CHECK(rs_w == 32 && ok_r && back_n == 32 && std::memcmp(back, pattern, 32) == 0, "rs Write_Data roundtrip");

    // Load_Alloc_Data both sides.
    CHECK(write_file(PATH_C, (const unsigned char *)"alloc-me-please", 15), "fixture C written");
    void *cpp_alloc = Load_Alloc_Data(PATH_C, MEM_NORMAL);
    CHECK(cpp_alloc != nullptr && std::memcmp(cpp_alloc, "alloc-me-please", 15) == 0, "cpp Load_Alloc_Data contents");
    Free(cpp_alloc);
    void *rs_alloc = cnc_load_w32_td_load_alloc_data(PATH_C, 0);
    CHECK(rs_alloc != nullptr && std::memcmp(rs_alloc, "alloc-me-please", 15) == 0, "rs Load_Alloc_Data contents");
    cnc_load_w32_td_free_block(rs_alloc);

    // Uncompress_Data: NOCOMPRESS with skip.
    unsigned char src[64];
    make_fixture(src, 0, 5, 3, (const unsigned char *)"XYZ", (const unsigned char *)"HELLO", 5);
    unsigned char cpp_dst[16], rs_dst[16];
    std::memset(cpp_dst, 0xEE, sizeof cpp_dst);
    std::memset(rs_dst, 0xEE, sizeof rs_dst);
    CNC_LOAD_W32_TD_Reset();
    unsigned long cpp_un = Uncompress_Data(src, cpp_dst);
    cnc_load_w32_td_reset();
    unsigned long rs_un = cnc_load_w32_td_uncompress_data(src, rs_dst);
    std::snprintf(buf, sizeof buf, "Uncompress NOCOMPRESS cpp(n=%lu mc=%d lcw=%d) rs(n=%lu mc=%d lcw=%d)", cpp_un, CNC_LOAD_W32_TD_MemCopyCalls(), CNC_LOAD_W32_TD_LCWCalls(), rs_un, cnc_load_w32_td_memcopy_calls(), cnc_load_w32_td_lcw_calls());
    CHECK(cpp_un == 5 && rs_un == 5 && std::memcmp(cpp_dst, "HELLO", 5) == 0 && std::memcmp(rs_dst, "HELLO", 5) == 0, buf);
    CHECK(CNC_LOAD_W32_TD_MemCopyCalls() == 1 && cnc_load_w32_td_memcopy_calls() == 1 && CNC_LOAD_W32_TD_LCWCalls() == 0 && cnc_load_w32_td_lcw_calls() == 0, buf);
    CHECK(Uncompress_Data(nullptr, cpp_dst) == 0 && cnc_load_w32_td_uncompress_data(nullptr, rs_dst) == 0, "Uncompress null src");
    CHECK(Uncompress_Data(src, nullptr) == 0 && cnc_load_w32_td_uncompress_data(src, nullptr) == 0, "Uncompress null dst");

    // Uncompress_Data: HORIZONTAL no-op, LCW recorder, unknown defaults to copy.
    make_fixture(src, 3, 4, 0, nullptr, (const unsigned char *)"wxyz", 4);
    std::memset(cpp_dst, 0xEE, sizeof cpp_dst);
    std::memset(rs_dst, 0xEE, sizeof rs_dst);
    CNC_LOAD_W32_TD_Reset();
    unsigned long cpp_h = Uncompress_Data(src, cpp_dst);
    cnc_load_w32_td_reset();
    unsigned long rs_h = cnc_load_w32_td_uncompress_data(src, rs_dst);
    CHECK(cpp_h == 4 && rs_h == 4 && cpp_dst[0] == 0xEE && rs_dst[0] == 0xEE && CNC_LOAD_W32_TD_MemCopyCalls() == 0 && cnc_load_w32_td_memcopy_calls() == 0, "HORIZONTAL no-op both");

    make_fixture(src, 4, 4, 2, (const unsigned char *)"SK", (const unsigned char *)"lcwz", 4);
    CNC_LOAD_W32_TD_Reset();
    unsigned long cpp_l = Uncompress_Data(src, cpp_dst);
    cnc_load_w32_td_reset();
    unsigned long rs_l = cnc_load_w32_td_uncompress_data(src, rs_dst);
    std::snprintf(buf, sizeof buf, "LCW cpp(n=%lu lcw=%d) rs(n=%lu lcw=%d)", cpp_l, CNC_LOAD_W32_TD_LCWCalls(), rs_l, cnc_load_w32_td_lcw_calls());
    CHECK(cpp_l == 4 && rs_l == 4 && std::memcmp(cpp_dst, "lcwz", 4) == 0 && std::memcmp(rs_dst, "lcwz", 4) == 0 && CNC_LOAD_W32_TD_LCWCalls() == 1 && cnc_load_w32_td_lcw_calls() == 1, buf);

    make_fixture(src, 99, 3, 0, nullptr, (const unsigned char *)"abc", 3);
    CNC_LOAD_W32_TD_Reset();
    unsigned long cpp_u = Uncompress_Data(src, cpp_dst);
    cnc_load_w32_td_reset();
    unsigned long rs_u = cnc_load_w32_td_uncompress_data(src, rs_dst);
    CHECK(cpp_u == 3 && rs_u == 3 && std::memcmp(cpp_dst, "abc", 3) == 0 && std::memcmp(rs_dst, "abc", 3) == 0, "unknown method defaults to copy");

    // Load_Uncompress fixture (host layout, see parity.rs for the byte map).
    unsigned char filebuf[37];
    std::memset(filebuf, 0, sizeof filebuf);
    unsigned short total = 35;
    std::memcpy(filebuf, &total, 2);
    filebuf[2] = 0; // Method NOCOMPRESS at header+0
    unsigned short skiplen = 3;
    std::memcpy(filebuf + 2 + 6, &skiplen, 2);
    std::memcpy(filebuf + 10, "XYZ", 3);
    long sz = 5;
    std::memcpy(filebuf + 13, &sz, 8);
    short sk0 = 0;
    std::memcpy(filebuf + 21, &sk0, 2);
    std::memcpy(filebuf + 29, "HELLO", 5);
    CHECK(write_file(PATH_D, filebuf, sizeof filebuf), "fixture D written");

    unsigned char cpp_uncomp[64], cpp_dest[64];
    std::memset(cpp_uncomp, 0, sizeof cpp_uncomp);
    std::memset(cpp_dest, 0, sizeof cpp_dest);
    BufferClass cpp_ub(cpp_uncomp, 64);
    BufferClass cpp_db(cpp_dest, 64);
    CNC_LOAD_W32_TD_Reset();
    unsigned long cpp_lu = Load_Uncompress(PATH_D, cpp_ub, cpp_db, nullptr);
    int cpp_mc = CNC_LOAD_W32_TD_MemCopyCalls();
    unsigned char rs_uncomp[64], rs_dest[64];
    std::memset(rs_uncomp, 0, sizeof rs_uncomp);
    std::memset(rs_dest, 0, sizeof rs_dest);
    void *rs_ub = cnc_load_w32_td_new_buffer_user(rs_uncomp, 64);
    void *rs_db = cnc_load_w32_td_new_buffer_user(rs_dest, 64);
    cnc_load_w32_td_reset();
    unsigned long rs_lu = cnc_load_w32_td_load_uncompress(PATH_D, (BufferClass *)rs_ub, (BufferClass *)rs_db, nullptr);
    std::snprintf(buf, sizeof buf, "Load_Uncompress cpp(n=%lu mc=%d) rs(n=%lu mc=%d)", cpp_lu, cpp_mc, rs_lu, cnc_load_w32_td_memcopy_calls());
    CHECK(cpp_lu == 5 && rs_lu == 5 && std::memcmp(cpp_dest, "HELLO", 5) == 0 && std::memcmp(rs_dest, "HELLO", 5) == 0, buf);
    CHECK(cpp_mc == cnc_load_w32_td_memcopy_calls(), buf);

    // Reserved-data path both sides.
    unsigned char cpp_res[3] = {0, 0, 0};
    std::memset(cpp_dest, 0, sizeof cpp_dest);
    BufferClass cpp_ub2(cpp_uncomp, 64);
    BufferClass cpp_db2(cpp_dest, 64);
    unsigned long cpp_lu2 = Load_Uncompress(PATH_D, cpp_ub2, cpp_db2, cpp_res);
    unsigned char rs_res[3] = {0, 0, 0};
    std::memset(rs_dest, 0, sizeof rs_dest);
    void *rs_ub2 = cnc_load_w32_td_new_buffer_user(rs_uncomp, 64);
    void *rs_db2 = cnc_load_w32_td_new_buffer_user(rs_dest, 64);
    unsigned long rs_lu2 = cnc_load_w32_td_load_uncompress(PATH_D, (BufferClass *)rs_ub2, (BufferClass *)rs_db2, rs_res);
    CHECK(cpp_lu2 == 5 && rs_lu2 == 5 && std::memcmp(cpp_res, "XYZ", 3) == 0 && std::memcmp(rs_res, "XYZ", 3) == 0 && std::memcmp(cpp_dest, "HELLO", 5) == 0 && std::memcmp(rs_dest, "HELLO", 5) == 0, "Load_Uncompress reserved path both");
    std::remove(PATH_A);
    std::remove(PATH_B);
    std::remove(PATH_C);
    std::remove(PATH_D);
    std::printf("load_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
