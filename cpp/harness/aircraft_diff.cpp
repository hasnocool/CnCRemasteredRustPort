// Differential test: `AircraftClass` from REDALERT/AIRCRAFT.CPP vs the
// cpp2rust translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/aircraft/`; the Rust side is `rust/cnc_aircraft`.
// Both are driven with the same fixture state (aircraft-type table entry)
// and every observable -- constructor fields, type/RTTI answers,
// target identity, sort/target coords, layer, pose direction, shape
// number, pip count, can-fire, spied-by and the retreat steps -- is
// compared field by field.
//
// What is worth pinning, read off the shipped functions:
//
//   * the constructor copies Ammo from the type entry, starts at
//     FLIGHT_LEVEL (256, OBJECT.H) height, Passenger clear and
//     IsSecondShot set (Is_Two_Shooter recorder answers false);
//   * `Sort_Y` adds the shipped 0x00800000 lepton offset and
//     `Target_Coord` is the ObjectClass recorder (Coord unchanged --
//     RA AircraftClass has no override);
//   * `In_Which_Layer` is TOP for a fixed-wing aircraft above ground,
//     the FootClass recorder layer otherwise;
//   * `Pose_Dir` answers DIR_N for the transport, DIR_E for fixed-wing
//     and DIR_NE otherwise;
//   * `Pip_Count` reads How_Many (passenger carrier) or the ammo
//     fraction through the Max_Pips recorder (0, then bumped to 1);
//   * `Mission_Retreat` for a helicopter at Status 0, Height 0 runs the
//     takeoff case (Process_Take_Off answers false): return 1, Height
//     and Status unchanged; fixed-wing climbs one lepton, returns 3.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>

#include "aircraft.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_aircraft_new(int type_, int house);
void cnc_aircraft_destroy(void *air);
int cnc_aircraft_to_type(void *air);
int cnc_aircraft_what_am_i(void *air);
int cnc_aircraft_as_target(void *air);
uint32_t cnc_aircraft_sort_y(void *air);
uint32_t cnc_aircraft_target_coord(void *air);
int cnc_aircraft_pip_count(void *air);
int cnc_aircraft_in_which_layer(void *air);
int cnc_aircraft_pose_dir(void *air);
int cnc_aircraft_shape_number(void *air);
uint32_t cnc_aircraft_spied_by(void *air);
int cnc_aircraft_can_fire(void *air, uint16_t target, int which);
int cnc_aircraft_mission_retreat(void *air);
void cnc_aircraft_set_coord(void *air, uint32_t value);
uint32_t cnc_aircraft_get_coord(void *air);
void cnc_aircraft_set_height(void *air, int value);
int cnc_aircraft_get_height(void *air);
void cnc_aircraft_set_ammo(void *air, int value);
int cnc_aircraft_get_ammo(void *air);
int cnc_aircraft_get_status(void *air);
int cnc_aircraft_get_passenger(void *air);
void cnc_aircraft_set_aircrafttype_type(int index, int value);
void cnc_aircraft_set_aircrafttype_maxammo(int index, int value);
void cnc_aircraft_set_aircrafttype_max_strength(int index, int value);
void cnc_aircraft_set_aircrafttype_is_fixed_wing(int index, uint32_t value);
void cnc_aircraft_set_aircrafttype_rotation(int index, int value);
void cnc_aircraft_set_aircrafttype_sight_range(int index, int value);
void cnc_aircraft_set_aircrafttype_is_rotor_equipped(int index, uint32_t value);
void cnc_aircraft_set_aircrafttype_max_passengers(int index, int value);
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
	const int tidx = 6; // AIRCRAFT_HIND
	AircraftTypeClass *tt = AircraftTypes.Ptr(tidx);
	tt->Type = AIRCRAFT_HIND;
	tt->MaxAmmo = 6;
	tt->MaxStrength = 100;
	tt->IsFixedWing = 0;
	tt->MaxPassengers = 0;
	cnc_aircraft_set_aircrafttype_type(tidx, AIRCRAFT_HIND);
	cnc_aircraft_set_aircrafttype_maxammo(tidx, 6);
	cnc_aircraft_set_aircrafttype_max_strength(tidx, 100);
	cnc_aircraft_set_aircrafttype_is_fixed_wing(tidx, 0);
	cnc_aircraft_set_aircrafttype_max_passengers(tidx, 0);

	AircraftClass *cpp_air = new AircraftClass((AircraftType)tidx, HOUSE_GOOD);
	cpp_air->IsActive = 1; // shipped operator new Set_Active (base ctor clears it in the stub)
	void *rs_air = cnc_aircraft_new(tidx, HOUSE_GOOD);

	CHECK_EQ((int)cpp_air->Ammo, cnc_aircraft_get_ammo(rs_air));
	CHECK_EQ(6, cnc_aircraft_get_ammo(rs_air));
	CHECK_EQ(cpp_air->Height, cnc_aircraft_get_height(rs_air));
	CHECK_EQ(256, cnc_aircraft_get_height(rs_air));
	CHECK_EQ((int)cpp_air->Passenger, cnc_aircraft_get_passenger(rs_air));
	CHECK_EQ(0, cnc_aircraft_get_passenger(rs_air));
	CHECK_EQ((int)(AircraftType)*cpp_air, cnc_aircraft_to_type(rs_air));
	CHECK_EQ((int)AIRCRAFT_HIND, cnc_aircraft_to_type(rs_air));
	CHECK_EQ((int)cpp_air->What_Am_I(), cnc_aircraft_what_am_i(rs_air));
	CHECK_EQ((int)RTTI_AIRCRAFT, cnc_aircraft_what_am_i(rs_air));
	CHECK_EQ((int)cpp_air->As_Target(), cnc_aircraft_as_target(rs_air));

	// --- Sort_Y / Target_Coord. ---
	cpp_air->Coord = 0x00010002UL;
	cnc_aircraft_set_coord(rs_air, 0x00010002U);
	CHECK_EQ((long long)cpp_air->Sort_Y(), (long long)cnc_aircraft_sort_y(rs_air));
	CHECK_EQ((long long)0x00810002ULL, (long long)cnc_aircraft_sort_y(rs_air));
	CHECK_EQ((long long)cpp_air->Target_Coord(), (long long)cnc_aircraft_target_coord(rs_air));
	CHECK_EQ((long long)0x00010002ULL, (long long)cnc_aircraft_target_coord(rs_air));

	// --- In_Which_Layer: Foot recorder layer, TOP for fixed-wing. ---
	CHECK_EQ((int)cpp_air->In_Which_Layer(), cnc_aircraft_in_which_layer(rs_air));
	CHECK_EQ((int)LAYER_GROUND, cnc_aircraft_in_which_layer(rs_air));
	AircraftTypes.Ptr(tidx)->IsFixedWing = 1;
	cnc_aircraft_set_aircrafttype_is_fixed_wing(tidx, 1);
	CHECK_EQ((int)cpp_air->In_Which_Layer(), cnc_aircraft_in_which_layer(rs_air));
	CHECK_EQ((int)LAYER_TOP, cnc_aircraft_in_which_layer(rs_air));
	AircraftTypes.Ptr(tidx)->IsFixedWing = 0;
	cnc_aircraft_set_aircrafttype_is_fixed_wing(tidx, 0);

	// --- Pose_Dir: DIR_NE helicopter, DIR_E fixed-wing, DIR_N transport. ---
	CHECK_EQ((int)cpp_air->Pose_Dir(), cnc_aircraft_pose_dir(rs_air));
	CHECK_EQ((int)DIR_NE, cnc_aircraft_pose_dir(rs_air));
	AircraftTypes.Ptr(tidx)->IsFixedWing = 1;
	cnc_aircraft_set_aircrafttype_is_fixed_wing(tidx, 1);
	CHECK_EQ((int)cpp_air->Pose_Dir(), cnc_aircraft_pose_dir(rs_air));
	CHECK_EQ((int)DIR_E, cnc_aircraft_pose_dir(rs_air));
	AircraftTypes.Ptr(tidx)->IsFixedWing = 0;
	cnc_aircraft_set_aircrafttype_is_fixed_wing(tidx, 0);
	AircraftTypes.Ptr(tidx)->Type = AIRCRAFT_TRANSPORT;
	cnc_aircraft_set_aircrafttype_type(tidx, AIRCRAFT_TRANSPORT);
	CHECK_EQ((int)cpp_air->Pose_Dir(), cnc_aircraft_pose_dir(rs_air));
	CHECK_EQ((int)DIR_N, cnc_aircraft_pose_dir(rs_air));
	AircraftTypes.Ptr(tidx)->Type = AIRCRAFT_HIND;
	cnc_aircraft_set_aircrafttype_type(tidx, AIRCRAFT_HIND);

	// --- Shape_Number: Rotation 32 reads BodyShape (zeroed recorder). ---
	AircraftTypes.Ptr(tidx)->Rotation = 32;
	cnc_aircraft_set_aircrafttype_rotation(tidx, 32);
	CHECK_EQ(cpp_air->Shape_Number(), cnc_aircraft_shape_number(rs_air));
	CHECK_EQ(0, cnc_aircraft_shape_number(rs_air));
	AircraftTypes.Ptr(tidx)->Rotation = 0;
	cnc_aircraft_set_aircrafttype_rotation(tidx, 0);

	// --- Pip_Count: empty 0, loaded 1 (recorder bump), carrier 0. ---
	cpp_air->Ammo = 0;
	cnc_aircraft_set_ammo(rs_air, 0);
	CHECK_EQ(cpp_air->Pip_Count(), cnc_aircraft_pip_count(rs_air));
	CHECK_EQ(0, cnc_aircraft_pip_count(rs_air));
	cpp_air->Ammo = 3;
	cnc_aircraft_set_ammo(rs_air, 3);
	CHECK_EQ(cpp_air->Pip_Count(), cnc_aircraft_pip_count(rs_air));
	CHECK_EQ(1, cnc_aircraft_pip_count(rs_air));
	AircraftTypes.Ptr(tidx)->MaxPassengers = 1;
	cnc_aircraft_set_aircrafttype_max_passengers(tidx, 1);
	CHECK_EQ(cpp_air->Pip_Count(), cnc_aircraft_pip_count(rs_air));
	CHECK_EQ(0, cnc_aircraft_pip_count(rs_air));
	AircraftTypes.Ptr(tidx)->MaxPassengers = 0;
	cnc_aircraft_set_aircrafttype_max_passengers(tidx, 0);
	cpp_air->Ammo = 6;
	cnc_aircraft_set_ammo(rs_air, 6);

	// --- Can_Fire / Spied_By recorder cases at flight level. ---
	CHECK_EQ((int)cpp_air->Can_Fire(TARGET_NONE, 0), cnc_aircraft_can_fire(rs_air, TARGET_NONE, 0));
	CHECK_EQ((long long)cpp_air->Spied_By(), (long long)cnc_aircraft_spied_by(rs_air));

	// --- Mission_Retreat helicopter takeoff step at Status 0, Height 0. ---
	cpp_air->Height = 0;
	cnc_aircraft_set_height(rs_air, 0);
	CHECK_EQ((int)cpp_air->Status, cnc_aircraft_get_status(rs_air));
	{
		int cpp_ret = cpp_air->Mission_Retreat();
		int rs_ret = cnc_aircraft_mission_retreat(rs_air);
		CHECK_EQ(cpp_ret, rs_ret);
		CHECK_EQ(1, rs_ret);
	}
	CHECK_EQ(cpp_air->Height, cnc_aircraft_get_height(rs_air));
	CHECK_EQ((int)cpp_air->Status, cnc_aircraft_get_status(rs_air));
	CHECK_EQ(0, cnc_aircraft_get_status(rs_air));

	// --- Mission_Retreat fixed-wing climb: Height 0 -> 1, returns 3. ---
	AircraftTypes.Ptr(tidx)->IsFixedWing = 1;
	cnc_aircraft_set_aircrafttype_is_fixed_wing(tidx, 1);
	cpp_air->Height = 0;
	cnc_aircraft_set_height(rs_air, 0);
	{
		int cpp_ret = cpp_air->Mission_Retreat();
		int rs_ret = cnc_aircraft_mission_retreat(rs_air);
		CHECK_EQ(cpp_ret, rs_ret);
		CHECK_EQ(3, rs_ret);
	}
	CHECK_EQ(cpp_air->Height, cnc_aircraft_get_height(rs_air));
	CHECK_EQ(1, cnc_aircraft_get_height(rs_air));
	AircraftTypes.Ptr(tidx)->IsFixedWing = 0;
	cnc_aircraft_set_aircrafttype_is_fixed_wing(tidx, 0);

	delete cpp_air;
	cnc_aircraft_destroy(rs_air);

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
