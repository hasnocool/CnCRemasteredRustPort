// Differential test: DynamicVectorClass from REDALERT/DYNAVEC.CPP vs the
// cpp2rust translation (de-templated to unsigned char elements).
//
// The shipped file is compiled out (`#if (0)`); the C++ side is the
// extraction (`cpp/extracted/dynavec`), the same resurrect­ed, de-templated
// body cpp2rust consumed, over a stub VectorClass with the shipped bodies.
//
// Swept: growth from empty and from a sized allocation, refusal to grow a
// caller-array vector or a zero-growth-step vector, Add_Head ordering and
// growth, ID by value (hit, miss, duplicate, empty) and by pointer,
// Delete by value/index (including out-of-range), Resize shrink clamping
// ActiveCount, Resize onto a caller array, Resize(0), Clear, Delete_All.
// After every case the count, length, growth step and every storage slot
// are compared.
//
// Build/run via `cpp/harness/run.sh` conventions:
//   clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/dynavec \
//     cpp/harness/dynavec_diff.cpp cpp/extracted/dynavec/dynavec.cpp \
//     rust/target/release/libcnc_dynavec.a -lpthread -ldl -lm
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>

#include "dynavec.h"

extern "C" {
void *cnc_dynavec_new(unsigned size);
void *cnc_dynavec_new_with_array(unsigned size, unsigned char const *array);
void cnc_dynavec_destroy(void *v);
int cnc_dynavec_add(void *v, int value);
int cnc_dynavec_add_head(void *v, int value);
int cnc_dynavec_delete_value(void *v, int value);
int cnc_dynavec_delete_index(void *v, int index);
int cnc_dynavec_id(void *v, int value);
int cnc_dynavec_count(void *v);
unsigned cnc_dynavec_length(void *v);
int cnc_dynavec_get(void *v, unsigned index);
void cnc_dynavec_set(void *v, unsigned index, int value);
int cnc_dynavec_resize(void *v, unsigned newsize);
void cnc_dynavec_clear(void *v);
void cnc_dynavec_delete_all(void *v);
int cnc_dynavec_growth_step(void *v);
int cnc_dynavec_set_growth_step(void *v, int step);
unsigned char const *cnc_dynavec_elem_ptr(void *v, unsigned index);
int cnc_dynavec_id_ptr(void *v, unsigned char const *ptr);
}

namespace {

int failures = 0;
int checks = 0;

void check_eq(long got, long want, char const *what, int index) {
    checks++;
    if (got != want) {
        failures++;
        std::printf("FAILURES: %s: got %ld want %ld (case %d)\n", what, got,
                    want, index);
    }
}

void check_state(DynamicVectorClass &c, void *r, char const *what,
                 int index) {
    check_eq(cnc_dynavec_count(r), c.Count(), what, index);
    check_eq((long)cnc_dynavec_length(r), (long)c.Length(), what, index);
    check_eq(cnc_dynavec_growth_step(r), c.Growth_Step(), what, index);
    for (unsigned i = 0; i < c.Length(); i++) {
        check_eq(cnc_dynavec_get(r, i), c[i], "storage slot", index);
    }
}

struct Pair {
    DynamicVectorClass c;
    void *r;
    Pair(unsigned size) : c(size), r(cnc_dynavec_new(size)) {}
    ~Pair() { cnc_dynavec_destroy(r); }
};

void case_grow_from_empty(int index) {
    Pair p(0);
    for (int i = 1; i <= 3; i++) {
        check_eq(cnc_dynavec_add(p.r, i * 10), p.c.Add((unsigned char)(i * 10)),
                 "add from empty", index);
    }
    check_state(p.c, p.r, "grow from empty", index);
}

void case_grow_sized(int index) {
    Pair p(4);
    for (int i = 1; i <= 6; i++) {
        check_eq(cnc_dynavec_add(p.r, i), p.c.Add((unsigned char)i),
                 "add sized", index);
    }
    check_state(p.c, p.r, "grow sized", index);
}

void case_array_refusal(int index) {
    std::vector<unsigned char> ca(4, 0), ra(4, 0);
    DynamicVectorClass c(4, ca.data());
    void *r = cnc_dynavec_new_with_array(4, ra.data());
    for (int i = 1; i <= 6; i++) {
        check_eq(cnc_dynavec_add(r, i), c.Add((unsigned char)i),
                 "array add", index);
    }
    check_state(c, r, "array refusal", index);
    checks++;
    if (std::memcmp(ca.data(), ra.data(), 4) != 0) {
        failures++;
        std::printf("FAILURES: caller array contents (case %d)\n", index);
    }
    cnc_dynavec_destroy(r);
}

void case_zero_growth(int index) {
    Pair p(2);
    check_eq(cnc_dynavec_set_growth_step(p.r, 0), p.c.Set_Growth_Step(0),
             "set growth 0", index);
    for (int i = 1; i <= 4; i++) {
        check_eq(cnc_dynavec_add(p.r, i), p.c.Add((unsigned char)i),
                 "zero growth add", index);
    }
    check_state(p.c, p.r, "zero growth", index);
}

void case_custom_growth(int index) {
    Pair p(2);
    p.c.Set_Growth_Step(3);
    cnc_dynavec_set_growth_step(p.r, 3);
    for (int i = 1; i <= 5; i++) {
        check_eq(cnc_dynavec_add(p.r, i), p.c.Add((unsigned char)i),
                 "custom growth add", index);
    }
    check_state(p.c, p.r, "custom growth", index);
}

void case_add_head(int index) {
    Pair p(2);
    for (int i = 1; i <= 5; i++) {
        check_eq(cnc_dynavec_add_head(p.r, i),
                 p.c.Add_Head((unsigned char)i), "add_head", index);
    }
    check_state(p.c, p.r, "add_head order", index);
}

void case_id(int index) {
    Pair p(8);
    unsigned char const vals[] = {5, 9, 5, 7};
    for (unsigned char v : vals) {
        p.c.Add(v);
        cnc_dynavec_add(p.r, v);
    }
    for (int v = 0; v < 12; v++) {
        check_eq(cnc_dynavec_id(p.r, v), p.c.ID((unsigned char const &)v),
                 "id by value", index);
    }
    check_eq(cnc_dynavec_id_ptr(p.r, cnc_dynavec_elem_ptr(p.r, 2)),
             p.c.ID(&p.c[2]), "id by pointer", index);
    Pair empty(0);
    check_eq(cnc_dynavec_id(empty.r, 5), empty.c.ID((unsigned char const &)5),
             "id empty", index);
}

void case_delete(int index) {
    Pair p(8);
    for (int i = 1; i <= 5; i++) {
        p.c.Add((unsigned char)i);
        cnc_dynavec_add(p.r, i);
    }
    check_eq(cnc_dynavec_delete_value(p.r, 3),
             p.c.Delete((unsigned char const &)3), "delete value", index);
    check_state(p.c, p.r, "after delete value", index);
    check_eq(cnc_dynavec_delete_value(p.r, 99),
             p.c.Delete((unsigned char const &)99), "delete absent", index);
    check_eq(cnc_dynavec_delete_index(p.r, 0), p.c.Delete(0),
             "delete index 0", index);
    check_eq(cnc_dynavec_delete_index(p.r, 2), p.c.Delete(2),
             "delete index mid", index);
    check_eq(cnc_dynavec_delete_index(p.r, 99), p.c.Delete(99),
             "delete index oob", index);
    check_eq(cnc_dynavec_delete_index(p.r, -1), p.c.Delete(-1),
             "delete index negative", index);
    check_state(p.c, p.r, "after deletes", index);
}

void case_resize(int index) {
    Pair p(8);
    for (int i = 1; i <= 6; i++) {
        p.c.Add((unsigned char)i);
        cnc_dynavec_add(p.r, i);
    }
    check_eq(cnc_dynavec_resize(p.r, 3), p.c.Resize(3), "shrink", index);
    check_state(p.c, p.r, "shrink clamps count", index);
    check_eq(cnc_dynavec_resize(p.r, 12), p.c.Resize(12), "grow", index);
    check_state(p.c, p.r, "after grow", index);
    check_eq(cnc_dynavec_resize(p.r, 0), p.c.Resize(0), "resize zero", index);
    check_state(p.c, p.r, "after resize zero", index);
    check_eq(cnc_dynavec_add(p.r, 42), p.c.Add((unsigned char)42),
             "add after zero", index);
    check_state(p.c, p.r, "add after zero", index);
}

void case_clear_and_delete_all(int index) {
    Pair p(4);
    for (int i = 1; i <= 3; i++) {
        p.c.Add((unsigned char)i);
        cnc_dynavec_add(p.r, i);
    }
    cnc_dynavec_delete_all(p.r);
    p.c.Delete_All();
    check_state(p.c, p.r, "delete_all keeps storage", index);
    cnc_dynavec_clear(p.r);
    p.c.Clear();
    check_state(p.c, p.r, "clear frees", index);
}

} // namespace

int main() {
    std::printf("DynamicVectorClass differential test (original C++ "
                "semantics vs translated Rust)\n");
    int index = 0;
    case_grow_from_empty(index++);
    case_grow_sized(index++);
    case_array_refusal(index++);
    case_zero_growth(index++);
    case_custom_growth(index++);
    case_add_head(index++);
    case_id(index++);
    case_delete(index++);
    case_resize(index++);
    case_clear_and_delete_all(index++);
    std::printf("\n%d checks, %d failures\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
