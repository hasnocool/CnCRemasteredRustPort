// Differential test: TIBERIANDAWN/WIN32LIB/ALLOC.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/alloc_w32_td -isystem cpp/win32shim \
//   cpp/harness/alloc_w32_td_diff.cpp cpp/extracted/alloc_w32_td/alloc.cpp \
//   rust/target/release/libcnc_alloc_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_alloc_w32_td_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <limits>
#include "alloc_w32_td.h"
extern "C" {
void *cnc_alloc_w32_td_alloc(unsigned long, unsigned int);
void cnc_alloc_w32_td_free(void const *);
void *cnc_alloc_w32_td_resize_alloc(void *, unsigned long);
long cnc_alloc_w32_td_ram_free(unsigned int);
long cnc_alloc_w32_td_heap_size(unsigned int);
long cnc_alloc_w32_td_total_ram_free(unsigned int);
unsigned long cnc_alloc_w32_td_min_ram(void);
unsigned long cnc_alloc_w32_td_max_ram(void);
void *cnc_alloc_w32_td_memory_error(void);
void cnc_alloc_w32_td_set_memory_error(void *);
unsigned long cnc_alloc_w32_td_memory_calls(void);
unsigned long cnc_alloc_w32_td_total_ram(void);
void cnc_alloc_w32_td_reset_globals(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)
static long error_calls = 0;
static void count_error(void) { error_calls++; }
int main() {
    char buf[256];
    // RAM queries (shipped constants).
    CHECK(Ram_Free(MEM_NORMAL) == 64L * 1024 * 1024, "cpp Ram_Free 64MiB");
    CHECK(cnc_alloc_w32_td_ram_free(0) == 64L * 1024 * 1024, "rs Ram_Free 64MiB");
    CHECK(Total_Ram_Free(MEM_NORMAL) == 64L * 1024 * 1024, "cpp Total_Ram_Free 64MiB");
    CHECK(cnc_alloc_w32_td_total_ram_free(0) == 64L * 1024 * 1024, "rs Total_Ram_Free 64MiB");
    cnc_alloc_w32_td_reset_globals();
    CHECK(cnc_alloc_w32_td_total_ram() == 0, "rs TotalRam starts 0 after reset");
    CHECK(cnc_alloc_w32_td_heap_size(0) == 64L * 1024 * 1024, "rs Heap_Size 64MiB");
    CHECK(cnc_alloc_w32_td_total_ram() == 64UL * 1024 * 1024, "rs Heap_Size records TotalRam");
    CHECK(Heap_Size(MEM_NORMAL) == 64L * 1024 * 1024, "cpp Heap_Size 64MiB");

    // Alloc MEM_CLEAR zeroes; contents writable; Free.
    void *cp = Alloc(32, MEM_CLEAR);
    CHECK(cp != nullptr, "cpp Alloc clear nonnull");
    bool allzero = true;
    for (int i = 0; i < 32; i++) if (((unsigned char *)cp)[i] != 0) allzero = false;
    CHECK(allzero, "cpp Alloc clear zeroed");
    std::memcpy(cp, "hello", 6);
    CHECK(std::strcmp((char *)cp, "hello") == 0, "cpp Alloc contents");
    Free(cp);
    Free(nullptr);

    cnc_alloc_w32_td_reset_globals();
    void *rp = cnc_alloc_w32_td_alloc(32, MEM_CLEAR);
    CHECK(rp != nullptr, "rs Alloc clear nonnull");
    allzero = true;
    for (int i = 0; i < 32; i++) if (((unsigned char *)rp)[i] != 0) allzero = false;
    CHECK(allzero, "rs Alloc clear zeroed");
    CHECK(cnc_alloc_w32_td_memory_calls() == 1, "rs Memory_Calls==1 after Alloc");
    std::memcpy(rp, "hello", 6);
    CHECK(std::strcmp((char *)rp, "hello") == 0, "rs Alloc contents");
    cnc_alloc_w32_td_free(rp);
    CHECK(cnc_alloc_w32_td_memory_calls() == 0, "rs Memory_Calls==0 after Free");
    cnc_alloc_w32_td_free(nullptr);
    CHECK(cnc_alloc_w32_td_memory_calls() == 0, "rs Free(NULL) no count change");

    // Resize preserves prefix on both sides.
    void *cp2 = Alloc(8, MEM_NORMAL);
    std::memcpy(cp2, "ABCDEFGH", 8);
    void *cp3 = Resize_Alloc(cp2, 64);
    CHECK(cp3 != nullptr && std::memcmp(cp3, "ABCDEFGH", 8) == 0, "cpp Resize preserves prefix");
    Free(cp3);
    void *rp2 = cnc_alloc_w32_td_alloc(8, MEM_NORMAL);
    std::memcpy(rp2, "ABCDEFGH", 8);
    void *rp3 = cnc_alloc_w32_td_resize_alloc(rp2, 64);
    CHECK(rp3 != nullptr && std::memcmp(rp3, "ABCDEFGH", 8) == 0, "rs Resize preserves prefix");
    cnc_alloc_w32_td_free(rp3);

    // Failed alloc invokes Memory_Error on both sides.
    error_calls = 0;
    Memory_Error = count_error;
    void *cf = Alloc(std::numeric_limits<unsigned long>::max(), MEM_NORMAL);
    std::snprintf(buf, sizeof buf, "cpp failed alloc ptr=%p errors=%ld", cf, error_calls);
    CHECK(cf == nullptr && error_calls == 1, buf);
    Memory_Error = nullptr;

    error_calls = 0;
    cnc_alloc_w32_td_reset_globals();
    cnc_alloc_w32_td_set_memory_error((void *)(uintptr_t)&count_error);
    void *rf = cnc_alloc_w32_td_alloc(std::numeric_limits<unsigned long>::max(), 0);
    std::snprintf(buf, sizeof buf, "rs failed alloc ptr=%p errors=%ld calls=%lu", rf, error_calls, cnc_alloc_w32_td_memory_calls());
    CHECK(rf == nullptr && error_calls == 1, buf);
    CHECK(cnc_alloc_w32_td_memory_calls() == 1, "rs Memory_Calls increments on failure");
    cnc_alloc_w32_td_reset_globals();

    // MinRam/MaxRam defaults + setters.
    CHECK(MinRam == 0 && MaxRam == 0, "cpp Min/MaxRam default 0");
    CHECK(cnc_alloc_w32_td_min_ram() == 0 && cnc_alloc_w32_td_max_ram() == 0, "rs Min/MaxRam default 0");
    CHECK(Memory_Error == nullptr && cnc_alloc_w32_td_memory_error() == nullptr, "Memory_Error default null both");
    std::printf("alloc_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
