// Differential test: TIBERIANDAWN/WIN32LIB/NEWDEL.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/newdel_w32_td -isystem cpp/win32shim \
//   cpp/harness/newdel_w32_td_diff.cpp cpp/extracted/newdel_w32_td/newdel.cpp \
//   cpp/extracted/newdel_w32_td/newdelstub.cpp \
//   rust/target/release/libcnc_newdel_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_newdel_w32_td_diff
#include <cstdio>
#include <cstddef>
#include "newdel_w32_td.h"
extern "C" {
void *cnc_newdel_w32_td_new(std::size_t);
void *cnc_newdel_w32_td_new_arr(std::size_t);
void cnc_newdel_w32_td_delete(void *);
void cnc_newdel_w32_td_delete_arr(void *);
void cnc_newdel_w32_td_reset(void);
int cnc_newdel_w32_td_alloc_count(void);
int cnc_newdel_w32_td_free_count(void);
unsigned long cnc_newdel_w32_td_last_alloc_size(void);
int cnc_newdel_w32_td_last_alloc_flags(void);
void *cnc_newdel_w32_td_last_alloc_ptr(void);
void *cnc_newdel_w32_td_last_free_ptr(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
int main() {
    char buf[512];

    CNC_NEWDEL_W32_TD_Reset();
    void *cpp_p = ::operator new(37);
    std::snprintf(buf, sizeof buf, "cpp operator new count=%d size=%lu flags=%d ptr=%p last=%p", CNC_NEWDEL_W32_TD_AllocCount(), CNC_NEWDEL_W32_TD_LastAllocSize(), CNC_NEWDEL_W32_TD_LastAllocFlags(), cpp_p, CNC_NEWDEL_W32_TD_LastAllocPtr());
    CHECK(cpp_p != nullptr && CNC_NEWDEL_W32_TD_AllocCount() == 1 && CNC_NEWDEL_W32_TD_LastAllocSize() == 37 && CNC_NEWDEL_W32_TD_LastAllocFlags() == MEM_NEW && CNC_NEWDEL_W32_TD_LastAllocPtr() == cpp_p, buf);
    *(unsigned char *)cpp_p = 0xAB;
    CHECK(*(unsigned char *)cpp_p == 0xAB, "cpp buffer writable");
    ::operator delete(cpp_p);
    CHECK(CNC_NEWDEL_W32_TD_FreeCount() == 1 && CNC_NEWDEL_W32_TD_LastFreePtr() == cpp_p, "cpp operator delete forwards ptr");

    CNC_NEWDEL_W32_TD_Reset();
    void *cpp_arr = ::operator new[](128);
    CHECK(cpp_arr != nullptr && CNC_NEWDEL_W32_TD_AllocCount() == 1 && CNC_NEWDEL_W32_TD_LastAllocSize() == 128 && CNC_NEWDEL_W32_TD_LastAllocFlags() == MEM_NEW, "cpp operator new[] forwards");
    ::operator delete[](cpp_arr);
    CHECK(CNC_NEWDEL_W32_TD_FreeCount() == 1 && CNC_NEWDEL_W32_TD_LastFreePtr() == cpp_arr, "cpp operator delete[] forwards ptr");

    cnc_newdel_w32_td_reset();
    void *rs_p = cnc_newdel_w32_td_new(37);
    std::snprintf(buf, sizeof buf, "rs new count=%d size=%lu flags=%d ptr=%p last=%p", cnc_newdel_w32_td_alloc_count(), cnc_newdel_w32_td_last_alloc_size(), cnc_newdel_w32_td_last_alloc_flags(), rs_p, cnc_newdel_w32_td_last_alloc_ptr());
    CHECK(rs_p != nullptr && cnc_newdel_w32_td_alloc_count() == 1 && cnc_newdel_w32_td_last_alloc_size() == 37 && cnc_newdel_w32_td_last_alloc_flags() == MEM_NEW && cnc_newdel_w32_td_last_alloc_ptr() == rs_p, buf);
    *(unsigned char *)rs_p = 0xAB;
    CHECK(*(unsigned char *)rs_p == 0xAB, "rs buffer writable");
    cnc_newdel_w32_td_delete(rs_p);
    CHECK(cnc_newdel_w32_td_free_count() == 1 && cnc_newdel_w32_td_last_free_ptr() == rs_p, "rs delete forwards ptr");

    cnc_newdel_w32_td_reset();
    void *rs_arr = cnc_newdel_w32_td_new_arr(128);
    CHECK(rs_arr != nullptr && cnc_newdel_w32_td_alloc_count() == 1 && cnc_newdel_w32_td_last_alloc_size() == 128 && cnc_newdel_w32_td_last_alloc_flags() == MEM_NEW, "rs new_arr forwards");
    cnc_newdel_w32_td_delete_arr(rs_arr);
    CHECK(cnc_newdel_w32_td_free_count() == 1 && cnc_newdel_w32_td_last_free_ptr() == rs_arr, "rs delete_arr forwards ptr");
    std::printf("newdel_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
