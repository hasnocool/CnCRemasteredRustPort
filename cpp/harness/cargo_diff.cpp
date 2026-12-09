// Differential test: `CargoClass` from REDALERT/CARGO.CPP vs the cpp2rust
// translation.
//
// The C++ side is the shipped `Attach`, `Detach_Object` and `Attached_Object`
// over the flattened closure stub (`cpp/extracted/cargo/`); the Rust side is
// `rust/cnc_cargo`. Both are driven with the same groups, the same link order
// and the same detach counts, and every observation is compared.
//
// What is worth pinning, read off the shipped bodies:
//
//   * `Attach(NULL)` returns before `Limbo` and before the recount;
//   * `Attach` walks the passed chain to its tail, links that tail to the old
//     hold, makes the passed head the new hold, then recounts from zero --
//     `Quantity` is the whole list length, in the shipped `unsigned char`;
//   * `Detach_Object` removes the head, clears its `Next`, decrements the
//     count, and answers null (without decrementing) when the hold is empty.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstddef>
#include <cstdio>
#include <vector>

#define private public
#include "cargo.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
void *cnc_cargo_new(void);
void cnc_cargo_free(void *cargo);
void cnc_cargo_attach(void *cargo, void *object);
void *cnc_cargo_attached(const void *cargo);
void *cnc_cargo_detach(void *cargo);
int cnc_cargo_how_many(const void *cargo);
int cnc_cargo_is_attached(const void *cargo);
unsigned cnc_cargo_quantity(const void *cargo);
void *cnc_cargo_hold(const void *cargo);
void *cnc_unit_new(void *next);
void cnc_unit_free(void *unit);
void *cnc_unit_next(const void *unit);
void cnc_unit_set_next(void *unit, void *next);
int cnc_unit_limbo_calls(const void *unit);
int cnc_unit_is_in_limbo(const void *unit);
}

namespace {

int checks = 0;
int failures = 0;

void check(bool ok, const char *what)
{
	checks++;
	if (!ok) {
		failures++;
		if (failures <= 20) {
			std::printf("FAIL: %s\n", what);
		}
	}
}

void check_eq(long long got, long long want, const char *what)
{
	checks++;
	if (got != want) {
		failures++;
		if (failures <= 20) {
			std::printf("FAIL: %s: got %lld, want %lld\n", what, got, want);
		}
	}
}

// Pointer pools are indexed in allocation order on each side, so a pointer
// identity can be compared as an index across the C++ and Rust objects.
template <class T>
int index_of(const std::vector<T> &pool, const void *pointer)
{
	if (pointer == 0) {
		return -1;
	}
	for (std::size_t i = 0; i < pool.size(); i++) {
		if ((const void *)pool[i] == pointer) {
			return (int)i;
		}
	}
	return -2;
}

std::vector<int> cpp_chain(const std::vector<FootClass *> &pool,
	FootClass *head)
{
	std::vector<int> out;
	FootClass *cursor = head;
	while (cursor != 0 && out.size() < 4096) {
		out.push_back(index_of(pool, cursor));
		cursor = cursor->Next;
	}
	if (cursor != 0) {
		out.push_back(-3);              // a cycle: never the shipped shape
	}
	return out;
}

std::vector<int> rust_chain(const std::vector<void *> &pool, void *head)
{
	std::vector<int> out;
	void *cursor = head;
	while (cursor != 0 && out.size() < 4096) {
		out.push_back(index_of(pool, cursor));
		cursor = cnc_unit_next(cursor);
	}
	if (cursor != 0) {
		out.push_back(-3);
	}
	return out;
}

void check_chain(const std::vector<int> &cpp, const std::vector<int> &rust,
	const char *what)
{
	bool same = cpp.size() == rust.size();
	if (same) {
		for (std::size_t i = 0; i < cpp.size(); i++) {
			if (cpp[i] != rust[i]) {
				same = false;
				break;
			}
		}
	}
	checks++;
	if (!same) {
		failures++;
		if (failures <= 20) {
			std::printf("FAIL: %s: C++ chain size %zu, Rust chain size %zu\n",
				what, cpp.size(), rust.size());
			for (std::size_t i = 0; i < cpp.size() && i < rust.size(); i++) {
				if (cpp[i] != rust[i]) {
					std::printf("  first difference at %zu: C++ %d, Rust %d\n",
						i, cpp[i], rust[i]);
					break;
				}
			}
		}
	}
}

struct Side {
	std::vector<FootClass *> cpp;
	std::vector<void *> rust;
};

// Build one linked group on both sides and attach its head. The two sides get
// the same allocation order, so their pointer pools are index-aligned.
void attach_group(CargoClass &cpp_cargo, void *rust_cargo, Side &side,
	int length)
{
	std::vector<FootClass *> cpp_group;
	std::vector<void *> rust_group;
	for (int i = 0; i < length; i++) {
		FootClass *cu = new FootClass();
		void *ru = cnc_unit_new(0);
		side.cpp.push_back(cu);
		side.rust.push_back(ru);
		cpp_group.push_back(cu);
		rust_group.push_back(ru);
	}
	for (int i = 0; i + 1 < length; i++) {
		cpp_group[i]->Next = cpp_group[i + 1];
		cnc_unit_set_next(rust_group[i], rust_group[i + 1]);
	}
	if (length > 0) {
		cpp_cargo.Attach(cpp_group[0]);
		cnc_cargo_attach(rust_cargo, rust_group[0]);
	}
}

// Compare every observable of the hold and of every allocated unit.
void compare_state(const char *step, CargoClass &cpp_cargo, void *rust_cargo,
	Side &side)
{
	check_eq(cpp_cargo.How_Many(), cnc_cargo_how_many(rust_cargo),
		"the recounted count");
	check_eq((int)cpp_cargo.Quantity, (int)cnc_cargo_quantity(rust_cargo),
		"the shipped one-byte Quantity");
	check_eq(cpp_cargo.Is_Something_Attached(),
		cnc_cargo_is_attached(rust_cargo), "Is_Something_Attached");
	check_eq(index_of(side.cpp, cpp_cargo.Attached_Object()),
		index_of(side.rust, cnc_cargo_attached(rust_cargo)),
		"Attached_Object identity");
	check_eq(index_of(side.cpp, cpp_cargo.CargoHold),
		index_of(side.rust, cnc_cargo_hold(rust_cargo)),
		"CargoHold identity");

	std::vector<int> cpp = cpp_chain(side.cpp, cpp_cargo.Attached_Object());
	std::vector<int> rust = rust_chain(side.rust, cnc_cargo_attached(rust_cargo));
	check_chain(cpp, rust, step);

	for (std::size_t i = 0; i < side.cpp.size(); i++) {
		check_eq(side.cpp[i]->LimboCalls,
			cnc_unit_limbo_calls(side.rust[i]), "Limbo call count");
		check_eq((int)side.cpp[i]->IsInLimbo,
			cnc_unit_is_in_limbo(side.rust[i]), "IsInLimbo");
		check_eq(index_of(side.cpp, side.cpp[i]->Next),
			index_of(side.rust, cnc_unit_next(side.rust[i])),
			"a unit's Next identity");
	}
}

void detach_one(CargoClass &cpp_cargo, void *rust_cargo, Side &side)
{
	// The shipped detach is LIFO; pin the answer to the head read before the
	// call.
	FootClass *cpp_before = cpp_cargo.Attached_Object();
	void *rust_before = cnc_cargo_attached(rust_cargo);

	FootClass *cpp_detached = cpp_cargo.Detach_Object();
	void *rust_detached = cnc_cargo_detach(rust_cargo);

	check_eq(index_of(side.cpp, cpp_before), index_of(side.cpp, cpp_detached),
		"detach returns the hold head, not the tail");
	check_eq(index_of(side.rust, rust_before), index_of(side.rust, rust_detached),
		"the Rust detach returns its hold head");
	check_eq(index_of(side.cpp, cpp_detached),
		index_of(side.rust, rust_detached), "the detached object identity");
	if (cpp_detached != 0) {
		check(cpp_detached->Next == 0, "the detached object's Next is cleared");
	}
	if (rust_detached != 0) {
		check(cnc_unit_next(rust_detached) == 0,
			"the Rust detached object's Next is cleared");
	}

	// The shipped detach is LIFO; pin the answer to the hold head that was
	// read before the call.
	static const char *step = "after detach";
	compare_state(step, cpp_cargo, rust_cargo, side);
}

struct Case {
	int first;
	int second;
	bool null_attach;
	int detach;
};

const Case CASES[] = {
	{0, 0, true, 0},
	{1, 0, false, 0},
	{1, 1, false, 2},
	{1, 0, true, 0},
	{3, 0, false, 0},
	{2, 3, false, 0},
	{2, 3, true, 0},
	{0, 0, false, 1},
	{3, 0, false, 3},
	{3, 0, false, 4},
	{2, 2, false, 4},
	{5, 0, false, 2},
	{4, 3, true, 6},
	{256, 0, false, 1},
};

void run_case(const Case &test_case)
{
	CargoClass cpp_cargo;
	void *rust_cargo = cnc_cargo_new();
	Side side;

	if (test_case.first > 0) {
		attach_group(cpp_cargo, rust_cargo, side, test_case.first);
		compare_state("after the first attach", cpp_cargo, rust_cargo, side);
	}
	if (test_case.second > 0) {
		attach_group(cpp_cargo, rust_cargo, side, test_case.second);
		compare_state("after the second attach", cpp_cargo, rust_cargo, side);
	}
	if (test_case.null_attach) {
		cpp_cargo.Attach(0);
		cnc_cargo_attach(rust_cargo, 0);
		compare_state("after Attach(NULL)", cpp_cargo, rust_cargo, side);
	}
	for (int i = 0; i < test_case.detach; i++) {
		detach_one(cpp_cargo, rust_cargo, side);
	}

	for (std::size_t i = 0; i < side.cpp.size(); i++) {
		delete side.cpp[i];
		cnc_unit_free(side.rust[i]);
	}
	cnc_cargo_free(rust_cargo);
}

} // namespace

int main()
{
	std::printf("==> CargoClass (Red Alert) differential test\n");
	for (unsigned i = 0; i < sizeof(CASES) / sizeof(CASES[0]); i++) {
		std::printf("==> case %u: chains %d/%d, null %d, detach %d\n", i,
			CASES[i].first, CASES[i].second, (int)CASES[i].null_attach,
			CASES[i].detach);
		run_case(CASES[i]);
	}
	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
