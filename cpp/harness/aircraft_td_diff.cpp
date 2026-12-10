// Differential test: `AircraftClass` from TIBERIANDAWN/AIRCRAFT.CPP vs the
// cpp2rust translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/aircraft_td/`; the Rust side is `rust/cnc_aircraft_td`.
// Both are driven with the same fixture state (aircraft-type table entry)
// and every observable -- constructor fields, type/RTTI answers,
// validate/target identity, sort/target coords, layer, pose direction,
// pip count and the retreat takeoff step -- is compared field by field.
//
// What is worth pinning, read off the shipped functions:
//
//   * the constructor copies Ammo from the type entry, starts at
//     FLIGHT_LEVEL altitude and counts no cargo tracking here;
//   * `Validate`/`As_Target` go through `Aircraft.ID` (the stub vector's
//     slot-address comparison answers -1 on both sides, so validate is 0
//     and the target packs KIND_AIRCRAFT over -1);
//   * `Sort_Y` adds the shipped 0x00800000 lepton offset and
//     `Target_Coord` adds the altitude pixel offset through XYP_Coord;
//   * `In_Which_Layer` is TOP for fixed-wing or at/above two-thirds of
//     FLIGHT_LEVEL, GROUND below it;
//   * `Pose_Dir` answers DIR_N for the transport, DIR_NE otherwise;
//   * `Pip_Count` reads How_Many (transporter) or the ammo fraction
//     through the Cardinal/Fixed recorders (0, then bumped to 1);
//   * `Mission_Retreat` at Status 0 with Altitude 0 runs the takeoff
//     case (Process_Take_Off answers false at Altitude 0): return 1,
//     Altitude and Status unchanged.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "aircraft.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_aircraft_td_new(int type_, int house);
void cnc_aircraft_td_destroy(void *air);
int cnc_aircraft_td_to_type(void *air);
int cnc_aircraft_td_what_am_i(void *air);
int cnc_aircraft_td_validate(void *air);
int cnc_aircraft_td_as_target(void *air);
uint32_t cnc_aircraft_td_sort_y(void *air);
uint32_t cnc_aircraft_td_target_coord(void *air);
int cnc_aircraft_td_pip_count(void *air);
int cnc_aircraft_td_in_which_layer(void *air);
int cnc_aircraft_td_pose_dir(void *air);
int cnc_aircraft_td_mission_retreat(void *air);
void cnc_aircraft_td_set_coord(void *air, uint32_t value);
uint32_t cnc_aircraft_td_get_coord(void *air);
void cnc_aircraft_td_set_altitude(void *air, int value);
int cnc_aircraft_td_get_altitude(void *air);
void cnc_aircraft_td_set_ammo(void *air, int value);
int cnc_aircraft_td_get_ammo(void *air);
int cnc_aircraft_td_get_status(void *air);
void cnc_aircraft_td_set_aircrafttype_type(int index, int value);
void cnc_aircraft_td_set_aircrafttype_maxammo(int index, int value);
void cnc_aircraft_td_set_aircrafttype_is_fixed_wing(int index, uint32_t value);
void cnc_aircraft_td_set_aircrafttype_is_transporter(int index, uint32_t value);
}

static int checks = 0;
static int failures = 0;

#define CHECK_EQ(a, b) do { \
	checks++; \
	auto _a = (a); \
	auto _b = (b); \
	if (!(_a == _b)) { \
		failures++; \
		if (failures <= 40) std::printf("FAIL line %d: %s == %s (%lld vs %lld)\n", __LINE__, #a, #b, (long long)_a, (long long)_b); \
	} \
} while (0)

int main(void)
{
	// --- Constructor: Ammo copied from the type entry, FLIGHT_LEVEL. ---
	const int tidx = 4; // AIRCRAFT_ORCA
	AircraftTypes[tidx].Type = AIRCRAFT_ORCA;
	AircraftTypes[tidx].MaxAmmo = 6;
	AircraftTypes[tidx].IsFixedWing = 0;
	AircraftTypes[tidx].IsTransporter = 0;
	cnc_aircraft_td_set_aircrafttype_type(tidx, AIRCRAFT_ORCA);
	cnc_aircraft_td_set_aircrafttype_maxammo(tidx, 6);
	cnc_aircraft_td_set_aircrafttype_is_fixed_wing(tidx, 0);
	cnc_aircraft_td_set_aircrafttype_is_transporter(tidx, 0);

	AircraftClass *cpp_air = new AircraftClass((AircraftType)tidx, HOUSE_GOOD);
	void *rs_air = cnc_aircraft_td_new(tidx, HOUSE_GOOD);

	CHECK_EQ((int)cpp_air->Ammo, cnc_aircraft_td_get_ammo(rs_air));
	CHECK_EQ(6, cnc_aircraft_td_get_ammo(rs_air));
	CHECK_EQ(cpp_air->Altitude, cnc_aircraft_td_get_altitude(rs_air));
	CHECK_EQ((int)AircraftClass::FLIGHT_LEVEL, cnc_aircraft_td_get_altitude(rs_air));
	CHECK_EQ((int)(AircraftType)*cpp_air, cnc_aircraft_td_to_type(rs_air));
	CHECK_EQ((int)AIRCRAFT_ORCA, cnc_aircraft_td_to_type(rs_air));
	CHECK_EQ((int)cpp_air->What_Am_I(), cnc_aircraft_td_what_am_i(rs_air));
	CHECK_EQ((int)RTTI_AIRCRAFT, cnc_aircraft_td_what_am_i(rs_air));

	// --- Validate / As_Target through the Aircraft vector (absent). ---
	CHECK_EQ(cpp_air->Validate(), cnc_aircraft_td_validate(rs_air));
	CHECK_EQ(0, cnc_aircraft_td_validate(rs_air));
	CHECK_EQ((int)cpp_air->As_Target(), cnc_aircraft_td_as_target(rs_air));
	CHECK_EQ(0xFFFF, cnc_aircraft_td_as_target(rs_air));

	// --- Sort_Y / Target_Coord. ---
	cpp_air->Coord = 0x00010002UL;
	cnc_aircraft_td_set_coord(rs_air, 0x00010002U);
	CHECK_EQ((long long)cpp_air->Sort_Y(), (long long)cnc_aircraft_td_sort_y(rs_air));
	CHECK_EQ((long long)0x00810002ULL, (long long)cnc_aircraft_td_sort_y(rs_air));
	CHECK_EQ((long long)cpp_air->Target_Coord(), (long long)cnc_aircraft_td_target_coord(rs_air));
	CHECK_EQ((long long)0x000100EAULL, (long long)cnc_aircraft_td_target_coord(rs_air));

	// --- In_Which_Layer: TOP at flight level, GROUND below, TOP fixed-wing. ---
	CHECK_EQ((int)cpp_air->In_Which_Layer(), cnc_aircraft_td_in_which_layer(rs_air));
	CHECK_EQ((int)LAYER_TOP, cnc_aircraft_td_in_which_layer(rs_air));
	cpp_air->Altitude = 0;
	cnc_aircraft_td_set_altitude(rs_air, 0);
	CHECK_EQ((int)cpp_air->In_Which_Layer(), cnc_aircraft_td_in_which_layer(rs_air));
	CHECK_EQ((int)LAYER_GROUND, cnc_aircraft_td_in_which_layer(rs_air));
	AircraftTypes[tidx].IsFixedWing = 1;
	cnc_aircraft_td_set_aircrafttype_is_fixed_wing(tidx, 1);
	CHECK_EQ((int)cpp_air->In_Which_Layer(), cnc_aircraft_td_in_which_layer(rs_air));
	CHECK_EQ((int)LAYER_TOP, cnc_aircraft_td_in_which_layer(rs_air));
	AircraftTypes[tidx].IsFixedWing = 0;
	cnc_aircraft_td_set_aircrafttype_is_fixed_wing(tidx, 0);

	// --- Pose_Dir: DIR_NE for the Orca, DIR_N for the transport. ---
	CHECK_EQ((int)cpp_air->Pose_Dir(), cnc_aircraft_td_pose_dir(rs_air));
	CHECK_EQ((int)DIR_NE, cnc_aircraft_td_pose_dir(rs_air));
	AircraftTypes[tidx].Type = AIRCRAFT_TRANSPORT;
	cnc_aircraft_td_set_aircrafttype_type(tidx, AIRCRAFT_TRANSPORT);
	CHECK_EQ((int)cpp_air->Pose_Dir(), cnc_aircraft_td_pose_dir(rs_air));
	CHECK_EQ((int)DIR_N, cnc_aircraft_td_pose_dir(rs_air));
	AircraftTypes[tidx].Type = AIRCRAFT_ORCA;
	cnc_aircraft_td_set_aircrafttype_type(tidx, AIRCRAFT_ORCA);

	// --- Pip_Count: empty 0, loaded 1 (recorder fraction), transporter 0. ---
	cpp_air->Ammo = 0;
	cnc_aircraft_td_set_ammo(rs_air, 0);
	CHECK_EQ(cpp_air->Pip_Count(), cnc_aircraft_td_pip_count(rs_air));
	cpp_air->Ammo = 3;
	cpp_air->Ammo = 3;
	cnc_aircraft_td_set_ammo(rs_air, 3);
	CHECK_EQ(cpp_air->Pip_Count(), cnc_aircraft_td_pip_count(rs_air));
	CHECK_EQ(1, cnc_aircraft_td_pip_count(rs_air));
	AircraftTypes[tidx].IsTransporter = 1;
	cnc_aircraft_td_set_aircrafttype_is_transporter(tidx, 1);
	CHECK_EQ(cpp_air->Pip_Count(), cnc_aircraft_td_pip_count(rs_air));
	CHECK_EQ(0, cnc_aircraft_td_pip_count(rs_air));
	AircraftTypes[tidx].IsTransporter = 0;
	cnc_aircraft_td_set_aircrafttype_is_transporter(tidx, 0);

	// --- Mission_Retreat takeoff step at Status 0, Altitude 0. ---
	cpp_air->Altitude = 0;
	cnc_aircraft_td_set_altitude(rs_air, 0);
	CHECK_EQ((int)cpp_air->Status, cnc_aircraft_td_get_status(rs_air));
	CHECK_EQ(cpp_air->Mission_Retreat(), cnc_aircraft_td_mission_retreat(rs_air));
	CHECK_EQ(cpp_air->Altitude, cnc_aircraft_td_get_altitude(rs_air));
	CHECK_EQ(0, cnc_aircraft_td_get_altitude(rs_air));
	CHECK_EQ((int)cpp_air->Status, cnc_aircraft_td_get_status(rs_air));
	CHECK_EQ(0, cnc_aircraft_td_get_status(rs_air));

	delete cpp_air;
	cnc_aircraft_td_destroy(rs_air);

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
