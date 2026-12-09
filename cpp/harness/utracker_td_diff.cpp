// Differential harness for the Tiberian Dawn `UnitTrackerClass`.
//
// The C++ side is the shipped `TIBERIANDAWN/UTRACKER.CPP` over its closure; the
// Rust side is `rust/cnc_utracker_td`. Both are driven with the same sequence
// of operations, and both are read out through the shipped public API (the
// private `InNetworkFormat` is read for the differential, as it is the flag the
// two byte-order passes gate on).
//
// The shipped `long` is four bytes on Win32; both sides pin it, and the stride
// case reads the four-byte layout back to prove it.

#define private public
#include "utracker.h"
#undef private

#include <cstdint>
#include <cstdio>

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_utracker_td_create(int unit_count);
void cnc_utracker_td_destroy(void *tracker);
void cnc_utracker_td_increment_unit_total(void *tracker, int unit_type);
void cnc_utracker_td_decrement_unit_total(void *tracker, int unit_type);
void cnc_utracker_td_clear_unit_total(void *tracker);
int cnc_utracker_td_get_unit_total(void *tracker, int unit_type);
int *cnc_utracker_td_get_all_totals(void *tracker);
int cnc_utracker_td_get_unit_count(void *tracker);
void cnc_utracker_td_to_network_format(void *tracker);
void cnc_utracker_td_to_pc_format(void *tracker);
int cnc_utracker_td_in_network_format(void *tracker);
}

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

const int MAX_TOTALS = 16;

struct Snapshot {
	int count;
	int flag;
	int totals[MAX_TOTALS];
};

Snapshot from_cpp(UnitTrackerClass &tracker)
{
	Snapshot s;
	s.count = tracker.Get_Unit_Count();
	s.flag = tracker.InNetworkFormat;
	for (int i = 0; i < MAX_TOTALS; i++) {
		s.totals[i] = 0;
	}
	int32_t *p = tracker.Get_All_Totals();
	int n = s.count;
	if (p != 0 && n > MAX_TOTALS) {
		n = MAX_TOTALS;
	}
	for (int i = 0; p != 0 && i < n; i++) {
		s.totals[i] = p[i];
	}
	return s;
}

Snapshot from_rust(void *tracker)
{
	Snapshot s;
	s.count = cnc_utracker_td_get_unit_count(tracker);
	s.flag = cnc_utracker_td_in_network_format(tracker);
	for (int i = 0; i < MAX_TOTALS; i++) {
		s.totals[i] = 0;
	}
	int *p = cnc_utracker_td_get_all_totals(tracker);
	int n = s.count;
	if (p != 0 && n > MAX_TOTALS) {
		n = MAX_TOTALS;
	}
	for (int i = 0; p != 0 && i < n; i++) {
		s.totals[i] = p[i];
	}
	return s;
}

void check_eq(int expected, int actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %d, got %d)\n",
			case_index, what, expected, actual);
	}
}

void check_same(const Snapshot &cpp, const Snapshot &rust, const char *stage)
{
	std::printf("    %s\n", stage);
	check_eq(cpp.count, rust.count, "unit count agrees");
	check_eq(cpp.flag, rust.flag, "network-format flag agrees");
	for (int i = 0; i < MAX_TOTALS; i++) {
		check_eq(cpp.totals[i], rust.totals[i], "total agrees");
	}
}

// A tracker on each side, constructed and destroyed together.
struct Pair {
	UnitTrackerClass cpp;
	void *rust;

	explicit Pair(int unit_count) : cpp(unit_count), rust(cnc_utracker_td_create(unit_count)) {}
	~Pair() { cnc_utracker_td_destroy(rust); }

	Snapshot cpp_state() { return from_cpp(cpp); }
	Snapshot rust_state() { return from_rust(rust); }
};

} // namespace

int main(void)
{
	std::printf("==> the shipped constructor\n");
	{
		case_index++;
		Pair p(5);
		check_eq(5, p.cpp.Get_Unit_Count(), "C++ keeps the requested count");
		check_eq(0, p.cpp.InNetworkFormat, "C++ starts in host order");
		check_eq(5, cnc_utracker_td_get_unit_count(p.rust), "Rust keeps the requested count");
		check_eq(0, cnc_utracker_td_in_network_format(p.rust), "Rust starts in host order");
		check_eq(1, p.cpp.Get_All_Totals() != 0, "C++ allocates the totals");
		check_eq(1, cnc_utracker_td_get_all_totals(p.rust) != 0, "Rust allocates the totals");
		for (int i = 0; i < 5; i++) {
			check_eq(0, p.cpp.Get_All_Totals()[i], "C++ clears every total");
			check_eq(0, cnc_utracker_td_get_all_totals(p.rust)[i], "Rust clears every total");
		}
		check_same(p.cpp_state(), p.rust_state(), "constructor state");
	}

	std::printf("==> increments and decrements are indexed\n");
	{
		case_index++;
		Pair p(5);
		p.cpp.Increment_Unit_Total(0);
		p.cpp.Increment_Unit_Total(2);
		p.cpp.Increment_Unit_Total(2);
		p.cpp.Decrement_Unit_Total(1);
		cnc_utracker_td_increment_unit_total(p.rust, 0);
		cnc_utracker_td_increment_unit_total(p.rust, 2);
		cnc_utracker_td_increment_unit_total(p.rust, 2);
		cnc_utracker_td_decrement_unit_total(p.rust, 1);

		check_eq(1, p.cpp.Get_All_Totals()[0], "C++ unit 0 incremented");
		check_eq(-1, p.cpp.Get_All_Totals()[1], "C++ unit 1 decremented");
		check_eq(2, p.cpp.Get_All_Totals()[2], "C++ unit 2 incremented twice");
		check_eq(0, p.cpp.Get_All_Totals()[3], "C++ unit 3 untouched");
		check_same(p.cpp_state(), p.rust_state(), "counter state");
	}

	std::printf("==> Get_Unit_Total is bounded\n");
	{
		case_index++;
		Pair p(3);
		p.cpp.Increment_Unit_Total(2);
		cnc_utracker_td_increment_unit_total(p.rust, 2);

		for (int type = -2; type <= 4; type++) {
			check_eq(p.cpp.Get_Unit_Total(type),
				cnc_utracker_td_get_unit_total(p.rust, type),
				"Get_Unit_Total agrees");
		}
		check_eq(0, p.cpp.Get_Unit_Total(-1), "C++ rejects negative type");
		check_eq(0, p.cpp.Get_Unit_Total(3), "C++ rejects type == count");
		check_eq(1, p.cpp.Get_Unit_Total(2), "C++ reads the last type");
	}

	std::printf("==> Clear_Unit_Total zeroes every entry\n");
	{
		case_index++;
		Pair p(4);
		for (int type = 0; type < 4; type++) {
			p.cpp.Increment_Unit_Total(type);
			cnc_utracker_td_increment_unit_total(p.rust, type);
		}
		check_same(p.cpp_state(), p.rust_state(), "before the clear");

		p.cpp.Clear_Unit_Total();
		cnc_utracker_td_clear_unit_total(p.rust);
		for (int type = 0; type < 4; type++) {
			check_eq(0, p.cpp.Get_Unit_Total(type), "C++ cleared every total");
		}
		check_same(p.cpp_state(), p.rust_state(), "after the clear");
	}

	std::printf("==> To_Network_Format is the shipped big-endian conversion, once\n");
	{
		case_index++;
		Pair p(2);
		p.cpp.Increment_Unit_Total(0);
		p.cpp.Increment_Unit_Total(1);
		p.cpp.Increment_Unit_Total(1);
		cnc_utracker_td_increment_unit_total(p.rust, 0);
		cnc_utracker_td_increment_unit_total(p.rust, 1);
		cnc_utracker_td_increment_unit_total(p.rust, 1);

		p.cpp.To_Network_Format();
		cnc_utracker_td_to_network_format(p.rust);
		check_eq(1, p.cpp.InNetworkFormat, "C++ flags network order");
		check_eq(1, cnc_utracker_td_in_network_format(p.rust), "Rust flags network order");
		check_eq(16777216, p.cpp.Get_All_Totals()[0], "C++ 1 is 0x01000000 on the wire");
		check_eq(33554432, p.cpp.Get_All_Totals()[1], "C++ 2 is 0x02000000 on the wire");
		check_same(p.cpp_state(), p.rust_state(), "network-order state");

		// The shipped `if (!InNetworkFormat)` guard makes this a no-op.
		p.cpp.To_Network_Format();
		cnc_utracker_td_to_network_format(p.rust);
		check_eq(16777216, p.cpp.Get_All_Totals()[0], "C++ does not convert twice");
		check_same(p.cpp_state(), p.rust_state(), "idempotent network format");

		p.cpp.To_PC_Format();
		cnc_utracker_td_to_pc_format(p.rust);
		check_eq(0, p.cpp.InNetworkFormat, "C++ flags host order");
		check_eq(1, p.cpp.Get_All_Totals()[0], "C++ converts back");
		check_same(p.cpp_state(), p.rust_state(), "host-order state");
	}

	std::printf("==> To_PC_Format does nothing in host order\n");
	{
		case_index++;
		Pair p(2);
		p.cpp.Increment_Unit_Total(0);
		p.cpp.Increment_Unit_Total(1);
		cnc_utracker_td_increment_unit_total(p.rust, 0);
		cnc_utracker_td_increment_unit_total(p.rust, 1);

		p.cpp.To_PC_Format();
		cnc_utracker_td_to_pc_format(p.rust);
		check_eq(0, p.cpp.InNetworkFormat, "C++ flag stays host order");
		check_eq(1, p.cpp.Get_All_Totals()[0], "C++ value unchanged");
		check_same(p.cpp_state(), p.rust_state(), "no-op PC format");
	}

	std::printf("==> a negative total is all ones on the wire\n");
	{
		case_index++;
		Pair p(1);
		p.cpp.Decrement_Unit_Total(0);
		cnc_utracker_td_decrement_unit_total(p.rust, 0);
		check_eq(-1, p.cpp.Get_Unit_Total(0), "C++ went negative");

		p.cpp.To_Network_Format();
		cnc_utracker_td_to_network_format(p.rust);
		check_eq(-1, p.cpp.Get_All_Totals()[0], "C++ -1 is 0xFFFFFFFF");
		check_same(p.cpp_state(), p.rust_state(), "negative on the wire");

		p.cpp.To_PC_Format();
		cnc_utracker_td_to_pc_format(p.rust);
		check_eq(-1, p.cpp.Get_Unit_Total(0), "C++ round-trips to -1");
		check_same(p.cpp_state(), p.rust_state(), "negative round trip");
	}

	std::printf("==> the totals stride is the shipped four bytes\n");
	{
		case_index++;
		Pair p(2);
		p.cpp.Increment_Unit_Total(1);
		cnc_utracker_td_increment_unit_total(p.rust, 1);

		check_eq((int)sizeof(int32_t), 4, "C++ total width");
		const uint8_t *cbytes =
			reinterpret_cast<const uint8_t *>(p.cpp.Get_All_Totals());
		const uint8_t *rbytes =
			reinterpret_cast<const uint8_t *>(cnc_utracker_td_get_all_totals(p.rust));
		for (int i = 0; i < 8; i++) {
			check_eq(cbytes[i], rbytes[i], "total bytes agree");
		}
		check_eq(0, cbytes[0], "C++ unit 0 low byte");
		check_eq(0, cbytes[3], "C++ unit 0 high byte");
		check_eq(1, cbytes[4], "C++ unit 1 starts at offset 4");
		check_eq(0, cbytes[5], "C++ unit 1 second byte");
	}

	std::printf("==> the last reserved type is addressable\n");
	{
		case_index++;
		Pair p(8);
		p.cpp.Increment_Unit_Total(7);
		cnc_utracker_td_increment_unit_total(p.rust, 7);
		check_eq(1, p.cpp.Get_Unit_Total(7), "C++ type 7");
		check_eq(0, p.cpp.Get_Unit_Total(6), "C++ type 6");
		check_same(p.cpp_state(), p.rust_state(), "last-type state");
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
