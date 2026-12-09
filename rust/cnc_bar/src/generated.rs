/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PRECISION_0_SyncCell<T>(T);
impl<T> std::ops::Deref for PRECISION_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PRECISION_0_SyncCell<T> {}
unsafe impl<T> Send for PRECISION_0_SyncCell<T> {}

unsafe fn __static_init_PRECISION_0() -> PRECISION_0_SyncCell<u32> {
    PRECISION_0_SyncCell(unsafe {  (((1) << (16)) as u32) 
    })
}

/// The static, initialised exactly once.
pub static PRECISION_0: std::sync::OnceLock<PRECISION_0_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_0_get() -> &'static u32 {
    &PRECISION_0.get_or_init(|| unsafe { __static_init_PRECISION_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_0_get_mut() -> &'static mut u32 {
    let cell = PRECISION_0.get_or_init(|| unsafe { __static_init_PRECISION_0() });
    &mut (*(cell as *const PRECISION_0_SyncCell<u32> as *mut PRECISION_0_SyncCell<u32>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_2 {
    pub Fraction: u16,
    pub Whole: u16,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union anon_1 {
    pub Raw: u32,
    pub Composite: anon_2,
}
impl Default for anon_1 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fixed {
    Data: anon_1,
}
impl fixed {
    pub unsafe fn raw_bits(this: *const Self) -> u32 {
        (*this).Data.Raw
    }
    pub unsafe fn from_raw_bits(bits: u32) -> fixed {
        let mut out: fixed = std::mem::zeroed();
        out.Data.Raw = bits;
        out
    }
    pub unsafe fn construct_2(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Data).write(<anon_1>::default());
        if ((denominator) == (0)) {
            (*this).Data.Raw = 0_u32;
        } else {
            (*this).Data.Raw = ((((numerator as u64).wrapping_mul(
                ((*PRECISION_0_get_mut()) as u64),
            ))
            .wrapping_div((denominator as u64))) as u32);
        }
    }
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Data).write(<anon_1>::default());
        (*this).Data.Composite.Fraction = 0_u16;
        (*this).Data.Composite.Whole = (value as u16);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Data.Raw as u64).wrapping_add(
            (((*PRECISION_0_get_mut()) >> (1)) as u64),
        ))
        .wrapping_div(((*PRECISION_0_get_mut()) as u64)))
            as u32);
    }
    pub unsafe fn operator_sub_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_sub((*rvalue).Data.Raw);
        return &mut (*this);
    }
    pub unsafe fn operator_mul_assign(this: *mut Self, mut rvalue: i32) -> *mut fixed {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_mul((rvalue as u32));
        return &mut (*this);
    }
    pub unsafe fn operator_mul(this: *const Self, __return: *mut fixed, mut rvalue: i32) {
        {
            let mut __tmp_0: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_mul_assign(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_0, 1);;
                            &mut __tmp_0
                        }),
                        rvalue,
                    )
                }));
        };
        return;
    }
    pub unsafe fn operator_sub(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_1: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_sub_assign(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_1, 1);;
                            &mut __tmp_1
                        }),
                        rvalue,
                    )
                }));
        };
        return;
    }
    pub unsafe fn operator_ge(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Data.Raw) >= ((*rvalue).Data.Raw));
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(Default)]
pub struct ProgressBarClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub BarColor: i32,
    pub BackColor: i32,
    pub BorderColor: i32,
    pub CurrentValue: fixed,
    pub LastDisplayCurrent: fixed,
    pub IsDrawn: u32,
}
impl ProgressBarClass {
pub unsafe fn construct(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
        mut forecolor: i32,
        mut backcolor: i32,
        mut bordercolor: i32,
    ) {
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Width).write(width);
        (&raw mut (*this).Height).write(height);
        (&raw mut (*this).BarColor).write(forecolor);
        (&raw mut (*this).BackColor).write(backcolor);
        (&raw mut (*this).BorderColor).write(bordercolor);
        fixed::construct_1(&raw mut (*this).CurrentValue, 0);
        fixed::construct_1(&raw mut (*this).LastDisplayCurrent, 0);
        (&raw mut (*this).IsDrawn).write((false as u32));
    }
pub unsafe fn Is_Outlined(this: *const Self) -> bool {
        return (((*this).BorderColor) != (0));
    }
pub unsafe fn Is_Horizontal(this: *const Self) -> bool {
        if (((*this).Width) > ((*this).Height)) {
            return (true);
        }
        return (false);
    }
pub unsafe fn Update(this: *mut Self, value: *mut fixed) -> bool {
        (*this).CurrentValue = (*value);
        if (!((*this).IsDrawn != 0))
            || ({
                let mut __tmp_2: fixed = std::mem::zeroed();
                (unsafe {
                    let mut _rvalue: fixed = std::mem::zeroed();
                    fixed::construct_2(&raw mut _rvalue, 1, 10);
                    fixed::operator_ge(
                        &(*{
                            (unsafe {
                                fixed::operator_sub(
                                    &raw const (*value),
                                    &raw mut __tmp_2,
                                    &(*this).LastDisplayCurrent,
                                )
                            });
                            &mut __tmp_2
                        }),
                        &mut _rvalue,
                    )
                })
            })
        {
            (unsafe { ProgressBarClass::Redraw((this).cast_const()) });
            return (true);
        }
        return (false);
    }
pub unsafe fn Outline(this: *const Self) {
        if (unsafe { ProgressBarClass::Is_Outlined(this) }) {
            (unsafe {
                let _sx: i32 = (*this).X;
                let _sy: i32 = (*this).Y;
                let _dx: i32 = (((*this).X) + ((*this).Width));
                let _dy: i32 = (*this).Y;
                let _color: u8 = ((*this).BorderColor as u8);
                GraphicViewPortClass::Draw_Line(
                    bar_logic_page(),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    _color,
                )
            });
            (unsafe {
                let _sx: i32 = (*this).X;
                let _sy: i32 = (*this).Y;
                let _dx: i32 = (*this).X;
                let _dy: i32 = (((*this).Y) + ((*this).Height));
                let _color: u8 = ((*this).BorderColor as u8);
                GraphicViewPortClass::Draw_Line(
                    bar_logic_page(),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    _color,
                )
            });
            (unsafe {
                let _sx: i32 = (*this).X;
                let _sy: i32 = (((*this).Y) + ((*this).Height));
                let _dx: i32 = (*this).X;
                let _dy: i32 = (((*this).Y) + ((*this).Height));
                let _color: u8 = ((*this).BorderColor as u8);
                GraphicViewPortClass::Draw_Line(
                    bar_logic_page(),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    _color,
                )
            });
            (unsafe {
                let _sx: i32 = (((*this).X) + ((*this).Width));
                let _sy: i32 = (*this).Y;
                let _dx: i32 = (((*this).X) + ((*this).Width));
                let _dy: i32 = (((*this).Y) + ((*this).Height));
                let _color: u8 = ((*this).BorderColor as u8);
                GraphicViewPortClass::Draw_Line(
                    bar_logic_page(),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    _color,
                )
            });
        }
    }
pub unsafe fn Redraw(this: *const Self) {
        (unsafe { Hide_Mouse_4() });
        (unsafe { ProgressBarClass::Outline(this) });
        let mut x: i32 = (*this).X;
        let mut y: i32 = (*this).Y;
        let mut w: i32 = (*this).Width;
        let mut h: i32 = (*this).Height;
        if (unsafe { ProgressBarClass::Is_Outlined(this) }) {
            x += 1;
            y += 1;
            w -= 2;
            h -= 2;
        }
        let mut size: i32 = if (unsafe { ProgressBarClass::Is_Horizontal(this) }) {
            w
        } else {
            h
        };
        let mut fill: i32 = {
            let mut __tmp_3: fixed = std::mem::zeroed();
            ((unsafe {
                fixed::to_u32(
                    &(*{
                        (unsafe {
                            fixed::operator_mul(
                                &raw const (*this).CurrentValue,
                                &raw mut __tmp_3,
                                size,
                            )
                        });
                        &mut __tmp_3
                    }),
                )
            }) as i32)
        };
        if ((fill) > (0)) {
            if (unsafe { ProgressBarClass::Is_Horizontal(this) }) {
                (unsafe {
                    let _sx: i32 = x;
                    let _sy: i32 = y;
                    let _dx: i32 = ((x) + (fill));
                    let _dy: i32 = ((y) + (h));
                    GraphicViewPortClass::Fill_Rect(
                        bar_logic_page(),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        ((*this).BarColor as u8),
                    )
                });
            } else {
                (unsafe {
                    let _sx: i32 = x;
                    let _sy: i32 = ((y) + (fill));
                    let _dx: i32 = ((x) + (w));
                    let _dy: i32 = ((y) + (h));
                    GraphicViewPortClass::Fill_Rect(
                        bar_logic_page(),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        ((*this).BarColor as u8),
                    )
                });
            }
        }
        if (((w) - (fill)) > (0)) {
            if (unsafe { ProgressBarClass::Is_Horizontal(this) }) {
                (unsafe {
                    let _sx: i32 = ((x) + (fill));
                    let _sy: i32 = y;
                    let _dx: i32 = ((x) + (w));
                    let _dy: i32 = ((y) + (h));
                    GraphicViewPortClass::Fill_Rect(
                        bar_logic_page(),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        ((*this).BackColor as u8),
                    )
                });
            } else {
                (unsafe {
                    let _sx: i32 = x;
                    let _sy: i32 = y;
                    let _dx: i32 = ((x) + (w));
                    let _dy: i32 = (((y) + (fill)) - (1));
                    GraphicViewPortClass::Fill_Rect(
                        bar_logic_page(),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        ((*this).BackColor as u8),
                    )
                });
            }
        }
        (unsafe { Show_Mouse_5() });
        let mut me: *mut ProgressBarClass = (this as *mut ProgressBarClass);
        (*me).LastDisplayCurrent = (*this).CurrentValue;
        (*me).IsDrawn = (true as u32);
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_0_get();
}

// ---------------------------------------------------------------------------
// The display layer the bargraph paints through. The addresses and arguments
// are the shipped ones; the calls are routed onto the crate's recorders, the
// way `checkboxstub.h` routes the checkbox's paints.
// ---------------------------------------------------------------------------

unsafe fn bar_logic_page() -> *mut GraphicViewPortClass {
    // The shipped `LogicPage` global is a `GraphicViewPortClass *`; the member
    // calls need a valid address, and nothing reads the object itself.
    static mut PAGE: GraphicViewPortClass = GraphicViewPortClass {};
    &raw mut PAGE
}

impl GraphicViewPortClass {
    pub unsafe fn Fill_Rect(_this: *mut Self, sx: i32, sy: i32, dx: i32,
                            dy: i32, color: u8) {
        crate::rec_fill_rect(sx, sy, dx, dy, color);
    }

    pub unsafe fn Draw_Line(_this: *mut Self, sx: i32, sy: i32, dx: i32,
                            dy: i32, color: u8) {
        crate::rec_draw_line(sx, sy, dx, dy, color);
    }
}

unsafe fn Hide_Mouse_4() {
    crate::rec_hide_mouse();
}

unsafe fn Show_Mouse_5() {
    crate::rec_show_mouse();
}
