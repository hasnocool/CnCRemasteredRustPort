pub type anon_0 = u32;
pub const anon_0_HOUSE_COUNT: anon_0 = 10;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FlasherClass {
    pub FlashCount: u32,
    pub IsBlushing: u32,
    pub FlashCountPerPlayer: [u32; 10],
}
impl Default for FlasherClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FlasherClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
impl FlasherClass {
pub unsafe fn Process(this: *mut Self) -> bool {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (anon_0_HOUSE_COUNT as i32)) {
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
            'loop_: while ((i) < (anon_0_HOUSE_COUNT as i32)) {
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
// and walk the per-player array to `HOUSE_COUNT` -- 10 in Tiberian Dawn.
impl FlasherClass {
    pub unsafe fn construct(this: *mut Self) {
        (*this).FlashCount = 0_u32;
        (*this).IsBlushing = (false as u32);
        let mut i: i32 = 0;
        while (i) < (anon_0_HOUSE_COUNT as i32) {
            (*this).FlashCountPerPlayer[(i) as usize] = 0_u32;
            i += 1;
        }
    }
}
