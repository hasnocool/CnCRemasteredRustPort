// Differential harness for the Red Alert `LayerClass`.
//
// The C++ side is the shipped `LayerClass::Submit`, `Sort` and `Sorted_Add`
// over the closure stub (`cpp/extracted/layer/layerstub.h`: the flattened
// `DynamicVectorClass<ObjectClass *>` and the reached `ObjectClass` members).
// The Rust side is `rust/cnc_layer`. Both are driven with the same coordinates
// and the same sequence of calls, and every resulting order, count, capacity
// and admission decision is checked against the shipped arithmetic and against
// the other side.
//
// The shipped facts the cases pin, read off the vendor source:
//
//   * `Sort` is a single bubble pass (`LAYER.CPP:89-103`), not a full sort;
//   * `Sorted_Add` stops at the first `operator >` (`LAYER.CPP:146-153`), so
//     equal elements are inserted after the equal ones (`OBJECT.H:143`);
//   * `Submit(sort)` picks `Sorted_Add` or `Add` (`LAYER.CPP:59-64`);
//   * the growth step is 10 (`VECTOR.H:455`) and the default size is 0
//     (`VECTOR.H:451`); the admission test is `ActiveCount >= Length()` then
//     `(IsAllocated || !VectorMax) && GrowthStep > 0` (`VECTOR.H:539-570`);
//   * `Init` is `Clear()` (`LAYER.H:51`, `VECTOR.H:151`).

#include "layer.h"

#include <cstdint>
#include <cstdio>
#include <vector>

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_layer_create(uint32_t size);
void cnc_layer_destroy(void *layer);
void *cnc_layer_object_create(uint32_t coord);
void cnc_layer_object_destroy(void *object);
uint32_t cnc_layer_object_coord(const void *object);
int cnc_layer_submit(void *layer, const void *object, int sort);
int cnc_layer_sorted_add(void *layer, const void *object);
void cnc_layer_sort(void *layer);
void cnc_layer_init(void *layer);
int cnc_layer_count(const void *layer);
uint32_t cnc_layer_length(const void *layer);
int cnc_layer_growth_step(const void *layer);
int cnc_layer_set_growth_step(void *layer, int step);
int cnc_layer_coord_at(const void *layer, uint32_t index);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;

void check_eq(int expected, int actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL %s: expected %d, got %d\n", what, expected, actual);
	}
}

// Both sides get the same expected value, so a wrong expectation fails twice.
void check_both(int expected, int cpp_value, int rust_value, const char *what)
{
	check_eq(expected, cpp_value, what);
	check_eq(expected, rust_value, what);
}

// A layer element on each side, kept alive while the layer stores its pointer.
struct Element {
	ObjectClass cpp;
	void *rust;
	explicit Element(int coord)
	{
		cpp.Coord = (COORDINATE)coord;
		rust = cnc_layer_object_create((uint32_t)coord);
	}
	~Element() { cnc_layer_object_destroy(rust); }
};

int cpp_coord_at(LayerClass &layer, int index)
{
	return (int)layer[(unsigned)index]->Coord;
}

int rust_coord_at(void *layer, int index)
{
	return (int)cnc_layer_coord_at(layer, (uint32_t)index);
}

int cpp_count(LayerClass &layer) { return layer.Count(); }
int rust_count(void *layer) { return cnc_layer_count(layer); }

int cpp_length(LayerClass &layer) { return (int)layer.Length(); }
int rust_length(void *layer) { return (int)cnc_layer_length(layer); }

int cpp_growth(LayerClass &layer) { return layer.Growth_Step(); }
int rust_growth(void *layer) { return cnc_layer_growth_step(layer); }

void check_order(LayerClass &cpp_layer, void *rust_layer,
	const std::vector<int> &expected, const char *what)
{
	check_both((int)expected.size(), cpp_count(cpp_layer), rust_count(rust_layer), what);
	for (size_t i = 0; i < expected.size(); i++) {
		check_both(expected[i], cpp_coord_at(cpp_layer, (int)i),
			rust_coord_at(rust_layer, (int)i), what);
	}
}

// Create one element on each side and submit it with the same mode.
int submit_both(LayerClass &cpp_layer, void *rust_layer, Element &element,
	bool sort, const char *what)
{
	int cpp_rc = cpp_layer.Submit(&element.cpp, sort) ? 1 : 0;
	int rust_rc = cnc_layer_submit(rust_layer, element.rust, sort ? 1 : 0);
	check_eq(cpp_rc, rust_rc, what);
	return cpp_rc;
}

int sorted_add_both(LayerClass &cpp_layer, void *rust_layer, Element &element,
	const char *what)
{
	int cpp_rc = cpp_layer.Sorted_Add(&element.cpp) ? 1 : 0;
	int rust_rc = cnc_layer_sorted_add(rust_layer, element.rust);
	check_eq(cpp_rc, rust_rc, what);
	return cpp_rc;
}

// `LayerClass` has no size constructor (the shipped header declares none), so
// the C++ side reaches the sized state with the public `Resize`, which
// allocates exactly as the vector constructor does.
void cpp_size_layer(LayerClass &layer, int size)
{
	layer.Resize((unsigned)size);
}

} // namespace

int main()
{
	// --- the default layer ------------------------------------------------

	{
		std::printf("==> the default layer is the shipped empty vector\n");
		LayerClass cpp_layer;
		void *rust_layer = cnc_layer_create(0);

		check_both(0, cpp_count(cpp_layer), rust_count(rust_layer), "default Count");
		check_both(0, cpp_length(cpp_layer), rust_length(rust_layer), "default Length");
		check_both(10, cpp_growth(cpp_layer), rust_growth(rust_layer),
			"VECTOR.H:455 growth step is 10");
		check_both(0, (int)cpp_layer.Length(), (int)cnc_layer_length(rust_layer),
			"default VectorMax");

		cnc_layer_destroy(rust_layer);
	}

	// --- unsorted Submit --------------------------------------------------

	{
		std::printf("==> unsorted Submit appends in submission order\n");
		LayerClass cpp_layer;
		void *rust_layer = cnc_layer_create(0);
		Element a(30), b(10), c(20);

		submit_both(cpp_layer, rust_layer, a, false, "first Add");
		submit_both(cpp_layer, rust_layer, b, false, "second Add");
		submit_both(cpp_layer, rust_layer, c, false, "third Add");

		check_order(cpp_layer, rust_layer, {30, 10, 20}, "append order");
		check_both(3, cpp_count(cpp_layer), rust_count(rust_layer), "three active");
		check_both(10, cpp_length(cpp_layer), rust_length(rust_layer),
			"the first add grew 0+10");

		cnc_layer_destroy(rust_layer);
	}

	// --- one bubble pass --------------------------------------------------

	{
		std::printf("==> Sort is one bubble pass, not a full sort\n");
		LayerClass cpp_layer;
		void *rust_layer = cnc_layer_create(0);
		Element a(30), b(20), c(10);
		cpp_layer.Submit(&a.cpp, false);
		cpp_layer.Submit(&b.cpp, false);
		cpp_layer.Submit(&c.cpp, false);
		cnc_layer_submit(rust_layer, a.rust, 0);
		cnc_layer_submit(rust_layer, b.rust, 0);
		cnc_layer_submit(rust_layer, c.rust, 0);

		cpp_layer.Sort();
		cnc_layer_sort(rust_layer);

		// index 0: 20<30 swaps -> [20,30,10]; index 1: 10<30 swaps ->
		// [20,10,30]. A full sort would leave [10,20,30].
		check_order(cpp_layer, rust_layer, {20, 10, 30}, "one pass only");
	}

	{
		std::printf("==> a pass that starts sorted does not reorder\n");
		LayerClass cpp_layer;
		void *rust_layer = cnc_layer_create(0);
		Element a(10), b(30), c(20);
		cpp_layer.Submit(&a.cpp, false);
		cpp_layer.Submit(&b.cpp, false);
		cpp_layer.Submit(&c.cpp, false);
		cnc_layer_submit(rust_layer, a.rust, 0);
		cnc_layer_submit(rust_layer, b.rust, 0);
		cnc_layer_submit(rust_layer, c.rust, 0);

		cpp_layer.Sort();
		cnc_layer_sort(rust_layer);
		check_order(cpp_layer, rust_layer, {10, 20, 30}, "30<20 swaps at index 1");
	}

	{
		std::printf("==> Sort of zero or one element does nothing\n");
		LayerClass cpp_layer;
		void *rust_layer = cnc_layer_create(0);
		cpp_layer.Sort();
		cnc_layer_sort(rust_layer);
		check_both(0, cpp_count(cpp_layer), rust_count(rust_layer), "empty sort");

		Element only(7);
		cpp_layer.Submit(&only.cpp, false);
		cnc_layer_submit(rust_layer, only.rust, 0);
		cpp_layer.Sort();
		cnc_layer_sort(rust_layer);
		check_order(cpp_layer, rust_layer, {7}, "single element untouched");
		cnc_layer_destroy(rust_layer);
	}

	// --- sorted insertion -------------------------------------------------

	{
		std::printf("==> Sorted_Add inserts after equal elements\n");
		LayerClass cpp_layer;
		void *rust_layer = cnc_layer_create(0);
		Element ten(10), thirty(30), twenty(20), twenty_again(20);

		check_both(1, sorted_add_both(cpp_layer, rust_layer, ten, "add 10"),
			sorted_add_both(cpp_layer, rust_layer, thirty, "add 30"),
			"Sorted_Add reports success");
		check_order(cpp_layer, rust_layer, {10, 30}, "initial order");

		sorted_add_both(cpp_layer, rust_layer, twenty, "insert 20");
		check_order(cpp_layer, rust_layer, {10, 20, 30}, "inserted between");

		sorted_add_both(cpp_layer, rust_layer, twenty_again, "insert 20 again");
		check_order(cpp_layer, rust_layer, {10, 20, 20, 30},
			"the first strictly greater element is 30, so equal 20 goes after");
		check_both(4, cpp_count(cpp_layer), rust_count(rust_layer), "four active");
		cnc_layer_destroy(rust_layer);
	}

	{
		std::printf("==> Sorted_Add inserts at the front\n");
		LayerClass cpp_layer;
		void *rust_layer = cnc_layer_create(0);
		Element twenty(20), thirty(30), ten(10);
		cpp_layer.Sorted_Add(&twenty.cpp);
		cpp_layer.Sorted_Add(&thirty.cpp);
		cnc_layer_sorted_add(rust_layer, twenty.rust);
		cnc_layer_sorted_add(rust_layer, thirty.rust);
		sorted_add_both(cpp_layer, rust_layer, ten, "insert 10");
		check_order(cpp_layer, rust_layer, {10, 20, 30}, "shifted down");
		cnc_layer_destroy(rust_layer);
	}

	{
		std::printf("==> Submit(sort=true) uses Sorted_Add\n");
		LayerClass cpp_layer;
		void *rust_layer = cnc_layer_create(0);
		Element thirty(30), ten(10);
		submit_both(cpp_layer, rust_layer, thirty, true, "sorted submit 30");
		submit_both(cpp_layer, rust_layer, ten, true, "sorted submit 10");
		check_order(cpp_layer, rust_layer, {10, 30}, "sorted insert, not append");
		cnc_layer_destroy(rust_layer);
	}

	// --- growth -----------------------------------------------------------

	{
		std::printf("==> the vector grows by the shipped growth step\n");
		LayerClass cpp_layer;
		void *rust_layer = cnc_layer_create(0);
		std::vector<Element *> objects;
		for (int i = 0; i < 10; i++) {
			objects.push_back(new Element(i));
			submit_both(cpp_layer, rust_layer, *objects.back(), false, "add");
		}
		check_both(10, cpp_count(cpp_layer), rust_count(rust_layer), "ten active");
		check_both(10, cpp_length(cpp_layer), rust_length(rust_layer),
			"resized 0+10");

		Element eleventh(10);
		submit_both(cpp_layer, rust_layer, eleventh, false, "eleventh add");
		check_both(11, cpp_count(cpp_layer), rust_count(rust_layer), "eleven active");
		check_both(20, cpp_length(cpp_layer), rust_length(rust_layer), "resized 10+10");

		for (size_t i = 0; i < objects.size(); i++) {
			delete objects[i];
		}
		cnc_layer_destroy(rust_layer);
	}

	{
		std::printf("==> a sized layer grows from its own length\n");
		LayerClass cpp_layer;
		cpp_size_layer(cpp_layer, 3);
		void *rust_layer = cnc_layer_create(3);
		check_both(0, cpp_count(cpp_layer), rust_count(rust_layer), "no active");
		check_both(3, cpp_length(cpp_layer), rust_length(rust_layer), "three slots");

		std::vector<Element *> objects;
		for (int i = 0; i < 3; i++) {
			objects.push_back(new Element(i));
			submit_both(cpp_layer, rust_layer, *objects.back(), false, "fill");
		}
		check_both(3, cpp_length(cpp_layer), rust_length(rust_layer), "still three");

		Element fourth(3);
		submit_both(cpp_layer, rust_layer, fourth, false, "fourth add");
		check_both(4, cpp_count(cpp_layer), rust_count(rust_layer), "four active");
		check_both(13, cpp_length(cpp_layer), rust_length(rust_layer), "3+10");

		for (size_t i = 0; i < objects.size(); i++) {
			delete objects[i];
		}
		cnc_layer_destroy(rust_layer);
	}

	// --- the admission failure --------------------------------------------

	{
		std::printf("==> a zero growth step refuses the addition\n");
		LayerClass cpp_layer;
		void *rust_layer = cnc_layer_create(0);
		check_both(0, cpp_layer.Set_Growth_Step(0),
			cnc_layer_set_growth_step(rust_layer, 0), "returns the new value");
		check_both(0, cpp_growth(cpp_layer), rust_growth(rust_layer), "growth is 0");

		Element object(5);
		int cpp_rc = cpp_layer.Submit(&object.cpp, false) ? 1 : 0;
		int rust_rc = cnc_layer_submit(rust_layer, object.rust, 0);
		check_both(0, cpp_rc, rust_rc, "Add reports failure");
		check_both(0, cpp_count(cpp_layer), rust_count(rust_layer), "nothing added");
		check_both(0, cpp_length(cpp_layer), rust_length(rust_layer), "no resize");

		check_both(0, sorted_add_both(cpp_layer, rust_layer, object, "sorted refused"),
			sorted_add_both(cpp_layer, rust_layer, object, "sorted refused again"),
			"Sorted_Add reports failure");
		check_both(0, cpp_count(cpp_layer), rust_count(rust_layer), "still nothing");
		cnc_layer_destroy(rust_layer);
	}

	{
		std::printf("==> a full layer without growth refuses a sorted add\n");
		LayerClass cpp_layer;
		cpp_size_layer(cpp_layer, 2);
		void *rust_layer = cnc_layer_create(2);
		Element a(10), b(20), c(15);
		cpp_layer.Sorted_Add(&a.cpp);
		cpp_layer.Sorted_Add(&b.cpp);
		cnc_layer_sorted_add(rust_layer, a.rust);
		cnc_layer_sorted_add(rust_layer, b.rust);
		check_both(2, cpp_count(cpp_layer), rust_count(rust_layer), "both slots active");

		cpp_layer.Set_Growth_Step(0);
		cnc_layer_set_growth_step(rust_layer, 0);
		int cpp_rc = cpp_layer.Sorted_Add(&c.cpp) ? 1 : 0;
		int rust_rc = cnc_layer_sorted_add(rust_layer, c.rust);
		check_both(0, cpp_rc, rust_rc, "full and forbidden to grow");
		check_order(cpp_layer, rust_layer, {10, 20}, "no insertion happened");
		cnc_layer_destroy(rust_layer);
	}

	// --- Init -------------------------------------------------------------

	{
		std::printf("==> Init clears the vector back to empty\n");
		LayerClass cpp_layer;
		void *rust_layer = cnc_layer_create(0);
		Element a(1), b(2);
		cpp_layer.Submit(&a.cpp, false);
		cpp_layer.Submit(&b.cpp, false);
		cnc_layer_submit(rust_layer, a.rust, 0);
		cnc_layer_submit(rust_layer, b.rust, 0);
		check_both(10, cpp_length(cpp_layer), rust_length(rust_layer), "resized");

		cpp_layer.Init();
		cnc_layer_init(rust_layer);
		check_both(0, cpp_count(cpp_layer), rust_count(rust_layer), "ActiveCount reset");
		check_both(0, cpp_length(cpp_layer), rust_length(rust_layer), "VectorMax reset");

		Element c(3);
		submit_both(cpp_layer, rust_layer, c, false, "add after Init");
		check_both(10, cpp_length(cpp_layer), rust_length(rust_layer),
			"grows from empty again");
		check_order(cpp_layer, rust_layer, {3}, "only the new element");
		cnc_layer_destroy(rust_layer);
	}

	// --- the growth setter ------------------------------------------------

	{
		std::printf("==> the growth setter returns its new value\n");
		LayerClass cpp_layer;
		void *rust_layer = cnc_layer_create(0);
		check_both(4, cpp_layer.Set_Growth_Step(4),
			cnc_layer_set_growth_step(rust_layer, 4), "VECTOR.H:162 assignment");
		check_both(4, cpp_growth(cpp_layer), rust_growth(rust_layer), "growth is 4");
		check_both(10, cpp_layer.Set_Growth_Step(10),
			cnc_layer_set_growth_step(rust_layer, 10), "set back to 10");

		Element object(1);
		submit_both(cpp_layer, rust_layer, object, false, "add after restore");
		check_both(10, cpp_length(cpp_layer), rust_length(rust_layer),
			"the growth step is observed on the next add");
		cnc_layer_destroy(rust_layer);
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
