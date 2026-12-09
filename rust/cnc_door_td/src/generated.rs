#[repr(C)]
#[derive(Copy, Clone)]
pub struct StageClass {
    pub Stage: u16,
    pub StageTimer: u8,
    pub Rate: u8,
}
impl StageClass {
    pub unsafe fn Fetch_Stage(this: *const Self) -> i32 {
        return ((*this).Stage as i32);
    }
    pub unsafe fn Fetch_Rate(this: *const Self) -> i32 {
        return ((*this).Rate as i32);
    }
    pub unsafe fn Set_Stage(this: *mut Self, mut stage: i32) {
        (*this).Stage = (stage as u16);
    }
    pub unsafe fn Set_Rate(this: *mut Self, mut rate: u8) {
        (*this).Rate = {
            (*this).StageTimer = rate;
            (*this).StageTimer
        };
    }
    pub unsafe fn AI(this: *mut Self) {}
    pub unsafe fn Graphic_Logic(this: *mut Self) -> bool {
        if ((*this).Rate != 0) {
            (*this).StageTimer.postfix_dec();
            if !((*this).StageTimer != 0) {
                (*this).Stage.postfix_inc();
                (*this).StageTimer = (*this).Rate;
                return true;
            }
        }
        return false;
    }
    pub unsafe fn Code_Pointers(this: *mut Self) {
        return;
    }
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        return;
    }
}
impl StageClass {
    /// `StageClass(void)` -- the shipped Tiberian Dawn spelling, transcribed.
    ///
    /// cpp2rust emitted this body inside `DefaultConstructibleUnsafe`, and the
    /// normaliser drops that trait's impls. The three bytes are the whole
    /// constructor, and they are the clock's initial state: a stopped stage
    /// driver with a zero rate.
    pub unsafe fn construct_0(this: *mut Self) {
        (*this).StageTimer = 0_u8;
        (*this).Stage = 0_u16;
        (*this).Rate = 0_u8;
    }
}

impl Default for StageClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: StageClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type anon_0 = u32;
pub const anon_0_IS_CLOSED: anon_0 = 0;
pub const anon_0_IS_OPENING: anon_0 = 1;
pub const anon_0_IS_OPEN: anon_0 = 2;
pub const anon_0_IS_CLOSING: anon_0 = 3;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DoorClass {
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_0,
    pub IsToRedraw: u32,
}
impl DoorClass {
pub unsafe fn Time_To_Redraw(this: *mut Self) -> bool {
        return (((*this).IsToRedraw) != 0);
    }
pub unsafe fn Clear_Redraw_Flag(this: *mut Self) {
        (*this).IsToRedraw = (false as u32);
    }
pub unsafe fn Is_Door_Opening(this: *mut Self) -> bool {
        return (((*this).State as i32) == (anon_0_IS_OPENING as i32));
    }
pub unsafe fn Is_Door_Closing(this: *mut Self) -> bool {
        return (((*this).State as i32) == (anon_0_IS_CLOSING as i32));
    }
pub unsafe fn Is_Door_Open(this: *mut Self) -> bool {
        return (((*this).State as i32) == (anon_0_IS_OPEN as i32));
    }
pub unsafe fn Is_Door_Closed(this: *mut Self) -> bool {
        return (((*this).State as i32) == (anon_0_IS_CLOSED as i32));
    }
pub unsafe fn Code_Pointers(this: *mut Self) {
        return;
    }
pub unsafe fn Decode_Pointers(this: *mut Self) {
        return;
    }
pub unsafe fn AI(this: *mut Self) {
        if (unsafe { StageClass::Graphic_Logic(&raw mut (*this).Control) }) {
            if ((unsafe { StageClass::Fetch_Stage(&raw const (*this).Control) })
                >= ((*this).Stages as i32))
            {
                (unsafe { StageClass::Set_Rate(&raw mut (*this).Control, 0_u8) });
                'switch: {
                    match { ((*this).State as i32) } {
                        __v if __v == (anon_0_IS_OPENING as i32) => {
                            (*this).State = anon_0_IS_OPEN;
                            break 'switch;
                        }
                        __v if __v == (anon_0_IS_CLOSING as i32) => {
                            (*this).State = anon_0_IS_CLOSED;
                            break 'switch;
                        }
                        _ => {}
                    }
                };
            }
            (*this).IsToRedraw = (true as u32);
        }
    }
pub unsafe fn Open_Door(this: *mut Self, mut rate: i32, mut stages: i32) -> bool {
        'switch: {
            match { ((*this).State as i32) } {
                __v if __v == (anon_0_IS_CLOSED as i32) || __v == (anon_0_IS_CLOSING as i32) => {
                    (*this).State = anon_0_IS_OPENING;
                    (*this).Stages = (((stages) - (1)) as u8);
                    (unsafe { StageClass::Set_Stage(&raw mut (*this).Control, 0) });
                    (unsafe { StageClass::Set_Rate(&raw mut (*this).Control, (rate as u8)) });
                    return (true);
                }
                _ => {}
            }
        };
        return (false);
    }
pub unsafe fn Close_Door(this: *mut Self, mut rate: i32, mut stages: i32) -> bool {
        'switch: {
            match { ((*this).State as i32) } {
                __v if __v == (anon_0_IS_OPEN as i32) || __v == (anon_0_IS_OPENING as i32) => {
                    (*this).State = anon_0_IS_CLOSING;
                    (*this).Stages = (((stages) - (1)) as u8);
                    (unsafe { StageClass::Set_Stage(&raw mut (*this).Control, 0) });
                    (unsafe { StageClass::Set_Rate(&raw mut (*this).Control, (rate as u8)) });
                    return (true);
                }
                _ => {}
            }
        };
        return (false);
    }
pub unsafe fn Door_Stage(this: *const Self) -> i32 {
        'switch: {
            match { ((*this).State as i32) } {
                __v if __v == (anon_0_IS_CLOSING as i32) => {
                    return ((((*this).Stages as i32) - (1))
                        - (unsafe { StageClass::Fetch_Stage(&raw const (*this).Control) }));
                }
                __v if __v == (anon_0_IS_CLOSED as i32) => {
                    return (0);
                }
                __v if __v == (anon_0_IS_OPENING as i32) => {
                    return (unsafe { StageClass::Fetch_Stage(&raw const (*this).Control) });
                }
                __v if __v == (anon_0_IS_OPEN as i32) => {
                    return (((*this).Stages as i32) - (1));
                }
                _ => {}
            }
        };
        return (0);
    }
}
impl DoorClass {
    /// `DoorClass::DoorClass(void)` -- the shipped spelling, transcribed.
    ///
    /// The stage driver is default-constructed first (it is a member, not a
    /// base), then the door is set closed with no stages and no redraw request.
    pub unsafe fn construct_0(this: *mut Self) {
        StageClass::construct_0(&raw mut (*this).Control);
        (*this).State = anon_0_IS_CLOSED;
        (*this).IsToRedraw = (false as u32);
        (*this).Stages = 0_u8;
    }
}

impl Default for DoorClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DoorClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {}
