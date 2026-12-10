// Differential test: TIBERIANDAWN/WIN32LIB/IFF.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -ftrivial-auto-var-init=zero \
//   -DTRUE_FALSE_DEFINED \
//   (zero-init: the shipped code reads 4 bytes into 8-byte long locals;
//   on the 32-bit shipped target long is 4 bytes so this is exact there)
//   -Icpp/extracted/iff_w32_td -isystem cpp/win32shim \
//   cpp/harness/iff_w32_td_diff.cpp cpp/extracted/iff_w32_td/iff.cpp \
//   cpp/extracted/iff_w32_td/iffstub.cpp \
//   rust/target/release/libcnc_iff_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_iff_w32_td_diff
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include "iff_w32_td.h"
extern "C" {
int cnc_iff_w32_td_open_iff_file(char const *);
void cnc_iff_w32_td_close_iff_file(int);
unsigned long cnc_iff_w32_td_get_iff_chunk_size(int, long);
unsigned long cnc_iff_w32_td_read_iff_chunk(int, long, void *, unsigned long);
void cnc_iff_w32_td_write_iff_chunk(int, long, void *, long);
int cnc_iff_w32_td_open_file(char const *, int);
void cnc_iff_w32_td_close_file(int);
unsigned long cnc_iff_w32_td_seek_file(int, long, int);
void cnc_iff_w32_td_reset(void);
int cnc_iff_w32_td_open_calls(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static const char *PATH_S = "/tmp/cnc_iff_w32_td_sample.iff";
static const char *PATH_W = "/tmp/cnc_iff_w32_td_written.iff";
static bool write_all(const char *path, const unsigned char *data, size_t n) {
    FILE *f = std::fopen(path, "wb");
    if (!f) return false;
    size_t w = std::fwrite(data, 1, n, f);
    std::fclose(f);
    return w == n;
}
static bool read_all(const char *path, unsigned char *data, size_t cap, size_t *out_n) {
    FILE *f = std::fopen(path, "rb");
    if (!f) return false;
    size_t r = std::fread(data, 1, cap, f);
    std::fclose(f);
    *out_n = r;
    return true;
}
static void be32(unsigned char *p, unsigned long v) {
    p[0] = (unsigned char)(v >> 24);
    p[1] = (unsigned char)(v >> 16);
    p[2] = (unsigned char)(v >> 8);
    p[3] = (unsigned char)v;
}
static size_t build_sample(unsigned char *b) {
    size_t n = 0;
    std::memcpy(b + n, "FORM", 4); n += 4;
    be32(b + n, 30); n += 4;
    std::memcpy(b + n, "ILBM", 4); n += 4;
    std::memcpy(b + n, "BODY", 4); n += 4;
    be32(b + n, 5); n += 4;
    std::memcpy(b + n, "HELLO\0", 6); n += 6;
    std::memcpy(b + n, "DATA", 4); n += 4;
    be32(b + n, 3); n += 4;
    std::memcpy(b + n, "abc\0", 4); n += 4;
    return n;
}
int main() {
    char buf[512];
    unsigned char sample[64];
    size_t sample_n = build_sample(sample);
    CHECK(write_all(PATH_S, sample, sample_n), "fixture written");
    const long ID_BODY = MAKE_ID('B', 'O', 'D', 'Y');
    const long ID_DATA = MAKE_ID('D', 'A', 'T', 'A');
    const long ID_ILBM = MAKE_ID('I', 'L', 'B', 'M');
    const long ID_XXXX = MAKE_ID('X', 'X', 'X', 'X');

    // Open + BODY size/read + DATA read + not-found, both sides.
    CNC_IFF_W32_TD_Reset();
    int cpp_fh = Open_Iff_File(PATH_S);
    unsigned long cpp_sz = cpp_fh >= 0 ? Get_Iff_Chunk_Size(cpp_fh, ID_BODY) : 9999;
    unsigned char cpp_buf[64];
    std::memset(cpp_buf, 0, sizeof cpp_buf);
    unsigned long cpp_n1 = cpp_fh >= 0 ? Read_Iff_Chunk(cpp_fh, ID_BODY, cpp_buf, 64) : 9999;
    unsigned long cpp_n2 = cpp_fh >= 0 ? Read_Iff_Chunk(cpp_fh, ID_DATA, cpp_buf, 64) : 9999;
    unsigned long cpp_nf = cpp_fh >= 0 ? Get_Iff_Chunk_Size(cpp_fh, ID_XXXX) : 9999;
    if (cpp_fh >= 0) Close_Iff_File(cpp_fh);

    cnc_iff_w32_td_reset();
    int rs_fh = cnc_iff_w32_td_open_iff_file(PATH_S);
    unsigned long rs_sz = rs_fh >= 0 ? cnc_iff_w32_td_get_iff_chunk_size(rs_fh, ID_BODY) : 9999;
    unsigned char rs_buf[64];
    std::memset(rs_buf, 0, sizeof rs_buf);
    unsigned long rs_n1 = rs_fh >= 0 ? cnc_iff_w32_td_read_iff_chunk(rs_fh, ID_BODY, rs_buf, 64) : 9999;
    unsigned long rs_n2 = rs_fh >= 0 ? cnc_iff_w32_td_read_iff_chunk(rs_fh, ID_DATA, rs_buf, 64) : 9999;
    unsigned long rs_nf = rs_fh >= 0 ? cnc_iff_w32_td_get_iff_chunk_size(rs_fh, ID_XXXX) : 9999;
    if (rs_fh >= 0) cnc_iff_w32_td_close_iff_file(rs_fh);
    std::snprintf(buf, sizeof buf, "sz cpp=%lu rs=%lu n1 cpp=%lu rs=%lu n2 cpp=%lu rs=%lu nf cpp=%lu rs=%lu fh cpp=%d rs=%d", cpp_sz, rs_sz, cpp_n1, rs_n1, cpp_n2, rs_n2, cpp_nf, rs_nf, cpp_fh, rs_fh);
    CHECK(cpp_fh >= 0 && rs_fh >= 0 && cpp_sz == 5 && rs_sz == 5 && cpp_n1 == 5 && rs_n1 == 5 && cpp_n2 == 3 && rs_n2 == 3 && cpp_nf == 0 && rs_nf == 0, buf);
    CHECK(std::memcmp(cpp_buf, rs_buf, 5) == 0, "chunk buffers equal (last read wins: DATA abc)");
    CHECK(std::memcmp(cpp_buf, "abc", 3) == 0 && std::memcmp(rs_buf, "abc", 3) == 0, "DATA contents both");

    // ILBM first-iteration quirk both sides.
    CNC_IFF_W32_TD_Reset();
    int cpp_fh2 = Open_Iff_File(PATH_S);
    unsigned long cpp_ilbm = cpp_fh2 >= 0 ? Get_Iff_Chunk_Size(cpp_fh2, ID_ILBM) : 0;
    unsigned long cpp_body2 = cpp_fh2 >= 0 ? Get_Iff_Chunk_Size(cpp_fh2, ID_BODY) : 0;
    if (cpp_fh2 >= 0) Close_Iff_File(cpp_fh2);
    cnc_iff_w32_td_reset();
    int rs_fh2 = cnc_iff_w32_td_open_iff_file(PATH_S);
    unsigned long rs_ilbm = rs_fh2 >= 0 ? cnc_iff_w32_td_get_iff_chunk_size(rs_fh2, ID_ILBM) : 0;
    unsigned long rs_body2 = rs_fh2 >= 0 ? cnc_iff_w32_td_get_iff_chunk_size(rs_fh2, ID_BODY) : 0;
    if (rs_fh2 >= 0) cnc_iff_w32_td_close_iff_file(rs_fh2);
    std::snprintf(buf, sizeof buf, "ILBM quirk cpp=%lu rs=%lu body2 cpp=%lu rs=%lu", cpp_ilbm, rs_ilbm, cpp_body2, rs_body2);
    CHECK(cpp_ilbm == 0x424F4459UL && rs_ilbm == cpp_ilbm && cpp_body2 == 5 && rs_body2 == 5, buf);

    // Truncated read (maxsize=2 on DATA).
    CNC_IFF_W32_TD_Reset();
    int cpp_fh3 = Open_Iff_File(PATH_S);
    unsigned char cpp_small[8];
    std::memset(cpp_small, 0, sizeof cpp_small);
    unsigned long cpp_tn = cpp_fh3 >= 0 ? Read_Iff_Chunk(cpp_fh3, ID_DATA, cpp_small, 2) : 9999;
    if (cpp_fh3 >= 0) Close_Iff_File(cpp_fh3);
    cnc_iff_w32_td_reset();
    int rs_fh3 = cnc_iff_w32_td_open_iff_file(PATH_S);
    unsigned char rs_small[8];
    std::memset(rs_small, 0, sizeof rs_small);
    unsigned long rs_tn = rs_fh3 >= 0 ? cnc_iff_w32_td_read_iff_chunk(rs_fh3, ID_DATA, rs_small, 2) : 9999;
    if (rs_fh3 >= 0) cnc_iff_w32_td_close_iff_file(rs_fh3);
    std::snprintf(buf, sizeof buf, "trunc cpp(n=%lu buf=%02x %02x %02x) rs(n=%lu buf=%02x %02x %02x) fh cpp=%d rs=%d", cpp_tn, cpp_small[0], cpp_small[1], cpp_small[2], rs_tn, rs_small[0], rs_small[1], rs_small[2], cpp_fh3, rs_fh3);
    CHECK(cpp_tn == 2 && rs_tn == 2 && std::memcmp(cpp_small, "ab", 2) == 0 && std::memcmp(rs_small, "ab", 2) == 0, buf);

    // Invalid FORM + missing file.
    unsigned char bad[12];
    std::memcpy(bad, "NOPE12345678", 12);
    CHECK(write_all("/tmp/cnc_iff_w32_td_bad.iff", bad, 12), "bad fixture written");
    CHECK(Open_Iff_File("/tmp/cnc_iff_w32_td_bad.iff") == -1, "cpp rejects non-FORM");
    CHECK(cnc_iff_w32_td_open_iff_file("/tmp/cnc_iff_w32_td_bad.iff") == -1, "rs rejects non-FORM");
    std::remove("/tmp/cnc_iff_w32_td_missing.iff");
    CHECK(Open_Iff_File("/tmp/cnc_iff_w32_td_missing.iff") == -1, "cpp rejects missing");
    CHECK(cnc_iff_w32_td_open_iff_file("/tmp/cnc_iff_w32_td_missing.iff") == -1, "rs rejects missing");
    Close_Iff_File(-1);
    cnc_iff_w32_td_close_iff_file(-1);
    CHECK(true, "close(-1) no-op both survived");

    // Write_Iff_Chunk: build a file by appending two chunks, compare bytes.
    unsigned char hdr[12];
    std::memcpy(hdr, "FORM", 4);
    be32(hdr + 4, 4);
    std::memcpy(hdr + 8, "ILBM", 4);
    CHECK(write_all(PATH_W, hdr, 12), "write fixture header");
    CNC_IFF_W32_TD_Reset();
    int cpp_wfh = Open_File(PATH_W, WRITE);
    unsigned long cpp_seek = cpp_wfh >= 0 ? Seek_File(cpp_wfh, 0, SEEK_END) : 9999;
    char abc[3] = {'a', 'b', 'c'};
    char xy[2] = {'x', 'y'};
    if (cpp_wfh >= 0) {
        Write_Iff_Chunk(cpp_wfh, ID_BODY, abc, 3);
        Write_Iff_Chunk(cpp_wfh, ID_DATA, xy, 2);
        Write_Iff_Chunk(cpp_wfh, MAKE_ID('Z', 'Z', 'Z', 'Z'), abc, 0);
        Close_File(cpp_wfh);
    }
    unsigned char cpp_file[128];
    size_t cpp_fn = 0;
    bool ok_c = read_all(PATH_W, cpp_file, sizeof cpp_file, &cpp_fn);
    CHECK(write_all(PATH_W, hdr, 12), "rewrite fixture header for rs");
    cnc_iff_w32_td_reset();
    int rs_wfh = cnc_iff_w32_td_open_file(PATH_W, WRITE);
    unsigned long rs_seek = rs_wfh >= 0 ? cnc_iff_w32_td_seek_file(rs_wfh, 0, SEEK_END) : 9999;
    if (rs_wfh >= 0) {
        cnc_iff_w32_td_write_iff_chunk(rs_wfh, ID_BODY, abc, 3);
        cnc_iff_w32_td_write_iff_chunk(rs_wfh, ID_DATA, xy, 2);
        cnc_iff_w32_td_write_iff_chunk(rs_wfh, MAKE_ID('Z', 'Z', 'Z', 'Z'), abc, 0);
        cnc_iff_w32_td_close_file(rs_wfh);
    }
    unsigned char rs_file[128];
    size_t rs_fn = 0;
    bool ok_r = read_all(PATH_W, rs_file, sizeof rs_file, &rs_fn);
    std::snprintf(buf, sizeof buf, "write seek cpp=%lu rs=%lu lens cpp=%zu rs=%zu", cpp_seek, rs_seek, cpp_fn, rs_fn);
    CHECK(cpp_seek == 12 && rs_seek == 12 && ok_c && ok_r && cpp_fn == 34 && rs_fn == 34 && std::memcmp(cpp_file, rs_file, 34) == 0, buf);
    unsigned char want[34];
    size_t wn = 0;
    std::memcpy(want + wn, "FORM", 4); wn += 4;
    be32(want + wn, 26); wn += 4;
    std::memcpy(want + wn, "ILBM", 4); wn += 4;
    std::memcpy(want + wn, "BODY", 4); wn += 4;
    be32(want + wn, 3); wn += 4;
    std::memcpy(want + wn, "abc\0", 4); wn += 4;
    std::memcpy(want + wn, "DATA", 4); wn += 4;
    be32(want + wn, 2); wn += 4;
    std::memcpy(want + wn, "xy", 2); wn += 2;
    CHECK(ok_c && std::memcmp(cpp_file, want, 34) == 0, "cpp written bytes match shipped layout");
    std::remove(PATH_S);
    std::remove(PATH_W);
    std::remove("/tmp/cnc_iff_w32_td_bad.iff");
    std::printf("iff_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
