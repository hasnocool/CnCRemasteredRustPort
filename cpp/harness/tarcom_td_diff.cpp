// Differential harness for the Tiberian Dawn `TarComClass`.
//
// The C++ side is the shipped `TIBERIANDAWN/TARCOM.CPP` unit over the closure
// stub in `cpp/extracted/tarcom_td/tarcomstub.h`; the Rust side is
// `rust/cnc_tarcom_td`. The unit is 65 own live lines: an empty destructor and
// `TarComClass::AI`. Both sides are fed the same scenario -- unit descriptor,
// weapon sounds, target legality, firing answer, facing answer, RTTI answer --
// and both record every base/global service the AI calls. The recorders and the
// scenario struct are laid out identically on both sides (`CNC_TarCom_Config`
// and `CNC_TarCom_Record` in the stub; `#[repr(C)]` twins in the crate), so the
// harness compares the complete record bytes and every resulting object field.
//
// `read off the shipped function, not guessed`: the expectations below are the
// shipped `TARCOM.CPP:74-172` branches, not the implementation's output. The
// `Facing_Dir(Dir_Facing(dir))` conversion for `UNIT_FTANK`, the
// `PrimaryFacing.Current()` difference test and the `IsLockTurret` /
// `IsTurretEquipped` / `SPEED_TRACK` gates are all exercised.

#include <cstdint>
#include <cstdio>
#include <cstring>

#include "tarcom.h"

// --- the C++ recorder (defined in tarcomstub.cpp) -------------------------

extern "C" CNC_TarCom_Config *CNC_TarCom_Config_Get(void);
extern "C" CNC_TarCom_Record *CNC_TarCom_Record_Get(void);
extern "C" void CNC_TarCom_Config_Reset(void);
extern "C" void CNC_TarCom_Record_Reset(void);
extern "C" void CNC_TarCom_Apply(void);

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_tarcom_td_create(int8_t classid, int8_t house);
void *cnc_tarcom_td_create_default(void);
void cnc_tarcom_td_destroy(void *value);
void cnc_tarcom_td_ai(void *value);
CNC_TarCom_Config *cnc_tarcom_td_config(void);
const CNC_TarCom_Record *cnc_tarcom_td_record(void);
void cnc_tarcom_td_config_reset(void);
void cnc_tarcom_td_record_reset(void);
void cnc_tarcom_td_apply(void);
uint32_t cnc_tarcom_td_config_size(void);
uint32_t cnc_tarcom_td_record_size(void);

uint32_t cnc_tarcom_td_get_is_firing(const void *value);
uint32_t cnc_tarcom_td_get_is_rotating(const void *value);
uint32_t cnc_tarcom_td_get_is_driving(const void *value);
uint16_t cnc_tarcom_td_get_navcom(const void *value);
uint16_t cnc_tarcom_td_get_tarcom(const void *value);
uint32_t cnc_tarcom_td_get_coord(const void *value);
uint8_t cnc_tarcom_td_get_primary_current(const void *value);
uint8_t cnc_tarcom_td_get_primary_desired(const void *value);
uint8_t cnc_tarcom_td_get_secondary_current(const void *value);
uint8_t cnc_tarcom_td_get_secondary_desired(const void *value);

void cnc_tarcom_td_set_is_firing(void *value, uint32_t v);
void cnc_tarcom_td_set_is_rotating(void *value, uint32_t v);
void cnc_tarcom_td_set_is_driving(void *value, uint32_t v);
void cnc_tarcom_td_set_navcom(void *value, uint16_t v);
void cnc_tarcom_td_set_tarcom(void *value, uint16_t v);
void cnc_tarcom_td_set_coord(void *value, uint32_t v);
void cnc_tarcom_td_set_primary_current(void *value, uint8_t v);
void cnc_tarcom_td_set_primary_desired(void *value, uint8_t v);
void cnc_tarcom_td_set_secondary_current(void *value, uint8_t v);
void cnc_tarcom_td_set_secondary_desired(void *value, uint8_t v);

int8_t cnc_tarcom_td_get_class_type(const void *value);
int8_t cnc_tarcom_td_get_class_primary(const void *value);
int8_t cnc_tarcom_td_get_class_secondary(const void *value);
uint32_t cnc_tarcom_td_get_class_is_fire_anim(const void *value);
uint32_t cnc_tarcom_td_get_class_is_lock_turret(const void *value);
uint32_t cnc_tarcom_td_get_class_is_turret_equipped(const void *value);
int8_t cnc_tarcom_td_get_class_speed(const void *value);
}

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void check_eq(int expected, int actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %d, got %d)\n",
			case_index, what, expected, actual);
	}
}

void check_bytes(const void *expected, const void *actual, size_t size,
	const char *what)
{
	checks++;
	if (std::memcmp(expected, actual, size) != 0) {
		failures++;
		std::printf("FAIL case %d: %s (%zu bytes differ)\n",
			case_index, what, size);
	}
}

struct State {
	unsigned is_firing;
	unsigned is_rotating;
	unsigned is_driving;
	int navcom;
	int tarcom;
	unsigned coord;
	int primary_current;
	int primary_desired;
	int secondary_current;
	int secondary_desired;
};

struct Expect {
	int base_ai;
	int can_fire_calls;
	int can_fire_which0;
	int can_fire_result0;
	int fire_at_calls;
	int fire_at_which;
	int fire_at_target;
	int fire_at_result;
	int sound_calls;
	int sound_voc;
	int sound_coord;
	int direction_calls;
	int direction_target;
	int direction_result;
	int target_legal_calls;
	int what_am_i_calls;
	int what_am_i_result;
	int uncloak_calls;
	int is_firing;
	int is_rotating;
	int primary_current;
	int primary_desired;
	int secondary_current;
	int secondary_desired;
};

struct Snap {
	unsigned is_firing;
	unsigned is_rotating;
	unsigned is_driving;
	int navcom;
	int tarcom;
	unsigned coord;
	int primary_current;
	int primary_desired;
	int secondary_current;
	int secondary_desired;
	int class_type;
	int class_primary;
	int class_secondary;
	int class_fire_anim;
	int class_lock_turret;
	int class_turret_equipped;
	int class_speed;
};

CNC_TarCom_Config base_config(void)
{
	CNC_TarCom_Config c;
	std::memset(&c, 0, sizeof(c));

	c.WhatAmI = RTTI_UNIT;
	c.DirectionTarCom = DIR_E;
	c.DirectionNavCom = DIR_W;
	c.TargetLegalTarCom = 1;
	c.TargetLegalNavCom = 0;
	c.FirePrimary = FIRE_OK;
	c.FireSecondary = FIRE_OK;
	c.FireAtResult = 1;
	c.UnitType = UNIT_MTANK;
	c.Primary = WEAPON_75MM;
	c.Secondary = WEAPON_M60MG;
	c.IsFireAnim = 1;
	c.IsLockTurret = 0;
	c.IsTurretEquipped = 1;
	c.Speed = SPEED_TRACK;
	for (int i = 0; i < WEAPON_COUNT; i++) {
		c.WeaponSound[i] = -1;
	}
	c.WeaponSound[WEAPON_75MM] = 11;
	c.WeaponSound[WEAPON_M60MG] = 22;
	return c;
}

State base_state(void)
{
	State s;
	s.is_firing = 1;
	s.is_rotating = 0;
	s.is_driving = 0;
	s.navcom = 0;
	s.tarcom = CNC_TARCOM_TARGET;
	s.coord = 0x12345678u;
	s.primary_current = DIR_S;
	s.primary_desired = DIR_S;
	s.secondary_current = DIR_W;
	s.secondary_desired = DIR_W;
	return s;
}

Expect base_expect(void)
{
	Expect e;
	std::memset(&e, 0, sizeof(e));
	e.base_ai = 1;
	e.fire_at_target = CNC_TARCOM_TARGET;
	e.sound_coord = (int)0x12345678;
	return e;
}

void apply_cpp(const CNC_TarCom_Config &cfg)
{
	CNC_TarCom_Config_Reset();
	CNC_TarCom_Record_Reset();
	*CNC_TarCom_Config_Get() = cfg;
	CNC_TarCom_Apply();
}

void apply_state_cpp(TarComClass &value, const State &s)
{
	value.IsFiring = s.is_firing;
	value.IsRotating = s.is_rotating;
	value.IsDriving = s.is_driving;
	value.NavCom = (TARGET)s.navcom;
	value.TarCom = (TARGET)s.tarcom;
	value.Coord = s.coord;
	value.PrimaryFacing.Set_Current((DirType)s.primary_current);
	value.PrimaryFacing.Set_Desired((DirType)s.primary_desired);
	value.SecondaryFacing.Set_Current((DirType)s.secondary_current);
	value.SecondaryFacing.Set_Desired((DirType)s.secondary_desired);
}

void apply_rust(const CNC_TarCom_Config &cfg)
{
	cnc_tarcom_td_config_reset();
	cnc_tarcom_td_record_reset();
	*cnc_tarcom_td_config() = cfg;
	cnc_tarcom_td_apply();
}

void apply_state_rust(void *value, const State &s)
{
	cnc_tarcom_td_set_is_firing(value, s.is_firing);
	cnc_tarcom_td_set_is_rotating(value, s.is_rotating);
	cnc_tarcom_td_set_is_driving(value, s.is_driving);
	cnc_tarcom_td_set_navcom(value, (uint16_t)s.navcom);
	cnc_tarcom_td_set_tarcom(value, (uint16_t)s.tarcom);
	cnc_tarcom_td_set_coord(value, s.coord);
	cnc_tarcom_td_set_primary_current(value, (uint8_t)s.primary_current);
	cnc_tarcom_td_set_primary_desired(value, (uint8_t)s.primary_desired);
	cnc_tarcom_td_set_secondary_current(value, (uint8_t)s.secondary_current);
	cnc_tarcom_td_set_secondary_desired(value, (uint8_t)s.secondary_desired);
}

Snap from_cpp(const TarComClass &value)
{
	Snap s;
	std::memset(&s, 0, sizeof(s));
	s.is_firing = value.IsFiring;
	s.is_rotating = value.IsRotating;
	s.is_driving = value.IsDriving;
	s.navcom = value.NavCom;
	s.tarcom = value.TarCom;
	s.coord = value.Coord;
	s.primary_current = value.PrimaryFacing.Current();
	s.primary_desired = value.PrimaryFacing.Desired();
	s.secondary_current = value.SecondaryFacing.Current();
	s.secondary_desired = value.SecondaryFacing.Desired();
	s.class_type = value.Class->Type;
	s.class_primary = value.Class->Primary;
	s.class_secondary = value.Class->Secondary;
	s.class_fire_anim = value.Class->IsFireAnim;
	s.class_lock_turret = value.Class->IsLockTurret;
	s.class_turret_equipped = value.Class->IsTurretEquipped;
	s.class_speed = value.Class->Speed;
	return s;
}

Snap from_rust(const void *value)
{
	Snap s;
	std::memset(&s, 0, sizeof(s));
	s.is_firing = cnc_tarcom_td_get_is_firing(value);
	s.is_rotating = cnc_tarcom_td_get_is_rotating(value);
	s.is_driving = cnc_tarcom_td_get_is_driving(value);
	s.navcom = cnc_tarcom_td_get_navcom(value);
	s.tarcom = cnc_tarcom_td_get_tarcom(value);
	s.coord = cnc_tarcom_td_get_coord(value);
	s.primary_current = cnc_tarcom_td_get_primary_current(value);
	s.primary_desired = cnc_tarcom_td_get_primary_desired(value);
	s.secondary_current = cnc_tarcom_td_get_secondary_current(value);
	s.secondary_desired = cnc_tarcom_td_get_secondary_desired(value);
	s.class_type = cnc_tarcom_td_get_class_type(value);
	s.class_primary = cnc_tarcom_td_get_class_primary(value);
	s.class_secondary = cnc_tarcom_td_get_class_secondary(value);
	s.class_fire_anim = cnc_tarcom_td_get_class_is_fire_anim(value);
	s.class_lock_turret = cnc_tarcom_td_get_class_is_lock_turret(value);
	s.class_turret_equipped = cnc_tarcom_td_get_class_is_turret_equipped(value);
	s.class_speed = cnc_tarcom_td_get_class_speed(value);
	return s;
}

void check_snapshot_same(const Snap &cpp, const Snap &rust)
{
	check_eq((int)cpp.is_firing, (int)rust.is_firing, "IsFiring agrees");
	check_eq((int)cpp.is_rotating, (int)rust.is_rotating, "IsRotating agrees");
	check_eq((int)cpp.is_driving, (int)rust.is_driving, "IsDriving agrees");
	check_eq(cpp.navcom, rust.navcom, "NavCom agrees");
	check_eq(cpp.tarcom, rust.tarcom, "TarCom agrees");
	check_eq((int)cpp.coord, (int)rust.coord, "Coord agrees");
	check_eq(cpp.primary_current, rust.primary_current, "PrimaryFacing.Current agrees");
	check_eq(cpp.primary_desired, rust.primary_desired, "PrimaryFacing.Desired agrees");
	check_eq(cpp.secondary_current, rust.secondary_current,
		"SecondaryFacing.Current agrees");
	check_eq(cpp.secondary_desired, rust.secondary_desired,
		"SecondaryFacing.Desired agrees");
	check_eq(cpp.class_type, rust.class_type, "Class->Type agrees");
	check_eq(cpp.class_primary, rust.class_primary, "Class->Primary agrees");
	check_eq(cpp.class_secondary, rust.class_secondary, "Class->Secondary agrees");
	check_eq(cpp.class_fire_anim, rust.class_fire_anim, "Class->IsFireAnim agrees");
	check_eq(cpp.class_lock_turret, rust.class_lock_turret, "Class->IsLockTurret agrees");
	check_eq(cpp.class_turret_equipped, rust.class_turret_equipped,
		"Class->IsTurretEquipped agrees");
	check_eq(cpp.class_speed, rust.class_speed, "Class->Speed agrees");
}

void check_expect(const Snap &s, const Expect &e, const char *side)
{
	char label[128];
#ifdef __GNUC__
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wformat-truncation"
#endif
#define LABEL(field) (std::snprintf(label, sizeof(label), "%s %s", side, field), label)
	check_eq(e.is_firing, (int)s.is_firing, LABEL("IsFiring"));
	check_eq(e.is_rotating, (int)s.is_rotating, LABEL("IsRotating"));
	check_eq(e.primary_current, s.primary_current, LABEL("PrimaryFacing.Current"));
	check_eq(e.primary_desired, s.primary_desired, LABEL("PrimaryFacing.Desired"));
	check_eq(e.secondary_current, s.secondary_current, LABEL("SecondaryFacing.Current"));
	check_eq(e.secondary_desired, s.secondary_desired, LABEL("SecondaryFacing.Desired"));
#undef LABEL
#ifdef __GNUC__
#pragma GCC diagnostic pop
#endif
}

void check_record(const CNC_TarCom_Record *r, const Expect &e, const char *side)
{
	(void)side;
	check_eq(e.base_ai, r->BaseAICalls, "the base TurretClass::AI call count");
	check_eq(e.can_fire_calls, r->CanFireCalls, "the Can_Fire call count");
	if (r->CanFireCalls > 0) {
		check_eq(e.can_fire_which0, r->CanFireWhich[0],
			"the first Can_Fire weapon index");
		check_eq(e.can_fire_result0, r->CanFireResult[0],
			"the first Can_Fire answer");
	}
	check_eq(e.fire_at_calls, r->FireAtCalls, "the Fire_At call count");
	if (r->FireAtCalls > 0) {
		check_eq(e.fire_at_which, r->FireAtWhich[0], "the fired weapon index");
		check_eq(e.fire_at_target, r->FireAtTarget[0], "the fired target");
		check_eq(e.fire_at_result, r->FireAtResult[0], "the Fire_At answer");
	}
	check_eq(e.sound_calls, r->SoundCalls, "the Sound_Effect call count");
	if (r->SoundCalls > 0) {
		check_eq(e.sound_voc, r->SoundVoc[0], "the weapon sound");
		check_eq(e.sound_coord, r->SoundCoord[0], "the sound coordinate");
	}
	check_eq(e.direction_calls, r->DirectionCalls, "the Direction call count");
	if (r->DirectionCalls > 0) {
		check_eq(e.direction_target, r->DirectionTarget[0], "the Direction target");
		check_eq(e.direction_result, r->DirectionResult[0],
			"the Direction answer");
	}
	check_eq(e.target_legal_calls, r->TargetLegalCalls,
		"the Target_Legal call count");
	check_eq(e.what_am_i_calls, r->WhatAmICalls, "the What_Am_I call count");
	if (r->WhatAmICalls > 0) {
		check_eq(e.what_am_i_result, r->WhatAmIResult, "the RTTI answer");
	}
	check_eq(e.uncloak_calls, r->DoUncloakCalls, "the Do_Uncloak call count");
}

void run_case(const char *name, const CNC_TarCom_Config &cfg,
	const State &st, const Expect &ex)
{
	case_index++;
	std::printf("==> %s\n", name);

	apply_cpp(cfg);
	TarComClass cpp((UnitType)cfg.UnitType, (HousesType)HOUSE_NONE);
	apply_state_cpp(cpp, st);
	CNC_TarCom_Record_Reset();
	cpp.AI();

	apply_rust(cfg);
	void *rust = cnc_tarcom_td_create((int8_t)cfg.UnitType, (int8_t)HOUSE_NONE);
	apply_state_rust(rust, st);
	cnc_tarcom_td_record_reset();
	cnc_tarcom_td_ai(rust);

	const CNC_TarCom_Record *cpp_record = CNC_TarCom_Record_Get();
	const CNC_TarCom_Record *rust_record = cnc_tarcom_td_record();
	check_bytes(cpp_record, rust_record, sizeof(CNC_TarCom_Record),
		"the complete C++ and Rust records agree");

	Snap c = from_cpp(cpp);
	Snap r = from_rust(rust);
	check_snapshot_same(c, r);
	check_expect(c, ex, "C++");
	check_expect(r, ex, "Rust");
	check_record(cpp_record, ex, "C++");
	check_record(rust_record, ex, "Rust");

	cnc_tarcom_td_destroy(rust);
}

} // namespace

int main(void)
{
	std::printf("==> the shared scenario and record layouts\n");
	{
		case_index++;
		check_eq((int)sizeof(CNC_TarCom_Config), (int)cnc_tarcom_td_config_size(),
			"the config layout agrees");
		check_eq((int)sizeof(CNC_TarCom_Record), (int)cnc_tarcom_td_record_size(),
			"the record layout agrees");

		CNC_TarCom_Config cpp_cfg = base_config();
		apply_cpp(cpp_cfg);
		apply_rust(cpp_cfg);
		check_bytes(CNC_TarCom_Config_Get(), cnc_tarcom_td_config(),
			sizeof(CNC_TarCom_Config), "the applied configs agree");
	}

	std::printf("==> the shipped constructors and the flattened descriptor\n");
	{
		case_index++;
		CNC_TarCom_Config cfg = base_config();
		cfg.UnitType = UNIT_MSAM;
		cfg.Primary = WEAPON_DRAGON;
		apply_cpp(cfg);
		TarComClass cpp((UnitType)cfg.UnitType, (HousesType)HOUSE_BAD);
		Snap c = from_cpp(cpp);
		const CNC_TarCom_Record *cr = CNC_TarCom_Record_Get();

		apply_rust(cfg);
		void *rust = cnc_tarcom_td_create((int8_t)cfg.UnitType, (int8_t)HOUSE_BAD);
		Snap r = from_rust(rust);
		const CNC_TarCom_Record *rr = cnc_tarcom_td_record();

		check_bytes(cr, rr, sizeof(CNC_TarCom_Record),
			"the constructor records agree");
		check_eq(1, cr->BaseConstructCalls, "one C++ base construction");
		check_eq(1, rr->BaseConstructCalls, "one Rust base construction");
		check_eq(UNIT_MSAM, cr->BaseConstructClass, "the class id is forwarded");
		check_eq(HOUSE_BAD, cr->BaseConstructHouse, "the house is forwarded");
		check_eq(UNIT_MSAM, rr->BaseConstructClass, "the Rust class id is forwarded");
		check_eq(HOUSE_BAD, rr->BaseConstructHouse, "the Rust house is forwarded");

		check_snapshot_same(c, r);
		check_eq(0, (int)c.is_firing, "the constructor clears IsFiring");
		check_eq(0, (int)c.is_rotating, "the constructor clears IsRotating");
		check_eq(0, (int)c.is_driving, "the constructor clears IsDriving");
		check_eq(0, c.tarcom, "the constructor clears TarCom");
		check_eq(0, c.navcom, "the constructor clears NavCom");
		check_eq(0, c.primary_current, "the primary facing starts North");
		check_eq(0, c.primary_desired, "the primary desired starts North");
		check_eq(0, c.secondary_current, "the secondary facing starts North");
		check_eq(0, c.secondary_desired, "the secondary desired starts North");
		check_eq(UNIT_MSAM, c.class_type, "Class->Type is the applied type");
		check_eq(WEAPON_DRAGON, c.class_primary, "Class->Primary is the applied weapon");
		check_eq(HOUSE_BAD, cr->BaseConstructHouse, "the house observation");
		check_eq(UNIT_MSAM, r.class_type, "the Rust Class->Type agrees");
		cnc_tarcom_td_destroy(rust);
	}

	// 1. The primary weapon gate: WEAPON_NONE skips the fire switch entirely.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.Primary = WEAPON_NONE;
		st.tarcom = 0;
		ex.target_legal_calls = 1;       // the final Target_Legal(TarCom)
		ex.is_firing = 1;
		ex.primary_current = DIR_S;
		ex.primary_desired = DIR_S;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = DIR_W;
		run_case("WEAPON_NONE skips the fire switch", cfg, st, ex);
	}

	// 2. FIRE_OK, shooter is not RTTI_UNIT: the fire animation gate clears
	//    IsFiring even though the shot happens.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.WhatAmI = RTTI_INFANTRY;
		cfg.DirectionTarCom = 83;
		ex.can_fire_calls = 1;
		ex.can_fire_result0 = FIRE_OK;
		ex.fire_at_calls = 1;
		ex.fire_at_which = 0;
		ex.fire_at_result = 1;
		ex.sound_calls = 1;
		ex.sound_voc = 11;
		ex.direction_calls = 1;
		ex.direction_target = CNC_TARCOM_TARGET;
		ex.direction_result = 83;
		ex.target_legal_calls = 1;
		ex.what_am_i_calls = 1;
		ex.what_am_i_result = RTTI_INFANTRY;
		ex.is_firing = 0;
		ex.primary_current = DIR_S;
		ex.primary_desired = DIR_S;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = 83;
		run_case("FIRE_OK on a non-unit clears IsFiring and fires", cfg, st, ex);
	}

	// 3. FIRE_OK, RTTI_UNIT, IsFireAnim false: IsFiring is cleared.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.IsFireAnim = 0;
		ex.can_fire_calls = 1;
		ex.can_fire_result0 = FIRE_OK;
		ex.fire_at_calls = 1;
		ex.fire_at_which = 0;
		ex.fire_at_result = 1;
		ex.sound_calls = 1;
		ex.sound_voc = 11;
		ex.direction_calls = 1;
		ex.direction_target = CNC_TARCOM_TARGET;
		ex.direction_result = DIR_E;
		ex.target_legal_calls = 1;
		ex.what_am_i_calls = 1;
		ex.what_am_i_result = RTTI_UNIT;
		ex.is_firing = 0;
		ex.primary_current = DIR_S;
		ex.primary_desired = DIR_S;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = DIR_E;
		run_case("FIRE_OK with IsFireAnim false clears IsFiring", cfg, st, ex);
	}

	// 4. FIRE_OK, RTTI_UNIT, IsFireAnim true: IsFiring stays set.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		ex.can_fire_calls = 1;
		ex.can_fire_result0 = FIRE_OK;
		ex.fire_at_calls = 1;
		ex.fire_at_which = 0;
		ex.fire_at_result = 1;
		ex.sound_calls = 1;
		ex.sound_voc = 11;
		ex.direction_calls = 1;
		ex.direction_target = CNC_TARCOM_TARGET;
		ex.direction_result = DIR_E;
		ex.target_legal_calls = 1;
		ex.what_am_i_calls = 1;
		ex.what_am_i_result = RTTI_UNIT;
		ex.is_firing = 1;
		ex.primary_current = DIR_S;
		ex.primary_desired = DIR_S;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = DIR_E;
		run_case("FIRE_OK on a unit keeps the fire animation flag", cfg, st, ex);
	}

	// 5. Primary fails, secondary is FIRE_OK: the secondary weapon fires and
	//    its sound is played.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.FirePrimary = FIRE_RANGE;
		cfg.FireSecondary = FIRE_OK;
		ex.can_fire_calls = 2;
		ex.can_fire_which0 = 0;
		ex.can_fire_result0 = FIRE_RANGE;
		ex.fire_at_calls = 1;
		ex.fire_at_which = 1;
		ex.fire_at_result = 1;
		ex.sound_calls = 1;
		ex.sound_voc = 22;
		ex.direction_calls = 1;
		ex.direction_target = CNC_TARCOM_TARGET;
		ex.direction_result = DIR_E;
		ex.target_legal_calls = 1;
		ex.what_am_i_calls = 1;
		ex.what_am_i_result = RTTI_UNIT;
		ex.is_firing = 1;
		ex.primary_current = DIR_S;
		ex.primary_desired = DIR_S;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = DIR_E;
		run_case("a FIRE_OK secondary fires and plays its sound", cfg, st, ex);
	}

	// 6. A null Fire_At bullet plays no sound.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.FireAtResult = 0;
		ex.can_fire_calls = 1;
		ex.fire_at_calls = 1;
		ex.fire_at_which = 0;
		ex.fire_at_result = 0;
		ex.direction_calls = 1;
		ex.direction_target = CNC_TARCOM_TARGET;
		ex.direction_result = DIR_E;
		ex.target_legal_calls = 1;
		ex.what_am_i_calls = 1;
		ex.what_am_i_result = RTTI_UNIT;
		ex.is_firing = 1;
		ex.primary_current = DIR_S;
		ex.primary_desired = DIR_S;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = DIR_E;
		run_case("a null Fire_At bullet plays no sound", cfg, st, ex);
	}

	// 7. FIRE_FACING with IsLockTurret: the body and turret take the target
	//    direction when not driving and NavCom is not legal.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.FirePrimary = FIRE_FACING;
		cfg.FireSecondary = FIRE_RANGE;
		cfg.IsLockTurret = 1;
		cfg.DirectionTarCom = 83;
		st.tarcom = 0;
		st.navcom = 0;
		ex.can_fire_calls = 2;
		ex.can_fire_which0 = 0;
		ex.can_fire_result0 = FIRE_FACING;
		ex.direction_calls = 1;
		ex.direction_target = 0;
		ex.direction_result = 83;
		ex.target_legal_calls = 2;      // NavCom, then final TarCom
		ex.is_firing = 1;
		ex.primary_current = DIR_S;
		ex.primary_desired = 83;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = 83;
		run_case("FIRE_FACING lock turns body and turret", cfg, st, ex);
	}

	// 8. FIRE_FACING lock with a legal NavCom: no facing change.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.FirePrimary = FIRE_FACING;
		cfg.FireSecondary = FIRE_RANGE;
		cfg.IsLockTurret = 1;
		cfg.DirectionTarCom = 83;
		cfg.TargetLegalNavCom = 1;
		st.tarcom = 0;
		st.navcom = CNC_NAVCOM_TARGET;
		ex.can_fire_calls = 2;
		ex.can_fire_which0 = 0;
		ex.can_fire_result0 = FIRE_FACING;
		ex.target_legal_calls = 2;
		ex.is_firing = 1;
		ex.primary_current = DIR_S;
		ex.primary_desired = DIR_S;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = DIR_W;
		run_case("FIRE_FACING lock with NavCom does not turn", cfg, st, ex);
	}

	// 9. FIRE_FACING lock while driving: no facing change.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.FirePrimary = FIRE_FACING;
		cfg.FireSecondary = FIRE_RANGE;
		cfg.IsLockTurret = 1;
		cfg.DirectionTarCom = 83;
		st.tarcom = 0;
		st.is_driving = 1;
		ex.can_fire_calls = 2;
		ex.can_fire_which0 = 0;
		ex.can_fire_result0 = FIRE_FACING;
		ex.target_legal_calls = 2;
		ex.is_firing = 1;
		ex.primary_current = DIR_S;
		ex.primary_desired = DIR_S;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = DIR_W;
		run_case("FIRE_FACING lock while driving does not turn", cfg, st, ex);
	}

	// 10. FIRE_FACING unlocked, UNIT_FTANK: the turret takes the shipped
	//     Facing_Dir(Dir_Facing(dir)) conversion (83 -> 96).
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.FirePrimary = FIRE_FACING;
		cfg.FireSecondary = FIRE_RANGE;
		cfg.IsLockTurret = 0;
		cfg.UnitType = UNIT_FTANK;
		cfg.DirectionTarCom = 83;
		st.tarcom = 0;
		ex.can_fire_calls = 2;
		ex.can_fire_which0 = 0;
		ex.can_fire_result0 = FIRE_FACING;
		ex.direction_calls = 1;
		ex.direction_target = 0;
		ex.direction_result = 83;
		ex.target_legal_calls = 1;
		ex.is_firing = 1;
		ex.primary_current = DIR_S;
		ex.primary_desired = DIR_S;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = 96;
		run_case("FIRE_FACING on UNIT_FTANK quantises the turret", cfg, st, ex);
	}

	// 11. FIRE_FACING unlocked, any other unit: the exact direction.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.FirePrimary = FIRE_FACING;
		cfg.FireSecondary = FIRE_RANGE;
		cfg.IsLockTurret = 0;
		cfg.DirectionTarCom = 83;
		st.tarcom = 0;
		ex.can_fire_calls = 2;
		ex.can_fire_which0 = 0;
		ex.can_fire_result0 = FIRE_FACING;
		ex.direction_calls = 1;
		ex.direction_target = 0;
		ex.direction_result = 83;
		ex.target_legal_calls = 1;
		ex.is_firing = 1;
		ex.primary_current = DIR_S;
		ex.primary_desired = DIR_S;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = 83;
		run_case("FIRE_FACING on another unit turns to the exact direction",
			cfg, st, ex);
	}

	// 12. FIRE_CLOAKED: IsFiring is cleared and the unit uncloaks.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.FirePrimary = FIRE_CLOAKED;
		cfg.FireSecondary = FIRE_RANGE;
		st.tarcom = 0;
		ex.can_fire_calls = 2;
		ex.can_fire_which0 = 0;
		ex.can_fire_result0 = FIRE_CLOAKED;
		ex.target_legal_calls = 1;
		ex.uncloak_calls = 1;
		ex.is_firing = 0;
		ex.primary_current = DIR_S;
		ex.primary_desired = DIR_S;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = DIR_W;
		run_case("FIRE_CLOAKED clears IsFiring and uncloaks", cfg, st, ex);
	}

	// 13. Any other fire error: no shot, no facing, no uncloak.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.FirePrimary = FIRE_RANGE;
		cfg.FireSecondary = FIRE_AMMO;
		st.tarcom = 0;
		ex.can_fire_calls = 2;
		ex.can_fire_which0 = 0;
		ex.can_fire_result0 = FIRE_RANGE;
		ex.target_legal_calls = 1;
		ex.is_firing = 1;
		ex.primary_current = DIR_S;
		ex.primary_desired = DIR_S;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = DIR_W;
		run_case("another fire error does nothing", cfg, st, ex);
	}

	// 14. The final block with a legal TarCom and an equipped turret.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.Primary = WEAPON_NONE;
		cfg.DirectionTarCom = 83;
		ex.direction_calls = 1;
		ex.direction_target = CNC_TARCOM_TARGET;
		ex.direction_result = 83;
		ex.target_legal_calls = 1;
		ex.is_firing = 1;
		ex.primary_current = DIR_S;
		ex.primary_desired = DIR_S;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = 83;
		run_case("a legal TarCom turns an equipped turret", cfg, st, ex);
	}

	// 15. Final block, no turret, tracked UNIT_FTANK: the body quantises.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.Primary = WEAPON_NONE;
		cfg.IsTurretEquipped = 0;
		cfg.UnitType = UNIT_FTANK;
		cfg.Speed = SPEED_TRACK;
		cfg.DirectionTarCom = 83;
		st.navcom = 0;
		ex.direction_calls = 1;
		ex.direction_target = CNC_TARCOM_TARGET;
		ex.direction_result = 83;
		ex.target_legal_calls = 2;      // TarCom, then NavCom
		ex.is_firing = 1;
		ex.primary_current = DIR_S;
		ex.primary_desired = 96;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = DIR_W;
		run_case("a tracked UNIT_FTANK body quantises to the target",
			cfg, st, ex);
	}

	// 16. Final block, no turret, tracked other unit: the exact direction.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.Primary = WEAPON_NONE;
		cfg.IsTurretEquipped = 0;
		cfg.UnitType = UNIT_MTANK;
		cfg.Speed = SPEED_TRACK;
		cfg.DirectionTarCom = 83;
		st.navcom = 0;
		ex.direction_calls = 1;
		ex.direction_target = CNC_TARCOM_TARGET;
		ex.direction_result = 83;
		ex.target_legal_calls = 2;
		ex.is_firing = 1;
		ex.primary_current = DIR_S;
		ex.primary_desired = 83;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = DIR_W;
		run_case("a tracked non-FTANK body turns to the target", cfg, st, ex);
	}

	// 17. The bike branch, regardless of Speed.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.Primary = WEAPON_NONE;
		cfg.IsTurretEquipped = 0;
		cfg.UnitType = UNIT_BIKE;
		cfg.Speed = SPEED_WHEEL;
		cfg.DirectionTarCom = 83;
		st.navcom = 0;
		ex.direction_calls = 1;
		ex.direction_target = CNC_TARCOM_TARGET;
		ex.direction_result = 83;
		ex.target_legal_calls = 2;
		ex.is_firing = 1;
		ex.primary_current = DIR_S;
		ex.primary_desired = 83;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = DIR_W;
		run_case("UNIT_BIKE turns even on wheels", cfg, st, ex);
	}

	// 18. Wheeled, not a bike: no body turn, and NavCom is not consulted.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.Primary = WEAPON_NONE;
		cfg.IsTurretEquipped = 0;
		cfg.UnitType = UNIT_JEEP;
		cfg.Speed = SPEED_WHEEL;
		cfg.DirectionTarCom = 83;
		st.navcom = 0;
		ex.direction_calls = 1;
		ex.direction_target = CNC_TARCOM_TARGET;
		ex.direction_result = 83;
		ex.target_legal_calls = 1;      // only the final TarCom
		ex.is_firing = 1;
		ex.primary_current = DIR_S;
		ex.primary_desired = DIR_S;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = DIR_W;
		run_case("a wheeled non-bike does not turn", cfg, st, ex);
	}

	// 19. A legal NavCom blocks the tracked body turn.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.Primary = WEAPON_NONE;
		cfg.IsTurretEquipped = 0;
		cfg.UnitType = UNIT_MTANK;
		cfg.Speed = SPEED_TRACK;
		cfg.DirectionTarCom = 83;
		cfg.TargetLegalNavCom = 1;
		st.navcom = CNC_NAVCOM_TARGET;
		ex.direction_calls = 1;
		ex.direction_target = CNC_TARCOM_TARGET;
		ex.direction_result = 83;
		ex.target_legal_calls = 2;
		ex.is_firing = 1;
		ex.primary_current = DIR_S;
		ex.primary_desired = DIR_S;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = DIR_W;
		run_case("a legal NavCom blocks the body turn", cfg, st, ex);
	}

	// 20. IsDriving blocks the tracked body turn.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.Primary = WEAPON_NONE;
		cfg.IsTurretEquipped = 0;
		cfg.UnitType = UNIT_MTANK;
		cfg.Speed = SPEED_TRACK;
		cfg.DirectionTarCom = 83;
		st.navcom = 0;
		st.is_driving = 1;
		ex.direction_calls = 1;
		ex.direction_target = CNC_TARCOM_TARGET;
		ex.direction_result = 83;
		ex.target_legal_calls = 2;
		ex.is_firing = 1;
		ex.primary_current = DIR_S;
		ex.primary_desired = DIR_S;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = DIR_W;
		run_case("IsDriving blocks the body turn", cfg, st, ex);
	}

	// 21. Difference() zero: the body already faces the target.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.Primary = WEAPON_NONE;
		cfg.IsTurretEquipped = 0;
		cfg.UnitType = UNIT_MTANK;
		cfg.Speed = SPEED_TRACK;
		cfg.DirectionTarCom = 83;
		st.navcom = 0;
		st.primary_current = 83;
		st.primary_desired = 83;
		ex.direction_calls = 1;
		ex.direction_target = CNC_TARCOM_TARGET;
		ex.direction_result = 83;
		ex.target_legal_calls = 2;
		ex.is_firing = 1;
		ex.primary_current = 83;
		ex.primary_desired = 83;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = DIR_W;
		run_case("a zero facing difference does not turn", cfg, st, ex);
	}

	// 22. IsRotating blocks the whole final block.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.Primary = WEAPON_NONE;
		cfg.DirectionTarCom = 83;
		st.is_rotating = 1;
		ex.target_legal_calls = 1;
		ex.is_firing = 1;
		ex.is_rotating = 1;
		ex.primary_current = DIR_S;
		ex.primary_desired = DIR_S;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = DIR_W;
		run_case("IsRotating blocks the target facing", cfg, st, ex);
	}

	// 23. An illegal TarCom blocks the final block.
	{
		CNC_TarCom_Config cfg = base_config();
		State st = base_state();
		Expect ex = base_expect();
		cfg.Primary = WEAPON_NONE;
		cfg.TargetLegalTarCom = 0;
		cfg.DirectionTarCom = 83;
		ex.target_legal_calls = 1;
		ex.is_firing = 1;
		ex.primary_current = DIR_S;
		ex.primary_desired = DIR_S;
		ex.secondary_current = DIR_W;
		ex.secondary_desired = DIR_W;
		run_case("an illegal TarCom blocks the target facing", cfg, st, ex);
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
