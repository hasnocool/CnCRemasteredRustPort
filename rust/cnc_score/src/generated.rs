use std::ffi::{c_char, c_void};
pub unsafe fn max_1(mut a: i32, mut b: i32) -> i32 {
    return (if ((a) > (b)) { a } else { b });
}
pub unsafe fn min_2(mut a: i32, mut b: i32) -> i32 {
    return (if ((a) < (b)) { a } else { b });
}
pub type HousesType = c_char;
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
pub type InfantryType = c_char;
pub const InfantryType_INFANTRY_NONE: InfantryType = -1;
pub const InfantryType_INFANTRY_E1: InfantryType = 0;
pub const InfantryType_INFANTRY_E2: InfantryType = 1;
pub const InfantryType_INFANTRY_E3: InfantryType = 2;
pub const InfantryType_INFANTRY_E4: InfantryType = 3;
pub const InfantryType_INFANTRY_RENOVATOR: InfantryType = 4;
pub const InfantryType_INFANTRY_TANYA: InfantryType = 5;
pub const InfantryType_INFANTRY_SPY: InfantryType = 6;
pub const InfantryType_INFANTRY_THIEF: InfantryType = 7;
pub const InfantryType_INFANTRY_MEDIC: InfantryType = 8;
pub const InfantryType_INFANTRY_GENERAL: InfantryType = 9;
pub const InfantryType_INFANTRY_DOG: InfantryType = 10;
pub const InfantryType_INFANTRY_C1: InfantryType = 11;
pub const InfantryType_INFANTRY_C2: InfantryType = 12;
pub const InfantryType_INFANTRY_C3: InfantryType = 13;
pub const InfantryType_INFANTRY_C4: InfantryType = 14;
pub const InfantryType_INFANTRY_C5: InfantryType = 15;
pub const InfantryType_INFANTRY_C6: InfantryType = 16;
pub const InfantryType_INFANTRY_C7: InfantryType = 17;
pub const InfantryType_INFANTRY_C8: InfantryType = 18;
pub const InfantryType_INFANTRY_C9: InfantryType = 19;
pub const InfantryType_INFANTRY_C10: InfantryType = 20;
pub const InfantryType_INFANTRY_EINSTEIN: InfantryType = 21;
pub const InfantryType_INFANTRY_DELPHI: InfantryType = 22;
pub const InfantryType_INFANTRY_CHAN: InfantryType = 23;
pub const InfantryType_INFANTRY_COUNT: InfantryType = 24;
pub const InfantryType_INFANTRY_FIRST: InfantryType = 0;
pub type DoType = c_char;
pub const DoType_DO_NOTHING: DoType = -1;
pub const DoType_DO_STAND_READY: DoType = 0;
pub const DoType_DO_STAND_GUARD: DoType = 1;
pub const DoType_DO_PRONE: DoType = 2;
pub const DoType_DO_WALK: DoType = 3;
pub const DoType_DO_FIRE_WEAPON: DoType = 4;
pub const DoType_DO_LIE_DOWN: DoType = 5;
pub const DoType_DO_CRAWL: DoType = 6;
pub const DoType_DO_GET_UP: DoType = 7;
pub const DoType_DO_FIRE_PRONE: DoType = 8;
pub const DoType_DO_IDLE1: DoType = 9;
pub const DoType_DO_IDLE2: DoType = 10;
pub const DoType_DO_GUN_DEATH: DoType = 11;
pub const DoType_DO_EXPLOSION_DEATH: DoType = 12;
pub const DoType_DO_EXPLOSION2_DEATH: DoType = 13;
pub const DoType_DO_GRENADE_DEATH: DoType = 14;
pub const DoType_DO_FIRE_DEATH: DoType = 15;
pub const DoType_DO_GESTURE1: DoType = 16;
pub const DoType_DO_SALUTE1: DoType = 17;
pub const DoType_DO_GESTURE2: DoType = 18;
pub const DoType_DO_SALUTE2: DoType = 19;
pub const DoType_DO_DOG_MAUL: DoType = 20;
pub const DoType_DO_COUNT: DoType = 21;
pub const DoType_DO_FIRST: DoType = 0;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DoInfoStruct {
    pub Frame: i32,
    pub Count: u8,
    pub Jump: u8,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MPlayerScoreType {
    pub Name: [c_char; 12],
    pub Wins: i32,
    pub Kills: [i32; 4],
    pub Color: i32,
}
pub unsafe fn Cardinal_To_Fixed_11(mut base: u32, mut cardinal: u32) -> u32 {
    if ((base) == (0_u32)) {
        return (65535_u32);
    }
    return (((cardinal) << (8)).wrapping_div(base));
}
pub unsafe fn Fixed_To_Cardinal_12(mut base: u32, mut fixed: u32) -> u32 {
    let mut product: u32 = (base as u32).wrapping_mul((fixed as u32));
    product = (product).wrapping_add((128_u32 as u32));
    if (((product) & (4278190080_u32)) != 0) {
        return (65535_u32);
    }
    return (((product) >> (8)) as u32);
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TimerClass {
    pub Accumulated: i64,
    pub StartedTick: i64,
    pub StartedFlag: i32,
}
impl TimerClass {
    pub unsafe fn Reset(this: *mut Self, mut start: i32) -> i64 {
        return (unsafe { crate::timer_set(this, 0_i64, start) });
    }
    pub unsafe fn to_u64(this: *mut Self) -> u64 {
        return ((unsafe { TimerClass::Time(this) }) as u64);
    }
}
impl Default for TimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TimerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CountDownTimerClass {
    pub DelayTime: i64,
    pub Accumulated: i64,
    pub StartedTick: i64,
    pub StartedFlag: i32,
}
impl CountDownTimerClass {
    pub unsafe fn Reset(this: *mut Self, mut start: i32) -> i64 {
        return (unsafe { crate::cdt_set(this, 0_i64, start) });
    }
}
impl Default for CountDownTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CountDownTimerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SystemTimerClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CDTimerClass_SystemTimerClass_ {
    pub DelayTime: i64,
    pub Accumulated: i64,
    pub StartedTick: i64,
    pub StartedFlag: i32,
}
impl CDTimerClass_SystemTimerClass_ {
    pub unsafe fn Set(this: *mut Self, mut value: i64, mut start: i32) -> i64 {
        (*this).DelayTime = value;
        (*this).Accumulated = 0_i64;
        (*this).StartedTick = (unsafe { CNC_Tick_Value_15() });
        (*this).StartedFlag = if (start != 0) { 1 } else { 0 };
        return (unsafe { CDTimerClass_SystemTimerClass_::Time((this).cast_const()) });
    }
    pub unsafe fn Time(this: *const Self) -> i64 {
        let mut e: i64 = (((*this).Accumulated)
            + (if ((*this).StartedFlag != 0) {
                ((unsafe { CNC_Tick_Value_15() }) - ((*this).StartedTick))
            } else {
                0_i64
            }));
        let mut r: i64 = (((*this).DelayTime) - (e));
        return (if ((r) > (0_i64)) { r } else { 0_i64 });
    }
    pub unsafe fn to_i64(this: *const Self) -> i64 {
        return (unsafe { CDTimerClass_SystemTimerClass_::Time(this) });
    }
    pub unsafe fn operator_assign_8(
        this: *mut Self,
        mut value: i64,
    ) -> *mut CDTimerClass_SystemTimerClass_ {
        (unsafe { CDTimerClass_SystemTimerClass_::Set(this, value, 1) });
        return &mut (*this);
    }
}
impl Default for CDTimerClass_SystemTimerClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CDTimerClass_SystemTimerClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TTimerClass_SystemTimerClass_ {
    pub DelayTime: i64,
    pub Accumulated: i64,
    pub StartedTick: i64,
    pub StartedFlag: i32,
}
impl TTimerClass_SystemTimerClass_ {
    pub unsafe fn Set(this: *mut Self, mut value: i64, mut start: i32) -> i64 {
        (*this).DelayTime = value;
        (*this).Accumulated = 0_i64;
        (*this).StartedTick = (unsafe { CNC_Tick_Value_15() });
        (*this).StartedFlag = if (start != 0) { 1 } else { 0 };
        return (unsafe { TTimerClass_SystemTimerClass_::Time((this).cast_const()) });
    }
    pub unsafe fn Time(this: *const Self) -> i64 {
        return (((*this).Accumulated)
            + (if ((*this).StartedFlag != 0) {
                ((unsafe { CNC_Tick_Value_15() }) - ((*this).StartedTick))
            } else {
                0_i64
            }));
    }
    pub unsafe fn operator_assign_8(
        this: *mut Self,
        mut value: i64,
    ) -> *mut TTimerClass_SystemTimerClass_ {
        (unsafe { TTimerClass_SystemTimerClass_::Set(this, value, 1) });
        return &mut (*this);
    }
}
impl Default for TTimerClass_SystemTimerClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TTimerClass_SystemTimerClass_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
    pub CNC_PageId: i32,
    pub CNC_Buffer: *mut u8,
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return ((*this).Width);
    }
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return ((*this).Height);
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub CNC_PageId: i32,
    pub CNC_Buffer: *mut u8,
}
pub type PlayerColorType = c_char;
pub const PlayerColorType_PCOLOR_NONE: PlayerColorType = -1;
pub const PlayerColorType_PCOLOR_GOLD: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LTBLUE: PlayerColorType = 1;
pub const PlayerColorType_PCOLOR_RED: PlayerColorType = 2;
pub const PlayerColorType_PCOLOR_GREEN: PlayerColorType = 3;
pub const PlayerColorType_PCOLOR_ORANGE: PlayerColorType = 4;
pub const PlayerColorType_PCOLOR_BLUE: PlayerColorType = 5;
pub const PlayerColorType_PCOLOR_GREY: PlayerColorType = 6;
pub const PlayerColorType_PCOLOR_BROWN: PlayerColorType = 7;
pub const PlayerColorType_PCOLOR_TYPE: PlayerColorType = 8;
pub const PlayerColorType_PCOLOR_REALLY_BLUE: PlayerColorType = 9;
pub const PlayerColorType_PCOLOR_DIALOG_BLUE: PlayerColorType = 10;
pub const PlayerColorType_PCOLOR_COUNT: PlayerColorType = 11;
pub const PlayerColorType_PCOLOR_FIRST: PlayerColorType = 0;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ColorRemapClass {
    pub RemapTable: *const c_void,
}
impl Default for ColorRemapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ColorRemapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DisplayClass {}
#[repr(C)]
#[derive(Clone)]
pub struct FileClass {
    pub CNC_OpenMode: i32,
    pub CNC_Pos: i64,
    pub CNC_Name: [c_char; 64],
}
#[repr(C)]
#[derive(Clone)]
pub struct CCFileClass {
    pub CNC_OpenMode: i32,
    pub CNC_Pos: i64,
    pub CNC_Name: [c_char; 64],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseClass {
    pub Class: *const HouseTypeClass,
    pub UnitsLost: u32,
    pub BuildingsLost: u32,
    pub HarvestedCredits: u32,
    pub InitialCredits: i64,
    pub CNC_AvailableMoney: i64,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ObjectClass {
    pub CNC_Owner: i32,
}
impl ObjectClass {
    pub unsafe fn Owner(this: *const Self) -> i32 {
        return ((*this).CNC_Owner);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LogicClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryTypeClass {
    pub DoControls: [DoInfoStruct; 21],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MixFileClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OptionsClass {
    pub Volume: i32,
    pub IsPaletteScroll: bool,
}
impl OptionsClass {
    pub unsafe fn Normalize_Sound(this: *const Self, mut volume: i32) -> i32 {
        return ((unsafe { Fixed_To_Cardinal_12((volume as u32), ((*this).Volume as u32)) })
            as i32);
    }
    pub unsafe fn Normalize_Volume(this: *const Self, mut volume: i32) -> i32 {
        return (volume);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ThemeClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapClass {
    pub UnitShadow: [u8; 256],
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            MapClass {
                UnitShadow: [0_u8; 256],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SpecialClass {
    pub IsJurassic: u32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MouseClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct KeyboardClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NonCriticalRandomClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RGBClass {
    pub Red: u8,
    pub Green: u8,
    pub Blue: u8,
}
impl Default for RGBClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RGBClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PaletteClass {
    pub Colors: [RGBClass; 256],
}
impl PaletteClass {
    pub unsafe fn operator_index(this: *mut Self, mut i: i32) -> *mut RGBClass {
        return &mut ((*this).Colors[(i) as usize]);
    }
    pub unsafe fn Set(this: *mut Self) {}
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PaletteClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
struct TextBlitClass_BlitEntryType {
    pub SourceX: i32,
    pub SourceY: i32,
    pub DestX: i32,
    pub DestY: i32,
    pub Width: i32,
    pub Height: i32,
}
#[repr(C)]
#[derive(Clone)]
pub struct TextBlitClass {
    BlitListo: [TextBlitClass_BlitEntryType; 128],
    Count: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScoreClass {
    pub Score: i32,
    pub NKilled: i32,
    pub GKilled: i32,
    pub CKilled: i32,
    pub NBKilled: i32,
    pub GBKilled: i32,
    pub CBKilled: i32,
    pub NHarvested: i32,
    pub GHarvested: i32,
    pub CHarvested: i32,
    pub ElapsedTime: u64,
    pub RealTime: TTimerClass_SystemTimerClass_,
    ChangingGun: *mut u8,
}
impl ScoreClass {
pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Score).write(0_i32);
        (&raw mut (*this).NKilled).write(0_i32);
        (&raw mut (*this).GKilled).write(0_i32);
        (&raw mut (*this).CKilled).write(0_i32);
        (&raw mut (*this).NBKilled).write(0_i32);
        (&raw mut (*this).GBKilled).write(0_i32);
        (&raw mut (*this).CBKilled).write(0_i32);
        (&raw mut (*this).NHarvested).write(0_i32);
        (&raw mut (*this).GHarvested).write(0_i32);
        (&raw mut (*this).CHarvested).write(0_i32);
        (&raw mut (*this).ElapsedTime).write(0_u64);
        
        (&raw mut (*this).ChangingGun).write(std::ptr::null_mut());
    }
pub unsafe fn Presentation(this: *mut Self) {}
unsafe fn Do_Nod_Buildings_Graph(this: *mut Self) {
        let mut shapenum: i32 = 0_i32;
        let mut ramboclass: *const InfantryTypeClass = std::ptr::null();
        let mut factptr: *const c_void = (unsafe { crate::mix_retrieve(c"POWR.SHP".as_ptr()) });
        let mut rmboptr: *const c_void = (unsafe { crate::mix_retrieve(c"E7.SHP".as_ptr()) });
        let mut fball1ptr: *const c_void =
            (unsafe { crate::mix_retrieve(c"FBALL1.SHP".as_ptr()) });
        ramboclass = (unsafe { crate::infantry_as_reference(InfantryType_INFANTRY_TANYA) });
        (unsafe {
            crate::rec_blit_0(
                &raw mut (*crate::seen_page()),
                &mut (*crate::hid_page()),
            )
        });
        (unsafe {
            crate::rec_set_logic_page(&mut (*crate::hid_page()))
        });
        (unsafe { Call_Back_Delay_63(30) });
        (unsafe {
            crate::rec_set_font_palette(
                ((*_redpal_60_get_mut()).as_ptr()
                    as *const c_void),
            )
        });
        (unsafe {
            crate::rec_print_int(
                &raw mut (*crate::hid_page()),
                0,
                ((256) + (16)),
                ((128) + (10)),
                0,
                0,
            )
        });
        (unsafe {
            crate::rec_set_font_palette(
                ((*_bluepal_58_get_mut()).as_ptr()
                    as *const c_void),
            )
        });
        (unsafe {
            crate::rec_print_int(
                &raw mut (*crate::hid_page()),
                0,
                ((256) + (16)),
                ((128) + (22)),
                0,
                0,
            )
        });
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < (98)) {
            'for_body: {
                (unsafe {
                    let _dest: *mut GraphicViewPortClass = crate::hid_page() as *mut GraphicViewPortClass;
                    crate::rec_blit_1(
                        &raw mut (*crate::hid_page()),
                        _dest,
                        256,
                        128,
                        0,
                        0,
                        ((320) - (256)),
                        48,
                    )
                });
                shapenum = 0;
                if ((i) >= (60)) {
                    shapenum = ((unsafe { crate::shape_count(factptr) }) - (2));
                    if ((i) == (60)) {
                        (unsafe { crate::rec_shake_screen(6) });
                        (unsafe { crate::rec_sound_effect(82, 1, 1, 0) });
                    }
                    if ((i) > (65)) {
                        shapenum = ((unsafe { crate::shape_count(factptr) }) - (1));
                    }
                }
                if ((i) < (68)) {
                    (unsafe {
                        crate::rec_draw_shape(
                            factptr,
                            shapenum,
                            0,
                            0,
                            0,
                            (((4096) | (256)) | (16)),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_16))
                                [(PlayerColorType_PCOLOR_GOLD) as usize]
                                .RemapTable,
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_17))
                                .as_mut_ptr()
                                as *const c_void),
                        )
                    });
                }
                if ((i) >= (61)) {
                    let mut firecount: i32 = (unsafe { crate::shape_count(fball1ptr) });
                    let mut shapeindex: i32 = (((i) - (61)) / (2));
                    if ((shapeindex) < (firecount)) {
                        (unsafe {
                            crate::rec_draw_shape(
                                fball1ptr,
                                shapeindex,
                                10,
                                10,
                                0,
                                ((32) | (16)),
                                std::ptr::null(),
                                std::ptr::null(),
                            )
                        });
                    }
                    if ((i) > (64)) {
                        shapeindex = (((i) - (64)) / (2));
                        if ((shapeindex) < (firecount)) {
                            (unsafe {
                                crate::rec_draw_shape(
                                    fball1ptr,
                                    shapeindex,
                                    50,
                                    30,
                                    0,
                                    ((32) | (16)),
                                    std::ptr::null(),
                                    std::ptr::null(),
                                )
                            });
                        }
                    }
                }
                (unsafe {
                    let _shapenum: i32 = ((((((*ramboclass).DoControls[(DoType_DO_WALK) as usize]
                        .Frame)
                        + (((*ramboclass).DoControls[(DoType_DO_WALK) as usize].Jump as i32) * (6)))
                        as u32)
                        .wrapping_add(
                            (((i as u32) >> (1)).wrapping_rem(
                                ((*ramboclass).DoControls[(DoType_DO_WALK) as usize].Count as u32),
                            )),
                        )) as i32);
                    let _x: i32 = ((i) + (32));
                    crate::rec_draw_shape(
                        rmboptr,
                        _shapenum,
                        _x,
                        40,
                        0,
                        ((((256) | (32)) | (16)) | (4096)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_16))
                            [(PlayerColorType_PCOLOR_RED) as usize]
                            .RemapTable,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_17))
                            .as_mut_ptr() as *const c_void),
                    )
                });
                (unsafe {
                    crate::rec_blit_1(
                        &raw mut (*crate::hid_page()),
                        &mut (*crate::seen_page()),
                        0,
                        0,
                        256,
                        128,
                        ((320) - (256)),
                        48,
                    )
                });
                (unsafe { Call_Back_Delay_63(1) });
            }
            i.postfix_inc();
        }
        i = (unsafe {
            let _a: i32 = (*this).GBKilled;
            let _b: i32 = (*this).NBKilled;
            max_1(_a, _b)
        });
        {
            let mut q: i32 = 0;
            'loop_: while ((q) <= (i)) {
                'for_body: {
                    (unsafe {
                        crate::rec_set_font_palette(
                            ((*_redpal_60_get_mut()).as_ptr()
                                as *const c_void),
                        )
                    });
                    (unsafe {
                        let _max: i32 = (*this).NBKilled;
                        ScoreClass::Count_Up_Print(
                            this,
                            (c"%d".as_ptr()).cast_mut(),
                            q,
                            _max,
                            ((256) + (16)),
                            ((128) + (10)),
                        )
                    });
                    (unsafe {
                        crate::rec_set_font_palette(
                            ((*_bluepal_58_get_mut()).as_ptr()
                                as *const c_void),
                        )
                    });
                    (unsafe {
                        let _max: i32 = (*this).GBKilled;
                        ScoreClass::Count_Up_Print(
                            this,
                            (c"%d".as_ptr()).cast_mut(),
                            q,
                            _max,
                            ((256) + (16)),
                            ((128) + (22)),
                        )
                    });
                    (unsafe {
                        crate::rec_play_sample(
                            (*Beepy6_53_get_mut()),
                            255,
                            (unsafe {
                                OptionsClass::Normalize_Volume(
                                    &raw const (*crate::options()),
                                    60,
                                )
                            }),
                        )
                    });
                    (unsafe { Call_Back_Delay_63(1) });
                }
                q.postfix_inc();
            }
        }
        (unsafe {
            crate::rec_set_font_palette(
                ((*_redpal_60_get_mut()).as_ptr()
                    as *const c_void),
            )
        });
        (unsafe {
            let _percent: i32 = (*this).NBKilled;
            let _max: i32 = (*this).NBKilled;
            ScoreClass::Count_Up_Print(
                this,
                (c"%d".as_ptr()).cast_mut(),
                _percent,
                _max,
                ((256) + (16)),
                ((128) + (10)),
            )
        });
        (unsafe {
            crate::rec_set_font_palette(
                ((*_bluepal_58_get_mut()).as_ptr()
                    as *const c_void),
            )
        });
        (unsafe {
            let _percent: i32 = (*this).GBKilled;
            let _max: i32 = (*this).GBKilled;
            ScoreClass::Count_Up_Print(
                this,
                (c"%d".as_ptr()).cast_mut(),
                _percent,
                _max,
                ((256) + (16)),
                ((128) + (22)),
            )
        });
    }
unsafe fn Do_GDI_Graph(
        this: *mut Self,
        mut yellowptr: *const c_void,
        mut redptr: *const c_void,
        mut gkilled: i32,
        mut nkilled: i32,
        mut ypos: i32,
    ) {
        let mut i: i32 = 0_i32;
        let mut maxval: i32 = 0_i32;
        let mut xpos: i32 = 173;
        let mut gdikilled: i32 = gkilled;
        let mut nodkilled: i32 = nkilled;
        maxval = (unsafe { max_1(gdikilled, nodkilled) });
        if !(maxval != 0) {
            maxval = 1;
        }
        gdikilled = (((gdikilled) * (118)) / (maxval));
        nodkilled = (((nodkilled) * (118)) / (maxval));
        if ((maxval) < (20)) {
            gdikilled = ((gkilled) * (5));
            nodkilled = ((nkilled) * (5));
        }
        maxval = (unsafe { max_1(gdikilled, nodkilled) });
        if !(maxval != 0) {
            maxval = 1;
        }
        (unsafe {
            crate::rec_set_logic_page(&mut (*crate::hid_page()))
        });
        (unsafe {
            crate::rec_fill_rect(
                &raw mut (*crate::hid_page()),
                0,
                0,
                ((124) * (1)),
                ((9) * (1)),
                0_u8,
            )
        });
        (unsafe { crate::rec_draw_shape(redptr, 119, 0, 0, 0, 16, std::ptr::null(), std::ptr::null()) });
        (unsafe {
            crate::rec_set_logic_page(&mut (*crate::seen_buff()))
        });
        (unsafe {
            crate::rec_set_font_palette(
                ((*_bluepal_58_get_mut()).as_ptr()
                    as *const c_void),
            )
        });
        i = 1;
        'loop_: while ((i) <= (gdikilled)) {
            'for_body: {
                if ((i) != (gdikilled)) {
                    (unsafe {
                        crate::rec_draw_shape(
                            yellowptr,
                            i,
                            ((xpos) * (1)),
                            ((ypos) * (1)),
                            0,
                            16,
                            std::ptr::null(),
                            std::ptr::null(),
                        )
                    });
                } else {
                    (unsafe {
                        crate::rec_blit_1(
                            &raw mut (*crate::hid_page()),
                            &mut (*crate::seen_page()),
                            0,
                            0,
                            ((xpos) * (1)),
                            ((ypos) * (1)),
                            (((3) + (gdikilled)) * (1)),
                            ((8) * (1)),
                        )
                    });
                }
                (unsafe {
                    let _percent: i32 = (((i) * (gkilled)) / (maxval));
                    let _max: i32 = gkilled;
                    ScoreClass::Count_Up_Print(
                        this,
                        (c"%d".as_ptr()).cast_mut(),
                        _percent,
                        _max,
                        297,
                        ((ypos) + (2)),
                    )
                });
                (unsafe {
                    crate::rec_play_sample(
                        (*Beepy6_53_get_mut()),
                        255,
                        (unsafe {
                            OptionsClass::Normalize_Volume(
                                &raw const (*crate::options()),
                                60,
                            )
                        }),
                    )
                });
                (unsafe { Call_Back_Delay_63(2) });
            }
            i.postfix_inc();
        }
        (unsafe {
            crate::rec_draw_shape(
                yellowptr,
                gdikilled,
                ((xpos) * (1)),
                ((ypos) * (1)),
                0,
                16,
                std::ptr::null(),
                std::ptr::null(),
            )
        });
        (unsafe {
            let _percent: i32 = gkilled;
            let _max: i32 = gkilled;
            ScoreClass::Count_Up_Print(
                this,
                (c"%d".as_ptr()).cast_mut(),
                _percent,
                _max,
                297,
                ((ypos) + (2)),
            )
        });
        (unsafe { Call_Back_Delay_63(40) });
        (unsafe {
            crate::rec_set_font_palette(
                ((*_redpal_60_get_mut()).as_ptr()
                    as *const c_void),
            )
        });
        i = 1;
        'loop_: while ((i) <= (nodkilled)) {
            'for_body: {
                if ((i) != (nodkilled)) {
                    (unsafe {
                        crate::rec_draw_shape(
                            redptr,
                            i,
                            ((xpos) * (1)),
                            (((ypos) + (12)) * (1)),
                            0,
                            16,
                            std::ptr::null(),
                            std::ptr::null(),
                        )
                    });
                } else {
                    (unsafe {
                        crate::rec_blit_1(
                            &raw mut (*crate::hid_page()),
                            &mut (*crate::seen_page()),
                            0,
                            0,
                            ((xpos) * (1)),
                            (((ypos) + (12)) * (1)),
                            (((3) + (nodkilled)) * (1)),
                            ((8) * (1)),
                        )
                    });
                }
                (unsafe {
                    let _percent: i32 = (((i) * (nkilled)) / (maxval));
                    let _max: i32 = nkilled;
                    ScoreClass::Count_Up_Print(
                        this,
                        (c"%d".as_ptr()).cast_mut(),
                        _percent,
                        _max,
                        297,
                        ((ypos) + (14)),
                    )
                });
                (unsafe {
                    crate::rec_play_sample(
                        (*Beepy6_53_get_mut()),
                        255,
                        (unsafe {
                            OptionsClass::Normalize_Volume(
                                &raw const (*crate::options()),
                                60,
                            )
                        }),
                    )
                });
                (unsafe { Call_Back_Delay_63(2) });
            }
            i.postfix_inc();
        }
        (unsafe {
            crate::rec_draw_shape(
                redptr,
                nodkilled,
                ((xpos) * (1)),
                (((ypos) + (12)) * (1)),
                0,
                16,
                std::ptr::null(),
                std::ptr::null(),
            )
        });
        (unsafe {
            let _percent: i32 = nkilled;
            let _max: i32 = nkilled;
            ScoreClass::Count_Up_Print(
                this,
                (c"%d".as_ptr()).cast_mut(),
                _percent,
                _max,
                297,
                ((ypos) + (14)),
            )
        });
        (unsafe { Call_Back_Delay_63(40) });
    }
unsafe fn Do_Nod_Casualties_Graph(this: *mut Self) {
        let mut i: i32 = 0_i32;
        let mut gdikilled: i32 = 0_i32;
        let mut nodkilled: i32 = 0_i32;
        let mut maxval: i32 = 0_i32;
        let mut e1ptr: *const c_void = (unsafe { crate::mix_retrieve(c"E1.SHP".as_ptr()) });
        gdikilled = (*this).GKilled;
        nodkilled = (*this).NKilled;
        maxval = (unsafe { max_1(gdikilled, nodkilled) });
        if !(maxval != 0) {
            maxval = 1;
        }
        if ((gdikilled) > ((318) - (266))) || ((nodkilled) > ((318) - (266))) {
            gdikilled = (((gdikilled) * ((318) - (266))) / (maxval));
            nodkilled = (((nodkilled) * ((318) - (266))) / (maxval));
        }
        maxval = (unsafe { max_1(gdikilled, nodkilled) });
        if !(maxval != 0) {
            maxval = 1;
        }
        let mut r: i32 = ((10) / (2));
        i = 0;
        'loop_: while ((i) < ((10) / (2))) {
            'for_body: {
                (*InfantryMan_52_get_mut())
                    [((i) + (0)) as usize]
                    .xpos = {
                    (*InfantryMan_52_get_mut())
                        [((i) + (r)) as usize]
                        .xpos = (((i) * (10)) + (7));
                    (*InfantryMan_52_get_mut())
                        [((i) + (r)) as usize]
                        .xpos
                };
                (*InfantryMan_52_get_mut())
                    [((i) + (0)) as usize]
                    .ypos = 11;
                (*InfantryMan_52_get_mut())
                    [((i) + (r)) as usize]
                    .ypos = 21;
                (*InfantryMan_52_get_mut())
                    [((i) + (0)) as usize]
                    .shapefile = {
                    (*InfantryMan_52_get_mut())
                        [((i) + (r)) as usize]
                        .shapefile = e1ptr;
                    (*InfantryMan_52_get_mut())
                        [((i) + (r)) as usize]
                        .shapefile
                };
                (*InfantryMan_52_get_mut())
                    [((i) + (0)) as usize]
                    .remap = (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_16))
                    [(PlayerColorType_PCOLOR_RED) as usize]
                    .RemapTable;
                (*InfantryMan_52_get_mut())
                    [((i) + (r)) as usize]
                    .remap = (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_16))
                    [(PlayerColorType_PCOLOR_BLUE) as usize]
                    .RemapTable;
                (*InfantryMan_52_get_mut())
                    [((i) + (0)) as usize]
                    .anim = {
                    (*InfantryMan_52_get_mut())
                        [((i) + (r)) as usize]
                        .anim = 0;
                    (*InfantryMan_52_get_mut())
                        [((i) + (r)) as usize]
                        .anim
                };
                (*InfantryMan_52_get_mut())
                    [((i) + (0)) as usize]
                    .stage = {
                    (*InfantryMan_52_get_mut())
                        [((i) + (r)) as usize]
                        .stage = 0;
                    (*InfantryMan_52_get_mut())
                        [((i) + (r)) as usize]
                        .stage
                };
                (*InfantryMan_52_get_mut())
                    [((i) + (0)) as usize]
                    .delay = {
                    (*InfantryMan_52_get_mut())
                        [((i) + (r)) as usize]
                        .delay = (((unsafe {
                        crate::noncritical_random(
                            &raw const (*crate::noncritical_random_number()),
                        )
                    }) & (31_u64)) as c_char);
                    (*InfantryMan_52_get_mut())
                        [((i) + (r)) as usize]
                        .delay
                };
                (*InfantryMan_52_get_mut())
                    [((i) + (0)) as usize]
                    .Class = {
                    (*InfantryMan_52_get_mut())
                        [((i) + (r)) as usize]
                        .Class =
                        (unsafe { crate::infantry_as_reference(InfantryType_INFANTRY_E1) });
                    (*InfantryMan_52_get_mut())
                        [((i) + (r)) as usize]
                        .Class
                };
            }
            i.postfix_inc();
        }
        (unsafe { Draw_InfantryMen_67() });
        (unsafe {
            crate::rec_blit_1(
                &raw mut (*crate::hid_page()),
                &mut (*crate::seen_page()),
                0,
                0,
                266,
                88,
                ((320) - (266)),
                34,
            )
        });
        (unsafe { Call_Back_Delay_63(40) });
        i = 1;
        'loop_: while ((i) <= (maxval)) {
            'for_body: {
                {
                    let mut index: i32 = 0;
                    'loop__2: while ((index) < (3)) {
                        'for_body_2: {
                            (unsafe { Draw_InfantryMen_67() });
                            (unsafe { Draw_Bar_Graphs_68(i, nodkilled, gdikilled) });
                            (unsafe {
                                crate::rec_blit_1(
                                    &raw mut (*crate::hid_page()),
                                    &mut (*crate::seen_page()),
                                    0,
                                    0,
                                    266,
                                    88,
                                    ((320) - (266)),
                                    34,
                                )
                            });
                            (unsafe {
                                crate::rec_set_font_palette(
                                    ((*_redpal_60_get_mut())
                                        .as_ptr()
                                        as *const c_void),
                                )
                            });
                            (unsafe {
                                let _percent: i32 = (((i) * ((*this).NKilled)) / (maxval));
                                let _max: i32 = (*this).NKilled;
                                ScoreClass::Count_Up_Print(
                                    this,
                                    (c"%d".as_ptr()).cast_mut(),
                                    _percent,
                                    _max,
                                    ((184) + (64)),
                                    ((88) + (2)),
                                )
                            });
                            (unsafe {
                                crate::rec_set_font_palette(
                                    ((*_bluepal_58_get_mut())
                                        .as_ptr()
                                        as *const c_void),
                                )
                            });
                            (unsafe {
                                let _percent: i32 = (((i) * ((*this).GKilled)) / (maxval));
                                let _max: i32 = (*this).GKilled;
                                ScoreClass::Count_Up_Print(
                                    this,
                                    (c"%d".as_ptr()).cast_mut(),
                                    _percent,
                                    _max,
                                    ((184) + (64)),
                                    ((88) + (14)),
                                )
                            });
                            (unsafe { Call_Back_Delay_63(3) });
                        }
                        index.postfix_inc();
                    }
                }
                (unsafe {
                    crate::rec_play_sample(
                        (*Beepy6_53_get_mut()),
                        255,
                        (unsafe {
                            OptionsClass::Normalize_Volume(
                                &raw const (*crate::options()),
                                60,
                            )
                        }),
                    )
                });
            }
            i.postfix_inc();
        }
        (unsafe {
            crate::rec_set_font_palette(
                ((*_redpal_60_get_mut()).as_ptr()
                    as *const c_void),
            )
        });
        (unsafe {
            let _percent: i32 = (*this).NKilled;
            let _max: i32 = (*this).NKilled;
            ScoreClass::Count_Up_Print(
                this,
                (c"%d".as_ptr()).cast_mut(),
                _percent,
                _max,
                ((184) + (64)),
                ((88) + (2)),
            )
        });
        (unsafe {
            crate::rec_set_font_palette(
                ((*_bluepal_58_get_mut()).as_ptr()
                    as *const c_void),
            )
        });
        (unsafe {
            let _percent: i32 = (*this).GKilled;
            let _max: i32 = (*this).GKilled;
            ScoreClass::Count_Up_Print(
                this,
                (c"%d".as_ptr()).cast_mut(),
                _percent,
                _max,
                ((184) + (64)),
                ((88) + (14)),
            )
        });
        let mut k: i32 = 1;
        'loop_: while (k != 0) {
            i = {
                k = 0;
                k
            };
            'loop__3: while ((i) < (10)) {
                'for_body: {
                    if (((*InfantryMan_52_get_mut())
                        [(i) as usize]
                        .anim)
                        >= (DoType_DO_GUN_DEATH as i32))
                    {
                        k = 1;
                    }
                }
                i.postfix_inc();
            }
            if (k != 0) {
                (unsafe { Draw_InfantryMen_67() });
            }
            (unsafe { Draw_Bar_Graphs_68(maxval, nodkilled, gdikilled) });
            (unsafe {
                crate::rec_blit_1(
                    &raw mut (*crate::hid_page()),
                    &mut (*crate::seen_page()),
                    0,
                    0,
                    266,
                    88,
                    ((320) - (266)),
                    34,
                )
            });
            (unsafe { Call_Back_Delay_63(1) });
        }
    }
unsafe fn Show_Credits(this: *mut Self, mut house: i32, mut pal: *const c_char) {
        let mut credobj: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut minval: i32 = 0_i32;
        let mut add: i32 = 0_i32;
        let mut credshape: *const c_void = (unsafe {
            crate::mix_retrieve(
                (*if (house != 0) {
                    (c"CREDSU.SHP".as_ptr() as *const [c_char; 11])
                } else {
                    (c"CREDSA.SHP".as_ptr() as *const [c_char; 11])
                })
                .as_ptr(),
            )
        });
        (unsafe {
            Alloc_Object_57({
                let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
                ScorePrintClass::construct_3(
                    __p,
                    281,
                    (*_credtx_73_get_mut())[(house) as usize],
                    (*_credty_74_get_mut())[(house) as usize],
                    (pal as *const c_void),
                    0,
                );
                __p
            })
        });
        (unsafe { Call_Back_Delay_63(15) });
        credobj = (unsafe {
            Alloc_Object_57({
                let mut __p: *mut ScoreCredsClass = Box::leak(Box::new(std::mem::zeroed()));
                ScoreCredsClass::construct(
                    __p,
                    (*_credsx_69_get_mut())[(house) as usize],
                    (*_credsy_70_get_mut())[(house) as usize],
                    credshape,
                    32,
                    2,
                );
                __p
            })
        });
        minval = (((unsafe {
            crate::house_available_money(
                &raw const (*(*crate::player_ptr())
                    .cast_const()),
            )
        }) / (100_i64)) as i32);
        i = -50_i32;
        let mut __do_while = true;
        'loop_: while __do_while
            || ((i as i64)
                < (unsafe {
                    crate::house_available_money(
                        &raw const (*(*crate::player_ptr())
                        .cast_const()),
                    )
                }))
        {
            __do_while = false;
            add = 5;
            if (((unsafe {
                crate::house_available_money(
                    &raw const (*(*crate::player_ptr())
                        .cast_const()),
                )
            }) - (i as i64))
                > (100_i64))
            {
                add += 15;
            }
            if (((unsafe {
                crate::house_available_money(
                    &raw const (*(*crate::player_ptr())
                        .cast_const()),
                )
            }) - (i as i64))
                > (500_i64))
            {
                add += 30;
            }
            if (((unsafe {
                crate::house_available_money(
                    &raw const (*(*crate::player_ptr())
                        .cast_const()),
                )
            }) - (i as i64))
                > (1000_i64))
            {
                add = ((add as i64)
                    + ((unsafe {
                        crate::house_available_money(
                            &raw const (*(*crate::player_ptr())
                            .cast_const()),
                        )
                    }) / (40_i64))) as i32;
            }
            if ((add) < (minval)) {
                add = minval;
            }
            i += add;
            if ((i) < (0)) {
                i = 0;
            }
            (unsafe { crate::rec_set_font_palette((pal as *const c_void)) });
            (unsafe {
                let _xpos: i32 =
                    (*_credpx_71_get_mut())[(house) as usize];
                let _ypos: i32 =
                    (*_credpy_72_get_mut())[(house) as usize];
                ScoreClass::Count_Up_Print(
                    this,
                    (c"%d".as_ptr()).cast_mut(),
                    i,
                    ((unsafe {
                        crate::house_available_money(
                            &raw const (*(*crate::player_ptr())
                            .cast_const()),
                        )
                    }) as i32),
                    _xpos,
                    _ypos,
                )
            });
            (unsafe { Call_Back_Delay_63(2) });
        }
        {
            let mut __p =
                (*ScoreObjs_47_get_mut())[(credobj) as usize];
            if !__p.is_null() {
                
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*ScoreObjs_47_get_mut())[(credobj) as usize] =
            std::ptr::null_mut();
    }
unsafe fn Print_Minutes(this: *mut Self, mut minutes: i32) {
        let mut str: [c_char; 20] = [(0 as c_char); 20];
        if ((minutes) >= (60)) {
            if (((minutes) / (60)) > (9)) {
                minutes = (((9) * (60)) + (59));
            }
            (unsafe {
                cnc_sprintf(
                    str.as_mut_ptr(),
                    (unsafe { crate::text_string(282) }),
                    Box::new([((minutes) / (60)).into(), ((minutes) % (60)).into()]),
                )
            });
        } else {
            (unsafe {
                cnc_sprintf(
                    str.as_mut_ptr(),
                    (unsafe { crate::text_string(283) }),
                    Box::new([(minutes).into()]),
                )
            });
        }
        (unsafe {
            crate::rec_print_text(
                &raw mut (*crate::seen_page()),
                (str.as_mut_ptr()).cast_const(),
                ((275) * (1)),
                ((9) * (1)),
                0,
                0,
            )
        });
    }
unsafe fn Count_Up_Print(
        this: *mut Self,
        mut str: *mut c_char,
        mut percent: i32,
        mut maxval: i32,
        mut xpos: i32,
        mut ypos: i32,
    ) {
        let mut destbuf: [c_char; 64] = [(0 as c_char); 64];
        (unsafe {
            cnc_sprintf(
                destbuf.as_mut_ptr(),
                (str).cast_const(),
                Box::new([(if ((percent) <= (maxval)) {
                    percent
                } else {
                    maxval
                })
                .into()]),
            )
        });
        (unsafe {
            crate::rec_print_text(
                &raw mut (*crate::seen_page()),
                (destbuf.as_mut_ptr()).cast_const(),
                ((xpos) * (1)),
                ((ypos) * (1)),
                0,
                12,
            )
        });
    }
unsafe fn Input_Name(
        this: *mut Self,
        mut str: *mut c_char,
        mut xpos: i32,
        mut ypos: i32,
        mut pal: *const c_char,
    ) {
        let mut key: i32 = 0;
        let mut ascii: i32 = 0_i32;
        let mut index: i32 = 0;
        let mut keystrok: *const c_void =
            (unsafe { crate::mix_retrieve(c"KEYSTROK.AUD".as_ptr()) });
        (unsafe {
            crate::rec_blit_0(
                &raw mut (*crate::seen_page()),
                &mut (*crate::hid_page()),
            )
        });
        (unsafe {
            let _dest: *mut GraphicViewPortClass = crate::hid_page() as *mut GraphicViewPortClass;
            crate::rec_blit_1(
                &raw mut (*crate::hid_page()),
                _dest,
                0,
                ((100) * (1)),
                0,
                0,
                ((100) * (1)),
                ((100) * (1)),
            )
        });
        let mut __do_while = true;
        'loop_: while __do_while || ((key) != (13)) {
            __do_while = false;
            (unsafe { crate::rec_call_back() });
            (unsafe { Animate_Score_Objs_78() });
            (unsafe { Animate_Cursor_79(index, ypos) });
            if (unsafe {
                crate::kbd_check(
                    &raw mut (*(*crate::keyboard())),
                )
            }) {
                key = ((unsafe {
                    let _key: i32 = (unsafe {
                        crate::kbd_get(
                            &raw mut (*(*crate::keyboard())),
                        )
                    });
                    crate::kbd_to_ascii(
                        &raw mut (*(*crate::keyboard())),
                        _key,
                    )
                }) & (255));
                (unsafe { crate::rec_call_back() });
                if ((index) == ((11) - (2))) {
                    'loop__4: while (unsafe {
                        crate::kbd_check(
                            &raw mut (*(*crate::keyboard())),
                        )
                    }) {
                        (unsafe {
                            crate::kbd_get(
                                &raw mut (*(*crate::keyboard())),
                            )
                        });
                    }
                }
                if ((key) == (8)) && ((index) == ((11) - (2))) {
                    if ((*str.offset((index) as isize)) != 0)
                        && (((*str.offset((index) as isize)) as i32) != (32))
                    {
                        key = 32;
                    }
                }
                if ((key) == (8)) {
                    if (index != 0) {
                        (*str.offset(((index.prefix_dec_deref())) as isize)) = (0 as c_char);
                        let mut xposindex6: i32 = (((xpos) + ((index) * (6))) * (1));
                        (unsafe {
                            let _sx: i32 = xposindex6;
                            let _sy: i32 = (((ypos) - (100)) * (1));
                            let _dx: i32 = xposindex6;
                            let _dy: i32 = ((ypos) * (1));
                            crate::rec_blit_1(
                                &raw mut (*crate::hid_page()),
                                &mut (*crate::seen_page()),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                ((6) * (1)),
                                ((6) * (1)),
                            )
                        });
                        (unsafe {
                            let _dest: *mut GraphicViewPortClass = crate::hid_page() as *mut GraphicViewPortClass;
                            let _sx: i32 = xposindex6;
                            let _sy: i32 = (((ypos) - (100)) * (1));
                            let _dx: i32 = xposindex6;
                            let _dy: i32 = ((ypos) * (1));
                            crate::rec_blit_1(
                                &raw mut (*crate::hid_page()),
                                _dest,
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                ((6) * (1)),
                                ((6) * (1)),
                            )
                        });
                    }
                } else if ((key) != (13)) {
                    ascii = key;
                    if ((ascii) >= (('a' as c_char) as i32))
                        && ((ascii) <= (('z' as c_char) as i32))
                    {
                        ascii -= ((('a' as c_char) as i32) - (('A' as c_char) as i32));
                    }
                    if (((ascii) >= (('!' as c_char) as i32)) && ((ascii) <= (126)))
                        || ((ascii) == ((' ' as c_char) as i32))
                    {
                        (unsafe {
                            let _sx: i32 = (((xpos) + ((index) * (6))) * (1));
                            let _sy: i32 = (((ypos) - (100)) * (1));
                            let _dx: i32 = (((xpos) + ((index) * (6))) * (1));
                            let _dy: i32 = ((ypos) * (1));
                            crate::rec_blit_1(
                                &raw mut (*crate::hid_page()),
                                &mut (*crate::seen_page()),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                ((6) * (1)),
                                ((6) * (1)),
                            )
                        });
                        (unsafe {
                            let _dest: *mut GraphicViewPortClass = crate::hid_page() as *mut GraphicViewPortClass;
                            let _sx: i32 = (((xpos) + ((index) * (6))) * (1));
                            let _sy: i32 = (((ypos) - (100)) * (1));
                            let _dx: i32 = (((xpos) + ((index) * (6))) * (1));
                            let _dy: i32 = ((ypos) * (1));
                            crate::rec_blit_1(
                                &raw mut (*crate::hid_page()),
                                _dest,
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                ((6) * (1)),
                                ((6) * (1)),
                            )
                        });
                        (*str.offset((index) as isize)) = (ascii as c_char);
                        (*str.offset(((index) + (1)) as isize)) = (0 as c_char);
                        let mut objindex: i32 = 0_i32;
                        (unsafe {
                            crate::rec_play_sample(
                                keystrok,
                                255,
                                (unsafe {
                                    OptionsClass::Normalize_Volume(
                                        &raw const (*crate::options()),
                                        105,
                                    )
                                }),
                            )
                        });
                        objindex = (unsafe {
                            Alloc_Object_57({
                                let mut __p: *mut ScoreScaleClass =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                ScoreScaleClass::construct(
                                    __p,
                                    (str.offset((index) as isize) as *const c_void),
                                    ((xpos) + ((index) * (6))),
                                    ypos,
                                    pal,
                                );
                                __p
                            })
                        });
                        'loop__5: while !((*ScoreObjs_47_get_mut())[(objindex) as usize])
                            .is_null()
                        {
                            (unsafe { Call_Back_Delay_63(1) });
                        }
                        if ((index) < ((11) - (2))) {
                            index.postfix_inc();
                        }
                    }
                }
            }
        }
        }
pub unsafe fn Init(this: *mut Self) {
        (*this).Score = 0;
        (*this).NKilled = 0;
        (*this).GKilled = 0;
        (*this).CKilled = 0;
        (*this).NBKilled = 0;
        (*this).GBKilled = 0;
        (*this).CBKilled = 0;
        (*this).NHarvested = 0;
        (*this).GHarvested = 0;
        (*this).CHarvested = 0;
        (*this).ElapsedTime = 0_u64;
        (unsafe {
            TTimerClass_SystemTimerClass_::operator_assign_8(&raw mut (*this).RealTime, 0_i64)
        });
        (*this).ChangingGun = std::ptr::null_mut();
    }
}
impl Default for ScoreClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScoreClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct ScoreAnimClass {
    pub XPos: i32,
    pub YPos: i32,
    pub Timer: CDTimerClass_SystemTimerClass_,
    pub DataPtr: *const c_void,
    pub CNC_Kind: i32,
}
impl ScoreAnimClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut data: *const c_void,
    ) {
        (&raw mut (*this).XPos).write(0_i32);
        (&raw mut (*this).YPos).write(0_i32);
        
        (&raw mut (*this).DataPtr).write(std::ptr::null());
        (&raw mut (*this).CNC_Kind).write(0_i32);
        (*this).XPos = ((x) * (1));
        (*this).YPos = ((y) * (1));
        (unsafe {
            CDTimerClass_SystemTimerClass_::operator_assign_8(&raw mut (*this).Timer, 0_i64)
        });
        (*this).DataPtr = data;
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct ScoreCredsClass {
    pub XPos: i32,
    pub YPos: i32,
    pub Timer: CDTimerClass_SystemTimerClass_,
    pub DataPtr: *const c_void,
    pub CNC_Kind: i32,

    pub Stage: i32,
    pub MaxStage: i32,
    pub TimerReset: i32,
    pub CashTurn: *const c_void,
    pub Clock1: *const c_void,
}
impl ScoreCredsClass {
pub unsafe fn construct(
        this: *mut Self,
        mut xpos: i32,
        mut ypos: i32,
        mut data: *const c_void,
        mut maxval: i32,
        mut xtimer: i32,
    ) {
        ScoreAnimClass::construct(this as *mut ScoreAnimClass, xpos, ypos, data);
        (*this).CNC_Kind = 2;
        (&raw mut (*this).Stage).write(0_i32);
        (&raw mut (*this).MaxStage).write(0_i32);
        (&raw mut (*this).TimerReset).write(0_i32);
        (&raw mut (*this).CashTurn).write(std::ptr::null());
        (&raw mut (*this).Clock1).write(std::ptr::null());
        (*this).Stage = 0;
        (*this).MaxStage = maxval;
        (*this).TimerReset = xtimer;
        (*this).Clock1 = (unsafe { crate::mix_retrieve(c"CLOCK1.AUD".as_ptr()) });
        (*this).CashTurn = (unsafe { crate::mix_retrieve(c"CASHTURN.AUD".as_ptr()) });
    }
unsafe fn Update(&mut self) {
        let mut oldpage: *mut GraphicBufferClass = std::ptr::null_mut();
        if !((unsafe { CDTimerClass_SystemTimerClass_::to_i64(&raw const self.Timer) }) != 0) {
            (unsafe {
                let _value: i64 = (self.TimerReset as i64);
                CDTimerClass_SystemTimerClass_::operator_assign_8(&raw mut self.Timer, _value)
            });
            if (self.Stage.prefix_inc_deref() >= (self.MaxStage)) {
                self.Stage = 0;
            }
            oldpage = (*crate::logic_page());
            (unsafe {
                crate::rec_set_logic_page(
                    &mut (*crate::seen_buff()),
                )
            });
            (unsafe {
                crate::rec_play_sample(
                    self.Clock1,
                    255,
                    (unsafe {
                        OptionsClass::Normalize_Volume(
                            &raw const (*crate::options()),
                            50,
                        )
                    }),
                )
            });
            (unsafe {
                let _shapefile: *const c_void = self.DataPtr;
                let _shapenum: i32 = self.Stage;
                let _x: i32 = self.XPos;
                let _y: i32 = self.YPos;
                crate::rec_draw_shape(
                    _shapefile,
                    _shapenum,
                    _x,
                    _y,
                    0,
                    16,
                    std::ptr::null(),
                    std::ptr::null(),
                )
            });
            (unsafe { crate::rec_set_logic_page(oldpage) });
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct ScoreTimeClass {
    pub XPos: i32,
    pub YPos: i32,
    pub Timer: CDTimerClass_SystemTimerClass_,
    pub DataPtr: *const c_void,
    pub CNC_Kind: i32,

    pub Stage: i32,
    pub MaxStage: i32,
    pub TimerReset: i32,
}
impl ScoreTimeClass {
pub unsafe fn construct(
        this: *mut Self,
        mut xpos: i32,
        mut ypos: i32,
        mut data: *const c_void,
        mut maxval: i32,
        mut xtimer: i32,
    ) {
        ScoreAnimClass::construct(this as *mut ScoreAnimClass, xpos, ypos, data);
        (*this).CNC_Kind = 1;
        (&raw mut (*this).Stage).write(0_i32);
        (&raw mut (*this).MaxStage).write(0_i32);
        (&raw mut (*this).TimerReset).write(0_i32);
        (*this).Stage = 0;
        (*this).MaxStage = maxval;
        (*this).TimerReset = xtimer;
    }
unsafe fn Update(&mut self) {
        let mut oldpage: *mut GraphicBufferClass = std::ptr::null_mut();
        if !((unsafe { CDTimerClass_SystemTimerClass_::to_i64(&raw const self.Timer) }) != 0) {
            (unsafe {
                let _value: i64 = (self.TimerReset as i64);
                CDTimerClass_SystemTimerClass_::operator_assign_8(&raw mut self.Timer, _value)
            });
            if (self.Stage.prefix_inc_deref() >= (self.MaxStage)) {
                self.Stage = 0;
            }
            oldpage = (*crate::logic_page());
            (unsafe {
                crate::rec_set_logic_page(
                    &mut (*crate::seen_buff()),
                )
            });
            (unsafe {
                let _shapefile: *const c_void = self.DataPtr;
                let _shapenum: i32 = self.Stage;
                let _x: i32 = self.XPos;
                let _y: i32 = self.YPos;
                crate::rec_draw_shape(
                    _shapefile,
                    _shapenum,
                    _x,
                    _y,
                    0,
                    16,
                    std::ptr::null(),
                    std::ptr::null(),
                )
            });
            (unsafe { crate::rec_set_logic_page(oldpage) });
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct ScorePrintClass {
    pub XPos: i32,
    pub YPos: i32,
    pub Timer: CDTimerClass_SystemTimerClass_,
    pub DataPtr: *const c_void,
    pub CNC_Kind: i32,

    pub Background: i32,
    pub Stage: i32,
    pub PrimaryPalette: *const c_void,
}
impl ScorePrintClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut string: *const c_void,
        mut xpos: i32,
        mut ypos: i32,
        mut palette: *const c_void,
        mut background: i32,
    ) {
        ScoreAnimClass::construct(this as *mut ScoreAnimClass, xpos, ypos, string);
        (*this).CNC_Kind = 3;
        (&raw mut (*this).Background).write(0_i32);
        (&raw mut (*this).Stage).write(0_i32);
        (&raw mut (*this).PrimaryPalette).write(std::ptr::null());
        (*this).Background = background;
        (*this).PrimaryPalette = palette;
        (*this).Stage = 0;
    }
pub unsafe fn construct_3(
        this: *mut Self,
        mut string: i32,
        mut xpos: i32,
        mut ypos: i32,
        mut palette: *const c_void,
        mut background: i32,
    ) {
        ScoreAnimClass::construct(this as *mut ScoreAnimClass, xpos, ypos, crate::text_string(string) as *const c_void);
        (*this).CNC_Kind = 3;
        (&raw mut (*this).Background).write(0_i32);
        (&raw mut (*this).Stage).write(0_i32);
        (&raw mut (*this).PrimaryPalette).write(std::ptr::null());
        (*this).Background = background;
        (*this).PrimaryPalette = palette;
        (*this).Stage = 0;
    }
unsafe fn Update(&mut self) {
        if (self.Stage != 0)
            && (((*(self.DataPtr as *mut c_char).offset(((self.Stage) - (1)) as isize))
                as i32)
                == (0))
        {
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (8)) {
                    'for_body: {
                        if (((*ScoreObjs_47_get_mut())
                            [(i) as usize])
                            == (self as *mut ScorePrintClass as *mut ScoreAnimClass))
                        {
                            (*ScoreObjs_47_get_mut())
                                [(i) as usize] = std::ptr::null_mut();
                        }
                    }
                    i.postfix_inc();
                }
            }
            {
                let mut __p = (self as *mut ScorePrintClass);
                if !__p.is_null() {
                    
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            return;
        }
        if !((unsafe { CDTimerClass_SystemTimerClass_::to_i64(&raw const self.Timer) }) != 0) {
            (unsafe {
                CDTimerClass_SystemTimerClass_::operator_assign_8(&raw mut self.Timer, 1_i64)
            });
            let pos: i32 = ((self.XPos) + ((self.Stage) * ((6) * (1))));
            if (self.Stage != 0) {
                (unsafe { crate::rec_set_font_palette(self.PrimaryPalette) });
                (*localstr_45_get_mut())[(0) as usize] =
                    (*(self.DataPtr as *mut c_char).offset(((self.Stage) - (1)) as isize));
                (unsafe {
                    crate::rec_print_text(
                        &raw mut (*crate::hid_page()),
                        ((*localstr_45_get_mut())
                            .as_mut_ptr())
                        .cast_const(),
                        ((pos) - ((6) * (1))),
                        self.YPos,
                        0,
                        0,
                    )
                });
                (unsafe {
                    let _sx: i32 = ((pos) - ((6) * (1)));
                    let _sy: i32 = ((self.YPos) - ((1) * (1)));
                    let _dx: i32 = ((pos) - ((6) * (1)));
                    let _dy: i32 = ((self.YPos) - ((1) * (1)));
                    crate::rec_blit_1(
                        &raw mut (*crate::hid_page()),
                        &mut (*crate::seen_page()),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        ((7) * (1)),
                        ((8) * (1)),
                    )
                });
            }
            if ((*(self.DataPtr as *mut c_char).offset((self.Stage) as isize)) != 0) {
                (*localstr_45_get_mut())[(0) as usize] =
                    (*(self.DataPtr as *mut c_char).offset((self.Stage) as isize));
                (unsafe {
                    crate::rec_set_font_palette(
                        ((*_whitepal_46_get_mut()).as_mut_ptr()
                            as *const c_void),
                    )
                });
                (unsafe {
                    crate::rec_print_text(
                        &raw mut (*crate::seen_page()),
                        ((*localstr_45_get_mut())
                            .as_mut_ptr())
                        .cast_const(),
                        pos,
                        ((self.YPos) - (1)),
                        0,
                        0,
                    )
                });
                (unsafe {
                    crate::rec_print_text(
                        &raw mut (*crate::seen_page()),
                        ((*localstr_45_get_mut())
                            .as_mut_ptr())
                        .cast_const(),
                        pos,
                        ((self.YPos) + (1)),
                        0,
                        0,
                    )
                });
                (unsafe {
                    crate::rec_print_text(
                        &raw mut (*crate::seen_page()),
                        ((*localstr_45_get_mut())
                            .as_mut_ptr())
                        .cast_const(),
                        ((pos) + (1)),
                        self.YPos,
                        0,
                        0,
                    )
                });
            }
            self.Stage.postfix_inc();
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct localstr_45_SyncCell<T>(T);
impl<T> std::ops::Deref for localstr_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for localstr_45_SyncCell<T> {}
unsafe impl<T> Send for localstr_45_SyncCell<T> {}

unsafe fn __static_init_localstr_45() -> localstr_45_SyncCell<[c_char; 2]> {
    localstr_45_SyncCell(unsafe {  [(0 as c_char), (0 as c_char)] 
    })
}

/// The static, initialised exactly once.
pub static localstr_45: std::sync::OnceLock<localstr_45_SyncCell<[c_char; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn localstr_45_get() -> &'static [c_char; 2] {
    &localstr_45.get_or_init(|| unsafe { __static_init_localstr_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn localstr_45_get_mut() -> &'static mut [c_char; 2] {
    let cell = localstr_45.get_or_init(|| unsafe { __static_init_localstr_45() });
    &mut (*(cell as *const localstr_45_SyncCell<[c_char; 2]> as *mut localstr_45_SyncCell<[c_char; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _whitepal_46_SyncCell<T>(T);
impl<T> std::ops::Deref for _whitepal_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _whitepal_46_SyncCell<T> {}
unsafe impl<T> Send for _whitepal_46_SyncCell<T> {}

unsafe fn __static_init__whitepal_46() -> _whitepal_46_SyncCell<[c_char; 16]> {
    _whitepal_46_SyncCell(unsafe { 
        [
            (15 as c_char),
            (15 as c_char),
            (15 as c_char),
            (15 as c_char),
            (15 as c_char),
            (15 as c_char),
            (15 as c_char),
            (15 as c_char),
            (15 as c_char),
            (15 as c_char),
            (15 as c_char),
            (15 as c_char),
            (15 as c_char),
            (15 as c_char),
            (15 as c_char),
            (15 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _whitepal_46: std::sync::OnceLock<_whitepal_46_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _whitepal_46_get() -> &'static [c_char; 16] {
    &_whitepal_46.get_or_init(|| unsafe { __static_init__whitepal_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _whitepal_46_get_mut() -> &'static mut [c_char; 16] {
    let cell = _whitepal_46.get_or_init(|| unsafe { __static_init__whitepal_46() });
    &mut (*(cell as *const _whitepal_46_SyncCell<[c_char; 16]> as *mut _whitepal_46_SyncCell<[c_char; 16]>)).0
}
#[repr(C)]
#[derive(Clone)]
pub struct ScoreScaleClass {
    pub XPos: i32,
    pub YPos: i32,
    pub Timer: CDTimerClass_SystemTimerClass_,
    pub DataPtr: *const c_void,
    pub CNC_Kind: i32,

    pub Stage: i32,
    pub Palette: *const c_char,
}
impl ScoreScaleClass {
pub unsafe fn construct(
        this: *mut Self,
        mut string: *const c_void,
        mut xpos: i32,
        mut ypos: i32,
        mut palette: *const c_char,
    ) {
        ScoreAnimClass::construct(this as *mut ScoreAnimClass, xpos, ypos, string);
        (*this).CNC_Kind = 4;
        (&raw mut (*this).Stage).write(0_i32);
        (&raw mut (*this).Palette).write(std::ptr::null());
        (*this).Palette = (&(*palette.offset((0) as isize)) as *const c_char);
        (*this).Stage = 5;
    }
unsafe fn Update(&mut self) {
        if !((unsafe { CDTimerClass_SystemTimerClass_::to_i64(&raw const self.Timer) }) != 0) {
            (unsafe {
                CDTimerClass_SystemTimerClass_::operator_assign_8(&raw mut self.Timer, 1_i64)
            });
            if ((self.Stage) != (5)) {
                let destx: i32 = (((*_destx_49_get_mut())
                    [((self.Stage) + (1)) as usize])
                    * (1));
                let destw: i32 = (((*_destw_50_get_mut())
                    [((self.Stage) + (1)) as usize])
                    * (1));
                (unsafe {
                    let _sx: i32 = destx;
                    let _sy: i32 = self.YPos;
                    let _dx: i32 = destx;
                    let _dy: i32 = self.YPos;
                    let _w: i32 = if (((destx) + (destw)) <= ((320) * (1))) {
                        destw
                    } else {
                        (((320) * (1)) - (destx))
                    };
                    let _h: i32 = if (((self.YPos) + (destw)) <= ((200) * (1))) {
                        destw
                    } else {
                        (((200) * (1)) - (self.YPos))
                    };
                    crate::rec_blit_1(
                        &raw mut (*crate::hid_page()),
                        &mut (*crate::seen_page()),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        _w,
                        _h,
                    )
                });
            }
            if (self.Stage != 0) {
                (unsafe { crate::rec_set_font_palette((self.Palette as *const c_void)) });
                (unsafe {
                    crate::rec_fill_rect(
                        &raw mut (*crate::hid_page()),
                        0,
                        0,
                        ((7) * (1)),
                        ((7) * (1)),
                        0_u8,
                    )
                });
                (unsafe {
                    crate::rec_print_text(
                        &raw mut (*crate::hid_page()),
                        (self.DataPtr as *mut c_char).cast_const(),
                        0,
                        0,
                        0,
                        0,
                    )
                });
                (unsafe {
                    let _dst_x: i32 =
                        (((*_destx_49_get_mut())
                            [(self.Stage) as usize])
                            * (1));
                    let _dst_y: i32 = self.YPos;
                    let _dst_w: i32 =
                        (((*_destw_50_get_mut())
                            [(self.Stage) as usize])
                            * (1));
                    let _dst_h: i32 =
                        (((*_destw_50_get_mut())
                            [(self.Stage) as usize])
                            * (1));
                    crate::rec_scale(
                        &raw mut (*crate::hid_page()),
                        &mut (*crate::seen_page()),
                        0,
                        0,
                        _dst_x,
                        _dst_y,
                        ((5) * (1)),
                        ((6) * (1)),
                        _dst_w,
                        _dst_h,
                        true,
                    )
                });
                self.Stage.postfix_dec();
            } else {
                (unsafe { crate::rec_set_font_palette((self.Palette as *const c_void)) });
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < (8)) {
                        'for_body: {
                            if (((*ScoreObjs_47_get_mut())
                                [(i) as usize])
                                == (self as *mut ScoreScaleClass as *mut ScoreAnimClass))
                            {
                                (*ScoreObjs_47_get_mut())
                                    [(i) as usize] = std::ptr::null_mut();
                            }
                        }
                        i.postfix_inc();
                    }
                }
                (unsafe {
                    let _string: *const c_char =
                        (self.DataPtr as *mut c_char).cast_const();
                    let _x: i32 = self.XPos;
                    let _y: i32 = self.YPos;
                    crate::rec_print_text(
                        &raw mut (*crate::hid_page()),
                        _string,
                        _x,
                        _y,
                        0,
                        0,
                    )
                });
                (unsafe {
                    let _sx: i32 = self.XPos;
                    let _sy: i32 = self.YPos;
                    let _dx: i32 = self.XPos;
                    let _dy: i32 = self.YPos;
                    crate::rec_blit_1(
                        &raw mut (*crate::hid_page()),
                        &mut (*crate::seen_page()),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        ((6) * (1)),
                        ((6) * (1)),
                    )
                });
                {
                    let mut __p = (self as *mut ScoreScaleClass);
                    if !__p.is_null() {
                        
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                return;
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _destx_49_SyncCell<T>(T);
impl<T> std::ops::Deref for _destx_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _destx_49_SyncCell<T> {}
unsafe impl<T> Send for _destx_49_SyncCell<T> {}

unsafe fn __static_init__destx_49() -> _destx_49_SyncCell<[i32; 6]> {
    _destx_49_SyncCell(unsafe {  [0, 80, 107, 134, 180, 228] 
    })
}

/// The static, initialised exactly once.
pub static _destx_49: std::sync::OnceLock<_destx_49_SyncCell<[i32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _destx_49_get() -> &'static [i32; 6] {
    &_destx_49.get_or_init(|| unsafe { __static_init__destx_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _destx_49_get_mut() -> &'static mut [i32; 6] {
    let cell = _destx_49.get_or_init(|| unsafe { __static_init__destx_49() });
    &mut (*(cell as *const _destx_49_SyncCell<[i32; 6]> as *mut _destx_49_SyncCell<[i32; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _destw_50_SyncCell<T>(T);
impl<T> std::ops::Deref for _destw_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _destw_50_SyncCell<T> {}
unsafe impl<T> Send for _destw_50_SyncCell<T> {}

unsafe fn __static_init__destw_50() -> _destw_50_SyncCell<[i32; 6]> {
    _destw_50_SyncCell(unsafe {  [6, 20, 30, 40, 60, 80] 
    })
}

/// The static, initialised exactly once.
pub static _destw_50: std::sync::OnceLock<_destw_50_SyncCell<[i32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _destw_50_get() -> &'static [i32; 6] {
    &_destw_50.get_or_init(|| unsafe { __static_init__destw_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _destw_50_get_mut() -> &'static mut [i32; 6] {
    let cell = _destw_50.get_or_init(|| unsafe { __static_init__destw_50() });
    &mut (*(cell as *const _destw_50_SyncCell<[i32; 6]> as *mut _destw_50_SyncCell<[i32; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PseudoSeenBuff_51_SyncCell<T>(T);
impl<T> std::ops::Deref for PseudoSeenBuff_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PseudoSeenBuff_51_SyncCell<T> {}
unsafe impl<T> Send for PseudoSeenBuff_51_SyncCell<T> {}

unsafe fn __static_init_PseudoSeenBuff_51() -> PseudoSeenBuff_51_SyncCell<*mut GraphicBufferClass> {
    PseudoSeenBuff_51_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static PseudoSeenBuff_51: std::sync::OnceLock<PseudoSeenBuff_51_SyncCell<*mut GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PseudoSeenBuff_51_get() -> &'static *mut GraphicBufferClass {
    &PseudoSeenBuff_51.get_or_init(|| unsafe { __static_init_PseudoSeenBuff_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PseudoSeenBuff_51_get_mut() -> &'static mut *mut GraphicBufferClass {
    let cell = PseudoSeenBuff_51.get_or_init(|| unsafe { __static_init_PseudoSeenBuff_51() });
    &mut (*(cell as *const PseudoSeenBuff_51_SyncCell<*mut GraphicBufferClass> as *mut PseudoSeenBuff_51_SyncCell<*mut GraphicBufferClass>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryAnim {
    pub xpos: i32,
    pub ypos: i32,
    pub shapefile: *const c_void,
    pub remap: *const c_void,
    pub anim: i32,
    pub stage: i32,
    pub delay: c_char,
    pub Class: *const InfantryTypeClass,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InfantryMan_52_SyncCell<T>(T);
impl<T> std::ops::Deref for InfantryMan_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InfantryMan_52_SyncCell<T> {}
unsafe impl<T> Send for InfantryMan_52_SyncCell<T> {}

unsafe fn __static_init_InfantryMan_52() -> InfantryMan_52_SyncCell<[InfantryAnim; 10]> {
    InfantryMan_52_SyncCell(unsafe {  [<InfantryAnim>::default(); 10] 
    })
}

/// The static, initialised exactly once.
pub static InfantryMan_52: std::sync::OnceLock<InfantryMan_52_SyncCell<[InfantryAnim; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InfantryMan_52_get() -> &'static [InfantryAnim; 10] {
    &InfantryMan_52.get_or_init(|| unsafe { __static_init_InfantryMan_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InfantryMan_52_get_mut() -> &'static mut [InfantryAnim; 10] {
    let cell = InfantryMan_52.get_or_init(|| unsafe { __static_init_InfantryMan_52() });
    &mut (*(cell as *const InfantryMan_52_SyncCell<[InfantryAnim; 10]> as *mut InfantryMan_52_SyncCell<[InfantryAnim; 10]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Beepy6_53_SyncCell<T>(T);
impl<T> std::ops::Deref for Beepy6_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Beepy6_53_SyncCell<T> {}
unsafe impl<T> Send for Beepy6_53_SyncCell<T> {}

unsafe fn __static_init_Beepy6_53() -> Beepy6_53_SyncCell<*const c_void> {
    Beepy6_53_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Beepy6_53: std::sync::OnceLock<Beepy6_53_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Beepy6_53_get() -> &'static *const c_void {
    &Beepy6_53.get_or_init(|| unsafe { __static_init_Beepy6_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Beepy6_53_get_mut() -> &'static mut *const c_void {
    let cell = Beepy6_53.get_or_init(|| unsafe { __static_init_Beepy6_53() });
    &mut (*(cell as *const Beepy6_53_SyncCell<*const c_void> as *mut Beepy6_53_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ControlQ_54_SyncCell<T>(T);
impl<T> std::ops::Deref for ControlQ_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ControlQ_54_SyncCell<T> {}
unsafe impl<T> Send for ControlQ_54_SyncCell<T> {}

unsafe fn __static_init_ControlQ_54() -> ControlQ_54_SyncCell<i32> {
    ControlQ_54_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static ControlQ_54: std::sync::OnceLock<ControlQ_54_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ControlQ_54_get() -> &'static i32 {
    &ControlQ_54.get_or_init(|| unsafe { __static_init_ControlQ_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ControlQ_54_get_mut() -> &'static mut i32 {
    let cell = ControlQ_54.get_or_init(|| unsafe { __static_init_ControlQ_54() });
    &mut (*(cell as *const ControlQ_54_SyncCell<i32> as *mut ControlQ_54_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StillUpdating_55_SyncCell<T>(T);
impl<T> std::ops::Deref for StillUpdating_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StillUpdating_55_SyncCell<T> {}
unsafe impl<T> Send for StillUpdating_55_SyncCell<T> {}

unsafe fn __static_init_StillUpdating_55() -> StillUpdating_55_SyncCell<bool> {
    StillUpdating_55_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static StillUpdating_55: std::sync::OnceLock<StillUpdating_55_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StillUpdating_55_get() -> &'static bool {
    &StillUpdating_55.get_or_init(|| unsafe { __static_init_StillUpdating_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StillUpdating_55_get_mut() -> &'static mut bool {
    let cell = StillUpdating_55.get_or_init(|| unsafe { __static_init_StillUpdating_55() });
    &mut (*(cell as *const StillUpdating_55_SyncCell<bool> as *mut StillUpdating_55_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScreenNames_56_SyncCell<T>(T);
impl<T> std::ops::Deref for ScreenNames_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScreenNames_56_SyncCell<T> {}
unsafe impl<T> Send for ScreenNames_56_SyncCell<T> {}

unsafe fn __static_init_ScreenNames_56() -> ScreenNames_56_SyncCell<[*mut c_char; 2]> {
    ScreenNames_56_SyncCell(unsafe { 
        [
            (c"ALI-TRAN.WSA".as_ptr()).cast_mut(),
            (c"SOV-TRAN.WSA".as_ptr()).cast_mut(),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static ScreenNames_56: std::sync::OnceLock<ScreenNames_56_SyncCell<[*mut c_char; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScreenNames_56_get() -> &'static [*mut c_char; 2] {
    &ScreenNames_56.get_or_init(|| unsafe { __static_init_ScreenNames_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScreenNames_56_get_mut() -> &'static mut [*mut c_char; 2] {
    let cell = ScreenNames_56.get_or_init(|| unsafe { __static_init_ScreenNames_56() });
    &mut (*(cell as *const ScreenNames_56_SyncCell<[*mut c_char; 2]> as *mut ScreenNames_56_SyncCell<[*mut c_char; 2]>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Fame {
    pub name: [c_char; 11],
    pub score: i32,
    pub level: i32,
    pub side: i32,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScoreObjs_47_SyncCell<T>(T);
impl<T> std::ops::Deref for ScoreObjs_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScoreObjs_47_SyncCell<T> {}
unsafe impl<T> Send for ScoreObjs_47_SyncCell<T> {}

unsafe fn __static_init_ScoreObjs_47() -> ScoreObjs_47_SyncCell<[*mut ScoreAnimClass; 8]> {
    ScoreObjs_47_SyncCell(unsafe {  [std::ptr::null_mut(); 8] 
    })
}

/// The static, initialised exactly once.
pub static ScoreObjs_47: std::sync::OnceLock<ScoreObjs_47_SyncCell<[*mut ScoreAnimClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScoreObjs_47_get() -> &'static [*mut ScoreAnimClass; 8] {
    &ScoreObjs_47.get_or_init(|| unsafe { __static_init_ScoreObjs_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScoreObjs_47_get_mut() -> &'static mut [*mut ScoreAnimClass; 8] {
    let cell = ScoreObjs_47.get_or_init(|| unsafe { __static_init_ScoreObjs_47() });
    &mut (*(cell as *const ScoreObjs_47_SyncCell<[*mut ScoreAnimClass; 8]> as *mut ScoreObjs_47_SyncCell<[*mut ScoreAnimClass; 8]>)).0
}
pub unsafe fn Alloc_Object_57<T>(mut obj: *mut T) -> i32 {
    let mut i: i32 = 0_i32;
    let mut ret: i32 = 0_i32;
    i = {
        ret = 0;
        ret
    };
    'loop_: while ((i) < (8)) {
        'for_body: {
            if !(!((*ScoreObjs_47_get_mut())[(i) as usize])
                .is_null())
            {
                (*ScoreObjs_47_get_mut())[(i) as usize] = obj.cast::<ScoreAnimClass>();
                ret = i;
                break 'loop_;
            }
        }
        i.postfix_inc();
    }
    return (ret);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _bluepal_58_SyncCell<T>(T);
impl<T> std::ops::Deref for _bluepal_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _bluepal_58_SyncCell<T> {}
unsafe impl<T> Send for _bluepal_58_SyncCell<T> {}

unsafe fn __static_init__bluepal_58() -> _bluepal_58_SyncCell<[u8; 16]> {
    _bluepal_58_SyncCell(unsafe { 
    [
        192_u8, 193_u8, 193_u8, 195_u8, 194_u8, 197_u8, 195_u8, 199_u8, 196_u8, 201_u8, 202_u8,
        203_u8, 204_u8, 205_u8, 192_u8, 207_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static _bluepal_58: std::sync::OnceLock<_bluepal_58_SyncCell<[u8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _bluepal_58_get() -> &'static [u8; 16] {
    &_bluepal_58.get_or_init(|| unsafe { __static_init__bluepal_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _bluepal_58_get_mut() -> &'static mut [u8; 16] {
    let cell = _bluepal_58.get_or_init(|| unsafe { __static_init__bluepal_58() });
    &mut (*(cell as *const _bluepal_58_SyncCell<[u8; 16]> as *mut _bluepal_58_SyncCell<[u8; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _greenpal_59_SyncCell<T>(T);
impl<T> std::ops::Deref for _greenpal_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _greenpal_59_SyncCell<T> {}
unsafe impl<T> Send for _greenpal_59_SyncCell<T> {}

unsafe fn __static_init__greenpal_59() -> _greenpal_59_SyncCell<[u8; 16]> {
    _greenpal_59_SyncCell(unsafe { 
    [
        112_u8, 113_u8, 124_u8, 115_u8, 125_u8, 117_u8, 126_u8, 119_u8, 127_u8, 121_u8, 122_u8,
        123_u8, 124_u8, 125_u8, 124_u8, 127_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static _greenpal_59: std::sync::OnceLock<_greenpal_59_SyncCell<[u8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _greenpal_59_get() -> &'static [u8; 16] {
    &_greenpal_59.get_or_init(|| unsafe { __static_init__greenpal_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _greenpal_59_get_mut() -> &'static mut [u8; 16] {
    let cell = _greenpal_59.get_or_init(|| unsafe { __static_init__greenpal_59() });
    &mut (*(cell as *const _greenpal_59_SyncCell<[u8; 16]> as *mut _greenpal_59_SyncCell<[u8; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _redpal_60_SyncCell<T>(T);
impl<T> std::ops::Deref for _redpal_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _redpal_60_SyncCell<T> {}
unsafe impl<T> Send for _redpal_60_SyncCell<T> {}

unsafe fn __static_init__redpal_60() -> _redpal_60_SyncCell<[u8; 16]> {
    _redpal_60_SyncCell(unsafe { 
    [
        208_u8, 209_u8, 215_u8, 211_u8, 217_u8, 213_u8, 218_u8, 215_u8, 219_u8, 217_u8, 218_u8,
        219_u8, 220_u8, 221_u8, 214_u8, 223_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static _redpal_60: std::sync::OnceLock<_redpal_60_SyncCell<[u8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _redpal_60_get() -> &'static [u8; 16] {
    &_redpal_60.get_or_init(|| unsafe { __static_init__redpal_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _redpal_60_get_mut() -> &'static mut [u8; 16] {
    let cell = _redpal_60.get_or_init(|| unsafe { __static_init__redpal_60() });
    &mut (*(cell as *const _redpal_60_SyncCell<[u8; 16]> as *mut _redpal_60_SyncCell<[u8; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _yellowpal_61_SyncCell<T>(T);
impl<T> std::ops::Deref for _yellowpal_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _yellowpal_61_SyncCell<T> {}
unsafe impl<T> Send for _yellowpal_61_SyncCell<T> {}

unsafe fn __static_init__yellowpal_61() -> _yellowpal_61_SyncCell<[u8; 16]> {
    _yellowpal_61_SyncCell(unsafe { 
    [
        0_u8, 0_u8, 236_u8, 0_u8, 235_u8, 0_u8, 234_u8, 0_u8, 233_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        237_u8, 0_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static _yellowpal_61: std::sync::OnceLock<_yellowpal_61_SyncCell<[u8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _yellowpal_61_get() -> &'static [u8; 16] {
    &_yellowpal_61.get_or_init(|| unsafe { __static_init__yellowpal_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _yellowpal_61_get_mut() -> &'static mut [u8; 16] {
    let cell = _yellowpal_61.get_or_init(|| unsafe { __static_init__yellowpal_61() });
    &mut (*(cell as *const _yellowpal_61_SyncCell<[u8; 16]> as *mut _yellowpal_61_SyncCell<[u8; 16]>)).0
}

pub unsafe fn Cycle_Wait_Click_62(mut cycle: bool) {
    let mut counter: i32 = 0;
    let mut minclicks: i32 = 20;
    let mut timingtime: u64 = (unsafe {
        TimerClass::to_u64(&raw mut (*crate::tick_count()))
    });
    (unsafe {
        crate::kbd_clear(
            &raw mut (*(*crate::keyboard())),
        )
    });
    'loop_: while (minclicks != 0)
        || ((!(unsafe {
            crate::kbd_check(
                &raw mut (*(*crate::keyboard())),
            )
        })) && (!((*ControlQ_54_get_mut()) != 0)))
    {
        (unsafe { Call_Back_Delay_63(1) });
        if (minclicks != 0) {
            minclicks.postfix_dec();
            (unsafe {
                crate::kbd_clear(
                    &raw mut (*(*crate::keyboard())),
                )
            });
        }
        if cycle {
            counter = (((counter.prefix_inc_deref())) & (7));
            if ((counter) == (0))
                && ((*crate::options()).IsPaletteScroll)
            {
                let mut rgb: RGBClass = (*(unsafe {
                    PaletteClass::operator_index(
                        &raw mut (*crate::score_palette()),
                        233,
                    )
                }));
                {
                    let mut i: i32 = 233;
                    'loop__6: while ((i) < (237)) {
                        'for_body: {
                            (*(unsafe {
                                PaletteClass::operator_index(
                                    &raw mut (*crate::score_palette()),
                                    i,
                                )
                            })) = (*(unsafe {
                                PaletteClass::operator_index(
                                    &raw mut (*crate::score_palette()),
                                    ((i) + (1)),
                                )
                            }));
                        }
                        i.postfix_inc();
                    }
                }
                (*(unsafe {
                    PaletteClass::operator_index(
                        &raw mut (*crate::score_palette()),
                        237,
                    )
                })) = rgb;
                (unsafe {
                    PaletteClass::Set(
                        &raw mut (*crate::score_palette()),
                    )
                });
            }
        }
    }
    (unsafe {
        crate::kbd_clear(
            &raw mut (*(*crate::keyboard())),
        )
    });
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _credsx_69_SyncCell<T>(T);
impl<T> std::ops::Deref for _credsx_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _credsx_69_SyncCell<T> {}
unsafe impl<T> Send for _credsx_69_SyncCell<T> {}

unsafe fn __static_init__credsx_69() -> _credsx_69_SyncCell<[i32; 2]> {
    _credsx_69_SyncCell(unsafe {  [276, 276] 
    })
}

/// The static, initialised exactly once.
pub static _credsx_69: std::sync::OnceLock<_credsx_69_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _credsx_69_get() -> &'static [i32; 2] {
    &_credsx_69.get_or_init(|| unsafe { __static_init__credsx_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _credsx_69_get_mut() -> &'static mut [i32; 2] {
    let cell = _credsx_69.get_or_init(|| unsafe { __static_init__credsx_69() });
    &mut (*(cell as *const _credsx_69_SyncCell<[i32; 2]> as *mut _credsx_69_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _credsy_70_SyncCell<T>(T);
impl<T> std::ops::Deref for _credsy_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _credsy_70_SyncCell<T> {}
unsafe impl<T> Send for _credsy_70_SyncCell<T> {}

unsafe fn __static_init__credsy_70() -> _credsy_70_SyncCell<[i32; 2]> {
    _credsy_70_SyncCell(unsafe {  [173, 58] 
    })
}

/// The static, initialised exactly once.
pub static _credsy_70: std::sync::OnceLock<_credsy_70_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _credsy_70_get() -> &'static [i32; 2] {
    &_credsy_70.get_or_init(|| unsafe { __static_init__credsy_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _credsy_70_get_mut() -> &'static mut [i32; 2] {
    let cell = _credsy_70.get_or_init(|| unsafe { __static_init__credsy_70() });
    &mut (*(cell as *const _credsy_70_SyncCell<[i32; 2]> as *mut _credsy_70_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _credpx_71_SyncCell<T>(T);
impl<T> std::ops::Deref for _credpx_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _credpx_71_SyncCell<T> {}
unsafe impl<T> Send for _credpx_71_SyncCell<T> {}

unsafe fn __static_init__credpx_71() -> _credpx_71_SyncCell<[i32; 2]> {
    _credpx_71_SyncCell(unsafe {  [228, 236] 
    })
}

/// The static, initialised exactly once.
pub static _credpx_71: std::sync::OnceLock<_credpx_71_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _credpx_71_get() -> &'static [i32; 2] {
    &_credpx_71.get_or_init(|| unsafe { __static_init__credpx_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _credpx_71_get_mut() -> &'static mut [i32; 2] {
    let cell = _credpx_71.get_or_init(|| unsafe { __static_init__credpx_71() });
    &mut (*(cell as *const _credpx_71_SyncCell<[i32; 2]> as *mut _credpx_71_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _credpy_72_SyncCell<T>(T);
impl<T> std::ops::Deref for _credpy_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _credpy_72_SyncCell<T> {}
unsafe impl<T> Send for _credpy_72_SyncCell<T> {}

unsafe fn __static_init__credpy_72() -> _credpy_72_SyncCell<[i32; 2]> {
    _credpy_72_SyncCell(unsafe {  [((189) - (12)), 74] 
    })
}

/// The static, initialised exactly once.
pub static _credpy_72: std::sync::OnceLock<_credpy_72_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _credpy_72_get() -> &'static [i32; 2] {
    &_credpy_72.get_or_init(|| unsafe { __static_init__credpy_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _credpy_72_get_mut() -> &'static mut [i32; 2] {
    let cell = _credpy_72.get_or_init(|| unsafe { __static_init__credpy_72() });
    &mut (*(cell as *const _credpy_72_SyncCell<[i32; 2]> as *mut _credpy_72_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _credtx_73_SyncCell<T>(T);
impl<T> std::ops::Deref for _credtx_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _credtx_73_SyncCell<T> {}
unsafe impl<T> Send for _credtx_73_SyncCell<T> {}

unsafe fn __static_init__credtx_73() -> _credtx_73_SyncCell<[i32; 2]> {
    _credtx_73_SyncCell(unsafe {  [182, 182] 
    })
}

/// The static, initialised exactly once.
pub static _credtx_73: std::sync::OnceLock<_credtx_73_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _credtx_73_get() -> &'static [i32; 2] {
    &_credtx_73.get_or_init(|| unsafe { __static_init__credtx_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _credtx_73_get_mut() -> &'static mut [i32; 2] {
    let cell = _credtx_73.get_or_init(|| unsafe { __static_init__credtx_73() });
    &mut (*(cell as *const _credtx_73_SyncCell<[i32; 2]> as *mut _credtx_73_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _credty_74_SyncCell<T>(T);
impl<T> std::ops::Deref for _credty_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _credty_74_SyncCell<T> {}
unsafe impl<T> Send for _credty_74_SyncCell<T> {}

unsafe fn __static_init__credty_74() -> _credty_74_SyncCell<[i32; 2]> {
    _credty_74_SyncCell(unsafe {  [((179) - (12)), 62] 
    })
}

/// The static, initialised exactly once.
pub static _credty_74: std::sync::OnceLock<_credty_74_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _credty_74_get() -> &'static [i32; 2] {
    &_credty_74.get_or_init(|| unsafe { __static_init__credty_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _credty_74_get_mut() -> &'static mut [i32; 2] {
    let cell = _credty_74.get_or_init(|| unsafe { __static_init__credty_74() });
    &mut (*(cell as *const _credty_74_SyncCell<[i32; 2]> as *mut _credty_74_SyncCell<[i32; 2]>)).0
}

pub unsafe fn Animate_Cursor_79(mut pos: i32, mut ypos: i32) {
    ypos += 6;
    ypos *= 1;
    if ((pos) != (*_lastpos_80_get_mut())) {
        (unsafe {
            let _sx: i32 = (((11)
                + ((*_lastpos_80_get_mut()) * (6)))
                * (1));
            let _sy: i32 = ((ypos) - ((100) * (1)));
            let _dx: i32 = (((11)
                + ((*_lastpos_80_get_mut()) * (6)))
                * (1));
            let _dy: i32 = ypos;
            crate::rec_blit_1(
                &raw mut (*crate::hid_page()),
                &mut (*crate::seen_page()),
                _sx,
                _sy,
                _dx,
                _dy,
                ((6) * (1)),
                ((1) * (1)),
            )
        });
        (*_lastpos_80_get_mut()) = pos;
        (*_state_81_get_mut()) = 0;
    }
    (unsafe {
        let _sx: i32 = (((11) + ((pos) * (6))) * (1));
        let _sy: i32 = ypos;
        let _dx: i32 = ((((11) + ((pos) * (6))) + (5)) * (1));
        let _dy: i32 = ypos;
        crate::rec_draw_line(
            &raw mut (*crate::seen_buff()),
            _sx,
            _sy,
            _dx,
            _dy,
            (if ((*_state_81_get_mut()) != 0) {
                10
            } else {
                0
            } as u8),
        )
    });
    if !((unsafe {
        CDTimerClass_SystemTimerClass_::to_i64(
            &raw const (*_timer_82_get_mut()),
        )
    }) != 0)
    {
        (*_state_81_get_mut()) ^= 1;
        (unsafe {
            CDTimerClass_SystemTimerClass_::operator_assign_8(
                &raw mut (*_timer_82_get_mut()),
                5_i64,
            )
        });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _lastpos_80_SyncCell<T>(T);
impl<T> std::ops::Deref for _lastpos_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _lastpos_80_SyncCell<T> {}
unsafe impl<T> Send for _lastpos_80_SyncCell<T> {}

unsafe fn __static_init__lastpos_80() -> _lastpos_80_SyncCell<i32> {
    _lastpos_80_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static _lastpos_80: std::sync::OnceLock<_lastpos_80_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _lastpos_80_get() -> &'static i32 {
    &_lastpos_80.get_or_init(|| unsafe { __static_init__lastpos_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _lastpos_80_get_mut() -> &'static mut i32 {
    let cell = _lastpos_80.get_or_init(|| unsafe { __static_init__lastpos_80() });
    &mut (*(cell as *const _lastpos_80_SyncCell<i32> as *mut _lastpos_80_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _state_81_SyncCell<T>(T);
impl<T> std::ops::Deref for _state_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _state_81_SyncCell<T> {}
unsafe impl<T> Send for _state_81_SyncCell<T> {}

unsafe fn __static_init__state_81() -> _state_81_SyncCell<i32> {
    _state_81_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static _state_81: std::sync::OnceLock<_state_81_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _state_81_get() -> &'static i32 {
    &_state_81.get_or_init(|| unsafe { __static_init__state_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _state_81_get_mut() -> &'static mut i32 {
    let cell = _state_81.get_or_init(|| unsafe { __static_init__state_81() });
    &mut (*(cell as *const _state_81_SyncCell<i32> as *mut _state_81_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _timer_82_SyncCell<T>(T);
impl<T> std::ops::Deref for _timer_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _timer_82_SyncCell<T> {}
unsafe impl<T> Send for _timer_82_SyncCell<T> {}

unsafe fn __static_init__timer_82() -> _timer_82_SyncCell<CDTimerClass_SystemTimerClass_> {
    _timer_82_SyncCell(unsafe { 
        {
            let mut __v: CDTimerClass_SystemTimerClass_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static _timer_82: std::sync::OnceLock<_timer_82_SyncCell<CDTimerClass_SystemTimerClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _timer_82_get() -> &'static CDTimerClass_SystemTimerClass_ {
    &_timer_82.get_or_init(|| unsafe { __static_init__timer_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _timer_82_get_mut() -> &'static mut CDTimerClass_SystemTimerClass_ {
    let cell = _timer_82.get_or_init(|| unsafe { __static_init__timer_82() });
    &mut (*(cell as *const _timer_82_SyncCell<CDTimerClass_SystemTimerClass_> as *mut _timer_82_SyncCell<CDTimerClass_SystemTimerClass_>)).0
}
pub unsafe fn Draw_InfantryMen_67() {
    let mut k: i32 = 0_i32;
    (unsafe {
        let _dest: *mut GraphicViewPortClass = crate::hid_page() as *mut GraphicViewPortClass;
        crate::rec_blit_1(
            &raw mut (*crate::hid_page()),
            _dest,
            266,
            88,
            0,
            0,
            ((320) - (266)),
            34,
        )
    });
    (unsafe {
        crate::rec_set_logic_page(&mut (*crate::hid_page()))
    });
    k = 0;
    'loop_: while ((k) < (10)) {
        'for_body: {
            (unsafe { Draw_InfantryMan_83(k) });
        }
        k.postfix_inc();
    }
}
pub unsafe fn Draw_InfantryMan_83(mut index: i32) {
    let mut stage: i32 = 0_i32;
    if (((*InfantryMan_52_get_mut())[(index) as usize].anim)
        == (-1_i32))
    {
        return;
    }
    stage = (((*InfantryMan_52_get_mut())[(index) as usize]
        .stage)
        + ((*(*InfantryMan_52_get_mut())[(index) as usize]
            .Class)
            .DoControls[((*InfantryMan_52_get_mut())
            [(index) as usize]
            .anim) as usize]
            .Frame));
    (unsafe {
        let _shapefile: *const c_void =
            (*InfantryMan_52_get_mut())[(index) as usize]
                .shapefile;
        let _x: i32 =
            (*InfantryMan_52_get_mut())[(index) as usize].xpos;
        let _y: i32 =
            (*InfantryMan_52_get_mut())[(index) as usize].ypos;
        let _fadingdata: *const c_void =
            (*InfantryMan_52_get_mut())[(index) as usize]
                .remap;
        crate::rec_draw_shape(
            _shapefile,
            stage,
            _x,
            _y,
            0,
            ((((256) | (32)) | (16)) | (4096)),
            _fadingdata,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnitShadow_17)).as_mut_ptr()
                as *const c_void),
        )
    });
    if (((*InfantryMan_52_get_mut())[(index) as usize]
        .delay.prefix_dec_deref() as i32)
        <= (0))
    {
        (*InfantryMan_52_get_mut())[(index) as usize].delay =
            (3 as c_char);
        if ((*InfantryMan_52_get_mut())[(index) as usize]
            .stage.prefix_inc_deref()
            >= ((*(*InfantryMan_52_get_mut())
                [(index) as usize]
                .Class)
                .DoControls[((*InfantryMan_52_get_mut())[(index) as usize]
                .anim) as usize]
                .Count as i32))
        {
            if (((*InfantryMan_52_get_mut())
                [(index) as usize]
                .anim)
                >= (DoType_DO_GUN_DEATH as i32))
            {
                (*InfantryMan_52_get_mut())
                    [(index) as usize]
                    .anim = -1_i32;
            } else {
                (unsafe { New_Infantry_Anim_84(index, (DoType_DO_STAND_READY as i32)) });
            }
        }
    }
}
pub unsafe fn New_Infantry_Anim_84(mut index: i32, mut anim: i32) {
    (*InfantryMan_52_get_mut())[(index) as usize].anim = anim;
    (*InfantryMan_52_get_mut())[(index) as usize].stage = 0;
    if ((anim) >= (DoType_DO_GUN_DEATH as i32)) {
        (*InfantryMan_52_get_mut())[(index) as usize].delay =
            (1 as c_char);
    } else {
        (*InfantryMan_52_get_mut())[(index) as usize].delay =
            (((unsafe {
                crate::noncritical_random(
                    &raw const (*crate::noncritical_random_number()),
                )
            }) & (15_u64)) as c_char);
    }
}
pub unsafe fn Draw_Bar_Graphs_68(mut i: i32, mut gkilled: i32, mut nkilled: i32) {
    if (gkilled != 0) {
        (unsafe {
            crate::rec_fill_rect(
                &raw mut (*(*crate::logic_page())),
                0,
                ((0) + ((4) * (1))),
                ((0) + ((unsafe { min_2(i, gkilled) }) * (1))),
                ((0) + ((5) * (1))),
                8_u8,
            )
        });
        (unsafe {
            crate::rec_draw_line(
                &raw mut (*(*crate::logic_page())),
                ((0) + ((1) * (1))),
                ((0) + ((6) * (1))),
                ((((0) + (unsafe { min_2(i, gkilled) })) + (1)) * (1)),
                ((0) + ((6) * (1))),
                0_u8,
            )
        });
        (unsafe {
            let _sx: i32 =
                ((((0) + (if ((i) < (gkilled)) { (i) } else { (gkilled) })) + (1)) * (1));
            let _dx: i32 = ((((0) + (unsafe { min_2(i, gkilled) })) + (1)) * (1));
            crate::rec_draw_line(
                &raw mut (*(*crate::logic_page())),
                _sx,
                ((0) + ((5) * (1))),
                _dx,
                ((0) + ((5) * (1))),
                0_u8,
            )
        });
        if ((i) <= (gkilled)) {
            let mut anim: i32 = (*InfantryMan_52_get_mut())
                [((i) / (11)) as usize]
                .anim;
            if ((anim) != (-1_i32)) && ((anim) < (DoType_DO_GUN_DEATH as i32)) {
                if (((i) / (11)) != 0) {
                    (unsafe {
                        New_Infantry_Anim_84(
                            ((i) / (11)),
                            (((DoType_DO_GUN_DEATH as u64).wrapping_add(
                                ((unsafe {
                                    crate::noncritical_random(
                                        &raw const (*crate::noncritical_random_number()),
                                    )
                                }) & (3_u64)),
                            )) as i32),
                        )
                    });
                } else {
                    (unsafe { New_Infantry_Anim_84(((i) / (11)), (DoType_DO_GUN_DEATH as i32)) });
                }
            }
        }
    }
    if (nkilled != 0) {
        (unsafe {
            crate::rec_fill_rect(
                &raw mut (*(*crate::logic_page())),
                0,
                ((0) + ((16) * (1))),
                ((0) + ((unsafe { min_2(i, nkilled) }) * (1))),
                ((0) + ((17) * (1))),
                9_u8,
            )
        });
        (unsafe {
            crate::rec_draw_line(
                &raw mut (*(*crate::logic_page())),
                ((0) + ((1) * (1))),
                ((0) + ((18) * (1))),
                ((((0) + (unsafe { min_2(i, nkilled) })) + (1)) * (1)),
                ((0) + ((18) * (1))),
                0_u8,
            )
        });
        (unsafe {
            let _sx: i32 =
                ((((0) + (if ((i) < (nkilled)) { (i) } else { (nkilled) })) + (1)) * (1));
            let _dx: i32 = ((((0) + (unsafe { min_2(i, nkilled) })) + (1)) * (1));
            crate::rec_draw_line(
                &raw mut (*(*crate::logic_page())),
                _sx,
                ((0) + ((17) * (1))),
                _dx,
                ((0) + ((17) * (1))),
                0_u8,
            )
        });
        if ((i) <= (nkilled)) {
            let mut anim: i32 = (*InfantryMan_52_get_mut())
                [(((10) / (2)) + ((i) / (11))) as usize]
                .anim;
            if ((anim) != (-1_i32)) && ((anim) < (DoType_DO_GUN_DEATH as i32)) {
                if (((i) / (11)) != 0) {
                    (unsafe {
                        New_Infantry_Anim_84(
                            (((10) / (2)) + ((i) / (11))),
                            (((DoType_DO_GUN_DEATH as u64).wrapping_add(
                                ((unsafe {
                                    crate::noncritical_random(
                                        &raw const (*crate::noncritical_random_number()),
                                    )
                                }) & (3_u64)),
                            )) as i32),
                        )
                    });
                } else {
                    (unsafe {
                        New_Infantry_Anim_84(
                            (((10) / (2)) + ((i) / (11))),
                            (DoType_DO_GUN_DEATH as i32),
                        )
                    });
                }
            }
        }
    }
}
pub unsafe fn Call_Back_Delay_63(mut time: i32) {
    time;
}
pub unsafe fn Animate_Score_Objs_78() {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if !((*ScoreObjs_47_get_mut())[(i) as usize]).is_null() {
                    let __obj: *mut ScoreAnimClass =
                        (*ScoreObjs_47_get_mut())[(i) as usize];
                    match (*__obj).CNC_Kind {
                        1 => unsafe {
                            ScoreTimeClass::Update(&mut *(__obj as *mut ScoreTimeClass))
                        },
                        2 => unsafe {
                            ScoreCredsClass::Update(&mut *(__obj as *mut ScoreCredsClass))
                        },
                        3 => unsafe {
                            ScorePrintClass::Update(&mut *(__obj as *mut ScorePrintClass))
                        },
                        4 => unsafe {
                            ScoreScaleClass::Update(&mut *(__obj as *mut ScoreScaleClass))
                        },
                        _ => {}
                    }
                }
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn Int_Print_85(mut a: i32) -> *mut c_char {
    (unsafe {
        cnc_sprintf(
            (*str_86_get_mut()).as_mut_ptr(),
            c"%d".as_ptr(),
            Box::new([(a).into()]),
        )
    });
    return (*str_86_get_mut()).as_mut_ptr();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct str_86_SyncCell<T>(T);
impl<T> std::ops::Deref for str_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for str_86_SyncCell<T> {}
unsafe impl<T> Send for str_86_SyncCell<T> {}

unsafe fn __static_init_str_86() -> str_86_SyncCell<[c_char; 10]> {
    str_86_SyncCell(unsafe {  [(0 as c_char); 10] 
    })
}

/// The static, initialised exactly once.
pub static str_86: std::sync::OnceLock<str_86_SyncCell<[c_char; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn str_86_get() -> &'static [c_char; 10] {
    &str_86.get_or_init(|| unsafe { __static_init_str_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn str_86_get_mut() -> &'static mut [c_char; 10] {
    let cell = str_86.get_or_init(|| unsafe { __static_init_str_86() });
    &mut (*(cell as *const str_86_SyncCell<[c_char; 10]> as *mut str_86_SyncCell<[c_char; 10]>)).0
}
pub unsafe fn Multi_Score_Presentation_88() {}

pub unsafe fn __cpp2rust_init_globals() {
    *PseudoSeenBuff_51_get();
    *InfantryMan_52_get();
    *Beepy6_53_get();
    *ControlQ_54_get();
    *StillUpdating_55_get();
    *ScreenNames_56_get();
    *ScoreObjs_47_get();
    *_bluepal_58_get();
    *_greenpal_59_get();
    *_redpal_60_get();
    *_yellowpal_61_get();
}

pub static mut ColorRemaps_16: std::cell::LazyCell<[ColorRemapClass; 11]> = std::cell::LazyCell::new(|| [ColorRemapClass::default(); 11]);
pub static mut UnitShadow_17: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| [0; 256]);
pub unsafe fn CNC_Tick_Value_15() -> i64 { crate::tick_value() }
impl TimerClass {
    pub unsafe fn Time(this: *const Self) -> i64 { crate::timer_time(this as *mut TimerClass) }
}
