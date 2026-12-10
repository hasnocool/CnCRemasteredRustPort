#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BitmapClass {
    pub Width: i32,
    pub Height: i32,
    pub Data: *mut u8,
}
impl BitmapClass {
    pub unsafe fn construct(this: *mut Self, mut w: i32, mut h: i32, mut data: *mut u8) {
        (&raw mut (*this).Width).write(w);
        (&raw mut (*this).Height).write(h);
        (&raw mut (*this).Data).write(data);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TPoint2D {
    pub x: i32,
    pub y: i32,
}
impl TPoint2D {
    pub unsafe fn construct_1(this: *mut Self, mut xx: i32, mut yy: i32) {
        (&raw mut (*this).x).write(xx);
        (&raw mut (*this).y).write(yy);
    }
}
impl Default for TPoint2D {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TPoint2D = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub Data: *mut u8,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _SineTab_0_SyncCell<T>(T);
impl<T> std::ops::Deref for _SineTab_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _SineTab_0_SyncCell<T> {}
unsafe impl<T> Send for _SineTab_0_SyncCell<T> {}

unsafe fn __static_init__SineTab_0() -> _SineTab_0_SyncCell<[i32; 256]> {
    _SineTab_0_SyncCell(unsafe { 
    [
        0, 6, 12, 18, 25, 31, 37, 43, 49, 56, 62, 68, 74, 80, 86, 92, 97, 103, 109, 115, 120, 126,
        131, 136, 142, 147, 152, 157, 162, 167, 171, 176, 180, 185, 189, 193, 197, 201, 205, 209,
        212, 216, 219, 222, 225, 228, 231, 233, 236, 238, 240, 243, 244, 246, 248, 249, 251, 252,
        253, 254, 254, 255, 255, 255, 255, 255, 255, 255, 254, 254, 253, 252, 251, 249, 248, 246,
        245, 243, 241, 238, 236, 234, 231, 228, 225, 222, 219, 216, 213, 209, 205, 201, 198, 194,
        189, 185, 181, 176, 172, 167, 162, 157, 152, 147, 142, 137, 131, 126, 120, 115, 109, 104,
        98, 92, 86, 80, 74, 68, 62, 56, 50, 44, 37, 31, 25, 19, 12, 6, 0, -5_i32, -12_i32, -18_i32,
        -24_i32, -30_i32, -37_i32, -43_i32, -49_i32, -55_i32, -61_i32, -67_i32, -73_i32, -79_i32,
        -85_i32, -91_i32, -97_i32, -103_i32, -109_i32, -114_i32, -120_i32, -125_i32, -131_i32,
        -136_i32, -141_i32, -147_i32, -152_i32, -157_i32, -162_i32, -166_i32, -171_i32, -176_i32,
        -180_i32, -185_i32, -189_i32, -193_i32, -197_i32, -201_i32, -205_i32, -208_i32, -212_i32,
        -215_i32, -219_i32, -222_i32, -225_i32, -228_i32, -231_i32, -233_i32, -236_i32, -238_i32,
        -240_i32, -242_i32, -244_i32, -246_i32, -248_i32, -249_i32, -250_i32, -252_i32, -253_i32,
        -254_i32, -254_i32, -255_i32, -255_i32, -255_i32, -255_i32, -255_i32, -255_i32, -255_i32,
        -254_i32, -254_i32, -253_i32, -252_i32, -251_i32, -249_i32, -248_i32, -246_i32, -245_i32,
        -243_i32, -241_i32, -239_i32, -236_i32, -234_i32, -231_i32, -228_i32, -226_i32, -223_i32,
        -219_i32, -216_i32, -213_i32, -209_i32, -206_i32, -202_i32, -198_i32, -194_i32, -190_i32,
        -185_i32, -181_i32, -177_i32, -172_i32, -167_i32, -162_i32, -158_i32, -153_i32, -148_i32,
        -142_i32, -137_i32, -132_i32, -126_i32, -121_i32, -115_i32, -110_i32, -104_i32, -98_i32,
        -92_i32, -86_i32, -81_i32, -75_i32, -69_i32, -62_i32, -56_i32, -50_i32, -44_i32, -38_i32,
        -32_i32, -25_i32, -19_i32, -13_i32, -7_i32,
    ]

    })
}

/// The static, initialised exactly once.
pub static _SineTab_0: std::sync::OnceLock<_SineTab_0_SyncCell<[i32; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _SineTab_0_get() -> &'static [i32; 256] {
    &_SineTab_0.get_or_init(|| unsafe { __static_init__SineTab_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _SineTab_0_get_mut() -> &'static mut [i32; 256] {
    let cell = _SineTab_0.get_or_init(|| unsafe { __static_init__SineTab_0() });
    &mut (*(cell as *const _SineTab_0_SyncCell<[i32; 256]> as *mut _SineTab_0_SyncCell<[i32; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _CosineTab_1_SyncCell<T>(T);
impl<T> std::ops::Deref for _CosineTab_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _CosineTab_1_SyncCell<T> {}
unsafe impl<T> Send for _CosineTab_1_SyncCell<T> {}

unsafe fn __static_init__CosineTab_1() -> _CosineTab_1_SyncCell<[i32; 256]> {
    _CosineTab_1_SyncCell(unsafe { 
        [
            256, 255, 255, 255, 254, 254, 253, 252, 251, 249, 248, 246, 244, 243, 241, 238, 236,
            234, 231, 228, 225, 222, 219, 216, 212, 209, 205, 201, 197, 193, 189, 185, 181, 176,
            171, 167, 162, 157, 152, 147, 142, 137, 131, 126, 120, 115, 109, 103, 98, 92, 86, 80,
            74, 68, 62, 56, 50, 43, 37, 31, 25, 19, 12, 6, 0, -6_i32, -12_i32, -18_i32, -24_i32,
            -31_i32, -37_i32, -43_i32, -49_i32, -55_i32, -61_i32, -68_i32, -74_i32, -80_i32,
            -86_i32, -91_i32, -97_i32, -103_i32, -109_i32, -114_i32, -120_i32, -125_i32, -131_i32,
            -136_i32, -141_i32, -147_i32, -152_i32, -157_i32, -162_i32, -166_i32, -171_i32,
            -176_i32, -180_i32, -185_i32, -189_i32, -193_i32, -197_i32, -201_i32, -205_i32,
            -209_i32, -212_i32, -216_i32, -219_i32, -222_i32, -225_i32, -228_i32, -231_i32,
            -233_i32, -236_i32, -238_i32, -240_i32, -242_i32, -244_i32, -246_i32, -248_i32,
            -249_i32, -251_i32, -252_i32, -253_i32, -254_i32, -254_i32, -255_i32, -255_i32,
            -255_i32, -255_i32, -255_i32, -255_i32, -255_i32, -254_i32, -254_i32, -253_i32,
            -252_i32, -251_i32, -249_i32, -248_i32, -246_i32, -245_i32, -243_i32, -241_i32,
            -239_i32, -236_i32, -234_i32, -231_i32, -228_i32, -225_i32, -222_i32, -219_i32,
            -216_i32, -213_i32, -209_i32, -205_i32, -202_i32, -198_i32, -194_i32, -190_i32,
            -185_i32, -181_i32, -176_i32, -172_i32, -167_i32, -162_i32, -157_i32, -152_i32,
            -147_i32, -142_i32, -137_i32, -132_i32, -126_i32, -121_i32, -115_i32, -109_i32,
            -104_i32, -98_i32, -92_i32, -86_i32, -80_i32, -74_i32, -68_i32, -62_i32, -56_i32,
            -50_i32, -44_i32, -38_i32, -31_i32, -25_i32, -19_i32, -13_i32, -6_i32, 0, 5, 11, 18,
            24, 30, 36, 43, 49, 55, 61, 67, 73, 79, 85, 91, 97, 103, 108, 114, 120, 125, 131, 136,
            141, 146, 151, 156, 161, 166, 171, 176, 180, 184, 189, 193, 197, 201, 205, 208, 212,
            215, 219, 222, 225, 228, 231, 233, 236, 238, 240, 242, 244, 246, 248, 249, 250, 252,
            253, 253, 254, 255, 255, 255,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _CosineTab_1: std::sync::OnceLock<_CosineTab_1_SyncCell<[i32; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _CosineTab_1_get() -> &'static [i32; 256] {
    &_CosineTab_1.get_or_init(|| unsafe { __static_init__CosineTab_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _CosineTab_1_get_mut() -> &'static mut [i32; 256] {
    let cell = _CosineTab_1.get_or_init(|| unsafe { __static_init__CosineTab_1() });
    &mut (*(cell as *const _CosineTab_1_SyncCell<[i32; 256]> as *mut _CosineTab_1_SyncCell<[i32; 256]>)).0
}
impl GraphicBufferClass {
pub unsafe fn Scale_Rotate(
        this: *mut Self,
        bmp: *mut BitmapClass,
        pt: *const TPoint2D,
        mut scale: i32,
        mut angle: u8,
    ) {
        let mut scrpos: u32 = 0_u32;
        let mut temp: u32 = 0_u32;
        let mut i: i32 = 0_i32;
        let mut j: i32 = 0_i32;
        let mut pxerror: i32 = 0;
        let mut pyerror: i32 = 0;
        let mut pixpos: i32 = 0;
        let mut pixel: u8 = 0_u8;
        let mut p0: TPoint2D = std::mem::zeroed();
        let mut p1: TPoint2D = std::mem::zeroed();
        let mut p2: TPoint2D = std::mem::zeroed();
        {
            angle = ((angle as i32) & 255) as u8;
            let mut c: i32 =
                (*_CosineTab_1_get_mut())[(angle) as usize];
            let mut s: i32 =
                (*_SineTab_0_get_mut())[(angle) as usize];
            let mut W: i32 = (((scale) * ((*bmp).Width)) >> (1));
            let mut L: i32 = (((scale) * ((*bmp).Height)) >> (1));
            p0.x = (((*pt).x) + (((((L) * (c)) >> (8)) - (((W) * (s)) >> (8))) >> (8)));
            p0.y = (((*pt).y) + ((((-((L) * (s))) >> (8)) - (((W) * (c)) >> (8))) >> (8)));
            p1.x = (((*pt).x) + (((((L) * (c)) >> (8)) + (((W) * (s)) >> (8))) >> (8)));
            p1.y = (((*pt).y) + ((((-((L) * (s))) >> (8)) + (((W) * (c)) >> (8))) >> (8)));
            p2.x = (((*pt).x) + ((((-((L) * (c))) >> (8)) - (((W) * (s)) >> (8))) >> (8)));
            p2.y = (((*pt).y) + (((((L) * (s)) >> (8)) - (((W) * (c)) >> (8))) >> (8)));
        }
        let mut f_deltax: i32 = ((p1.x) - (p0.x));
        let mut f_deltay: i32 = ((p1.y) - (p0.y));
        let mut f_error: i32 = 0;
        let mut f_xstep: i32 = 1;
        let mut f_ystep: i32 = (*this).Width;
        let mut s_deltax: i32 = ((p2.x) - (p0.x));
        let mut s_deltay: i32 = ((p2.y) - (p0.y));
        let mut s_error: i32 = 0;
        let mut s_xstep: i32 = 1;
        let mut s_ystep: i32 = (*this).Width;
        if ((f_deltay) < (0)) {
            f_deltay = -f_deltay;
            f_ystep = -(*this).Width;
        };
        if ((f_deltax) < (0)) {
            f_deltax = -f_deltax;
            f_xstep = -1_i32;
        };
        if ((s_deltay) < (0)) {
            s_deltay = -s_deltay;
            s_ystep = -(*this).Width;
        };
        if ((s_deltax) < (0)) {
            s_deltax = -s_deltax;
            s_xstep = -1_i32;
        };
        scrpos = (((p0.x) + (((*this).Width) * (p0.y))) as u32);
        temp = scrpos;
        if ((f_deltax) > (f_deltay)) {
            j = 0;
            'loop_: while ((j) < (s_deltay)) {
                'for_body: {
                    temp = scrpos;
                    i = 0;
                    'loop__2: while ((i) < (f_deltax)) {
                        'for_body_2: {
                            pixel = (*(*bmp).Data.offset((pixpos) as isize));
                            if (pixel != 0) {
                                (*(unsafe { GraphicBufferClass::Get_Buffer(this) })
                                    .offset((scrpos) as isize)) = pixel;
                            }
                            pxerror += (*bmp).Width;
                            'loop__3: while ((pxerror) > (f_deltax)) {
                                pixpos.postfix_inc();
                                pxerror -= f_deltax;
                            }
                            scrpos = (scrpos).wrapping_add((f_xstep as u32));
                            f_error += f_deltay;
                            if ((f_error) > (f_deltax)) {
                                if (pixel != 0) {
                                    (*(unsafe { GraphicBufferClass::Get_Buffer(this) })
                                        .offset((scrpos) as isize)) = pixel;
                                }
                                f_error -= f_deltax;
                                scrpos = (scrpos).wrapping_add((f_ystep as u32));
                            };
                        }
                        i.postfix_inc();
                    }
                    pxerror = 0;
                    pixpos -= (((*bmp).Width) - (1));
                    pyerror += (*bmp).Height;
                    'loop__4: while ((pyerror) > (s_deltay)) {
                        pixpos += (*bmp).Width;
                        pyerror -= s_deltay;
                    }
                    f_error = 0;
                    scrpos = temp;
                    scrpos = (scrpos).wrapping_add((s_ystep as u32));
                    s_error += s_deltax;
                    if ((s_error) > (s_deltay)) {
                        s_error -= s_deltay;
                        scrpos = (scrpos).wrapping_add((s_xstep as u32));
                    };
                }
                j.postfix_inc();
            }
        } else {
            j = 0;
            'loop_: while ((j) < (s_deltax)) {
                'for_body: {
                    temp = scrpos;
                    i = 0;
                    'loop__5: while ((i) < (f_deltay)) {
                        'for_body_3: {
                            pixel = (*(*bmp).Data.offset((pixpos) as isize));
                            if (pixel != 0) {
                                (*(unsafe { GraphicBufferClass::Get_Buffer(this) })
                                    .offset((scrpos) as isize)) = pixel;
                            }
                            pxerror += (*bmp).Width;
                            'loop__6: while ((pxerror) > (f_deltay)) {
                                pixpos.postfix_inc();
                                pxerror -= f_deltay;
                            }
                            scrpos = (scrpos).wrapping_add((f_ystep as u32));
                            f_error += f_deltax;
                            if ((f_error) > (f_deltay)) {
                                if (pixel != 0) {
                                    (*(unsafe { GraphicBufferClass::Get_Buffer(this) })
                                        .offset((scrpos) as isize)) = pixel;
                                }
                                f_error -= f_deltay;
                                scrpos = (scrpos).wrapping_add((f_xstep as u32));
                            };
                        }
                        i.postfix_inc();
                    }
                    pxerror = 0;
                    pixpos -= (((*bmp).Width) - (1));
                    pyerror += (*bmp).Height;
                    'loop__7: while ((pyerror) > (s_deltax)) {
                        pixpos += (*bmp).Width;
                        pyerror -= s_deltax;
                    }
                    scrpos = temp;
                    scrpos = (scrpos).wrapping_add((s_xstep as u32));
                    s_error += s_deltay;
                    f_error = 0;
                    if ((s_error) > (s_deltax)) {
                        s_error -= s_deltax;
                        scrpos = (scrpos).wrapping_add((s_ystep as u32));
                    };
                }
                j.postfix_inc();
            }
        }
    }
pub unsafe fn construct(this: *mut Self, mut w: i32, mut h: i32, mut data: *mut u8) {
        (&raw mut (*this).Width).write(w);
        (&raw mut (*this).Height).write(h);
        (&raw mut (*this).Data).write(data);
    }
pub unsafe fn Get_Buffer(this: *mut Self) -> *mut u8 {
        return (*this).Data;
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *_SineTab_0_get();
    *_CosineTab_1_get();
}
