// Differential test: TIBERIANDAWN/WIN32LIB/ICONSET.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/iconset_w32_td -isystem cpp/win32shim \
//   cpp/harness/iconset_w32_td_diff.cpp cpp/extracted/iconset_w32_td/iconset.cpp \
//   cpp/extracted/iconset_w32_td/iconsetstub.cpp \
//   rust/target/release/libcnc_iconset_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_iconset_w32_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <cstdlib>
#include "iconset_w32_td.h"
extern "C" {
void *cnc_iconset_w32_td_load_icon_set(char const *, void *, long);
void cnc_iconset_w32_td_free_icon_set(void const *);
long cnc_iconset_w32_td_size(void const *);
int cnc_iconset_w32_td_width(void const *);
int cnc_iconset_w32_td_height(void const *);
void *cnc_iconset_w32_td_icondata(void const *);
void *cnc_iconset_w32_td_trans(void const *);
int cnc_iconset_w32_td_count(void const *);
void *cnc_iconset_w32_td_map(void const *);
int cnc_iconset_w32_td_misc(void);
void cnc_iconset_w32_td_reset(void);
}
extern int Misc;
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static const char *PATH_MAP = "/tmp/cnc_iconset_w32_td_map.iff";
static const char *PATH_NOMAP = "/tmp/cnc_iconset_w32_td_nomap.iff";
static void be32(unsigned char *p, unsigned long v) {
    p[0] = (unsigned char)(v >> 24); p[1] = (unsigned char)(v >> 16);
    p[2] = (unsigned char)(v >> 8); p[3] = (unsigned char)v;
}
// Host-width fixture (see parity.rs): 8-byte type field + pad chunk at 12.
static size_t build_iconset(unsigned char *b, bool with_map) {
    size_t n = 0;
    std::memcpy(b + n, "FORM", 4); n += 4;
    be32(b + n, 0); n += 4;
    std::memcpy(b + n, "ICON\0\0\0\0", 8); n += 8;
    be32(b + n, 4); n += 4;
    std::memcpy(b + n, "SINF", 4); n += 4;
    std::memcpy(b + n, "SINF", 4); n += 4;
    be32(b + n, 4); n += 4;
    b[n++] = 2; b[n++] = 3; b[n++] = 0; b[n++] = 1;
    std::memcpy(b + n, "SSET", 4); n += 4;
    be32(b + n, 96); n += 4;
    for (int i = 0; i < 96; i++) b[n++] = (unsigned char)(i % 251);
    std::memcpy(b + n, "TRNS", 4); n += 4;
    be32(b + n, 4); n += 4;
    b[n++] = 1; b[n++] = 0; b[n++] = 1; b[n++] = 0;
    if (with_map) {
        std::memcpy(b + n, "MAP ", 4); n += 4;
        be32(b + n, 5); n += 4;
        b[n++] = 10; b[n++] = 20; b[n++] = 30; b[n++] = 40; b[n++] = 50;
        b[n++] = 0;
    }
    be32(b + 4, (unsigned long)(n - 8));
    return n;
}
static bool write_all(const char *path, const unsigned char *data, size_t n) {
    FILE *f = std::fopen(path, "wb");
    if (!f) return false;
    size_t w = std::fwrite(data, 1, n, f);
    std::fclose(f);
    return w == n;
}
int main() {
    char buf[640];
    const size_t H = sizeof(IControl_Type);
    unsigned char filebuf[256];
    size_t fn1 = build_iconset(filebuf, true);
    CHECK(write_all(PATH_MAP, filebuf, fn1), "map fixture written");
    size_t fn2 = build_iconset(filebuf, false);
    CHECK(write_all(PATH_NOMAP, filebuf, fn2), "nomap fixture written");

    // Allocating load with map, both sides.
    CNC_ICONSET_W32_TD_Reset();
    void *cpp_base = Load_Icon_Set(PATH_MAP, nullptr, 0);
    int cpp_misc = Misc;
    long cpp_size = cpp_base ? Get_Icon_Set_Size(cpp_base) : -1;
    int cpp_w = cpp_base ? Get_Icon_Set_Width(cpp_base) : -1;
    int cpp_h = cpp_base ? Get_Icon_Set_Height(cpp_base) : -1;
    int cpp_count = cpp_base ? Get_Icon_Set_Count(cpp_base) : -1;
    uintptr_t cpp_icon_diff = cpp_base ? (uintptr_t)Get_Icon_Set_Icondata(cpp_base) - (uintptr_t)cpp_base : 0;
    uintptr_t cpp_map_diff = cpp_base ? (uintptr_t)Get_Icon_Set_Map(cpp_base) - (uintptr_t)cpp_base : 0;
    uintptr_t cpp_trans_diff = cpp_base ? (uintptr_t)Get_Icon_Set_Trans(cpp_base) - (uintptr_t)cpp_base : 0;
    bool cpp_data = false;
    if (cpp_base) {
        unsigned char *p = (unsigned char *)cpp_base;
        cpp_data = p[H] == 0 && p[H + 1] == 1 && p[H + 95] == 95;
        cpp_data = cpp_data && p[H + 96] == 10 && p[H + 100] == 50;
        cpp_data = cpp_data && p[H + 101] == 1 && p[H + 104] == 0;
    }

    cnc_iconset_w32_td_reset();
    void *rs_base = cnc_iconset_w32_td_load_icon_set(PATH_MAP, nullptr, 0);
    int rs_misc = cnc_iconset_w32_td_misc();
    long rs_size = rs_base ? cnc_iconset_w32_td_size(rs_base) : -1;
    int rs_w = rs_base ? cnc_iconset_w32_td_width(rs_base) : -1;
    int rs_h = rs_base ? cnc_iconset_w32_td_height(rs_base) : -1;
    int rs_count = rs_base ? cnc_iconset_w32_td_count(rs_base) : -1;
    uintptr_t rs_icon_diff = rs_base ? (uintptr_t)cnc_iconset_w32_td_icondata(rs_base) - (uintptr_t)rs_base : 0;
    uintptr_t rs_map_diff = rs_base ? (uintptr_t)cnc_iconset_w32_td_map(rs_base) - (uintptr_t)rs_base : 0;
    uintptr_t rs_trans_diff = rs_base ? (uintptr_t)cnc_iconset_w32_td_trans(rs_base) - (uintptr_t)rs_base : 0;
    bool rs_data = false;
    if (rs_base) {
        unsigned char *p = (unsigned char *)rs_base;
        rs_data = p[H] == 0 && p[H + 1] == 1 && p[H + 95] == 95;
        rs_data = rs_data && p[H + 96] == 10 && p[H + 100] == 50;
        rs_data = rs_data && p[H + 101] == 1 && p[H + 104] == 0;
    }
    std::snprintf(buf, sizeof buf, "alloc-map cpp(misc=%d size=%ld w=%d h=%d count=%d) rs(misc=%d size=%ld w=%d h=%d count=%d) H=%zu", cpp_misc, cpp_size, cpp_w, cpp_h, cpp_count, rs_misc, rs_size, rs_w, rs_h, rs_count, H);
    CHECK(cpp_base != nullptr && rs_base != nullptr, buf);
    CHECK(cpp_misc == (int)(H + 105) && rs_misc == cpp_misc && cpp_size == (long)(H + 105) && rs_size == cpp_size, buf);
    CHECK(cpp_w == 16 && cpp_h == 24 && rs_w == 16 && rs_h == 24 && cpp_count == 5 && rs_count == 5, buf);
    CHECK(cpp_data && rs_data, "icon/map/trans data placements both");
    std::snprintf(buf, sizeof buf, "getter diffs cpp(icon=%zu map=%zu trans=%zu) rs(icon=%zu map=%zu trans=%zu) bases cpp=%p rs=%p", (size_t)cpp_icon_diff, (size_t)cpp_map_diff, (size_t)cpp_trans_diff, (size_t)rs_icon_diff, (size_t)rs_map_diff, (size_t)rs_trans_diff, cpp_base, rs_base);
    CHECK(cpp_trans_diff == H + 101 && rs_trans_diff == H + 101, buf);
    CHECK(cpp_icon_diff == (uintptr_t)cpp_base + H && rs_icon_diff == (uintptr_t)rs_base + H, buf);
    CHECK(cpp_map_diff == (uintptr_t)cpp_base + H + 96 && rs_map_diff == (uintptr_t)rs_base + H + 96, buf);
    if (cpp_base) Free_Icon_Set(cpp_base);
    if (rs_base) cnc_iconset_w32_td_free_icon_set(rs_base);
    CHECK(true, "Free_Icon_Set allocated both survived");

    // No-map variant: count from bytespericon.
    CNC_ICONSET_W32_TD_Reset();
    void *cpp_base2 = Load_Icon_Set(PATH_NOMAP, nullptr, 0);
    int cpp_count2 = cpp_base2 ? Get_Icon_Set_Count(cpp_base2) : -1;
    long cpp_size2 = cpp_base2 ? Get_Icon_Set_Size(cpp_base2) : -1;
    cnc_iconset_w32_td_reset();
    void *rs_base2 = cnc_iconset_w32_td_load_icon_set(PATH_NOMAP, nullptr, 0);
    int rs_count2 = rs_base2 ? cnc_iconset_w32_td_count(rs_base2) : -1;
    long rs_size2 = rs_base2 ? cnc_iconset_w32_td_size(rs_base2) : -1;
    std::snprintf(buf, sizeof buf, "nomap cpp(count=%d size=%ld) rs(count=%d size=%ld)", cpp_count2, cpp_size2, rs_count2, rs_size2);
    CHECK(cpp_base2 != nullptr && rs_base2 != nullptr && cpp_count2 == 2 && rs_count2 == 2 && cpp_size2 == (long)(H + 100) && rs_size2 == cpp_size2, buf);
    if (cpp_base2) Free_Icon_Set(cpp_base2);
    if (rs_base2) cnc_iconset_w32_td_free_icon_set(rs_base2);

    // User buffer both sides + free no-op.
    static unsigned char cpp_user[4096];
    static unsigned char rs_user[4096];
    std::memset(cpp_user, 0, sizeof cpp_user);
    std::memset(rs_user, 0, sizeof rs_user);
    CNC_ICONSET_W32_TD_Reset();
    void *cpp_ub = Load_Icon_Set(PATH_MAP, cpp_user, 4096);
    cnc_iconset_w32_td_reset();
    void *rs_ub = cnc_iconset_w32_td_load_icon_set(PATH_MAP, rs_user, 4096);
    CHECK(cpp_ub == cpp_user && rs_ub == rs_user, "user buffer bases both");
    CHECK(((IControl_Type *)cpp_user)->Allocated == 0 && ((IControl_Type *)rs_user)->Allocated == 0, "user Allocated==0 both");
    CHECK(Get_Icon_Set_Size(cpp_user) == 4096 && cnc_iconset_w32_td_size(rs_user) == 4096, "user Size keeps caller buffsize both (shipped quirk)");
    CHECK(std::memcmp(cpp_user + H, rs_user + H, 105) == 0, "user data placements equal");
    Free_Icon_Set(cpp_user);
    cnc_iconset_w32_td_free_icon_set(rs_user);
    CHECK(cpp_user[H + 1] == 1 && rs_user[H + 1] == 1, "user buffers survive Free_Icon_Set");

    // Too-small buffer, missing file.
    static unsigned char small[100];
    CHECK(Load_Icon_Set(PATH_MAP, small, 100) == nullptr, "cpp too-small null");
    CHECK(cnc_iconset_w32_td_load_icon_set(PATH_MAP, small, 100) == nullptr, "rs too-small null");
    std::remove("/tmp/cnc_iconset_w32_td_missing.iff");
    CHECK(Load_Icon_Set("/tmp/cnc_iconset_w32_td_missing.iff", nullptr, 0) == nullptr, "cpp missing null");
    CHECK(cnc_iconset_w32_td_load_icon_set("/tmp/cnc_iconset_w32_td_missing.iff", nullptr, 0) == nullptr, "rs missing null");

    // NULL getters (Count excluded: shipped uninitialized on NULL).
    CHECK(Get_Icon_Set_Size(nullptr) == 0 && Get_Icon_Set_Width(nullptr) == 0 && Get_Icon_Set_Height(nullptr) == 0, "cpp null getters zero");
    CHECK(cnc_iconset_w32_td_size(nullptr) == 0 && cnc_iconset_w32_td_width(nullptr) == 0 && cnc_iconset_w32_td_height(nullptr) == 0, "rs null getters zero");
    CHECK(Get_Icon_Set_Icondata(nullptr) == nullptr && Get_Icon_Set_Map(nullptr) == nullptr && Get_Icon_Set_Trans(nullptr) == nullptr, "cpp null ptr getters");
    CHECK(cnc_iconset_w32_td_icondata(nullptr) == nullptr && cnc_iconset_w32_td_map(nullptr) == nullptr && cnc_iconset_w32_td_trans(nullptr) == nullptr, "rs null ptr getters");
    Free_Icon_Set(nullptr);
    cnc_iconset_w32_td_free_icon_set(nullptr);
    std::remove(PATH_MAP);
    std::remove(PATH_NOMAP);
    std::printf("iconset_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
