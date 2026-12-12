#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
#[repr(C)]
#[derive(Clone)]
pub struct FlasherClass {
    /// Packed bitfields: FlashCount bits 0..7, IsBlushing bits 7..8.
    pub Bits: u32,
    pub FlashCountPerPlayer: [u32; 20],
}
impl FlasherClass {
    #[inline]
    pub fn get_FlashCount(&self) -> u32 {
        (((self.Bits >> 0) & 0x7fu32) as u32)
    }

    #[inline]
    pub fn set_FlashCount(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x7fu32) << 0)) | ((((value & 0x7fu32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsBlushing(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsBlushing(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl FlasherClass {
pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (*this).set_FlashCount(0_u32);
        (*this).set_IsBlushing(0_u32);
        (&raw mut (*this).FlashCountPerPlayer).write([0_u32; 20]);
    }
pub unsafe fn Process(this: *mut Self) -> bool {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (20)) {
                'for_body: {
                    if ((*this).FlashCountPerPlayer[(i) as usize] != 0) {
                        (*this).FlashCountPerPlayer[(i) as usize].postfix_dec();
                    }
                }
                i.postfix_inc();
            }
        }
        if ((*this).get_FlashCount() != 0) {
            (*this).set_FlashCount((*this).get_FlashCount().wrapping_sub(1));
            (*this).set_IsBlushing( (false as u32));
            if ((((*this).get_FlashCount() as i32) & (1)) != 0) {
                (*this).set_IsBlushing( (true as u32));
            }
            return (true);
        }
        return (false);
    }
pub unsafe fn Get_Flashing_Flags(this: *const Self) -> u32 {
        let mut flags: u32 = 0_u32;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (20)) {
                'for_body: {
                    if (((*this).FlashCountPerPlayer[(i) as usize]) > (0_u32)) {
                        flags |= (((1) << (i)) as u32);
                    }
                }
                i.prefix_inc();
            }
        }
        return flags;
    }
}

pub unsafe fn __cpp2rust_init_globals() {}

// `FlasherClass(void)` from the shipped header: zero the count, clear the flag,
// and walk the per-player array to its own bound.
impl FlasherClass {
    pub unsafe fn construct(this: *mut Self) {
        unsafe { FlasherClass::construct_1(this, std::ptr::null()) };
    }
}
