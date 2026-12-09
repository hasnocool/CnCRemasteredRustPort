extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut PRECISION_0: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (16)) as u32) });
pub unsafe fn operator_mul_1(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_1: fixed = <fixed>::zero_init();
        let mut __tmp_0: fixed = <fixed>::zero_init();
        ((unsafe {
            fixed::to_u32(
                &(*{
                    (unsafe {
                        fixed::operator_mul_8(
                            &(*{
                                fixed::construct_1(&raw mut __tmp_1, lvalue);
                                &mut __tmp_1
                            }),
                            &raw mut __tmp_0,
                            rvalue,
                        )
                    });
                    &mut __tmp_0
                }),
            )
        }) as i32)
    };
}
pub unsafe fn Inverse_2(__return: *mut fixed, value: *const fixed) {
    object_unsafe!(temp, fixed, value);
    (unsafe { fixed::Inverse(&raw mut temp) });
    ConstructFromUnsafe::construct_from(__return, &(temp));
    return;
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(i32, construct_1, value)]
#[cpp_into(u32, to_u32)]
pub struct fixed {
    pub Raw: u32,
}
impl fixed {
    pub unsafe fn construct_2(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Raw).write(0_u32);
        if ((denominator) == (0)) {
            (*this).Raw = 0_u32;
        } else {
            (*this).Raw = ((((numerator as u64).wrapping_mul(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64),
            ))
            .wrapping_div((denominator as u64))) as u32);
        }
    }
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Raw).write(0_u32);
        (*this).Raw = (((value as u16) as u32) << (16));
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Raw as u64).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) >> (1)) as u64),
        ))
        .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Raw = (((((*this).Raw as u64).wrapping_mul(((*rvalue).Raw as u64)))
            .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64)))
            as u32);
        return &mut (*this);
    }
    pub unsafe fn operator_div_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        if (((*rvalue).Raw) != (0_u32))
            && (((*rvalue).Raw) != (*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)))
        {
            (*this).Raw = ((((((*this).Raw as u64).wrapping_mul(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64),
            ))
            .wrapping_add(
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) >> (1)) as u64),
            ))
            .wrapping_div(((*rvalue).Raw as u64))) as u32);
        }
        return &mut (*this);
    }
    pub unsafe fn operator_mul_8(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_2: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_mul_assign(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_2, &(*this));
                            &mut __tmp_2
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_mul_9(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_3: fixed = <fixed>::zero_init();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        let mut _rvalue: fixed = <fixed>::zero_init();
                        fixed::construct_1(&raw mut _rvalue, rvalue);
                        fixed::operator_mul_assign(
                            &mut (*{
                                ConstructFromUnsafe::construct_from(&raw mut __tmp_3, &(*this));
                                &mut __tmp_3
                            }),
                            &mut _rvalue,
                        )
                    })),
                )
            }) as i32)
        };
    }
    pub unsafe fn operator_div(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_4: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_div_assign(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_4, &(*this));
                            &mut __tmp_4
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn Inverse(this: *mut Self) {
        {
            let mut __tmp_5: fixed = <fixed>::zero_init();
            (unsafe {
                let mut _arg0: fixed = <fixed>::zero_init();
                (unsafe {
                    fixed::operator_div(
                        &(*{
                            fixed::construct_1(&raw mut __tmp_5, 1);
                            &mut __tmp_5
                        }),
                        &raw mut _arg0,
                        &(*this),
                    )
                });
                assign_unsafe!((*this) = _arg0)
            })
        };
    }
}
impl DefaultConstructibleUnsafe for fixed {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Raw).write(0_u32);
    }
}
impl CopyConstructibleUnsafe for fixed {
    unsafe fn copy_constructor(this: *mut Self, rvalue: *const fixed) {
        (&raw mut (*this).Raw).write(0_u32);
        (*this).Raw = (*rvalue).Raw;
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = <fixed>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 1;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 2;
pub const RTTIType_RTTI_ANIM: RTTIType = 3;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 4;
pub const RTTIType_RTTI_BUILDING: RTTIType = 5;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BULLET: RTTIType = 7;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 8;
pub const RTTIType_RTTI_CELL: RTTIType = 9;
pub const RTTIType_RTTI_FACTORY: RTTIType = 10;
pub const RTTIType_RTTI_HOUSE: RTTIType = 11;
pub const RTTIType_RTTI_HOUSETYPE: RTTIType = 12;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 13;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 19;
pub const RTTIType_RTTI_TEAM: RTTIType = 20;
pub const RTTIType_RTTI_TEAMTYPE: RTTIType = 21;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 22;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 23;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 24;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 25;
pub const RTTIType_RTTI_TRIGGER: RTTIType = 26;
pub const RTTIType_RTTI_TRIGGERTYPE: RTTIType = 27;
pub const RTTIType_RTTI_UNIT: RTTIType = 28;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 29;
pub const RTTIType_RTTI_VESSEL: RTTIType = 30;
pub const RTTIType_RTTI_VESSELTYPE: RTTIType = 31;
pub const RTTIType_RTTI_COUNT: RTTIType = 32;
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub const ArmorType_ARMOR_FIRST: ArmorType = 0;
pub type WarheadType = libc::c_char;
pub const WarheadType_WARHEAD_NONE: WarheadType = -1;
pub const WarheadType_WARHEAD_SA: WarheadType = 0;
pub const WarheadType_WARHEAD_HE: WarheadType = 1;
pub const WarheadType_WARHEAD_AP: WarheadType = 2;
pub const WarheadType_WARHEAD_FIRE: WarheadType = 3;
pub const WarheadType_WARHEAD_HOLLOW_POINT: WarheadType = 4;
pub const WarheadType_WARHEAD_TESLA: WarheadType = 5;
pub const WarheadType_WARHEAD_DOG: WarheadType = 6;
pub const WarheadType_WARHEAD_NUKE: WarheadType = 7;
pub const WarheadType_WARHEAD_MECHANICAL: WarheadType = 8;
pub const WarheadType_WARHEAD_COUNT: WarheadType = 9;
pub const WarheadType_WARHEAD_FIRST: WarheadType = 0;
pub type FacingType = libc::c_char;
pub const FacingType_FACING_NONE: FacingType = -1;
pub const FacingType_FACING_N: FacingType = 0;
pub const FacingType_FACING_NE: FacingType = 1;
pub const FacingType_FACING_E: FacingType = 2;
pub const FacingType_FACING_SE: FacingType = 3;
pub const FacingType_FACING_S: FacingType = 4;
pub const FacingType_FACING_SW: FacingType = 5;
pub const FacingType_FACING_W: FacingType = 6;
pub const FacingType_FACING_NW: FacingType = 7;
pub const FacingType_FACING_COUNT: FacingType = 8;
pub const FacingType_FACING_FIRST: FacingType = 0;
pub unsafe fn operator_post_inc_3(f: *mut FacingType, mut _a1: i32) -> FacingType {
    let mut old: FacingType = (*f);
    (*f) = ((((*f) as i32) + (1)) as FacingType);
    return (old);
}
pub type LandType = libc::c_char;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_ROUGH: LandType = 7;
pub const LandType_LAND_RIVER: LandType = 8;
pub const LandType_LAND_COUNT: LandType = 9;
pub const LandType_LAND_NONE: LandType = -1;
pub const LandType_LAND_FIRST: LandType = 0;
pub type OverlayType = libc::c_char;
pub const OverlayType_OVERLAY_NONE: OverlayType = -1;
pub const OverlayType_OVERLAY_SANDBAG_WALL: OverlayType = 0;
pub const OverlayType_OVERLAY_CYCLONE_WALL: OverlayType = 1;
pub const OverlayType_OVERLAY_BRICK_WALL: OverlayType = 2;
pub const OverlayType_OVERLAY_BARBWIRE_WALL: OverlayType = 3;
pub const OverlayType_OVERLAY_WOOD_WALL: OverlayType = 4;
pub const OverlayType_OVERLAY_GOLD1: OverlayType = 5;
pub const OverlayType_OVERLAY_GOLD2: OverlayType = 6;
pub const OverlayType_OVERLAY_GOLD3: OverlayType = 7;
pub const OverlayType_OVERLAY_GOLD4: OverlayType = 8;
pub const OverlayType_OVERLAY_GEMS1: OverlayType = 9;
pub const OverlayType_OVERLAY_GEMS2: OverlayType = 10;
pub const OverlayType_OVERLAY_GEMS3: OverlayType = 11;
pub const OverlayType_OVERLAY_GEMS4: OverlayType = 12;
pub const OverlayType_OVERLAY_V12: OverlayType = 13;
pub const OverlayType_OVERLAY_V13: OverlayType = 14;
pub const OverlayType_OVERLAY_V14: OverlayType = 15;
pub const OverlayType_OVERLAY_V15: OverlayType = 16;
pub const OverlayType_OVERLAY_V16: OverlayType = 17;
pub const OverlayType_OVERLAY_V17: OverlayType = 18;
pub const OverlayType_OVERLAY_V18: OverlayType = 19;
pub const OverlayType_OVERLAY_FLAG_SPOT: OverlayType = 20;
pub const OverlayType_OVERLAY_WOOD_CRATE: OverlayType = 21;
pub const OverlayType_OVERLAY_STEEL_CRATE: OverlayType = 22;
pub const OverlayType_OVERLAY_FENCE: OverlayType = 23;
pub const OverlayType_OVERLAY_WATER_CRATE: OverlayType = 24;
pub const OverlayType_OVERLAY_COUNT: OverlayType = 25;
pub const OverlayType_OVERLAY_FIRST: OverlayType = 0;
pub type HousesType = libc::c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_SPAIN: HousesType = 0;
pub const HousesType_HOUSE_GREECE: HousesType = 1;
pub const HousesType_HOUSE_USSR: HousesType = 2;
pub const HousesType_HOUSE_ENGLAND: HousesType = 3;
pub const HousesType_HOUSE_UKRAINE: HousesType = 4;
pub const HousesType_HOUSE_GERMANY: HousesType = 5;
pub const HousesType_HOUSE_FRANCE: HousesType = 6;
pub const HousesType_HOUSE_TURKEY: HousesType = 7;
pub const HousesType_HOUSE_GOOD: HousesType = 8;
pub const HousesType_HOUSE_BAD: HousesType = 9;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 10;
pub const HousesType_HOUSE_JP: HousesType = 11;
pub const HousesType_HOUSE_MULTI1: HousesType = 12;
pub const HousesType_HOUSE_MULTI2: HousesType = 13;
pub const HousesType_HOUSE_MULTI3: HousesType = 14;
pub const HousesType_HOUSE_MULTI4: HousesType = 15;
pub const HousesType_HOUSE_MULTI5: HousesType = 16;
pub const HousesType_HOUSE_MULTI6: HousesType = 17;
pub const HousesType_HOUSE_MULTI7: HousesType = 18;
pub const HousesType_HOUSE_MULTI8: HousesType = 19;
pub const HousesType_HOUSE_COUNT: HousesType = 20;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type SmudgeType = libc::c_char;
pub const SmudgeType_SMUDGE_NONE: SmudgeType = -1;
pub const SmudgeType_SMUDGE_CRATER1: SmudgeType = 0;
pub const SmudgeType_SMUDGE_CRATER2: SmudgeType = 1;
pub const SmudgeType_SMUDGE_CRATER3: SmudgeType = 2;
pub const SmudgeType_SMUDGE_CRATER4: SmudgeType = 3;
pub const SmudgeType_SMUDGE_CRATER5: SmudgeType = 4;
pub const SmudgeType_SMUDGE_CRATER6: SmudgeType = 5;
pub const SmudgeType_SMUDGE_SCORCH1: SmudgeType = 6;
pub const SmudgeType_SMUDGE_SCORCH2: SmudgeType = 7;
pub const SmudgeType_SMUDGE_SCORCH3: SmudgeType = 8;
pub const SmudgeType_SMUDGE_SCORCH4: SmudgeType = 9;
pub const SmudgeType_SMUDGE_SCORCH5: SmudgeType = 10;
pub const SmudgeType_SMUDGE_SCORCH6: SmudgeType = 11;
pub const SmudgeType_SMUDGE_BIB1: SmudgeType = 12;
pub const SmudgeType_SMUDGE_BIB2: SmudgeType = 13;
pub const SmudgeType_SMUDGE_BIB3: SmudgeType = 14;
pub const SmudgeType_SMUDGE_COUNT: SmudgeType = 15;
pub const SmudgeType_SMUDGE_FIRST: SmudgeType = 0;
pub type AnimType = libc::c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_FBALL1: AnimType = 0;
pub const AnimType_ANIM_FBALL_FADE: AnimType = 1;
pub const AnimType_ANIM_FRAG1: AnimType = 2;
pub const AnimType_ANIM_VEH_HIT1: AnimType = 3;
pub const AnimType_ANIM_VEH_HIT2: AnimType = 4;
pub const AnimType_ANIM_VEH_HIT3: AnimType = 5;
pub const AnimType_ANIM_ART_EXP1: AnimType = 6;
pub const AnimType_ANIM_NAPALM1: AnimType = 7;
pub const AnimType_ANIM_NAPALM2: AnimType = 8;
pub const AnimType_ANIM_NAPALM3: AnimType = 9;
pub const AnimType_ANIM_SMOKE_PUFF: AnimType = 10;
pub const AnimType_ANIM_PIFF: AnimType = 11;
pub const AnimType_ANIM_PIFFPIFF: AnimType = 12;
pub const AnimType_ANIM_FIRE_SMALL: AnimType = 13;
pub const AnimType_ANIM_FIRE_MED: AnimType = 14;
pub const AnimType_ANIM_FIRE_MED2: AnimType = 15;
pub const AnimType_ANIM_FIRE_TINY: AnimType = 16;
pub const AnimType_ANIM_MUZZLE_FLASH: AnimType = 17;
pub const AnimType_ANIM_SMOKE_M: AnimType = 18;
pub const AnimType_ANIM_BURN_SMALL: AnimType = 19;
pub const AnimType_ANIM_BURN_MED: AnimType = 20;
pub const AnimType_ANIM_BURN_BIG: AnimType = 21;
pub const AnimType_ANIM_ON_FIRE_SMALL: AnimType = 22;
pub const AnimType_ANIM_ON_FIRE_MED: AnimType = 23;
pub const AnimType_ANIM_ON_FIRE_BIG: AnimType = 24;
pub const AnimType_ANIM_SAM_N: AnimType = 25;
pub const AnimType_ANIM_SAM_NE: AnimType = 26;
pub const AnimType_ANIM_SAM_E: AnimType = 27;
pub const AnimType_ANIM_SAM_SE: AnimType = 28;
pub const AnimType_ANIM_SAM_S: AnimType = 29;
pub const AnimType_ANIM_SAM_SW: AnimType = 30;
pub const AnimType_ANIM_SAM_W: AnimType = 31;
pub const AnimType_ANIM_SAM_NW: AnimType = 32;
pub const AnimType_ANIM_GUN_N: AnimType = 33;
pub const AnimType_ANIM_GUN_NE: AnimType = 34;
pub const AnimType_ANIM_GUN_E: AnimType = 35;
pub const AnimType_ANIM_GUN_SE: AnimType = 36;
pub const AnimType_ANIM_GUN_S: AnimType = 37;
pub const AnimType_ANIM_GUN_SW: AnimType = 38;
pub const AnimType_ANIM_GUN_W: AnimType = 39;
pub const AnimType_ANIM_GUN_NW: AnimType = 40;
pub const AnimType_ANIM_LZ_SMOKE: AnimType = 41;
pub const AnimType_ANIM_CRATE_DEVIATOR: AnimType = 42;
pub const AnimType_ANIM_CRATE_DOLLAR: AnimType = 43;
pub const AnimType_ANIM_CRATE_EARTH: AnimType = 44;
pub const AnimType_ANIM_CRATE_EMPULSE: AnimType = 45;
pub const AnimType_ANIM_CRATE_INVUN: AnimType = 46;
pub const AnimType_ANIM_CRATE_MINE: AnimType = 47;
pub const AnimType_ANIM_CRATE_RAPID: AnimType = 48;
pub const AnimType_ANIM_CRATE_STEALTH: AnimType = 49;
pub const AnimType_ANIM_CRATE_MISSILE: AnimType = 50;
pub const AnimType_ANIM_MOVE_FLASH: AnimType = 51;
pub const AnimType_ANIM_OILFIELD_BURN: AnimType = 52;
pub const AnimType_ANIM_ELECT_DIE: AnimType = 53;
pub const AnimType_ANIM_PARACHUTE: AnimType = 54;
pub const AnimType_ANIM_DOG_ELECT_DIE: AnimType = 55;
pub const AnimType_ANIM_CORPSE1: AnimType = 56;
pub const AnimType_ANIM_CORPSE2: AnimType = 57;
pub const AnimType_ANIM_CORPSE3: AnimType = 58;
pub const AnimType_ANIM_SPUTDOOR: AnimType = 59;
pub const AnimType_ANIM_ATOM_BLAST: AnimType = 60;
pub const AnimType_ANIM_CHRONO_BOX: AnimType = 61;
pub const AnimType_ANIM_GPS_BOX: AnimType = 62;
pub const AnimType_ANIM_INVUL_BOX: AnimType = 63;
pub const AnimType_ANIM_PARA_BOX: AnimType = 64;
pub const AnimType_ANIM_SONAR_BOX: AnimType = 65;
pub const AnimType_ANIM_TWINKLE1: AnimType = 66;
pub const AnimType_ANIM_TWINKLE2: AnimType = 67;
pub const AnimType_ANIM_TWINKLE3: AnimType = 68;
pub const AnimType_ANIM_FLAK: AnimType = 69;
pub const AnimType_ANIM_WATER_EXP1: AnimType = 70;
pub const AnimType_ANIM_WATER_EXP2: AnimType = 71;
pub const AnimType_ANIM_WATER_EXP3: AnimType = 72;
pub const AnimType_ANIM_CRATE_ARMOR: AnimType = 73;
pub const AnimType_ANIM_CRATE_SPEED: AnimType = 74;
pub const AnimType_ANIM_CRATE_FPOWER: AnimType = 75;
pub const AnimType_ANIM_CRATE_TQUAKE: AnimType = 76;
pub const AnimType_ANIM_PARA_BOMB: AnimType = 77;
pub const AnimType_ANIM_MINE_EXP1: AnimType = 78;
pub const AnimType_ANIM_FLAG: AnimType = 79;
pub const AnimType_ANIM_BEACON: AnimType = 80;
pub const AnimType_ANIM_ANT1_DEATH: AnimType = 81;
pub const AnimType_ANIM_ANT2_DEATH: AnimType = 82;
pub const AnimType_ANIM_ANT3_DEATH: AnimType = 83;
pub const AnimType_ANIM_FIRE_SMALL_VIRTUAL: AnimType = 84;
pub const AnimType_ANIM_FIRE_MED_VIRTUAL: AnimType = 85;
pub const AnimType_ANIM_FIRE_MED2_VIRTUAL: AnimType = 86;
pub const AnimType_ANIM_FIRE_TINY_VIRTUAL: AnimType = 87;
pub const AnimType_ANIM_BEACON_VIRTUAL: AnimType = 88;
pub const AnimType_ANIM_COUNT: AnimType = 89;
pub const AnimType_ANIM_FIRST: AnimType = 0;
pub type TemplateType = u16;
pub const TemplateType_TEMPLATE_BRIDGE1: TemplateType = 131;
pub const TemplateType_TEMPLATE_BRIDGE2: TemplateType = 133;
pub const TemplateType_TEMPLATE_BRIDGE1H: TemplateType = 378;
pub const TemplateType_TEMPLATE_BRIDGE2H: TemplateType = 379;
pub const TemplateType_TEMPLATE_BRIDGE_1A: TemplateType = 235;
pub const TemplateType_TEMPLATE_BRIDGE_1B: TemplateType = 236;
pub const TemplateType_TEMPLATE_BRIDGE_2A: TemplateType = 238;
pub const TemplateType_TEMPLATE_BRIDGE_2B: TemplateType = 239;
pub const TemplateType_TEMPLATE_BRIDGE_3A: TemplateType = 241;
pub const TemplateType_TEMPLATE_BRIDGE_3B: TemplateType = 242;
pub unsafe fn min_4(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) < (value2)) {
        return (value1);
    }
    return (value2);
}
pub unsafe fn max_5(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) > (value2)) {
        return (value1);
    }
    return (value2);
}
pub unsafe fn Bound_6(mut original: i32, mut minval: i32, mut maxval: i32) -> i32 {
    if ((original) < (minval)) {
        return (minval);
    }
    if ((original) > (maxval)) {
        return (maxval);
    }
    return (original);
}
pub unsafe fn Coord_X_7(mut coord: u32) -> u16 {
    return (((coord) & (65535_u32)) as u16);
}
pub unsafe fn Coord_Y_8(mut coord: u32) -> u16 {
    return (((coord) >> (16)) as u16);
}
pub unsafe fn Coord_Cell_9(mut coord: u32) -> i16 {
    let mut xcell: i32 = ((((coord) >> (8)) & (127_u32)) as i32);
    let mut ycell: i32 = ((((coord) >> (24)) & (127_u32)) as i32);
    return (((xcell) | ((ycell) << (7))) as i16);
}
pub unsafe fn Cell_X_10(mut cell: i16) -> i32 {
    return ((((cell as u16) as u32) & (127_u32)) as i32);
}
pub unsafe fn Cell_Y_11(mut cell: i16) -> i32 {
    return ((((((cell as u16) as i32) >> (7)) as u32) & (127_u32)) as i32);
}
pub unsafe fn XY_Cell_12(mut x: i32, mut y: i32) -> i16 {
    return ((((x) & (127)) | (((y) & (127)) << (7))) as i16);
}
pub unsafe fn XY_Coord_13(mut x: u16, mut y: u16) -> u32 {
    return ((((x as u32) & (65535_u32)) | ((((y as u32) & (65535_u32)) as u32) << (16))) as u32);
}
pub unsafe fn Cell_Coord_14(mut cell: i16) -> u32 {
    let mut x: u16 = ((((unsafe { Cell_X_10(cell) }) << (8)) | ((256) / (2))) as u16);
    let mut y: u16 = ((((unsafe { Cell_Y_11(cell) }) << (8)) | ((256) / (2))) as u16);
    return ((x as u32) | ((y as u32) << (16)));
}
pub unsafe fn Distance_15(mut coord1: u32, mut coord2: u32) -> i32 {
    let mut diff1: i32 = 0_i32;
    let mut diff2: i32 = 0_i32;
    diff1 = (((unsafe { Coord_Y_8(coord1) }) as i32) - ((unsafe { Coord_Y_8(coord2) }) as i32));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    diff2 = (((unsafe { Coord_X_7(coord1) }) as i32) - ((unsafe { Coord_X_7(coord2) }) as i32));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return (((diff1 as u32).wrapping_add(((diff2 as u32).wrapping_div(2_u32)))) as i32);
    }
    return (((diff2 as u32).wrapping_add(((diff1 as u32).wrapping_div(2_u32)))) as i32);
}
pub static mut AdjacentCell_16: std::cell::LazyCell<[i16; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (-(128) as i16),
            (-((128) - (1)) as i16),
            1_i16,
            (((128) + (1)) as i16),
            128_i16,
            (((128) - (1)) as i16),
            (-1_i32 as i16),
            (-((128) + (1)) as i16),
        ]
    });
pub unsafe fn Adjacent_Cell_17(mut cell: i16, mut dir: FacingType) -> i16 {
    return (((cell as i32)
        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut AdjacentCell_16))[(dir) as usize]
            as i32)) as i16);
}
pub unsafe fn Random_Pick_18(mut low: i32, mut high: i32) -> i32 {
    return (low);
}
pub unsafe fn Random_Pick_19(mut low: SmudgeType, mut high: SmudgeType) -> SmudgeType {
    return (low);
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct CombatCounters {
    pub DetachCalls: i32,
    pub ZoneResets: i32,
    pub BridgeDestroys: i32,
    pub LastBridgeCell: i32,
    pub SmudgeCount: i32,
    pub SmudgeTypeLog: [SmudgeType; 64],
    pub SmudgeCoordLog: [u32; 64],
}
impl Default for CombatCounters {
    fn default() -> Self {
        unsafe {
            CombatCounters {
                DetachCalls: 0_i32,
                ZoneResets: 0_i32,
                BridgeDestroys: 0_i32,
                LastBridgeCell: 0_i32,
                SmudgeCount: 0_i32,
                SmudgeTypeLog: [(0 as libc::c_char); 64],
                SmudgeCoordLog: [0_u32; 64],
            }
        }
    }
}
pub unsafe fn Detach_This_From_All_21(mut target: i32, mut all: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CombatCount_20))
        .DetachCalls
        .postfix_inc();
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
pub struct WarheadTypeClass {
    pub SpreadFactor: i32,
    pub IsWallDestroyer: bool,
    pub IsWoodDestroyer: bool,
    pub IsTiberiumDestroyer: bool,
    pub Modifier: [fixed; 5],
    pub ExplosionSet: i32,
}
impl DefaultConstructibleUnsafe for WarheadTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SpreadFactor).write(0_i32);
        (&raw mut (*this).IsWallDestroyer).write(false);
        (&raw mut (*this).IsWoodDestroyer).write(false);
        (&raw mut (*this).IsTiberiumDestroyer).write(false);
        (&raw mut (*this).Modifier).write(std::array::from_fn::<_, 5, _>(|_| {
            let mut __v: fixed = <fixed>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).ExplosionSet).write(0_i32);
    }
}
impl WarheadTypeClass {
    pub unsafe fn As_Pointer(mut weapon: WarheadType) -> *mut WarheadTypeClass {
        if ((weapon as i32) != (WarheadType_WARHEAD_NONE as i32)) {
            return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Warheads_22))
                [(weapon as i32) as usize] as *mut WarheadTypeClass);
        }
        return std::ptr::null_mut();
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct OverlayTypeClass {
    pub IsWall: u32,
    pub IsWooden: u32,
    pub IsTiberium: u32,
    pub IsCrushable: u32,
    pub DamageLevels: i32,
    pub DamagePoints: i32,
}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_23))
            [(type_ as i32) as usize]);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct RuleClass {
    pub MinDamage: i32,
    pub MaxDamage: i32,
    pub BridgeStrength: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct SpecialClass {
    pub IsInert: u32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {
    pub RTTI: RTTIType,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsInLimbo: u32,
    pub IsActive: u32,
    pub Next: *mut ObjectClass,
    pub Center: u32,
    pub DamageCalls: i32,
    pub LastDamage: i32,
    pub LastDistance: i32,
    pub LastWarhead: WarheadType,
    pub LastSource: *mut TechnoClass,
}
impl ObjectClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).RTTI);
    }
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return ((*this).Center);
    }
    pub unsafe fn Take_Damage(
        this: *mut Self,
        damage: *mut i32,
        mut distance: i32,
        mut warhead: WarheadType,
        mut source: *mut TechnoClass,
        mut forced: bool,
    ) -> i32 {
        (*this).DamageCalls.postfix_inc();
        (*this).LastDamage = (*damage);
        (*this).LastDistance = distance;
        (*this).LastWarhead = warhead;
        (*this).LastSource = source;
        return (0);
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).IsDown).write(0_u32);
        (&raw mut (*this).IsToDamage).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Center).write(0_u32);
        (&raw mut (*this).DamageCalls).write(0);
        (&raw mut (*this).LastDamage).write(0);
        (&raw mut (*this).LastDistance).write(0);
        (&raw mut (*this).LastWarhead).write(WarheadType_WARHEAD_NONE);
        (&raw mut (*this).LastSource).write(std::ptr::null_mut());
    }
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = <ObjectClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TechnoClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SmudgeClass {}
impl SmudgeClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        return ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Storage_27))
            [(((*std::cell::LazyCell::force_mut(&mut *&raw mut CombatCount_20)).SmudgeCount) % (64))
                as usize] as *mut SmudgeClass) as *mut ::libc::c_void);
    }
    pub unsafe fn construct_1(this: *mut Self, mut type_: SmudgeType, mut pos: u32) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CombatCount_20)).SmudgeCount) < (64)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CombatCount_20)).SmudgeTypeLog
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut CombatCount_20)).SmudgeCount)
                    as usize] = type_;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CombatCount_20)).SmudgeCoordLog
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut CombatCount_20)).SmudgeCount)
                    as usize] = pos;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CombatCount_20))
            .SmudgeCount
            .postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for SmudgeClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for SmudgeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeClass = <SmudgeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub TType: TemplateType,
    pub Overlay: OverlayType,
    pub OverlayData: u8,
    pub Owner: HousesType,
    pub Land: LandType,
    pub OccupierPtr: *mut ObjectClass,
    pub RecalcCalls: i32,
    pub RedrawCalls: i32,
    pub WallUpdates: i32,
}
impl CellClass {
    pub unsafe fn Cell_Occupier(this: *const Self) -> *mut ObjectClass {
        return ((*this).OccupierPtr);
    }
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((unsafe { CellClass::Cell_Number(this) }) as i32);
    }
    pub unsafe fn Recalc_Attributes(this: *mut Self) {
        (*this).RecalcCalls.postfix_inc();
    }
    pub unsafe fn Redraw_Objects(this: *mut Self) {
        (*this).RedrawCalls.postfix_inc();
    }
    pub unsafe fn Wall_Update(this: *mut Self) {
        (*this).WallUpdates.postfix_inc();
    }
    pub unsafe fn Validate(this: *const Self) {}
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TType).write(((0) as TemplateType));
        (&raw mut (*this).Overlay).write(OverlayType_OVERLAY_NONE);
        (&raw mut (*this).OverlayData).write(0_u8);
        (&raw mut (*this).Owner).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Land).write(LandType_LAND_CLEAR);
        (&raw mut (*this).OccupierPtr).write(std::ptr::null_mut());
        (&raw mut (*this).RecalcCalls).write(0);
        (&raw mut (*this).RedrawCalls).write(0);
        (&raw mut (*this).WallUpdates).write(0);
    }
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = <CellClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapClass {
    pub Cells: [CellClass; 16384],
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
}
impl MapClass {
    pub unsafe fn operator_index(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut ((*this).Cells[(cell) as usize]);
    }
    pub unsafe fn ID(this: *const Self, mut cell: *const CellClass) -> i32 {
        return ((((cell as usize - (&(*this).Cells[(0) as usize] as *const CellClass) as usize)
            / ::std::mem::size_of::<CellClass>()) as i64) as i32);
    }
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Cells).write(std::array::from_fn::<_, 16384, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).MapCellX).write(0_i32);
        (&raw mut (*this).MapCellY).write(0_i32);
        (&raw mut (*this).MapCellWidth).write(0_i32);
        (&raw mut (*this).MapCellHeight).write(0_i32);
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            MapClass {
                Cells: [<CellClass>::default(); 16384],
                MapCellX: 0_i32,
                MapCellY: 0_i32,
                MapCellWidth: 0_i32,
                MapCellHeight: 0_i32,
            }
        }
    }
}
impl CellClass {
    pub unsafe fn Cell_Number(this: *const Self) -> i16 {
        return ((unsafe {
            MapClass::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                this,
            )
        }) as i16);
    }
}
impl CellClass {
    pub unsafe fn Adjacent_Cell(this: *mut Self, mut face: FacingType) -> *mut CellClass {
        (unsafe { CellClass::Validate((this).cast_const()) });
        if ((face as i32) == (FacingType_FACING_NONE as i32)) {
            return (this);
        }
        if ((face as u32) >= (FacingType_FACING_COUNT as u32)) {
            return std::ptr::null_mut();
        }
        let mut newcell: i16 = (unsafe {
            Adjacent_Cell_17(
                (unsafe { CellClass::Cell_Number((this).cast_const()) }),
                face,
            )
        });
        if ((newcell as u32) >= (((128) * (128)) as u32)) {
            return std::ptr::null_mut();
        }
        return (&mut (*(unsafe {
            MapClass::operator_index(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                (newcell as i32),
            )
        })) as *mut CellClass);
    }
}
impl CellClass {
    pub unsafe fn Reduce_Tiberium(this: *mut Self, mut levels: i32) -> i32 {
        let mut reducer: i32 = 0;
        if ((levels) > (0)) && (((*this).Land as i32) == (LandType_LAND_TIBERIUM as i32)) {
            if ((((*this).OverlayData as i32) + (1)) > (levels)) {
                (*this).OverlayData = (((*this).OverlayData as i32) - levels) as u8;
                reducer = levels;
            } else {
                (*this).Overlay = OverlayType_OVERLAY_NONE;
                reducer = ((*this).OverlayData as i32);
                (*this).OverlayData = 0_u8;
                (unsafe { CellClass::Recalc_Attributes(this) });
            }
        }
        return (reducer);
    }
}
impl CellClass {
    pub unsafe fn Reduce_Wall(this: *mut Self, mut damage: i32) -> i32 {
        if (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            let mut destroyed: bool = false;
            let wall: *const OverlayTypeClass =
                (unsafe { OverlayTypeClass::As_Reference((*this).Overlay) });
            if ((*wall).IsWall != 0) {
                if ((damage) == (-1_i32)) || ((damage) >= ((*wall).DamagePoints)) {
                    destroyed = true;
                } else {
                    destroyed = ((unsafe { Random_Pick_18(0, (*wall).DamagePoints) }) < (damage));
                }
                if destroyed {
                    (*this).OverlayData = (((*this).OverlayData as i32) + 16) as u8;
                    if (((damage) == (-1_i32))
                        || ((((*this).OverlayData as i32) >> (4)) >= ((*wall).DamageLevels)))
                        || (((((*this).OverlayData as i32) >> (4))
                            == (((*wall).DamageLevels) - (1)))
                            && ((((*this).OverlayData as i32) & (15)) == (0)))
                    {
                        (*this).Owner = HousesType_HOUSE_NONE;
                        (*this).Overlay = OverlayType_OVERLAY_NONE;
                        (*this).OverlayData = 0_u8;
                        (unsafe { CellClass::Recalc_Attributes(this) });
                        (unsafe { CellClass::Redraw_Objects(this) });
                        let mut ncell: *mut CellClass =
                            (unsafe { CellClass::Adjacent_Cell(this, FacingType_FACING_N) });
                        if !(ncell).is_null() {
                            (unsafe { CellClass::Wall_Update(&raw mut (*ncell)) });
                        }
                        let mut wcell: *mut CellClass =
                            (unsafe { CellClass::Adjacent_Cell(this, FacingType_FACING_W) });
                        if !(wcell).is_null() {
                            (unsafe { CellClass::Wall_Update(&raw mut (*wcell)) });
                        }
                        let mut scell: *mut CellClass =
                            (unsafe { CellClass::Adjacent_Cell(this, FacingType_FACING_S) });
                        if !(scell).is_null() {
                            (unsafe { CellClass::Wall_Update(&raw mut (*scell)) });
                        }
                        let mut ecell: *mut CellClass =
                            (unsafe { CellClass::Adjacent_Cell(this, FacingType_FACING_E) });
                        if !(ecell).is_null() {
                            (unsafe { CellClass::Wall_Update(&raw mut (*ecell)) });
                        }
                        (unsafe {
                            Detach_This_From_All_21(
                                (unsafe { CellClass::As_Target((this).cast_const()) }),
                                true,
                            )
                        });
                        if ((*wall).IsCrushable != 0) {
                            (unsafe {
                                MapClass::Zone_Reset(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_26,
                                    )),
                                    ((1) << (1)),
                                )
                            });
                        } else {
                            (unsafe {
                                MapClass::Zone_Reset(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_26,
                                    )),
                                    (((1) << (2)) | ((1) << (1))),
                                )
                            });
                        }
                        return ((true) as i32);
                    }
                }
            }
        }
        return ((false) as i32);
    }
}
impl MapClass {
    pub unsafe fn In_Radar(this: *const Self, mut cell: i16) -> bool {
        if ((cell as u32) > (((128) * (128)) as u32)) {
            return (false);
        }
        if ((((unsafe { Cell_X_10(cell) }) - ((*this).MapCellX)) as u32)
            >= ((*this).MapCellWidth as u32))
        {
            return (false);
        }
        if ((((unsafe { Cell_Y_11(cell) }) - ((*this).MapCellY)) as u32)
            >= ((*this).MapCellHeight as u32))
        {
            return (false);
        }
        return (true);
    }
}
impl MapClass {
    pub unsafe fn Destroy_Bridge_At(this: *mut Self, mut cell: i16) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CombatCount_20))
            .BridgeDestroys
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CombatCount_20)).LastBridgeCell =
            (cell as i32);
        return (true);
    }
}
impl MapClass {
    pub unsafe fn Zone_Reset(this: *mut Self, mut method: i32) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CombatCount_20))
            .ZoneResets
            .postfix_inc();
        return (true);
    }
}
pub unsafe fn Modify_Damage_28(
    mut damage: i32,
    mut warhead: WarheadType,
    mut armor: ArmorType,
    mut distance: i32,
) -> i32 {
    if !(damage != 0) {
        return (damage);
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_25)).IsInert != 0)
        || (!(damage != 0)))
        || ((warhead as i32) == (WarheadType_WARHEAD_NONE as i32))
    {
        return (0);
    }
    if ((damage) < (0)) {
        if ((distance) < (8)) {
            if ((warhead as i32) != (WarheadType_WARHEAD_MECHANICAL as i32))
                && ((armor as i32) == (ArmorType_ARMOR_NONE as i32))
            {
                return (damage);
            }
            if ((warhead as i32) == (WarheadType_WARHEAD_MECHANICAL as i32))
                && ((armor as i32) != (ArmorType_ARMOR_NONE as i32))
            {
                return (damage);
            }
        }
        return (0);
    }
    let mut whead: *const WarheadTypeClass =
        (unsafe { WarheadTypeClass::As_Pointer(warhead) }).cast_const();
    damage = (unsafe {
        let _lvalue: i32 = damage;
        operator_mul_1(_lvalue, &(*whead).Modifier[(armor) as usize])
    });
    if (damage != 0) {
        if !((*whead).SpreadFactor != 0) {
            distance /= (((256) / (24)) / (4));
        } else {
            distance /= (((*whead).SpreadFactor) * (((256) / (24)) / (2)));
        }
        distance = (unsafe { Bound_6(distance, 0, 16) });
        if (distance != 0) {
            damage = ((damage) / (distance));
        }
        if ((distance) < (4)) {
            damage = (unsafe {
                max_5(
                    damage,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_24)).MinDamage,
                )
            });
        }
    }
    damage = (unsafe {
        min_4(
            damage,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_24)).MaxDamage,
        )
    });
    return (damage);
}
pub unsafe fn Explosion_Damage_29(
    mut coord: u32,
    mut strength: i32,
    mut source: *mut TechnoClass,
    mut warhead: WarheadType,
) {
    let mut cell: i16 = 0_i16;
    let mut object: *mut ObjectClass = std::ptr::null_mut();
    let mut objects: [*mut ObjectClass; 32] = [std::ptr::null_mut(); 32];
    let mut distance: i32 = 0_i32;
    let mut range: i32 = 0_i32;
    let mut count: i32 = 0_i32;
    if ((!(strength != 0))
        || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_25)).IsInert != 0))
        || ((warhead as i32) == (WarheadType_WARHEAD_NONE as i32))
    {
        return;
    }
    let mut whead: *const WarheadTypeClass =
        (unsafe { WarheadTypeClass::As_Pointer(warhead) }).cast_const();
    range = ((256) + ((256) >> (1)));
    cell = (unsafe { Coord_Cell_9(coord) });
    if ((cell as u32) >= (((128) * (128)) as u32)) {
        return;
    }
    let mut cellptr: *mut CellClass = (&mut (*(unsafe {
        MapClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
            (cell as i32),
        )
    })) as *mut CellClass);
    let mut impacto: *mut ObjectClass =
        (unsafe { CellClass::Cell_Occupier(&raw const (*(cellptr).cast_const())) });
    count = 0;
    {
        let mut i: FacingType = FacingType_FACING_NONE;
        'loop_: while ((i as i32) < (FacingType_FACING_COUNT as i32)) {
            'for_body: {
                if ((i as i32) != (FacingType_FACING_NONE as i32)) {
                    cellptr = (unsafe {
                        CellClass::Adjacent_Cell(
                            &raw mut (*(unsafe {
                                MapClass::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_26,
                                    )),
                                    (cell as i32),
                                )
                            })),
                            i,
                        )
                    });
                    if !(!(cellptr).is_null()) {
                        break 'for_body;
                    }
                }
                object =
                    (unsafe { CellClass::Cell_Occupier(&raw const (*(cellptr).cast_const())) });
                'loop_: while !(object).is_null() {
                    if (!((*object).IsToDamage != 0)) && ((object) != (source)) {
                        (*object).IsToDamage = (true as u32);
                        objects[(count.postfix_inc()) as usize] = object;
                        if ((count)
                            >= (((::std::mem::size_of::<[*mut ObjectClass; 32]>() as usize)
                                .wrapping_div((::std::mem::size_of::<*mut ObjectClass>() as usize)))
                                as i32))
                        {
                            break;
                        }
                    }
                    object = (*object).Next;
                }
                if ((count)
                    >= (((::std::mem::size_of::<[*mut ObjectClass; 32]>() as usize)
                        .wrapping_div((::std::mem::size_of::<*mut ObjectClass>() as usize)))
                        as i32))
                {
                    break 'loop_;
                }
            }
            (unsafe {
                let _f: *mut FacingType = &mut i;
                operator_post_inc_3(_f, 0)
            });
        }
    }
    {
        let mut index: i32 = 0;
        'loop_: while ((index) < (count)) {
            'for_body: {
                object = objects[(index) as usize];
                (*object).IsToDamage = (false as u32);
                if ((*object).IsActive != 0) {
                    if (((unsafe { ObjectClass::What_Am_I(&raw const (*(object).cast_const())) })
                        as i32)
                        == (RTTIType_RTTI_BUILDING as i32))
                        && ((impacto) == (object))
                    {
                        distance = 0;
                    } else {
                        distance = (unsafe {
                            Distance_15(
                                coord,
                                (unsafe {
                                    ObjectClass::Center_Coord(&raw const (*(object).cast_const()))
                                }),
                            )
                        });
                    }
                    if (((*object).IsDown != 0) && (!((*object).IsInLimbo != 0)))
                        && ((distance) < (range))
                    {
                        let mut damage: i32 = strength;
                        (unsafe {
                            ObjectClass::Take_Damage(
                                &raw mut (*object),
                                &mut damage,
                                distance,
                                warhead,
                                source,
                                false,
                            )
                        });
                    }
                }
            }
            index.postfix_inc();
        }
    }
    cellptr = (&mut (*(unsafe {
        MapClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
            (cell as i32),
        )
    })) as *mut CellClass);
    if (((*cellptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
        let mut optr: *const OverlayTypeClass =
            (unsafe { OverlayTypeClass::As_Reference((*cellptr).Overlay) });
        if ((*optr).IsTiberium != 0) && ((*whead).IsTiberiumDestroyer) {
            (unsafe { CellClass::Reduce_Tiberium(&raw mut (*cellptr), ((strength) / (10))) });
        }
        if ((*optr).IsWall != 0) {
            if ((*whead).IsWallDestroyer) || (((*whead).IsWoodDestroyer) && ((*optr).IsWooden != 0))
            {
                (unsafe {
                    CellClass::Reduce_Wall(
                        &raw mut (*(unsafe {
                            MapClass::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                                (cell as i32),
                            )
                        })),
                        strength,
                    )
                });
            }
        }
    }
    if (((((((((((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE1 as i32))
        || (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE2 as i32)))
        || (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE1H as i32)))
        || (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE2H as i32)))
        || (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE_1A as i32)))
        || (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE_1B as i32)))
        || (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE_2A as i32)))
        || (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE_2B as i32)))
        || (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE_3A as i32)))
        || (((*cellptr).TType as i32) == (TemplateType_TEMPLATE_BRIDGE_3B as i32))
    {
        if ((((warhead as i32) == (WarheadType_WARHEAD_AP as i32))
            || ((warhead as i32) == (WarheadType_WARHEAD_HE as i32)))
            && ((unsafe {
                Random_Pick_18(
                    1,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_24)).BridgeStrength,
                )
            }) < (strength)))
        {
            (unsafe {
                MapClass::Destroy_Bridge_At(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                    cell,
                )
            });
        }
    }
}
pub unsafe fn Combat_Anim_30(
    mut damage: i32,
    mut warhead: WarheadType,
    mut land: LandType,
) -> AnimType {
    if ((damage) == (0)) || ((warhead as i32) == (WarheadType_WARHEAD_NONE as i32)) {
        return (AnimType_ANIM_NONE);
    };
    let mut wptr: *const WarheadTypeClass =
        (unsafe { WarheadTypeClass::As_Pointer(warhead) }).cast_const();
    'switch: {
        match { (*wptr).ExplosionSet } {
            __v if __v == 6 => {
                return (AnimType_ANIM_ATOM_BLAST);
            }
            __v if __v == 2 => {
                if ((damage) > (15)) {
                    return (AnimType_ANIM_PIFFPIFF);
                }
                return (AnimType_ANIM_PIFF);
            }
            __v if __v == 4 => {
                if ((land as i32) == (LandType_LAND_NONE as i32)) {
                    return (AnimType_ANIM_FLAK);
                }
                if ((land as i32) == (LandType_LAND_WATER as i32)) {
                    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _waterlist_34))[(unsafe {
                        let _lvalue: i32 = ((((::std::mem::size_of::<[AnimType; 3]>() as usize)
                            .wrapping_div((::std::mem::size_of::<AnimType>() as usize)))
                            as i32)
                            - (1));
                        let mut _rvalue: fixed = <fixed>::zero_init();
                        fixed::construct_2(&raw mut _rvalue, (unsafe { min_4(damage, 90) }), 90);
                        operator_mul_1(_lvalue, &mut _rvalue)
                    })
                        as usize]);
                }
                return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _aplist_31))[(unsafe {
                    let _lvalue: i32 = ((((::std::mem::size_of::<[AnimType; 4]>() as usize)
                        .wrapping_div((::std::mem::size_of::<AnimType>() as usize)))
                        as i32)
                        - (1));
                    let mut _rvalue: fixed = <fixed>::zero_init();
                    fixed::construct_2(&raw mut _rvalue, (unsafe { min_4(damage, 90) }), 90);
                    operator_mul_1(_lvalue, &mut _rvalue)
                })
                    as usize]);
            }
            __v if __v == 5 => {
                if ((land as i32) == (LandType_LAND_NONE as i32)) {
                    return (AnimType_ANIM_FLAK);
                }
                if ((land as i32) == (LandType_LAND_WATER as i32)) {
                    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _waterlist_34))[(unsafe {
                        let _lvalue: i32 = ((((::std::mem::size_of::<[AnimType; 3]>() as usize)
                            .wrapping_div((::std::mem::size_of::<AnimType>() as usize)))
                            as i32)
                            - (1));
                        let mut _rvalue: fixed = <fixed>::zero_init();
                        fixed::construct_2(&raw mut _rvalue, (unsafe { min_4(damage, 130) }), 130);
                        operator_mul_1(_lvalue, &mut _rvalue)
                    })
                        as usize]);
                }
                return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _helist_32))[(unsafe {
                    let _lvalue: i32 = ((((::std::mem::size_of::<[AnimType; 4]>() as usize)
                        .wrapping_div((::std::mem::size_of::<AnimType>() as usize)))
                        as i32)
                        - (1));
                    let mut _rvalue: fixed = <fixed>::zero_init();
                    fixed::construct_2(&raw mut _rvalue, (unsafe { min_4(damage, 130) }), 130);
                    operator_mul_1(_lvalue, &mut _rvalue)
                })
                    as usize]);
            }
            __v if __v == 3 => {
                if ((land as i32) == (LandType_LAND_NONE as i32)) {
                    return (AnimType_ANIM_FLAK);
                }
                if ((land as i32) == (LandType_LAND_WATER as i32)) {
                    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _waterlist_34))[(unsafe {
                        let _lvalue: i32 = ((((::std::mem::size_of::<[AnimType; 3]>() as usize)
                            .wrapping_div((::std::mem::size_of::<AnimType>() as usize)))
                            as i32)
                            - (1));
                        let mut _rvalue: fixed = <fixed>::zero_init();
                        fixed::construct_2(&raw mut _rvalue, (unsafe { min_4(damage, 150) }), 150);
                        operator_mul_1(_lvalue, &mut _rvalue)
                    })
                        as usize]);
                }
                return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _firelist_33))[(unsafe {
                    let _lvalue: i32 = ((((::std::mem::size_of::<[AnimType; 3]>() as usize)
                        .wrapping_div((::std::mem::size_of::<AnimType>() as usize)))
                        as i32)
                        - (1));
                    let mut _rvalue: fixed = <fixed>::zero_init();
                    fixed::construct_2(&raw mut _rvalue, (unsafe { min_4(damage, 150) }), 150);
                    operator_mul_1(_lvalue, &mut _rvalue)
                })
                    as usize]);
            }
            __v if __v == 1 => {
                return (AnimType_ANIM_PIFF);
            }
            _ => {
                break 'switch;
            }
        }
    };
    return (AnimType_ANIM_NONE);
}
static mut _aplist_31: std::cell::LazyCell<[AnimType; 4]> = std::cell::LazyCell::new(|| unsafe {
    [
        AnimType_ANIM_VEH_HIT3,
        AnimType_ANIM_VEH_HIT2,
        AnimType_ANIM_FRAG1,
        AnimType_ANIM_FBALL1,
    ]
});
static mut _helist_32: std::cell::LazyCell<[AnimType; 4]> = std::cell::LazyCell::new(|| unsafe {
    [
        AnimType_ANIM_VEH_HIT1,
        AnimType_ANIM_VEH_HIT2,
        AnimType_ANIM_ART_EXP1,
        AnimType_ANIM_FBALL1,
    ]
});
static mut _firelist_33: std::cell::LazyCell<[AnimType; 3]> = std::cell::LazyCell::new(|| unsafe {
    [
        AnimType_ANIM_NAPALM1,
        AnimType_ANIM_NAPALM2,
        AnimType_ANIM_NAPALM3,
    ]
});
static mut _waterlist_34: std::cell::LazyCell<[AnimType; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            AnimType_ANIM_WATER_EXP3,
            AnimType_ANIM_WATER_EXP2,
            AnimType_ANIM_WATER_EXP1,
        ]
    });
pub unsafe fn Wide_Area_Damage_35(
    mut coord: u32,
    mut radius: u16,
    mut rawdamage: i32,
    mut source: *mut TechnoClass,
    mut warhead: WarheadType,
) {
    let mut cell_radius: i32 = ((((radius as i32) + (256)) - (1)) / (256));
    let mut cell: i16 = (unsafe { Coord_Cell_9(coord) });
    {
        let mut x: i32 = -cell_radius;
        'loop_: while ((x) <= (cell_radius)) {
            'for_body: {
                {
                    let mut y: i32 = -cell_radius;
                    'loop_: while ((y) <= (cell_radius)) {
                        'for_body: {
                            let mut xpos: i32 = ((unsafe { Cell_X_10(cell) }) + (x));
                            let mut ypos: i32 = ((unsafe { Cell_Y_11(cell) }) + (y));
                            if ((xpos as u32) > (128_u32)) {
                                break 'for_body;
                            }
                            if ((ypos as u32) > (128_u32)) {
                                break 'for_body;
                            }
                            let mut tcell: i16 = (unsafe { XY_Cell_12(xpos, ypos) });
                            if !(unsafe {
                                MapClass::In_Radar(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_26,
                                    )),
                                    tcell,
                                )
                            }) {
                                break 'for_body;
                            }
                            let mut dist_from_center: i32 = (unsafe {
                                let _coord1: u32 = (unsafe {
                                    let _x: u16 = (((x) + (cell_radius)) as u16);
                                    let _y: u16 = (((y) + (cell_radius)) as u16);
                                    XY_Coord_13(_x, _y)
                                });
                                let _coord2: u32 = (unsafe {
                                    let _x: u16 = (cell_radius as u16);
                                    let _y: u16 = (cell_radius as u16);
                                    XY_Coord_13(_x, _y)
                                });
                                Distance_15(_coord1, _coord2)
                            });
                            let mut damage: i32 = (unsafe {
                                let _lvalue: i32 = rawdamage;
                                let mut _rvalue: fixed = <fixed>::zero_init();
                                (unsafe {
                                    let mut _value: fixed = <fixed>::zero_init();
                                    fixed::construct_2(
                                        &raw mut _value,
                                        cell_radius,
                                        dist_from_center,
                                    );
                                    Inverse_2(&raw mut _rvalue, &mut _value)
                                });
                                operator_mul_1(_lvalue, &mut _rvalue)
                            });
                            (unsafe {
                                Explosion_Damage_29(
                                    (unsafe { Cell_Coord_14(tcell) }),
                                    damage,
                                    source,
                                    warhead,
                                )
                            });
                            if ((warhead as i32) == (WarheadType_WARHEAD_FIRE as i32))
                                && ((damage) > (100))
                            {
                                {
                                    let __p: *mut SmudgeClass =
                                        Box::leak(Box::new(<SmudgeClass>::zero_init()));
                                    SmudgeClass::construct_1(
                                        __p,
                                        (unsafe {
                                            Random_Pick_19(
                                                SmudgeType_SMUDGE_SCORCH1,
                                                SmudgeType_SMUDGE_SCORCH6,
                                            )
                                        }),
                                        (unsafe { Cell_Coord_14(tcell) }),
                                    );
                                    __p
                                };
                            }
                        }
                        y.postfix_inc();
                    }
                }
            }
            x.postfix_inc();
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PRECISION_0);
    std::cell::LazyCell::force(&*&raw const AdjacentCell_16);
}
