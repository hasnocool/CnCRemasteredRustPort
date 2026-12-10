// Differential test: EventClass constructors and static tables from
// REDALERT/EVENT.CPP vs the cpp2rust translation.
//
// `EventClass::Execute` is carved out by the pre-pass (it stays in the
// C++ core); the C++ side here is the extraction
// (`cpp/extracted/event`), the same constructors and tables cpp2rust
// consumed, over stub scalar/target/special types. The two globals the
// constructors read are defined in this file for the C++ side and driven
// through the Rust setters for the translated side, in lockstep.
//
// Swept: every constructor (default, type-only, general, target, sell
// cell, navcom, animation, both megamissions, specific, place, special
// place, special flags, variable), the 5-bit ID and 26-bit Frame
// truncations, and both static tables entry by entry. C++ objects are
// placement-constructed over zeroed storage so untouched fields read 0
// on both sides.
//
// Build/run via `cpp/harness/run.sh` conventions:
//   clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/event \
//     cpp/harness/event_diff.cpp cpp/extracted/event/event.cpp \
//     rust/target/release/libcnc_event.a -lpthread -ldl -lm
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <new>
#include <vector>

#include "event.h"

// The shipped globals (`EXTERNS.H:177,316`), defined here for the C++
// side; the Rust side keeps its own storage behind the setters below.
int32_t Frame = 0;
static HouseClass harness_house;
HouseClass *PlayerPtr = &harness_house;

extern "C" {
void cnc_event_set_frame(int32_t value);
void cnc_event_set_player_id(uint32_t value);
void *cnc_event_new_empty(void);
void *cnc_event_new_special(uint32_t bits, unsigned char const *padding);
void *cnc_event_new_target(unsigned char type, int32_t target);
void *cnc_event_new_type(unsigned char type);
void *cnc_event_new_general(unsigned char type, int32_t val);
void *cnc_event_new_sellcell(unsigned char type, int16_t cell);
void *cnc_event_new_navcom(unsigned char type, int32_t src, int32_t dest);
void *cnc_event_new_megamission(int32_t src, signed char mission,
                                int32_t target, int32_t destination);
void *cnc_event_new_megamission_f(int32_t src, signed char mission,
                                  int32_t target, int32_t destination,
                                  signed char speed, unsigned char maxspeed);
void *cnc_event_new_specific(unsigned char type, unsigned char object,
                             int32_t id);
void *cnc_event_new_place(unsigned char type, unsigned char object,
                          int16_t cell);
void *cnc_event_new_special_place(unsigned char type, int32_t id,
                                  int16_t cell);
void *cnc_event_new_anim(signed char anim, signed char owner, uint32_t coord,
                         int32_t visible);
void *cnc_event_new_variable(unsigned char type, void *ptr, uint64_t size);
void cnc_event_destroy(void *e);
uint32_t cnc_event_type(void *e);
uint32_t cnc_event_frame(void *e);
uint32_t cnc_event_id(void *e);
uint32_t cnc_event_is_executed(void *e);
uint32_t cnc_event_special_bits(void *e);
void cnc_event_special_padding(void *e, unsigned char *out);
int32_t cnc_event_target_whom(void *e);
int32_t cnc_event_general_value(void *e);
int32_t cnc_event_sellcell_cell(void *e);
int32_t cnc_event_anim_what(void *e);
int32_t cnc_event_anim_owner(void *e);
uint32_t cnc_event_anim_where(void *e);
int32_t cnc_event_anim_visible(void *e);
int32_t cnc_event_megamission_whom(void *e);
int32_t cnc_event_megamission_mission(void *e);
int32_t cnc_event_megamission_target(void *e);
int32_t cnc_event_megamission_destination(void *e);
int32_t cnc_event_megamission_f_whom(void *e);
int32_t cnc_event_megamission_f_mission(void *e);
int32_t cnc_event_megamission_f_target(void *e);
int32_t cnc_event_megamission_f_destination(void *e);
int32_t cnc_event_megamission_f_speed(void *e);
int32_t cnc_event_megamission_f_maxspeed(void *e);
int32_t cnc_event_navcom_whom(void *e);
int32_t cnc_event_navcom_where(void *e);
int32_t cnc_event_specific_type(void *e);
int32_t cnc_event_specific_id(void *e);
int32_t cnc_event_place_type(void *e);
int32_t cnc_event_place_cell(void *e);
int32_t cnc_event_special_id(void *e);
int32_t cnc_event_special_cell(void *e);
void *cnc_event_variable_ptr(void *e);
uint64_t cnc_event_variable_size(void *e);
int cnc_event_length(uint32_t index);
char const *cnc_event_name(uint32_t index);
}

namespace {

int failures = 0;
int checks = 0;

void check_eq(long got, long want, char const *what, int index) {
    checks++;
    if (got != want) {
        failures++;
        std::printf("FAILURES: %s: got %ld want %ld (case %d)\n", what, got,
                    want, index);
    }
}

void check_ptr_eq(void const *got, void const *want, char const *what,
                  int index) {
    checks++;
    if (got != want) {
        failures++;
        std::printf("FAILURES: %s: got %p want %p (case %d)\n", what, got,
                    want, index);
    }
}

void set_globals(int32_t frame, uint32_t player_id) {
    Frame = frame;
    PlayerPtr->ID = player_id;
    cnc_event_set_frame(frame);
    cnc_event_set_player_id(player_id);
}

void check_common(EventClass const &c, void *r, int index) {
    check_eq(cnc_event_type(r), c.Type, "type", index);
    check_eq(cnc_event_frame(r), c.Frame, "frame", index);
    check_eq(cnc_event_id(r), c.ID, "id", index);
    check_eq(cnc_event_is_executed(r), c.IsExecuted, "is_executed", index);
}

// Zeroed placement storage for deterministic untouched fields.
struct Slot {
    alignas(EventClass) unsigned char buf[sizeof(EventClass)];
    Slot() { std::memset(buf, 0, sizeof(buf)); }
    EventClass *ptr() { return reinterpret_cast<EventClass *>(buf); }
};

int32_t composite(int exponent, int mantissa) {
    return (int32_t)(((uint32_t)exponent << 24) | ((uint32_t)mantissa & 0xFFFFFF));
}

void case_default(int index) {
    Slot s;
    EventClass *c = new (s.buf) EventClass();
    void *r = cnc_event_new_empty();
    check_common(*c, r, index);
    cnc_event_destroy(r);
}

void case_type_only(int index) {
    Slot s;
    EventClass *c = new (s.buf) EventClass(EventClass::IDLE);
    void *r = cnc_event_new_type(EventClass::IDLE);
    check_common(*c, r, index);
    cnc_event_destroy(r);
}

void case_general(int index) {
    Slot s;
    EventClass *c = new (s.buf) EventClass(EventClass::GAMESPEED, -12345);
    void *r = cnc_event_new_general(EventClass::GAMESPEED, -12345);
    check_common(*c, r, index);
    check_eq(cnc_event_general_value(r), c->Data.General.Value, "general", index);
    cnc_event_destroy(r);
}

void case_target(int index) {
    int32_t comp = composite(RTTI_CELL, 4660);
    Slot s;
    EventClass *c = new (s.buf) EventClass(EventClass::REPAIR, TargetClass((TARGET)comp));
    void *r = cnc_event_new_target(EventClass::REPAIR, comp);
    check_common(*c, r, index);
    check_eq(cnc_event_target_whom(r), c->Data.Target.Whom.As_TARGET(), "whom", index);
    cnc_event_destroy(r);
}

void case_sellcell(int index) {
    Slot s;
    EventClass *c = new (s.buf) EventClass(EventClass::SELLCELL, (CELL)4660);
    void *r = cnc_event_new_sellcell(EventClass::SELLCELL, 4660);
    check_common(*c, r, index);
    check_eq(cnc_event_sellcell_cell(r), c->Data.SellCell.Cell, "sellcell", index);
    cnc_event_destroy(r);
}

void case_navcom(int index) {
    int32_t src = composite(RTTI_UNIT, 42);
    int32_t dest = composite(RTTI_CELL, 777);
    Slot s;
    EventClass *c = new (s.buf) EventClass(EventClass::ARCHIVE,
                                           TargetClass((TARGET)src),
                                           TargetClass((TARGET)dest));
    void *r = cnc_event_new_navcom(EventClass::ARCHIVE, src, dest);
    check_common(*c, r, index);
    check_eq(cnc_event_navcom_whom(r), c->Data.NavCom.Whom.As_TARGET(), "navcom whom", index);
    check_eq(cnc_event_navcom_where(r), c->Data.NavCom.Where.As_TARGET(), "navcom where", index);
    cnc_event_destroy(r);
}

void case_anim(int index) {
    Slot s;
    EventClass *c = new (s.buf) EventClass((AnimType)1, HOUSE_GREECE, 0xDEADBEEFu, -7);
    void *r = cnc_event_new_anim(1, HOUSE_GREECE, 0xDEADBEEFu, -7);
    check_common(*c, r, index);
    check_eq(cnc_event_anim_what(r), c->Data.Anim.What, "anim what", index);
    check_eq(cnc_event_anim_owner(r), c->Data.Anim.Owner, "anim owner", index);
    check_eq(cnc_event_anim_where(r), c->Data.Anim.Where, "anim where", index);
    check_eq(cnc_event_anim_visible(r), c->Data.Anim.Visible, "anim visible", index);
    cnc_event_destroy(r);
}

void case_megamission(int index) {
    int32_t src = composite(RTTI_UNIT, 1);
    int32_t tgt = composite(RTTI_BUILDING, 2);
    int32_t dst = composite(RTTI_CELL, 3);
    Slot s;
    EventClass *c = new (s.buf) EventClass(TargetClass((TARGET)src), MISSION_MOVE,
                                           TargetClass((TARGET)tgt),
                                           TargetClass((TARGET)dst));
    void *r = cnc_event_new_megamission(src, MISSION_MOVE, tgt, dst);
    check_common(*c, r, index);
    check_eq(cnc_event_megamission_whom(r), c->Data.MegaMission.Whom.As_TARGET(), "mm whom", index);
    check_eq(cnc_event_megamission_mission(r), c->Data.MegaMission.Mission, "mm mission", index);
    check_eq(cnc_event_megamission_target(r), c->Data.MegaMission.Target.As_TARGET(), "mm target", index);
    check_eq(cnc_event_megamission_destination(r), c->Data.MegaMission.Destination.As_TARGET(), "mm dest", index);
    cnc_event_destroy(r);
}

void case_megamission_f(int index) {
    int32_t src = composite(RTTI_UNIT, 1);
    int32_t tgt = composite(RTTI_BUILDING, 2);
    int32_t dst = composite(RTTI_CELL, 3);
    Slot s;
    EventClass *c = new (s.buf) EventClass(TargetClass((TARGET)src), MISSION_MOVE,
                                           TargetClass((TARGET)tgt),
                                           TargetClass((TARGET)dst),
                                           (SpeedType)2, MPH_FAST);
    void *r = cnc_event_new_megamission_f(src, MISSION_MOVE, tgt, dst, 2, MPH_FAST);
    check_common(*c, r, index);
    check_eq(cnc_event_megamission_f_whom(r), c->Data.MegaMission_F.Whom.As_TARGET(), "mmf whom", index);
    check_eq(cnc_event_megamission_f_mission(r), c->Data.MegaMission_F.Mission, "mmf mission", index);
    check_eq(cnc_event_megamission_f_target(r), c->Data.MegaMission_F.Target.As_TARGET(), "mmf target", index);
    check_eq(cnc_event_megamission_f_destination(r), c->Data.MegaMission_F.Destination.As_TARGET(), "mmf dest", index);
    check_eq(cnc_event_megamission_f_speed(r), c->Data.MegaMission_F.Speed, "mmf speed", index);
    check_eq(cnc_event_megamission_f_maxspeed(r), c->Data.MegaMission_F.MaxSpeed, "mmf maxspeed", index);
    cnc_event_destroy(r);
}

void case_specific(int index) {
    Slot s;
    EventClass *c = new (s.buf) EventClass(EventClass::PRODUCE, RTTI_INFANTRY, 77);
    void *r = cnc_event_new_specific(EventClass::PRODUCE, RTTI_INFANTRY, 77);
    check_common(*c, r, index);
    check_eq(cnc_event_specific_type(r), c->Data.Specific.Type, "specific type", index);
    check_eq(cnc_event_specific_id(r), c->Data.Specific.ID, "specific id", index);
    cnc_event_destroy(r);
}

void case_place(int index) {
    Slot s;
    EventClass *c = new (s.buf) EventClass(EventClass::PLACE, RTTI_BUILDING, (CELL)999);
    void *r = cnc_event_new_place(EventClass::PLACE, RTTI_BUILDING, 999);
    check_common(*c, r, index);
    check_eq(cnc_event_place_type(r), c->Data.Place.Type, "place type", index);
    check_eq(cnc_event_place_cell(r), c->Data.Place.Cell, "place cell", index);
    cnc_event_destroy(r);
}

void case_special_place(int index) {
    Slot s;
    EventClass *c = new (s.buf) EventClass(EventClass::SPECIAL_PLACE, 55, (CELL)66);
    void *r = cnc_event_new_special_place(EventClass::SPECIAL_PLACE, 55, 66);
    check_common(*c, r, index);
    check_eq(cnc_event_special_id(r), c->Data.Special.ID, "special id", index);
    check_eq(cnc_event_special_cell(r), c->Data.Special.Cell, "special cell", index);
    cnc_event_destroy(r);
}

void case_special_flags(int index) {
    // The shipped bit fields pack into the first bytes; the padding array
    // follows at whatever offset the host ABI gives it (2 under clang's
    // bit-field packing, 4 in the Rust word). Drive both from offsetof.
    const std::size_t pad_off = offsetof(SpecialClass, SaveLoadPadding);
    unsigned char blob[sizeof(SpecialClass)];
    std::memset(blob, 0, sizeof(blob));
    uint32_t bits = 0x1555u; // scattered shipped bit fields
    std::memcpy(blob, &bits, sizeof(bits));
    for (std::size_t i = pad_off; i < sizeof(blob); i++) {
        blob[i] = (unsigned char)(i * 3 + 1);
    }
    // Re-stamp the bit word after the padding fill (the two may overlap
    // in the word's tail bytes on this ABI; both sides read the same
    // first four bytes as the word).
    std::memcpy(blob, &bits, sizeof(bits));
    SpecialClass sc;
    std::memcpy(&sc, blob, sizeof(sc));
    Slot s;
    EventClass *c = new (s.buf) EventClass(sc);
    void *r = cnc_event_new_special(bits, blob + pad_off);
    check_common(*c, r, index);
    uint32_t cbits = 0;
    std::memcpy(&cbits, &c->Data.Options.Data, sizeof(cbits));
    check_eq(cnc_event_special_bits(r), cbits, "special bits", index);
    unsigned char rpad[128];
    cnc_event_special_padding(r, rpad);
    checks++;
    if (std::memcmp(rpad, c->Data.Options.Data.SaveLoadPadding, 128) != 0 ||
        std::memcmp(rpad, blob + pad_off, 128) != 0) {
        failures++;
        std::printf("FAILURES: special padding (case %d)\n", index);
    }
    cnc_event_destroy(r);
}

void case_variable(int index) {
    static unsigned char payload[64];
    Slot s;
    EventClass *c = new (s.buf) EventClass(EventClass::ADDPLAYER, payload, 777);
    void *r = cnc_event_new_variable(EventClass::ADDPLAYER, payload, 777);
    check_common(*c, r, index);
    check_ptr_eq(cnc_event_variable_ptr(r), c->Data.Variable.Pointer, "variable ptr", index);
    check_eq((long)cnc_event_variable_size(r), (long)c->Data.Variable.Size, "variable size", index);
    cnc_event_destroy(r);
}

void case_truncation(int index) {
    // ID is 5 bits, Frame is 26 bits: both truncate on assignment.
    set_globals(-1, 63);
    Slot s;
    EventClass *c = new (s.buf) EventClass(EventClass::IDLE);
    void *r = cnc_event_new_type(EventClass::IDLE);
    check_common(*c, r, index);
    check_eq(cnc_event_id(r), 31, "id truncated", index);
    check_eq(cnc_event_frame(r), 0x3FFFFFF, "frame truncated", index);
    cnc_event_destroy(r);
    set_globals(0x04000000, 32); // 2^26 -> 0; 32 -> 0 in 5 bits
    Slot s2;
    EventClass *c2 = new (s2.buf) EventClass(EventClass::IDLE);
    void *r2 = cnc_event_new_type(EventClass::IDLE);
    check_common(*c2, r2, index);
    cnc_event_destroy(r2);
}

void case_tables(int index) {
    for (uint32_t i = 0; i < EventClass::LAST_EVENT; i++) {
        check_eq(cnc_event_length(i), EventClass::EventLength[i], "event length", index);
        checks++;
        if (std::strcmp(cnc_event_name(i), EventClass::EventNames[i]) != 0) {
            failures++;
            std::printf("FAILURES: event name[%u] (case %d)\n", i, index);
        }
    }
    check_eq(EventClass::LAST_EVENT, 31, "last event", index);
}

} // namespace

int main() {
    std::printf("EventClass differential test (original C++ semantics vs "
                "translated Rust)\n");
    set_globals(12345, 7);
    int index = 0;
    case_default(index++);
    case_type_only(index++);
    case_general(index++);
    case_target(index++);
    case_sellcell(index++);
    case_navcom(index++);
    case_anim(index++);
    case_megamission(index++);
    case_megamission_f(index++);
    case_specific(index++);
    case_place(index++);
    case_special_place(index++);
    case_special_flags(index++);
    case_variable(index++);
    case_tables(index++);
    case_truncation(index++);
    std::printf("\n%d checks, %d failures\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
