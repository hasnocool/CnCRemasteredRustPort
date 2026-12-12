// Differential test: `VesselClass` from REDALERT/VESSEL.CPP
// (cpp/extracted/vessel) vs the cpp2rust translation (rust/cnc_vessel).
//
// The C++ side is the shipped VESSEL.CPP compiled against the closure
// stub (vesselstub.cpp: Map/Ground/Vessels/VesselTypes recorders, the
// de-virtualised object model); the Rust side is the release staticlib
// behind the C ABI in lib.rs. Both sides are driven with the same
// operations and every answer is checked against the other side.
//
// Fixture notes, read off the two constructions:
//   * the Rust wrapper zero-fills the object, presets the House pointer
//     and ID=-1/IsActive=1, then runs the shipped constructor body; the
//     C++ side mirrors that with placement new on calloc'd storage plus
//     Set_Active(), so the stub's uninitialised Foot/Techno fields are
//     zero on both sides instead of heap garbage;
//   * `StoredType` is preset on the C++ side so the stub's
//     Techno_Type_Class (which returns StoredType) answers what the
//     shipped TECHNO.H inline returns, `(TechnoTypeClass *)&Class_Of()`,
//     which is how the Rust recorder dispatches;
//   * `Mission` is set to MISSION_SLEEP on the C++ side: the Rust
//     zero-filled base leaves it 0, while the C++ MissionClass default
//     is MISSION_NONE (-1), which would index MissionControl[-1] in
//     Mission_Retreat/Mission_Unload. With Mission 0 both sides read
//     MissionControl[0].Rate (0 in both recorders).
//   * a few recorders the stub declares but never defines
//     (TechnoClass::Fire_Data/Fire_Coord, VesselTypeClass::From_Name,
//     the TechnoTypeClass shape statics, Repair_Cost/Repair_Step,
//     Techno_Draw_Object_Virtual, TechnoClass::Receive_Message) are
//     defined in this file with the Rust recorders' answers ({0,0}, 0,
//     VESSEL_NONE, null shapes, no-ops, RADIO_ROGER).
//
// What is swept: the constructor over every vessel type (ammo, cloak,
// strength, second-shot, self-repair flags, RTTI, As_Target, coord),
// Can_Enter_Cell over in/out-of-range cells and facings (the Ground
// recorder costs are all zero, so every cell answers MOVE_NO),
// Fire_Data for the CA/PT special cases and the generic fallback,
// Is_Allowed_To_Recloak over the pulse timer, the LST door open/close
// states, the Status byte, Mission_Retreat's state ladder,
// Mission_Unload for transport and non-transport vessels, the Vessels
// vector count, and Read_INI over the empty recorder.
//
// Build/run (mirrors cpp/harness/run.sh conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/vessel -isystem cpp/win32shim \
//     cpp/harness/vessel_diff.cpp \
//     cpp/extracted/vessel/vessel.cpp cpp/extracted/vessel/vesselstub.cpp \
//     rust/target/release/libcnc_vessel.a -lpthread -ldl -lm \
//     -o /tmp/cnc_vessel_diff
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <new>
#include "vessel.h"

// Recorder definitions the stub declares but never defines (see above).
// Draw_It/Repair_AI/Receive_Message in vessel.cpp link-reference these;
// each reproduces its Rust recorder (no-op / 0 / null shapes).
void const *TechnoTypeClass::WakeShapes = 0;
void const *TechnoTypeClass::TurretShapes = 0;
void const *TechnoTypeClass::SamShapes = 0;
void const *TechnoTypeClass::MGunShapes = 0;
int TechnoTypeClass::Repair_Cost(void) const { return(0); }
int TechnoTypeClass::Repair_Step(void) const { return(0); }
void TechnoClass::Techno_Draw_Object_Virtual(void const *, int, int, int, WindowNumberType, DirType, int, char const *) const {}
RadioMessageType TechnoClass::Receive_Message(RadioClass *, RadioMessageType message, cnc_long & param) { LastMessage = message; return(RADIO_ROGER); }
FireDataType TechnoClass::Fire_Data(int) const { FireDataType d = {0, 0}; return(d); }
COORDINATE TechnoClass::Fire_Coord(int) const { return(0); }
VesselType VesselTypeClass::From_Name(char const *) { return(VESSEL_NONE); }

// C ABI of the Rust translation (rust/cnc_vessel/src/lib.rs).
extern "C" {
void *cnc_vessel_new(int type_, int house);
void cnc_vessel_destroy(void *vessel);
int cnc_vessel_to_type(const void *vessel);
int cnc_vessel_what_am_i(const void *vessel);
int cnc_vessel_as_target(const void *vessel);
void cnc_vessel_vessels_add(void *vessel);
void cnc_vessel_vessels_clear(void);
int cnc_vessel_vessels_count(void);
void cnc_vessel_set_coord(void *vessel, unsigned value);
unsigned cnc_vessel_get_coord(const void *vessel);
int cnc_vessel_get_ammo(const void *vessel);
unsigned cnc_vessel_get_is_cloakable(const void *vessel);
int cnc_vessel_get_strength(const void *vessel);
unsigned cnc_vessel_get_is_second_shot(const void *vessel);
unsigned cnc_vessel_get_is_to_self_repair(const void *vessel);
unsigned cnc_vessel_get_is_self_repairing(const void *vessel);
int cnc_vessel_pip_count(const void *vessel);
int cnc_vessel_shape_number(const void *vessel);
int cnc_vessel_can_enter_cell(const void *vessel, short cell, int from);
int cnc_vessel_mission_retreat(void *vessel);
int cnc_vessel_mission_unload(void *vessel);
int cnc_vessel_get_status(const void *vessel);
void cnc_vessel_set_status(void *vessel, int value);
bool cnc_vessel_is_allowed_to_recloak(const void *vessel);
void cnc_vessel_set_pulse_delay(void *vessel, uint32_t delay);
void cnc_vessel_lst_open_door(void *vessel);
void cnc_vessel_lst_close_door(void *vessel);
int cnc_vessel_get_door_state(const void *vessel);
void cnc_vessel_fire_data(const void *vessel, int which, unsigned *center, int *distance);
void cnc_vessel_read_ini(void);
void cnc_vessel_set_vesseltype_type(int index, int value);
void cnc_vessel_set_vesseltype_maxammo(int index, int value);
void cnc_vessel_set_vesseltype_is_cloakable(int index, unsigned value);
void cnc_vessel_set_vesseltype_max_strength(int index, int value);
void cnc_vessel_set_vesseltype_max_passengers(int index, int value);
}

static int checks = 0;
static int failures = 0;
#define CHECK_EQ(a, b) do { checks++; auto _a = (a); auto _b = (b); if (!(_a == _b)) { failures++; if (failures <= 40) std::printf("FAIL line %d: %s == %s (%lld vs %lld)\n", __LINE__, #a, #b, (long long)_a, (long long)_b); } } while (0)

// One VesselTypes slot, written identically on both sides.
static void fixture_type(int idx, int maxammo, unsigned cloak, int maxstrength, int maxpass)
{
    // The heap slots are raw storage: seed the vptr from a constructed
    // ObjectTypeClass so the virtual Max_Pips (the only virtual in the
    // type chain) answers instead of calling through a null vtable.
    static ObjectTypeClass dummy_type;
    *(void **)&VesselTypes[idx] = *(void **)&dummy_type;
    VesselTypes[idx].Type = (VesselType)idx;
    VesselTypes[idx].MaxAmmo = maxammo;
    VesselTypes[idx].IsCloakable = cloak;
    VesselTypes[idx].MaxStrength = (unsigned short)maxstrength;
    VesselTypes[idx].MaxPassengers = maxpass;
    cnc_vessel_set_vesseltype_type(idx, idx);
    cnc_vessel_set_vesseltype_maxammo(idx, maxammo);
    cnc_vessel_set_vesseltype_is_cloakable(idx, cloak);
    cnc_vessel_set_vesseltype_max_strength(idx, maxstrength);
    cnc_vessel_set_vesseltype_max_passengers(idx, maxpass);
}

// Placement new on zeroed storage, mirroring the Rust wrapper (above).
// The storage is leaked; the process exits right after the checks.
static VesselClass *make_cpp(int type, int house)
{
    void *mem = std::calloc(1, sizeof(VesselClass));
    VesselClass *v = new (mem) VesselClass((VesselType)type, (HousesType)house);
    v->Set_Active();
    v->ID = -1;
    v->StoredType = (ObjectTypeClass const *)&VesselTypes[type];
    v->Mission = MISSION_SLEEP;
    return(v);
}

int main(void)
{
    fixture_type(VESSEL_SS, 3, 1, 150, 0);
    fixture_type(VESSEL_DD, 5, 0, 250, 0);
    fixture_type(VESSEL_CA, 8, 0, 400, 0);
    fixture_type(VESSEL_TRANSPORT, 0, 0, 300, 5);
    fixture_type(VESSEL_PT, 4, 0, 100, 0);
    fixture_type(VESSEL_MISSILESUB, 6, 1, 200, 0);
    fixture_type(VESSEL_CARRIER, 10, 0, 600, 2);

    static const int ammo[7] = {3, 5, 8, 0, 4, 6, 10};
    static const unsigned cloak[7] = {1, 0, 0, 0, 0, 1, 0};
    static const int strength[7] = {150, 250, 400, 300, 100, 200, 600};

    // Constructor sweep over every type, plus the captured fields.
    for (int idx = 0; idx < 7; idx++) {
        VesselClass *cpp = make_cpp(idx, HOUSE_GOOD);
        void *rs = cnc_vessel_new(idx, HOUSE_GOOD);
        unsigned coord = XY_Coord(10 + idx, 20 + idx);
        cpp->Coord = coord;
        cnc_vessel_set_coord(rs, coord);
        CHECK_EQ((int)(*cpp), cnc_vessel_to_type(rs));
        CHECK_EQ((int)(*cpp), idx);
        CHECK_EQ((int)cpp->What_Am_I(), cnc_vessel_what_am_i(rs));
        CHECK_EQ((int)cpp->What_Am_I(), (int)RTTI_VESSEL);
        CHECK_EQ((int)cpp->As_Target(), cnc_vessel_as_target(rs));
        CHECK_EQ((int)cpp->Coord, (int)cnc_vessel_get_coord(rs));
        CHECK_EQ((int)cpp->Coord, (int)coord);
        CHECK_EQ(cpp->Ammo, cnc_vessel_get_ammo(rs));
        CHECK_EQ(cpp->Ammo, ammo[idx]);
        CHECK_EQ((int)cpp->IsCloakable, (int)cnc_vessel_get_is_cloakable(rs));
        CHECK_EQ((int)cpp->IsCloakable, (int)cloak[idx]);
        CHECK_EQ((int)cpp->Strength, cnc_vessel_get_strength(rs));
        CHECK_EQ((int)cpp->Strength, strength[idx]);
        CHECK_EQ((int)cpp->IsSecondShot, (int)cnc_vessel_get_is_second_shot(rs));
        CHECK_EQ((int)cpp->IsSecondShot, 1);
        CHECK_EQ((int)cpp->IsToSelfRepair, (int)cnc_vessel_get_is_to_self_repair(rs));
        CHECK_EQ((int)cpp->IsSelfRepairing, (int)cnc_vessel_get_is_self_repairing(rs));
        CHECK_EQ(cpp->Pip_Count(), cnc_vessel_pip_count(rs));
        CHECK_EQ(cpp->Shape_Number(), cnc_vessel_shape_number(rs));
        CHECK_EQ((int)cpp->State, cnc_vessel_get_door_state(rs));
        CHECK_EQ((int)cpp->Status, cnc_vessel_get_status(rs));
        cnc_vessel_destroy(rs);
    }

    // A second house runs the same constructor body.
    {
        VesselClass *cpp = make_cpp(VESSEL_DD, HOUSE_BAD);
        void *rs = cnc_vessel_new(VESSEL_DD, HOUSE_BAD);
        CHECK_EQ((int)(*cpp), cnc_vessel_to_type(rs));
        CHECK_EQ(cpp->Ammo, cnc_vessel_get_ammo(rs));
        CHECK_EQ((int)cpp->Strength, cnc_vessel_get_strength(rs));
        cnc_vessel_destroy(rs);
    }

    // Can_Enter_Cell: zero Ground costs make every cell MOVE_NO.
    {
        VesselClass *cpp = make_cpp(VESSEL_DD, HOUSE_GOOD);
        void *rs = cnc_vessel_new(VESSEL_DD, HOUSE_GOOD);
        static const short cells[] = {0, 1, 100, 4095, 4096, 5000, -1};
        static const int facings[] = {(int)FACING_NONE, (int)FACING_N, (int)FACING_S};
        for (unsigned ci = 0; ci < sizeof(cells) / sizeof(cells[0]); ci++) {
            for (unsigned fi = 0; fi < sizeof(facings) / sizeof(facings[0]); fi++) {
                int got_cpp = (int)cpp->Can_Enter_Cell(cells[ci], (FacingType)facings[fi]);
                int got_rs = cnc_vessel_can_enter_cell(rs, cells[ci], facings[fi]);
                CHECK_EQ(got_cpp, got_rs);
                CHECK_EQ(got_cpp, (int)MOVE_NO);
            }
        }
        cnc_vessel_destroy(rs);
    }

    // Fire_Data: CA and PT special cases, generic fallback for DD.
    // The stub Coord_Move(DirType) overload is a no-op, so the CA/PT
    // centers stay at Coord; only the distances differ.
    {
        static const int types[] = {VESSEL_CA, VESSEL_PT, VESSEL_DD};
        static const unsigned expect_center[] = {XY_Coord(10, 20), XY_Coord(10, 20), 0};
        static const int expect_dist[] = {0x0040, 0x0010, 0};
        for (unsigned ti = 0; ti < 3; ti++) {
            VesselClass *cpp = make_cpp(types[ti], HOUSE_GOOD);
            void *rs = cnc_vessel_new(types[ti], HOUSE_GOOD);
            cpp->Coord = XY_Coord(10, 20);
            cnc_vessel_set_coord(rs, XY_Coord(10, 20));
            FireDataType fd = cpp->Fire_Data(0);
            unsigned center = 0;
            int dist = 0;
            cnc_vessel_fire_data(rs, 0, &center, &dist);
            CHECK_EQ((int)fd.Center, (int)center);
            CHECK_EQ(fd.Distance, dist);
            CHECK_EQ((int)fd.Center, (int)expect_center[ti]);
            CHECK_EQ(fd.Distance, expect_dist[ti]);
            cnc_vessel_destroy(rs);
        }
    }

    // Is_Allowed_To_Recloak follows the pulse countdown reaching zero.
    {
        VesselClass *cpp = make_cpp(VESSEL_SS, HOUSE_GOOD);
        void *rs = cnc_vessel_new(VESSEL_SS, HOUSE_GOOD);
        CHECK_EQ((int)cpp->Is_Allowed_To_Recloak(), (int)cnc_vessel_is_allowed_to_recloak(rs));
        CHECK_EQ((int)cpp->Is_Allowed_To_Recloak(), 1);
        static const uint64_t delays[] = {100, 1, 0, 7, 0};
        for (unsigned di = 0; di < sizeof(delays) / sizeof(delays[0]); di++) {
            cpp->PulseCountDown.DelayTime = (unsigned long)delays[di];
            cpp->PulseCountDown.Started = 0;
            cpp->PulseCountDown.WasStarted = false;
            cnc_vessel_set_pulse_delay(rs, delays[di]);
            CHECK_EQ((int)cpp->Is_Allowed_To_Recloak(), (int)cnc_vessel_is_allowed_to_recloak(rs));
            CHECK_EQ((int)cpp->Is_Allowed_To_Recloak(), delays[di] == 0 ? 1 : 0);
        }
        cnc_vessel_destroy(rs);
    }

    // LST door: closed at birth, open and close drive State directly.
    {
        VesselClass *cpp = make_cpp(VESSEL_TRANSPORT, HOUSE_GOOD);
        void *rs = cnc_vessel_new(VESSEL_TRANSPORT, HOUSE_GOOD);
        CHECK_EQ((int)cpp->State, cnc_vessel_get_door_state(rs));
        CHECK_EQ((int)cpp->State, (int)DoorClass::IS_CLOSED);
        cpp->LST_Open_Door();
        cnc_vessel_lst_open_door(rs);
        CHECK_EQ((int)cpp->State, cnc_vessel_get_door_state(rs));
        CHECK_EQ((int)cpp->State, (int)DoorClass::IS_OPEN);
        CHECK_EQ(cpp->Shape_Number(), cnc_vessel_shape_number(rs));
        cpp->LST_Close_Door();
        cnc_vessel_lst_close_door(rs);
        CHECK_EQ((int)cpp->State, cnc_vessel_get_door_state(rs));
        CHECK_EQ((int)cpp->State, (int)DoorClass::IS_CLOSED);
        cnc_vessel_destroy(rs);
    }

    // The Status byte round-trips through the setter/getter.
    {
        VesselClass *cpp = make_cpp(VESSEL_DD, HOUSE_GOOD);
        void *rs = cnc_vessel_new(VESSEL_DD, HOUSE_GOOD);
        static const int values[] = {1, 4, 7, -1, 0};
        for (unsigned vi = 0; vi < sizeof(values) / sizeof(values[0]); vi++) {
            cpp->Status = (char)values[vi];
            cnc_vessel_set_status(rs, values[vi]);
            CHECK_EQ((int)cpp->Status, cnc_vessel_get_status(rs));
            CHECK_EQ((int)cpp->Status, values[vi]);
        }
        cnc_vessel_destroy(rs);
    }

    // Mission_Retreat: PICK_RETREAT_POINT returns 1 and advances to
    // TRAVEL; TRAVEL falls back to PICK and the normal delay (0 here).
    {
        VesselClass *cpp = make_cpp(VESSEL_DD, HOUSE_GOOD);
        void *rs = cnc_vessel_new(VESSEL_DD, HOUSE_GOOD);
        CHECK_EQ(cpp->Mission_Retreat(), cnc_vessel_mission_retreat(rs));
        CHECK_EQ((int)cpp->Status, cnc_vessel_get_status(rs));
        CHECK_EQ((int)cpp->Status, 1);
        CHECK_EQ(cpp->Mission_Retreat(), cnc_vessel_mission_retreat(rs));
        CHECK_EQ((int)cpp->Status, cnc_vessel_get_status(rs));
        CHECK_EQ((int)cpp->Status, 0);
        cpp->Status = 5;
        cnc_vessel_set_status(rs, 5);
        CHECK_EQ(cpp->Mission_Retreat(), cnc_vessel_mission_retreat(rs));
        CHECK_EQ((int)cpp->Status, cnc_vessel_get_status(rs));
        CHECK_EQ((int)cpp->Status, 5);
        cnc_vessel_destroy(rs);
    }

    // Mission_Unload: non-transports return the normal delay at once.
    // The transport ladder is driven from MANEUVERING down; the
    // INITIAL_CHECK state is not driven because Desired_Load_Dir's
    // stub Adjacent_Cell wraps to a negative cell index outside
    // Map.Cells for every Coord (Coord_Cell <= 255, south adjacents
    // subtract 256), on both sides identically.
    {
        VesselClass *cpp = make_cpp(VESSEL_DD, HOUSE_GOOD);
        void *rs = cnc_vessel_new(VESSEL_DD, HOUSE_GOOD);
        CHECK_EQ(cpp->Mission_Unload(), cnc_vessel_mission_unload(rs));
        CHECK_EQ((int)cpp->Status, cnc_vessel_get_status(rs));
        cnc_vessel_destroy(rs);

        cpp = make_cpp(VESSEL_TRANSPORT, HOUSE_GOOD);
        rs = cnc_vessel_new(VESSEL_TRANSPORT, HOUSE_GOOD);
        // MANEUVERING: opens the door, stays (stub Open_Door lands on
        // IS_OPEN, not IS_OPENING), returns the normal delay.
        cpp->Status = 1;
        cnc_vessel_set_status(rs, 1);
        CHECK_EQ(cpp->Mission_Unload(), cnc_vessel_mission_unload(rs));
        CHECK_EQ((int)cpp->Status, cnc_vessel_get_status(rs));
        CHECK_EQ((int)cpp->Status, 1);
        CHECK_EQ((int)cpp->State, cnc_vessel_get_door_state(rs));
        CHECK_EQ((int)cpp->State, (int)DoorClass::IS_OPEN);
        cpp->Status = 2;
        cnc_vessel_set_status(rs, 2);
        // OPENING_DOOR: door open advances to UNLOADING, returns 1.
        CHECK_EQ(cpp->Mission_Unload(), cnc_vessel_mission_unload(rs));
        CHECK_EQ((int)cpp->Status, cnc_vessel_get_status(rs));
        CHECK_EQ((int)cpp->Status, 3);
        // UNLOADING with no cargo advances to CLOSING_DOOR.
        CHECK_EQ(cpp->Mission_Unload(), cnc_vessel_mission_unload(rs));
        CHECK_EQ((int)cpp->Status, cnc_vessel_get_status(rs));
        CHECK_EQ((int)cpp->Status, 4);
        // CLOSING_DOOR: closes the door and assigns GUARD (not a loaner).
        CHECK_EQ(cpp->Mission_Unload(), cnc_vessel_mission_unload(rs));
        CHECK_EQ((int)cpp->Status, cnc_vessel_get_status(rs));
        CHECK_EQ((int)cpp->Status, 4);
        CHECK_EQ((int)cpp->State, cnc_vessel_get_door_state(rs));
        CHECK_EQ((int)cpp->State, (int)DoorClass::IS_CLOSED);
        // Unknown state: falls through to the normal delay.
        cpp->Status = 99;
        cnc_vessel_set_status(rs, 99);
        CHECK_EQ(cpp->Mission_Unload(), cnc_vessel_mission_unload(rs));
        CHECK_EQ((int)cpp->Status, cnc_vessel_get_status(rs));
        CHECK_EQ((int)cpp->Status, 99);
        cnc_vessel_destroy(rs);
    }

    // The Vessels vector: Alloc/Free_All counts, then Read_INI over
    // the empty recorder changes nothing.
    {
        VesselClass *cpp = make_cpp(VESSEL_DD, HOUSE_GOOD);
        void *rs = cnc_vessel_new(VESSEL_DD, HOUSE_GOOD);
        Vessels.Free_All();
        cnc_vessel_vessels_clear();
        CHECK_EQ(Vessels.Count(), cnc_vessel_vessels_count());
        CHECK_EQ(Vessels.Count(), 0);
        Vessels.Alloc();
        cnc_vessel_vessels_add(rs);
        CHECK_EQ(Vessels.Count(), cnc_vessel_vessels_count());
        CHECK_EQ(Vessels.Count(), 1);
        Vessels.Alloc();
        cnc_vessel_vessels_add(rs);
        CHECK_EQ(Vessels.Count(), cnc_vessel_vessels_count());
        CHECK_EQ(Vessels.Count(), 2);
        CCINIClass ini;
        VesselClass::Read_INI(ini);
        cnc_vessel_read_ini();
        CHECK_EQ(Vessels.Count(), cnc_vessel_vessels_count());
        Vessels.Free_All();
        cnc_vessel_vessels_clear();
        CHECK_EQ(Vessels.Count(), cnc_vessel_vessels_count());
        CHECK_EQ(Vessels.Count(), 0);
        (void)cpp;
        cnc_vessel_destroy(rs);
    }

    if (failures) {
        std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
    } else {
        std::printf("all ok: %d checks, 0 failures\n", checks);
    }
    return(failures ? 1 : 0);
}
