// Differential test: the TD IOOBJ pointer coding
// (TIBERIANDAWN/IOOBJ.CPP) vs the cpp2rust translation.
//
// Both sides run the `ioobjstub.h` closure: linked stub objects
// with the same ids (C++ registry on the left, the translated
// registry on the right). After wiring, after Code_Pointers and
// after Decode_Pointers the per-kind snapshots (ids/targets/
// counters) are compared. Layer Load/Save and per-class Load/Save
// compare structurally: lengths equal and snapshots equal after a
// per-side round-trip; truncated streams fail identically.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   cargo build --release --manifest-path rust/Cargo.toml -p cnc_ioobj_td
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/ioobj_td -isystem cpp/win32shim \
//     cpp/harness/ioobj_td_diff.cpp cpp/extracted/ioobj_td/ioobj_td.cpp \
//     cpp/extracted/ioobj_td/ioobjstub.cpp \
//     rust/target/release/libcnc_ioobj_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_ioobj_td_diff && /tmp/cnc_ioobj_td_diff
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>

#include "ioobjstub.h"

extern "C" {
void *cnc_ioobj_td_new(uint32_t kind, int32_t id);
void *cnc_ioobj_td_new_type(uint32_t typekind, int32_t id);
void cnc_ioobj_td_destroy(uint32_t kind, void *ptr);
void cnc_ioobj_td_destroy_type(uint32_t typekind, void *ptr);
void *cnc_ioobj_td_new_housetype(int32_t house);
void cnc_ioobj_td_destroy_housetype(void *ptr);
void *cnc_ioobj_td_new_house_registered(int32_t index);
void cnc_ioobj_td_set_ptr(uint32_t kind, void *ptr, int32_t field, void *target);
void cnc_ioobj_td_set_teamtype_class(void *ptr, int32_t index, void *cls);
void cnc_ioobj_td_set_int(uint32_t kind, void *ptr, int32_t field, int32_t value);
void cnc_ioobj_td_factory_pool_set(int32_t id, void *ptr);
void cnc_ioobj_td_layer_add(void *ptr, void *obj);
void cnc_ioobj_td_reset_registry(void);
int32_t cnc_ioobj_td_checkptr_count(void);
int32_t cnc_ioobj_td_trigger_count(int32_t house);
void *cnc_ioobj_td_trigger_at(int32_t house, int32_t index);
void *cnc_ioobj_td_file_new(uint8_t const *data, int32_t len);
void *cnc_ioobj_td_file_new_cap(int32_t cap);
void cnc_ioobj_td_file_destroy(void *ptr);
int32_t cnc_ioobj_td_file_pos(void *ptr);
int32_t cnc_ioobj_td_file_len(void *ptr);
int32_t cnc_ioobj_td_file_copy(void *ptr, uint8_t *out, int32_t cap);
int32_t cnc_ioobj_td_load(uint32_t kind, void *ptr, void *file);
int32_t cnc_ioobj_td_save(uint32_t kind, void *ptr, void *file);
void cnc_ioobj_td_code(uint32_t kind, void *ptr);
void cnc_ioobj_td_decode(uint32_t kind, void *ptr);
int32_t cnc_ioobj_td_snapshot(uint32_t kind, void *ptr, int64_t *out, int32_t len);
}

enum {
    K_OBJECT = 0, K_MISSION = 1, K_RADIO = 2, K_CARGO = 3, K_TECHNO = 4,
    K_FOOT = 5, K_DRIVE = 6, K_TURRET = 7, K_TARCOM = 8, K_UNIT = 9,
    K_INFANTRY = 10, K_AIRCRAFT = 11, K_BUILDING = 12, K_BULLET = 13,
    K_ANIM = 14, K_OVERLAY = 15, K_SMUDGE = 16, K_TEMPLATE = 17,
    K_TERRAIN = 18, K_FACTORY = 19, K_TEAM = 20, K_TEAMTYPE = 21,
    K_TRIGGER = 22, K_HOUSE = 23, K_SCORE = 24, K_LAYER = 25
};

namespace {

int checks = 0;
int failures = 0;

int64_t target_of(void const *ptr) {
    if (!ptr) return 0;
    uintptr_t v = (uintptr_t)ptr;
    if (v < 0x10000) return (int64_t)v;
    return (int64_t)*(int32_t const *)ptr;
}

int64_t house_tag(HouseClass const *ptr) {
    if (!ptr) return -1;
    uintptr_t v = (uintptr_t)ptr;
    if (v < 0x10000) return (int64_t)v;
    return CNC_IOObj_HouseIndex(const_cast<HouseClass *>(ptr));
}

int64_t factory_tag(FactoryClass const *ptr) {
    if (!ptr) return 0;
    uintptr_t v = (uintptr_t)ptr;
    if (v < 0x10000) return (int64_t)v;
    return Factories.ID(const_cast<FactoryClass *>(ptr)) + 1;
}

void check_eq(int64_t actual, int64_t expected, const char *what, int id) {
    checks++;
    if (actual != expected) {
        failures++;
        std::printf("FAILURE: %s (id %d): rust=%lld cpp=%lld\n", what, id,
                    (long long)actual, (long long)expected);
    }
}

void compare_snap(uint32_t kind, void *rust, std::vector<int64_t> const &expected, const char *what, int id) {
    int64_t buf[80];
    int32_t n = cnc_ioobj_td_snapshot(kind, rust, buf, 80);
    check_eq(n, (int64_t)expected.size(), what, id);
    int32_t m = n < (int32_t)expected.size() ? n : (int32_t)expected.size();
    for (int32_t i = 0; i < m; i++) check_eq(buf[i], expected[(size_t)i], what, id);
}

#define CODE_BOTH(kind_, Type) \
    case kind_: ((Type *)cpp)->Code_Pointers(); break;
#define DECODE_BOTH(kind_, Type) \
    case kind_: ((Type *)cpp)->Decode_Pointers(); break;

void code_both(uint32_t kind, void *cpp, void *rust) {
    switch (kind) {
        CODE_BOTH(K_OBJECT, ObjectClass)
        CODE_BOTH(K_MISSION, MissionClass)
        CODE_BOTH(K_RADIO, RadioClass)
        CODE_BOTH(K_CARGO, CargoClass)
        CODE_BOTH(K_TECHNO, TechnoClass)
        CODE_BOTH(K_FOOT, FootClass)
        CODE_BOTH(K_DRIVE, DriveClass)
        CODE_BOTH(K_TURRET, TurretClass)
        CODE_BOTH(K_TARCOM, TarComClass)
        CODE_BOTH(K_UNIT, UnitClass)
        CODE_BOTH(K_INFANTRY, InfantryClass)
        CODE_BOTH(K_AIRCRAFT, AircraftClass)
        CODE_BOTH(K_BUILDING, BuildingClass)
        CODE_BOTH(K_BULLET, BulletClass)
        CODE_BOTH(K_ANIM, AnimClass)
        CODE_BOTH(K_OVERLAY, OverlayClass)
        CODE_BOTH(K_SMUDGE, SmudgeClass)
        CODE_BOTH(K_TEMPLATE, TemplateClass)
        CODE_BOTH(K_TERRAIN, TerrainClass)
        CODE_BOTH(K_FACTORY, FactoryClass)
        CODE_BOTH(K_TEAM, TeamClass)
        CODE_BOTH(K_TEAMTYPE, TeamTypeClass)
        CODE_BOTH(K_TRIGGER, TriggerClass)
        CODE_BOTH(K_HOUSE, HouseClass)
        CODE_BOTH(K_SCORE, ScoreClass)
        CODE_BOTH(K_LAYER, LayerClass)
    }
    cnc_ioobj_td_code(kind, rust);
}

void decode_both(uint32_t kind, void *cpp, void *rust) {
    switch (kind) {
        DECODE_BOTH(K_OBJECT, ObjectClass)
        DECODE_BOTH(K_MISSION, MissionClass)
        DECODE_BOTH(K_RADIO, RadioClass)
        DECODE_BOTH(K_CARGO, CargoClass)
        DECODE_BOTH(K_TECHNO, TechnoClass)
        DECODE_BOTH(K_FOOT, FootClass)
        DECODE_BOTH(K_DRIVE, DriveClass)
        DECODE_BOTH(K_TURRET, TurretClass)
        DECODE_BOTH(K_TARCOM, TarComClass)
        DECODE_BOTH(K_UNIT, UnitClass)
        DECODE_BOTH(K_INFANTRY, InfantryClass)
        DECODE_BOTH(K_AIRCRAFT, AircraftClass)
        DECODE_BOTH(K_BUILDING, BuildingClass)
        DECODE_BOTH(K_BULLET, BulletClass)
        DECODE_BOTH(K_ANIM, AnimClass)
        DECODE_BOTH(K_OVERLAY, OverlayClass)
        DECODE_BOTH(K_SMUDGE, SmudgeClass)
        DECODE_BOTH(K_TEMPLATE, TemplateClass)
        DECODE_BOTH(K_TERRAIN, TerrainClass)
        DECODE_BOTH(K_FACTORY, FactoryClass)
        DECODE_BOTH(K_TEAM, TeamClass)
        DECODE_BOTH(K_TEAMTYPE, TeamTypeClass)
        DECODE_BOTH(K_TRIGGER, TriggerClass)
        DECODE_BOTH(K_HOUSE, HouseClass)
        DECODE_BOTH(K_SCORE, ScoreClass)
        DECODE_BOTH(K_LAYER, LayerClass)
    }
    cnc_ioobj_td_decode(kind, rust);
}

std::vector<int64_t> snap_obj(ObjectClass const &p) {
    return {p.Id, target_of(p.Next), target_of(p.Trigger)};
}
std::vector<int64_t> snap_techno(TechnoClass const &p) {
    std::vector<int64_t> v = snap_obj(p);
    v.push_back(target_of(p.Radio));
    v.push_back(target_of(p.CargoHold));
    v.push_back(house_tag(p.House));
    return v;
}
std::vector<int64_t> snap_foot(FootClass const &p) {
    std::vector<int64_t> v = snap_techno(p);
    v.push_back(target_of(p.Team));
    v.push_back(target_of(p.Member));
    v.push_back(p.IsActive ? 1 : 0);
    return v;
}
std::vector<int64_t> snap_house(HouseClass const &p) {
    int64_t ch = !p.Class ? -1 : ((uintptr_t)p.Class < 0x10000 ? (int64_t)(uintptr_t)p.Class : p.Class->House);
    return {ch, p.ActLike, p.RemapColor, p.Credits, p.InitCalls};
}
std::vector<int64_t> snap_factory(FactoryClass const &p) {
    return {target_of(p.Object), house_tag(p.House)};
}
std::vector<int64_t> snap_score(ScoreClass const &p) { return {p.RealTime.StopCalls, p.RealTime.StartCalls}; }
std::vector<int64_t> snap_layer(LayerClass const &p) {
    std::vector<int64_t> v{p.Count()};
    for (int i = 0; i < p.Count(); i++) v.push_back(target_of(p[i]));
    return v;
}

void roundtrip(uint32_t kind, void *cpp, void *rust, std::vector<int64_t> const &before,
               const char *what, int id) {
    compare_snap(kind, rust, before, what, id);
    code_both(kind, cpp, rust);
    compare_snap(kind, rust, before, what, id);
    decode_both(kind, cpp, rust);
    compare_snap(kind, rust, before, what, id);
}

// A registered house (index 3, House 3) on both sides.
void make_house3(HouseClass *&ch, void *&rh) {
    ch = new HouseClass();
    HouseTypeClass *cht = new HouseTypeClass(); cht->House = 3;
    ch->Class = cht;
    CNC_IOObj_RegisterHouse(3, ch);
    rh = cnc_ioobj_td_new_house_registered(3);
    void *rht = cnc_ioobj_td_new_housetype(3);
    cnc_ioobj_td_set_ptr(K_HOUSE, rh, 8, rht);
}

} // namespace

int main() {
    std::printf("IOOBJ TD differential test (original C++ semantics vs translated Rust)\n");
    int id = 0;

    // Object + Next + Trigger.
    {
        ObjectClass *ca = new ObjectClass(); ca->Id = 10; CNC_IOObj_RegisterObject(ca);
        ObjectClass *cb = new ObjectClass(); cb->Id = 11; CNC_IOObj_RegisterObject(cb);
        TriggerClass *ct = new TriggerClass(); ct->Id = 12; CNC_IOObj_RegisterTrigger(ct);
        ca->Next = cb; ca->Trigger = ct;
        void *ra = cnc_ioobj_td_new(K_OBJECT, 10);
        void *rb = cnc_ioobj_td_new(K_OBJECT, 11);
        void *rt = cnc_ioobj_td_new(K_TRIGGER, 12);
        cnc_ioobj_td_set_ptr(K_OBJECT, ra, 1, rb);
        cnc_ioobj_td_set_ptr(K_OBJECT, ra, 2, rt);
        roundtrip(K_OBJECT, ca, ra, snap_obj(*ca), "object next/trigger", id++);
    }

    // Techno chain: cargo + radio + next + house.
    {
        HouseClass *ch; void *rh; make_house3(ch, rh);
        TechnoClass *ct = new TechnoClass(); ct->Id = 30; CNC_IOObj_RegisterTechno(ct); ct->House = ch;
        InfantryClass *chold = new InfantryClass(); chold->Id = 31; CNC_IOObj_RegisterInfantry(chold); chold->House = ch;
        RadioClass *cr = new RadioClass(); cr->Id = 32; CNC_IOObj_RegisterTechno((TechnoClass *)cr);
        ObjectClass *cn = new ObjectClass(); cn->Id = 33; CNC_IOObj_RegisterObject(cn);
        ct->CargoHold = chold; ct->Radio = cr; ct->Next = cn;
        void *rt = cnc_ioobj_td_new(K_TECHNO, 30);
        void *rhold = cnc_ioobj_td_new(K_INFANTRY, 31);
        void *rr = cnc_ioobj_td_new(K_RADIO, 32);
        void *rn = cnc_ioobj_td_new(K_OBJECT, 33);
        cnc_ioobj_td_set_ptr(K_TECHNO, rt, 4, rhold);
        cnc_ioobj_td_set_ptr(K_TECHNO, rt, 3, rr);
        cnc_ioobj_td_set_ptr(K_TECHNO, rt, 1, rn);
        cnc_ioobj_td_set_ptr(K_TECHNO, rt, 5, rh);
        cnc_ioobj_td_set_ptr(K_INFANTRY, rhold, 5, rh);
        roundtrip(K_TECHNO, ct, rt, snap_techno(*ct), "techno chain", id++);
        // Radio standalone.
        RadioClass *cr2 = new RadioClass(); cr2->Id = 34; CNC_IOObj_RegisterTechno((TechnoClass *)cr2);
        cr->Radio = cr2;
        void *rr2 = cnc_ioobj_td_new(K_RADIO, 34);
        cnc_ioobj_td_set_ptr(K_RADIO, rr, 3, rr2);
        std::vector<int64_t> rsnap = snap_obj(*cr);
        rsnap.push_back(target_of(cr->Radio));
        roundtrip(K_RADIO, cr, rr, rsnap, "radio link", id++);
    }

    // Foot: team + member + active.
    {
        HouseClass *ch; void *rh; make_house3(ch, rh);
        FootClass *cf = new FootClass(); cf->Id = 20; CNC_IOObj_RegisterFoot(cf); cf->House = ch;
        InfantryClass *cm = new InfantryClass(); cm->Id = 21; cm->IsActive = true; CNC_IOObj_RegisterInfantry(cm); cm->House = ch;
        TeamClass *cteam = new TeamClass(); cteam->Id = 22; CNC_IOObj_RegisterTeam(cteam);
        cf->Member = cm; cf->Team = cteam;
        void *rf = cnc_ioobj_td_new(K_FOOT, 20);
        void *rm = cnc_ioobj_td_new(K_INFANTRY, 21);
        void *rteam = cnc_ioobj_td_new(K_TEAM, 22);
        cnc_ioobj_td_set_ptr(K_FOOT, rf, 5, rh);
        cnc_ioobj_td_set_ptr(K_FOOT, rf, 7, rm);
        cnc_ioobj_td_set_ptr(K_FOOT, rf, 6, rteam);
        cnc_ioobj_td_set_int(K_INFANTRY, rm, 16, 1);
        cnc_ioobj_td_set_ptr(K_INFANTRY, rm, 5, rh);
        roundtrip(K_FOOT, cf, rf, snap_foot(*cf), "foot member/team", id++);
    }

    // Bullet: class + payback + next.
    {
        BulletClass *cb = new BulletClass(); cb->Id = 40; CNC_IOObj_RegisterObject(cb);
        BulletTypeClass *cbt = new BulletTypeClass(); cbt->Id = 14; cbt->Type = 14; cb->Class = cbt;
        TechnoClass *cp = new TechnoClass(); cp->Id = 41; CNC_IOObj_RegisterTechno(cp);
        ObjectClass *cn = new ObjectClass(); cn->Id = 42; CNC_IOObj_RegisterObject(cn);
        cb->Payback = cp; cb->Next = cn;
        void *rb = cnc_ioobj_td_new(K_BULLET, 40);
        void *rbt = cnc_ioobj_td_new_type(4, 14);
        void *rp = cnc_ioobj_td_new(K_TECHNO, 41);
        void *rn = cnc_ioobj_td_new(K_OBJECT, 42);
        cnc_ioobj_td_set_ptr(K_BULLET, rb, 8, rbt);
        cnc_ioobj_td_set_ptr(K_BULLET, rb, 10, rp);
        cnc_ioobj_td_set_ptr(K_BULLET, rb, 1, rn);
        std::vector<int64_t> bsnap = snap_obj(*cb);
        bsnap.push_back(target_of(cb->Class));
        bsnap.push_back(target_of(cb->Payback));
        roundtrip(K_BULLET, cb, rb, bsnap, "bullet", id++);
    }

    // Team decode kinds (infantry/unit/aircraft members).
    {
        HouseClass *ch; void *rh; make_house3(ch, rh);
        TeamTypeClass *ctt = new TeamTypeClass(); ctt->Id = 41; CNC_IOObj_RegisterTeamType(ctt);
        for (int k = 0; k < 3; k++) {
            TeamClass *ct = new TeamClass(); ct->Id = 40 + k; CNC_IOObj_RegisterTeam(ct);
            ct->Class = ctt; ct->House = ch;
            FootClass *cm = NULL;
            uint32_t rk = K_INFANTRY;
            if (k == 0) { InfantryClass *c = new InfantryClass(); c->Id = 50; CNC_IOObj_RegisterInfantry(c); cm = c; }
            if (k == 1) { UnitClass *c = new UnitClass(); c->Id = 51; CNC_IOObj_RegisterUnit(c); cm = c; }
            if (k == 2) { AircraftClass *c = new AircraftClass(); c->Id = 52; CNC_IOObj_RegisterAircraft(c); cm = c; rk = K_AIRCRAFT; }
            ct->Member = cm;
            void *rt = cnc_ioobj_td_new(K_TEAM, 40 + k);
            void *rtt = cnc_ioobj_td_new(K_TEAMTYPE, 41);
            void *rm = cnc_ioobj_td_new(rk, 50 + k);
            cnc_ioobj_td_set_ptr(K_TEAM, rt, 8, rtt);
            cnc_ioobj_td_set_ptr(K_TEAM, rt, 5, rh);
            cnc_ioobj_td_set_ptr(K_TEAM, rt, 7, rm);
            std::vector<int64_t> tsnap = {ct->Id, target_of(ct->Class), house_tag(ct->House), target_of(ct->Member)};
            roundtrip(K_TEAM, ct, rt, tsnap, "team member kind", id++);
        }
    }

    // TeamType + Trigger.
    {
        TeamTypeClass *ctt = new TeamTypeClass(); ctt->Id = 80; CNC_IOObj_RegisterTeamType(ctt);
        TechnoTypeClass *ct1 = new TechnoTypeClass(); ct1->Id = 60; ct1->Type = 60; CNC_IOObj_RegisterTechnoType(ct1);
        TechnoTypeClass *ct2 = new TechnoTypeClass(); ct2->Id = 61; ct2->Type = 61; CNC_IOObj_RegisterTechnoType(ct2);
        ctt->ClassCount = 2; ctt->Class[0] = ct1; ctt->Class[1] = ct2;
        void *rtt = cnc_ioobj_td_new(K_TEAMTYPE, 80);
        void *rt1 = cnc_ioobj_td_new_type(0, 60);
        void *rt2 = cnc_ioobj_td_new_type(0, 61);
        cnc_ioobj_td_set_int(K_TEAMTYPE, rtt, 14, 2);
        cnc_ioobj_td_set_teamtype_class(rtt, 0, rt1);
        cnc_ioobj_td_set_teamtype_class(rtt, 1, rt2);
        std::vector<int64_t> ttsnap = {80, 2, 60, 61, 0, 0, 0};
        roundtrip(K_TEAMTYPE, ctt, rtt, ttsnap, "teamtype", id++);

        TriggerClass *ctg = new TriggerClass(); ctg->Id = 81; CNC_IOObj_RegisterTrigger(ctg);
        ctg->Team = ctt; ctg->House = 2;
        void *rtg = cnc_ioobj_td_new(K_TRIGGER, 81);
        cnc_ioobj_td_set_ptr(K_TRIGGER, rtg, 6, rtt);
        cnc_ioobj_td_set_int(K_TRIGGER, rtg, 15, 2);
        std::vector<int64_t> tgsnap = {81, 80, 2};
        roundtrip(K_TRIGGER, ctg, rtg, tgsnap, "trigger", id++);
    }

    // Factory + House + Score.
    {
        HouseClass *ch; void *rh; make_house3(ch, rh);
        ch->RemapColor = 7; ch->ActLike = 2; ch->Credits = 12345;
        cnc_ioobj_td_set_int(K_HOUSE, rh, 18, 7);
        cnc_ioobj_td_set_int(K_HOUSE, rh, 17, 2);
        cnc_ioobj_td_set_int(K_HOUSE, rh, 19, 12345);
        FactoryClass *cf = new FactoryClass();
        TechnoClass *co = new TechnoClass(); co->Id = 70; CNC_IOObj_RegisterTechno(co);
        cf->Object = co; cf->House = ch;
        void *rf = cnc_ioobj_td_new(K_FACTORY, 0);
        void *ro = cnc_ioobj_td_new(K_TECHNO, 70);
        cnc_ioobj_td_set_ptr(K_FACTORY, rf, 11, ro);
        cnc_ioobj_td_set_ptr(K_FACTORY, rf, 5, rh);
        roundtrip(K_FACTORY, cf, rf, snap_factory(*cf), "factory", id++);
        roundtrip(K_HOUSE, ch, rh, snap_house(*ch), "house", id++);

        ScoreClass *cs = new ScoreClass();
        void *rs = cnc_ioobj_td_new(K_SCORE, 0);
        roundtrip(K_SCORE, cs, rs, snap_score(*cs), "score", id++);
    }

    // Leaf classes: Class->Type coding (+ Building factory, Unit refinery).
    {
        HouseClass *ch; void *rh; make_house3(ch, rh);
        struct LeafCase { uint32_t kind; uint32_t typekind; int id; int tid; bool foot_house; };
        LeafCase cases[] = {
            {K_INFANTRY, 5, 60, 6, true}, {K_AIRCRAFT, 1, 61, 7, true},
            {K_ANIM, 2, 62, 8, false}, {K_OVERLAY, 6, 63, 9, false},
            {K_SMUDGE, 7, 64, 10, false}, {K_TEMPLATE, 8, 65, 11, false},
            {K_TERRAIN, 9, 66, 12, false}, {K_DRIVE, 10, 67, 13, true},
            {K_TURRET, 10, 68, 13, true}, {K_TARCOM, 10, 69, 13, true},
        };
        for (auto &lc : cases) {
            ObjectClass *co = NULL;
            void *ro = cnc_ioobj_td_new(lc.kind, lc.id);
            void *rty = cnc_ioobj_td_new_type(lc.typekind, lc.tid);
            cnc_ioobj_td_set_ptr(lc.kind, ro, 8, rty);
            if (lc.foot_house) cnc_ioobj_td_set_ptr(lc.kind, ro, 5, rh);
            switch (lc.kind) {
                case K_INFANTRY: { InfantryClass *c = new InfantryClass(); c->Id = lc.id; CNC_IOObj_RegisterInfantry(c); c->House = lc.foot_house ? ch : NULL; InfantryTypeClass *t = new InfantryTypeClass(); t->Id = lc.tid; t->Type = lc.tid; c->Class = t; co = c; break; }
                case K_AIRCRAFT: { AircraftClass *c = new AircraftClass(); c->Id = lc.id; CNC_IOObj_RegisterAircraft(c); c->House = lc.foot_house ? ch : NULL; AircraftTypeClass *t = new AircraftTypeClass(); t->Id = lc.tid; t->Type = lc.tid; c->Class = t; co = c; break; }
                case K_ANIM: { AnimClass *c = new AnimClass(); c->Id = lc.id; CNC_IOObj_RegisterAnim(c); AnimTypeClass *t = new AnimTypeClass(); t->Id = lc.tid; t->Type = lc.tid; c->Class = t; co = c; break; }
                case K_OVERLAY: { OverlayClass *c = new OverlayClass(); c->Id = lc.id; CNC_IOObj_RegisterObject(c); OverlayTypeClass *t = new OverlayTypeClass(); t->Id = lc.tid; t->Type = lc.tid; c->Class = t; co = c; break; }
                case K_SMUDGE: { SmudgeClass *c = new SmudgeClass(); c->Id = lc.id; CNC_IOObj_RegisterObject(c); SmudgeTypeClass *t = new SmudgeTypeClass(); t->Id = lc.tid; t->Type = lc.tid; c->Class = t; co = c; break; }
                case K_TEMPLATE: { TemplateClass *c = new TemplateClass(); c->Id = lc.id; CNC_IOObj_RegisterObject(c); TemplateTypeClass *t = new TemplateTypeClass(); t->Id = lc.tid; t->Type = lc.tid; c->Class = t; co = c; break; }
                case K_TERRAIN: { TerrainClass *c = new TerrainClass(); c->Id = lc.id; CNC_IOObj_RegisterObject(c); TerrainTypeClass *t = new TerrainTypeClass(); t->Id = lc.tid; t->Type = lc.tid; c->Class = t; co = c; break; }
                case K_DRIVE: { DriveClass *c = new DriveClass(); c->Id = lc.id; CNC_IOObj_RegisterFoot(c); c->House = ch; UnitTypeClass *t = new UnitTypeClass(); t->Id = lc.tid; t->Type = lc.tid; c->Class = t; co = c; break; }
                case K_TURRET: { TurretClass *c = new TurretClass(); c->Id = lc.id; CNC_IOObj_RegisterFoot(c); c->House = ch; UnitTypeClass *t = new UnitTypeClass(); t->Id = lc.tid; t->Type = lc.tid; c->Class = t; co = c; break; }
                case K_TARCOM: { TarComClass *c = new TarComClass(); c->Id = lc.id; CNC_IOObj_RegisterFoot(c); c->House = ch; UnitTypeClass *t = new UnitTypeClass(); t->Id = lc.tid; t->Type = lc.tid; c->Class = t; co = c; break; }
                default: break;
            }
            std::vector<int64_t> before;
            if (lc.kind == K_INFANTRY) before = snap_foot(*(InfantryClass *)co);
            else if (lc.kind == K_AIRCRAFT) before = snap_foot(*(AircraftClass *)co);
            else if (lc.kind == K_DRIVE || lc.kind == K_TURRET || lc.kind == K_TARCOM) before = snap_foot(*(FootClass *)co);
            else before = snap_obj(*co);
            // Append Class tag (and keep layout comparable both sides).
            int64_t classtag = 0;
            switch (lc.kind) {
                case K_INFANTRY: classtag = target_of(((InfantryClass *)co)->Class); break;
                case K_AIRCRAFT: classtag = target_of(((AircraftClass *)co)->Class); break;
                case K_ANIM: classtag = target_of(((AnimClass *)co)->Class); break;
                case K_OVERLAY: classtag = target_of(((OverlayClass *)co)->Class); break;
                case K_SMUDGE: classtag = target_of(((SmudgeClass *)co)->Class); break;
                case K_TEMPLATE: classtag = target_of(((TemplateClass *)co)->Class); break;
                case K_TERRAIN: classtag = target_of(((TerrainClass *)co)->Class); break;
                default: classtag = target_of(((DriveClass *)co)->Class); break;
            }
            before.push_back(classtag);
            // Rust snapshot for these kinds appends Class last too
            // (foot kinds) or after Object fields (object kinds);
            // Anim also has Object/VirtualAnim (null) before Class in
            // Rust layout -- handle by direct expected vectors below.
            if (lc.kind == K_ANIM) {
                before = {lc.id, 0, 0, classtag, 0, 0};
            }
            if (lc.kind == K_OVERLAY || lc.kind == K_SMUDGE || lc.kind == K_TEMPLATE || lc.kind == K_TERRAIN) {
                before = {lc.id, 0, 0, classtag};
            }
            roundtrip(lc.kind, co, ro, before, "leaf class", id++);
        }

        // Building + factory pool; Unit + refinery.
        {
            BuildingClass *cb = new BuildingClass(); cb->Id = 70; CNC_IOObj_RegisterBuilding(cb); cb->House = ch;
            BuildingTypeClass *cbt = new BuildingTypeClass(); cbt->Id = 15; cbt->Type = 15; cb->Class = cbt;
            FactoryClass *cfac = new FactoryClass(); Factories.Pool[2] = cfac; cb->Factory = cfac;
            void *rb = cnc_ioobj_td_new(K_BUILDING, 70);
            void *rbt = cnc_ioobj_td_new_type(3, 15);
            void *rfac = cnc_ioobj_td_new(K_FACTORY, 0);
            cnc_ioobj_td_factory_pool_set(2, rfac);
            cnc_ioobj_td_set_ptr(K_BUILDING, rb, 5, rh);
            cnc_ioobj_td_set_ptr(K_BUILDING, rb, 8, rbt);
            cnc_ioobj_td_set_ptr(K_BUILDING, rb, 9, rfac);
            std::vector<int64_t> bsnap = snap_techno(*cb);
            bsnap.push_back(target_of(cb->Class));
            bsnap.push_back(factory_tag(cb->Factory));
            roundtrip(K_BUILDING, cb, rb, bsnap, "building factory", id++);

            UnitClass *cu = new UnitClass(); cu->Id = 71; CNC_IOObj_RegisterUnit(cu); cu->House = ch;
            UnitTypeClass *cut = new UnitTypeClass(); cut->Id = 16; cut->Type = 16; cu->Class = cut;
            BuildingClass *cref = new BuildingClass(); cref->Id = 72; CNC_IOObj_RegisterBuilding(cref);
            cu->TiberiumUnloadRefinery = cref;
            void *ru = cnc_ioobj_td_new(K_UNIT, 71);
            void *rut = cnc_ioobj_td_new_type(10, 16);
            void *rref = cnc_ioobj_td_new(K_BUILDING, 72);
            cnc_ioobj_td_set_ptr(K_UNIT, ru, 5, rh);
            cnc_ioobj_td_set_ptr(K_UNIT, ru, 8, rut);
            cnc_ioobj_td_set_ptr(K_UNIT, ru, 13, rref);
            std::vector<int64_t> usnap = snap_foot(*cu);
            usnap.push_back(target_of(cu->Class));
            usnap.push_back(target_of(cu->TiberiumUnloadRefinery));
            roundtrip(K_UNIT, cu, ru, usnap, "unit refinery", id++);
        }
    }

    // Layer: code/decode, save/load, truncated load.
    {
        LayerClass *cl = new LayerClass();
        ObjectClass *ca = new ObjectClass(); ca->Id = 80; CNC_IOObj_RegisterObject(ca);
        FootClass *cb = new FootClass(); cb->Id = 81; CNC_IOObj_RegisterFoot(cb);
        cl->Add(ca); cl->Add(cb);
        void *rl = cnc_ioobj_td_new(K_LAYER, 0);
        void *ra = cnc_ioobj_td_new(K_OBJECT, 80);
        void *rb = cnc_ioobj_td_new(K_FOOT, 81);
        cnc_ioobj_td_layer_add(rl, ra);
        cnc_ioobj_td_layer_add(rl, rb);
        roundtrip(K_LAYER, cl, rl, snap_layer(*cl), "layer code", id++);

        unsigned char cbuf[64];
        FileClass cfile(cbuf, 64);
        check_eq(cl->Save(cfile) ? 1 : 0, 1, "layer save cpp", id);
        void *rfile = cnc_ioobj_td_file_new_cap(64);
        check_eq(cnc_ioobj_td_save(K_LAYER, rl, rfile), 1, "layer save rust", id);
        check_eq(cnc_ioobj_td_file_len(rfile), cfile.Len, "layer save len", id);
        unsigned char rbuf[64];
        cnc_ioobj_td_file_copy(rfile, rbuf, 64);
        int32_t ccount = 0, rcount = 0;
        std::memcpy(&ccount, cbuf, 4);
        std::memcpy(&rcount, rbuf, 4);
        check_eq(rcount, ccount, "layer save count", id);
        void *cptrs[2] = {ca, cb};
        void *rptrs[2] = {ra, rb};
        for (int i = 0; i < 2; i++) {
            void *cp = nullptr, *rp = nullptr;
            std::memcpy(&cp, cbuf + 4 + i * (int)sizeof(void *), sizeof(void *));
            std::memcpy(&rp, rbuf + 4 + i * (int)sizeof(void *), sizeof(void *));
            int cid = cp == cptrs[0] ? 80 : cp == cptrs[1] ? 81 : -1;
            int rid = rp == rptrs[0] ? 80 : rp == rptrs[1] ? 81 : -1;
            check_eq(rid, cid, "layer save ptr id", id);
        }

        LayerClass cl2;
        FileClass crd(cbuf, cfile.Len);
        check_eq(cl2.Load(crd) ? 1 : 0, 1, "layer load cpp", id);
        void *rl2 = cnc_ioobj_td_new(K_LAYER, 0);
        void *rrd = cnc_ioobj_td_file_new(rbuf, cnc_ioobj_td_file_len(rfile));
        check_eq(cnc_ioobj_td_load(K_LAYER, rl2, rrd), 1, "layer load rust", id);
        compare_snap(K_LAYER, rl2, snap_layer(cl2), "layer loaded", id);

        FileClass ctrd(cbuf, 4 + (int)sizeof(void *));
        LayerClass cl3;
        check_eq(cl3.Load(ctrd) ? 1 : 0, 0, "layer load trunc cpp", id);
        void *rl3 = cnc_ioobj_td_new(K_LAYER, 0);
        void *rrd3 = cnc_ioobj_td_file_new(rbuf, 4 + (int)sizeof(void *));
        check_eq(cnc_ioobj_td_load(K_LAYER, rl3, rrd3), 0, "layer load trunc rust", id);
        compare_snap(K_LAYER, rl3, snap_layer(cl3), "layer trunc state", id);
        id++;
    }

    // Per-class Load/Save round-trip (Infantry) + Trigger registration.
    {
        HouseClass *ch; void *rh; make_house3(ch, rh);
        InfantryClass *ci = new InfantryClass(); ci->Id = 90; CNC_IOObj_RegisterInfantry(ci); ci->House = ch;
        InfantryTypeClass *cit = new InfantryTypeClass(); cit->Id = 6; cit->Type = 6; ci->Class = cit;
        unsigned char cbuf[256];
        FileClass cfile(cbuf, 256);
        check_eq(ci->Save(cfile) ? 1 : 0, 1, "infantry save cpp", id);
        InfantryClass ci2;
        FileClass crd(cbuf, cfile.Len);
        check_eq(ci2.Load(crd) ? 1 : 0, 1, "infantry load cpp", id);

        void *ri = cnc_ioobj_td_new(K_INFANTRY, 90);
        void *rit = cnc_ioobj_td_new_type(5, 6);
        cnc_ioobj_td_set_ptr(K_INFANTRY, ri, 5, rh);
        cnc_ioobj_td_set_ptr(K_INFANTRY, ri, 8, rit);
        void *rfile = cnc_ioobj_td_file_new_cap(256);
        check_eq(cnc_ioobj_td_save(K_INFANTRY, ri, rfile), 1, "infantry save rust", id);
        check_eq(cnc_ioobj_td_file_len(rfile), cfile.Len, "infantry save len", id);
        unsigned char rbuf[256];
        cnc_ioobj_td_file_copy(rfile, rbuf, 256);
        // Raw bytes differ in the House pointer value (per-side
        // addresses); length + loaded snapshots above/below cover it.
        void *ri2 = cnc_ioobj_td_new(K_INFANTRY, 0);
        void *rrd = cnc_ioobj_td_file_new(rbuf, cnc_ioobj_td_file_len(rfile));
        check_eq(cnc_ioobj_td_load(K_INFANTRY, ri2, rrd), 1, "infantry load rust", id);
        std::vector<int64_t> isnap = snap_foot(ci2);
        isnap.push_back(target_of(ci2.Class));
        compare_snap(K_INFANTRY, ri2, isnap, "infantry loaded", id);

        // Trigger Load registers into HouseTriggers[2] on both sides.
        CNC_IOObj_ResetRegistry();
        cnc_ioobj_td_reset_registry();
        TriggerClass *ctg = new TriggerClass(); ctg->Id = 95; ctg->House = 2;
        unsigned char tbuf[64];
        FileClass tfile(tbuf, 64);
        check_eq(ctg->Save(tfile) ? 1 : 0, 1, "trigger save cpp", id);
        TriggerClass ctg2;
        FileClass trd(tbuf, tfile.Len);
        check_eq(ctg2.Load(trd) ? 1 : 0, 1, "trigger load cpp", id);
        check_eq(CNC_IOObj_TriggerCount(2), 1, "trigger count cpp", id);

        void *rtg = cnc_ioobj_td_new(K_TRIGGER, 95);
        cnc_ioobj_td_set_int(K_TRIGGER, rtg, 15, 2);
        void *rtfile = cnc_ioobj_td_file_new_cap(64);
        check_eq(cnc_ioobj_td_save(K_TRIGGER, rtg, rtfile), 1, "trigger save rust", id);
        unsigned char rtbuf[64];
        cnc_ioobj_td_file_copy(rtfile, rtbuf, 64);
        void *rtg2 = cnc_ioobj_td_new(K_TRIGGER, 0);
        void *rtrd = cnc_ioobj_td_file_new(rtbuf, cnc_ioobj_td_file_len(rtfile));
        check_eq(cnc_ioobj_td_load(K_TRIGGER, rtg2, rtrd), 1, "trigger load rust", id);
        check_eq(cnc_ioobj_td_trigger_count(2), 1, "trigger count rust", id);
        id++;
    }

    std::printf("ioobj_td_diff: %d checks, %d failures\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
