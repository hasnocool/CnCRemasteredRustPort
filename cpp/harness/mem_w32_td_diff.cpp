// Differential test: TIBERIANDAWN/WIN32LIB/MEM.CPP vs Rust.
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//   -Icpp/extracted/mem_w32_td -isystem cpp/win32shim \
//   cpp/harness/mem_w32_td_diff.cpp cpp/extracted/mem_w32_td/mem.cpp \
//   cpp/extracted/mem_w32_td/memstub.cpp \
//   rust/target/release/libcnc_mem_w32_td.a -lpthread -ldl -lm -o /tmp/cnc_mem_w32_td_diff
#include <cstdio>
#include <cstring>
#include "mem_w32_td.h"
extern "C" {
int cnc_mem_w32_td_init(void *, long);
void *cnc_mem_w32_td_alloc(void *, long, unsigned long);
int cnc_mem_w32_td_free(void *, void *);
void cnc_mem_w32_td_reference(void *);
void cnc_mem_w32_td_lock_block(void *);
void cnc_mem_w32_td_in_use(void *);
void *cnc_mem_w32_td_find(void *, unsigned long);
unsigned long cnc_mem_w32_td_get_id(void *);
void *cnc_mem_w32_td_find_oldest(void *);
void *cnc_mem_w32_td_free_oldest(void *);
long cnc_mem_w32_td_pool_size(void *);
long cnc_mem_w32_td_avail(void *);
long cnc_mem_w32_td_largest_avail(void *);
void cnc_mem_w32_td_cleanup(void *);
void cnc_mem_w32_td_reset(void);
void cnc_mem_w32_td_set_tick(long);
long cnc_mem_w32_td_tick(void);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, msg); } } while (0)

static unsigned char pool_a[65536];
static unsigned char pool_b[65536];

int main() {
    char buf[512];

    // C++ side.
    CNC_MEM_W32_TD_Reset();
    std::memset(pool_a, 0, sizeof(pool_a));
    CHECK(Mem_Init(NULL, 65536) == FALSE, "cpp init null fails");
    CHECK(Mem_Init(pool_a, 0) == FALSE, "cpp init zero fails");
    CHECK(Mem_Init(pool_a, 65536) == TRUE, "cpp init ok");
    std::snprintf(buf, sizeof buf, "cpp pool_size=%ld avail=%ld largest=%ld", Mem_Pool_Size(pool_a), Mem_Avail(pool_a), Mem_Largest_Avail(pool_a));
    CHECK(Mem_Pool_Size(pool_a) == 65448 && Mem_Avail(pool_a) == 65448 && Mem_Largest_Avail(pool_a) == 65448, buf);
    void *a = Mem_Alloc(pool_a, 100, 1);
    void *b = Mem_Alloc(pool_a, 100, 2);
    void *c = Mem_Alloc(pool_a, 100, 3);
    std::snprintf(buf, sizeof buf, "cpp offsets a=%ld b=%ld c=%ld", (long)((char *)a - (char *)pool_a), (long)((char *)b - (char *)pool_a), (long)((char *)c - (char *)pool_a));
    CHECK(a && (char *)a - (char *)pool_a == 80 && (char *)b - (char *)pool_a == 224 && (char *)c - (char *)pool_a == 368, buf);
    CHECK(Mem_Get_ID(a) == 1 && Mem_Find(pool_a, 2) == b && Mem_Find(pool_a, 99) == NULL, "cpp find/get_id");
    std::memset(a, 0xA1, 100);
    std::memset(c, 0xC3, 100);
    CHECK(Mem_Find_Oldest(pool_a) == a, "cpp oldest is a");
    Mem_Reference(a);
    CHECK(Mem_Find_Oldest(pool_a) == b, "cpp oldest after reference is b");
    Mem_Lock_Block(b);
    CHECK(Mem_Find_Oldest(pool_a) == c, "cpp oldest skips locked b, c is oldest");
    CHECK(Mem_Free(pool_a, b) == TRUE, "cpp free b");
    Mem_Cleanup(pool_a);
    void *c2 = Mem_Find(pool_a, 3);
    std::snprintf(buf, sizeof buf, "cpp cleanup c offset=%ld byte=%02x avail=%ld largest=%ld", (long)((char *)c2 - (char *)pool_a), c2 ? *(unsigned char *)c2 : 0, Mem_Avail(pool_a), Mem_Largest_Avail(pool_a));
    CHECK(c2 && (char *)c2 - (char *)pool_a == 224 && *(unsigned char *)c2 == 0xC3, buf);
    CHECK(Mem_Find(pool_a, 1) == a && *(unsigned char *)a == 0xA1, "cpp a unmoved by cleanup");
    CHECK(Mem_Avail(pool_a) == Mem_Largest_Avail(pool_a), "cpp cleanup coalesces");
    CHECK(Mem_Free_Oldest(pool_a) == c2, "cpp free_oldest frees c");
    CHECK(Mem_Find(pool_a, 3) == NULL && Mem_Find(pool_a, 1) == a, "cpp free_oldest result");
    CHECK(Mem_Free(pool_a, NULL) == FALSE && Mem_Get_ID(NULL) == 0, "cpp null safety");
    CHECK(Mem_Pool_Size(NULL) == 0 && Mem_Avail(NULL) == 0 && Mem_Largest_Avail(NULL) == 0, "cpp null sizes");
    Mem_Reference(NULL); Mem_Lock_Block(NULL); Mem_In_Use(NULL); Mem_Cleanup(NULL);
    CHECK(Mem_Alloc(pool_a, 0, 5) == NULL && Mem_Alloc(NULL, 100, 5) == NULL, "cpp alloc failures");

    // Rust side.
    cnc_mem_w32_td_reset();
    std::memset(pool_b, 0, sizeof(pool_b));
    CHECK(cnc_mem_w32_td_init(NULL, 65536) == 0, "rs init null fails");
    CHECK(cnc_mem_w32_td_init(pool_b, 0) == 0, "rs init zero fails");
    CHECK(cnc_mem_w32_td_init(pool_b, 65536) == 1, "rs init ok");
    std::snprintf(buf, sizeof buf, "rs pool_size=%ld avail=%ld largest=%ld", cnc_mem_w32_td_pool_size(pool_b), cnc_mem_w32_td_avail(pool_b), cnc_mem_w32_td_largest_avail(pool_b));
    CHECK(cnc_mem_w32_td_pool_size(pool_b) == 65448 && cnc_mem_w32_td_avail(pool_b) == 65448 && cnc_mem_w32_td_largest_avail(pool_b) == 65448, buf);
    void *ra = cnc_mem_w32_td_alloc(pool_b, 100, 1);
    void *rb = cnc_mem_w32_td_alloc(pool_b, 100, 2);
    void *rc = cnc_mem_w32_td_alloc(pool_b, 100, 3);
    std::snprintf(buf, sizeof buf, "rs offsets a=%ld b=%ld c=%ld", (long)((char *)ra - (char *)pool_b), (long)((char *)rb - (char *)pool_b), (long)((char *)rc - (char *)pool_b));
    CHECK(ra && (char *)ra - (char *)pool_b == 80 && (char *)rb - (char *)pool_b == 224 && (char *)rc - (char *)pool_b == 368, buf);
    CHECK(cnc_mem_w32_td_get_id(ra) == 1 && cnc_mem_w32_td_find(pool_b, 2) == rb && cnc_mem_w32_td_find(pool_b, 99) == NULL, "rs find/get_id");
    std::memset(ra, 0xA1, 100);
    std::memset(rc, 0xC3, 100);
    CHECK(cnc_mem_w32_td_find_oldest(pool_b) == ra, "rs oldest is a");
    cnc_mem_w32_td_reference(ra);
    CHECK(cnc_mem_w32_td_find_oldest(pool_b) == rb, "rs oldest after reference is b");
    cnc_mem_w32_td_lock_block(rb);
    CHECK(cnc_mem_w32_td_find_oldest(pool_b) == rc, "rs oldest skips locked b, c is oldest");
    CHECK(cnc_mem_w32_td_free(pool_b, rb) == 1, "rs free b");
    cnc_mem_w32_td_cleanup(pool_b);
    void *rc2 = cnc_mem_w32_td_find(pool_b, 3);
    std::snprintf(buf, sizeof buf, "rs cleanup c offset=%ld byte=%02x avail=%ld largest=%ld", (long)((char *)rc2 - (char *)pool_b), rc2 ? *(unsigned char *)rc2 : 0, cnc_mem_w32_td_avail(pool_b), cnc_mem_w32_td_largest_avail(pool_b));
    CHECK(rc2 && (char *)rc2 - (char *)pool_b == 224 && *(unsigned char *)rc2 == 0xC3, buf);
    CHECK(cnc_mem_w32_td_find(pool_b, 1) == ra && *(unsigned char *)ra == 0xA1, "rs a unmoved by cleanup");
    CHECK(cnc_mem_w32_td_avail(pool_b) == cnc_mem_w32_td_largest_avail(pool_b), "rs cleanup coalesces");
    CHECK(cnc_mem_w32_td_free_oldest(pool_b) == rc2, "rs free_oldest frees c");
    CHECK(cnc_mem_w32_td_find(pool_b, 3) == NULL && cnc_mem_w32_td_find(pool_b, 1) == ra, "rs free_oldest result");
    CHECK(cnc_mem_w32_td_free(pool_b, NULL) == 0 && cnc_mem_w32_td_get_id(NULL) == 0, "rs null safety");
    CHECK(cnc_mem_w32_td_pool_size(NULL) == 0 && cnc_mem_w32_td_avail(NULL) == 0 && cnc_mem_w32_td_largest_avail(NULL) == 0, "rs null sizes");
    cnc_mem_w32_td_reference(NULL); cnc_mem_w32_td_lock_block(NULL); cnc_mem_w32_td_in_use(NULL); cnc_mem_w32_td_cleanup(NULL);
    CHECK(cnc_mem_w32_td_alloc(pool_b, 0, 5) == NULL && cnc_mem_w32_td_alloc(NULL, 100, 5) == NULL, "rs alloc failures");

    std::printf("mem_w32_td_diff: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
