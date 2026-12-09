// Differential harness for the Tiberian Dawn `LayerClass`.
//
// The C++ side is the shipped `LAYER.CPP` over the closure stub; the Rust side
// is `rust/cnc_layer_td`. Both are driven with the same submissions, the same
// sort flags and the same `Sort_Y` keys, and every observed value is checked
// against the shipped arithmetic and against the other side: the initial zero
// state, the growth step, the strict insertion point, the single-pass sort, the
// unsigned coordinate comparison and `Init`'s clear.
//
// The object key is the de-virtualised `Sort_Y`: the shipped object model's
// virtual dispatch is not migrated, so both sides are handed the key each
// object would report.

#define protected public
#define private public
#include "layer.h"
#undef private
#undef protected

#include <cstdint>
#include <cstdio>
#include <vector>

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_layer_td_create(void);
void cnc_layer_td_destroy(void *layer);
void cnc_layer_td_init(void *layer);
void *cnc_layer_td_object_create(uint32_t sort_y);
void cnc_layer_td_object_destroy(void *object);
void cnc_layer_td_object_set_sort_y(void *object, uint32_t sort_y);
uint32_t cnc_layer_td_object_sort_y(const void *object);
int cnc_layer_td_submit(void *layer, const void *object, int sort);
int cnc_layer_td_sorted_add(void *layer, const void *object);
void cnc_layer_td_sort(void *layer);
int cnc_layer_td_count(const void *layer);
uint32_t cnc_layer_td_length(const void *layer);
int cnc_layer_td_growth_step(const void *layer);
int cnc_layer_td_is_allocated(const void *layer);
uint32_t cnc_layer_td_sort_y_at(const void *layer, int index);
void *cnc_layer_td_object_at(const void *layer, int index);
}

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void check_eq(long expected, long actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %ld, got %ld)\n",
			case_index, what, expected, actual);
	}
}

enum { SAMPLE = 8 };

struct Snapshot {
	long count;
	long length;
	long growth;
	long allocated;
	long key[SAMPLE];
	long present[SAMPLE];
};

Snapshot from_cpp(LayerClass &layer)
{
	Snapshot s;
	s.count = layer.Count();
	s.length = (long)layer.Length();
	s.growth = layer.GrowthStep;
	s.allocated = layer.IsAllocated ? 1 : 0;
	for (int i = 0; i < SAMPLE; i++) {
		ObjectClass *object = (i < s.count) ? layer[i] : 0;
		s.present[i] = object ? 1 : 0;
		s.key[i] = object ? (long)object->SortY : -1;
	}
	return s;
}

Snapshot from_rust(void *layer)
{
	Snapshot s;
	s.count = cnc_layer_td_count(layer);
	s.length = (long)cnc_layer_td_length(layer);
	s.growth = cnc_layer_td_growth_step(layer);
	s.allocated = cnc_layer_td_is_allocated(layer);
	for (int i = 0; i < SAMPLE; i++) {
		void *object = (i < s.count) ? cnc_layer_td_object_at(layer, i) : 0;
		s.present[i] = object ? 1 : 0;
		s.key[i] = object ? (long)cnc_layer_td_sort_y_at(layer, i) : -1;
	}
	return s;
}

// Every recorded value is checked against the shipped expectation, on each
// side, and then against the other side.
void check_snapshot(const Snapshot &s, const char *side, long count, long length,
	bool allocated, const std::vector<long> &want)
{
	char what[160];

	std::snprintf(what, sizeof(what), "%s: Count() is the shipped count", side);
	check_eq(count, s.count, what);
	std::snprintf(what, sizeof(what), "%s: Length() is the shipped VectorMax", side);
	check_eq(length, s.length, what);
	std::snprintf(what, sizeof(what), "%s: GrowthStep is the shipped 10", side);
	check_eq(10, s.growth, what);
	std::snprintf(what, sizeof(what), "%s: IsAllocated is the shipped state", side);
	check_eq(allocated ? 1 : 0, s.allocated, what);

	for (int i = 0; i < SAMPLE; i++) {
		long expected = (i < (int)want.size()) ? want[i] : -1;
		std::snprintf(what, sizeof(what), "%s: element %d key", side, i);
		check_eq(expected, s.key[i], what);
		std::snprintf(what, sizeof(what), "%s: element %d presence", side, i);
		check_eq(expected >= 0 ? 1 : 0, s.present[i], what);
	}
}

void check_pair(const Snapshot &cpp, const Snapshot &rust)
{
	check_eq(cpp.count, rust.count, "Count agrees");
	check_eq(cpp.length, rust.length, "Length agrees");
	check_eq(cpp.growth, rust.growth, "GrowthStep agrees");
	check_eq(cpp.allocated, rust.allocated, "IsAllocated agrees");
	for (int i = 0; i < SAMPLE; i++) {
		check_eq(cpp.key[i], rust.key[i], "element key agrees");
		check_eq(cpp.present[i], rust.present[i], "element presence agrees");
	}
}

void check_case(const char *name, LayerClass &cpp, void *rust, long count,
	long length, bool allocated, const std::vector<long> &want)
{
	case_index++;
	Snapshot a = from_cpp(cpp);
	Snapshot b = from_rust(rust);
	char label[128];
	std::snprintf(label, sizeof(label), "%s (C++)", name);
	check_snapshot(a, label, count, length, allocated, want);
	std::snprintf(label, sizeof(label), "%s (Rust)", name);
	check_snapshot(b, label, count, length, allocated, want);
	check_pair(a, b);
}

struct Pair {
	LayerClass cpp;
	void *rust;
	std::vector<ObjectClass *> cpp_objects;
	std::vector<void *> rust_objects;

	Pair() : cpp(), rust(cnc_layer_td_create()) {}

	~Pair()
	{
		for (size_t i = 0; i < cpp_objects.size(); i++) {
			delete cpp_objects[i];
		}
		for (size_t i = 0; i < rust_objects.size(); i++) {
			cnc_layer_td_object_destroy(rust_objects[i]);
		}
		cnc_layer_td_destroy(rust);
	}

	void submit_pair(long key, bool sort)
	{
		ObjectClass *co = new ObjectClass();
		co->SortY = (uint32_t)key;
		cpp_objects.push_back(co);
		bool cpp_ok = cpp.Submit(co, sort);

		void *ro = cnc_layer_td_object_create((uint32_t)key);
		rust_objects.push_back(ro);
		int rust_ok = cnc_layer_td_submit(rust, ro, sort ? 1 : 0);

		check_eq(cpp_ok ? 1 : 0, rust_ok, "Submit return agrees");
		check_eq(1, cpp_ok ? 1 : 0, "Submit accepted the object");
	}

	void sorted_add_pair(long key)
	{
		ObjectClass *co = new ObjectClass();
		co->SortY = (uint32_t)key;
		cpp_objects.push_back(co);
		int cpp_ok = cpp.Sorted_Add(co);

		void *ro = cnc_layer_td_object_create((uint32_t)key);
		rust_objects.push_back(ro);
		int rust_ok = cnc_layer_td_sorted_add(rust, ro);

		check_eq(cpp_ok, rust_ok, "Sorted_Add return agrees");
		check_eq(1, cpp_ok, "Sorted_Add accepted the object");
	}

	void sort_pair()
	{
		cpp.Sort();
		cnc_layer_td_sort(rust);
	}

	void init_pair()
	{
		cpp.Init();
		cnc_layer_td_init(rust);
	}
};

void case_fresh()
{
	Pair p;
	check_case("fresh", p.cpp, p.rust, 0, 0, false, std::vector<long>());
}

void case_unsorted_submit()
{
	Pair p;
	p.submit_pair(30, false);
	p.submit_pair(10, false);
	p.submit_pair(20, false);
	check_case("unsorted submit", p.cpp, p.rust, 3, 10, true,
		std::vector<long>{30, 10, 20});
}

void case_sorted_submit()
{
	Pair p;
	p.submit_pair(30, true);
	p.submit_pair(10, true);
	p.submit_pair(20, true);
	p.submit_pair(15, true);
	check_case("sorted submit", p.cpp, p.rust, 4, 10, true,
		std::vector<long>{10, 15, 20, 30});
}

void case_equal_keys()
{
	Pair p;
	p.submit_pair(5, true);
	p.submit_pair(5, true);
	p.submit_pair(7, true);
	check_case("equal keys", p.cpp, p.rust, 3, 10, true,
		std::vector<long>{5, 5, 7});
}

void case_equal_keys_middle()
{
	Pair p;
	p.submit_pair(5, true);
	p.submit_pair(7, true);
	p.submit_pair(5, true);
	check_case("equal key before greater", p.cpp, p.rust, 3, 10, true,
		std::vector<long>{5, 5, 7});
}

void case_sorted_add_direct()
{
	Pair p;
	p.sorted_add_pair(9);
	p.sorted_add_pair(3);
	p.sorted_add_pair(6);
	p.sorted_add_pair(1);
	check_case("direct Sorted_Add", p.cpp, p.rust, 4, 10, true,
		std::vector<long>{1, 3, 6, 9});
}

void case_sort_one_pass()
{
	Pair p;
	p.submit_pair(30, false);
	p.submit_pair(20, false);
	p.submit_pair(10, false);
	check_case("before sort", p.cpp, p.rust, 3, 10, true,
		std::vector<long>{30, 20, 10});

	p.sort_pair();
	check_case("after one sort pass", p.cpp, p.rust, 3, 10, true,
		std::vector<long>{20, 10, 30});

	p.sort_pair();
	check_case("after two sort passes", p.cpp, p.rust, 3, 10, true,
		std::vector<long>{10, 20, 30});
}

void case_sort_equal_keys()
{
	Pair p;
	p.submit_pair(5, false);
	p.submit_pair(5, false);
	p.submit_pair(1, false);
	p.sort_pair();
	check_case("sort equal keys", p.cpp, p.rust, 3, 10, true,
		std::vector<long>{5, 1, 5});
}

void case_unsigned_keys()
{
	Pair p;
	p.submit_pair(0x80000000L, false);
	p.submit_pair(1, false);
	p.sort_pair();
	check_case("unsigned one pass", p.cpp, p.rust, 2, 10, true,
		std::vector<long>{1, 0x80000000L});

	Pair q;
	q.submit_pair(0x80000000L, true);
	q.submit_pair(1, true);
	check_case("unsigned sorted insert", q.cpp, q.rust, 2, 10, true,
		std::vector<long>{1, 0x80000000L});
}

void case_growth()
{
	Pair p;
	for (int key = 19; key >= 0; key--) {
		p.submit_pair(key, true);
	}
	std::vector<long> want;
	for (int key = 0; key < 20; key++) {
		want.push_back(key);
	}
	check_case("twenty sorted inserts", p.cpp, p.rust, 20, 20, true, want);

	Pair q;
	for (int key = 20; key >= 0; key--) {
		q.submit_pair(key, true);
	}
	want.clear();
	for (int key = 0; key < 21; key++) {
		want.push_back(key);
	}
	check_case("twenty-one sorted inserts", q.cpp, q.rust, 21, 30, true, want);
}

void case_init_clears()
{
	Pair p;
	p.submit_pair(3, false);
	p.submit_pair(1, false);
	p.submit_pair(2, false);
	check_case("before Init", p.cpp, p.rust, 3, 10, true,
		std::vector<long>{3, 1, 2});

	p.init_pair();
	check_case("after Init", p.cpp, p.rust, 0, 0, false, std::vector<long>());

	p.submit_pair(9, true);
	check_case("after submit following Init", p.cpp, p.rust, 1, 10, true,
		std::vector<long>{9});
}

} // namespace

int main()
{
	case_fresh();
	case_unsorted_submit();
	case_sorted_submit();
	case_equal_keys();
	case_equal_keys_middle();
	case_sorted_add_direct();
	case_sort_one_pass();
	case_sort_equal_keys();
	case_unsigned_keys();
	case_growth();
	case_init_clears();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
