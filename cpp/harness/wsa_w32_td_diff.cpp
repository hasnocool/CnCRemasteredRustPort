// Differential test: TIBERIANDAWN/WIN32LIB/WSA.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/wsa_w32_td -isystem cpp/win32shim \
//   cpp/harness/wsa_w32_td_diff.cpp cpp/extracted/wsa_w32_td/wsa.cpp \
//   cpp/extracted/wsa_w32_td/wsastub.cpp \
//   rust/target/release/libcnc_wsa_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_wsa_w32_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include "wsa_w32_td.h"
extern "C" {
void *cnc_wsa_w32_td_open_animation(char const *, char *, long, unsigned int, unsigned char *);
void cnc_wsa_w32_td_close_animation(void *);
int cnc_wsa_w32_td_animate_frame(void *, void *, int, int, int, int, void *, void *);
int cnc_wsa_w32_td_frame_count(void *);
int cnc_wsa_w32_td_anim_x(void const *);
int cnc_wsa_w32_td_anim_y(void const *);
int cnc_wsa_w32_td_anim_width(void const *);
int cnc_wsa_w32_td_anim_height(void const *);
int cnc_wsa_w32_td_anim_palette(void const *);
unsigned long cnc_wsa_w32_td_anim_size(void const *);
void cnc_wsa_w32_td_reset(void);
void cnc_wsa_w32_td_set_file(char const *, void const *, long);
void cnc_wsa_w32_td_set_ram_free(long);
void cnc_wsa_w32_td_set_frame_pixels(long);
int cnc_wsa_w32_td_alloc_count(void);
int cnc_wsa_w32_td_free_count(void);
unsigned long cnc_wsa_w32_td_last_alloc_size(void);
int cnc_wsa_w32_td_open_count(void);
int cnc_wsa_w32_td_close_count(void);
int cnc_wsa_w32_td_lcw_count(void);
int cnc_wsa_w32_td_xor_count(void);
int cnc_wsa_w32_td_xor_page_count(void);
int cnc_wsa_w32_td_last_xor_copy(void);
int cnc_wsa_w32_td_buffer_to_page_count(void);
int cnc_wsa_w32_td_lock_count(void);
int cnc_wsa_w32_td_unlock_count(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)

// Geometry: SysAnimHeaderType 64, delta 1032, sys_largest 968, frame0 968
// bytes at file+32, frame1 32 bytes at file+1000, file length 1032.
static unsigned char file_buf[2048];
static unsigned char frame0_data[968];
static unsigned char frame1_data[32];
static int file_len = 0;

static void put16(int at, unsigned v) { file_buf[at] = v & 0xFF; file_buf[at + 1] = (v >> 8) & 0xFF; }
static void put32(int at, uint32_t v) { std::memcpy(file_buf + at, &v, 4); }

static void make_file(int palette) {
    std::memset(file_buf, 0, sizeof(file_buf));
    std::memset(frame0_data, 0, sizeof(frame0_data));
    std::memset(frame1_data, 0, sizeof(frame1_data));
    for (int i = 16; i < 968; i++) frame0_data[i] = (unsigned char)(0xA0 + (i % 16));
    for (int i = 8; i < 32; i++) frame1_data[i] = (unsigned char)(0x30 + i);
    uint64_t off4 = 1032;
    std::memcpy(frame1_data, &off4, 8);
    if (!palette) {
        uint32_t o = 1032;
        std::memcpy(frame0_data, &o, 4);
        std::memcpy(frame0_data + 8, &o, 4);
        file_len = 1032;
    } else {
        std::memset(frame0_data, 0xAB, 16);
        file_len = 800 + 968 + 32;
    }
    put16(0, 2); put16(2, 3); put16(4, 4); put16(6, 4); put16(8, 2); put16(10, 1022);
    put16(12, palette ? 1 : 0);
    put32(16, 32); put32(24, 1000); put32(32, 1032); put32(40, 1032);
    if (palette) std::memset(file_buf + 32, 0xAB, 816 - 32);
    int f0at = palette ? 800 : 32;
    std::memcpy(file_buf + f0at, frame0_data, 968);
    std::memcpy(file_buf + f0at + 968, frame1_data, 32);
}

static unsigned char user_buf[65536];
static unsigned char page_buf[4096];
static unsigned char pal_buf[768];

static void setup_view(GraphicViewPortClass &view) {
    view.Offset = (long)page_buf;
    view.Width = 16;
    view.Height = 16;
    view.XAdd = 4;
    view.Pitch = 0;
}

int main() {
    char buf[512];
    unsigned char expect8[8];
    for (int i = 0; i < 8; i++) expect8[i] = frame0_data[i] ^ frame1_data[i];

    // ---- C++ side: sys-alloc resident open/getters/close ----
    make_file(0);
    CNC_WSA_W32_TD_Reset();
    CNC_WSA_W32_TD_SetFile("test.wsa", file_buf, file_len);
    void *h = Open_Animation("test.wsa", NULL, 0, WSA_OPEN_FROM_MEM, NULL);
    std::snprintf(buf, sizeof buf, "cpp sys open alloc=%d size=%lu open=%d close=%d lcw=%d", CNC_WSA_W32_TD_AllocCount(), CNC_WSA_W32_TD_LastAllocSize(), CNC_WSA_W32_TD_OpenCount(), CNC_WSA_W32_TD_CloseCount(), CNC_WSA_W32_TD_LCWCount());
    CHECK(h != NULL && CNC_WSA_W32_TD_AllocCount() == 1 && CNC_WSA_W32_TD_LastAllocSize() == 1088 && CNC_WSA_W32_TD_OpenCount() == 1 && CNC_WSA_W32_TD_CloseCount() == 1 && CNC_WSA_W32_TD_LCWCount() == 1, buf);
    CHECK(Get_Animation_Frame_Count(h) == 2 && Get_Animation_X(h) == 3 && Get_Animation_Y(h) == 4 && Get_Animation_Width(h) == 4 && Get_Animation_Height(h) == 2 && Get_Animation_Palette(h) == 0 && Get_Animation_Size(h) == 1088, "cpp getters");
    Close_Animation(h);
    CHECK(CNC_WSA_W32_TD_FreeCount() == 1, "cpp close frees sys buffer");

    // ---- C++ side: small buffer / no RAM ----
    CNC_WSA_W32_TD_Reset();
    CNC_WSA_W32_TD_SetFile("test.wsa", file_buf, file_len);
    std::memset(user_buf, 0, sizeof(user_buf));
    CHECK(Open_Animation("test.wsa", (char *)user_buf, 100, WSA_OPEN_FROM_MEM, NULL) == NULL && CNC_WSA_W32_TD_AllocCount() == 0 && CNC_WSA_W32_TD_CloseCount() == 1, "cpp small user buffer fails");
    CNC_WSA_W32_TD_Reset();
    CNC_WSA_W32_TD_SetFile("test.wsa", file_buf, file_len);
    CNC_WSA_W32_TD_SetRamFree(0);
    CHECK(Open_Animation("test.wsa", NULL, 0, WSA_OPEN_FROM_MEM, NULL) == NULL && CNC_WSA_W32_TD_AllocCount() == 0 && CNC_WSA_W32_TD_CloseCount() == 1, "cpp no RAM fails");

    // ---- C++ side: animate target-in-buffer resident ----
    CNC_WSA_W32_TD_Reset();
    CNC_WSA_W32_TD_SetFile("test.wsa", file_buf, file_len);
    std::memset(user_buf, 0, sizeof(user_buf));
    std::memset(page_buf, 0, sizeof(page_buf));
    h = Open_Animation("test.wsa", (char *)user_buf, 65536, WSA_OPEN_FROM_MEM, NULL);
    CHECK(h == user_buf && Get_Animation_Size(h) == 1088, "cpp user resident open");
    CNC_WSA_W32_TD_SetFramePixels(8);
    GraphicViewPortClass view;
    setup_view(view);
    CHECK(Animate_Frame(h, view, 0, 0, 0, WSA_NORMAL, NULL, NULL) == TRUE, "cpp animate 0");
    std::snprintf(buf, sizeof buf, "cpp anim0 xor=%d btp=%d lock=%d unlock=%d", CNC_WSA_W32_TD_XorCount(), CNC_WSA_W32_TD_BufferToPageCount(), CNC_WSA_W32_TD_LockCount(), CNC_WSA_W32_TD_UnlockCount());
    CHECK(CNC_WSA_W32_TD_XorCount() == 1 && CNC_WSA_W32_TD_BufferToPageCount() == 1 && CNC_WSA_W32_TD_LockCount() == 2 && CNC_WSA_W32_TD_UnlockCount() == 2, buf);
    CHECK(std::memcmp(page_buf + 83, frame0_data, 4) == 0 && std::memcmp(page_buf + 103, frame0_data + 4, 4) == 0, "cpp anim0 page bytes");
    CHECK(Animate_Frame(h, view, 1, 0, 0, WSA_NORMAL, NULL, NULL) == TRUE, "cpp animate 1");
    CHECK(CNC_WSA_W32_TD_XorCount() == 2 && CNC_WSA_W32_TD_LCWCount() == 2, "cpp anim1 counts");
    CHECK(std::memcmp(page_buf + 83, expect8, 4) == 0, "cpp anim1 page = frame0^frame1");
    CHECK(Animate_Frame(h, view, 0, 0, 0, WSA_NORMAL, NULL, NULL) == TRUE, "cpp animate back to 0");
    CHECK(std::memcmp(page_buf + 83, frame0_data, 4) == 0, "cpp anim back page = frame0");
    int locks = CNC_WSA_W32_TD_LockCount();
    CHECK(Animate_Frame(h, view, 2, 0, 0, WSA_NORMAL, NULL, NULL) == FALSE && CNC_WSA_W32_TD_LockCount() == locks, "cpp anim out of range");
    Close_Animation(h);
    CHECK(CNC_WSA_W32_TD_FreeCount() == 0, "cpp user buffer not freed");

    // ---- C++ side: animate direct to page ----
    CNC_WSA_W32_TD_Reset();
    CNC_WSA_W32_TD_SetFile("test.wsa", file_buf, file_len);
    std::memset(user_buf, 0, sizeof(user_buf));
    std::memset(page_buf, 0, sizeof(page_buf));
    h = Open_Animation("test.wsa", (char *)user_buf, 65536, WSA_OPEN_DIRECT, NULL);
    CHECK(h != NULL && Get_Animation_Size(h) == 1080, "cpp direct open");
    CNC_WSA_W32_TD_SetFramePixels(8);
    setup_view(view);
    CHECK(Animate_Frame(h, view, 0, 1, 1, WSA_NORMAL, NULL, NULL) == TRUE, "cpp direct anim0");
    CHECK(CNC_WSA_W32_TD_XorPageCount() == 1 && CNC_WSA_W32_TD_LastXorCopy() == 1 && std::memcmp(page_buf + 104, frame0_data, 8) == 0, "cpp direct anim0 copy");
    CHECK(Animate_Frame(h, view, 1, 1, 1, WSA_NORMAL, NULL, NULL) == TRUE, "cpp direct anim1");
    CHECK(CNC_WSA_W32_TD_XorPageCount() == 2 && CNC_WSA_W32_TD_LastXorCopy() == 0 && std::memcmp(page_buf + 104, expect8, 8) == 0, "cpp direct anim1 xor");
    Close_Animation(h);

    // ---- C++ side: disk based ----
    CNC_WSA_W32_TD_Reset();
    CNC_WSA_W32_TD_SetFile("test.wsa", file_buf, file_len);
    std::memset(user_buf, 0, sizeof(user_buf));
    std::memset(page_buf, 0, sizeof(page_buf));
    h = Open_Animation("test.wsa", (char *)user_buf, 65536, WSA_OPEN_FROM_DISK, NULL);
    CHECK(h != NULL && Get_Animation_Size(h) == 1040 && CNC_WSA_W32_TD_CloseCount() == 0, "cpp disk open keeps file");
    CNC_WSA_W32_TD_SetFramePixels(8);
    setup_view(view);
    CHECK(Animate_Frame(h, view, 0, 0, 0, WSA_NORMAL, NULL, NULL) == TRUE && std::memcmp(page_buf + 83, frame0_data, 4) == 0, "cpp disk anim0");
    CHECK(Animate_Frame(h, view, 1, 0, 0, WSA_NORMAL, NULL, NULL) == TRUE, "cpp disk anim1 returns true");
    CHECK(CNC_WSA_W32_TD_XorCount() == 1 && CNC_WSA_W32_TD_LCWCount() == 1 && std::memcmp(page_buf + 83, frame0_data, 4) == 0, "cpp disk anim1 delta fetch fails on 64-bit sliding offsets");
    Close_Animation(h);
    CHECK(CNC_WSA_W32_TD_CloseCount() == 1 && CNC_WSA_W32_TD_FreeCount() == 0, "cpp disk close closes file");

    // ---- C++ side: palette ----
    make_file(1);
    CNC_WSA_W32_TD_Reset();
    CNC_WSA_W32_TD_SetFile("test.wsa", file_buf, file_len);
    std::memset(pal_buf, 0, sizeof(pal_buf));
    h = Open_Animation("test.wsa", NULL, 0, WSA_OPEN_FROM_MEM, pal_buf);
    int pal_ok = 1;
    for (int i = 0; i < 768; i++) if (pal_buf[i] != 0xAB) pal_ok = 0;
    CHECK(h != NULL && pal_ok && Get_Animation_Palette(h) == 256, "cpp palette read");
    Close_Animation(h);
    CHECK(CNC_WSA_W32_TD_FreeCount() == 1, "cpp palette close frees");

    // ---- C++ side: null getters ----
    CHECK(Get_Animation_Frame_Count(NULL) == 0 && Get_Animation_X(NULL) == 0 && Get_Animation_Y(NULL) == 0 && Get_Animation_Width(NULL) == 0 && Get_Animation_Height(NULL) == 0 && Get_Animation_Palette(NULL) == 0 && Get_Animation_Size(NULL) == 0, "cpp null getters");

    // ================= Rust side =================
    make_file(0);
    cnc_wsa_w32_td_reset();
    cnc_wsa_w32_td_set_file("test.wsa", file_buf, file_len);
    h = cnc_wsa_w32_td_open_animation("test.wsa", NULL, 0, 0, NULL);
    std::snprintf(buf, sizeof buf, "rs sys open alloc=%d size=%lu open=%d close=%d lcw=%d", cnc_wsa_w32_td_alloc_count(), cnc_wsa_w32_td_last_alloc_size(), cnc_wsa_w32_td_open_count(), cnc_wsa_w32_td_close_count(), cnc_wsa_w32_td_lcw_count());
    CHECK(h != NULL && cnc_wsa_w32_td_alloc_count() == 1 && cnc_wsa_w32_td_last_alloc_size() == 1088 && cnc_wsa_w32_td_open_count() == 1 && cnc_wsa_w32_td_close_count() == 1 && cnc_wsa_w32_td_lcw_count() == 1, buf);
    CHECK(cnc_wsa_w32_td_frame_count(h) == 2 && cnc_wsa_w32_td_anim_x(h) == 3 && cnc_wsa_w32_td_anim_y(h) == 4 && cnc_wsa_w32_td_anim_width(h) == 4 && cnc_wsa_w32_td_anim_height(h) == 2 && cnc_wsa_w32_td_anim_palette(h) == 0 && cnc_wsa_w32_td_anim_size(h) == 1088, "rs getters");
    cnc_wsa_w32_td_close_animation(h);
    CHECK(cnc_wsa_w32_td_free_count() == 1, "rs close frees sys buffer");

    cnc_wsa_w32_td_reset();
    cnc_wsa_w32_td_set_file("test.wsa", file_buf, file_len);
    std::memset(user_buf, 0, sizeof(user_buf));
    CHECK(cnc_wsa_w32_td_open_animation("test.wsa", (char *)user_buf, 100, 0, NULL) == NULL && cnc_wsa_w32_td_alloc_count() == 0 && cnc_wsa_w32_td_close_count() == 1, "rs small user buffer fails");
    cnc_wsa_w32_td_reset();
    cnc_wsa_w32_td_set_file("test.wsa", file_buf, file_len);
    cnc_wsa_w32_td_set_ram_free(0);
    CHECK(cnc_wsa_w32_td_open_animation("test.wsa", NULL, 0, 0, NULL) == NULL && cnc_wsa_w32_td_alloc_count() == 0 && cnc_wsa_w32_td_close_count() == 1, "rs no RAM fails");

    cnc_wsa_w32_td_reset();
    cnc_wsa_w32_td_set_file("test.wsa", file_buf, file_len);
    std::memset(user_buf, 0, sizeof(user_buf));
    std::memset(page_buf, 0, sizeof(page_buf));
    h = cnc_wsa_w32_td_open_animation("test.wsa", (char *)user_buf, 65536, 0, NULL);
    CHECK(h == user_buf && cnc_wsa_w32_td_anim_size(h) == 1088, "rs user resident open");
    cnc_wsa_w32_td_set_frame_pixels(8);
    setup_view(view);
    CHECK(cnc_wsa_w32_td_animate_frame(h, &view, 0, 0, 0, 0, NULL, NULL) == 1, "rs animate 0");
    std::snprintf(buf, sizeof buf, "rs anim0 xor=%d btp=%d lock=%d unlock=%d", cnc_wsa_w32_td_xor_count(), cnc_wsa_w32_td_buffer_to_page_count(), cnc_wsa_w32_td_lock_count(), cnc_wsa_w32_td_unlock_count());
    CHECK(cnc_wsa_w32_td_xor_count() == 1 && cnc_wsa_w32_td_buffer_to_page_count() == 1 && cnc_wsa_w32_td_lock_count() == 2 && cnc_wsa_w32_td_unlock_count() == 2, buf);
    CHECK(std::memcmp(page_buf + 83, frame0_data, 4) == 0 && std::memcmp(page_buf + 103, frame0_data + 4, 4) == 0, "rs anim0 page bytes");
    CHECK(cnc_wsa_w32_td_animate_frame(h, &view, 1, 0, 0, 0, NULL, NULL) == 1, "rs animate 1");
    CHECK(cnc_wsa_w32_td_xor_count() == 2 && cnc_wsa_w32_td_lcw_count() == 2, "rs anim1 counts");
    CHECK(std::memcmp(page_buf + 83, expect8, 4) == 0, "rs anim1 page = frame0^frame1");
    CHECK(cnc_wsa_w32_td_animate_frame(h, &view, 0, 0, 0, 0, NULL, NULL) == 1, "rs animate back to 0");
    CHECK(std::memcmp(page_buf + 83, frame0_data, 4) == 0, "rs anim back page = frame0");
    locks = cnc_wsa_w32_td_lock_count();
    CHECK(cnc_wsa_w32_td_animate_frame(h, &view, 2, 0, 0, 0, NULL, NULL) == 0 && cnc_wsa_w32_td_lock_count() == locks, "rs anim out of range");
    cnc_wsa_w32_td_close_animation(h);
    CHECK(cnc_wsa_w32_td_free_count() == 0, "rs user buffer not freed");

    cnc_wsa_w32_td_reset();
    cnc_wsa_w32_td_set_file("test.wsa", file_buf, file_len);
    std::memset(user_buf, 0, sizeof(user_buf));
    std::memset(page_buf, 0, sizeof(page_buf));
    h = cnc_wsa_w32_td_open_animation("test.wsa", (char *)user_buf, 65536, 2, NULL);
    CHECK(h != NULL && cnc_wsa_w32_td_anim_size(h) == 1080, "rs direct open");
    cnc_wsa_w32_td_set_frame_pixels(8);
    setup_view(view);
    CHECK(cnc_wsa_w32_td_animate_frame(h, &view, 0, 1, 1, 0, NULL, NULL) == 1, "rs direct anim0");
    CHECK(cnc_wsa_w32_td_xor_page_count() == 1 && cnc_wsa_w32_td_last_xor_copy() == 1 && std::memcmp(page_buf + 104, frame0_data, 8) == 0, "rs direct anim0 copy");
    CHECK(cnc_wsa_w32_td_animate_frame(h, &view, 1, 1, 1, 0, NULL, NULL) == 1, "rs direct anim1");
    CHECK(cnc_wsa_w32_td_xor_page_count() == 2 && cnc_wsa_w32_td_last_xor_copy() == 0 && std::memcmp(page_buf + 104, expect8, 8) == 0, "rs direct anim1 xor");
    cnc_wsa_w32_td_close_animation(h);

    cnc_wsa_w32_td_reset();
    cnc_wsa_w32_td_set_file("test.wsa", file_buf, file_len);
    std::memset(user_buf, 0, sizeof(user_buf));
    std::memset(page_buf, 0, sizeof(page_buf));
    h = cnc_wsa_w32_td_open_animation("test.wsa", (char *)user_buf, 65536, 1, NULL);
    CHECK(h != NULL && cnc_wsa_w32_td_anim_size(h) == 1040 && cnc_wsa_w32_td_close_count() == 0, "rs disk open keeps file");
    cnc_wsa_w32_td_set_frame_pixels(8);
    setup_view(view);
    CHECK(cnc_wsa_w32_td_animate_frame(h, &view, 0, 0, 0, 0, NULL, NULL) == 1 && std::memcmp(page_buf + 83, frame0_data, 4) == 0, "rs disk anim0");
    CHECK(cnc_wsa_w32_td_animate_frame(h, &view, 1, 0, 0, 0, NULL, NULL) == 1, "rs disk anim1 returns true");
    CHECK(cnc_wsa_w32_td_xor_count() == 1 && cnc_wsa_w32_td_lcw_count() == 1 && std::memcmp(page_buf + 83, frame0_data, 4) == 0, "rs disk anim1 delta fetch fails on 64-bit sliding offsets");
    cnc_wsa_w32_td_close_animation(h);
    CHECK(cnc_wsa_w32_td_close_count() == 1 && cnc_wsa_w32_td_free_count() == 0, "rs disk close closes file");

    make_file(1);
    cnc_wsa_w32_td_reset();
    cnc_wsa_w32_td_set_file("test.wsa", file_buf, file_len);
    std::memset(pal_buf, 0, sizeof(pal_buf));
    h = cnc_wsa_w32_td_open_animation("test.wsa", NULL, 0, 0, pal_buf);
    pal_ok = 1;
    for (int i = 0; i < 768; i++) if (pal_buf[i] != 0xAB) pal_ok = 0;
    CHECK(h != NULL && pal_ok && cnc_wsa_w32_td_anim_palette(h) == 256, "rs palette read");
    cnc_wsa_w32_td_close_animation(h);
    CHECK(cnc_wsa_w32_td_free_count() == 1, "rs palette close frees");

    CHECK(cnc_wsa_w32_td_frame_count(NULL) == 0 && cnc_wsa_w32_td_anim_x(NULL) == 0 && cnc_wsa_w32_td_anim_y(NULL) == 0 && cnc_wsa_w32_td_anim_width(NULL) == 0 && cnc_wsa_w32_td_anim_height(NULL) == 0 && cnc_wsa_w32_td_anim_palette(NULL) == 0 && cnc_wsa_w32_td_anim_size(NULL) == 0, "rs null getters");

    std::printf("wsa_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
