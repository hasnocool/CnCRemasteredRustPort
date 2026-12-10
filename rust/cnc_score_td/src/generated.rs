use std::ffi::{c_char, c_void};
pub type HousesType = c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_GOOD: HousesType = 0;
pub const HousesType_HOUSE_BAD: HousesType = 1;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 2;
pub const HousesType_HOUSE_JP: HousesType = 3;
pub const HousesType_HOUSE_MULTI1: HousesType = 4;
pub const HousesType_HOUSE_MULTI2: HousesType = 5;
pub const HousesType_HOUSE_MULTI3: HousesType = 6;
pub const HousesType_HOUSE_MULTI4: HousesType = 7;
pub const HousesType_HOUSE_MULTI5: HousesType = 8;
pub const HousesType_HOUSE_MULTI6: HousesType = 9;
pub const HousesType_HOUSE_COUNT: HousesType = 10;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type InfantryType = c_char;
pub const InfantryType_INFANTRY_NONE: InfantryType = -1;
pub const InfantryType_INFANTRY_E1: InfantryType = 0;
pub const InfantryType_INFANTRY_E2: InfantryType = 1;
pub const InfantryType_INFANTRY_E3: InfantryType = 2;
pub const InfantryType_INFANTRY_E4: InfantryType = 3;
pub const InfantryType_INFANTRY_E5: InfantryType = 4;
pub const InfantryType_INFANTRY_E7: InfantryType = 5;
pub const InfantryType_INFANTRY_RAMBO: InfantryType = 6;
pub const InfantryType_INFANTRY_C1: InfantryType = 7;
pub const InfantryType_INFANTRY_C2: InfantryType = 8;
pub const InfantryType_INFANTRY_C3: InfantryType = 9;
pub const InfantryType_INFANTRY_C4: InfantryType = 10;
pub const InfantryType_INFANTRY_C5: InfantryType = 11;
pub const InfantryType_INFANTRY_C6: InfantryType = 12;
pub const InfantryType_INFANTRY_C7: InfantryType = 13;
pub const InfantryType_INFANTRY_C8: InfantryType = 14;
pub const InfantryType_INFANTRY_C9: InfantryType = 15;
pub const InfantryType_INFANTRY_C10: InfantryType = 16;
pub const InfantryType_INFANTRY_MOEBIUS: InfantryType = 17;
pub const InfantryType_INFANTRY_DELPHI: InfantryType = 18;
pub const InfantryType_INFANTRY_CHAN: InfantryType = 19;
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
pub const DoType_DO_ON_GUARD: DoType = 11;
pub const DoType_DO_FIGHT_READY: DoType = 12;
pub const DoType_DO_PUNCH: DoType = 13;
pub const DoType_DO_KICK: DoType = 14;
pub const DoType_DO_PUNCH_HIT1: DoType = 15;
pub const DoType_DO_PUNCH_HIT2: DoType = 16;
pub const DoType_DO_PUNCH_DEATH: DoType = 17;
pub const DoType_DO_KICK_HIT1: DoType = 18;
pub const DoType_DO_KICK_HIT2: DoType = 19;
pub const DoType_DO_KICK_DEATH: DoType = 20;
pub const DoType_DO_READY_WEAPON: DoType = 21;
pub const DoType_DO_GUN_DEATH: DoType = 22;
pub const DoType_DO_EXPLOSION_DEATH: DoType = 23;
pub const DoType_DO_EXPLOSION2_DEATH: DoType = 24;
pub const DoType_DO_GRENADE_DEATH: DoType = 25;
pub const DoType_DO_FIRE_DEATH: DoType = 26;
pub const DoType_DO_GESTURE1: DoType = 27;
pub const DoType_DO_SALUTE1: DoType = 28;
pub const DoType_DO_GESTURE2: DoType = 29;
pub const DoType_DO_SALUTE2: DoType = 30;
pub const DoType_DO_PULL_GUN: DoType = 31;
pub const DoType_DO_PLEAD: DoType = 32;
pub const DoType_DO_PLEAD_DEATH: DoType = 33;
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
pub unsafe fn Cardinal_To_Fixed_8(mut base: u32, mut cardinal: u32) -> u32 {
    if ((base) == (0_u32)) {
        return (65535_u32);
    }
    return (((cardinal) << (8)).wrapping_div(base));
}
pub unsafe fn Fixed_To_Cardinal_9(mut base: u32, mut fixed: u32) -> u32 {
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
#[derive(Copy, Clone)]
pub struct InfantryTypeClass {
    pub DoControls: [DoInfoStruct; 35],
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe {
            InfantryTypeClass {
                DoControls: [<DoInfoStruct>::default(); 35],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MixFileClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OptionsClass {
    pub Volume: i32,
}
impl OptionsClass {
    pub unsafe fn Normalize_Sound(this: *const Self, mut volume: i32) -> i32 {
        return ((unsafe { Fixed_To_Cardinal_9((volume as u32), ((*this).Volume as u32)) }) as i32);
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
pub struct Keyboard {}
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
#[derive(Copy, Clone, Default)]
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
    ChangingGun: *mut u8,
}
impl ScoreClass {
pub unsafe fn Init(this: *mut Self) {
        {
            let mut __tmp_0 = { (this as *mut c_void) };
            let mut byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<ScoreClass>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
    }
pub unsafe fn Presentation(this: *mut Self) {
        let mut i: i32 = 0_i32;
        let mut max: i32 = 0_i32;
        let mut yellowptr: *const c_void = std::ptr::null();
        let mut redptr: *const c_void = std::ptr::null();
        let mut file: CCFileClass = std::mem::zeroed();
    crate::rec_ccfile_construct(&raw mut file, c"HALLFAME.DAT".as_ptr());
        let mut hallfame: [Fame; 7] = [<Fame>::default(); 7];
        let mut anim: *mut c_void = std::ptr::null_mut();
        let mut oldfont: *mut c_void = std::ptr::null_mut();
        let mut oldfontxspacing: i32 =
            (*crate::font_x_spacing());
        let mut house: i32 = ((*(*(*crate::player_ptr()))
            .Class)
            .House as i32);
        let mut inter_pal: [c_char; 15] = [(0 as c_char); 15];
        if ((house) == (HousesType_HOUSE_GOOD as i32)) {
            (unsafe {
                cnc_sprintf(
                    inter_pal.as_mut_ptr(),
                    c"SCORPAL1.PAL".as_ptr(),
                    Box::new([]),
                )
            });
        } else {
            (unsafe {
                cnc_sprintf(
                    inter_pal.as_mut_ptr(),
                    c"SNODPAL1.PAL".as_ptr(),
                    Box::new([]),
                )
            });
        }
        if ((*crate::special()).IsJurassic != 0)
            && ((*crate::are_thingies_enabled()) != 0)
        {
            return;
        }
        (*PseudoSeenBuff_34_get_mut()) = {
            let mut __p: *mut GraphicBufferClass =
                Box::leak(Box::new(std::mem::zeroed()));
            crate::rec_new_buffer(__p, 320, 200, std::ptr::null_mut());
            __p
        };
        (*TextPrintBuffer_30_get_mut()) = {
            let mut __p: *mut GraphicBufferClass =
                Box::leak(Box::new(std::mem::zeroed()));
            crate::rec_new_buffer(
                __p,
                (unsafe {
                    GraphicViewPortClass::Get_Width(
                        &raw mut (*crate::seen_buff()),
                    )
                }),
                (unsafe {
                    GraphicViewPortClass::Get_Height(
                        &raw mut (*crate::seen_buff()),
                    )
                }),
                std::ptr::null_mut(),
            );
            __p
        };
        (unsafe {
            crate::rec_clear_page(
                &raw mut (*(*TextPrintBuffer_30_get_mut())),
                0_u8,
            )
        });
        (unsafe {
            TextBlitClass::Clear(
                &raw mut (*BlitList_31_get_mut()),
            )
        });
        (unsafe { crate::rec_disable_uncompressed_shapes() });
        (*ControlQ_51_get_mut()) = 0;
        (*crate::font_x_spacing()) = 0;
        (unsafe {
            crate::rec_override_mouse_shape(
                &raw mut (*crate::map()),
                0,
            )
        });
        (unsafe {
            crate::rec_queue_song(
                &raw mut (*crate::theme()),
                34,
            )
        });
        (unsafe {
            crate::rec_clear_page(
                &raw mut (*crate::visible_page()),
                0_u8,
            )
        });
        (unsafe {
            crate::rec_clear_page(
                &raw mut (*(*PseudoSeenBuff_34_get_mut())),
                0_u8,
            )
        });
        (unsafe {
            crate::rec_clear_page(
                &raw mut (*crate::sysmem_page()),
                0_u8,
            )
        });
        (unsafe {
            crate::rec_erase_mouse(
                &raw mut (*(*crate::ww_mouse())),
                (&raw mut (*crate::hid_page())
                    as *mut GraphicViewPortClass),
                1,
            )
        });
        (unsafe {
            crate::rec_clear_page(
                &raw mut (*crate::hidden_page()),
                0_u8,
            )
        });
        (unsafe {
            crate::rec_set_palette((*crate::black_palette()))
        });
        (unsafe {
            crate::rec_set_logic_page(&mut (*crate::sysmem_page()))
        });
        let mut country4: *const c_void =
            (unsafe { crate::mix_retrieve(c"COUNTRY4.AUD".as_ptr()) });
        let mut sfx4: *const c_void =
            (unsafe { crate::mix_retrieve(c"SFX4.AUD".as_ptr()) });
        (*Beepy6_50_get_mut()) =
            (unsafe { crate::mix_retrieve(c"BEEPY6.AUD".as_ptr()) });
        anim = (unsafe {
            crate::rec_open_animation(
                ((*ScreenNames_57_get_mut())
                    [(house) as usize])
                    .cast_const(),
                std::ptr::null_mut(),
                0_i64,
                (((0) | (2)) as i32),
                (*crate::palette()),
            )
        });
        let mut minutes: u32 = ((((*this).ElapsedTime)
            .wrapping_div(((((60) * (60)) as i64) as u64))) as u32)
            .wrapping_add(1_u32);
        let mut leadership: u32 = 0_u32;
        let mut index: i32 = 0_i32;
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                crate::logic_count(
                    &raw mut (*crate::logic()),
                )
            }))
        {
            'for_body: {
                let mut object: *mut ObjectClass = (unsafe {
                    crate::logic_index(
                        &raw mut (*crate::logic()),
                        index,
                    )
                });
                if ((unsafe { ObjectClass::Owner(&raw const (*(object).cast_const())) }) == (house))
                {
                    leadership.postfix_inc();
                }
            }
            index.postfix_inc();
        }
        let mut houses: [*mut HouseClass; 3] = [std::ptr::null_mut(); 3];
        index = 0;
        'loop_: while ((index) < (3)) {
            'for_body: {
                houses[(index) as usize] = (unsafe {
                    crate::house_as_pointer(
                        (((HousesType_HOUSE_GOOD as i32) + (index)) as HousesType),
                    )
                });
            }
            index.postfix_inc();
        }
        (*this).GKilled =
            ((*(unsafe { crate::house_as_pointer(HousesType_HOUSE_GOOD) })).UnitsLost as i32);
        (*this).NKilled =
            ((*(unsafe { crate::house_as_pointer(HousesType_HOUSE_BAD) })).UnitsLost as i32);
        (*this).CKilled =
            ((*(unsafe { crate::house_as_pointer(HousesType_HOUSE_NEUTRAL) })).UnitsLost as i32);
        (*this).GBKilled =
            ((*(unsafe { crate::house_as_pointer(HousesType_HOUSE_GOOD) })).BuildingsLost as i32);
        (*this).NBKilled =
            ((*(unsafe { crate::house_as_pointer(HousesType_HOUSE_BAD) })).BuildingsLost as i32);
        (*this).CBKilled =
            ((*(unsafe { crate::house_as_pointer(HousesType_HOUSE_NEUTRAL) })).BuildingsLost as i32);
        (*this).GHarvested =
            ((*(unsafe { crate::house_as_pointer(HousesType_HOUSE_GOOD) })).HarvestedCredits as i32);
        (*this).NHarvested =
            ((*(unsafe { crate::house_as_pointer(HousesType_HOUSE_BAD) })).HarvestedCredits as i32);
        if !(leadership != 0) {
            leadership.postfix_inc();
        }
        leadership = (unsafe {
            let _base: u32 =
                ((((*this).GKilled) + ((*this).GBKilled)) as u32).wrapping_add(leadership);
            let _cardinal: u32 = leadership;
            Cardinal_To_Fixed_8(_base, _cardinal)
        });
        leadership = (unsafe { Fixed_To_Cardinal_9(100_u32, leadership) });
        if ((leadership) > (100_u32)) {
            leadership = 100_u32;
        }
        let mut gharv: i32 = (*this).GHarvested;
        let mut init: i32 = ((*(*crate::player_ptr()))
            .InitialCredits as i32);
        let mut cred: i32 = ((unsafe {
            crate::house_available_money(
                &raw const (*(*crate::player_ptr())
                    .cast_const()),
            )
        }) as i32);
        let mut efficiency: u32 = (unsafe {
            let _base: u32 = (((if ((house) == (HousesType_HOUSE_GOOD as i32)) {
                (*this).GHarvested
            } else {
                (*this).NHarvested
            }) as u32)
                .wrapping_add(
                    ((*(*crate::player_ptr()))
                        .InitialCredits as u32),
                ))
            .wrapping_add(1_u32);
            let _cardinal: u32 = ((unsafe {
                crate::house_available_money(
                    &raw const (*(*crate::player_ptr())
                        .cast_const()),
                )
            }) as u32)
                .wrapping_add(1_u32);
            Cardinal_To_Fixed_8(_base, _cardinal)
        });
        if !(efficiency != 0) {
            efficiency.postfix_inc();
        }
        efficiency = (unsafe { Fixed_To_Cardinal_9(100_u32, efficiency) });
        if ((efficiency) > (100_u32)) {
            efficiency = 100_u32;
        }
        let mut total: i64 = ((((((leadership).wrapping_mul(40_u32))
            .wrapping_add(((4600) as u32)))
        .wrapping_add(((efficiency).wrapping_mul(14_u32))))
        .wrapping_div(100_u32)) as i64);
        if !(total != 0) {
            total.postfix_inc();
        }
        total *= (((*crate::build_level())
            .wrapping_add(1_u32)) as i64);
        if ((house) == (HousesType_HOUSE_GOOD as i32)) {
            yellowptr = (unsafe { crate::mix_retrieve(c"BAR3YLW.SHP".as_ptr()) });
            redptr = (unsafe { crate::mix_retrieve(c"BAR3RED.SHP".as_ptr()) });
        }
        oldfont = (unsafe {
            crate::rec_set_font((*crate::score_font_ptr()))
        });
        (unsafe { crate::rec_call_back() });
        (unsafe { crate::rec_hide_mouse() });
        (unsafe {
            crate::rec_animate_frame(
                anim,
                &mut (*crate::sysmem_page()),
                1,
            )
        });
        (unsafe {
            crate::rec_blit_0(
                &raw mut (*crate::sysmem_page()),
                &mut (*(*PseudoSeenBuff_34_get_mut())),
            )
        });
        (unsafe {
            crate::rec_increase_palette_luminance(
                (*crate::palette()),
                30,
                30,
                30,
                63,
            )
        });
        (*crate::interpolation_palette()) =
            (*crate::palette());
        (*crate::interpolation_palette_changed()) = 1;
        (unsafe { crate::rec_read_interpolation_palette((inter_pal.as_mut_ptr()).cast_const()) });
        (unsafe {
            crate::rec_interpolate_2x_scale(
                (*PseudoSeenBuff_34_get_mut()),
                (&raw mut (*crate::seen_buff())
                    as *mut GraphicViewPortClass),
                (inter_pal.as_mut_ptr()).cast_const(),
            )
        });
        (unsafe {
            crate::rec_fade_palette_to(
                (*crate::palette()),
                ((60) / (8)),
                Some(crate::rec_call_back),
            )
        });
        (unsafe {
            crate::rec_play_sample(
                country4,
                255,
                (unsafe {
                    OptionsClass::Normalize_Sound(
                        &raw const (*crate::options()),
                        90,
                    )
                }),
            )
        });
        let mut frame: i32 = 1;
        (*StreamLowImpact_58_get_mut()) = (true as i32);
        'loop_: while ((frame) < (unsafe { crate::anim_frame_count(anim) })) {
            (unsafe {
                crate::rec_animate_frame(
                    anim,
                    &mut (*(*PseudoSeenBuff_34_get_mut())),
                    frame.postfix_inc(),
                )
            });
            (unsafe { Call_Back_Delay_86(2) });
        }
        (*StreamLowImpact_58_get_mut()) = (false as i32);
        (unsafe { crate::rec_call_back() });
        (unsafe { crate::rec_close_animation(anim) });
        let mut timeshape: *const c_void =
            (unsafe { crate::mix_retrieve(c"TIME.SHP".as_ptr()) });
        (*ScoreObjs_39_get_mut())[(0) as usize] = {
            let mut __p: *mut ScoreTimeClass = Box::leak(Box::new(std::mem::zeroed()));
            ScoreTimeClass::construct(__p, 233, 2, timeshape, 30, 4);
            __p as *mut ScoreAnimClass
        };
        let mut hiscore1shape: *const c_void =
            (unsafe { crate::mix_retrieve(c"HISCORE1.SHP".as_ptr()) });
        let mut hiscore2shape: *const c_void =
            (unsafe { crate::mix_retrieve(c"HISCORE2.SHP".as_ptr()) });
        (*ScoreObjs_39_get_mut())[(1) as usize] = {
            let mut __p: *mut ScoreTimeClass = Box::leak(Box::new(std::mem::zeroed()));
            ScoreTimeClass::construct(__p, 4, 97, hiscore1shape, 10, 4);
            __p as *mut ScoreAnimClass
        };
        (*ScoreObjs_39_get_mut())[(2) as usize] = {
            let mut __p: *mut ScoreTimeClass = Box::leak(Box::new(std::mem::zeroed()));
            ScoreTimeClass::construct(__p, 8, 172, hiscore2shape, 10, 4);
            __p as *mut ScoreAnimClass
        };
        (unsafe {
            crate::rec_blit_0(
                &raw mut (*(*PseudoSeenBuff_34_get_mut())),
                &mut (*crate::sysmem_page()),
            )
        });
        if ((house) == (HousesType_HOUSE_BAD as i32)) {
            let mut logoptr: *const c_void =
                (unsafe { crate::mix_retrieve(c"LOGOS.SHP".as_ptr()) });
            (unsafe {
                crate::rec_draw_shape(logoptr, 1, 0, 0, 0, 16, std::ptr::null(), std::ptr::null())
            });
            (unsafe {
                crate::rec_bit_it_in_scale(
                    0,
                    0,
                    128,
                    ((104) - (16)),
                    (&raw mut (*crate::sysmem_page())
                        as *mut GraphicBufferClass),
                    (*PseudoSeenBuff_34_get_mut()),
                    (&raw mut (*crate::seen_buff())
                        as *mut GraphicViewPortClass),
                    1,
                )
            });
        }
        (unsafe {
            crate::rec_set_logic_page((*PseudoSeenBuff_34_get_mut()))
        });
        (unsafe {
            Alloc_Object_59({
                let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
                ScorePrintClass::construct_3(
                    __p,
                    580,
                    206,
                    3,
                    ((*_greenpal_61_get_mut()).as_ptr()
                        as *const c_void),
                    0,
                );
                __p
            })
        });
        (unsafe {
            Alloc_Object_59({
                let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
                ScorePrintClass::construct_3(
                    __p,
                    581,
                    182,
                    26,
                    ((*_greenpal_61_get_mut()).as_ptr()
                        as *const c_void),
                    0,
                );
                __p
            })
        });
        (unsafe {
            Alloc_Object_59({
                let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
                ScorePrintClass::construct_3(
                    __p,
                    582,
                    182,
                    38,
                    ((*_greenpal_61_get_mut()).as_ptr()
                        as *const c_void),
                    0,
                );
                __p
            })
        });
        (unsafe {
            Alloc_Object_59({
                let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
                ScorePrintClass::construct_3(
                    __p,
                    583,
                    182,
                    50,
                    ((*_greenpal_61_get_mut()).as_ptr()
                        as *const c_void),
                    0,
                );
                __p
            })
        });
        (unsafe {
            crate::rec_play_sample(
                sfx4,
                255,
                (unsafe {
                    OptionsClass::Normalize_Sound(
                        &raw const (*crate::options()),
                        120,
                    )
                }),
            )
        });
        (unsafe { Call_Back_Delay_86(13) });
        max = ((if ((leadership as i64) > (efficiency as i64)) {
            (leadership as i64)
        } else {
            (efficiency as i64)
        }) as i32);
        let mut scorecounter: i32 = 0;
        (unsafe { crate::kbd_clear() });
        (unsafe {
            TextBlitClass::Add(
                &raw mut (*BlitList_31_get_mut()),
                ((264) * (2)),
                ((26) * (2)),
                ((264) * (2)),
                ((26) * (2)),
                ((4) * (12)),
                12,
            )
        });
        (unsafe {
            TextBlitClass::Add(
                &raw mut (*BlitList_31_get_mut()),
                ((264) * (2)),
                ((38) * (2)),
                ((264) * (2)),
                ((38) * (2)),
                ((4) * (12)),
                12,
            )
        });
        (unsafe {
            TextBlitClass::Add(
                &raw mut (*BlitList_31_get_mut()),
                ((264) * (2)),
                ((50) * (2)),
                ((264) * (2)),
                ((50) * (2)),
                ((4) * (12)),
                12,
            )
        });
        (unsafe {
            TextBlitClass::Add(
                &raw mut (*BlitList_31_get_mut()),
                ((275) * (2)),
                ((9) * (2)),
                ((275) * (2)),
                ((9) * (2)),
                64,
                12,
            )
        });
        i = 0;
        'loop_: while ((i) <= (160)) {
            'for_body: {
                (unsafe {
                    crate::rec_set_font_palette(
                        ((*_greenpal_61_get_mut()).as_ptr()
                            as *const c_void),
                    )
                });
                (unsafe {
                    ScoreClass::Count_Up_Print(
                        this,
                        (c"%3d%%".as_ptr()).cast_mut(),
                        i,
                        (leadership as i32),
                        264,
                        26,
                    )
                });
                if ((i) >= (30)) {
                    (unsafe {
                        ScoreClass::Count_Up_Print(
                            this,
                            (c"%3d%%".as_ptr()).cast_mut(),
                            ((i) - (30)),
                            (efficiency as i32),
                            264,
                            38,
                        )
                    });
                }
                if ((i) >= (60)) {
                    (unsafe {
                        ScoreClass::Count_Up_Print(
                            this,
                            (c"%3d".as_ptr()).cast_mut(),
                            scorecounter,
                            (total as i32),
                            264,
                            50,
                        )
                    });
                    scorecounter = ((scorecounter as i64) + ((total) / (100_i64))) as i32;
                }
                (unsafe { ScoreClass::Print_Minutes(this, (minutes as i32)) });
                (unsafe { Call_Back_Delay_86(1) });
                (unsafe {
                    crate::rec_play_sample(
                        (*Beepy6_50_get_mut()),
                        255,
                        (unsafe {
                            OptionsClass::Normalize_Sound(
                                &raw const (*crate::options()),
                                60,
                            )
                        }),
                    )
                });
                if (unsafe { crate::check_key() }) && ((i) < ((max) - (5))) {
                    i = 158;
                    (unsafe { crate::kbd_clear() });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            let _percent: i32 = (total as i32);
            let _max: i32 = (total as i32);
            ScoreClass::Count_Up_Print(this, (c"%3d".as_ptr()).cast_mut(), _percent, _max, 264, 50)
        });
        (unsafe { Call_Back_Delay_86(60) });
        if ((house) == (HousesType_HOUSE_BAD as i32)) {
            (unsafe {
                ScoreClass::Show_Credits(
                    this,
                    house,
                    (*_greenpal_61_get_mut()).as_ptr(),
                )
            });
        }
        (unsafe { Call_Back_Delay_86(60) });
        (unsafe {
            crate::rec_set_logic_page(
                &mut (*(*PseudoSeenBuff_34_get_mut())),
            )
        });
        (unsafe {
            crate::rec_play_sample(
                sfx4,
                255,
                (unsafe {
                    OptionsClass::Normalize_Sound(
                        &raw const (*crate::options()),
                        90,
                    )
                }),
            )
        });
        (unsafe {
            Alloc_Object_59({
                let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
                ScorePrintClass::construct_3(
                    __p,
                    584,
                    (*_casuax_64_get_mut())[(house) as usize],
                    (*_casuay_65_get_mut())[(house) as usize],
                    ((*_redpal_60_get_mut()).as_ptr()
                        as *const c_void),
                    0,
                );
                __p
            })
        });
        (unsafe { Call_Back_Delay_86(9) });
        if ((house) == (HousesType_HOUSE_BAD as i32)) {
            (unsafe {
                Alloc_Object_59({
                    let mut __p: *mut ScorePrintClass =
                        Box::leak(Box::new(std::mem::zeroed()));
                    ScorePrintClass::construct_3(
                        __p,
                        585,
                        200,
                        114,
                        ((*_redpal_60_get_mut()).as_ptr()
                            as *const c_void),
                        0,
                    );
                    __p
                })
            });
            (unsafe { Call_Back_Delay_86(4) });
        }
        (unsafe {
            Alloc_Object_59({
                let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
                ScorePrintClass::construct_3(
                    __p,
                    586,
                    (*_gditxx_66_get_mut())[(house) as usize],
                    (*_gditxy_67_get_mut())[(house) as usize],
                    ((*_redpal_60_get_mut()).as_ptr()
                        as *const c_void),
                    0,
                );
                __p
            })
        });
        (unsafe {
            Alloc_Object_59({
                let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
                ScorePrintClass::construct_3(
                    __p,
                    594,
                    (*_nodtxx_68_get_mut())[(house) as usize],
                    (*_nodtxy_69_get_mut())[(house) as usize],
                    ((*_redpal_60_get_mut()).as_ptr()
                        as *const c_void),
                    0,
                );
                __p
            })
        });
        (unsafe { Call_Back_Delay_86(6) });
        (unsafe {
            crate::rec_set_font_palette(
                ((*_redpal_60_get_mut()).as_ptr()
                    as *const c_void),
            )
        });
        if ((house) == (HousesType_HOUSE_BAD as i32)) {
            (unsafe { ScoreClass::Do_Nod_Casualties_Graph(this) });
        } else {
            (unsafe {
                let _gdikilled: i32 = (((*this).GKilled) + ((*this).CKilled));
                let _nodkilled: i32 = (*this).NKilled;
                ScoreClass::Do_GDI_Graph(this, yellowptr, redptr, _gdikilled, _nodkilled, 88)
            });
        }
        (unsafe {
            crate::rec_set_logic_page(
                &mut (*(*PseudoSeenBuff_34_get_mut())),
            )
        });
        (unsafe {
            crate::rec_play_sample(
                sfx4,
                255,
                (unsafe {
                    OptionsClass::Normalize_Sound(
                        &raw const (*crate::options()),
                        90,
                    )
                }),
            )
        });
        if ((house) == (HousesType_HOUSE_GOOD as i32)) {
            (unsafe {
                Alloc_Object_59({
                    let mut __p: *mut ScorePrintClass =
                        Box::leak(Box::new(std::mem::zeroed()));
                    ScorePrintClass::construct_3(
                        __p,
                        587,
                        144,
                        126,
                        ((*_greenpal_61_get_mut()).as_ptr()
                            as *const c_void),
                        0,
                    );
                    __p
                })
            });
            (unsafe { Call_Back_Delay_86(9) });
        } else {
            (unsafe {
                Alloc_Object_59({
                    let mut __p: *mut ScorePrintClass =
                        Box::leak(Box::new(std::mem::zeroed()));
                    ScorePrintClass::construct_3(
                        __p,
                        588,
                        146,
                        128,
                        ((*_greenpal_61_get_mut()).as_ptr()
                            as *const c_void),
                        0,
                    );
                    __p
                })
            });
            (unsafe {
                Alloc_Object_59({
                    let mut __p: *mut ScorePrintClass =
                        Box::leak(Box::new(std::mem::zeroed()));
                    ScorePrintClass::construct_3(
                        __p,
                        589,
                        146,
                        136,
                        ((*_greenpal_61_get_mut()).as_ptr()
                            as *const c_void),
                        0,
                    );
                    __p
                })
            });
            (unsafe { Call_Back_Delay_86(9) });
            (unsafe {
                Alloc_Object_59({
                    let mut __p: *mut ScorePrintClass =
                        Box::leak(Box::new(std::mem::zeroed()));
                    ScorePrintClass::construct_3(
                        __p,
                        585,
                        200,
                        152,
                        ((*_greenpal_61_get_mut()).as_ptr()
                            as *const c_void),
                        0,
                    );
                    __p
                })
            });
            (unsafe { Call_Back_Delay_86(4) });
        }
        (unsafe {
            Alloc_Object_59({
                let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
                ScorePrintClass::construct_3(
                    __p,
                    586,
                    (*_gditxx_66_get_mut())[(house) as usize],
                    (*_bldggy_70_get_mut())[(house) as usize],
                    ((*_greenpal_61_get_mut()).as_ptr()
                        as *const c_void),
                    0,
                );
                __p
            })
        });
        (unsafe {
            Alloc_Object_59({
                let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
                ScorePrintClass::construct_3(
                    __p,
                    594,
                    (*_gditxx_66_get_mut())[(house) as usize],
                    (*_bldgny_71_get_mut())[(house) as usize],
                    ((*_greenpal_61_get_mut()).as_ptr()
                        as *const c_void),
                    0,
                );
                __p
            })
        });
        (unsafe { Call_Back_Delay_86(7) });
        if ((house) == (HousesType_HOUSE_BAD as i32)) {
            (unsafe { Call_Back_Delay_86(6) });
            (unsafe {
                crate::rec_set_font_palette(
                    ((*_greenpal_61_get_mut()).as_ptr()
                        as *const c_void),
                )
            });
            (unsafe { ScoreClass::Do_Nod_Buildings_Graph(this) });
        } else {
            (unsafe {
                let _gdikilled: i32 = (((*this).GBKilled) + ((*this).CBKilled));
                let _nodkilled: i32 = (*this).NBKilled;
                ScoreClass::Do_GDI_Graph(this, yellowptr, redptr, _gdikilled, _nodkilled, 136)
            });
        }
        'loop_: while (*StillUpdating_40_get_mut()) {
            (unsafe { Call_Back_Delay_86(1) });
        }
        if (unsafe { crate::kbd_check() }) {
            (unsafe { crate::kbd_clear() });
        }
        if ((house) == (HousesType_HOUSE_GOOD as i32)) {
            (unsafe {
                ScoreClass::Show_Credits(
                    this,
                    house,
                    (*_greenpal_61_get_mut()).as_ptr(),
                )
            });
        }
        (unsafe {
            crate::rec_play_sample(
                sfx4,
                255,
                (unsafe {
                    OptionsClass::Normalize_Sound(
                        &raw const (*crate::options()),
                        90,
                    )
                }),
            )
        });
        (unsafe {
            Alloc_Object_59({
                let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
                ScorePrintClass::construct_3(
                    __p,
                    590,
                    28,
                    110,
                    ((*_bluepal_62_get_mut()).as_ptr()
                        as *const c_void),
                    0,
                );
                __p
            })
        });
        (unsafe { Call_Back_Delay_86(9) });
        if !((unsafe { crate::file_is_available(&raw mut file, (false as i32)) }) != 0) {
            (unsafe { crate::file_open(&raw mut file, 2) });
            i = 0;
            'loop_: while ((i) < (7)) {
                'for_body: {
                    hallfame[(i) as usize].name[(0) as usize] = ({
                        hallfame[(i) as usize].score = {
                            hallfame[(i) as usize].level = 0;
                            hallfame[(i) as usize].level
                        };
                        hallfame[(i) as usize].score
                    }
                        as c_char);
                    (unsafe {
                        crate::file_write(&raw mut file, 
                            ((&mut hallfame[(i) as usize] as *mut Fame) as *const c_void),
                            (::std::mem::size_of::<Fame>() as i64),
                        )
                    });
                }
                i.postfix_inc();
            }
            (unsafe { crate::file_close(&raw mut file) });
        }
        (unsafe { crate::file_open(&raw mut file, 1) });
        i = 0;
        'loop_: while ((i) < (7)) {
            'for_body: {
                (unsafe {
                    crate::file_read(&raw mut file, 
                        ((&mut hallfame[(i) as usize] as *mut Fame) as *mut c_void),
                        (::std::mem::size_of::<Fame>() as i64),
                    )
                });
            }
            i.postfix_inc();
        }
        (unsafe { crate::file_close(&raw mut file) });
        if ((hallfame[((7) - (1)) as usize].score as i64) >= (total)) {
            hallfame[((7) - (1)) as usize].score = 0;
        }
        index = 0;
        'loop_: while ((index) < (7)) {
            'for_body: {
                if ((total) > (hallfame[(index) as usize].score as i64)) {
                    if ((index) < ((7) - (1))) {
                        i = ((7) - (1));
                        'loop__2: while ((i) > (index)) {
                            'for_body_2: {
                                hallfame[(i) as usize] = hallfame[((i) - (1)) as usize];
                            }
                            i.postfix_dec();
                        }
                    }
                    hallfame[(index) as usize].score = (total as i32);
                    hallfame[(index) as usize].level =
                        ((*crate::scenario()) as i32);
                    {
                        let mut __tmp_1 = {
                            (hallfame[(index) as usize].name.as_mut_ptr() as *mut c_void)
                        };
                        let mut byte_0 = __tmp_1 as *mut u8;
                        for offset in 0..(::std::mem::size_of::<[c_char; 12]>() as usize)
                            .wrapping_sub(1_usize)
                        {
                            *byte_0.offset(offset as isize) = ((' ' as c_char) as i32) as u8;
                        }
                        __tmp_1
                    };
                    hallfame[(index) as usize].name
                        [((::std::mem::size_of::<[c_char; 12]>() as usize)
                            .wrapping_sub(1_usize))] = (0 as c_char);
                    break 'loop_;
                }
            }
            index.postfix_inc();
        }
        (unsafe {
            crate::rec_set_logic_page(
                &mut (*(*PseudoSeenBuff_34_get_mut())),
            )
        });
        i = 0;
        'loop_: while ((i) < (7)) {
            'for_body: {
                (unsafe {
                    Alloc_Object_59({
                        let mut __p: *mut ScorePrintClass =
                            Box::leak(Box::new(std::mem::zeroed()));
                        ScorePrintClass::construct_4(
                            __p,
                            (hallfame[(i) as usize].name.as_mut_ptr() as *const c_void),
                            19,
                            ((120) + ((i) * (8))),
                            ((*_bluepal_62_get_mut()).as_ptr()
                                as *const c_void),
                            0,
                        );
                        __p
                    })
                });
                if (hallfame[(i) as usize].score != 0) {
                    let mut str: *mut c_char = ((unsafe {
                        crate::rec_get_buffer(
                            &raw mut (*crate::sysmem_page()),
                        )
                    }) as *mut c_char)
                        .offset(((i) * (32)) as isize);
                    (unsafe {
                        cnc_sprintf(
                            str,
                            c"%d".as_ptr(),
                            Box::new([(hallfame[(i) as usize].score).into()]),
                        )
                    });
                    (unsafe {
                        Alloc_Object_59({
                            let mut __p: *mut ScorePrintClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            ScorePrintClass::construct_4(
                                __p,
                                (str as *const c_void),
                                ((19) + ((6) * (15))),
                                ((120) + ((i) * (8))),
                                ((*_bluepal_62_get_mut())
                                    .as_ptr()
                                    as *const c_void),
                                12,
                            );
                            __p
                        })
                    });
                    if ((hallfame[(i) as usize].level) < (20)) {
                        (unsafe {
                            cnc_sprintf(
                                str.offset((16) as isize),
                                c"%d".as_ptr(),
                                Box::new([(hallfame[(i) as usize].level).into()]),
                            )
                        });
                    } else {
                        (unsafe { cnc_strcpy(str.offset((16) as isize), c"**".as_ptr()) });
                    }
                    (unsafe {
                        Alloc_Object_59({
                            let mut __p: *mut ScorePrintClass =
                                Box::leak(Box::new(std::mem::zeroed()));
                            ScorePrintClass::construct_4(
                                __p,
                                (str.offset((16) as isize) as *const c_void),
                                ((19) + ((6) * (12))),
                                ((120) + ((i) * (8))),
                                ((*_bluepal_62_get_mut())
                                    .as_ptr()
                                    as *const c_void),
                                12,
                            );
                            __p
                        })
                    });
                    (unsafe { Call_Back_Delay_86(13) });
                }
            }
            i.postfix_inc();
        }
        'loop_: while (*StillUpdating_40_get_mut()) {
            (unsafe { Call_Back_Delay_86(1) });
        }
        (unsafe { crate::kbd_clear() });
        if ((index) < (7)) {
            (unsafe {
                let _str: *mut c_char = hallfame[(index) as usize].name.as_mut_ptr();
                let _ypos: i32 = ((120) + ((index) * (8)));
                ScoreClass::Input_Name(
                    this,
                    _str,
                    19,
                    _ypos,
                    (*_bluepal_62_get_mut()).as_ptr(),
                )
            });
            (unsafe { crate::file_open(&raw mut file, 2) });
            i = 0;
            'loop_: while ((i) < (7)) {
                'for_body: {
                    (unsafe {
                        crate::file_write(&raw mut file, 
                            ((&mut hallfame[(i) as usize] as *mut Fame) as *const c_void),
                            (::std::mem::size_of::<Fame>() as i64),
                        )
                    });
                }
                i.postfix_inc();
            }
            (unsafe { crate::file_close(&raw mut file) });
        } else {
            (unsafe {
                Alloc_Object_59({
                    let mut __p: *mut ScorePrintClass =
                        Box::leak(Box::new(std::mem::zeroed()));
                    ScorePrintClass::construct_3(
                        __p,
                        576,
                        149,
                        190,
                        ((*_yellowpal_63_get_mut()).as_ptr()
                            as *const c_void),
                        0,
                    );
                    __p
                })
            });
            (unsafe { Cycle_Wait_Click_91() });
        }
        (unsafe { crate::kbd_clear() });
        i = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if !((*ScoreObjs_39_get_mut())[(i) as usize])
                    .is_null()
                {
                    {
                        let mut __p = (*ScoreObjs_39_get_mut())
                            [(i) as usize];
                        if !__p.is_null() {
                            
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    (*ScoreObjs_39_get_mut())[(i) as usize] =
                        std::ptr::null_mut();
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            crate::rec_fade_palette_to(
                (*crate::black_palette()),
                ((60) / (8)),
                None,
            )
        });
        (unsafe {
            crate::rec_clear_page(
                &raw mut (*crate::visible_page()),
                0_u8,
            )
        });
        (unsafe { crate::rec_show_mouse() });
        (unsafe {
            crate::rec_queue_song(
                &raw mut (*crate::theme()),
                (-1_i32),
            )
        });
        (unsafe {
            crate::rec_fade_palette_to(
                (*crate::black_palette()),
                ((60) / (8)),
                None,
            )
        });
        (unsafe {
            crate::rec_clear_page(
                &raw mut (*crate::visible_page()),
                0_u8,
            )
        });
        (unsafe {
            crate::rec_set_palette((*crate::game_palette()))
        });
        (unsafe { crate::rec_set_font((oldfont).cast_const()) });
        (*crate::font_x_spacing()) = oldfontxspacing;
        (*ControlQ_51_get_mut()) = 0;
        (unsafe {
            crate::rec_set_logic_page(&mut (*crate::seen_buff()))
        });
        {
            let mut __p = (*PseudoSeenBuff_34_get_mut());
            if !__p.is_null() {
                
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        {
            let mut __p = (*TextPrintBuffer_30_get_mut());
            if !__p.is_null() {
                
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*TextPrintBuffer_30_get_mut()) = std::ptr::null_mut();
        (unsafe {
            TextBlitClass::Clear(
                &raw mut (*BlitList_31_get_mut()),
            )
        });
        (unsafe { crate::rec_enable_uncompressed_shapes() });
    }
unsafe fn Do_Nod_Buildings_Graph(this: *mut Self) {
        let mut shapenum: i32 = 0_i32;
        let mut ramboclass: *const InfantryTypeClass = std::ptr::null();
        let mut factptr: *const c_void =
            (unsafe { crate::mix_retrieve(c"FACT.SHP".as_ptr()) });
        let mut rmboptr: *const c_void =
            (unsafe { crate::mix_retrieve(c"RMBO.SHP".as_ptr()) });
        let mut fball1ptr: *const c_void =
            (unsafe { crate::mix_retrieve(c"FBALL1.SHP".as_ptr()) });
        ramboclass = (unsafe { crate::infantry_as_reference(InfantryType_INFANTRY_E5) });
        (unsafe {
            crate::rec_blit_0(
                &raw mut (*(*PseudoSeenBuff_34_get_mut())),
                &mut (*crate::sysmem_page()),
            )
        });
        (unsafe {
            crate::rec_set_logic_page(&mut (*crate::sysmem_page()))
        });
        (unsafe { Call_Back_Delay_86(30) });
        (unsafe {
            TextBlitClass::Add(
                &raw mut (*BlitList_31_get_mut()),
                ((2) * ((256) + (8))),
                ((2) * (128)),
                ((2) * ((256) + (8))),
                ((2) * (128)),
                ((5) * (12)),
                12,
            )
        });
        (unsafe {
            TextBlitClass::Add(
                &raw mut (*BlitList_31_get_mut()),
                ((2) * ((256) + (8))),
                ((2) * ((128) + (12))),
                ((2) * ((256) + (8))),
                ((2) * ((128) + (12))),
                ((5) * (12)),
                12,
            )
        });
        (unsafe {
            TextBlitClass::Add(
                &raw mut (*BlitList_31_get_mut()),
                ((2) * ((256) + (8))),
                ((2) * ((128) + (24))),
                ((2) * ((256) + (8))),
                ((2) * ((128) + (24))),
                ((5) * (12)),
                12,
            )
        });
        (unsafe {
            crate::rec_print_int(
                &raw mut (*(*TextPrintBuffer_30_get_mut())),
                0,
                (((256) + (8)) * (2)),
                ((128) * (2)),
                0,
                0,
            )
        });
        (unsafe {
            crate::rec_print_int(
                &raw mut (*(*TextPrintBuffer_30_get_mut())),
                0,
                (((256) + (8)) * (2)),
                (((128) + (12)) * (2)),
                0,
                0,
            )
        });
        (unsafe {
            crate::rec_print_int(
                &raw mut (*(*TextPrintBuffer_30_get_mut())),
                0,
                (((256) + (8)) * (2)),
                (((128) + (24)) * (2)),
                0,
                0,
            )
        });
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < (98)) {
            'for_body: {
                (unsafe {
                    let _dest: *mut GraphicViewPortClass = crate::sysmem_page() as *mut GraphicViewPortClass;
                    crate::rec_blit_1(
                        &raw mut (*crate::sysmem_page()),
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
                        (unsafe { crate::rec_sound_effect(39, 255, 0) });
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
                            ((256) | (16)),
                            ((*ScoreRemapBldg_55_get_mut())
                                .as_ptr() as *const c_void),
                            ((*crate::map())
                                .UnitShadow
                                .as_mut_ptr()
                                as *const c_void),
                        )
                    });
                }
                if ((i) >= (61)) {
                    let mut firecount: i32 = (unsafe { crate::shape_count(fball1ptr) });
                    let mut shapeindex: i32 = (((i) - (61)) >> (1));
                    if ((shapeindex) < (firecount)) {
                        (unsafe {
                            crate::rec_draw_shape(
                                fball1ptr,
                                shapeindex,
                                10,
                                10,
                                0,
                                (((256) | (32)) | (16)),
                                ((*ScoreRemapFBall_56_get_mut())
                                .as_ptr()
                                    as *const c_void),
                                std::ptr::null(),
                            )
                        });
                    }
                    if ((i) > (64)) {
                        shapeindex = (((i) - (64)) >> (1));
                        if ((shapeindex) < (firecount)) {
                            (unsafe {
                                crate::rec_draw_shape(
                                    fball1ptr,
                                    shapeindex,
                                    50,
                                    30,
                                    0,
                                    (((256) | (32)) | (16)),
                                    ((*ScoreRemapFBall_56_get_mut())
                                    .as_ptr()
                                        as *const c_void),
                                    std::ptr::null(),
                                )
                            });
                        }
                    }
                }
                (unsafe {
                    let _shapenum: i32 = ((((*ramboclass).DoControls[(DoType_DO_WALK) as usize]
                        .Frame)
                        + (((*ramboclass).DoControls[(DoType_DO_WALK) as usize].Jump as i32)
                            * (6)))
                        + (((i) >> (1))
                            % ((*ramboclass).DoControls[(DoType_DO_WALK) as usize].Count as i32)));
                    let _x: i32 = ((i) + (32));
                    crate::rec_draw_shape(
                        rmboptr,
                        _shapenum,
                        _x,
                        40,
                        0,
                        (((256) | (32)) | (16)),
                        ((*ScoreRemapYellow_54_get_mut())
                            .as_ptr() as *const c_void),
                        ((*crate::map())
                            .UnitShadow
                            .as_mut_ptr() as *const c_void),
                    )
                });
                (unsafe {
                    crate::rec_blit_1(
                        &raw mut (*crate::sysmem_page()),
                        &mut (*(*PseudoSeenBuff_34_get_mut())),
                        0,
                        0,
                        256,
                        128,
                        ((320) - (256)),
                        48,
                    )
                });
                (unsafe {
                    crate::rec_interpolate_2x_scale(
                        (*PseudoSeenBuff_34_get_mut()),
                        (&raw mut (*crate::hid_page())
                            as *mut GraphicViewPortClass),
                        std::ptr::null(),
                    )
                });
                (unsafe {
                    TextBlitClass::Update(
                        &raw mut (*BlitList_31_get_mut()),
                    )
                });
                (unsafe {
                    crate::rec_draw_mouse(
                        &raw mut (*(*crate::ww_mouse())),
                        (&raw mut (*crate::hid_page())
                            as *mut GraphicViewPortClass),
                    )
                });
                (unsafe { crate::rec_blit_hid_page_to_seen_buff() });
                (unsafe {
                    crate::rec_erase_mouse(
                        &raw mut (*(*crate::ww_mouse())),
                        (&raw mut (*crate::hid_page())
                            as *mut GraphicViewPortClass),
                        1,
                    )
                });
                if !(unsafe { crate::check_key() }) {
                    (unsafe { Call_Back_Delay_86(1) });
                }
            }
            i.postfix_inc();
        }
        i = (if (((*this).GBKilled) > ((*this).NBKilled)) {
            ((*this).GBKilled)
        } else {
            ((*this).NBKilled)
        });
        i = (if ((i) > ((*this).CBKilled)) {
            (i)
        } else {
            ((*this).CBKilled)
        });
        {
            let mut q: i32 = 0;
            'loop_: while ((q) <= (i)) {
                'for_body: {
                    (unsafe {
                        let _max: i32 = (*this).GBKilled;
                        ScoreClass::Count_Up_Print(
                            this,
                            (c"%d".as_ptr()).cast_mut(),
                            q,
                            _max,
                            ((256) + (8)),
                            128,
                        )
                    });
                    (unsafe {
                        let _max: i32 = (*this).NBKilled;
                        ScoreClass::Count_Up_Print(
                            this,
                            (c"%d".as_ptr()).cast_mut(),
                            q,
                            _max,
                            ((256) + (8)),
                            ((128) + (12)),
                        )
                    });
                    (unsafe {
                        let _max: i32 = (*this).CBKilled;
                        ScoreClass::Count_Up_Print(
                            this,
                            (c"%d".as_ptr()).cast_mut(),
                            q,
                            _max,
                            ((256) + (8)),
                            ((128) + (24)),
                        )
                    });
                    if !(unsafe { crate::check_key() }) {
                        (unsafe {
                            crate::rec_play_sample(
                                (*Beepy6_50_get_mut()),
                                255,
                                (unsafe {
                                    OptionsClass::Normalize_Sound(
                                        &raw const (*crate::options()),
                                        110,
                                    )
                                }),
                            )
                        });
                        (unsafe { Call_Back_Delay_86(1) });
                    }
                }
                q.postfix_inc();
            }
        }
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
        let mut max: i32 = 0_i32;
        let mut gdikilled: i32 = gkilled;
        let mut nodkilled: i32 = nkilled;
        max = (if ((gdikilled) > (nodkilled)) {
            (gdikilled)
        } else {
            (nodkilled)
        });
        if !(max != 0) {
            max = 1;
        }
        gdikilled = (((gdikilled) * (119)) / (max));
        nodkilled = (((nodkilled) * (119)) / (max));
        if ((max) < (20)) {
            gdikilled = ((gkilled) * (5));
            nodkilled = ((nkilled) * (5));
        }
        max = (if ((gdikilled) > (nodkilled)) {
            (gdikilled)
        } else {
            (nodkilled)
        });
        if !(max != 0) {
            max = 1;
        }
        (unsafe {
            crate::rec_set_logic_page(&mut (*crate::sysmem_page()))
        });
        (unsafe {
            crate::rec_fill_rect(
                &raw mut (*crate::sysmem_page()),
                0,
                0,
                124,
                9,
                0_u8,
            )
        });
        (unsafe { crate::rec_draw_shape(redptr, 120, 0, 0, 0, 16, std::ptr::null(), std::ptr::null()) });
        (unsafe {
            crate::rec_set_logic_page((*PseudoSeenBuff_34_get_mut()))
        });
        (unsafe {
            let _y: i32 = ((2) * ((ypos) + (2)));
            let _dy: i32 = ((2) * ((ypos) + (2)));
            TextBlitClass::Add(
                &raw mut (*BlitList_31_get_mut()),
                ((2) * (297)),
                _y,
                ((2) * (297)),
                _dy,
                ((5) * (12)),
                12,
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
                            172,
                            ypos,
                            0,
                            16,
                            std::ptr::null(),
                            std::ptr::null(),
                        )
                    });
                } else {
                    (unsafe {
                        crate::rec_blit_1(
                            &raw mut (*crate::sysmem_page()),
                            &mut (*(*PseudoSeenBuff_34_get_mut())),
                            0,
                            0,
                            172,
                            ypos,
                            ((3) + (gdikilled)),
                            9,
                        )
                    });
                }
                (unsafe {
                    let _percent: i32 = (((i) * (gkilled)) / (max));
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
                if !(unsafe { crate::check_key() }) {
                    (unsafe {
                        crate::rec_play_sample(
                            (*Beepy6_50_get_mut()),
                            255,
                            (unsafe {
                                OptionsClass::Normalize_Sound(
                                    &raw const (*crate::options()),
                                    110,
                                )
                            }),
                        )
                    });
                    (unsafe { Call_Back_Delay_86(2) });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            crate::rec_draw_shape(
                yellowptr,
                gdikilled,
                172,
                ypos,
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
        if !(unsafe { crate::check_key() }) {
            (unsafe { Call_Back_Delay_86(40) });
        }
        (unsafe {
            let _y: i32 = ((2) * ((ypos) + (14)));
            let _dy: i32 = ((2) * ((ypos) + (14)));
            TextBlitClass::Add(
                &raw mut (*BlitList_31_get_mut()),
                ((2) * (297)),
                _y,
                ((2) * (297)),
                _dy,
                ((5) * (12)),
                12,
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
                            172,
                            ((ypos) + (12)),
                            0,
                            16,
                            std::ptr::null(),
                            std::ptr::null(),
                        )
                    });
                } else {
                    (unsafe {
                        crate::rec_blit_1(
                            &raw mut (*crate::sysmem_page()),
                            &mut (*(*PseudoSeenBuff_34_get_mut())),
                            0,
                            0,
                            172,
                            ((ypos) + (12)),
                            ((3) + (nodkilled)),
                            9,
                        )
                    });
                }
                (unsafe {
                    let _percent: i32 = (((i) * (nkilled)) / (max));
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
                if !(unsafe { crate::check_key() }) {
                    (unsafe {
                        crate::rec_play_sample(
                            (*Beepy6_50_get_mut()),
                            255,
                            (unsafe {
                                OptionsClass::Normalize_Sound(
                                    &raw const (*crate::options()),
                                    110,
                                )
                            }),
                        )
                    });
                    (unsafe { Call_Back_Delay_86(2) });
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            crate::rec_draw_shape(
                redptr,
                nodkilled,
                172,
                ((ypos) + (12)),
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
        if !(unsafe { crate::check_key() }) {
            (unsafe { Call_Back_Delay_86(40) });
        }
    }
unsafe fn Do_Nod_Casualties_Graph(this: *mut Self) {
        let mut i: i32 = 0_i32;
        let mut gdikilled: i32 = 0_i32;
        let mut nodkilled: i32 = 0_i32;
        let mut civkilled: i32 = 0_i32;
        let mut max: i32 = 0_i32;
        let mut e1ptr: *const c_void =
            (unsafe { crate::mix_retrieve(c"E1.SHP".as_ptr()) });
        let mut c1ptr: *const c_void =
            (unsafe { crate::mix_retrieve(c"C1.SHP".as_ptr()) });
        gdikilled = (*this).GKilled;
        nodkilled = (*this).NKilled;
        civkilled = (*this).CKilled;
        max = (if ((gdikilled) > (nodkilled)) {
            (gdikilled)
        } else {
            (nodkilled)
        });
        max = (if ((max) > (civkilled)) {
            (max)
        } else {
            (civkilled)
        });
        if !(max != 0) {
            max = 1;
        }
        if (((gdikilled) > ((318) - (266))) || ((nodkilled) > ((318) - (266))))
            || ((civkilled) > ((318) - (266)))
        {
            gdikilled = (((gdikilled) * ((318) - (266))) / (max));
            nodkilled = (((nodkilled) * ((318) - (266))) / (max));
            civkilled = (((civkilled) * ((318) - (266))) / (max));
        }
        max = (if ((gdikilled) > (nodkilled)) {
            (gdikilled)
        } else {
            (nodkilled)
        });
        max = (if ((max) > (civkilled)) {
            (max)
        } else {
            (civkilled)
        });
        if !(max != 0) {
            max = 1;
        }
        let mut q: i32 = ((15) / (3));
        let mut r: i32 = ((q) * (2));
        i = 0;
        'loop_: while ((i) < ((15) / (3))) {
            'for_body: {
                (*InfantryMan_48_get_mut())
                    [((i) + (0)) as usize]
                    .xpos = {
                    (*InfantryMan_48_get_mut())
                        [((i) + (q)) as usize]
                        .xpos = {
                        (*InfantryMan_48_get_mut())
                            [((i) + (r)) as usize]
                            .xpos = (((i) * (10)) + (7));
                        (*InfantryMan_48_get_mut())
                            [((i) + (r)) as usize]
                            .xpos
                    };
                    (*InfantryMan_48_get_mut())
                        [((i) + (q)) as usize]
                        .xpos
                };
                (*InfantryMan_48_get_mut())
                    [((i) + (0)) as usize]
                    .ypos = 11;
                (*InfantryMan_48_get_mut())
                    [((i) + (q)) as usize]
                    .ypos = 21;
                (*InfantryMan_48_get_mut())
                    [((i) + (r)) as usize]
                    .ypos = 31;
                (*InfantryMan_48_get_mut())
                    [((i) + (0)) as usize]
                    .shapefile = {
                    (*InfantryMan_48_get_mut())
                        [((i) + (q)) as usize]
                        .shapefile = e1ptr;
                    (*InfantryMan_48_get_mut())
                        [((i) + (q)) as usize]
                        .shapefile
                };
                (*InfantryMan_48_get_mut())
                    [((i) + (r)) as usize]
                    .shapefile = c1ptr;
                (*InfantryMan_48_get_mut())
                    [((i) + (0)) as usize]
                    .remap = ((*ScoreRemapYellow_54_get_mut())
                    .as_ptr() as *const c_void);
                (*InfantryMan_48_get_mut())
                    [((i) + (q)) as usize]
                    .remap = ((*ScoreRemapGrey_53_get_mut())
                    .as_ptr() as *const c_void);
                (*InfantryMan_48_get_mut())
                    [((i) + (r)) as usize]
                    .remap = ((*RemapCiv_52_get_mut())
                    .as_mut_ptr() as *const c_void);
                (*InfantryMan_48_get_mut())
                    [((i) + (0)) as usize]
                    .anim = {
                    (*InfantryMan_48_get_mut())
                        [((i) + (q)) as usize]
                        .anim = {
                        (*InfantryMan_48_get_mut())
                            [((i) + (r)) as usize]
                            .anim = 0;
                        (*InfantryMan_48_get_mut())
                            [((i) + (r)) as usize]
                            .anim
                    };
                    (*InfantryMan_48_get_mut())
                        [((i) + (q)) as usize]
                        .anim
                };
                (*InfantryMan_48_get_mut())
                    [((i) + (0)) as usize]
                    .stage = {
                    (*InfantryMan_48_get_mut())
                        [((i) + (q)) as usize]
                        .stage = {
                        (*InfantryMan_48_get_mut())
                            [((i) + (r)) as usize]
                            .stage = 0;
                        (*InfantryMan_48_get_mut())
                            [((i) + (r)) as usize]
                            .stage
                    };
                    (*InfantryMan_48_get_mut())
                        [((i) + (q)) as usize]
                        .stage
                };
                (*InfantryMan_48_get_mut())
                    [((i) + (0)) as usize]
                    .delay = {
                    (*InfantryMan_48_get_mut())
                        [((i) + (q)) as usize]
                        .delay = {
                        (*InfantryMan_48_get_mut())
                            [((i) + (r)) as usize]
                            .delay = (((unsafe { crate::score_random() }) & (31)) as c_char);
                        (*InfantryMan_48_get_mut())
                            [((i) + (r)) as usize]
                            .delay
                    };
                    (*InfantryMan_48_get_mut())
                        [((i) + (q)) as usize]
                        .delay
                };
                (*InfantryMan_48_get_mut())
                    [((i) + (0)) as usize]
                    .Class = {
                    (*InfantryMan_48_get_mut())
                        [((i) + (q)) as usize]
                        .Class =
                        (unsafe { crate::infantry_as_reference(InfantryType_INFANTRY_E1) });
                    (*InfantryMan_48_get_mut())
                        [((i) + (q)) as usize]
                        .Class
                };
                (*InfantryMan_48_get_mut())
                    [((i) + (r)) as usize]
                    .Class = (unsafe { crate::infantry_as_reference(InfantryType_INFANTRY_C1) });
            }
            i.postfix_inc();
        }
        (unsafe { Draw_InfantryMen_99() });
        (unsafe {
            crate::rec_blit_1(
                &raw mut (*crate::sysmem_page()),
                &mut (*(*PseudoSeenBuff_34_get_mut())),
                0,
                0,
                266,
                88,
                ((320) - (266)),
                34,
            )
        });
        (unsafe {
            crate::rec_interpolate_2x_scale(
                (*PseudoSeenBuff_34_get_mut()),
                (&raw mut (*crate::hid_page())
                    as *mut GraphicViewPortClass),
                std::ptr::null(),
            )
        });
        (unsafe {
            TextBlitClass::Update(
                &raw mut (*BlitList_31_get_mut()),
            )
        });
        (unsafe {
            crate::rec_draw_mouse(
                &raw mut (*(*crate::ww_mouse())),
                (&raw mut (*crate::hid_page())
                    as *mut GraphicViewPortClass),
            )
        });
        (unsafe { crate::rec_blit_hid_page_to_seen_buff() });
        (unsafe {
            crate::rec_erase_mouse(
                &raw mut (*(*crate::ww_mouse())),
                (&raw mut (*crate::hid_page())
                    as *mut GraphicViewPortClass),
                1,
            )
        });
        (unsafe { Call_Back_Delay_86(40) });
        (unsafe {
            TextBlitClass::Add(
                &raw mut (*BlitList_31_get_mut()),
                ((2) * ((184) + (64))),
                ((2) * ((88) + (2))),
                ((2) * ((184) + (64))),
                ((2) * ((88) + (2))),
                ((5) * (12)),
                12,
            )
        });
        (unsafe {
            TextBlitClass::Add(
                &raw mut (*BlitList_31_get_mut()),
                ((2) * ((184) + (64))),
                ((2) * ((88) + (14))),
                ((2) * ((184) + (64))),
                ((2) * ((88) + (14))),
                ((5) * (12)),
                12,
            )
        });
        (unsafe {
            TextBlitClass::Add(
                &raw mut (*BlitList_31_get_mut()),
                ((2) * ((184) + (64))),
                ((2) * ((88) + (26))),
                ((2) * ((184) + (64))),
                ((2) * ((88) + (26))),
                ((5) * (12)),
                12,
            )
        });
        i = 1;
        'loop_: while ((i) <= (max)) {
            'for_body: {
                {
                    let mut q: i32 = 0;
                    'loop__3: while ((q) < (3)) {
                        'for_body_3: {
                            (unsafe { Draw_InfantryMen_99() });
                            (unsafe { Draw_Bar_Graphs_100(i, gdikilled, nodkilled, civkilled) });
                            (unsafe {
                                crate::rec_blit_1(
                                    &raw mut (*crate::sysmem_page()),
                                    &mut (*(*PseudoSeenBuff_34_get_mut())),
                                    0,
                                    0,
                                    266,
                                    88,
                                    ((320) - (266)),
                                    34,
                                )
                            });
                            (unsafe {
                                let _percent: i32 = (((i) * ((*this).GKilled)) / (max));
                                let _max: i32 = (*this).GKilled;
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
                                let _percent: i32 = (((i) * ((*this).NKilled)) / (max));
                                let _max: i32 = (*this).NKilled;
                                ScoreClass::Count_Up_Print(
                                    this,
                                    (c"%d".as_ptr()).cast_mut(),
                                    _percent,
                                    _max,
                                    ((184) + (64)),
                                    ((88) + (14)),
                                )
                            });
                            (unsafe {
                                let _percent: i32 = (((i) * ((*this).CKilled)) / (max));
                                let _max: i32 = (*this).CKilled;
                                ScoreClass::Count_Up_Print(
                                    this,
                                    (c"%d".as_ptr()).cast_mut(),
                                    _percent,
                                    _max,
                                    ((184) + (64)),
                                    ((88) + (26)),
                                )
                            });
                            if !(unsafe { crate::check_key() }) {
                                (unsafe { Call_Back_Delay_86(3) });
                            }
                        }
                        q.postfix_inc();
                    }
                }
                (unsafe {
                    crate::rec_play_sample(
                        (*Beepy6_50_get_mut()),
                        255,
                        (unsafe {
                            OptionsClass::Normalize_Sound(
                                &raw const (*crate::options()),
                                110,
                            )
                        }),
                    )
                });
            }
            i.postfix_inc();
        }
        if (unsafe { crate::check_key() }) {
            (unsafe { crate::kbd_clear() });
        }
        (unsafe {
            let _percent: i32 = (*this).GKilled;
            let _max: i32 = (*this).GKilled;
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
            let _percent: i32 = (*this).NKilled;
            let _max: i32 = (*this).NKilled;
            ScoreClass::Count_Up_Print(
                this,
                (c"%d".as_ptr()).cast_mut(),
                _percent,
                _max,
                ((184) + (64)),
                ((88) + (14)),
            )
        });
        (unsafe {
            let _percent: i32 = (*this).CKilled;
            let _max: i32 = (*this).CKilled;
            ScoreClass::Count_Up_Print(
                this,
                (c"%d".as_ptr()).cast_mut(),
                _percent,
                _max,
                ((184) + (64)),
                ((88) + (26)),
            )
        });
        let mut k: i32 = 1;
        'loop_: while (k != 0) {
            i = {
                k = 0;
                k
            };
            'loop__4: while ((i) < (15)) {
                'for_body: {
                    if (((*InfantryMan_48_get_mut())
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
                (unsafe { Draw_InfantryMen_99() });
            }
            (unsafe { Draw_Bar_Graphs_100(max, gdikilled, nodkilled, civkilled) });
            (unsafe {
                crate::rec_blit_1(
                    &raw mut (*crate::sysmem_page()),
                    &mut (*(*PseudoSeenBuff_34_get_mut())),
                    0,
                    0,
                    266,
                    88,
                    ((320) - (266)),
                    34,
                )
            });
            (unsafe { Call_Back_Delay_86(1) });
        }
    }
unsafe fn Show_Credits(this: *mut Self, mut house: i32, mut pal: *const c_char) {
        let mut credobj: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut min: i32 = 0_i32;
        let mut add: i32 = 0_i32;
        let mut credshape: *const c_void =
            (unsafe { crate::mix_retrieve(c"CREDS.SHP".as_ptr()) });
        (unsafe {
            Alloc_Object_59({
                let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
                ScorePrintClass::construct_3(
                    __p,
                    591,
                    (*_credtx_105_get_mut())[(house) as usize],
                    (*_credty_106_get_mut())[(house) as usize],
                    (pal as *const c_void),
                    0,
                );
                __p
            })
        });
        (unsafe { Call_Back_Delay_86(15) });
        credobj = (unsafe {
            Alloc_Object_59({
                let mut __p: *mut ScoreCredsClass = Box::leak(Box::new(std::mem::zeroed()));
                ScoreCredsClass::construct(
                    __p,
                    (*_credsx_101_get_mut())[(house) as usize],
                    (*_credsy_102_get_mut())[(house) as usize],
                    credshape,
                    32,
                    2,
                );
                __p
            })
        });
        min = (((unsafe {
            crate::house_available_money(
                &raw const (*(*crate::player_ptr())
                    .cast_const()),
            )
        }) / (100_i64)) as i32);
        i = -50_i32;
        (unsafe {
            let _x: i32 = ((2)
                * ((*_credpx_103_get_mut())
                    [(house) as usize]));
            let _y: i32 = ((2)
                * ((*_credpy_104_get_mut())
                    [(house) as usize]));
            let _dx: i32 = ((2)
                * ((*_credpx_103_get_mut())
                    [(house) as usize]));
            let _dy: i32 = ((2)
                * ((*_credpy_104_get_mut())
                    [(house) as usize]));
            TextBlitClass::Add(
                &raw mut (*BlitList_31_get_mut()),
                _x,
                _y,
                _dx,
                _dy,
                ((5) * (12)),
                12,
            )
        });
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
                > (1000_i64))
            {
                add += 30;
            }
            if ((add) < (min)) {
                add = min;
            }
            i += add;
            if ((i) < (0)) {
                i = 0;
            }
            (unsafe { crate::rec_set_font_palette((pal as *const c_void)) });
            (unsafe {
                let _xpos: i32 =
                    (*_credpx_103_get_mut())[(house) as usize];
                let _ypos: i32 =
                    (*_credpy_104_get_mut())[(house) as usize];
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
            (unsafe { Call_Back_Delay_86(2) });
            if (unsafe { crate::check_key() }) {
                i = (((unsafe {
                    crate::house_available_money(
                        &raw const (*(*crate::player_ptr())
                        .cast_const()),
                    )
                }) - (5_i64)) as i32);
                (unsafe { crate::kbd_clear() });
            }
        }
        'loop_: while (((*((*ScoreObjs_39_get_mut())
            [(credobj) as usize] as *mut ScoreTimeClass))
            .Stage)
            >= (20))
            && (!((*ControlQ_51_get_mut()) != 0))
        {
            (unsafe { Call_Back_Delay_86(1) });
        }
        {
            let mut __p =
                (*ScoreObjs_39_get_mut())[(credobj) as usize];
            if !__p.is_null() {
                
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*ScoreObjs_39_get_mut())[(credobj) as usize] =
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
                    (unsafe { crate::text_string(592) }),
                    Box::new([((minutes) / (60)).into(), ((minutes) % (60)).into()]),
                )
            });
        } else {
            (unsafe {
                cnc_sprintf(
                    str.as_mut_ptr(),
                    (unsafe { crate::text_string(593) }),
                    Box::new([(minutes).into()]),
                )
            });
        }
        (unsafe {
            crate::rec_print_text(
                &raw mut (*(*TextPrintBuffer_30_get_mut())),
                (str.as_mut_ptr()).cast_const(),
                ((275) * (2)),
                ((9) * (2)),
                0,
                0,
            )
        });
    }
unsafe fn Count_Up_Print(
        this: *mut Self,
        mut str: *mut c_char,
        mut percent: i32,
        mut max: i32,
        mut xpos: i32,
        mut ypos: i32,
    ) {
        let mut destbuf: [c_char; 64] = [(0 as c_char); 64];
        let mut width: i32 = 0_i32;
        (unsafe {
            cnc_sprintf(
                destbuf.as_mut_ptr(),
                (str).cast_const(),
                Box::new([(if ((percent) <= (max)) { percent } else { max }).into()]),
            )
        });
        width =
            (((cnc_strlen((destbuf.as_mut_ptr()).cast_const())).wrapping_mul(7_usize)) as i32);
        (unsafe {
            let _sx: i32 = ((xpos) * (2));
            let _sy: i32 = ((ypos) * (2));
            let _dx: i32 = (((xpos) + (width)) * (2));
            let _dy: i32 = (((ypos) + (7)) * (2));
            crate::rec_fill_rect(
                &raw mut (*(*TextPrintBuffer_30_get_mut())),
                _sx,
                _sy,
                _dx,
                _dy,
                12_u8,
            )
        });
        (unsafe {
            crate::rec_print_text(
                &raw mut (*(*TextPrintBuffer_30_get_mut())),
                (destbuf.as_mut_ptr()).cast_const(),
                ((xpos) * (2)),
                ((ypos) * (2)),
                15,
                0,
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
        let mut key: i32 = 0_i32;
        let mut ascii: i32 = 0_i32;
        let mut index: i32 = 0;
        let mut keystrok: *const c_void =
            (unsafe { crate::mix_retrieve(c"KEYSTROK.AUD".as_ptr()) });
        (unsafe {
            crate::rec_blit_0(
                &raw mut (*(*PseudoSeenBuff_34_get_mut())),
                &mut (*crate::sysmem_page()),
            )
        });
        let mut __do_while = true;
        'loop_: while __do_while || ((key) != (4109)) {
            __do_while = false;
            (unsafe { crate::rec_call_back() });
            (unsafe { Animate_Score_Objs_108() });
            (unsafe { Animate_Cursor_109(index, ypos) });
            (unsafe {
                crate::rec_interpolate_2x_scale(
                    (*PseudoSeenBuff_34_get_mut()),
                    (&raw mut (*crate::hid_page())
                        as *mut GraphicViewPortClass),
                    std::ptr::null(),
                )
            });
            (unsafe {
                TextBlitClass::Update(
                    &raw mut (*BlitList_31_get_mut()),
                )
            });
            (unsafe { crate::rec_blit_hid_page_to_seen_buff() });
            if (unsafe { crate::check_key() }) {
                key = (unsafe { crate::get_key() });
                if ((index) == ((12) - (2))) {
                    'loop__5: while (unsafe { crate::check_key() }) {
                        (unsafe { crate::get_key() });
                    }
                }
                if ((key) == (4104)) && ((index) == ((12) - (2))) {
                    if ((*str.offset((index) as isize)) != 0)
                        && (((*str.offset((index) as isize)) as i32) != (32))
                    {
                        key = 32;
                    }
                }
                if ((key) == (4104)) {
                    if (index != 0) {
                        (*str.offset(((index.prefix_dec_deref())) as isize)) = (0 as c_char);
                        let mut xposindex6: i32 = ((xpos) + ((index) * (6)));
                        (unsafe {
                            let _sx: i32 = xposindex6;
                            let _sy: i32 = ypos;
                            let _dx: i32 = ((xposindex6) + (6));
                            let _dy: i32 = ((ypos) + (6));
                            crate::rec_fill_rect(
                                &raw mut (*(*PseudoSeenBuff_34_get_mut())),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                0_u8,
                            )
                        });
                        (unsafe {
                            let _sx: i32 = xposindex6;
                            let _sy: i32 = ypos;
                            let _dx: i32 = ((xposindex6) + (6));
                            let _dy: i32 = ((ypos) + (6));
                            crate::rec_fill_rect(
                                &raw mut (*crate::sysmem_page()),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                0_u8,
                            )
                        });
                        (unsafe {
                            let _sx: i32 = ((xposindex6) * (2));
                            let _sy: i32 = ((ypos) * (2));
                            let _dx: i32 = (((xposindex6) + (6)) * (2));
                            let _dy: i32 = (((ypos) + (6)) * (2));
                            crate::rec_fill_rect(
                                &raw mut (*(*TextPrintBuffer_30_get_mut())),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                12_u8,
                            )
                        });
                    }
                } else if ((key) != (4109)) {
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
                            let _sx: i32 = ((xpos) + ((index) * (6)));
                            let _sy: i32 = ypos;
                            let _dx: i32 = (((xpos) + ((index) * (6))) + (6));
                            let _dy: i32 = ((ypos) + (5));
                            crate::rec_fill_rect(
                                &raw mut (*(*PseudoSeenBuff_34_get_mut())),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                0_u8,
                            )
                        });
                        (unsafe {
                            let _sx: i32 = ((xpos) + ((index) * (6)));
                            let _sy: i32 = ypos;
                            let _dx: i32 = (((xpos) + ((index) * (6))) + (6));
                            let _dy: i32 = ((ypos) + (5));
                            crate::rec_fill_rect(
                                &raw mut (*crate::sysmem_page()),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                0_u8,
                            )
                        });
                        (unsafe {
                            let _sx: i32 = ((2) * ((xpos) + ((index) * (6))));
                            let _sy: i32 = ((ypos) * (2));
                            let _dx: i32 = ((2) * (((xpos) + ((index) * (6))) + (6)));
                            let _dy: i32 = ((2) * ((ypos) + (6)));
                            crate::rec_fill_rect(
                                &raw mut (*(*TextPrintBuffer_30_get_mut())),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                12_u8,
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
                                    OptionsClass::Normalize_Sound(
                                        &raw const (*crate::options()),
                                        255,
                                    )
                                }),
                            )
                        });
                        objindex = (unsafe {
                            Alloc_Object_59({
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
                        'loop__6: while !((*ScoreObjs_39_get_mut())[(objindex) as usize])
                            .is_null()
                        {
                            (unsafe { Call_Back_Delay_86(1) });
                        }
                        if ((index) < ((12) - (2))) {
                            index.postfix_inc();
                        }
                    }
                }
            }
        }
}
}
#[repr(C)]
#[derive(Clone)]
pub struct ScoreAnimClass {
    pub XPos: i32,
    pub YPos: i32,
    pub Timer: CountDownTimerClass,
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
        (unsafe {
            let _x: i32 = ((x) * (2));
            let _y: i32 = ((y) * (2));
            let _dx: i32 = ((x) * (2));
            let _dy: i32 = ((y) * (2));
            TextBlitClass::Add(
                &raw mut (*BlitList_31_get_mut()),
                _x,
                _y,
                _dx,
                _dy,
                ((2) * (unsafe {
                    crate::string_pixel_width((data as *mut c_char).cast_const())
                })),
                16,
            )
        });
        (*this).XPos = x;
        (*this).YPos = y;
        (unsafe { crate::cdt_set(&raw mut (*this).Timer, 0_i64, 1) });
        (unsafe { crate::cdt_start(&raw mut (*this).Timer) });
        (*this).DataPtr = data;
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct ScoreCredsClass {
    pub XPos: i32,
    pub YPos: i32,
    pub Timer: CountDownTimerClass,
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
        mut max: i32,
        mut timer: i32,
    ) {
        ScoreAnimClass::construct(this as *mut ScoreAnimClass, xpos, ypos, data);
        (*this).CNC_Kind = 2;
        (&raw mut (*this).Stage).write(0_i32);
        (&raw mut (*this).MaxStage).write(0_i32);
        (&raw mut (*this).TimerReset).write(0_i32);
        (&raw mut (*this).CashTurn).write(std::ptr::null());
        (&raw mut (*this).Clock1).write(std::ptr::null());
        (*this).Stage = 0;
        (*this).MaxStage = max;
        (*this).TimerReset = timer;
        (*this).Clock1 = (unsafe { crate::mix_retrieve(c"CLOCK1.AUD".as_ptr()) });
        (*this).CashTurn = (unsafe { crate::mix_retrieve(c"CASHTURN.AUD".as_ptr()) });
    }
unsafe fn Update(&mut self) {
        let mut oldpage: *mut GraphicViewPortClass = std::ptr::null_mut();
        if !((unsafe { crate::cdt_time(&raw mut self.Timer) }) != 0) {
            (unsafe {
                let _value: i64 = (self.TimerReset as i64);
                crate::cdt_set(&raw mut self.Timer, _value, 1)
            });
            if (self.Stage.prefix_inc_deref() >= (self.MaxStage)) {
                self.Stage = 0;
            }
            oldpage = (*crate::logic_page());
            (unsafe {
                crate::rec_set_logic_page(
                    (*PseudoSeenBuff_34_get_mut()),
                )
            });
            if ((self.Stage) < (22)) {
                (unsafe {
                    crate::rec_play_sample(
                        self.Clock1,
                        255,
                        (unsafe {
                            OptionsClass::Normalize_Sound(
                                &raw const (*crate::options()),
                                70,
                            )
                        }),
                    )
                });
            } else {
                if ((self.Stage) == (24)) {
                    (unsafe {
                        crate::rec_play_sample(
                            self.CashTurn,
                            255,
                            (unsafe {
                                OptionsClass::Normalize_Sound(
                                    &raw const (*crate::options()),
                                    70,
                                )
                            }),
                        )
                    });
                }
            }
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
    pub Timer: CountDownTimerClass,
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
        mut max: i32,
        mut timer: i32,
    ) {
        ScoreAnimClass::construct(this as *mut ScoreAnimClass, xpos, ypos, data);
        (*this).CNC_Kind = 1;
        (&raw mut (*this).Stage).write(0_i32);
        (&raw mut (*this).MaxStage).write(0_i32);
        (&raw mut (*this).TimerReset).write(0_i32);
        (*this).Stage = 0;
        (*this).MaxStage = max;
        (*this).TimerReset = timer;
    }
unsafe fn Update(&mut self) {
        let mut oldpage: *mut GraphicViewPortClass = std::ptr::null_mut();
        if !((unsafe { crate::cdt_time(&raw mut self.Timer) }) != 0) {
            (unsafe {
                let _value: i64 = (self.TimerReset as i64);
                crate::cdt_set(&raw mut self.Timer, _value, 1)
            });
            if (self.Stage.prefix_inc_deref() >= (self.MaxStage)) {
                self.Stage = 0;
            }
            oldpage = (*crate::logic_page());
            (unsafe {
                crate::rec_set_logic_page(
                    (*PseudoSeenBuff_34_get_mut()),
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
    pub Timer: CountDownTimerClass,
    pub DataPtr: *const c_void,
    pub CNC_Kind: i32,

    pub Background: i32,
    pub Stage: i32,
    pub PrimaryPalette: *const c_void,
}
impl ScorePrintClass {
pub unsafe fn construct_4(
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
                        if (((*ScoreObjs_39_get_mut())
                            [(i) as usize])
                            == (self as *mut ScorePrintClass as *mut ScoreAnimClass))
                        {
                            (*ScoreObjs_39_get_mut())
                                [(i) as usize] = std::ptr::null_mut();
                        }
                    }
                    i.postfix_inc();
                }
            }
            (unsafe {
                let _x: i32 = ((self.XPos) * (2));
                let _y: i32 = ((self.YPos) * (2));
                let _dx: i32 = ((self.XPos) * (2));
                let _dy: i32 = ((self.YPos) * (2));
                let _w: i32 = (((self.Stage) * (6)) + (14));
                TextBlitClass::Add(
                    &raw mut (*BlitList_31_get_mut()),
                    _x,
                    _y,
                    _dx,
                    _dy,
                    _w,
                    ((8) * (2)),
                )
            });
            {
                let mut __p = (self as *mut ScorePrintClass);
                if !__p.is_null() {
                    
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            return;
        }
        (*StillUpdating_40_get_mut()) = true;
        if !((unsafe { crate::cdt_time(&raw mut self.Timer) }) != 0) {
            (unsafe { crate::cdt_set(&raw mut self.Timer, 1_i64, 1) });
            let pos: i32 = ((self.XPos) + ((self.Stage) * (6)));
            if (self.Stage != 0) {
                (*localstr_37_get_mut())[(0) as usize] =
                    (*(self.DataPtr as *mut c_char).offset(((self.Stage) - (1)) as isize));
                (unsafe {
                    crate::rec_set_font_palette(
                        ((*_blackpal_41_get_mut()).as_ptr()
                            as *const c_void),
                    )
                });
                (unsafe {
                    crate::rec_print_text(
                        &raw mut (*(*TextPrintBuffer_30_get_mut())),
                        ((*localstr_37_get_mut())
                            .as_mut_ptr())
                        .cast_const(),
                        ((2) * ((pos) - (6))),
                        ((2) * ((self.YPos) - (1))),
                        0,
                        0,
                    )
                });
                (unsafe {
                    crate::rec_print_text(
                        &raw mut (*(*TextPrintBuffer_30_get_mut())),
                        ((*localstr_37_get_mut())
                            .as_mut_ptr())
                        .cast_const(),
                        ((2) * ((pos) - (6))),
                        ((2) * ((self.YPos) + (1))),
                        0,
                        0,
                    )
                });
                (unsafe {
                    crate::rec_print_text(
                        &raw mut (*(*TextPrintBuffer_30_get_mut())),
                        ((*localstr_37_get_mut())
                            .as_mut_ptr())
                        .cast_const(),
                        ((2) * (((pos) - (6)) + (1))),
                        ((2) * (self.YPos)),
                        0,
                        0,
                    )
                });
                (unsafe { crate::rec_set_font_palette(self.PrimaryPalette) });
                (unsafe {
                    crate::rec_print_text(
                        &raw mut (*(*TextPrintBuffer_30_get_mut())),
                        ((*localstr_37_get_mut())
                            .as_mut_ptr())
                        .cast_const(),
                        ((2) * ((pos) - (6))),
                        ((2) * (self.YPos)),
                        0,
                        0,
                    )
                });
            }
            if ((*(self.DataPtr as *mut c_char).offset((self.Stage) as isize)) != 0) {
                (*localstr_37_get_mut())[(0) as usize] =
                    (*(self.DataPtr as *mut c_char).offset((self.Stage) as isize));
                (unsafe {
                    crate::rec_set_font_palette(
                        ((*_whitepal_38_get_mut()).as_mut_ptr()
                            as *const c_void),
                    )
                });
                (unsafe {
                    crate::rec_print_text(
                        &raw mut (*(*TextPrintBuffer_30_get_mut())),
                        ((*localstr_37_get_mut())
                            .as_mut_ptr())
                        .cast_const(),
                        ((pos) * (2)),
                        ((2) * ((self.YPos) - (1))),
                        0,
                        0,
                    )
                });
                (unsafe {
                    crate::rec_print_text(
                        &raw mut (*(*TextPrintBuffer_30_get_mut())),
                        ((*localstr_37_get_mut())
                            .as_mut_ptr())
                        .cast_const(),
                        ((pos) * (2)),
                        ((2) * ((self.YPos) + (1))),
                        0,
                        0,
                    )
                });
                (unsafe {
                    crate::rec_print_text(
                        &raw mut (*(*TextPrintBuffer_30_get_mut())),
                        ((*localstr_37_get_mut())
                            .as_mut_ptr())
                        .cast_const(),
                        (((pos) + (1)) * (2)),
                        ((2) * (self.YPos)),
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
struct localstr_37_SyncCell<T>(T);
impl<T> std::ops::Deref for localstr_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for localstr_37_SyncCell<T> {}
unsafe impl<T> Send for localstr_37_SyncCell<T> {}

unsafe fn __static_init_localstr_37() -> localstr_37_SyncCell<[c_char; 2]> {
    localstr_37_SyncCell(unsafe {  [(0 as c_char), (0 as c_char)] 
    })
}

/// The static, initialised exactly once.
pub static localstr_37: std::sync::OnceLock<localstr_37_SyncCell<[c_char; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn localstr_37_get() -> &'static [c_char; 2] {
    &localstr_37.get_or_init(|| unsafe { __static_init_localstr_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn localstr_37_get_mut() -> &'static mut [c_char; 2] {
    let cell = localstr_37.get_or_init(|| unsafe { __static_init_localstr_37() });
    &mut (*(cell as *const localstr_37_SyncCell<[c_char; 2]> as *mut localstr_37_SyncCell<[c_char; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _whitepal_38_SyncCell<T>(T);
impl<T> std::ops::Deref for _whitepal_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _whitepal_38_SyncCell<T> {}
unsafe impl<T> Send for _whitepal_38_SyncCell<T> {}

unsafe fn __static_init__whitepal_38() -> _whitepal_38_SyncCell<[c_char; 16]> {
    _whitepal_38_SyncCell(unsafe { 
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
pub static _whitepal_38: std::sync::OnceLock<_whitepal_38_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _whitepal_38_get() -> &'static [c_char; 16] {
    &_whitepal_38.get_or_init(|| unsafe { __static_init__whitepal_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _whitepal_38_get_mut() -> &'static mut [c_char; 16] {
    let cell = _whitepal_38.get_or_init(|| unsafe { __static_init__whitepal_38() });
    &mut (*(cell as *const _whitepal_38_SyncCell<[c_char; 16]> as *mut _whitepal_38_SyncCell<[c_char; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _blackpal_41_SyncCell<T>(T);
impl<T> std::ops::Deref for _blackpal_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _blackpal_41_SyncCell<T> {}
unsafe impl<T> Send for _blackpal_41_SyncCell<T> {}

unsafe fn __static_init__blackpal_41() -> _blackpal_41_SyncCell<[c_char; 16]> {
    _blackpal_41_SyncCell(unsafe { 
        [
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _blackpal_41: std::sync::OnceLock<_blackpal_41_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _blackpal_41_get() -> &'static [c_char; 16] {
    &_blackpal_41.get_or_init(|| unsafe { __static_init__blackpal_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _blackpal_41_get_mut() -> &'static mut [c_char; 16] {
    let cell = _blackpal_41.get_or_init(|| unsafe { __static_init__blackpal_41() });
    &mut (*(cell as *const _blackpal_41_SyncCell<[c_char; 16]> as *mut _blackpal_41_SyncCell<[c_char; 16]>)).0
}
#[repr(C)]
#[derive(Clone)]
pub struct MultiStagePrintClass {
    pub XPos: i32,
    pub YPos: i32,
    pub Timer: CountDownTimerClass,
    pub DataPtr: *const c_void,
    pub CNC_Kind: i32,

    pub Background: i32,
    pub Stage: i32,
    pub PrimaryPalette: *const c_void,
}
impl MultiStagePrintClass {
pub unsafe fn construct_4(
        this: *mut Self,
        mut string: *const c_void,
        mut xpos: i32,
        mut ypos: i32,
        mut palette: *const c_void,
        mut background: i32,
    ) {
        ScoreAnimClass::construct(this as *mut ScoreAnimClass, xpos, ypos, string);
        (*this).CNC_Kind = 4;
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
        (*this).CNC_Kind = 4;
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
                        if (((*ScoreObjs_39_get_mut())
                            [(i) as usize])
                            == (self as *mut MultiStagePrintClass as *mut ScoreAnimClass))
                        {
                            (*ScoreObjs_39_get_mut())
                                [(i) as usize] = std::ptr::null_mut();
                        }
                    }
                    i.postfix_inc();
                }
            }
            (unsafe {
                let _x: i32 = ((self.XPos) * (2));
                let _y: i32 = ((self.YPos) * (2));
                let _dx: i32 = ((self.XPos) * (2));
                let _dy: i32 = ((self.YPos) * (2));
                let _w: i32 = (((self.Stage) * (6)) + (14));
                TextBlitClass::Add(
                    &raw mut (*BlitList_31_get_mut()),
                    _x,
                    _y,
                    _dx,
                    _dy,
                    _w,
                    ((8) * (2)),
                )
            });
            {
                let mut __p = (self as *mut MultiStagePrintClass);
                if !__p.is_null() {
                    
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            return;
        }
        (*StillUpdating_40_get_mut()) = true;
        if !((unsafe { crate::cdt_time(&raw mut self.Timer) }) != 0) {
            (unsafe { crate::cdt_set(&raw mut self.Timer, 1_i64, 1) });
            {
                let mut wibble: i32 = 0;
                'loop_: while ((wibble) < (10)) {
                    'for_body: {
                        let pos: i32 = ((self.XPos) + ((self.Stage) * (6)));
                        if (self.Stage != 0) {
                            (*localstr_43_get_mut())
                                [(0) as usize] = (*(self.DataPtr as *mut c_char)
                                .offset(((self.Stage) - (1)) as isize));
                            (unsafe {
                                crate::rec_set_font_palette(
                                    ((*_blackpal_45_get_mut())
                                        .as_ptr()
                                        as *const c_void),
                                )
                            });
                            (unsafe {
                                crate::rec_print_text(
                                    &raw mut (*(*TextPrintBuffer_30_get_mut())),
                                    ((*localstr_43_get_mut())
                                        .as_mut_ptr())
                                    .cast_const(),
                                    ((2) * ((pos) - (6))),
                                    ((2) * ((self.YPos) - (1))),
                                    0,
                                    0,
                                )
                            });
                            (unsafe {
                                crate::rec_print_text(
                                    &raw mut (*(*TextPrintBuffer_30_get_mut())),
                                    ((*localstr_43_get_mut())
                                        .as_mut_ptr())
                                    .cast_const(),
                                    ((2) * ((pos) - (6))),
                                    ((2) * ((self.YPos) + (1))),
                                    0,
                                    0,
                                )
                            });
                            (unsafe {
                                crate::rec_print_text(
                                    &raw mut (*(*TextPrintBuffer_30_get_mut())),
                                    ((*localstr_43_get_mut())
                                        .as_mut_ptr())
                                    .cast_const(),
                                    ((2) * (((pos) - (6)) + (1))),
                                    ((2) * (self.YPos)),
                                    0,
                                    0,
                                )
                            });
                            (unsafe { crate::rec_set_font_palette(self.PrimaryPalette) });
                            (unsafe {
                                crate::rec_print_text(
                                    &raw mut (*(*TextPrintBuffer_30_get_mut())),
                                    ((*localstr_43_get_mut())
                                        .as_mut_ptr())
                                    .cast_const(),
                                    ((2) * ((pos) - (6))),
                                    ((2) * (self.YPos)),
                                    0,
                                    0,
                                )
                            });
                        }
                        if ((*(self.DataPtr as *mut c_char).offset((self.Stage) as isize))
                            != 0)
                        {
                            (*localstr_43_get_mut())
                                [(0) as usize] = (*(self.DataPtr as *mut c_char)
                                .offset((self.Stage) as isize));
                            (unsafe {
                                crate::rec_set_font_palette(
                                    ((*_whitepal_44_get_mut())
                                        .as_mut_ptr()
                                        as *const c_void),
                                )
                            });
                            (unsafe {
                                crate::rec_print_text(
                                    &raw mut (*(*TextPrintBuffer_30_get_mut())),
                                    ((*localstr_43_get_mut())
                                        .as_mut_ptr())
                                    .cast_const(),
                                    ((pos) * (2)),
                                    ((2) * ((self.YPos) - (1))),
                                    0,
                                    0,
                                )
                            });
                            (unsafe {
                                crate::rec_print_text(
                                    &raw mut (*(*TextPrintBuffer_30_get_mut())),
                                    ((*localstr_43_get_mut())
                                        .as_mut_ptr())
                                    .cast_const(),
                                    ((pos) * (2)),
                                    ((2) * ((self.YPos) + (1))),
                                    0,
                                    0,
                                )
                            });
                            (unsafe {
                                crate::rec_print_text(
                                    &raw mut (*(*TextPrintBuffer_30_get_mut())),
                                    ((*localstr_43_get_mut())
                                        .as_mut_ptr())
                                    .cast_const(),
                                    (((pos) + (1)) * (2)),
                                    ((2) * (self.YPos)),
                                    0,
                                    0,
                                )
                            });
                        }
                        self.Stage.postfix_inc();
                        if (((*(self.DataPtr as *mut c_char)
                            .offset(((self.Stage) - (1)) as isize))
                            as i32)
                            == (0))
                        {
                            break 'loop_;
                        }
                    }
                    wibble.postfix_inc();
                }
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct localstr_43_SyncCell<T>(T);
impl<T> std::ops::Deref for localstr_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for localstr_43_SyncCell<T> {}
unsafe impl<T> Send for localstr_43_SyncCell<T> {}

unsafe fn __static_init_localstr_43() -> localstr_43_SyncCell<[c_char; 2]> {
    localstr_43_SyncCell(unsafe {  [(0 as c_char), (0 as c_char)] 
    })
}

/// The static, initialised exactly once.
pub static localstr_43: std::sync::OnceLock<localstr_43_SyncCell<[c_char; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn localstr_43_get() -> &'static [c_char; 2] {
    &localstr_43.get_or_init(|| unsafe { __static_init_localstr_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn localstr_43_get_mut() -> &'static mut [c_char; 2] {
    let cell = localstr_43.get_or_init(|| unsafe { __static_init_localstr_43() });
    &mut (*(cell as *const localstr_43_SyncCell<[c_char; 2]> as *mut localstr_43_SyncCell<[c_char; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _whitepal_44_SyncCell<T>(T);
impl<T> std::ops::Deref for _whitepal_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _whitepal_44_SyncCell<T> {}
unsafe impl<T> Send for _whitepal_44_SyncCell<T> {}

unsafe fn __static_init__whitepal_44() -> _whitepal_44_SyncCell<[c_char; 16]> {
    _whitepal_44_SyncCell(unsafe { 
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
pub static _whitepal_44: std::sync::OnceLock<_whitepal_44_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _whitepal_44_get() -> &'static [c_char; 16] {
    &_whitepal_44.get_or_init(|| unsafe { __static_init__whitepal_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _whitepal_44_get_mut() -> &'static mut [c_char; 16] {
    let cell = _whitepal_44.get_or_init(|| unsafe { __static_init__whitepal_44() });
    &mut (*(cell as *const _whitepal_44_SyncCell<[c_char; 16]> as *mut _whitepal_44_SyncCell<[c_char; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _blackpal_45_SyncCell<T>(T);
impl<T> std::ops::Deref for _blackpal_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _blackpal_45_SyncCell<T> {}
unsafe impl<T> Send for _blackpal_45_SyncCell<T> {}

unsafe fn __static_init__blackpal_45() -> _blackpal_45_SyncCell<[c_char; 16]> {
    _blackpal_45_SyncCell(unsafe { 
        [
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
            (12 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _blackpal_45: std::sync::OnceLock<_blackpal_45_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _blackpal_45_get() -> &'static [c_char; 16] {
    &_blackpal_45.get_or_init(|| unsafe { __static_init__blackpal_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _blackpal_45_get_mut() -> &'static mut [c_char; 16] {
    let cell = _blackpal_45.get_or_init(|| unsafe { __static_init__blackpal_45() });
    &mut (*(cell as *const _blackpal_45_SyncCell<[c_char; 16]> as *mut _blackpal_45_SyncCell<[c_char; 16]>)).0
}
#[repr(C)]
#[derive(Clone)]
pub struct ScoreScaleClass {
    pub XPos: i32,
    pub YPos: i32,
    pub Timer: CountDownTimerClass,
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
        (*this).CNC_Kind = 5;
        (&raw mut (*this).Stage).write(0_i32);
        (&raw mut (*this).Palette).write(std::ptr::null());
        (*this).Palette = (&(*palette.offset((0) as isize)) as *const c_char);
        (*this).Stage = 5;
    }
unsafe fn Update(&mut self) {
        if !((unsafe { crate::cdt_time(&raw mut self.Timer) }) != 0) {
            (unsafe { crate::cdt_set(&raw mut self.Timer, 1_i64, 1) });
            if ((self.Stage) != (5)) {
                (unsafe {
                    let _sx: i32 = (((*_destx_46_get_mut())
                        [((self.Stage) + (1)) as usize])
                        * (2));
                    let _sy: i32 = ((self.YPos) * (2));
                    let _dx: i32 = (((*_destx_46_get_mut())
                        [((self.Stage) + (1)) as usize])
                        * (2));
                    let _dy: i32 = ((self.YPos) * (2));
                    let _w: i32 = (((*_destw_47_get_mut())
                        [((self.Stage) + (1)) as usize])
                        * (2));
                    let _h: i32 = (((*_destw_47_get_mut())
                        [((self.Stage) + (1)) as usize])
                        * (2));
                    crate::rec_blit_1(
                        &raw mut (*(*TextPrintBuffer_30_get_mut())),
                        &mut (*crate::hid_page()),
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
                        &raw mut (*(*TextPrintBuffer_30_get_mut())),
                        0,
                        0,
                        ((7) * (2)),
                        ((7) * (2)),
                        0_u8,
                    )
                });
                (unsafe {
                    crate::rec_print_text(
                        &raw mut (*(*TextPrintBuffer_30_get_mut())),
                        (self.DataPtr as *mut c_char).cast_const(),
                        0,
                        0,
                        0,
                        0,
                    )
                });
                (unsafe {
                    let _dst_x: i32 =
                        (((*_destx_46_get_mut())
                            [(self.Stage) as usize])
                            * (2));
                    let _dst_y: i32 = ((self.YPos) * (2));
                    let _dst_w: i32 =
                        (((*_destw_47_get_mut())
                            [(self.Stage) as usize])
                            * (2));
                    let _dst_h: i32 =
                        (((*_destw_47_get_mut())
                            [(self.Stage) as usize])
                            * (2));
                    crate::rec_scale(
                        &raw mut (*(*TextPrintBuffer_30_get_mut())),
                        &mut (*crate::hid_page()),
                        0,
                        0,
                        _dst_x,
                        _dst_y,
                        ((5) * (2)),
                        ((5) * (2)),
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
                            if (((*ScoreObjs_39_get_mut())
                                [(i) as usize])
                                == (self as *mut ScoreScaleClass as *mut ScoreAnimClass))
                            {
                                (*ScoreObjs_39_get_mut())
                                    [(i) as usize] = std::ptr::null_mut();
                            }
                        }
                        i.postfix_inc();
                    }
                }
                (unsafe {
                    let _string: *const c_char =
                        (self.DataPtr as *mut c_char).cast_const();
                    let _x: i32 = ((self.XPos) * (2));
                    let _y: i32 = ((self.YPos) * (2));
                    crate::rec_print_text(
                        &raw mut (*(*TextPrintBuffer_30_get_mut())),
                        _string,
                        _x,
                        _y,
                        0,
                        0,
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
struct _destx_46_SyncCell<T>(T);
impl<T> std::ops::Deref for _destx_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _destx_46_SyncCell<T> {}
unsafe impl<T> Send for _destx_46_SyncCell<T> {}

unsafe fn __static_init__destx_46() -> _destx_46_SyncCell<[i32; 6]> {
    _destx_46_SyncCell(unsafe {  [0, 80, 107, 134, 180, 228] 
    })
}

/// The static, initialised exactly once.
pub static _destx_46: std::sync::OnceLock<_destx_46_SyncCell<[i32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _destx_46_get() -> &'static [i32; 6] {
    &_destx_46.get_or_init(|| unsafe { __static_init__destx_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _destx_46_get_mut() -> &'static mut [i32; 6] {
    let cell = _destx_46.get_or_init(|| unsafe { __static_init__destx_46() });
    &mut (*(cell as *const _destx_46_SyncCell<[i32; 6]> as *mut _destx_46_SyncCell<[i32; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _destw_47_SyncCell<T>(T);
impl<T> std::ops::Deref for _destw_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _destw_47_SyncCell<T> {}
unsafe impl<T> Send for _destw_47_SyncCell<T> {}

unsafe fn __static_init__destw_47() -> _destw_47_SyncCell<[i32; 6]> {
    _destw_47_SyncCell(unsafe {  [6, 20, 30, 40, 60, 80] 
    })
}

/// The static, initialised exactly once.
pub static _destw_47: std::sync::OnceLock<_destw_47_SyncCell<[i32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _destw_47_get() -> &'static [i32; 6] {
    &_destw_47.get_or_init(|| unsafe { __static_init__destw_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _destw_47_get_mut() -> &'static mut [i32; 6] {
    let cell = _destw_47.get_or_init(|| unsafe { __static_init__destw_47() });
    &mut (*(cell as *const _destw_47_SyncCell<[i32; 6]> as *mut _destw_47_SyncCell<[i32; 6]>)).0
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
struct InfantryMan_48_SyncCell<T>(T);
impl<T> std::ops::Deref for InfantryMan_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InfantryMan_48_SyncCell<T> {}
unsafe impl<T> Send for InfantryMan_48_SyncCell<T> {}

unsafe fn __static_init_InfantryMan_48() -> InfantryMan_48_SyncCell<[InfantryAnim; 15]> {
    InfantryMan_48_SyncCell(unsafe {  [<InfantryAnim>::default(); 15] 
    })
}

/// The static, initialised exactly once.
pub static InfantryMan_48: std::sync::OnceLock<InfantryMan_48_SyncCell<[InfantryAnim; 15]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InfantryMan_48_get() -> &'static [InfantryAnim; 15] {
    &InfantryMan_48.get_or_init(|| unsafe { __static_init_InfantryMan_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InfantryMan_48_get_mut() -> &'static mut [InfantryAnim; 15] {
    let cell = InfantryMan_48.get_or_init(|| unsafe { __static_init_InfantryMan_48() });
    &mut (*(cell as *const InfantryMan_48_SyncCell<[InfantryAnim; 15]> as *mut InfantryMan_48_SyncCell<[InfantryAnim; 15]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScorePass_49_SyncCell<T>(T);
impl<T> std::ops::Deref for ScorePass_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScorePass_49_SyncCell<T> {}
unsafe impl<T> Send for ScorePass_49_SyncCell<T> {}

unsafe fn __static_init_ScorePass_49() -> ScorePass_49_SyncCell<i32> {
    ScorePass_49_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static ScorePass_49: std::sync::OnceLock<ScorePass_49_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScorePass_49_get() -> &'static i32 {
    &ScorePass_49.get_or_init(|| unsafe { __static_init_ScorePass_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScorePass_49_get_mut() -> &'static mut i32 {
    let cell = ScorePass_49.get_or_init(|| unsafe { __static_init_ScorePass_49() });
    &mut (*(cell as *const ScorePass_49_SyncCell<i32> as *mut ScorePass_49_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Beepy6_50_SyncCell<T>(T);
impl<T> std::ops::Deref for Beepy6_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Beepy6_50_SyncCell<T> {}
unsafe impl<T> Send for Beepy6_50_SyncCell<T> {}

unsafe fn __static_init_Beepy6_50() -> Beepy6_50_SyncCell<*const c_void> {
    Beepy6_50_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static Beepy6_50: std::sync::OnceLock<Beepy6_50_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Beepy6_50_get() -> &'static *const c_void {
    &Beepy6_50.get_or_init(|| unsafe { __static_init_Beepy6_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Beepy6_50_get_mut() -> &'static mut *const c_void {
    let cell = Beepy6_50.get_or_init(|| unsafe { __static_init_Beepy6_50() });
    &mut (*(cell as *const Beepy6_50_SyncCell<*const c_void> as *mut Beepy6_50_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ControlQ_51_SyncCell<T>(T);
impl<T> std::ops::Deref for ControlQ_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ControlQ_51_SyncCell<T> {}
unsafe impl<T> Send for ControlQ_51_SyncCell<T> {}

unsafe fn __static_init_ControlQ_51() -> ControlQ_51_SyncCell<i32> {
    ControlQ_51_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static ControlQ_51: std::sync::OnceLock<ControlQ_51_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ControlQ_51_get() -> &'static i32 {
    &ControlQ_51.get_or_init(|| unsafe { __static_init_ControlQ_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ControlQ_51_get_mut() -> &'static mut i32 {
    let cell = ControlQ_51.get_or_init(|| unsafe { __static_init_ControlQ_51() });
    &mut (*(cell as *const ControlQ_51_SyncCell<i32> as *mut ControlQ_51_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StillUpdating_40_SyncCell<T>(T);
impl<T> std::ops::Deref for StillUpdating_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StillUpdating_40_SyncCell<T> {}
unsafe impl<T> Send for StillUpdating_40_SyncCell<T> {}

unsafe fn __static_init_StillUpdating_40() -> StillUpdating_40_SyncCell<bool> {
    StillUpdating_40_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static StillUpdating_40: std::sync::OnceLock<StillUpdating_40_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StillUpdating_40_get() -> &'static bool {
    &StillUpdating_40.get_or_init(|| unsafe { __static_init_StillUpdating_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StillUpdating_40_get_mut() -> &'static mut bool {
    let cell = StillUpdating_40.get_or_init(|| unsafe { __static_init_StillUpdating_40() });
    &mut (*(cell as *const StillUpdating_40_SyncCell<bool> as *mut StillUpdating_40_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PseudoSeenBuff_34_SyncCell<T>(T);
impl<T> std::ops::Deref for PseudoSeenBuff_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PseudoSeenBuff_34_SyncCell<T> {}
unsafe impl<T> Send for PseudoSeenBuff_34_SyncCell<T> {}

unsafe fn __static_init_PseudoSeenBuff_34() -> PseudoSeenBuff_34_SyncCell<*mut GraphicBufferClass> {
    PseudoSeenBuff_34_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static PseudoSeenBuff_34: std::sync::OnceLock<PseudoSeenBuff_34_SyncCell<*mut GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PseudoSeenBuff_34_get() -> &'static *mut GraphicBufferClass {
    &PseudoSeenBuff_34.get_or_init(|| unsafe { __static_init_PseudoSeenBuff_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PseudoSeenBuff_34_get_mut() -> &'static mut *mut GraphicBufferClass {
    let cell = PseudoSeenBuff_34.get_or_init(|| unsafe { __static_init_PseudoSeenBuff_34() });
    &mut (*(cell as *const PseudoSeenBuff_34_SyncCell<*mut GraphicBufferClass> as *mut PseudoSeenBuff_34_SyncCell<*mut GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TextPrintBuffer_30_SyncCell<T>(T);
impl<T> std::ops::Deref for TextPrintBuffer_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TextPrintBuffer_30_SyncCell<T> {}
unsafe impl<T> Send for TextPrintBuffer_30_SyncCell<T> {}

unsafe fn __static_init_TextPrintBuffer_30() -> TextPrintBuffer_30_SyncCell<*mut GraphicBufferClass> {
    TextPrintBuffer_30_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static TextPrintBuffer_30: std::sync::OnceLock<TextPrintBuffer_30_SyncCell<*mut GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TextPrintBuffer_30_get() -> &'static *mut GraphicBufferClass {
    &TextPrintBuffer_30.get_or_init(|| unsafe { __static_init_TextPrintBuffer_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TextPrintBuffer_30_get_mut() -> &'static mut *mut GraphicBufferClass {
    let cell = TextPrintBuffer_30.get_or_init(|| unsafe { __static_init_TextPrintBuffer_30() });
    &mut (*(cell as *const TextPrintBuffer_30_SyncCell<*mut GraphicBufferClass> as *mut TextPrintBuffer_30_SyncCell<*mut GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapCiv_52_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapCiv_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RemapCiv_52_SyncCell<T> {}
unsafe impl<T> Send for RemapCiv_52_SyncCell<T> {}

unsafe fn __static_init_RemapCiv_52() -> RemapCiv_52_SyncCell<[u8; 256]> {
    RemapCiv_52_SyncCell(unsafe { 
    [
        0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
        14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 208_u8, 24_u8, 25_u8,
        209_u8, 210_u8, 211_u8, 212_u8, 30_u8, 213_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8, 37_u8,
        38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8, 49_u8, 50_u8,
        51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8, 61_u8, 62_u8, 63_u8,
        64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8, 73_u8, 74_u8, 75_u8, 76_u8,
        77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8, 85_u8, 86_u8, 87_u8, 88_u8, 89_u8,
        90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 96_u8, 97_u8, 98_u8, 99_u8, 100_u8, 101_u8,
        102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 107_u8, 108_u8, 109_u8, 110_u8, 111_u8, 112_u8,
        113_u8, 114_u8, 115_u8, 116_u8, 117_u8, 118_u8, 119_u8, 120_u8, 121_u8, 214_u8, 215_u8,
        216_u8, 217_u8, 126_u8, 218_u8, 128_u8, 129_u8, 130_u8, 131_u8, 132_u8, 133_u8, 134_u8,
        135_u8, 136_u8, 137_u8, 138_u8, 139_u8, 140_u8, 141_u8, 142_u8, 143_u8, 144_u8, 145_u8,
        146_u8, 147_u8, 148_u8, 149_u8, 150_u8, 151_u8, 152_u8, 153_u8, 154_u8, 155_u8, 156_u8,
        157_u8, 158_u8, 159_u8, 160_u8, 161_u8, 162_u8, 163_u8, 164_u8, 165_u8, 166_u8, 167_u8,
        168_u8, 169_u8, 170_u8, 171_u8, 172_u8, 173_u8, 174_u8, 175_u8, 176_u8, 177_u8, 178_u8,
        179_u8, 180_u8, 181_u8, 182_u8, 183_u8, 184_u8, 185_u8, 186_u8, 187_u8, 188_u8, 189_u8,
        190_u8, 191_u8, 192_u8, 193_u8, 194_u8, 195_u8, 196_u8, 197_u8, 198_u8, 199_u8, 200_u8,
        201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8, 207_u8, 208_u8, 209_u8, 210_u8, 211_u8,
        212_u8, 213_u8, 214_u8, 219_u8, 220_u8, 221_u8, 222_u8, 219_u8, 220_u8, 221_u8, 222_u8,
        223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8, 229_u8, 230_u8, 231_u8, 232_u8, 233_u8,
        234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8, 240_u8, 241_u8, 242_u8, 243_u8, 244_u8,
        245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8, 251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static RemapCiv_52: std::sync::OnceLock<RemapCiv_52_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv_52_get() -> &'static [u8; 256] {
    &RemapCiv_52.get_or_init(|| unsafe { __static_init_RemapCiv_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv_52_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapCiv_52.get_or_init(|| unsafe { __static_init_RemapCiv_52() });
    &mut (*(cell as *const RemapCiv_52_SyncCell<[u8; 256]> as *mut RemapCiv_52_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScoreRemapGrey_53_SyncCell<T>(T);
impl<T> std::ops::Deref for ScoreRemapGrey_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScoreRemapGrey_53_SyncCell<T> {}
unsafe impl<T> Send for ScoreRemapGrey_53_SyncCell<T> {}

unsafe fn __static_init_ScoreRemapGrey_53() -> ScoreRemapGrey_53_SyncCell<[u8; 256]> {
    ScoreRemapGrey_53_SyncCell(unsafe { 
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
            14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 176_u8, 22_u8, 208_u8, 24_u8, 25_u8,
            209_u8, 210_u8, 211_u8, 212_u8, 30_u8, 213_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8,
            37_u8, 38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8,
            49_u8, 50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8,
            61_u8, 62_u8, 63_u8, 64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8,
            73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8,
            85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 96_u8,
            97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 107_u8,
            108_u8, 109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8, 115_u8, 116_u8, 117_u8, 118_u8,
            119_u8, 120_u8, 121_u8, 214_u8, 215_u8, 216_u8, 217_u8, 149_u8, 218_u8, 128_u8, 129_u8,
            130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 108_u8, 140_u8,
            141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8, 148_u8, 149_u8, 150_u8, 151_u8,
            152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8, 159_u8, 160_u8, 161_u8, 162_u8,
            163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8, 170_u8, 171_u8, 172_u8, 173_u8,
            174_u8, 175_u8, 192_u8, 193_u8, 194_u8, 195_u8, 196_u8, 197_u8, 198_u8, 199_u8, 200_u8,
            201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8, 207_u8, 192_u8, 193_u8, 194_u8, 195_u8,
            196_u8, 197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8,
            207_u8, 208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 219_u8, 220_u8, 221_u8,
            222_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8,
            229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8,
            240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8,
            251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static ScoreRemapGrey_53: std::sync::OnceLock<ScoreRemapGrey_53_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScoreRemapGrey_53_get() -> &'static [u8; 256] {
    &ScoreRemapGrey_53.get_or_init(|| unsafe { __static_init_ScoreRemapGrey_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScoreRemapGrey_53_get_mut() -> &'static mut [u8; 256] {
    let cell = ScoreRemapGrey_53.get_or_init(|| unsafe { __static_init_ScoreRemapGrey_53() });
    &mut (*(cell as *const ScoreRemapGrey_53_SyncCell<[u8; 256]> as *mut ScoreRemapGrey_53_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScoreRemapYellow_54_SyncCell<T>(T);
impl<T> std::ops::Deref for ScoreRemapYellow_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScoreRemapYellow_54_SyncCell<T> {}
unsafe impl<T> Send for ScoreRemapYellow_54_SyncCell<T> {}

unsafe fn __static_init_ScoreRemapYellow_54() -> ScoreRemapYellow_54_SyncCell<[u8; 256]> {
    ScoreRemapYellow_54_SyncCell(unsafe { 
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
            14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 176_u8, 22_u8, 208_u8, 24_u8, 25_u8,
            209_u8, 210_u8, 211_u8, 212_u8, 30_u8, 213_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8,
            37_u8, 38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8,
            49_u8, 50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8,
            61_u8, 62_u8, 63_u8, 64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8,
            73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8,
            85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 96_u8,
            97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 107_u8,
            108_u8, 109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8, 115_u8, 116_u8, 117_u8, 118_u8,
            119_u8, 120_u8, 121_u8, 214_u8, 215_u8, 216_u8, 217_u8, 149_u8, 218_u8, 128_u8, 129_u8,
            130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 108_u8, 140_u8,
            141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8, 148_u8, 149_u8, 150_u8, 151_u8,
            152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8, 159_u8, 160_u8, 161_u8, 162_u8,
            163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8, 170_u8, 171_u8, 172_u8, 173_u8,
            174_u8, 175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8, 181_u8, 182_u8, 183_u8, 184_u8,
            185_u8, 186_u8, 187_u8, 188_u8, 189_u8, 190_u8, 191_u8, 192_u8, 193_u8, 194_u8, 195_u8,
            196_u8, 197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8,
            207_u8, 208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 219_u8, 220_u8, 221_u8,
            222_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8,
            229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8,
            240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8,
            251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static ScoreRemapYellow_54: std::sync::OnceLock<ScoreRemapYellow_54_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScoreRemapYellow_54_get() -> &'static [u8; 256] {
    &ScoreRemapYellow_54.get_or_init(|| unsafe { __static_init_ScoreRemapYellow_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScoreRemapYellow_54_get_mut() -> &'static mut [u8; 256] {
    let cell = ScoreRemapYellow_54.get_or_init(|| unsafe { __static_init_ScoreRemapYellow_54() });
    &mut (*(cell as *const ScoreRemapYellow_54_SyncCell<[u8; 256]> as *mut ScoreRemapYellow_54_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScoreRemapBldg_55_SyncCell<T>(T);
impl<T> std::ops::Deref for ScoreRemapBldg_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScoreRemapBldg_55_SyncCell<T> {}
unsafe impl<T> Send for ScoreRemapBldg_55_SyncCell<T> {}

unsafe fn __static_init_ScoreRemapBldg_55() -> ScoreRemapBldg_55_SyncCell<[u8; 256]> {
    ScoreRemapBldg_55_SyncCell(unsafe { 
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
            14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8,
            26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8, 37_u8,
            38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8, 49_u8,
            50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8, 61_u8,
            62_u8, 63_u8, 64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8, 72_u8, 73_u8,
            74_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8, 84_u8, 85_u8,
            86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 96_u8, 97_u8,
            98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 107_u8, 108_u8,
            109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 206_u8, 197_u8, 73_u8, 72_u8, 71_u8, 119_u8,
            120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8, 126_u8, 127_u8, 128_u8, 129_u8, 184_u8,
            131_u8, 124_u8, 122_u8, 118_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8, 140_u8, 141_u8,
            142_u8, 143_u8, 116_u8, 145_u8, 146_u8, 147_u8, 148_u8, 149_u8, 181_u8, 151_u8, 152_u8,
            207_u8, 75_u8, 127_u8, 156_u8, 157_u8, 158_u8, 159_u8, 160_u8, 161_u8, 162_u8, 131_u8,
            121_u8, 165_u8, 166_u8, 167_u8, 67_u8, 153_u8, 170_u8, 171_u8, 172_u8, 173_u8, 174_u8,
            175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8, 181_u8, 182_u8, 183_u8, 184_u8, 185_u8,
            186_u8, 187_u8, 188_u8, 189_u8, 190_u8, 191_u8, 192_u8, 193_u8, 194_u8, 195_u8, 196_u8,
            197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8, 206_u8, 207_u8,
            208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 187_u8, 217_u8, 218_u8,
            219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8, 228_u8, 229_u8,
            230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8, 240_u8,
            241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8, 251_u8,
            252_u8, 253_u8, 254_u8, 255_u8,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static ScoreRemapBldg_55: std::sync::OnceLock<ScoreRemapBldg_55_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScoreRemapBldg_55_get() -> &'static [u8; 256] {
    &ScoreRemapBldg_55.get_or_init(|| unsafe { __static_init_ScoreRemapBldg_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScoreRemapBldg_55_get_mut() -> &'static mut [u8; 256] {
    let cell = ScoreRemapBldg_55.get_or_init(|| unsafe { __static_init_ScoreRemapBldg_55() });
    &mut (*(cell as *const ScoreRemapBldg_55_SyncCell<[u8; 256]> as *mut ScoreRemapBldg_55_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScoreRemapFBall_56_SyncCell<T>(T);
impl<T> std::ops::Deref for ScoreRemapFBall_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScoreRemapFBall_56_SyncCell<T> {}
unsafe impl<T> Send for ScoreRemapFBall_56_SyncCell<T> {}

unsafe fn __static_init_ScoreRemapFBall_56() -> ScoreRemapFBall_56_SyncCell<[u8; 256]> {
    ScoreRemapFBall_56_SyncCell(unsafe { 
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
            14_u8, 15_u8, 176_u8, 229_u8, 130_u8, 228_u8, 227_u8, 226_u8, 177_u8, 208_u8, 225_u8,
            224_u8, 209_u8, 210_u8, 211_u8, 212_u8, 223_u8, 213_u8, 32_u8, 33_u8, 34_u8, 35_u8,
            36_u8, 37_u8, 38_u8, 39_u8, 40_u8, 41_u8, 230_u8, 231_u8, 160_u8, 232_u8, 46_u8, 47_u8,
            48_u8, 49_u8, 50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8,
            60_u8, 61_u8, 62_u8, 63_u8, 64_u8, 65_u8, 66_u8, 67_u8, 68_u8, 69_u8, 70_u8, 71_u8,
            72_u8, 73_u8, 74_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 80_u8, 81_u8, 82_u8, 83_u8,
            84_u8, 85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8,
            96_u8, 97_u8, 98_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8,
            107_u8, 108_u8, 109_u8, 110_u8, 111_u8, 112_u8, 113_u8, 114_u8, 115_u8, 116_u8, 117_u8,
            118_u8, 119_u8, 120_u8, 121_u8, 122_u8, 123_u8, 124_u8, 125_u8, 126_u8, 127_u8, 128_u8,
            129_u8, 130_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8,
            140_u8, 141_u8, 142_u8, 143_u8, 144_u8, 145_u8, 146_u8, 147_u8, 148_u8, 149_u8, 150_u8,
            151_u8, 152_u8, 153_u8, 154_u8, 155_u8, 156_u8, 157_u8, 158_u8, 159_u8, 160_u8, 161_u8,
            162_u8, 163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8, 170_u8, 171_u8, 172_u8,
            173_u8, 174_u8, 175_u8, 176_u8, 177_u8, 178_u8, 179_u8, 180_u8, 181_u8, 182_u8, 183_u8,
            184_u8, 185_u8, 186_u8, 187_u8, 188_u8, 189_u8, 190_u8, 191_u8, 192_u8, 193_u8, 194_u8,
            195_u8, 196_u8, 197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 203_u8, 204_u8, 205_u8,
            206_u8, 207_u8, 208_u8, 209_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 216_u8,
            217_u8, 218_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 225_u8, 226_u8, 227_u8,
            228_u8, 229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8, 235_u8, 236_u8, 237_u8, 238_u8,
            239_u8, 240_u8, 241_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8,
            250_u8, 251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static ScoreRemapFBall_56: std::sync::OnceLock<ScoreRemapFBall_56_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScoreRemapFBall_56_get() -> &'static [u8; 256] {
    &ScoreRemapFBall_56.get_or_init(|| unsafe { __static_init_ScoreRemapFBall_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScoreRemapFBall_56_get_mut() -> &'static mut [u8; 256] {
    let cell = ScoreRemapFBall_56.get_or_init(|| unsafe { __static_init_ScoreRemapFBall_56() });
    &mut (*(cell as *const ScoreRemapFBall_56_SyncCell<[u8; 256]> as *mut ScoreRemapFBall_56_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BlitList_31_SyncCell<T>(T);
impl<T> std::ops::Deref for BlitList_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BlitList_31_SyncCell<T> {}
unsafe impl<T> Send for BlitList_31_SyncCell<T> {}

unsafe fn __static_init_BlitList_31() -> BlitList_31_SyncCell<TextBlitClass> {
    BlitList_31_SyncCell(unsafe { 
        {
            let mut __static = {
                let mut __v: TextBlitClass = std::mem::zeroed();
                
                __v
            };
            __static
        }
    
    })
}

/// The static, initialised exactly once.
pub static BlitList_31: std::sync::OnceLock<BlitList_31_SyncCell<TextBlitClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BlitList_31_get() -> &'static TextBlitClass {
    &BlitList_31.get_or_init(|| unsafe { __static_init_BlitList_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BlitList_31_get_mut() -> &'static mut TextBlitClass {
    let cell = BlitList_31.get_or_init(|| unsafe { __static_init_BlitList_31() });
    &mut (*(cell as *const BlitList_31_SyncCell<TextBlitClass> as *mut BlitList_31_SyncCell<TextBlitClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScreenNames_57_SyncCell<T>(T);
impl<T> std::ops::Deref for ScreenNames_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScreenNames_57_SyncCell<T> {}
unsafe impl<T> Send for ScreenNames_57_SyncCell<T> {}

unsafe fn __static_init_ScreenNames_57() -> ScreenNames_57_SyncCell<[*mut c_char; 2]> {
    ScreenNames_57_SyncCell(unsafe { 
        [
            (c"S-GDIIN2.WSA".as_ptr()).cast_mut(),
            (c"SCRSCN1.WSA".as_ptr()).cast_mut(),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static ScreenNames_57: std::sync::OnceLock<ScreenNames_57_SyncCell<[*mut c_char; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScreenNames_57_get() -> &'static [*mut c_char; 2] {
    &ScreenNames_57.get_or_init(|| unsafe { __static_init_ScreenNames_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScreenNames_57_get_mut() -> &'static mut [*mut c_char; 2] {
    let cell = ScreenNames_57.get_or_init(|| unsafe { __static_init_ScreenNames_57() });
    &mut (*(cell as *const ScreenNames_57_SyncCell<[*mut c_char; 2]> as *mut ScreenNames_57_SyncCell<[*mut c_char; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StreamLowImpact_58_SyncCell<T>(T);
impl<T> std::ops::Deref for StreamLowImpact_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StreamLowImpact_58_SyncCell<T> {}
unsafe impl<T> Send for StreamLowImpact_58_SyncCell<T> {}

unsafe fn __static_init_StreamLowImpact_58() -> StreamLowImpact_58_SyncCell<i32> {
    StreamLowImpact_58_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static StreamLowImpact_58: std::sync::OnceLock<StreamLowImpact_58_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StreamLowImpact_58_get() -> &'static i32 {
    &StreamLowImpact_58.get_or_init(|| unsafe { __static_init_StreamLowImpact_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StreamLowImpact_58_get_mut() -> &'static mut i32 {
    let cell = StreamLowImpact_58.get_or_init(|| unsafe { __static_init_StreamLowImpact_58() });
    &mut (*(cell as *const StreamLowImpact_58_SyncCell<i32> as *mut StreamLowImpact_58_SyncCell<i32>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Fame {
    pub name: [c_char; 12],
    pub score: i32,
    pub level: i32,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScoreObjs_39_SyncCell<T>(T);
impl<T> std::ops::Deref for ScoreObjs_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScoreObjs_39_SyncCell<T> {}
unsafe impl<T> Send for ScoreObjs_39_SyncCell<T> {}

unsafe fn __static_init_ScoreObjs_39() -> ScoreObjs_39_SyncCell<[*mut ScoreAnimClass; 8]> {
    ScoreObjs_39_SyncCell(unsafe {  [std::ptr::null_mut(); 8] 
    })
}

/// The static, initialised exactly once.
pub static ScoreObjs_39: std::sync::OnceLock<ScoreObjs_39_SyncCell<[*mut ScoreAnimClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScoreObjs_39_get() -> &'static [*mut ScoreAnimClass; 8] {
    &ScoreObjs_39.get_or_init(|| unsafe { __static_init_ScoreObjs_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScoreObjs_39_get_mut() -> &'static mut [*mut ScoreAnimClass; 8] {
    let cell = ScoreObjs_39.get_or_init(|| unsafe { __static_init_ScoreObjs_39() });
    &mut (*(cell as *const ScoreObjs_39_SyncCell<[*mut ScoreAnimClass; 8]> as *mut ScoreObjs_39_SyncCell<[*mut ScoreAnimClass; 8]>)).0
}
pub unsafe fn Alloc_Object_59<T>(mut obj: *mut T) -> i32 {
    let mut i: i32 = 0_i32;
    let mut ret: i32 = 0_i32;
    i = {
        ret = 0;
        ret
    };
    'loop_: while ((i) < (8)) {
        'for_body: {
            if !(!((*ScoreObjs_39_get_mut())[(i) as usize])
                .is_null())
            {
                (*ScoreObjs_39_get_mut())[(i) as usize] = obj.cast::<ScoreAnimClass>();
                ret = i;
                break 'loop_;
            }
        }
        i.postfix_inc();
    }
    return (ret);
}
impl TextBlitClass {
pub unsafe fn Add(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut dx: i32,
        mut dy: i32,
        mut w: i32,
        mut h: i32,
    ) {
        if (((*this).Count) < (128)) {
            (*this).BlitListo[((*this).Count) as usize].SourceX = x;
            (*this).BlitListo[((*this).Count) as usize].SourceY = y;
            (*this).BlitListo[((*this).Count) as usize].DestX = dx;
            (*this).BlitListo[((*this).Count) as usize].DestY = dy;
            (*this).BlitListo[((*this).Count) as usize].Width = w;
            (*this).BlitListo[((*this).Count) as usize].Height = h;
            (*this).Count.postfix_inc();
        }
    }
pub unsafe fn Clear(this: *mut Self) {
        (*this).Count = 0;
    }
pub unsafe fn Update(this: *mut Self) {
        if !(*TextPrintBuffer_30_get_mut()).is_null() {
            if (unsafe {
                crate::rec_lock(
                    &raw mut (*crate::hid_page()),
                )
            }) {
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < ((*this).Count)) {
                        'for_body: {
                            (unsafe {
                                let _sx: i32 = (*this).BlitListo[(i) as usize].SourceX;
                                let _sy: i32 = (*this).BlitListo[(i) as usize].SourceY;
                                let _dx: i32 = (*this).BlitListo[(i) as usize].DestX;
                                let _dy: i32 = (*this).BlitListo[(i) as usize].DestY;
                                let _w: i32 = (*this).BlitListo[(i) as usize].Width;
                                let _h: i32 = (*this).BlitListo[(i) as usize].Height;
                                crate::rec_blit_2(
                                    &raw mut (*(*TextPrintBuffer_30_get_mut())),
                                    &mut (*crate::hid_page()),
                                    _sx,
                                    _sy,
                                    _dx,
                                    _dy,
                                    _w,
                                    _h,
                                    true,
                                )
                            });
                        }
                        i.postfix_inc();
                    }
                }
                (unsafe {
                    crate::rec_unlock(
                        &raw mut (*crate::hid_page()),
                    )
                });
            }
        }
    }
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

unsafe fn __static_init__redpal_60() -> _redpal_60_SyncCell<[c_char; 16]> {
    _redpal_60_SyncCell(unsafe { 
        [
            (32 as c_char),
            (34 as c_char),
            (36 as c_char),
            (38 as c_char),
            (40 as c_char),
            (40 as c_char),
            (40 as c_char),
            (40 as c_char),
            (40 as c_char),
            (41 as c_char),
            (42 as c_char),
            (43 as c_char),
            (44 as c_char),
            (45 as c_char),
            (33 as c_char),
            (47 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _redpal_60: std::sync::OnceLock<_redpal_60_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _redpal_60_get() -> &'static [c_char; 16] {
    &_redpal_60.get_or_init(|| unsafe { __static_init__redpal_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _redpal_60_get_mut() -> &'static mut [c_char; 16] {
    let cell = _redpal_60.get_or_init(|| unsafe { __static_init__redpal_60() });
    &mut (*(cell as *const _redpal_60_SyncCell<[c_char; 16]> as *mut _redpal_60_SyncCell<[c_char; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _greenpal_61_SyncCell<T>(T);
impl<T> std::ops::Deref for _greenpal_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _greenpal_61_SyncCell<T> {}
unsafe impl<T> Send for _greenpal_61_SyncCell<T> {}

unsafe fn __static_init__greenpal_61() -> _greenpal_61_SyncCell<[c_char; 16]> {
    _greenpal_61_SyncCell(unsafe { 
        [
            (16 as c_char),
            (18 as c_char),
            (20 as c_char),
            (22 as c_char),
            (24 as c_char),
            (24 as c_char),
            (24 as c_char),
            (24 as c_char),
            (24 as c_char),
            (25 as c_char),
            (26 as c_char),
            (27 as c_char),
            (28 as c_char),
            (29 as c_char),
            (16 as c_char),
            (31 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _greenpal_61: std::sync::OnceLock<_greenpal_61_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _greenpal_61_get() -> &'static [c_char; 16] {
    &_greenpal_61.get_or_init(|| unsafe { __static_init__greenpal_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _greenpal_61_get_mut() -> &'static mut [c_char; 16] {
    let cell = _greenpal_61.get_or_init(|| unsafe { __static_init__greenpal_61() });
    &mut (*(cell as *const _greenpal_61_SyncCell<[c_char; 16]> as *mut _greenpal_61_SyncCell<[c_char; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _bluepal_62_SyncCell<T>(T);
impl<T> std::ops::Deref for _bluepal_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _bluepal_62_SyncCell<T> {}
unsafe impl<T> Send for _bluepal_62_SyncCell<T> {}

unsafe fn __static_init__bluepal_62() -> _bluepal_62_SyncCell<[c_char; 16]> {
    _bluepal_62_SyncCell(unsafe { 
        [
            (96 as c_char),
            (98 as c_char),
            (100 as c_char),
            (102 as c_char),
            (104 as c_char),
            (104 as c_char),
            (104 as c_char),
            (104 as c_char),
            (104 as c_char),
            (105 as c_char),
            (106 as c_char),
            (107 as c_char),
            (108 as c_char),
            (109 as c_char),
            (97 as c_char),
            (111 as c_char),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _bluepal_62: std::sync::OnceLock<_bluepal_62_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _bluepal_62_get() -> &'static [c_char; 16] {
    &_bluepal_62.get_or_init(|| unsafe { __static_init__bluepal_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _bluepal_62_get_mut() -> &'static mut [c_char; 16] {
    let cell = _bluepal_62.get_or_init(|| unsafe { __static_init__bluepal_62() });
    &mut (*(cell as *const _bluepal_62_SyncCell<[c_char; 16]> as *mut _bluepal_62_SyncCell<[c_char; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _yellowpal_63_SyncCell<T>(T);
impl<T> std::ops::Deref for _yellowpal_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _yellowpal_63_SyncCell<T> {}
unsafe impl<T> Send for _yellowpal_63_SyncCell<T> {}

unsafe fn __static_init__yellowpal_63() -> _yellowpal_63_SyncCell<[u8; 16]> {
    _yellowpal_63_SyncCell(unsafe { 
    [
        0_u8, 0_u8, 236_u8, 0_u8, 235_u8, 0_u8, 234_u8, 0_u8, 233_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        237_u8, 0_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static _yellowpal_63: std::sync::OnceLock<_yellowpal_63_SyncCell<[u8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _yellowpal_63_get() -> &'static [u8; 16] {
    &_yellowpal_63.get_or_init(|| unsafe { __static_init__yellowpal_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _yellowpal_63_get_mut() -> &'static mut [u8; 16] {
    let cell = _yellowpal_63.get_or_init(|| unsafe { __static_init__yellowpal_63() });
    &mut (*(cell as *const _yellowpal_63_SyncCell<[u8; 16]> as *mut _yellowpal_63_SyncCell<[u8; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _casuax_64_SyncCell<T>(T);
impl<T> std::ops::Deref for _casuax_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _casuax_64_SyncCell<T> {}
unsafe impl<T> Send for _casuax_64_SyncCell<T> {}

unsafe fn __static_init__casuax_64() -> _casuax_64_SyncCell<[i32; 2]> {
    _casuax_64_SyncCell(unsafe {  [144, 146] 
    })
}

/// The static, initialised exactly once.
pub static _casuax_64: std::sync::OnceLock<_casuax_64_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _casuax_64_get() -> &'static [i32; 2] {
    &_casuax_64.get_or_init(|| unsafe { __static_init__casuax_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _casuax_64_get_mut() -> &'static mut [i32; 2] {
    let cell = _casuax_64.get_or_init(|| unsafe { __static_init__casuax_64() });
    &mut (*(cell as *const _casuax_64_SyncCell<[i32; 2]> as *mut _casuax_64_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _casuay_65_SyncCell<T>(T);
impl<T> std::ops::Deref for _casuay_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _casuay_65_SyncCell<T> {}
unsafe impl<T> Send for _casuay_65_SyncCell<T> {}

unsafe fn __static_init__casuay_65() -> _casuay_65_SyncCell<[i32; 2]> {
    _casuay_65_SyncCell(unsafe {  [78, 90] 
    })
}

/// The static, initialised exactly once.
pub static _casuay_65: std::sync::OnceLock<_casuay_65_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _casuay_65_get() -> &'static [i32; 2] {
    &_casuay_65.get_or_init(|| unsafe { __static_init__casuay_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _casuay_65_get_mut() -> &'static mut [i32; 2] {
    let cell = _casuay_65.get_or_init(|| unsafe { __static_init__casuay_65() });
    &mut (*(cell as *const _casuay_65_SyncCell<[i32; 2]> as *mut _casuay_65_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _gditxx_66_SyncCell<T>(T);
impl<T> std::ops::Deref for _gditxx_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _gditxx_66_SyncCell<T> {}
unsafe impl<T> Send for _gditxx_66_SyncCell<T> {}

unsafe fn __static_init__gditxx_66() -> _gditxx_66_SyncCell<[i32; 2]> {
    _gditxx_66_SyncCell(unsafe {  [150, 224] 
    })
}

/// The static, initialised exactly once.
pub static _gditxx_66: std::sync::OnceLock<_gditxx_66_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _gditxx_66_get() -> &'static [i32; 2] {
    &_gditxx_66.get_or_init(|| unsafe { __static_init__gditxx_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _gditxx_66_get_mut() -> &'static mut [i32; 2] {
    let cell = _gditxx_66.get_or_init(|| unsafe { __static_init__gditxx_66() });
    &mut (*(cell as *const _gditxx_66_SyncCell<[i32; 2]> as *mut _gditxx_66_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _gditxy_67_SyncCell<T>(T);
impl<T> std::ops::Deref for _gditxy_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _gditxy_67_SyncCell<T> {}
unsafe impl<T> Send for _gditxy_67_SyncCell<T> {}

unsafe fn __static_init__gditxy_67() -> _gditxy_67_SyncCell<[i32; 2]> {
    _gditxy_67_SyncCell(unsafe {  [90, 90] 
    })
}

/// The static, initialised exactly once.
pub static _gditxy_67: std::sync::OnceLock<_gditxy_67_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _gditxy_67_get() -> &'static [i32; 2] {
    &_gditxy_67.get_or_init(|| unsafe { __static_init__gditxy_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _gditxy_67_get_mut() -> &'static mut [i32; 2] {
    let cell = _gditxy_67.get_or_init(|| unsafe { __static_init__gditxy_67() });
    &mut (*(cell as *const _gditxy_67_SyncCell<[i32; 2]> as *mut _gditxy_67_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _nodtxx_68_SyncCell<T>(T);
impl<T> std::ops::Deref for _nodtxx_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _nodtxx_68_SyncCell<T> {}
unsafe impl<T> Send for _nodtxx_68_SyncCell<T> {}

unsafe fn __static_init__nodtxx_68() -> _nodtxx_68_SyncCell<[i32; 2]> {
    _nodtxx_68_SyncCell(unsafe {  [150, 224] 
    })
}

/// The static, initialised exactly once.
pub static _nodtxx_68: std::sync::OnceLock<_nodtxx_68_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _nodtxx_68_get() -> &'static [i32; 2] {
    &_nodtxx_68.get_or_init(|| unsafe { __static_init__nodtxx_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _nodtxx_68_get_mut() -> &'static mut [i32; 2] {
    let cell = _nodtxx_68.get_or_init(|| unsafe { __static_init__nodtxx_68() });
    &mut (*(cell as *const _nodtxx_68_SyncCell<[i32; 2]> as *mut _nodtxx_68_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _nodtxy_69_SyncCell<T>(T);
impl<T> std::ops::Deref for _nodtxy_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _nodtxy_69_SyncCell<T> {}
unsafe impl<T> Send for _nodtxy_69_SyncCell<T> {}

unsafe fn __static_init__nodtxy_69() -> _nodtxy_69_SyncCell<[i32; 2]> {
    _nodtxy_69_SyncCell(unsafe {  [102, 102] 
    })
}

/// The static, initialised exactly once.
pub static _nodtxy_69: std::sync::OnceLock<_nodtxy_69_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _nodtxy_69_get() -> &'static [i32; 2] {
    &_nodtxy_69.get_or_init(|| unsafe { __static_init__nodtxy_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _nodtxy_69_get_mut() -> &'static mut [i32; 2] {
    let cell = _nodtxy_69.get_or_init(|| unsafe { __static_init__nodtxy_69() });
    &mut (*(cell as *const _nodtxy_69_SyncCell<[i32; 2]> as *mut _nodtxy_69_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _bldggy_70_SyncCell<T>(T);
impl<T> std::ops::Deref for _bldggy_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _bldggy_70_SyncCell<T> {}
unsafe impl<T> Send for _bldggy_70_SyncCell<T> {}

unsafe fn __static_init__bldggy_70() -> _bldggy_70_SyncCell<[i32; 2]> {
    _bldggy_70_SyncCell(unsafe {  [138, 128] 
    })
}

/// The static, initialised exactly once.
pub static _bldggy_70: std::sync::OnceLock<_bldggy_70_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _bldggy_70_get() -> &'static [i32; 2] {
    &_bldggy_70.get_or_init(|| unsafe { __static_init__bldggy_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _bldggy_70_get_mut() -> &'static mut [i32; 2] {
    let cell = _bldggy_70.get_or_init(|| unsafe { __static_init__bldggy_70() });
    &mut (*(cell as *const _bldggy_70_SyncCell<[i32; 2]> as *mut _bldggy_70_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _bldgny_71_SyncCell<T>(T);
impl<T> std::ops::Deref for _bldgny_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _bldgny_71_SyncCell<T> {}
unsafe impl<T> Send for _bldgny_71_SyncCell<T> {}

unsafe fn __static_init__bldgny_71() -> _bldgny_71_SyncCell<[i32; 2]> {
    _bldgny_71_SyncCell(unsafe {  [150, 140] 
    })
}

/// The static, initialised exactly once.
pub static _bldgny_71: std::sync::OnceLock<_bldgny_71_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _bldgny_71_get() -> &'static [i32; 2] {
    &_bldgny_71.get_or_init(|| unsafe { __static_init__bldgny_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _bldgny_71_get_mut() -> &'static mut [i32; 2] {
    let cell = _bldgny_71.get_or_init(|| unsafe { __static_init__bldgny_71() });
    &mut (*(cell as *const _bldgny_71_SyncCell<[i32; 2]> as *mut _bldgny_71_SyncCell<[i32; 2]>)).0
}
pub unsafe fn Cycle_Wait_Click_91() {
    let mut counter: i32 = 0;
    let mut minclicks: i32 = 20;
    let mut timingtime: u64 = ((unsafe {
        crate::timer_time(&raw mut (*crate::tick_count()))
    }) as u64);
    (unsafe { crate::kbd_clear() });
    'loop_: while (minclicks != 0)
        || ((!(unsafe { crate::check_key() }))
            && (!((*ControlQ_51_get_mut()) != 0)))
    {
        if ((*crate::game_to_play()) == (2))
            || ((*crate::game_to_play()) == (1))
        {}
        (unsafe { Call_Back_Delay_86(1) });
        if (minclicks != 0) {
            minclicks.postfix_dec();
            (unsafe { crate::kbd_clear() });
        }
        counter = (((counter.prefix_inc_deref())) & (7));
        if !(counter != 0) {
            let mut r: u8 = 0_u8;
            let mut g: u8 = 0_u8;
            let mut b: u8 = 0_u8;
            r = (*(*crate::palette())
                .offset((((233) * (3)) + (0)) as isize));
            g = (*(*crate::palette())
                .offset((((233) * (3)) + (1)) as isize));
            b = (*(*crate::palette())
                .offset((((233) * (3)) + (2)) as isize));
            {
                let mut i: i32 = 233;
                'loop__7: while ((i) < (237)) {
                    'for_body: {
                        (*(*crate::palette())
                            .offset((((i) * (3)) + (0)) as isize)) =
                            (*(*crate::palette())
                                .offset(((((i) + (1)) * (3)) + (0)) as isize));
                        (*(*crate::palette())
                            .offset((((i) * (3)) + (1)) as isize)) =
                            (*(*crate::palette())
                                .offset(((((i) + (1)) * (3)) + (1)) as isize));
                        (*(*crate::palette())
                            .offset((((i) * (3)) + (2)) as isize)) =
                            (*(*crate::palette())
                                .offset(((((i) + (1)) * (3)) + (2)) as isize));
                    }
                    i.postfix_inc();
                }
            }
            (*(*crate::palette())
                .offset((((237) * (3)) + (0)) as isize)) = r;
            (*(*crate::palette())
                .offset((((237) * (3)) + (1)) as isize)) = g;
            (*(*crate::palette())
                .offset((((237) * (3)) + (2)) as isize)) = b;
            (unsafe {
                crate::rec_set_palette((*crate::palette()))
            });
        }
    }
    (unsafe { crate::kbd_clear() });
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _credsx_101_SyncCell<T>(T);
impl<T> std::ops::Deref for _credsx_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _credsx_101_SyncCell<T> {}
unsafe impl<T> Send for _credsx_101_SyncCell<T> {}

unsafe fn __static_init__credsx_101() -> _credsx_101_SyncCell<[i32; 2]> {
    _credsx_101_SyncCell(unsafe {  [276, 276] 
    })
}

/// The static, initialised exactly once.
pub static _credsx_101: std::sync::OnceLock<_credsx_101_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _credsx_101_get() -> &'static [i32; 2] {
    &_credsx_101.get_or_init(|| unsafe { __static_init__credsx_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _credsx_101_get_mut() -> &'static mut [i32; 2] {
    let cell = _credsx_101.get_or_init(|| unsafe { __static_init__credsx_101() });
    &mut (*(cell as *const _credsx_101_SyncCell<[i32; 2]> as *mut _credsx_101_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _credsy_102_SyncCell<T>(T);
impl<T> std::ops::Deref for _credsy_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _credsy_102_SyncCell<T> {}
unsafe impl<T> Send for _credsy_102_SyncCell<T> {}

unsafe fn __static_init__credsy_102() -> _credsy_102_SyncCell<[i32; 2]> {
    _credsy_102_SyncCell(unsafe {  [173, 58] 
    })
}

/// The static, initialised exactly once.
pub static _credsy_102: std::sync::OnceLock<_credsy_102_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _credsy_102_get() -> &'static [i32; 2] {
    &_credsy_102.get_or_init(|| unsafe { __static_init__credsy_102() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _credsy_102_get_mut() -> &'static mut [i32; 2] {
    let cell = _credsy_102.get_or_init(|| unsafe { __static_init__credsy_102() });
    &mut (*(cell as *const _credsy_102_SyncCell<[i32; 2]> as *mut _credsy_102_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _credpx_103_SyncCell<T>(T);
impl<T> std::ops::Deref for _credpx_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _credpx_103_SyncCell<T> {}
unsafe impl<T> Send for _credpx_103_SyncCell<T> {}

unsafe fn __static_init__credpx_103() -> _credpx_103_SyncCell<[i32; 2]> {
    _credpx_103_SyncCell(unsafe {  [228, 236] 
    })
}

/// The static, initialised exactly once.
pub static _credpx_103: std::sync::OnceLock<_credpx_103_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _credpx_103_get() -> &'static [i32; 2] {
    &_credpx_103.get_or_init(|| unsafe { __static_init__credpx_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _credpx_103_get_mut() -> &'static mut [i32; 2] {
    let cell = _credpx_103.get_or_init(|| unsafe { __static_init__credpx_103() });
    &mut (*(cell as *const _credpx_103_SyncCell<[i32; 2]> as *mut _credpx_103_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _credpy_104_SyncCell<T>(T);
impl<T> std::ops::Deref for _credpy_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _credpy_104_SyncCell<T> {}
unsafe impl<T> Send for _credpy_104_SyncCell<T> {}

unsafe fn __static_init__credpy_104() -> _credpy_104_SyncCell<[i32; 2]> {
    _credpy_104_SyncCell(unsafe {  [((189) - (12)), 74] 
    })
}

/// The static, initialised exactly once.
pub static _credpy_104: std::sync::OnceLock<_credpy_104_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _credpy_104_get() -> &'static [i32; 2] {
    &_credpy_104.get_or_init(|| unsafe { __static_init__credpy_104() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _credpy_104_get_mut() -> &'static mut [i32; 2] {
    let cell = _credpy_104.get_or_init(|| unsafe { __static_init__credpy_104() });
    &mut (*(cell as *const _credpy_104_SyncCell<[i32; 2]> as *mut _credpy_104_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _credtx_105_SyncCell<T>(T);
impl<T> std::ops::Deref for _credtx_105_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _credtx_105_SyncCell<T> {}
unsafe impl<T> Send for _credtx_105_SyncCell<T> {}

unsafe fn __static_init__credtx_105() -> _credtx_105_SyncCell<[i32; 2]> {
    _credtx_105_SyncCell(unsafe {  [182, 182] 
    })
}

/// The static, initialised exactly once.
pub static _credtx_105: std::sync::OnceLock<_credtx_105_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _credtx_105_get() -> &'static [i32; 2] {
    &_credtx_105.get_or_init(|| unsafe { __static_init__credtx_105() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _credtx_105_get_mut() -> &'static mut [i32; 2] {
    let cell = _credtx_105.get_or_init(|| unsafe { __static_init__credtx_105() });
    &mut (*(cell as *const _credtx_105_SyncCell<[i32; 2]> as *mut _credtx_105_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _credty_106_SyncCell<T>(T);
impl<T> std::ops::Deref for _credty_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _credty_106_SyncCell<T> {}
unsafe impl<T> Send for _credty_106_SyncCell<T> {}

unsafe fn __static_init__credty_106() -> _credty_106_SyncCell<[i32; 2]> {
    _credty_106_SyncCell(unsafe {  [((179) - (12)), 62] 
    })
}

/// The static, initialised exactly once.
pub static _credty_106: std::sync::OnceLock<_credty_106_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _credty_106_get() -> &'static [i32; 2] {
    &_credty_106.get_or_init(|| unsafe { __static_init__credty_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _credty_106_get_mut() -> &'static mut [i32; 2] {
    let cell = _credty_106.get_or_init(|| unsafe { __static_init__credty_106() });
    &mut (*(cell as *const _credty_106_SyncCell<[i32; 2]> as *mut _credty_106_SyncCell<[i32; 2]>)).0
}

pub unsafe fn Animate_Cursor_109(mut pos: i32, mut ypos: i32) {
    ypos += 7;
    if ((pos) != (*_lastpos_111_get_mut())) {
        (unsafe {
            let _sx: i32 =
                ((19) + ((*_lastpos_111_get_mut()) * (6)));
            let _sy: i32 = ypos;
            let _dx: i32 = (((19)
                + ((*_lastpos_111_get_mut()) * (6)))
                + (5));
            let _dy: i32 = ypos;
            crate::rec_draw_line(
                &raw mut (*(*PseudoSeenBuff_34_get_mut())),
                _sx,
                _sy,
                _dx,
                _dy,
                0_u8,
            )
        });
        (unsafe {
            let _sx: i32 = ((2)
                * ((19) + ((*_lastpos_111_get_mut()) * (6))));
            let _sy: i32 = ((2) * (ypos));
            let _dx: i32 = ((2)
                * (((19)
                    + ((*_lastpos_111_get_mut()) * (6)))
                    + (5)));
            let _dy: i32 = (((2) * (ypos)) + (1));
            crate::rec_fill_rect(
                &raw mut (*(*TextPrintBuffer_30_get_mut())),
                _sx,
                _sy,
                _dx,
                _dy,
                12_u8,
            )
        });
        (*_lastpos_111_get_mut()) = pos;
        (*_state_112_get_mut()) = 0;
    }
    (unsafe {
        let _sx: i32 = ((19) + ((pos) * (6)));
        let _sy: i32 = ypos;
        let _dx: i32 = (((19) + ((pos) * (6))) + (5));
        let _dy: i32 = ypos;
        crate::rec_draw_line(
            &raw mut (*(*PseudoSeenBuff_34_get_mut())),
            _sx,
            _sy,
            _dx,
            _dy,
            (if ((*_state_112_get_mut()) != 0) {
                10
            } else {
                0
            } as u8),
        )
    });
    (unsafe {
        let _sx: i32 = ((2) * ((19) + ((pos) * (6))));
        let _sy: i32 = ((2) * (ypos));
        let _dx: i32 = ((2) * (((19) + ((pos) * (6))) + (5)));
        let _dy: i32 = (((2) * (ypos)) + (1));
        crate::rec_fill_rect(
            &raw mut (*(*TextPrintBuffer_30_get_mut())),
            _sx,
            _sy,
            _dx,
            _dy,
            (if ((*_state_112_get_mut()) != 0) {
                10
            } else {
                12
            } as u8),
        )
    });
    if !((unsafe {
        crate::cdt_time(
            &raw mut (*_timer_113_get_mut()),
        )
    }) != 0)
    {
        (*_state_112_get_mut()) ^= 1;
        (unsafe {
            crate::cdt_set(
                &raw mut (*_timer_113_get_mut()),
                5_i64,
                1,
            )
        });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _lastpos_111_SyncCell<T>(T);
impl<T> std::ops::Deref for _lastpos_111_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _lastpos_111_SyncCell<T> {}
unsafe impl<T> Send for _lastpos_111_SyncCell<T> {}

unsafe fn __static_init__lastpos_111() -> _lastpos_111_SyncCell<i32> {
    _lastpos_111_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static _lastpos_111: std::sync::OnceLock<_lastpos_111_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _lastpos_111_get() -> &'static i32 {
    &_lastpos_111.get_or_init(|| unsafe { __static_init__lastpos_111() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _lastpos_111_get_mut() -> &'static mut i32 {
    let cell = _lastpos_111.get_or_init(|| unsafe { __static_init__lastpos_111() });
    &mut (*(cell as *const _lastpos_111_SyncCell<i32> as *mut _lastpos_111_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _state_112_SyncCell<T>(T);
impl<T> std::ops::Deref for _state_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _state_112_SyncCell<T> {}
unsafe impl<T> Send for _state_112_SyncCell<T> {}

unsafe fn __static_init__state_112() -> _state_112_SyncCell<i32> {
    _state_112_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static _state_112: std::sync::OnceLock<_state_112_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _state_112_get() -> &'static i32 {
    &_state_112.get_or_init(|| unsafe { __static_init__state_112() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _state_112_get_mut() -> &'static mut i32 {
    let cell = _state_112.get_or_init(|| unsafe { __static_init__state_112() });
    &mut (*(cell as *const _state_112_SyncCell<i32> as *mut _state_112_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _timer_113_SyncCell<T>(T);
impl<T> std::ops::Deref for _timer_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _timer_113_SyncCell<T> {}
unsafe impl<T> Send for _timer_113_SyncCell<T> {}

unsafe fn __static_init__timer_113() -> _timer_113_SyncCell<CountDownTimerClass> {
    _timer_113_SyncCell(unsafe { 
        {
            let mut __v: CountDownTimerClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static _timer_113: std::sync::OnceLock<_timer_113_SyncCell<CountDownTimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _timer_113_get() -> &'static CountDownTimerClass {
    &_timer_113.get_or_init(|| unsafe { __static_init__timer_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _timer_113_get_mut() -> &'static mut CountDownTimerClass {
    let cell = _timer_113.get_or_init(|| unsafe { __static_init__timer_113() });
    &mut (*(cell as *const _timer_113_SyncCell<CountDownTimerClass> as *mut _timer_113_SyncCell<CountDownTimerClass>)).0
}
pub unsafe fn Draw_InfantryMen_99() {
    let mut k: i32 = 0_i32;
    (unsafe {
        let _dest: *mut GraphicViewPortClass = crate::sysmem_page() as *mut GraphicViewPortClass;
        crate::rec_blit_1(
            &raw mut (*crate::sysmem_page()),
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
        crate::rec_set_logic_page(&mut (*crate::sysmem_page()))
    });
    k = 0;
    'loop_: while ((k) < (15)) {
        'for_body: {
            (unsafe { Draw_InfantryMan_114(k) });
        }
        k.postfix_inc();
    }
}
pub unsafe fn Draw_InfantryMan_114(mut index: i32) {
    let mut stage: i32 = 0_i32;
    if (((*InfantryMan_48_get_mut())[(index) as usize].anim)
        == (-1_i32))
    {
        return;
    }
    stage = (((*InfantryMan_48_get_mut())[(index) as usize]
        .stage)
        + ((*(*InfantryMan_48_get_mut())[(index) as usize]
            .Class)
            .DoControls[((*InfantryMan_48_get_mut())
            [(index) as usize]
            .anim) as usize]
            .Frame));
    (unsafe {
        let _shapefile: *const c_void =
            (*InfantryMan_48_get_mut())[(index) as usize]
                .shapefile;
        let _x: i32 =
            (*InfantryMan_48_get_mut())[(index) as usize].xpos;
        let _y: i32 =
            (*InfantryMan_48_get_mut())[(index) as usize].ypos;
        let _fadingdata: *const c_void =
            (*InfantryMan_48_get_mut())[(index) as usize]
                .remap;
        crate::rec_draw_shape(
            _shapefile,
            stage,
            _x,
            _y,
            0,
            (((256) | (32)) | (16)),
            _fadingdata,
            ((*crate::map())
                .UnitShadow
                .as_mut_ptr() as *const c_void),
        )
    });
    if (((*InfantryMan_48_get_mut())[(index) as usize]
        .delay.prefix_dec_deref() as i32)
        < (0))
    {
        (*InfantryMan_48_get_mut())[(index) as usize].delay =
            (3 as c_char);
        if ((*InfantryMan_48_get_mut())[(index) as usize]
            .stage.prefix_inc_deref()
            >= ((*(*InfantryMan_48_get_mut())
                [(index) as usize]
                .Class)
                .DoControls[((*InfantryMan_48_get_mut())[(index) as usize]
                .anim) as usize]
                .Count as i32))
        {
            if (((*InfantryMan_48_get_mut())
                [(index) as usize]
                .anim)
                >= (DoType_DO_GUN_DEATH as i32))
            {
                (*InfantryMan_48_get_mut())
                    [(index) as usize]
                    .anim = -1_i32;
            } else {
                (unsafe { New_Infantry_Anim_115(index, (DoType_DO_STAND_READY as i32)) });
            }
        }
    }
}
pub unsafe fn New_Infantry_Anim_115(mut index: i32, mut anim: i32) {
    (*InfantryMan_48_get_mut())[(index) as usize].anim = anim;
    (*InfantryMan_48_get_mut())[(index) as usize].stage = 0;
    if ((anim) >= (DoType_DO_GUN_DEATH as i32)) {
        (*InfantryMan_48_get_mut())[(index) as usize].delay =
            (1 as c_char);
    } else {
        (*InfantryMan_48_get_mut())[(index) as usize].delay =
            (((unsafe { crate::score_random() }) & (15)) as c_char);
    }
}
pub unsafe fn Draw_Bar_Graphs_100(
    mut i: i32,
    mut gkilled: i32,
    mut nkilled: i32,
    mut ckilled: i32,
) {
    if (gkilled != 0) {
        (unsafe {
            crate::rec_fill_rect(
                &raw mut (*(*crate::logic_page())),
                0,
                ((0) + (4)),
                ((0) + (if ((i) < (gkilled)) { (i) } else { (gkilled) })),
                ((0) + (5)),
                9_u8,
            )
        });
        (unsafe {
            crate::rec_draw_line(
                &raw mut (*(*crate::logic_page())),
                ((0) + (1)),
                ((0) + (6)),
                (((0) + (if ((i) < (gkilled)) { (i) } else { (gkilled) })) + (1)),
                ((0) + (6)),
                0_u8,
            )
        });
        (unsafe {
            let _sx: i32 = (((0) + (if ((i) < (gkilled)) { (i) } else { (gkilled) })) + (1));
            let _dx: i32 = (((0) + (if ((i) < (gkilled)) { (i) } else { (gkilled) })) + (1));
            crate::rec_draw_line(
                &raw mut (*(*crate::logic_page())),
                _sx,
                ((0) + (5)),
                _dx,
                ((0) + (5)),
                0_u8,
            )
        });
        if ((i) <= (gkilled)) {
            let mut anim: i32 = (*InfantryMan_48_get_mut())
                [((i) / (11)) as usize]
                .anim;
            if ((anim) != (-1_i32)) && ((anim) < (DoType_DO_GUN_DEATH as i32)) {
                if (((i) / (11)) != 0) {
                    (unsafe {
                        New_Infantry_Anim_115(
                            ((i) / (11)),
                            ((DoType_DO_GUN_DEATH as i32) + ((unsafe { crate::score_random() }) & (3))),
                        )
                    });
                } else {
                    (unsafe { New_Infantry_Anim_115(((i) / (11)), (DoType_DO_GUN_DEATH as i32)) });
                }
            }
        }
    }
    if (nkilled != 0) {
        (unsafe {
            crate::rec_fill_rect(
                &raw mut (*(*crate::logic_page())),
                0,
                ((0) + (16)),
                ((0) + (if ((i) < (nkilled)) { (i) } else { (nkilled) })),
                ((0) + (17)),
                8_u8,
            )
        });
        (unsafe {
            crate::rec_draw_line(
                &raw mut (*(*crate::logic_page())),
                ((0) + (1)),
                ((0) + (18)),
                (((0) + (if ((i) < (nkilled)) { (i) } else { (nkilled) })) + (1)),
                ((0) + (18)),
                0_u8,
            )
        });
        (unsafe {
            let _sx: i32 = (((0) + (if ((i) < (nkilled)) { (i) } else { (nkilled) })) + (1));
            let _dx: i32 = (((0) + (if ((i) < (nkilled)) { (i) } else { (nkilled) })) + (1));
            crate::rec_draw_line(
                &raw mut (*(*crate::logic_page())),
                _sx,
                ((0) + (17)),
                _dx,
                ((0) + (17)),
                0_u8,
            )
        });
        if ((i) <= (nkilled)) {
            let mut anim: i32 = (*InfantryMan_48_get_mut())
                [(((15) / (3)) + ((i) / (11))) as usize]
                .anim;
            if ((anim) != (-1_i32)) && ((anim) < (DoType_DO_GUN_DEATH as i32)) {
                if (((i) / (11)) != 0) {
                    (unsafe {
                        New_Infantry_Anim_115(
                            (((15) / (3)) + ((i) / (11))),
                            ((DoType_DO_GUN_DEATH as i32) + ((unsafe { crate::score_random() }) & (3))),
                        )
                    });
                } else {
                    (unsafe {
                        New_Infantry_Anim_115(
                            (((15) / (3)) + ((i) / (11))),
                            (DoType_DO_GUN_DEATH as i32),
                        )
                    });
                }
            }
        }
    }
    if (ckilled != 0) {
        (unsafe {
            crate::rec_fill_rect(
                &raw mut (*(*crate::logic_page())),
                0,
                ((0) + (28)),
                ((0) + (if ((i) < (ckilled)) { (i) } else { (ckilled) })),
                ((0) + (29)),
                8_u8,
            )
        });
        (unsafe {
            crate::rec_draw_line(
                &raw mut (*(*crate::logic_page())),
                ((0) + (1)),
                ((0) + (30)),
                (((0) + (if ((i) < (ckilled)) { (i) } else { (ckilled) })) + (1)),
                ((0) + (30)),
                0_u8,
            )
        });
        (unsafe {
            let _sx: i32 = (((0) + (if ((i) < (ckilled)) { (i) } else { (ckilled) })) + (1));
            let _dx: i32 = (((0) + (if ((i) < (ckilled)) { (i) } else { (ckilled) })) + (1));
            crate::rec_draw_line(
                &raw mut (*(*crate::logic_page())),
                _sx,
                ((0) + (29)),
                _dx,
                ((0) + (29)),
                0_u8,
            )
        });
        if ((i) <= (ckilled)) {
            let mut anim: i32 = (*InfantryMan_48_get_mut())
                [((((15) * (2)) / (3)) + ((i) / (11))) as usize]
                .anim;
            if ((anim) != (-1_i32)) && ((anim) < (DoType_DO_GUN_DEATH as i32)) {
                if (((i) / (11)) != 0) {
                    (unsafe {
                        New_Infantry_Anim_115(
                            ((((15) * (2)) / (3)) + ((i) / (11))),
                            ((DoType_DO_GUN_DEATH as i32) + ((unsafe { crate::score_random() }) & (3))),
                        )
                    });
                } else {
                    (unsafe {
                        New_Infantry_Anim_115(
                            ((((15) * (2)) / (3)) + ((i) / (11))),
                            (DoType_DO_GUN_DEATH as i32),
                        )
                    });
                }
            }
        }
    }
}
pub unsafe fn Call_Back_Delay_86(mut time: i32) {
    let mut cd: CountDownTimerClass = std::mem::zeroed();
    if !((*ControlQ_51_get_mut()) != 0) {
        if (unsafe { crate::kbd_down(4113) }) && (unsafe { crate::kbd_down(113) }) {
            (*ControlQ_51_get_mut()) = 1;
            (unsafe { crate::kbd_clear() });
        }
    }
    if ((*ControlQ_51_get_mut()) != 0) {
        time = 0;
    }
    (unsafe { crate::cdt_set(&raw mut cd, (time as i64), 1) });
    (*StreamLowImpact_58_get_mut()) = (true as i32);
    let mut __do_while = true;
    'loop_: while __do_while || ((unsafe { crate::cdt_time(&raw mut cd) }) != 0) {
        __do_while = false;
        (unsafe { crate::rec_call_back() });
        (unsafe { Animate_Score_Objs_108() });
        (unsafe {
            crate::rec_interpolate_2x_scale(
                (*PseudoSeenBuff_34_get_mut()),
                (&raw mut (*crate::hid_page())
                    as *mut GraphicViewPortClass),
                std::ptr::null(),
            )
        });
        (unsafe {
            TextBlitClass::Update(
                &raw mut (*BlitList_31_get_mut()),
            )
        });
        (unsafe {
            crate::rec_draw_mouse(
                &raw mut (*(*crate::ww_mouse())),
                (&raw mut (*crate::hid_page())
                    as *mut GraphicViewPortClass),
            )
        });
        (unsafe { crate::rec_blit_hid_page_to_seen_buff() });
        (unsafe {
            crate::rec_erase_mouse(
                &raw mut (*(*crate::ww_mouse())),
                (&raw mut (*crate::hid_page())
                    as *mut GraphicViewPortClass),
                1,
            )
        });
    }
    (*StreamLowImpact_58_get_mut()) = (false as i32);
}
pub unsafe fn Animate_Score_Objs_108() {
    (*StillUpdating_40_get_mut()) = false;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if !((*ScoreObjs_39_get_mut())[(i) as usize]).is_null() {
                    let __obj: *mut ScoreAnimClass =
                        (*ScoreObjs_39_get_mut())[(i) as usize];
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
                            MultiStagePrintClass::Update(
                                &mut *(__obj as *mut MultiStagePrintClass),
                            )
                        },
                        5 => unsafe {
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
pub unsafe fn Int_Print_116(mut a: i32) -> *mut c_char {
    (unsafe {
        cnc_sprintf(
            (*str_117_get_mut()).as_mut_ptr(),
            c"%d".as_ptr(),
            Box::new([(a).into()]),
        )
    });
    return (*str_117_get_mut()).as_mut_ptr();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct str_117_SyncCell<T>(T);
impl<T> std::ops::Deref for str_117_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for str_117_SyncCell<T> {}
unsafe impl<T> Send for str_117_SyncCell<T> {}

unsafe fn __static_init_str_117() -> str_117_SyncCell<[c_char; 10]> {
    str_117_SyncCell(unsafe {  [(0 as c_char); 10] 
    })
}

/// The static, initialised exactly once.
pub static str_117: std::sync::OnceLock<str_117_SyncCell<[c_char; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn str_117_get() -> &'static [c_char; 10] {
    &str_117.get_or_init(|| unsafe { __static_init_str_117() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn str_117_get_mut() -> &'static mut [c_char; 10] {
    let cell = str_117.get_or_init(|| unsafe { __static_init_str_117() });
    &mut (*(cell as *const str_117_SyncCell<[c_char; 10]> as *mut str_117_SyncCell<[c_char; 10]>)).0
}
pub unsafe fn Multi_Score_Presentation_118() {
    let mut i: i32 = 0_i32;
    let mut k: i32 = 0_i32;
    let mut oldfont: *mut c_void = std::ptr::null_mut();
    let mut anim: *mut c_void = std::ptr::null_mut();
    let mut oldfontxspacing: i32 = (*crate::font_x_spacing());
    let mut pal: *const c_char = std::ptr::null();
    (*crate::font_x_spacing()) = 0;
    (unsafe {
        crate::rec_override_mouse_shape(
            &raw mut (*crate::map()),
            0,
        )
    });
    (unsafe {
        crate::rec_queue_song(
            &raw mut (*crate::theme()),
            34,
        )
    });
    (*PseudoSeenBuff_34_get_mut()) = {
        let mut __p: *mut GraphicBufferClass = Box::leak(Box::new(std::mem::zeroed()));
        crate::rec_new_buffer(__p, 320, 200, std::ptr::null_mut());
        __p
    };
    (*TextPrintBuffer_30_get_mut()) = {
        let mut __p: *mut GraphicBufferClass = Box::leak(Box::new(std::mem::zeroed()));
        crate::rec_new_buffer(
            __p,
            (unsafe {
                GraphicViewPortClass::Get_Width(
                    &raw mut (*crate::seen_buff()),
                )
            }),
            (unsafe {
                GraphicViewPortClass::Get_Height(
                    &raw mut (*crate::seen_buff()),
                )
            }),
            std::ptr::null_mut(),
        );
        __p
    };
    (unsafe {
        TextBlitClass::Clear(&raw mut (*BlitList_31_get_mut()))
    });
    (unsafe {
        crate::rec_clear_page(
            &raw mut (*crate::sysmem_page()),
            0_u8,
        )
    });
    (unsafe {
        crate::rec_clear_page(
            &raw mut (*(*PseudoSeenBuff_34_get_mut())),
            0_u8,
        )
    });
    (unsafe {
        crate::rec_clear_page(
            &raw mut (*crate::hidden_page()),
            0_u8,
        )
    });
    (unsafe {
        crate::rec_clear_page(
            &raw mut (*(*TextPrintBuffer_30_get_mut())),
            0_u8,
        )
    });
    (unsafe { crate::rec_set_palette((*crate::black_palette())) });
    anim = (unsafe {
        crate::rec_open_animation(
            c"MLTIPLYR.WSA".as_ptr(),
            std::ptr::null_mut(),
            0_i64,
            (((0) | (2)) as i32),
            (*crate::palette()),
        )
    });
    (unsafe { crate::rec_hide_mouse() });
    (unsafe {
        crate::rec_clear_page(
            &raw mut (*crate::visible_page()),
            0_u8,
        )
    });
    (*crate::interpolation_palette_changed()) = 1;
    (*crate::interpolation_palette()) =
        (*crate::palette());
    (unsafe {
        crate::rec_increase_palette_luminance(
            (*crate::palette()),
            30,
            30,
            30,
            63,
        )
    });
    (unsafe {
        crate::rec_animate_frame(
            anim,
            &mut (*(*PseudoSeenBuff_34_get_mut())),
            1,
        )
    });
    (unsafe {
        crate::rec_interpolate_2x_scale(
            (*PseudoSeenBuff_34_get_mut()),
            (&raw mut (*crate::seen_buff())
                as *mut GraphicViewPortClass),
            c"MULTSCOR.PAL".as_ptr(),
        )
    });
    (unsafe {
        crate::rec_fade_palette_to(
            (*crate::palette()),
            ((60) / (8)),
            Some(crate::rec_call_back),
        )
    });
    let mut frame: i32 = 1;
    'loop_: while ((frame) < (unsafe { crate::anim_frame_count(anim) })) {
        (unsafe {
            crate::rec_animate_frame(
                anim,
                &mut (*(*PseudoSeenBuff_34_get_mut())),
                frame.postfix_inc(),
            )
        });
        (unsafe { Call_Back_Delay_86(2) });
    }
    (unsafe { crate::rec_close_animation(anim) });
    oldfont =
        (unsafe { crate::rec_set_font((*crate::score_font_ptr())) });
    (unsafe { crate::rec_call_back() });
    (unsafe {
        crate::rec_set_logic_page(
            &mut (*(*PseudoSeenBuff_34_get_mut())),
        )
    });
    if ((*crate::mplayer_cur_game()) == ((4) - (1))) {
        i = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                k = 0;
                'loop__8: while ((k) < ((4) - (1))) {
                    'for_body_4: {
                        (*crate::mplayer_score())
                            [(i) as usize]
                            .Kills[(k) as usize] =
                            (*crate::mplayer_score())
                                [(i) as usize]
                                .Kills[((k) + (1)) as usize];
                    }
                    k.postfix_inc();
                }
            }
            i.postfix_inc();
        }
    }
    let mut y: i32 = 41;
    i = 0;
    'loop_: while ((i) < (8)) {
        'for_body: {
            if (cnc_strlen(
                ((*crate::mplayer_score())[(i) as usize]
                    .Name
                    .as_mut_ptr())
                .cast_const(),
            ) != 0)
            {
                pal = ((*_colors_126_get_mut())
                    [((*crate::mplayer_score())
                        [(i) as usize]
                        .Color) as usize] as *const c_char);
                (unsafe {
                    Alloc_Object_59({
                        let mut __p: *mut ScorePrintClass =
                            Box::leak(Box::new(std::mem::zeroed()));
                        ScorePrintClass::construct_4(
                            __p,
                            ((*crate::mplayer_score())
                                [(i) as usize]
                                .Name
                                .as_mut_ptr()
                                as *const c_void),
                            15,
                            y,
                            (pal as *const c_void),
                            0,
                        );
                        __p
                    })
                });
                (unsafe { Call_Back_Delay_86(20) });
                (unsafe {
                    Alloc_Object_59({
                        let mut __p: *mut ScorePrintClass =
                            Box::leak(Box::new(std::mem::zeroed()));
                        ScorePrintClass::construct_4(
                            __p,
                            ((unsafe {
                                Int_Print_116(
                                    (*crate::mplayer_score())[(i) as usize]
                                        .Wins,
                                )
                            }) as *const c_void),
                            118,
                            y,
                            (pal as *const c_void),
                            0,
                        );
                        __p
                    })
                });
                (unsafe { Call_Back_Delay_86(6) });
                k = 0;
                'loop__9: while ((k)
                    <= (if ((*crate::mplayer_cur_game())
                        < ((4) - (2)))
                    {
                        (*crate::mplayer_cur_game())
                    } else {
                        ((4) - (2))
                    }))
                {
                    'for_body_5: {
                        if (((*crate::mplayer_score())
                            [(i) as usize]
                            .Kills[(k) as usize])
                            >= (0))
                        {
                            (unsafe {
                                Alloc_Object_59({
                                    let mut __p: *mut ScorePrintClass =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    ScorePrintClass::construct_4(
                                        __p,
                                        ((unsafe {
                                            Int_Print_116(
                                                (*crate::mplayer_score())
                                                    [(i) as usize]
                                                    .Kills
                                                    [(k) as usize],
                                            )
                                        })
                                            as *const c_void),
                                        ((225) + ((24) * (k))),
                                        y,
                                        (pal as *const c_void),
                                        0,
                                    );
                                    __p
                                })
                            });
                            (unsafe { Call_Back_Delay_86(6) });
                        }
                    }
                    k.postfix_inc();
                }
                y += 12;
            }
        }
        i.postfix_inc();
    }
    (unsafe {
        Alloc_Object_59({
            let mut __p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
            ScorePrintClass::construct_3(
                __p,
                576,
                109,
                185,
                ((*_cycleyellowpal_119_get_mut()).as_ptr()
                    as *const c_void),
                0,
            );
            __p
        })
    });
    (unsafe { Cycle_Wait_Click_91() });
    i = 0;
    'loop_: while ((i) < (8)) {
        'for_body: {
            if !((*ScoreObjs_39_get_mut())[(i) as usize])
                .is_null()
            {
                {
                    let mut __p = (*ScoreObjs_39_get_mut())
                        [(i) as usize];
                    if !__p.is_null() {
                        
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (*ScoreObjs_39_get_mut())[(i) as usize] =
                    std::ptr::null_mut();
            }
        }
        i.postfix_inc();
    }
    (unsafe {
        crate::rec_queue_song(
            &raw mut (*crate::theme()),
            (-1_i32),
        )
    });
    (unsafe {
        crate::rec_fade_palette_to(
            (*crate::black_palette()),
            ((60) / (8)),
            None,
        )
    });
    (unsafe {
        crate::rec_clear_page(
            &raw mut (*crate::visible_page()),
            0_u8,
        )
    });
    (unsafe { crate::rec_set_palette((*crate::game_palette())) });
    (unsafe {
        crate::rec_set_logic_page(&mut (*crate::seen_buff()))
    });
    {
        let mut __p = (*PseudoSeenBuff_34_get_mut());
        if !__p.is_null() {
            
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    {
        let mut __p = (*TextPrintBuffer_30_get_mut());
        if !__p.is_null() {
            
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    (unsafe {
        TextBlitClass::Clear(&raw mut (*BlitList_31_get_mut()))
    });
    (unsafe { crate::rec_set_font((oldfont).cast_const()) });
    (*crate::font_x_spacing()) = oldfontxspacing;
    (*ControlQ_51_get_mut()) = 0;
    (unsafe { crate::rec_show_mouse() });
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _cycleyellowpal_119_SyncCell<T>(T);
impl<T> std::ops::Deref for _cycleyellowpal_119_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _cycleyellowpal_119_SyncCell<T> {}
unsafe impl<T> Send for _cycleyellowpal_119_SyncCell<T> {}

unsafe fn __static_init__cycleyellowpal_119() -> _cycleyellowpal_119_SyncCell<[u8; 16]> {
    _cycleyellowpal_119_SyncCell(unsafe { 
        [
            0_u8, 236_u8, 235_u8, 234_u8, 233_u8, 233_u8, 233_u8, 0_u8, 233_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 237_u8, 0_u8,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _cycleyellowpal_119: std::sync::OnceLock<_cycleyellowpal_119_SyncCell<[u8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _cycleyellowpal_119_get() -> &'static [u8; 16] {
    &_cycleyellowpal_119.get_or_init(|| unsafe { __static_init__cycleyellowpal_119() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _cycleyellowpal_119_get_mut() -> &'static mut [u8; 16] {
    let cell = _cycleyellowpal_119.get_or_init(|| unsafe { __static_init__cycleyellowpal_119() });
    &mut (*(cell as *const _cycleyellowpal_119_SyncCell<[u8; 16]> as *mut _cycleyellowpal_119_SyncCell<[u8; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _greenpal_120_SyncCell<T>(T);
impl<T> std::ops::Deref for _greenpal_120_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _greenpal_120_SyncCell<T> {}
unsafe impl<T> Send for _greenpal_120_SyncCell<T> {}

unsafe fn __static_init__greenpal_120() -> _greenpal_120_SyncCell<[u8; 16]> {
    _greenpal_120_SyncCell(unsafe { 
    [
        0_u8, 18_u8, 20_u8, 22_u8, 24_u8, 24_u8, 24_u8, 0_u8, 24_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        16_u8, 0_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static _greenpal_120: std::sync::OnceLock<_greenpal_120_SyncCell<[u8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _greenpal_120_get() -> &'static [u8; 16] {
    &_greenpal_120.get_or_init(|| unsafe { __static_init__greenpal_120() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _greenpal_120_get_mut() -> &'static mut [u8; 16] {
    let cell = _greenpal_120.get_or_init(|| unsafe { __static_init__greenpal_120() });
    &mut (*(cell as *const _greenpal_120_SyncCell<[u8; 16]> as *mut _greenpal_120_SyncCell<[u8; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _redpal_121_SyncCell<T>(T);
impl<T> std::ops::Deref for _redpal_121_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _redpal_121_SyncCell<T> {}
unsafe impl<T> Send for _redpal_121_SyncCell<T> {}

unsafe fn __static_init__redpal_121() -> _redpal_121_SyncCell<[u8; 16]> {
    _redpal_121_SyncCell(unsafe { 
    [
        0_u8, 34_u8, 36_u8, 38_u8, 40_u8, 40_u8, 40_u8, 0_u8, 40_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        32_u8, 0_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static _redpal_121: std::sync::OnceLock<_redpal_121_SyncCell<[u8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _redpal_121_get() -> &'static [u8; 16] {
    &_redpal_121.get_or_init(|| unsafe { __static_init__redpal_121() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _redpal_121_get_mut() -> &'static mut [u8; 16] {
    let cell = _redpal_121.get_or_init(|| unsafe { __static_init__redpal_121() });
    &mut (*(cell as *const _redpal_121_SyncCell<[u8; 16]> as *mut _redpal_121_SyncCell<[u8; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _graypal_122_SyncCell<T>(T);
impl<T> std::ops::Deref for _graypal_122_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _graypal_122_SyncCell<T> {}
unsafe impl<T> Send for _graypal_122_SyncCell<T> {}

unsafe fn __static_init__graypal_122() -> _graypal_122_SyncCell<[u8; 16]> {
    _graypal_122_SyncCell(unsafe { 
    [
        0_u8, 202_u8, 203_u8, 204_u8, 205_u8, 205_u8, 205_u8, 0_u8, 205_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 200_u8, 0_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static _graypal_122: std::sync::OnceLock<_graypal_122_SyncCell<[u8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _graypal_122_get() -> &'static [u8; 16] {
    &_graypal_122.get_or_init(|| unsafe { __static_init__graypal_122() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _graypal_122_get_mut() -> &'static mut [u8; 16] {
    let cell = _graypal_122.get_or_init(|| unsafe { __static_init__graypal_122() });
    &mut (*(cell as *const _graypal_122_SyncCell<[u8; 16]> as *mut _graypal_122_SyncCell<[u8; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _orangepal_123_SyncCell<T>(T);
impl<T> std::ops::Deref for _orangepal_123_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _orangepal_123_SyncCell<T> {}
unsafe impl<T> Send for _orangepal_123_SyncCell<T> {}

unsafe fn __static_init__orangepal_123() -> _orangepal_123_SyncCell<[u8; 16]> {
    _orangepal_123_SyncCell(unsafe { 
    [
        0_u8, 209_u8, 210_u8, 211_u8, 212_u8, 212_u8, 212_u8, 0_u8, 212_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 208_u8, 0_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static _orangepal_123: std::sync::OnceLock<_orangepal_123_SyncCell<[u8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _orangepal_123_get() -> &'static [u8; 16] {
    &_orangepal_123.get_or_init(|| unsafe { __static_init__orangepal_123() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _orangepal_123_get_mut() -> &'static mut [u8; 16] {
    let cell = _orangepal_123.get_or_init(|| unsafe { __static_init__orangepal_123() });
    &mut (*(cell as *const _orangepal_123_SyncCell<[u8; 16]> as *mut _orangepal_123_SyncCell<[u8; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _bluepal_124_SyncCell<T>(T);
impl<T> std::ops::Deref for _bluepal_124_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _bluepal_124_SyncCell<T> {}
unsafe impl<T> Send for _bluepal_124_SyncCell<T> {}

unsafe fn __static_init__bluepal_124() -> _bluepal_124_SyncCell<[u8; 16]> {
    _bluepal_124_SyncCell(unsafe { 
    [
        0_u8, 2_u8, 10_u8, 11_u8, 11_u8, 11_u8, 11_u8, 0_u8, 11_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        9_u8, 0_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static _bluepal_124: std::sync::OnceLock<_bluepal_124_SyncCell<[u8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _bluepal_124_get() -> &'static [u8; 16] {
    &_bluepal_124.get_or_init(|| unsafe { __static_init__bluepal_124() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _bluepal_124_get_mut() -> &'static mut [u8; 16] {
    let cell = _bluepal_124.get_or_init(|| unsafe { __static_init__bluepal_124() });
    &mut (*(cell as *const _bluepal_124_SyncCell<[u8; 16]> as *mut _bluepal_124_SyncCell<[u8; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _yellowpal_125_SyncCell<T>(T);
impl<T> std::ops::Deref for _yellowpal_125_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _yellowpal_125_SyncCell<T> {}
unsafe impl<T> Send for _yellowpal_125_SyncCell<T> {}

unsafe fn __static_init__yellowpal_125() -> _yellowpal_125_SyncCell<[u8; 16]> {
    _yellowpal_125_SyncCell(unsafe { 
    [
        0_u8, 5_u8, 238_u8, 241_u8, 242_u8, 242_u8, 242_u8, 242_u8, 242_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 125_u8, 0_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static _yellowpal_125: std::sync::OnceLock<_yellowpal_125_SyncCell<[u8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _yellowpal_125_get() -> &'static [u8; 16] {
    &_yellowpal_125.get_or_init(|| unsafe { __static_init__yellowpal_125() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _yellowpal_125_get_mut() -> &'static mut [u8; 16] {
    let cell = _yellowpal_125.get_or_init(|| unsafe { __static_init__yellowpal_125() });
    &mut (*(cell as *const _yellowpal_125_SyncCell<[u8; 16]> as *mut _yellowpal_125_SyncCell<[u8; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _colors_126_SyncCell<T>(T);
impl<T> std::ops::Deref for _colors_126_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _colors_126_SyncCell<T> {}
unsafe impl<T> Send for _colors_126_SyncCell<T> {}

unsafe fn __static_init__colors_126() -> _colors_126_SyncCell<[*const u8; 6]> {
    _colors_126_SyncCell(unsafe { 
    [
        (*_yellowpal_125_get_mut()).as_ptr(),
        (*_redpal_121_get_mut()).as_ptr(),
        (*_bluepal_124_get_mut()).as_ptr(),
        (*_orangepal_123_get_mut()).as_ptr(),
        (*_greenpal_120_get_mut()).as_ptr(),
        (*_graypal_122_get_mut()).as_ptr(),
    ]

    })
}

/// The static, initialised exactly once.
pub static _colors_126: std::sync::OnceLock<_colors_126_SyncCell<[*const u8; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _colors_126_get() -> &'static [*const u8; 6] {
    &_colors_126.get_or_init(|| unsafe { __static_init__colors_126() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _colors_126_get_mut() -> &'static mut [*const u8; 6] {
    let cell = _colors_126.get_or_init(|| unsafe { __static_init__colors_126() });
    &mut (*(cell as *const _colors_126_SyncCell<[*const u8; 6]> as *mut _colors_126_SyncCell<[*const u8; 6]>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *InfantryMan_48_get();
    *ScorePass_49_get();
    *Beepy6_50_get();
    *ControlQ_51_get();
    *StillUpdating_40_get();
    *PseudoSeenBuff_34_get();
    *TextPrintBuffer_30_get();
    *RemapCiv_52_get();
    *ScoreRemapGrey_53_get();
    *ScoreRemapYellow_54_get();
    *ScoreRemapBldg_55_get();
    *ScoreRemapFBall_56_get();
    let _ = BlitList_31_get();
    *ScreenNames_57_get();
    *StreamLowImpact_58_get();
    *ScoreObjs_39_get();
}
