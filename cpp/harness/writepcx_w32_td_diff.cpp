// Differential test: TIBERIANDAWN/WIN32LIB/WRITEPCX.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/writepcx_w32_td -isystem cpp/win32shim \
//   cpp/harness/writepcx_w32_td_diff.cpp cpp/extracted/writepcx_w32_td/writepcx.cpp \
//   cpp/extracted/writepcx_w32_td/writepcxstub.cpp \
//   rust/target/release/libcnc_writepcx_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_writepcx_w32_td_diff
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include "writepcx_w32_td.h"
extern "C" {
int cnc_writepcx_w32_td_write_pcx_file(char *, GraphicViewPortClass *, unsigned char *);
void *cnc_writepcx_w32_td_new_viewport(void *, long, int, int, int, int, int);
void cnc_writepcx_w32_td_reset(void);
int cnc_writepcx_w32_td_memcopy_calls(void);
int cnc_writepcx_w32_td_open_calls(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static bool read_all(const char *path, unsigned char *data, size_t cap, size_t *out_n) {
    FILE *f = std::fopen(path, "rb");
    if (!f) return false;
    size_t r = std::fread(data, 1, cap, f);
    std::fclose(f);
    *out_n = r;
    return true;
}
int main() {
    char buf[512];
    static unsigned char pic[64];
    static const unsigned char row0[8] = {1, 1, 1, 2, 2, 3, 4, 4};
    static const unsigned char row2[8] = {0xC0, 0xC0, 1, 1, 1, 1, 1, 1};
    std::memset(pic, 0, sizeof pic);
    std::memcpy(pic + 13, row0, 8);
    std::memset(pic + 25, 0xAB, 8);
    std::memcpy(pic + 37, row2, 8);
    static unsigned char pal[768];
    for (int i = 0; i < 768; i++) pal[i] = (unsigned char)((i * 37) % 256);
    unsigned char pal_orig[768];
    std::memcpy(pal_orig, pal, sizeof pal);

    const char *path_cpp = "/tmp/cnc_writepcx_w32_td_cpp.pcx";
    const char *path_rs = "/tmp/cnc_writepcx_w32_td_rs.pcx";
    std::remove(path_cpp);
    std::remove(path_rs);

    CNC_WRITEPCX_W32_TD_Reset();
    GraphicViewPortClass cpp_vp(pic, 64, 8, 3, 1, 1, 4);
    int cpp_rc = Write_PCX_File((char *)path_cpp, cpp_vp, pal);
    int cpp_mc = CNC_WRITEPCX_W32_TD_MemCopyCalls();
    int cpp_oc = CNC_WRITEPCX_W32_TD_OpenCalls();

    cnc_writepcx_w32_td_reset();
    void *rs_vp = cnc_writepcx_w32_td_new_viewport(pic, 64, 8, 3, 1, 1, 4);
    int rs_rc = cnc_writepcx_w32_td_write_pcx_file((char *)path_rs, (GraphicViewPortClass *)rs_vp, pal);
    std::snprintf(buf, sizeof buf, "rc cpp=%d rs=%d mc cpp=%d rs=%d oc cpp=%d rs=%d", cpp_rc, rs_rc, cpp_mc, cnc_writepcx_w32_td_memcopy_calls(), cpp_oc, cnc_writepcx_w32_td_open_calls());
    CHECK(cpp_rc == 0 && rs_rc == 0 && cpp_mc == 1 && cnc_writepcx_w32_td_memcopy_calls() == 1 && cpp_oc == 1 && cnc_writepcx_w32_td_open_calls() == 1, buf);
    CHECK(std::memcmp(pal, pal_orig, sizeof pal) == 0, "caller palette unchanged both");

    static unsigned char cpp_bytes[2048], rs_bytes[2048];
    size_t cpp_n = 0, rs_n = 0;
    bool ok_c = read_all(path_cpp, cpp_bytes, sizeof cpp_bytes, &cpp_n);
    bool ok_r = read_all(path_rs, rs_bytes, sizeof rs_bytes, &rs_n);
    std::snprintf(buf, sizeof buf, "file lens cpp=%zu rs=%zu want=%zu", cpp_n, rs_n, (size_t)(128 + 13 + 1 + 768));
    CHECK(ok_c && ok_r && cpp_n == 128 + 13 + 1 + 768 && rs_n == cpp_n, buf);
    CHECK(ok_c && ok_r && std::memcmp(cpp_bytes, rs_bytes, cpp_n) == 0, "pcx files byte-identical");
    if (ok_c) {
        short w = *(short *)(cpp_bytes + 8), h = *(short *)(cpp_bytes + 10);
        short bpl = *(short *)(cpp_bytes + 66);
        std::snprintf(buf, sizeof buf, "cpp header id=%d w=%d h=%d bpl=%d planes=%d", (int)cpp_bytes[0], (int)w, (int)h, (int)bpl, (int)cpp_bytes[65]);
        CHECK(cpp_bytes[0] == 10 && cpp_bytes[1] == 5 && cpp_bytes[2] == 1 && cpp_bytes[3] == 8 && w == 7 && h == 2 && bpl == 8 && cpp_bytes[65] == 1, buf);
        static const unsigned char expect_scan[13] = {0xC3, 1, 0xC2, 2, 3, 0xC2, 4, 0xC8, 0xAB, 0xC2, 0xC0, 0xC6, 1};
        CHECK(std::memcmp(cpp_bytes + 128, expect_scan, 13) == 0, "cpp scanline RLE bytes");
        CHECK(cpp_bytes[141] == 0x0C, "cpp palette marker 0x0C");
        bool pal_ok = true;
        for (int i = 0; i < 768; i++) pal_ok = pal_ok && cpp_bytes[142 + i] == (unsigned char)(pal_orig[i] << 2);
        CHECK(pal_ok, "cpp shifted palette bytes");
    }

    // Open failure: returns FALSE (0) like success, creates nothing.
    CNC_WRITEPCX_W32_TD_Reset();
    GraphicViewPortClass fail_vp(pic, 64, 8, 3, 1, 1, 4);
    int cpp_fail_rc = Write_PCX_File((char *)"/nonexistent-dir-cnc-writepcx/x.pcx", fail_vp, pal);
    cnc_writepcx_w32_td_reset();
    void *rs_fail_vp = cnc_writepcx_w32_td_new_viewport(pic, 64, 8, 3, 1, 1, 4);
    int rs_fail_rc = cnc_writepcx_w32_td_write_pcx_file((char *)"/nonexistent-dir-cnc-writepcx/x.pcx", (GraphicViewPortClass *)rs_fail_vp, pal);
    std::snprintf(buf, sizeof buf, "open-fail cpp_rc=%d rs_rc=%d cpp_mc=%d rs_mc=%d", cpp_fail_rc, rs_fail_rc, CNC_WRITEPCX_W32_TD_MemCopyCalls(), cnc_writepcx_w32_td_memcopy_calls());
    CHECK(cpp_fail_rc == 0 && rs_fail_rc == 0 && CNC_WRITEPCX_W32_TD_MemCopyCalls() == 0 && cnc_writepcx_w32_td_memcopy_calls() == 0, buf);
    std::remove(path_cpp);
    std::remove(path_rs);
    std::printf("writepcx_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
