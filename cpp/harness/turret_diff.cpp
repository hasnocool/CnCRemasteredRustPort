// Differential harness for the Red Alert `TurretClass`.
//
// The C++ side is the shipped `REDALERT/TURRET.CPP` unit over the closure stub
// in `cpp/extracted/turret/turretstub.h`; the Rust side is
// `rust/cnc_turret`. The unit is 10 own live lines: an empty destructor, an
// empty default constructor, and the normal constructor whose whole body is
// `DriveClass(classid, house)`. Both sides are driven with the same inputs and
// both record the pair the base constructor receives and the base fields it
// initialises.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/turret/turretstub.cpp`; the Rust recorder layout is the
// `#[repr(C)] BaseRecord` in that crate.

#include <cstdint>
#include <cstdio>
#include <cstring>

#define protected public
#include "turret.h"
#undef protected

// --- the C++ recorder (defined in turretstub.cpp) -------------------------

struct CNC_Turret_BaseRecord {
	int Calls;
	int LastClassId;
	int LastHouse;
};

extern "C" const CNC_Turret_BaseRecord *CNC_Turret_BaseRecord_Get(void);
extern "C" void CNC_Turret_BaseRecord_Reset(void);

// --- the Rust recorder (`BaseRecord`) -------------------------------------

struct RustBaseRecord {
	int32_t Calls;
	int32_t LastClassId;
	int32_t LastHouse;
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_turret_create(int8_t classid, int8_t house);
void *cnc_turret_create_default(void);
void cnc_turret_destroy(void *turret);
uint32_t cnc_turret_get_is_harvesting(const void *turret);
uint32_t cnc_turret_get_is_moebius(const void *turret);
int32_t cnc_turret_get_moebius_count_down(const void *turret);
int16_t cnc_turret_get_moebius_cell(const void *turret);
uint32_t cnc_turret_get_is_turret_locked_down(const void *turret);
uint32_t cnc_turret_get_is_on_short_track(const void *turret);
int32_t cnc_turret_get_speed_accum(const void *turret);
int32_t cnc_turret_get_track_number(const void *turret);
int32_t cnc_turret_get_track_index(const void *turret);
void cnc_turret_base_reset(void);
const RustBaseRecord *cnc_turret_base_record(void);
size_t cnc_turret_struct_size(void);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

struct Snapshot {
	int calls, last_class, last_house;
	unsigned is_harvesting, is_moebius, is_turret_locked_down, is_on_short_track;
	int moebius_count_down, speed_accum, track_number, track_index;
	int moebius_cell;
};

Snapshot from_cpp(const TurretClass &turret)
{
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	const CNC_Turret_BaseRecord *r = CNC_Turret_BaseRecord_Get();
	s.calls = r->Calls;
	s.last_class = r->LastClassId;
	s.last_house = r->LastHouse;
	s.is_harvesting = turret.IsHarvesting;
	s.is_moebius = turret.IsMoebius;
	s.moebius_count_down = turret.MoebiusCountDown;
	s.moebius_cell = turret.MoebiusCell;
	s.is_turret_locked_down = turret.IsTurretLockedDown;
	s.is_on_short_track = turret.IsOnShortTrack;
	s.speed_accum = turret.SpeedAccum;
	s.track_number = turret.TrackNumber;
	s.track_index = turret.TrackIndex;
	return s;
}

Snapshot from_rust(const void *turret)
{
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	const RustBaseRecord *r = cnc_turret_base_record();
	s.calls = r->Calls;
	s.last_class = r->LastClassId;
	s.last_house = r->LastHouse;
	s.is_harvesting = cnc_turret_get_is_harvesting(turret);
	s.is_moebius = cnc_turret_get_is_moebius(turret);
	s.moebius_count_down = cnc_turret_get_moebius_count_down(turret);
	s.moebius_cell = cnc_turret_get_moebius_cell(turret);
	s.is_turret_locked_down = cnc_turret_get_is_turret_locked_down(turret);
	s.is_on_short_track = cnc_turret_get_is_on_short_track(turret);
	s.speed_accum = cnc_turret_get_speed_accum(turret);
	s.track_number = cnc_turret_get_track_number(turret);
	s.track_index = cnc_turret_get_track_index(turret);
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

void check_snapshot_same(const Snapshot &cpp, const Snapshot &rust)
{
	check_eq(cpp.calls, rust.calls, "recorded base calls agree");
	check_eq(cpp.last_class, rust.last_class, "recorded class id agrees");
	check_eq(cpp.last_house, rust.last_house, "recorded house agrees");
	check_eq((int)cpp.is_harvesting, (int)rust.is_harvesting, "IsHarvesting agrees");
	check_eq((int)cpp.is_moebius, (int)rust.is_moebius, "IsMoebius agrees");
	check_eq(cpp.moebius_count_down, rust.moebius_count_down, "MoebiusCountDown agrees");
	check_eq(cpp.moebius_cell, rust.moebius_cell, "MoebiusCell agrees");
	check_eq((int)cpp.is_turret_locked_down, (int)rust.is_turret_locked_down,
		"IsTurretLockedDown agrees");
	check_eq((int)cpp.is_on_short_track, (int)rust.is_on_short_track,
		"IsOnShortTrack agrees");
	check_eq(cpp.speed_accum, rust.speed_accum, "SpeedAccum agrees");
	check_eq(cpp.track_number, rust.track_number, "TrackNumber agrees");
	check_eq(cpp.track_index, rust.track_index, "TrackIndex agrees");
}

int8_t as_i8(int value)
{
	return (int8_t)value;
}

struct Pair {
	TurretClass cpp;
	void *rust;
	Pair(int classid, int house)
		: cpp((UnitType)classid, (HousesType)house),
		  rust(cnc_turret_create(as_i8(classid), as_i8(house)))
	{
	}
	~Pair() { cnc_turret_destroy(rust); }
};

void reset_recorders()
{
	CNC_Turret_BaseRecord_Reset();
	cnc_turret_base_reset();
}

// `REDALERT/DRIVE.CPP:462-471`'s constructor body.
void check_shipped_initialisation(const Snapshot &s, const char *side)
{
	check_eq(0, (int)s.is_harvesting, side);
	check_eq(0, (int)s.is_moebius, side);
	check_eq(0, (int)s.is_turret_locked_down, side);
	check_eq(0, (int)s.is_on_short_track, side);
	check_eq(0, s.speed_accum, side);
	check_eq(0, s.moebius_count_down, side);
	check_eq(0, s.moebius_cell, side);
	check_eq(-1, s.track_number, side);
	check_eq(0, s.track_index, side);
}

} // namespace

int main(void)
{
	std::printf("==> the shipped constructor (DriveClass(classid, house))\n");
	{
		case_index++;
		reset_recorders();
		Pair p(UNIT_MTANK, HOUSE_USSR);
		Snapshot cpp = from_cpp(p.cpp);
		Snapshot rust = from_rust(p.rust);

		check_eq((int)sizeof(DriveClass), (int)sizeof(TurretClass),
			"the C++ flattened prefix has the base struct's size");
		check_eq(36, (int)cnc_turret_struct_size(),
			"the Rust flattened prefix is 36 bytes (u32,u32,i32,i16,pad,u32,i32,i32,i32)");
		check_eq(12, (int)sizeof(RustBaseRecord), "the Rust recorder is three i32");

		check_shipped_initialisation(cpp, "C++ base initialisation");
		check_eq(1, cpp.calls, "one forwarded base construction");
		check_eq(UNIT_MTANK, cpp.last_class, "the class id is forwarded");
		check_eq(HOUSE_USSR, cpp.last_house, "the house is forwarded");
		check_shipped_initialisation(rust, "Rust base initialisation");
		check_eq(1, rust.calls, "Rust forwards once");
		check_eq(UNIT_MTANK, rust.last_class, "Rust forwards the class id");
		check_eq(HOUSE_USSR, rust.last_house, "Rust forwards the house");
		check_snapshot_same(cpp, rust);
	}

	std::printf("==> the empty default constructor\n");
	{
		case_index++;
		reset_recorders();

		TurretClass def;
		void *rust = cnc_turret_create_default();
		Snapshot c_cpp = from_cpp(def);
		Snapshot c_rust = from_rust(rust);

		check_eq(0, c_cpp.calls, "C++ default constructor forwards nothing");
		check_eq(0, c_rust.calls, "Rust default constructor forwards nothing");
		check_eq(0, (int)c_cpp.is_harvesting, "C++ default IsHarvesting");
		check_eq(0, (int)c_cpp.is_moebius, "C++ default IsMoebius");
		check_eq(0, (int)c_cpp.is_turret_locked_down, "C++ default IsTurretLockedDown");
		check_eq(0, (int)c_cpp.is_on_short_track, "C++ default IsOnShortTrack");
		check_eq(0, c_cpp.speed_accum, "C++ default SpeedAccum");
		check_eq(0, c_cpp.moebius_count_down, "C++ default MoebiusCountDown");
		check_eq(0, c_cpp.moebius_cell, "C++ default MoebiusCell");
		check_eq(0, c_cpp.track_number, "C++ default TrackNumber");
		check_eq(0, c_cpp.track_index, "C++ default TrackIndex");
		check_snapshot_same(c_cpp, c_rust);
		cnc_turret_destroy(rust);
	}

	std::printf("==> the signed char enumerators are forwarded exactly\n");
	{
		case_index++;
		reset_recorders();
		Pair p(UNIT_NONE, HOUSE_NONE);
		Snapshot cpp = from_cpp(p.cpp);
		Snapshot rust = from_rust(p.rust);

		check_eq(1, cpp.calls, "one forward");
		check_eq(-1, cpp.last_class, "UNIT_NONE is -1 in C++");
		check_eq(-1, cpp.last_house, "HOUSE_NONE is -1 in C++");
		check_eq(1, rust.calls, "one Rust forward");
		check_eq(-1, rust.last_class, "UNIT_NONE is -1 in Rust");
		check_eq(-1, rust.last_house, "HOUSE_NONE is -1 in Rust");
		check_eq(-1, cpp.track_number, "the base TrackNumber is -1");
		check_eq(-1, rust.track_number, "the Rust TrackNumber is -1");
		check_snapshot_same(cpp, rust);
	}

	std::printf("==> every construction forwards exactly once\n");
	{
		case_index++;
		reset_recorders();
		const int classids[] = { UNIT_HTANK, UNIT_TRUCK, UNIT_PHASE };
		const int houses[] = { HOUSE_SPAIN, HOUSE_MULTI8 };
		int expected_calls = 0;

		for (int i = 0; i < 3; i++) {
			for (int j = 0; j < 2; j++) {
				Pair p(classids[i], houses[j]);
				expected_calls++;
				Snapshot cpp = from_cpp(p.cpp);
				Snapshot rust = from_rust(p.rust);
				check_eq(expected_calls, cpp.calls, "C++ cumulative forwards");
				check_eq(expected_calls, rust.calls, "Rust cumulative forwards");
				check_eq(classids[i], cpp.last_class, "C++ last class id");
				check_eq(houses[j], cpp.last_house, "C++ last house");
				check_eq(classids[i], rust.last_class, "Rust last class id");
				check_eq(houses[j], rust.last_house, "Rust last house");
				check_snapshot_same(cpp, rust);
			}
		}
	}

	std::printf("==> the shipped enumerators\n");
	{
		case_index++;
		check_eq(-1, UNIT_NONE, "UNIT_NONE is -1");
		check_eq(0, UNIT_HTANK, "UNIT_HTANK is 0");
		check_eq(1, UNIT_MTANK, "UNIT_MTANK is 1");
		check_eq(13, UNIT_TRUCK, "UNIT_TRUCK is 13");
		check_eq(16, UNIT_ANT3, "UNIT_ANT3 is 16");
		check_eq(21, UNIT_PHASE, "UNIT_PHASE is 21");
		check_eq(22, UNIT_COUNT, "UNIT_COUNT is 22");
		check_eq(17, UNIT_RA_COUNT, "UNIT_RA_COUNT is 17");
		check_eq(-1, HOUSE_NONE, "HOUSE_NONE is -1");
		check_eq(0, HOUSE_SPAIN, "HOUSE_SPAIN is 0");
		check_eq(2, HOUSE_USSR, "HOUSE_USSR is 2");
		check_eq(19, HOUSE_MULTI8, "HOUSE_MULTI8 is 19");
		check_eq(20, HOUSE_COUNT, "HOUSE_COUNT is 20");
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
