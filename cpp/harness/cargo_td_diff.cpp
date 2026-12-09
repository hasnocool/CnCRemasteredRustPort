// Differential test: `CargoClass` from TIBERIANDAWN/CARGO.CPP vs the cpp2rust
// translation.
//
// The C++ side is the shipped `Attach`, `Detach_Object` and `Attached_Object`
// over the closure stub (`cpp/extracted/cargo_td/`); the Rust side is
// `rust/cnc_cargo_td`. Both are driven with identical intrusive chains and the
// hold, the count and each node's `Limbo` record are compared.
//
// What is worth pinning, read off the shipped functions:
//
//   * `Attach(NULL)` returns before touching the hold or the count;
//   * `Attach` limboes the passed object once, then splices the **whole chain**
//     that object already carries behind it and in front of the old hold; only
//     the passed head is limboed;
//   * `Attach` recounts the hold from zero, so a stale `Quantity` never
//     survives an attach;
//   * `Detach_Object` removes the head, clears its `Next`, and decrements the
//     count *without* a recount, so a hand-set count of 7 becomes 6;
//   * `Quantity` is the header's `unsigned char`: a decrement from zero wraps
//     to 255;
//   * `Attached_Object` answers the hold whenever `CargoHold != 0`, even if
//     the recorded count is zero.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>

// The harness reads the two shipped members directly; the shipped header keeps
// them private.
#define private public
#include "cargo.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
void *cnc_cargo_td_new(void);
void cnc_cargo_td_free(void *cargo);
int cnc_cargo_td_quantity(const void *cargo);
void cnc_cargo_td_set_quantity(void *cargo, int value);
void *cnc_cargo_td_hold(const void *cargo);
int cnc_cargo_td_how_many(const void *cargo);
int cnc_cargo_td_is_something_attached(const void *cargo);
void cnc_cargo_td_attach(void *cargo, void *object);
void *cnc_cargo_td_detach(void *cargo);
void *cnc_cargo_td_attached(const void *cargo);
void *cnc_cargo_td_node_new(int id);
void cnc_cargo_td_node_free(void *node);
int cnc_cargo_td_node_id(const void *node);
int cnc_cargo_td_node_limbo_calls(const void *node);
void *cnc_cargo_td_node_next(const void *node);
void cnc_cargo_td_node_set_next(void *node, void *next);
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

FootClass *cpp_node(int id)
{
	FootClass *node = new FootClass();
	node->Next = 0;
	node->Id = id;
	node->LimboCalls = 0;
	return node;
}

void cpp_link(FootClass *a, FootClass *b)
{
	a->Next = (ObjectClass *)b;
}

int cpp_id(ObjectClass *p)
{
	return p ? ((FootClass *)p)->Id : -1;
}

std::vector<int> cpp_chain(const CargoClass &cargo)
{
	std::vector<int> ids;
	for (ObjectClass *p = (ObjectClass *)cargo.CargoHold; p != 0; p = p->Next) {
		ids.push_back(((FootClass *)p)->Id);
	}
	return ids;
}

std::vector<int> rust_chain(void *cargo)
{
	std::vector<int> ids;
	for (void *p = cnc_cargo_td_hold(cargo); p != 0;
	     p = cnc_cargo_td_node_next(p)) {
		ids.push_back(cnc_cargo_td_node_id(p));
	}
	return ids;
}

// One side's complete observation of the hold and its nodes.
struct Observation {
	int quantity;
	int attached_id;
	int how_many;
	int is_attached;
	std::vector<int> chain;
	std::vector<int> limbo;
};

Observation cpp_observe(CargoClass &cargo, const std::vector<FootClass *> &nodes)
{
	Observation o;
	o.quantity = cargo.Quantity;
	o.attached_id = cpp_id((ObjectClass *)cargo.Attached_Object());
	o.how_many = cargo.How_Many();
	o.is_attached = cargo.Is_Something_Attached() ? 1 : 0;
	o.chain = cpp_chain(cargo);
	for (size_t i = 0; i < nodes.size(); i++) {
		o.limbo.push_back(nodes[i]->LimboCalls);
	}
	return o;
}

Observation rust_observe(void *cargo, const std::vector<void *> &nodes)
{
	Observation o;
	o.quantity = cnc_cargo_td_quantity(cargo);
	void *attached = cnc_cargo_td_attached(cargo);
	o.attached_id = attached ? cnc_cargo_td_node_id(attached) : -1;
	o.how_many = cnc_cargo_td_how_many(cargo);
	o.is_attached = cnc_cargo_td_is_something_attached(cargo);
	o.chain = rust_chain(cargo);
	for (size_t i = 0; i < nodes.size(); i++) {
		o.limbo.push_back(cnc_cargo_td_node_limbo_calls(nodes[i]));
	}
	return o;
}

void compare(const char *label, CargoClass &cargo,
	const std::vector<FootClass *> &cnodes, void *rust,
	const std::vector<void *> &rnodes)
{
	Observation a = cpp_observe(cargo, cnodes);
	Observation b = rust_observe(rust, rnodes);

	check_eq(a.quantity, b.quantity, label);
	check_eq(a.attached_id, b.attached_id, label);
	check_eq(a.how_many, b.how_many, label);
	check_eq(a.is_attached, b.is_attached, label);
	check_eq((long long)a.chain.size(), (long long)b.chain.size(), label);
	for (size_t i = 0; i < a.chain.size() && i < b.chain.size(); i++) {
		check_eq(a.chain[i], b.chain[i], label);
	}
	check_eq((long long)a.limbo.size(), (long long)b.limbo.size(), label);
	for (size_t i = 0; i < a.limbo.size() && i < b.limbo.size(); i++) {
		check_eq(a.limbo[i], b.limbo[i], label);
	}
}

void check_chain(const std::vector<int> &got, const std::vector<int> &want,
	const char *what)
{
	check_eq((long long)got.size(), (long long)want.size(), what);
	for (size_t i = 0; i < got.size() && i < want.size(); i++) {
		check_eq(got[i], want[i], what);
	}
}

int cpp_attached_id(FootClass *p)
{
	return p ? p->Id : -1;
}

void test_empty()
{
	std::printf("==> an empty hold\n");
	CargoClass cpp;
	void *rust = cnc_cargo_td_new();
	std::vector<FootClass *> cn;
	std::vector<void *> rn;

	compare("the constructor is empty", cpp, cn, rust, rn);
	check_eq(cpp.Quantity, 0, "the shipped constructor zeroes Quantity");
	check(!cpp.Attached_Object(), "nothing is attached");

	check(!cpp.Detach_Object(), "detaching an empty hold answers null");
	check(!cnc_cargo_td_detach(rust), "the Rust detach answers null");
	compare("detaching an empty hold changes nothing", cpp, cn, rust, rn);

	cnc_cargo_td_free(rust);
}

void test_attach_null()
{
	std::printf("==> Attach(NULL)\n");
	CargoClass cpp;
	void *rust = cnc_cargo_td_new();
	std::vector<FootClass *> cn;
	std::vector<void *> rn;

	cpp.Attach(0);
	cnc_cargo_td_attach(rust, 0);
	compare("Attach(NULL) is a no-op", cpp, cn, rust, rn);
	check_eq(cpp.Quantity, 0, "and leaves the count at zero");

	cnc_cargo_td_free(rust);
}

void test_attach_one()
{
	std::printf("==> one attached object\n");
	CargoClass cpp;
	void *rust = cnc_cargo_td_new();
	FootClass *a = cpp_node(1);
	void *ra = cnc_cargo_td_node_new(1);
	std::vector<FootClass *> cn{a};
	std::vector<void *> rn{ra};

	cpp.Attach(a);
	cnc_cargo_td_attach(rust, ra);
	compare("one object is the whole hold", cpp, cn, rust, rn);
	check_eq(cpp.Quantity, 1, "the count is one");
	check_eq(cpp_attached_id(a), 1, "the hold is the passed object");
	check_eq(a->LimboCalls, 1, "Attach limboed it exactly once");
	check(a->Next == 0, "its Next is clear");
	check_chain(cpp_chain(cpp), {1}, "the held chain is just the object");

	check(cpp.Detach_Object() == a, "detach answers the head");
	check(cnc_cargo_td_detach(rust) == ra, "the Rust detach answers it too");
	compare("detach empties the hold", cpp, cn, rust, rn);
	check(a->Next == 0, "detach clears the removed node's Next");

	cnc_cargo_td_node_free(ra);
	delete a;
	cnc_cargo_td_free(rust);
}

void test_lifo()
{
	std::printf("==> two attaches are LIFO\n");
	CargoClass cpp;
	void *rust = cnc_cargo_td_new();
	FootClass *a = cpp_node(1);
	FootClass *b = cpp_node(2);
	void *ra = cnc_cargo_td_node_new(1);
	void *rb = cnc_cargo_td_node_new(2);
	std::vector<FootClass *> cn{a, b};
	std::vector<void *> rn{ra, rb};

	cpp.Attach(a);
	cpp.Attach(b);
	cnc_cargo_td_attach(rust, ra);
	cnc_cargo_td_attach(rust, rb);
	compare("the second attach is the new head", cpp, cn, rust, rn);
	check_eq(cpp.Quantity, 2, "the count is two");
	check_chain(cpp_chain(cpp), {2, 1}, "the chain is 2 -> 1");
	check_eq(a->LimboCalls, 1, "the first object was limboed once");
	check_eq(b->LimboCalls, 1, "the second object was limboed once");
	check(((FootClass *)b->Next)->Id == 1, "the head links the first object");
	check(((FootClass *)b->Next)->Next == 0, "the tail's Next is clear");

	check(cpp.Detach_Object() == b, "the LIFO head detaches first");
	check(cnc_cargo_td_detach(rust) == rb, "the Rust head is the same");
	compare("after one detach", cpp, cn, rust, rn);
	check_chain(cpp_chain(cpp), {1}, "the chain is now 1");

	cnc_cargo_td_node_free(ra);
	cnc_cargo_td_node_free(rb);
	delete a;
	delete b;
	cnc_cargo_td_free(rust);
}

void test_prechain_onto_hold()
{
	std::printf("==> a pre-chained object onto a non-empty hold\n");
	CargoClass cpp;
	void *rust = cnc_cargo_td_new();
	FootClass *old = cpp_node(9);
	FootClass *a = cpp_node(1);
	FootClass *b = cpp_node(2);
	void *rold = cnc_cargo_td_node_new(9);
	void *ra = cnc_cargo_td_node_new(1);
	void *rb = cnc_cargo_td_node_new(2);
	std::vector<FootClass *> cn{old, a, b};
	std::vector<void *> rn{rold, ra, rb};

	cpp.Attach(old);
	cnc_cargo_td_attach(rust, rold);

	// The passed object already carries a chain of its own: a -> b.
	cpp_link(a, b);
	cnc_cargo_td_node_set_next(ra, rb);

	cpp.Attach(a);
	cnc_cargo_td_attach(rust, ra);
	compare("the whole passed chain is spliced", cpp, cn, rust, rn);
	check_chain(cpp_chain(cpp), {1, 2, 9}, "the chain is 1 -> 2 -> 9");
	check_eq(cpp.Quantity, 3, "the recount covers the whole chain");
	check_eq(a->LimboCalls, 1, "only the passed head is limboed");
	check_eq(b->LimboCalls, 0, "the chained node is not limboed");
	check_eq(old->LimboCalls, 1, "the old head keeps its single Limbo");

	check(cpp.Detach_Object() == a, "the chain head detaches");
	check(cnc_cargo_td_detach(rust) == ra, "the Rust chain head is the same");
	compare("after detaching the passed head", cpp, cn, rust, rn);
	check_chain(cpp_chain(cpp), {2, 9}, "the rest of the chain remains");

	cnc_cargo_td_node_free(rold);
	cnc_cargo_td_node_free(ra);
	cnc_cargo_td_node_free(rb);
	delete old;
	delete a;
	delete b;
	cnc_cargo_td_free(rust);
}

void test_prechain_only()
{
	std::printf("==> a pre-chained object onto an empty hold\n");
	CargoClass cpp;
	void *rust = cnc_cargo_td_new();
	FootClass *a = cpp_node(1);
	FootClass *b = cpp_node(2);
	void *ra = cnc_cargo_td_node_new(1);
	void *rb = cnc_cargo_td_node_new(2);
	std::vector<FootClass *> cn{a, b};
	std::vector<void *> rn{ra, rb};

	cpp_link(a, b);
	cnc_cargo_td_node_set_next(ra, rb);
	cpp.Attach(a);
	cnc_cargo_td_attach(rust, ra);
	compare("a chain attaches whole", cpp, cn, rust, rn);
	check_chain(cpp_chain(cpp), {1, 2}, "the chain is 1 -> 2");
	check_eq(cpp.Quantity, 2, "the count is the chain length");
	check_eq(b->LimboCalls, 0, "the chained node is not limboed");
	check(b->Next == 0, "the chain tail is clear");

	cnc_cargo_td_node_free(ra);
	cnc_cargo_td_node_free(rb);
	delete a;
	delete b;
	cnc_cargo_td_free(rust);
}

void test_stale_quantity_on_attach()
{
	std::printf("==> Attach recounts a stale Quantity\n");
	CargoClass cpp;
	void *rust = cnc_cargo_td_new();
	FootClass *a = cpp_node(1);
	void *ra = cnc_cargo_td_node_new(1);
	std::vector<FootClass *> cn{a};
	std::vector<void *> rn{ra};

	cpp.Quantity = 200;
	cnc_cargo_td_set_quantity(rust, 200);
	cpp.Attach(a);
	cnc_cargo_td_attach(rust, ra);
	compare("the stale count is replaced by the recount", cpp, cn, rust, rn);
	check_eq(cpp.Quantity, 1, "the recount starts at zero");

	cnc_cargo_td_node_free(ra);
	delete a;
	cnc_cargo_td_free(rust);
}

void test_detach_wrap()
{
	std::printf("==> Detach wraps an unsigned-char zero\n");
	CargoClass cpp;
	void *rust = cnc_cargo_td_new();
	FootClass *a = cpp_node(1);
	void *ra = cnc_cargo_td_node_new(1);
	std::vector<FootClass *> cn{a};
	std::vector<void *> rn{ra};

	cpp.Attach(a);
	cnc_cargo_td_attach(rust, ra);
	// The shipped field is an unsigned char: 0 - 1 wraps to 255.
	cpp.Quantity = 0;
	cnc_cargo_td_set_quantity(rust, 0);
	cpp.Detach_Object();
	cnc_cargo_td_detach(rust);
	compare("the decrement wraps", cpp, cn, rust, rn);
	check_eq(cpp.Quantity, 255, "Quantity wraps to 255");
	check(cpp.CargoHold == 0, "the hold is empty");

	cnc_cargo_td_node_free(ra);
	delete a;
	cnc_cargo_td_free(rust);
}

void test_detach_empty_keeps_count()
{
	std::printf("==> detaching an empty hold keeps a stale Quantity\n");
	CargoClass cpp;
	void *rust = cnc_cargo_td_new();
	std::vector<FootClass *> cn;
	std::vector<void *> rn;

	cpp.Quantity = 5;
	cnc_cargo_td_set_quantity(rust, 5);
	check(!cpp.Detach_Object(), "there is nothing to detach");
	check(!cnc_cargo_td_detach(rust), "the Rust side agrees");
	compare("the count is untouched", cpp, cn, rust, rn);
	check_eq(cpp.Quantity, 5, "the decrement never runs");

	cnc_cargo_td_free(rust);
}

void test_detach_does_not_recount()
{
	std::printf("==> Detach decrements without a recount\n");
	CargoClass cpp;
	void *rust = cnc_cargo_td_new();
	FootClass *a = cpp_node(1);
	FootClass *b = cpp_node(2);
	void *ra = cnc_cargo_td_node_new(1);
	void *rb = cnc_cargo_td_node_new(2);
	std::vector<FootClass *> cn{a, b};
	std::vector<void *> rn{ra, rb};

	cpp_link(a, b);
	cnc_cargo_td_node_set_next(ra, rb);
	cpp.Attach(a);
	cnc_cargo_td_attach(rust, ra);
	check_eq(cpp.Quantity, 2, "the attach counted the chain");

	cpp.Quantity = 7;
	cnc_cargo_td_set_quantity(rust, 7);
	cpp.Detach_Object();
	cnc_cargo_td_detach(rust);
	compare("the decrement is one, not a recount", cpp, cn, rust, rn);
	check_eq(cpp.Quantity, 6, "7 becomes 6, not 1");
	check_chain(cpp_chain(cpp), {2}, "only the head was removed");

	cnc_cargo_td_node_free(ra);
	cnc_cargo_td_node_free(rb);
	delete a;
	delete b;
	cnc_cargo_td_free(rust);
}

void test_attached_ignores_count()
{
	std::printf("==> Attached_Object reads the hold, not the count\n");
	CargoClass cpp;
	void *rust = cnc_cargo_td_new();
	FootClass *a = cpp_node(1);
	void *ra = cnc_cargo_td_node_new(1);
	std::vector<FootClass *> cn{a};
	std::vector<void *> rn{ra};

	cpp.Attach(a);
	cnc_cargo_td_attach(rust, ra);
	cpp.Quantity = 0;
	cnc_cargo_td_set_quantity(rust, 0);
	compare("the hold survives a zero count", cpp, cn, rust, rn);
	check_eq(cpp.How_Many(), 0, "How_Many reports the zero count");
	check(cpp.Is_Something_Attached(), "but the hold is present");
	check(cpp.Attached_Object() == a, "and Attached_Object answers it");

	cnc_cargo_td_node_free(ra);
	delete a;
	cnc_cargo_td_free(rust);
}

} // namespace

int main()
{
	std::printf("==> CargoClass (Tiberian Dawn) differential test\n");
	test_empty();
	test_attach_null();
	test_attach_one();
	test_lifo();
	test_prechain_onto_hold();
	test_prechain_only();
	test_stale_quantity_on_attach();
	test_detach_wrap();
	test_detach_empty_keeps_count();
	test_detach_does_not_recount();
	test_attached_ignores_count();
	std::printf("%s: %d checks, %d failures\n",
		failures ? "FAILURES" : "all ok", checks, failures);
	return failures == 0 ? 0 : 1;
}
