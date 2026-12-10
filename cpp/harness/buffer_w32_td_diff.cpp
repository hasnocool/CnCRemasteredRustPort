// Differential test: TIBERIANDAWN/WIN32LIB/BUFFER.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/buffer_w32_td -isystem cpp/win32shim \
//   cpp/harness/buffer_w32_td_diff.cpp cpp/extracted/buffer_w32_td/buffer.cpp \
//   rust/target/release/libcnc_buffer_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_buffer_w32_td_diff
#include <cstdio>
#include <cstring>
#include "buffer_w32_td.h"
extern "C" {
void *cnc_buffer_w32_td_new_user(void *, long);
void *cnc_buffer_w32_td_new_size(long);
void *cnc_buffer_w32_td_new_default(void);
void cnc_buffer_w32_td_destroy(void *);
void *cnc_buffer_w32_td_ptr(void *);
long cnc_buffer_w32_td_size(void *);
int cnc_buffer_w32_td_allocated(void *);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
int main() {
    char buf[256];
    unsigned char backing[42];
    std::memset(backing, 0, sizeof backing);
    {
        BufferClass a((void *)backing, 42);
        std::snprintf(buf, sizeof buf, "cpp user ctor ptr=%p size=%ld alloc=%d", a.Get_Buffer(), a.Get_Size(), (int)a.Allocated);
        CHECK(a.Get_Buffer() == backing && a.Get_Size() == 42 && a.Allocated == FALSE, buf);
    }
    CHECK(backing[0] == 0, "cpp user buffer survives dtor");
    {
        void *rb = cnc_buffer_w32_td_new_user(backing, 42);
        std::snprintf(buf, sizeof buf, "rs user ctor ptr=%p size=%ld alloc=%d", cnc_buffer_w32_td_ptr(rb), cnc_buffer_w32_td_size(rb), cnc_buffer_w32_td_allocated(rb));
        CHECK(cnc_buffer_w32_td_ptr(rb) == backing && cnc_buffer_w32_td_size(rb) == 42 && cnc_buffer_w32_td_allocated(rb) == 0, buf);
        cnc_buffer_w32_td_destroy(rb);
    }
    {
        BufferClass b(16);
        unsigned char *p = (unsigned char *)b.Get_Buffer();
        std::snprintf(buf, sizeof buf, "cpp size ctor ptr=%p size=%ld alloc=%d", (void*)p, b.Get_Size(), (int)b.Allocated);
        CHECK(p != nullptr && b.Get_Size() == 16 && b.Allocated == TRUE, buf);
        for (int i = 0; i < 16; i++) p[i] = (unsigned char)(i + 1);
        CHECK(p[0] == 1 && p[15] == 16, "cpp allocated contents roundtrip");
    }
    {
        void *rb = cnc_buffer_w32_td_new_size(16);
        unsigned char *p = (unsigned char *)cnc_buffer_w32_td_ptr(rb);
        std::snprintf(buf, sizeof buf, "rs size ctor ptr=%p size=%ld alloc=%d", (void*)p, cnc_buffer_w32_td_size(rb), cnc_buffer_w32_td_allocated(rb));
        CHECK(p != nullptr && cnc_buffer_w32_td_size(rb) == 16 && cnc_buffer_w32_td_allocated(rb) == 1, buf);
        for (int i = 0; i < 16; i++) p[i] = (unsigned char)(i + 1);
        CHECK(p[0] == 1 && p[15] == 16, "rs allocated contents roundtrip");
        cnc_buffer_w32_td_destroy(rb);
    }
    {
        BufferClass c;
        CHECK(c.Get_Buffer() == nullptr && c.Get_Size() == 0 && c.Allocated == FALSE, "cpp default ctor");
        void *rc = cnc_buffer_w32_td_new_default();
        CHECK(cnc_buffer_w32_td_ptr(rc) == nullptr && cnc_buffer_w32_td_size(rc) == 0 && cnc_buffer_w32_td_allocated(rc) == 0, "rs default ctor");
        cnc_buffer_w32_td_destroy(rc);
    }
    {
        BufferClass d(nullptr, 7);
        CHECK(d.Get_Buffer() != nullptr && d.Get_Size() == 7 && d.Allocated == TRUE, "cpp null-user ctor allocates");
        void *rd = cnc_buffer_w32_td_new_user(nullptr, 7);
        CHECK(cnc_buffer_w32_td_ptr(rd) != nullptr && cnc_buffer_w32_td_size(rd) == 7 && cnc_buffer_w32_td_allocated(rd) == 1, "rs null-user ctor allocates");
        cnc_buffer_w32_td_destroy(rd);
    }
    std::printf("buffer_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
