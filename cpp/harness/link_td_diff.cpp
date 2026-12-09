// Differential test: the shipped `TIBERIANDAWN/LINK.CPP` against the cpp2rust
// translation of the same source.
//
// Both sides start from the shipped default constructor (`LINK.CPP:67-70`,
// `{ Zap(); }`) and are driven through the same sequence: `Add` (insert after
// the named node, `LINK.CPP:280-305`), `Add_Head` (`320-337`), `Add_Tail`
// (`353-375`), the two scans (`227-244`, `253-270`), `Remove` (`390-410`),
// `operator=`, the copy constructor, `Zap`, and finally the destructor's
// `Remove()` side effect (`110-113`). After every step the harness maps each
// side's node addresses onto indices and compares every live node's `Next`
// and `Prev`, plus whatever pointer the operation returned.
//
// The list has no separate head object -- it is implicit in the nodes -- so a
// node's address is its identity, and the mapping is how two different address
// spaces are compared. The returned pointer is part of the contract:
// `Add`/`Add_Tail` return the head, `Add_Head` returns the node itself,
// `Remove` returns the *new head* (NULL when the node was the only one), and
// the TD `operator=` (`LINK.CPP:162-166`) returns **the source** -- it has no
// self-assignment check, unlike the Red Alert twin's, so the self-assignment
// step below nets out through `Remove(); Add(this);` instead of returning
// early.
//
// The C++ side is `cpp/extracted/link_td/link.cpp` over `linkstub_td.h`'s
// `NULL` -- the umbrella's only contribution to the unit, measured
// (`LINK.CPP:334,367`).
//
// This is the Tiberian Dawn copy; the Red Alert twin harness is
// `link_diff.cpp`.
//
// Build (from the repository root):
//   clang++ -std=c++14 -O2 -Icpp/extracted/link_td -Icpp/harness \
//     cpp/harness/link_td_diff.cpp cpp/extracted/link_td/link.cpp \
//     rust/target/release/libcnc_link_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_link_td_diff
#include "link.h"

#include <cstdio>

extern "C" {
	void *cnc_link_td_create(void);
	void cnc_link_td_destroy(void *link);
	void *cnc_link_td_copy(void *link);
	void *cnc_link_td_add(void *link, void *list);
	void *cnc_link_td_add_head(void *link, void *list);
	void *cnc_link_td_add_tail(void *link, void *list);
	void *cnc_link_td_remove(void *link);
	void *cnc_link_td_head(void *link);
	void *cnc_link_td_tail(void *link);
	void *cnc_link_td_next(void *link);
	void *cnc_link_td_prev(void *link);
	void cnc_link_td_zap(void *link);
	void *cnc_link_td_assign(void *dst, void *src);
}

static const int COUNT = 12;

struct Fixture {
	LinkClass *c[COUNT];
	void *r[COUNT];
	bool alive[COUNT];
};

static int Checks = 0;
static int Failures = 0;
static const char *CurrentStep = "";

static void Check(const char *field, long long cpp_value, long long rust_value)
{
	Checks++;
	if (cpp_value != rust_value) {
		Failures++;
		std::printf("FAIL %s: %s C++=%lld Rust=%lld\n",
			CurrentStep, field, cpp_value, rust_value);
	}
}

static int CppIndex(LinkClass *p, LinkClass *const *nodes, bool const *alive)
{
	if (p == 0) return -1;
	for (int i = 0; i < COUNT; i++) {
		if (alive[i] && nodes[i] == p) return i;
	}
	return -2;
}

static int RustIndex(void *p, void *const *nodes, bool const *alive)
{
	if (p == 0) return -1;
	for (int i = 0; i < COUNT; i++) {
		if (alive[i] && nodes[i] == p) return i;
	}
	return -2;
}

// Every live node's two pointers, resolved to indices. A stale pointer would
// map to -2 on either side and fail the comparison.
static void CompareNodes(Fixture const &f, const char *step)
{
	CurrentStep = step;
	for (int i = 0; i < COUNT; i++) {
		if (!f.alive[i]) continue;
		Check("Next",
			CppIndex(f.c[i]->Get_Next(), f.c, f.alive),
			RustIndex(cnc_link_td_next(f.r[i]), f.r, f.alive));
		Check("Prev",
			CppIndex(f.c[i]->Get_Prev(), f.c, f.alive),
			RustIndex(cnc_link_td_prev(f.r[i]), f.r, f.alive));
	}
}

static void CompareResult(const char *what, LinkClass *cpp, void *rust,
                          Fixture const &f)
{
	Check(what,
		CppIndex(cpp, f.c, f.alive),
		RustIndex(rust, f.r, f.alive));
}

static void Init(Fixture &f)
{
	for (int i = 0; i < COUNT; i++) {
		f.c[i] = new LinkClass;
		f.r[i] = cnc_link_td_create();
		f.alive[i] = true;
	}
}

// Replace one dead-or-fresh slot with a new default-constructed node on both
// sides. Used before the destructor section reuses early slots.
static void Reset(Fixture &f, int i)
{
	if (f.alive[i]) {
		delete f.c[i];
		cnc_link_td_destroy(f.r[i]);
	}
	f.c[i] = new LinkClass;
	f.r[i] = cnc_link_td_create();
	f.alive[i] = true;
}

int main(void)
{
	Fixture f;
	Init(f);

	// The shipped default constructor: both pointers NULL.
	CompareNodes(f, "fresh nodes");

	// Add inserts after the named node; the return is the head, walked back
	// from the inserted node with `Prev`.
	CompareResult("n1.Add(n0) returns head n0",
		&f.c[1]->Add(*f.c[0]), cnc_link_td_add(f.r[1], f.r[0]), f);
	CompareNodes(f, "n1 after n0");

	CompareResult("n2.Add(n0) returns head n0",
		&f.c[2]->Add(*f.c[0]), cnc_link_td_add(f.r[2], f.r[0]), f);
	CompareNodes(f, "n2 inserted after n0, before n1");

	CompareResult("n3.Add_Tail(n0) returns head n0",
		&f.c[3]->Add_Tail(*f.c[0]), cnc_link_td_add_tail(f.r[3], f.r[0]), f);
	CompareNodes(f, "n3 at the tail");

	CompareResult("n4.Add_Head(n0) returns n4",
		&f.c[4]->Add_Head(*f.c[0]), cnc_link_td_add_head(f.r[4], f.r[0]), f);
	CompareNodes(f, "n4 at the head");

	// The two scans, from the middle, the head and the tail.
	CompareResult("n0.Head_Of_List", &f.c[0]->Head_Of_List(),
		cnc_link_td_head(f.r[0]), f);
	CompareResult("n2.Head_Of_List", &f.c[2]->Head_Of_List(),
		cnc_link_td_head(f.r[2]), f);
	CompareResult("n0.Tail_Of_List", &f.c[0]->Tail_Of_List(),
		cnc_link_td_tail(f.r[0]), f);
	CompareResult("n3.Tail_Of_List", &f.c[3]->Tail_Of_List(),
		cnc_link_td_tail(f.r[3]), f);
	CompareResult("n4.Tail_Of_List", &f.c[4]->Tail_Of_List(),
		cnc_link_td_tail(f.r[4]), f);

	// Remove a middle node: the neighbours are joined, the head is unchanged.
	CompareResult("Remove middle n2 returns head n4",
		f.c[2]->Remove(), cnc_link_td_remove(f.r[2]), f);
	CompareNodes(f, "n2 removed from the middle");

	// Remove the head: the new head is the old tail's Head_Of_List.
	CompareResult("Remove head n4 returns n0",
		f.c[4]->Remove(), cnc_link_td_remove(f.r[4]), f);
	CompareNodes(f, "n4 removed from the head");

	// Now n0 <-> n1 <-> n3; remove the head again.
	CompareResult("Remove head n0 returns n1",
		f.c[0]->Remove(), cnc_link_td_remove(f.r[0]), f);
	CompareNodes(f, "n0 removed, two nodes left");

	// The head of a two-node list removes to its successor.
	CompareResult("Remove head n1 returns n3",
		f.c[1]->Remove(), cnc_link_td_remove(f.r[1]), f);
	CompareNodes(f, "n1 removed, one node left");

	// The only node removes to NULL -- the shipped `head == this && tail ==
	// this` branch, which is not a success flag.
	CompareResult("Remove last node returns NULL",
		f.c[3]->Remove(), cnc_link_td_remove(f.r[3]), f);
	CompareNodes(f, "all nodes unlinked");

	// Rebuild and exercise operator= and the copy constructor.
	CompareResult("n5.Add(n6)",
		&f.c[5]->Add(*f.c[6]), cnc_link_td_add(f.r[5], f.r[6]), f);
	CompareResult("n7.Add(n6)",
		&f.c[7]->Add(*f.c[6]), cnc_link_td_add(f.r[7], f.r[6]), f);
	CompareNodes(f, "n6 <-> n7 <-> n5");

	// Assignment removes the destination from its list, then inserts it after
	// the source; the TD operator= returns the *source* (`LINK.CPP:166`),
	// not the destination and not the head.
	CompareResult("n5 = n7 returns n7",
		&(*f.c[5] = *f.c[7]), cnc_link_td_assign(f.r[5], f.r[7]), f);
	CompareNodes(f, "n5 moved after n7");

	// The TD operator= has no self-assignment check: `Remove(); Add(this);`
	// nets out to the same list, and the expression's value is `this`.
	CompareResult("n5 = n5 returns n5",
		&(*f.c[5] = *f.c[5]), cnc_link_td_assign(f.r[5], f.r[5]), f);
	CompareNodes(f, "self-assignment nets out to the same list");

	// Assigning the head moves it after the source; the value is the head's
	// source, `n7`.
	CompareResult("n6 = n7 returns n7",
		&(*f.c[6] = *f.c[7]), cnc_link_td_assign(f.r[6], f.r[7]), f);
	CompareNodes(f, "n6 moved after n7");

	// Copy constructor: a fresh node inserted after the source.
	delete f.c[8];
	cnc_link_td_destroy(f.r[8]);
	f.c[8] = new LinkClass(*f.c[7]);
	f.r[8] = cnc_link_td_copy(f.r[7]);
	CompareNodes(f, "copy of n7 inserted after it");

	// Copy of a lone node grows a two-node list.
	Reset(f, 9);
	Reset(f, 10);
	delete f.c[10];
	cnc_link_td_destroy(f.r[10]);
	f.c[10] = new LinkClass(*f.c[9]);
	f.r[10] = cnc_link_td_copy(f.r[9]);
	CompareNodes(f, "copy of lone n9");

	// Zap clears only this node's pointers; the neighbour keeps its one-way
	// reference until Remove repairs it.
	f.c[9]->Zap();
	cnc_link_td_zap(f.r[9]);
	CompareNodes(f, "n9 zapped");

	CompareResult("Remove n10 returns head n9",
		f.c[10]->Remove(), cnc_link_td_remove(f.r[10]), f);
	CompareNodes(f, "n10 removed after zapped n9");
	CompareResult("Remove sole n9 returns NULL",
		f.c[9]->Remove(), cnc_link_td_remove(f.r[9]), f);
	CompareNodes(f, "n9 removed");

	// The destructor is the shipped `Remove()`: deleting the head pulls its
	// successor's Prev to NULL, deleting the tail pulls its predecessor's Next.
	Reset(f, 0);
	Reset(f, 1);
	Reset(f, 2);
	CompareResult("n1.Add(n0)",
		&f.c[1]->Add(*f.c[0]), cnc_link_td_add(f.r[1], f.r[0]), f);
	CompareResult("n2.Add_Tail(n0)",
		&f.c[2]->Add_Tail(*f.c[0]), cnc_link_td_add_tail(f.r[2], f.r[0]), f);
	CompareNodes(f, "three-node chain for the destructor");

	f.alive[0] = false;
	delete f.c[0];
	cnc_link_td_destroy(f.r[0]);
	f.c[0] = 0;
	f.r[0] = 0;
	CompareNodes(f, "destructor removed the head n0");

	f.alive[2] = false;
	delete f.c[2];
	cnc_link_td_destroy(f.r[2]);
	f.c[2] = 0;
	f.r[2] = 0;
	CompareNodes(f, "destructor removed the tail n2");

	f.alive[1] = false;
	delete f.c[1];
	cnc_link_td_destroy(f.r[1]);
	f.c[1] = 0;
	f.r[1] = 0;
	CompareNodes(f, "destructor removed the last node n1");

	// Remaining nodes: 8 (linked into the n6/n7 chain), 3..7, 11. Destroy
	// them in an order where each removal's neighbours are still alive.
	for (int i = 0; i < COUNT; i++) {
		if (i == 8) continue;
		if (f.alive[i]) {
			f.alive[i] = false;
			delete f.c[i];
			cnc_link_td_destroy(f.r[i]);
			f.c[i] = 0;
			f.r[i] = 0;
		}
	}
	f.alive[8] = false;
	delete f.c[8];
	cnc_link_td_destroy(f.r[8]);

	std::printf("%s: %d checks, %d failures\n",
		Failures == 0 ? "all ok" : "FAILED", Checks, Failures);
	return Failures == 0 ? 0 : 1;
}
