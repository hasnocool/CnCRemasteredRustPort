// Differential harness for the Red Alert `CCPtr<T>`.
//
// The C++ side is the shipped template in `cpp/extracted/ccptr/ccptr.h`,
// instantiated over the stub's `UnitClass`; the Rust side is
// `rust/cnc_ccptr`. Both are filled with the same heap slots and the same
// names, asked the same questions, and every recorded answer is checked
// against the shipped arithmetic and against the other side.
//
// The two facts the cases pin, because a first reading gets them wrong:
//
//   * `CCPtr(T *)` copies `ptr->ID`, not the heap slot it was found in;
//   * `operator >` is `stricmp`, so `"ALPHA"` and `"alpha"` are equal and
//     neither is greater, while `"alpha "` beats `"alpha"` (space 0x20 beats
//     the terminator 0x00).
//
// `stricmp` in the stub routes onto the same `cnc_strcasecmp` the Rust side
// calls, so the comparison is two callers of one function, not two
// implementations of one.

#define private public
#include "ccptr.h"
#undef private

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_ccptr_heap_create(void);
void cnc_ccptr_heap_destroy(void *heap);
int cnc_ccptr_heap_push(void *heap, int id, const char *name);
int cnc_ccptr_construct(void *heap, int object_index);
int cnc_ccptr_default(void);
int cnc_ccptr_is_valid(void *heap, int raw);
int cnc_ccptr_greater(void *heap, int lhs, int rhs);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void check_eq(int expected, int actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %d, got %d)\n",
			case_index, what, expected, actual);
	}
}

FixedIHeapClass heap;
UnitClass objects[7];

// Six named objects plus one whose ID is deliberately not its slot.
void setup_cpp(void)
{
	std::memset(objects, 0, sizeof(objects));
	heap.Reset();
	const char *names[6] = {"alpha", "beta", "ALPHA", "Zebra", "apple", "alpha "};
	for (int i = 0; i < 6; i++) {
		objects[i].ID = i;
		std::strncpy(objects[i].NameBuf, names[i], 63);
		heap.Set(i, &objects[i]);
	}
	objects[6].ID = 7;                     // slot 6, handle 7
	std::strncpy(objects[6].NameBuf, "seventh", 63);
	heap.Set(6, &objects[6]);
	CCPtr<UnitClass>::Set_Heap(&heap);
}

CCPtr<UnitClass> handle(int id)
{
	CCPtr<UnitClass> p;
	p.Set_Raw(id);
	return p;
}

int cpp_greater(int lhs, int rhs)
{
	CCPtr<UnitClass> left = handle(lhs);
	CCPtr<UnitClass> right = handle(rhs);
	return (left > right) ? 1 : 0;
}

// Fill the Rust heap with the same seven objects, in the same slots.
void setup_rust(void *rust)
{
	cnc_ccptr_heap_push(rust, 0, "alpha");
	cnc_ccptr_heap_push(rust, 1, "beta");
	cnc_ccptr_heap_push(rust, 2, "ALPHA");
	cnc_ccptr_heap_push(rust, 3, "Zebra");
	cnc_ccptr_heap_push(rust, 4, "apple");
	cnc_ccptr_heap_push(rust, 5, "alpha ");
	cnc_ccptr_heap_push(rust, 7, "seventh");
}

} // namespace

int main(void)
{
	setup_cpp();
	void *rust = cnc_ccptr_heap_create();
	setup_rust(rust);

	std::printf("==> the shipped default constructor is ID(-1)\n");
	{
		case_index++;
		CCPtr<UnitClass> empty;
		check_eq(-1, (int)empty.Raw(), "C++ default handle is -1");
		check_eq(-1, cnc_ccptr_default(), "Rust default handle is -1");
		check_eq(0, empty.Is_Valid() ? 1 : 0, "C++ default handle is invalid");
		check_eq(0, cnc_ccptr_is_valid(rust, -1), "Rust default handle is invalid");
	}

	std::printf("==> a null pointer leaves the sentinel\n");
	{
		case_index++;
		CCPtr<UnitClass> null(static_cast<UnitClass *>(NULL));
		check_eq(-1, (int)null.Raw(), "C++ null construction is -1");
		check_eq(-1, cnc_ccptr_construct(rust, -1), "Rust null construction is -1");
		check_eq(0, null.Is_Valid() ? 1 : 0, "C++ null handle is invalid");
		check_eq(0, cnc_ccptr_is_valid(rust, -1), "Rust null handle is invalid");
	}

	std::printf("==> the constructor copies ptr->ID, not the slot\n");
	{
		case_index++;
		CCPtr<UnitClass> seventh(&objects[6]);
		check_eq(7, (int)seventh.Raw(), "C++ construct(slot 6 ID 7) answers 7");
		check_eq(7, cnc_ccptr_construct(rust, 6), "Rust construct(slot 6 ID 7) answers 7");
		check_eq(1, seventh.Is_Valid() ? 1 : 0, "C++ handle is valid");
		check_eq(1, cnc_ccptr_is_valid(rust, 7), "Rust handle is valid");

		CCPtr<UnitClass> zero(&objects[0]);
		check_eq(0, (int)zero.Raw(), "C++ construct(slot 0 ID 0) answers 0");
		check_eq(0, cnc_ccptr_construct(rust, 0), "Rust construct(slot 0 ID 0) answers 0");
	}

	std::printf("==> operator > is stricmp, case-insensitive\n");
	{
		case_index++;
		// expected, lhs, rhs, description
		struct Case { int expected; int lhs; int rhs; const char *what; };
		const Case cases[] = {
			{1, 1, 0, "\"beta\" > \"alpha\""},
			{0, 0, 1, "\"alpha\" is not greater than \"beta\""},
			{0, 0, 2, "\"alpha\" > \"ALPHA\" is false"},
			{0, 2, 0, "\"ALPHA\" > \"alpha\" is false"},
			{0, 0, 0, "\"alpha\" > itself is false"},
			{1, 3, 4, "\"Zebra\" > \"apple\""},
			{0, 4, 3, "\"apple\" is not greater than \"Zebra\""},
			{0, 0, 5, "\"alpha\" > \"alpha \" is false (prefix)"},
			{1, 5, 0, "\"alpha \" > \"alpha\" (space beats NUL)"},
		};
		for (unsigned i = 0; i < sizeof(cases) / sizeof(cases[0]); i++) {
			const Case &c = cases[i];
			char label[160];
			case_index++;
			std::snprintf(label, sizeof(label), "%s -- C++", c.what);
			check_eq(c.expected, cpp_greater(c.lhs, c.rhs), label);
			std::snprintf(label, sizeof(label), "%s -- Rust", c.what);
			check_eq(c.expected, cnc_ccptr_greater(rust, c.lhs, c.rhs), label);
		}
	}

	std::printf("==> two handles to one object are equal, neither is greater\n");
	{
		case_index++;
		CCPtr<UnitClass> first(&objects[0]);
		CCPtr<UnitClass> second(&objects[0]);
		CCPtr<UnitClass> other(&objects[1]);
		check_eq(0, (int)(first > second) ? 1 : 0,
			"C++ equal handles are not greater");
		check_eq(0, cnc_ccptr_greater(rust, 0, 0),
			"Rust equal handles are not greater");
		check_eq(1, (int)(other > first) ? 1 : 0,
			"C++ \"beta\" handle beats \"alpha\"");
		check_eq(1, cnc_ccptr_greater(rust, 1, 0),
			"Rust \"beta\" handle beats \"alpha\"");
		check_eq(0, (int)(first > other) ? 1 : 0,
			"C++ \"alpha\" handle loses to \"beta\"");
		check_eq(0, cnc_ccptr_greater(rust, 0, 1),
			"Rust \"alpha\" handle loses to \"beta\"");
	}

	cnc_ccptr_heap_destroy(rust);
	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
