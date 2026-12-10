// Differential test: `TechnoClass`/`TechnoTypeClass` from REDALERT/TECHNO.CPP
// vs the cpp2rust translation.
//
// C++ side: shipped bodies over `cpp/extracted/techno/`.
// Rust side: `rust/cnc_techno`. Both driven with same fixture state.
#include <cstdint>
#include <cstdio>
#include <cstring>
#include "techno.h"

extern "C" {
void *cnc_techno_new(int rtti, int id, int house);
void cnc_techno_destroy(void *p);
int cnc_techno_get_ammo(const void *p);
void cnc_techno_set_ammo(void *p, int v);
int16_t cnc_techno_get_strength(const void *p);
void cnc_techno_set_strength(void *p, int16_t v);
unsigned cnc_techno_get_is_second_shot(const void *p);
int cnc_techno_get_purchase_price(const void *p);
void cnc_techno_set_purchase_price(void *p, int v);
uint16_t cnc_techno_get_tarcom(const void *p);
void cnc_techno_set_tarcom(void *p, uint16_t v);
int cnc_techno_get_cloak(const void *p);
int cnc_techno_how_many_survivors(const void *p);
int cnc_techno_combat_damage(const void *p, int which);
int cnc_techno_raw_cost(const void *p);
void cnc_techno_set_type_cost(void *p, int v);
bool cnc_techno_is_two_shooter(const void *p);
void *cnc_techno_type_new(int rtti, int id);
void cnc_techno_type_destroy(void *p);
void cnc_techno_attach_type(void *p, const void *t);
void cnc_techno_set_type_is_crew(void *p, unsigned v);
void cnc_techno_set_type_max_strength(void *p, uint16_t v);
int cnc_techno_get_type_level(const void *p);
int cnc_techno_get_type_max_ammo(const void *p);
int cnc_techno_cost_of_type(const void *p);
int cnc_techno_repair_cost(const void *p);
int cnc_techno_repair_step(const void *p);
unsigned cnc_techno_get_armor_bias_raw(const void *p);
unsigned cnc_techno_get_is_useless(const void *p);
void cnc_techno_set_is_useless(void *p, unsigned v);
bool cnc_techno_is_players_army(const void *p);
void cnc_techno_set_rtti(void *p, int v);
void cnc_techno_set_is_locked(void *p, unsigned v);
void cnc_techno_set_is_in_limbo(void *p, unsigned v);
int cnc_techno_body_shape(int index);
}

static int checks = 0;
static int failures = 0;
#define CHECK(cond) do { checks++; if (!(cond)) { failures++; if (failures <= 40) std::printf("FAIL line %d: %s\n", __LINE__, #cond); } } while (0)
#define CHECK_EQ(a, b) do { checks++; auto _a = (a); auto _b = (b); if (!(_a == _b)) { failures++; if (failures <= 40) std::printf("FAIL line %d: %s (%lld) != %s (%lld)\n", __LINE__, #a, (long long)_a, #b, (long long)_b); } } while (0)

int main(void) {
    // Pinned shipped values.
    CHECK_EQ(RTTI_NONE, 0);
    CHECK_EQ(RTTI_VESSEL, 30);
    CHECK_EQ(RTTI_COUNT, 32);
    CHECK_EQ(HOUSE_NONE, -1);
    CHECK_EQ(HOUSE_COUNT, 20);
    CHECK_EQ(MISSION_NONE, -1);
    CHECK_EQ(MISSION_HUNT, 14);
    for (int i = 0; i < 32; i++) CHECK_EQ(TechnoClass::BodyShape[i], cnc_techno_body_shape(i));

    // C++ fixture type.
    TechnoTypeClass ctype(RTTI_UNITTYPE, 0, 0, "TEST", REMAP_NONE, 0, 0, 0, 0, 0,
        false, false, true, true, false, false, false, false, true, false, 32, SPEED_NONE, 0);
    void *rtype = cnc_techno_type_new(RTTI_UNITTYPE, 0);

    // Ctor defaults.
    {
        TechnoClass c(RTTI_UNIT, 0, HOUSE_NONE);
        void *r = cnc_techno_new(RTTI_UNIT, 0, HOUSE_NONE);
        CHECK_EQ(c.Ammo, -1); CHECK_EQ(cnc_techno_get_ammo(r), -1);
        CHECK_EQ((int)c.IsSecondShot, 1); CHECK_EQ((int)cnc_techno_get_is_second_shot(r), 1);
        CHECK_EQ(c.PurchasePrice, 0); CHECK_EQ(cnc_techno_get_purchase_price(r), 0);
        CHECK_EQ((int)c.Cloak, (int)UNCLOAKED); CHECK_EQ(cnc_techno_get_cloak(r), (int)UNCLOAKED);
        // ArmorBias/FirepowerBias are fixed(1): raw whole=1.
        CHECK_EQ(c.ArmorBias == fixed(1), true);
        cnc_techno_destroy(r);
    }
    // How_Many_Survivors / Combat_Damage with no weapons.
    {
        TechnoClass c(RTTI_UNIT, 0, HOUSE_NONE);
        c.StoredType = &ctype;
        void *r = cnc_techno_new(RTTI_UNIT, 0, HOUSE_NONE);
        cnc_techno_attach_type(r, rtype);
        CHECK_EQ(c.How_Many_Survivors(), 0);
        CHECK_EQ(cnc_techno_how_many_survivors(r), 0);
        ctype.IsCrew = true; cnc_techno_set_type_is_crew(rtype, 1);
        CHECK_EQ(c.How_Many_Survivors(), 1);
        CHECK_EQ(cnc_techno_how_many_survivors(r), 1);
        CHECK_EQ(c.Combat_Damage(0), 0); CHECK_EQ(cnc_techno_combat_damage(r, 0), 0);
        CHECK_EQ(c.Combat_Damage(1), 0); CHECK_EQ(cnc_techno_combat_damage(r, 1), 0);
        CHECK_EQ(c.Combat_Damage(-1), 0); CHECK_EQ(cnc_techno_combat_damage(r, -1), 0);
        cnc_techno_destroy(r);
    }
    // Type costs.
    {
        ctype.Cost = 700; cnc_techno_set_type_cost(rtype, 700);
        CHECK_EQ(ctype.Raw_Cost(), 700); CHECK_EQ(cnc_techno_raw_cost(rtype), 700);
        CHECK_EQ(ctype.Cost_Of(), 700); CHECK_EQ(cnc_techno_cost_of_type(rtype), 700);
        CHECK_EQ((int)ctype.Level, -1); CHECK_EQ(cnc_techno_get_type_level(rtype), -1);
        CHECK_EQ(ctype.MaxAmmo, -1); CHECK_EQ(cnc_techno_get_type_max_ammo(rtype), -1);
        CHECK_EQ(ctype.Is_Two_Shooter(), false); CHECK_EQ(cnc_techno_is_two_shooter(rtype), false);
        CHECK_EQ(ctype.Repair_Step(), Rule.RepairStep);
        CHECK_EQ(cnc_techno_repair_step(rtype), ctype.Repair_Step());
    }
    // Is_Players_Army dead-object gate.
    {
        TechnoClass c(RTTI_UNIT, 0, HOUSE_NONE);
        c.StoredType = &ctype; c.Strength = 0;
        void *r = cnc_techno_new(RTTI_UNIT, 0, HOUSE_NONE);
        cnc_techno_attach_type(r, rtype);
        cnc_techno_set_strength(r, 0);
        CHECK_EQ(c.Is_Players_Army(), false);
        CHECK_EQ(cnc_techno_is_players_army(r), false);
        cnc_techno_destroy(r);
    }
    cnc_techno_type_destroy(rtype);
    std::printf("techno: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}
