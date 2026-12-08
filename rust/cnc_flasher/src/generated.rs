#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
#[repr(C)]
#[derive(Clone)]
pub struct FlasherClass {
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer: [u32; 20],
}
impl FlasherClass {
pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).FlashCount).write(0_u32);
        (&raw mut (*this).IsBlushing).write(0_u32);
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
        if ((*this).FlashCount != 0) {
            (*this).FlashCount.postfix_dec();
            (*this).IsBlushing = (false as u32);
            if ((((*this).FlashCount as i32) & (1)) != 0) {
                (*this).IsBlushing = (true as u32);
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
