// Differential test: the IOOBJ pointer coding (REDALERT/IOOBJ.CPP) vs
// the cpp2rust translation.
//
// Both sides run the `ioobjstub.h` closure: linked stub objects with
// the same ids (C++ registry on the left, the translated registry on
// the right). After wiring, after Code_Pointers and after
// Decode_Pointers the per-kind snapshots (ids/targets/counters) are
// compared. Layer Load/Save compare structurally: counts equal and
// every stored pointer resolves to the same stub id on both sides;
// truncated streams fail identically.
//
// Build/run (mirrors `cpp/harness/run.sh` conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/ioobj -isystem cpp/win32shim \
//     cpp/harness/ioobj_diff.cpp cpp/extracted/ioobj/ioobj.cpp \
//     cpp/extracted/ioobj/ioobjstub.cpp \
//     rust/target/release/libcnc_ioobj.a -lpthread -ldl -lm \
//     -o /tmp/cnc_ioobj_diff
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <vector>

#include "ioobjstub.h"

extern "C" {
void *cnc_ioobj_new(uint32_t kind, int32_t id);
void *cnc_ioobj_new_housetype(int32_t house);
void *cnc_ioobj_new_house_registered(int32_t index);
void *cnc_ioobj_new_technotype(int32_t id);
void cnc_ioobj_destroy(uint32_t kind, void *ptr);
void cnc_ioobj_destroy_housetype(void *ptr);
void cnc_ioobj_destroy_technotype(void *ptr);
void cnc_ioobj_set_next(void *ptr, void *target);
void cnc_ioobj_set_radio(void *ptr, void *target);
void cnc_ioobj_set_cargo_hold(void *ptr, void *target);
void cnc_ioobj_set_payback(void *ptr, void *target);
void cnc_ioobj_set_foot_member(void *ptr, void *target);
void cnc_ioobj_set_foot_active(void *ptr, int32_t active);
void cnc_ioobj_set_team_member(void *ptr, void *target);
void cnc_ioobj_set_factory_object(void *ptr, void *target);
void cnc_ioobj_set_factory_house(void *ptr, void *house);
void cnc_ioobj_set_teamtype_count(void *ptr, int32_t count);
void cnc_ioobj_set_teamtype_member(void *ptr, int32_t index, void *cls, int32_t qty);
void cnc_ioobj_set_house_class(void *ptr, void *cls);
void cnc_ioobj_set_house_fields(void *ptr, int32_t remap, int32_t actlike, int32_t credits);
void cnc_ioobj_layer_add(void *ptr, void *obj);
void *cnc_ioobj_straw_new(uint8_t const *data, int32_t len);
void cnc_ioobj_straw_destroy(void *ptr);
int32_t cnc_ioobj_straw_pos(void *ptr);
void *cnc_ioobj_pipe_new(int32_t cap);
void cnc_ioobj_pipe_destroy(void *ptr);
int32_t cnc_ioobj_pipe_len(void *ptr);
int32_t cnc_ioobj_pipe_copy(void *ptr, uint8_t *out, int32_t cap);
int32_t cnc_ioobj_layer_load(void *ptr, void *straw);
int32_t cnc_ioobj_layer_save(void *ptr, void *pipe);
void cnc_ioobj_code(uint32_t kind, void *ptr);
void cnc_ioobj_decode(uint32_t kind, void *ptr);
int32_t cnc_ioobj_snapshot(uint32_t kind, void *ptr, int64_t *out, int32_t len);
}

enum {
    K_OBJECT = 0, K_TECHNO = 1, K_FOOT = 2, K_BULLET = 3, K_RADIO = 4,
    K_TEAM = 5, K_TEAMTYPE = 6, K_TRIGGERTYPE = 7, K_FACTORY = 8,
    K_HOUSE = 9, K_SCORE = 10, K_LAYER = 11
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
    int32_t n = cnc_ioobj_snapshot(kind, rust, buf, 80);
    check_eq(n, (int64_t)expected.size(), what, id);
    int32_t m = n < (int32_t)expected.size() ? n : (int32_t)expected.size();
    for (int32_t i = 0; i < m; i++) check_eq(buf[i], expected[(size_t)i], what, id);
}

void code_both(uint32_t kind, void *cpp, void *rust) {
    switch (kind) {
        case K_OBJECT: ((ObjectClass *)cpp)->Code_Pointers(); break;
        case K_TECHNO: ((TechnoClass *)cpp)->Code_Pointers(); break;
        case K_FOOT: ((FootClass *)cpp)->Code_Pointers(); break;
        case K_BULLET: ((BulletClass *)cpp)->Code_Pointers(); break;
        case K_RADIO: ((RadioClass *)cpp)->Code_Pointers(); break;
        case K_TEAM: ((TeamClass *)cpp)->Code_Pointers(); break;
        case K_TEAMTYPE: ((TeamTypeClass *)cpp)->Code_Pointers(); break;
        case K_TRIGGERTYPE: ((TriggerTypeClass *)cpp)->Code_Pointers(); break;
        case K_FACTORY: ((FactoryClass *)cpp)->Code_Pointers(); break;
        case K_HOUSE: ((HouseClass *)cpp)->Code_Pointers(); break;
        case K_SCORE: ((ScoreClass *)cpp)->Code_Pointers(); break;
        case K_LAYER: ((LayerClass *)cpp)->Code_Pointers(); break;
    }
    cnc_ioobj_code(kind, rust);
}

void decode_both(uint32_t kind, void *cpp, void *rust) {
    switch (kind) {
        case K_OBJECT: ((ObjectClass *)cpp)->Decode_Pointers(); break;
        case K_TECHNO: ((TechnoClass *)cpp)->Decode_Pointers(); break;
        case K_FOOT: ((FootClass *)cpp)->Decode_Pointers(); break;
        case K_BULLET: ((BulletClass *)cpp)->Decode_Pointers(); break;
        case K_RADIO: ((RadioClass *)cpp)->Decode_Pointers(); break;
        case K_TEAM: ((TeamClass *)cpp)->Decode_Pointers(); break;
        case K_TEAMTYPE: ((TeamTypeClass *)cpp)->Decode_Pointers(); break;
        case K_TRIGGERTYPE: ((TriggerTypeClass *)cpp)->Decode_Pointers(); break;
        case K_FACTORY: ((FactoryClass *)cpp)->Decode_Pointers(); break;
        case K_HOUSE: ((HouseClass *)cpp)->Decode_Pointers(); break;
        case K_SCORE: ((ScoreClass *)cpp)->Decode_Pointers(); break;
        case K_LAYER: ((LayerClass *)cpp)->Decode_Pointers(); break;
    }
    cnc_ioobj_decode(kind, rust);
}

std::vector<int64_t> snap_object(ObjectClass const &p) { return {p.Id, target_of(p.Next)}; }
std::vector<int64_t> snap_techno(TechnoClass const &p) {
    return {p.Id, target_of(p.Next), target_of(p.Radio), target_of(p.CargoHold)};
}
std::vector<int64_t> snap_foot(FootClass const &p) {
    return {p.Id, target_of(p.Next), target_of(p.Radio), target_of(p.CargoHold),
            target_of(p.Member), p.IsActive ? 1 : 0};
}
std::vector<int64_t> snap_bullet(BulletClass const &p) { return {p.Id, target_of(p.Next), target_of(p.Payback)}; }
std::vector<int64_t> snap_radio(RadioClass const &p) { return {p.Id, target_of(p.Next), target_of(p.Radio)}; }
std::vector<int64_t> snap_team(TeamClass const &p) { return {target_of(p.Member)}; }
std::vector<int64_t> snap_teamtype(TeamTypeClass const &p) {
    std::vector<int64_t> v{p.ClassCount};
    for (int i = 0; i < 5; i++) { v.push_back(target_of(p.Members[i].Class)); v.push_back(p.Members[i].Quantity); }
    return v;
}
std::vector<int64_t> snap_trigger(TriggerTypeClass const &p) {
    return {p.Action1.CodeCalls, p.Action1.DecodeCalls, p.Action2.CodeCalls, p.Action2.DecodeCalls};
}
std::vector<int64_t> snap_factory(FactoryClass const &p) {
    return {target_of(p.Object), CNC_IOObj_HouseIndex(p.House)};
}
std::vector<int64_t> snap_house(HouseClass const &p) {
    return {p.RemapColor, p.ActLike, p.Credits, p.InitCalls, p.Class ? p.Class->House : -1};
}
std::vector<int64_t> snap_score(ScoreClass const &p) { return {p.RealTime.StopCalls, p.RealTime.StartCalls}; }
std::vector<int64_t> snap_layer(LayerClass const &p) {
    std::vector<int64_t> v{p.Count()};
    for (int i = 0; i < p.Count(); i++) v.push_back(target_of(p[i]));
    return v;
}

void roundtrip(uint32_t kind, void *cpp, void *rust, std::vector<int64_t> const &before,
               std::vector<int64_t> const &coded, const char *what, int id) {
    compare_snap(kind, rust, before, what, id);
    code_both(kind, cpp, rust);
    compare_snap(kind, rust, coded, what, id);
    decode_both(kind, cpp, rust);
    compare_snap(kind, rust, before, what, id);
}

} // namespace

int main() {
    std::printf("IOOBJ differential test (original C++ semantics vs translated Rust)\n");
    int id = 0;

    // Object + Next.
    {
        ObjectClass *ca = new ObjectClass(); ca->Id = 10; CNC_IOObj_RegisterObject(ca);
        ObjectClass *cb = new ObjectClass(); cb->Id = 11; CNC_IOObj_RegisterObject(cb);
        ca->Next = cb;
        void *ra = cnc_ioobj_new(K_OBJECT, 10);
        void *rb = cnc_ioobj_new(K_OBJECT, 11);
        cnc_ioobj_set_next(ra, rb);
        roundtrip(K_OBJECT, ca, ra, snap_object(*ca), {10, 11}, "object next", id++);
        ObjectClass *cl = new ObjectClass(); cl->Id = 12; CNC_IOObj_RegisterObject(cl);
        void *rl = cnc_ioobj_new(K_OBJECT, 12);
        roundtrip(K_OBJECT, cl, rl, snap_object(*cl), {12, 0}, "object lone", id++);
    }

    // Techno: cargo + radio + next chain.
    {
        TechnoClass *ct = new TechnoClass(); ct->Id = 30; CNC_IOObj_RegisterTechno(ct);
        FootClass *ch = new FootClass(); ch->Id = 31; CNC_IOObj_RegisterFoot(ch);
        RadioClass *cr = new RadioClass(); cr->Id = 32; CNC_IOObj_RegisterTechno((TechnoClass *)cr);
        ObjectClass *cn = new ObjectClass(); cn->Id = 33; CNC_IOObj_RegisterObject(cn);
        ct->CargoHold = ch; ct->Radio = cr; ct->Next = cn;
        void *rt = cnc_ioobj_new(K_TECHNO, 30);
        void *rh = cnc_ioobj_new(K_FOOT, 31);
        void *rr = cnc_ioobj_new(K_RADIO, 32);
        void *rn = cnc_ioobj_new(K_OBJECT, 33);
        cnc_ioobj_set_cargo_hold(rt, rh);
        cnc_ioobj_set_radio(rt, rr);
        cnc_ioobj_set_next(rt, rn);
        roundtrip(K_TECHNO, ct, rt, snap_techno(*ct), {30, 33, 32, 31}, "techno chain", id++);
        // Radio standalone roundtrip (Radio -> radio2).
        RadioClass *cr2 = new RadioClass(); cr2->Id = 34; CNC_IOObj_RegisterTechno((TechnoClass *)cr2);
        cr->Radio = cr2;
        void *rr2 = cnc_ioobj_new(K_RADIO, 34);
        cnc_ioobj_set_radio(rr, rr2);
        roundtrip(K_RADIO, cr, rr, snap_radio(*cr), {32, 0, 34}, "radio link", id++);
    }

    // Foot: active / inactive / null member.
    {
        FootClass *cf = new FootClass(); cf->Id = 20; CNC_IOObj_RegisterFoot(cf);
        FootClass *cm = new FootClass(); cm->Id = 21; cm->IsActive = true; CNC_IOObj_RegisterFoot(cm);
        cf->Member = cm;
        void *rf = cnc_ioobj_new(K_FOOT, 20);
        void *rm = cnc_ioobj_new(K_FOOT, 21);
        cnc_ioobj_set_foot_member(rf, rm);
        cnc_ioobj_set_foot_active(rm, 1);
        roundtrip(K_FOOT, cf, rf, snap_foot(*cf), {20, 0, 0, 0, 21, 0}, "foot active", id++);
        cm->IsActive = false;
        cnc_ioobj_set_foot_active(rm, 0);
        // Coded snapshot differs (member -> NONE); decode leaves null,
        // so compare coded explicitly then restore wiring by hand.
        compare_snap(K_FOOT, rf, snap_foot(*cf), "foot inactive pre", id);
        code_both(K_FOOT, cf, rf);
        compare_snap(K_FOOT, rf, {20, 0, 0, 0, 0, 0}, "foot inactive coded", id);
        decode_both(K_FOOT, cf, rf);
        compare_snap(K_FOOT, rf, {20, 0, 0, 0, 0, 0}, "foot inactive decoded", id);
        id++;
        FootClass *cg = new FootClass(); cg->Id = 22; CNC_IOObj_RegisterFoot(cg);
        void *rg = cnc_ioobj_new(K_FOOT, 22);
        roundtrip(K_FOOT, cg, rg, snap_foot(*cg), {22, 0, 0, 0, 0, 0}, "foot null", id++);
    }

    // Bullet: payback + next.
    {
        BulletClass *cb = new BulletClass(); cb->Id = 40; CNC_IOObj_RegisterObject(cb);
        TechnoClass *cp = new TechnoClass(); cp->Id = 41; CNC_IOObj_RegisterTechno(cp);
        ObjectClass *cn = new ObjectClass(); cn->Id = 42; CNC_IOObj_RegisterObject(cn);
        cb->Payback = cp; cb->Next = cn;
        void *rb = cnc_ioobj_new(K_BULLET, 40);
        void *rp = cnc_ioobj_new(K_TECHNO, 41);
        void *rn = cnc_ioobj_new(K_OBJECT, 42);
        cnc_ioobj_set_payback(rb, rp);
        cnc_ioobj_set_next(rb, rn);
        roundtrip(K_BULLET, cb, rb, snap_bullet(*cb), {40, 42, 41}, "bullet", id++);
    }

    // Team + TeamType.
    {
        TeamClass *ct = new TeamClass();
        FootClass *cf = new FootClass(); cf->Id = 50; CNC_IOObj_RegisterFoot(cf);
        ct->Member = cf;
        void *rt = cnc_ioobj_new(K_TEAM, 0);
        void *rf = cnc_ioobj_new(K_FOOT, 50);
        cnc_ioobj_set_team_member(rt, rf);
        roundtrip(K_TEAM, ct, rt, snap_team(*ct), {50}, "team", id++);

        TeamTypeClass *ctt = new TeamTypeClass();
        TechnoTypeClass *ct1 = new TechnoTypeClass(); ct1->Id = 60; CNC_IOObj_RegisterTechnoType(ct1);
        TechnoTypeClass *ct2 = new TechnoTypeClass(); ct2->Id = 61; CNC_IOObj_RegisterTechnoType(ct2);
        ctt->ClassCount = 2;
        ctt->Members[0].Class = ct1; ctt->Members[0].Quantity = 3;
        ctt->Members[1].Class = ct2; ctt->Members[1].Quantity = 5;
        void *rtt = cnc_ioobj_new(K_TEAMTYPE, 0);
        void *rt1 = cnc_ioobj_new_technotype(60);
        void *rt2 = cnc_ioobj_new_technotype(61);
        cnc_ioobj_set_teamtype_count(rtt, 2);
        cnc_ioobj_set_teamtype_member(rtt, 0, rt1, 3);
        cnc_ioobj_set_teamtype_member(rtt, 1, rt2, 5);
        roundtrip(K_TEAMTYPE, ctt, rtt, snap_teamtype(*ctt), {2, 60, 3, 61, 5, 0, 0, 0, 0, 0, 0}, "teamtype", id++);
    }

    // TriggerType counters.
    {
        TriggerTypeClass *ct = new TriggerTypeClass();
        void *rt = cnc_ioobj_new(K_TRIGGERTYPE, 0);
        compare_snap(K_TRIGGERTYPE, rt, snap_trigger(*ct), "triggertype pre", id);
        code_both(K_TRIGGERTYPE, ct, rt);
        compare_snap(K_TRIGGERTYPE, rt, {1, 0, 1, 0}, "triggertype coded", id);
        decode_both(K_TRIGGERTYPE, ct, rt);
        compare_snap(K_TRIGGERTYPE, rt, {1, 1, 1, 1}, "triggertype decoded", id);
        id++;
    }

    // Factory + House + Score.
    {
        HouseClass *ch = new HouseClass();
        HouseTypeClass *cht = new HouseTypeClass(); cht->House = 3;
        ch->Class = cht; ch->RemapColor = 7; ch->ActLike = 2; ch->Credits = 12345;
        CNC_IOObj_RegisterHouse(3, ch);
        FactoryClass *cf = new FactoryClass();
        TechnoClass *co = new TechnoClass(); co->Id = 70; CNC_IOObj_RegisterTechno(co);
        cf->Object = co; cf->House = ch;
        void *rh = cnc_ioobj_new_house_registered(3);
        void *rht = cnc_ioobj_new_housetype(3);
        cnc_ioobj_set_house_class(rh, rht);
        cnc_ioobj_set_house_fields(rh, 7, 2, 12345);
        void *rf = cnc_ioobj_new(K_FACTORY, 0);
        void *ro = cnc_ioobj_new(K_TECHNO, 70);
        cnc_ioobj_set_factory_object(rf, ro);
        cnc_ioobj_set_factory_house(rf, rh);
        roundtrip(K_FACTORY, cf, rf, snap_factory(*cf), {70, 3}, "factory", id++);
        // House decode re-runs Init_Data.
        ch->Decode_Pointers();
        cnc_ioobj_decode(K_HOUSE, rh);
        compare_snap(K_HOUSE, rh, snap_house(*ch), "house decoded", id++);

        ScoreClass *cs = new ScoreClass();
        void *rs = cnc_ioobj_new(K_SCORE, 0);
        compare_snap(K_SCORE, rs, snap_score(*cs), "score pre", id);
        code_both(K_SCORE, cs, rs);
        compare_snap(K_SCORE, rs, {1, 0}, "score coded", id);
        decode_both(K_SCORE, cs, rs);
        compare_snap(K_SCORE, rs, {1, 1}, "score decoded", id++);
    }

    // Layer: code/decode, save/load, truncated load.
    {
        LayerClass *cl = new LayerClass();
        ObjectClass *ca = new ObjectClass(); ca->Id = 80; CNC_IOObj_RegisterObject(ca);
        FootClass *cb = new FootClass(); cb->Id = 81; CNC_IOObj_RegisterFoot(cb);
        cl->Add(ca); cl->Add(cb);
        void *rl = cnc_ioobj_new(K_LAYER, 0);
        void *ra = cnc_ioobj_new(K_OBJECT, 80);
        void *rb = cnc_ioobj_new(K_FOOT, 81);
        cnc_ioobj_layer_add(rl, ra);
        cnc_ioobj_layer_add(rl, rb);
        roundtrip(K_LAYER, cl, rl, snap_layer(*cl), {2, 80, 81}, "layer code", id++);

        // Save both, compare structure (count + pointer ids).
        unsigned char cbuf[64];
        Pipe cpipe(cbuf, 64);
        check_eq(cl->Save(cpipe) ? 1 : 0, 1, "layer save cpp", id);
        void *rpipe = cnc_ioobj_pipe_new(64);
        check_eq(cnc_ioobj_layer_save(rl, rpipe), 1, "layer save rust", id);
        check_eq(cnc_ioobj_pipe_len(rpipe), cpipe.Len, "layer save len", id);
        unsigned char rbuf[64];
        cnc_ioobj_pipe_copy(rpipe, rbuf, 64);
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

        // Load per side from its own saved bytes.
        LayerClass cl2;
        Straw cstraw(cbuf, cpipe.Len);
        check_eq(cl2.Load(cstraw) ? 1 : 0, 1, "layer load cpp", id);
        void *rl2 = cnc_ioobj_new(K_LAYER, 0);
        void *rstraw = cnc_ioobj_straw_new(rbuf, cnc_ioobj_pipe_len(rpipe));
        check_eq(cnc_ioobj_layer_load(rl2, rstraw), 1, "layer load rust", id);
        compare_snap(K_LAYER, rl2, snap_layer(cl2), "layer loaded", id);

        // Truncated: count says 2, only one pointer present.
        Straw ctraw(cbuf, 4 + (int)sizeof(void *));
        LayerClass cl3;
        check_eq(cl3.Load(ctraw) ? 1 : 0, 0, "layer load trunc cpp", id);
        void *rl3 = cnc_ioobj_new(K_LAYER, 0);
        void *rtraw = cnc_ioobj_straw_new(rbuf, 4 + (int)sizeof(void *));
        check_eq(cnc_ioobj_layer_load(rl3, rtraw), 0, "layer load trunc rust", id);
        compare_snap(K_LAYER, rl3, snap_layer(cl3), "layer trunc state", id);

        // Empty stream fails too.
        Straw cetraw(cbuf, 0);
        LayerClass cl4;
        check_eq(cl4.Load(cetraw) ? 1 : 0, 0, "layer load empty cpp", id);
        id++;
    }

    std::printf("\n%d checks, %d failures\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
