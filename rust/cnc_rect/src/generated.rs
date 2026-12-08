#[repr(C)]
#[derive(Copy, Clone)]
pub struct Rect {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
}
impl Rect {
pub unsafe fn construct(this: *mut Self, mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Width).write(w);
        (&raw mut (*this).Height).write(h);
    }
pub unsafe fn Size(this: *const Self) -> i32 {
        return (((*this).Width) * ((*this).Height));
    }
pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return ((((*this).Width) > (0)) && (((*this).Height) > (0)));
    }
pub unsafe fn Intersect(
        this: *const Self,
        rectangle: *const Rect,
        mut x: *mut i32,
        mut y: *mut i32,
    ) -> Rect {
        let mut rect: Rect = std::mem::zeroed();
    Rect::construct(&raw mut rect, 0, 0, 0, 0);
        let mut r: Rect = (*rectangle);
        if (!(unsafe { Rect::Is_Valid(this) }))
            || (!(unsafe { Rect::Is_Valid(&raw const (*rectangle)) }))
        {
            return (rect);
        }
        if ((r.X) < ((*this).X)) {
            r.Width -= (((*this).X) - (r.X));
            r.X = (*this).X;
        }
        if ((r.Width) < (1)) {
            return (rect);
        }
        if ((r.Y) < ((*this).Y)) {
            r.Height -= (((*this).Y) - (r.Y));
            r.Y = (*this).Y;
        }
        if ((r.Height) < (1)) {
            return (rect);
        }
        if (((r.X) + (r.Width)) > (((*this).X) + ((*this).Width))) {
            r.Width -= (((r.X) + (r.Width)) - (((*this).X) + ((*this).Width)));
        }
        if ((r.Width) < (1)) {
            return (rect);
        }
        if (((r.Y) + (r.Height)) > (((*this).Y) + ((*this).Height))) {
            r.Height -= (((r.Y) + (r.Height)) - (((*this).Y) + ((*this).Height)));
        }
        if ((r.Height) < (1)) {
            return (rect);
        }
        if !((x).is_null()) {
            (*x) -= ((r.X) - ((*this).X));
        }
        if !((y).is_null()) {
            (*y) -= ((r.Y) - ((*this).Y));
        }
        return (r);
    }
}
impl Default for Rect {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Rect = std::mem::zeroed();
                Rect::construct(&raw mut __v, 0, 0, 0, 0);
                __v
            }
        }
    }
}

pub unsafe fn Union_0(rect1: *const Rect, rect2: *const Rect) -> Rect {
    if (unsafe { Rect::Is_Valid(&raw const (*rect1)) }) {
        if (unsafe { Rect::Is_Valid(&raw const (*rect2)) }) {
            let mut result: Rect = (*rect1);
            if ((result.X) > ((*rect2).X)) {
                result.Width += ((result.X) - ((*rect2).X));
                result.X = (*rect2).X;
            }
            if ((result.Y) > ((*rect2).Y)) {
                result.Height += ((result.Y) - ((*rect2).Y));
                result.Y = (*rect2).Y;
            }
            if (((result.X) + (result.Width)) < (((*rect2).X) + ((*rect2).Width))) {
                result.Width = (((((*rect2).X) + ((*rect2).Width)) - (result.X)) + (1));
            }
            if (((result.Y) + (result.Height)) < (((*rect2).Y) + ((*rect2).Height))) {
                result.Height = (((((*rect2).Y) + ((*rect2).Height)) - (result.Y)) + (1));
            }
            return (result);
        }
        return (*rect1);
    }
    return (*rect2);
}
pub unsafe fn __cpp2rust_init_globals() {}
