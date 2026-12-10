/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RandNumb_0_SyncCell<T>(T);
impl<T> std::ops::Deref for RandNumb_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RandNumb_0_SyncCell<T> {}
unsafe impl<T> Send for RandNumb_0_SyncCell<T> {}

unsafe fn __static_init_RandNumb_0() -> RandNumb_0_SyncCell<u32> {
    RandNumb_0_SyncCell(unsafe {  305436790_u32 
    })
}

/// The static, initialised exactly once.
pub static RandNumb_0: std::sync::OnceLock<RandNumb_0_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RandNumb_0_get() -> &'static u32 {
    &RandNumb_0.get_or_init(|| unsafe { __static_init_RandNumb_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RandNumb_0_get_mut() -> &'static mut u32 {
    let cell = RandNumb_0.get_or_init(|| unsafe { __static_init_RandNumb_0() });
    &mut (*(cell as *const RandNumb_0_SyncCell<u32> as *mut RandNumb_0_SyncCell<u32>)).0
}
pub unsafe fn IRandom(mut minval: i32, mut maxval: i32) -> i32 {
    let mut num: i32 = 0_i32;
    let mut mask: i32 = 0_i32;
    if ((minval) > (maxval)) {
        minval ^= maxval;
        maxval ^= minval;
        minval ^= maxval;
    }
    mask = (unsafe { Get_Random_Mask(((maxval) - (minval))) });
    'loop_: while (({
        num = (((unsafe { rand_unsafe() }) & (mask)) + (minval));
        num
    }) > (maxval))
    {}
    return (num);
}
pub unsafe fn Random() -> u8 {
    let mut rp: *mut u8 = ((&raw mut (*RandNumb_0_get_mut())
        as *mut u32) as *mut u8);
    let mut ral: u8 = (*rp.offset((0) as isize));
    let mut rcf: u32 = 0_u32;
    ral = (((ral as i32) >> (1)) as u8);
    ral = (((ral as i32) >> (1)) as u8);
    rcf = (((((*rp.offset((0) as isize)) as i32) >> (1)) as u32) & (1_u32));
    {
        let mut rncf: u32 = (((((*rp.offset((2) as isize)) as i32) >> (7)) as u32) & (1_u32));
        (*rp.offset((2) as isize)) =
            ((((((*rp.offset((2) as isize)) as i32) << (1)) as u32) | (rcf)) as u8);
        rcf = rncf;
    }
    {
        let mut rncf: u32 = (((((*rp.offset((1) as isize)) as i32) >> (7)) as u32) & (1_u32));
        (*rp.offset((1) as isize)) =
            ((((((*rp.offset((1) as isize)) as i32) << (1)) as u32) | (rcf)) as u8);
        rcf = rncf;
    }
    rcf = (!(rcf != 0) as u32);
    {
        let mut rsub: u32 =
            ((ral as u32).wrapping_sub(((*rp.offset((0) as isize)) as u32))).wrapping_sub(rcf);
        rcf = (((rsub) >> (8)) & (1_u32));
        ral = (rsub as u8);
    }
    rcf = ((ral as u32) & (1_u32));
    ral = (((ral as i32) >> (1)) as u8);
    (*rp.offset((0) as isize)) =
        ((((((*rp.offset((0) as isize)) as i32) >> (1)) as u32) | ((rcf) << (7))) as u8);
    return ((((*rp.offset((0) as isize)) as i32) ^ ((*rp.offset((1) as isize)) as i32)) as u8);
}
pub unsafe fn Get_Random_Mask(mut maxval: i32) -> i32 {
    if ((maxval as u32) == (0_u32)) {
        return (1);
    }
    {
        let mut mval: u32 = (maxval as u32);
        let mut mpos: u32 = (31_u32 as u32).wrapping_sub(((mval.leading_zeros() as i32) as u32));
        let mut mcount: u32 = (((mpos).wrapping_add((1_u32 as u32))) & (31_u32));
        return ((((1_u32) << (mcount)).wrapping_sub((1_u32 as u32))) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_init_globals() {
    *RandNumb_0_get();
}

pub unsafe fn rand_unsafe() -> i32 {
    unsafe {
        unsafe extern "C" {
            #[link_name = "rand"]
            fn libc_rand() -> i32;
        }
        libc_rand()
    }
}
