use std::ffi::{c_char, c_void};
pub type anon_1 = i32;
pub const anon_1_THEME_PICK_ANOTHER: anon_1 = -2;
pub const anon_1_THEME_NONE: anon_1 = -1;
pub const anon_1_THEME_FIRST: anon_1 = 0;
pub const anon_1_THEME_COUNT: anon_1 = 37;
pub unsafe fn MIN_2(mut a: i32, mut b: i32) -> i32 {
    return if ((b) < (a)) { b } else { a };
}
pub unsafe fn MAX_3(mut a: i32, mut b: i32) -> i32 {
    return if ((a) < (b)) { b } else { a };
}
pub unsafe fn Bound_4(mut original: i32, mut minval: i32, mut maxval: i32) -> i32 {
    if ((minval) >= (maxval)) {
        let mut temp: i32 = minval;
        minval = maxval;
        maxval = temp;
    }
    if ((original) < (minval)) {
        return (minval);
    }
    if ((original) > (maxval)) {
        return (maxval);
    }
    return (original);
}
pub unsafe fn Cardinal_To_Fixed_5(mut base: u32, mut cardinal: u32) -> u32 {
    if ((base) == (0_u32)) {
        return (65535_u32);
    }
    return (((cardinal) << (8)).wrapping_div(base));
}
pub unsafe fn Fixed_To_Cardinal_6(mut base: u32, mut fixed: u32) -> u32 {
    let mut product: u32 = (base as u32).wrapping_mul((fixed as u32));
    product = (product).wrapping_add((128_u32 as u32));
    if (((product) & (4278190080_u32)) != 0) {
        return (65535_u32);
    }
    return (((product) >> (8)) as u32);
}
pub unsafe fn Add_Long_To_Pointer_7(
    mut ptr: *const c_void,
    mut size: i32,
) -> *mut c_void {
    return (((ptr as *const c_char).offset((size) as isize)) as *mut c_void);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (*this).Width;
    }
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return (*this).Height;
    }
    pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (unsafe { crate::rec_fill_rect(x1, y1, x2, y2, color) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SurfaceMonitorClass {
    pub SurfacesRestored: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MixFileClass {}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTHELD: GadgetClass_FlagEnum = 2;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
pub const GadgetClass_FlagEnum_LEFTRIGHT: GadgetClass_FlagEnum = 8;
pub const GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;
pub const GadgetClass_FlagEnum_RIGHTHELD: GadgetClass_FlagEnum = 32;
pub const GadgetClass_FlagEnum_RIGHTRELEASE: GadgetClass_FlagEnum = 64;
pub const GadgetClass_FlagEnum_RIGHTUP: GadgetClass_FlagEnum = 128;
pub const GadgetClass_FlagEnum_KEYBOARD: GadgetClass_FlagEnum = 256;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
    pub CNC_ID: u32,
}
impl GadgetClass {
pub unsafe fn construct(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (&raw mut (*this).CNC_Kind).write(0_u32);
        (&raw mut (*this).CNC_ID).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((GadgetClass_FlagEnum_LEFTPRESS as i32)
                | (GadgetClass_FlagEnum_LEFTRELEASE as i32)) as u32);
        }
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
        (*this).CNC_Kind = 0_u32;
        (*this).CNC_ID = 0_u32;
    }
pub unsafe fn Get_Next(this: *const Self) -> *mut GadgetClass {
        return (*this).Next;
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = (true as u32);
    }
pub unsafe fn Add_Tail(this: *mut Self, object: *mut GadgetClass) -> *mut GadgetClass {
        (unsafe {
            let _this_kind: i32 = ((*this).CNC_Kind as i32);
            let _this_id: i32 = ((*this).CNC_ID as i32);
            let _this_x: i32 = (*this).X;
            let _this_y: i32 = (*this).Y;
            let _this_w: i32 = (*this).Width;
            let _this_h: i32 = (*this).Height;
            let _list_kind: i32 = ((*object).CNC_Kind as i32);
            let _list_id: i32 = ((*object).CNC_ID as i32);
            let _list_x: i32 = (*object).X;
            let _list_y: i32 = (*object).Y;
            let _list_w: i32 = (*object).Width;
            let _list_h: i32 = (*object).Height;
            crate::rec_add_tail(
                _this_kind, _this_id, _this_x, _this_y, _this_w, _this_h, _list_kind, _list_id,
                _list_x, _list_y, _list_w, _list_h,
            )
        });
        let mut ptr: *mut GadgetClass = (object);
        'loop_: while !((*ptr).Next).is_null() {
            ptr = (*ptr).Next;
        }
        (*ptr).Next = this;
        (*this).Prev = ptr;
        (*this).Next = std::ptr::null_mut();
        let mut link: *mut GadgetClass = this;
        'loop_: while !((*link).Prev).is_null() {
            link = (*link).Prev;
        }
        return &mut (*link);
    }
pub unsafe fn Draw_All(this: *mut Self, mut forced: bool) {
        (unsafe { crate::rec_draw_all((forced as i32)) });
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            let mut redrew: i32 =
                (unsafe { GadgetClass::Draw_Me(&raw mut (*gadget), (forced as i32)) });
            (unsafe {
                let _kind: i32 = ((*gadget).CNC_Kind as i32);
                let _id: i32 = ((*gadget).CNC_ID as i32);
                let _x: i32 = (*gadget).X;
                let _y: i32 = (*gadget).Y;
                let _w: i32 = (*gadget).Width;
                let _h: i32 = (*gadget).Height;
                let _repaint: i32 = ((*gadget).IsToRepaint as i32);
                crate::rec_draw_visit(_kind, _id, _x, _y, _w, _h, redrew, _repaint)
            });
            gadget = (unsafe { GadgetClass::Get_Next(&raw const (*(gadget).cast_const())) });
        }
    }
pub unsafe fn Draw_Me(this: *mut Self, mut forced: i32) -> i32 {
        if (forced != 0) || ((*this).IsToRepaint != 0) {
            (*this).IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Input(this: *mut Self) -> i32 {
        let mut key: i32 = (unsafe { crate::next_input() });
        (unsafe { crate::rec_input((key as i32)) });
        return (key);
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ControlClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
    pub CNC_ID: u32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
}
impl ControlClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        GadgetClass::construct(this as *mut ControlClass as *mut GadgetClass,
            x, y, w, h, flags, sticky);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
        (*this).CNC_Kind = 1_u32;
        (*this).CNC_ID = id;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ToggleClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
    pub CNC_ID: u32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
}
impl ToggleClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        ControlClass::construct(this as *mut ToggleClass as *mut ControlClass,
            id, x, y, w, h, 5_u32, 1_i32);
        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));
        (*this).CNC_Kind = 2_u32;
    }
pub unsafe fn Turn_On(this: *mut Self) {
        (*this).IsOn = (true as u32);
        (*this).IsToRepaint = (true as u32);
    }
pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = (false as u32);
        (*this).IsToRepaint = (true as u32);
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TextButtonClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
    pub CNC_ID: u32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
    pub IsBlackBorder: u32,
    pub String: *const c_char,
    pub PrintFlags: u16,
}
impl TextButtonClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut text: i32,
        mut style: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut blackborder: i32,
    ) {
        ToggleClass::construct(this as *mut TextButtonClass as *mut ToggleClass,
            id, x, y, w, h);
        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));
        (&raw mut (*this).String).write(std::ptr::null());
        (&raw mut (*this).PrintFlags).write(0_u16);
        (*this).PrintFlags = style;
        (unsafe { TextButtonClass::Set_Text_2(this, text, false) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((w) == (-1_i32)) {
                (*this).Width = ((unsafe { crate::string_pixel_width((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height =
                    (((crate::FONT_HEIGHT)
                        + (crate::FONT_Y_SPACING))
                        + (2));
            }
        }
        (*this).CNC_Kind = 3_u32;
    }
pub unsafe fn Set_Text_3(this: *mut Self, mut text: *const c_char, mut resize: bool) {
        (*this).String = text;
        (*this).IsToRepaint = (true as u32);
        if (resize) && (!((*this).String).is_null()) {
            (*this).Width = ((unsafe { crate::string_pixel_width((*this).String) }) + (8));
            (*this).Height = (((crate::FONT_HEIGHT)
                + (crate::FONT_Y_SPACING))
                + (2));
        }
    }
pub unsafe fn Set_Text_2(this: *mut Self, mut text: i32, mut resize: bool) {
        if ((text) != (-1_i32)) {
            (unsafe {
                TextButtonClass::Set_Text_3(this, (unsafe { crate::text_string(text) }), resize)
            });
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ShapeButtonClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
    pub CNC_ID: u32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
    pub ReflectButtonState: u32,
    pub ShapeData: *const c_void,
}
impl ShapeButtonClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut shapes: *const c_void,
        mut x: i32,
        mut y: i32,
    ) {
        ToggleClass::construct(this as *mut ShapeButtonClass as *mut ToggleClass,
            id, x, y, 0, 0);
        (&raw mut (*this).ReflectButtonState).write((false as u32));
        (&raw mut (*this).ShapeData).write(std::ptr::null());
        (*this).Width = 0;
        (*this).Height = 0;
        (unsafe { ShapeButtonClass::Set_Shape(this, shapes) });
        (*this).CNC_Kind = 4_u32;
    }
pub unsafe fn Set_Shape(this: *mut Self, mut data: *const c_void) {
        (*this).ShapeData = data;
        if !((*this).ShapeData).is_null() {
            (*this).Width = (unsafe { crate::build_frame_width((*this).ShapeData) });
            (*this).Height = (unsafe { crate::build_frame_height((*this).ShapeData) });
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GaugeClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
    pub CNC_ID: u32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
    pub IsColorized: u32,
    pub HasThumb: u32,
    pub IsHorizontal: u32,
    pub MaxValue: i32,
    pub CurValue: i32,
    pub ClickDiff: i32,
}
impl GaugeClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        ControlClass::construct(this as *mut GaugeClass as *mut ControlClass,
            id, x, y, w, h, 7_u32, 1_i32);
        (&raw mut (*this).IsColorized).write(0_u32);
        (&raw mut (*this).HasThumb).write(0_u32);
        (&raw mut (*this).IsHorizontal).write(0_u32);
        (&raw mut (*this).MaxValue).write(0_i32);
        (&raw mut (*this).CurValue).write(0_i32);
        (&raw mut (*this).ClickDiff).write(0_i32);
        (unsafe { GaugeClass::Set_Maximum(this, 255) });
        (unsafe { GaugeClass::Set_Value(this, 0) });
        (*this).HasThumb = (true as u32);
        (*this).IsHorizontal = (((w) > (h)) as u32);
        (*this).IsColorized = (true as u32);
        (*this).ClickDiff = 0;
    }
pub unsafe fn Get_Value(this: *const Self) -> i32 {
        return ((*this).CurValue);
    }
pub unsafe fn Set_Maximum(this: *mut Self, mut value: i32) -> i32 {
        if ((value) != ((*this).MaxValue)) {
            (*this).MaxValue = value;
            (*this).IsToRepaint = (true as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Set_Value(this: *mut Self, mut value: i32) -> i32 {
        value = (unsafe { Bound_4(value, 0, (*this).MaxValue) });
        if ((value) != ((*this).CurValue)) {
            (*this).CurValue = value;
            (*this).IsToRepaint = (true as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SliderClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
    pub CNC_ID: u32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
    pub IsColorized: u32,
    pub HasThumb: u32,
    pub IsHorizontal: u32,
    pub MaxValue: i32,
    pub CurValue: i32,
    pub ClickDiff: i32,
    pub Thumb: i32,
    pub ThumbSize: i32,
    pub ThumbStart: i32,
    pub BelongToList: u32,
}
impl SliderClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut belong_to_list: i32,
    ) {
        GaugeClass::construct(this as *mut SliderClass as *mut GaugeClass,
            id, x, y, w, h);
        (&raw mut (*this).Thumb).write(0_i32);
        (&raw mut (*this).ThumbSize).write(0_i32);
        (&raw mut (*this).ThumbStart).write(0_i32);
        (&raw mut (*this).BelongToList).write(0_u32);
        (*this).BelongToList = (if (belong_to_list != 0) { true } else { false } as u32);
        (*this).Thumb = 0;
        (*this).ThumbSize = 0;
        (*this).ThumbStart = 0;
        (unsafe { SliderClass::Set_Thumb_Size(this, 1) });
        (unsafe { SliderClass::Recalc_Thumb(this) });
        (*this).IsColorized = 0_u32;
        (*this).CNC_Kind = 5_u32;
    }
pub unsafe fn Set_Maximum(this: *mut Self, mut value: i32) -> i32 {
        if ((unsafe { GaugeClass::Set_Maximum(this.cast::<GaugeClass>(), value) }) != 0) {
            (unsafe { SliderClass::Recalc_Thumb(this) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Set_Thumb_Size(this: *mut Self, mut value: i32) {
        (*this).Thumb = (unsafe { MIN_2(value, (*this).MaxValue) });
        (*this).Thumb = (unsafe { MAX_3((*this).Thumb, 1) });
        (*this).IsToRepaint = (true as u32);
        (unsafe { SliderClass::Recalc_Thumb(this) });
    }
pub unsafe fn Set_Value(this: *mut Self, mut value: i32) -> i32 {
        value = (unsafe { MIN_2(value, (((*this).MaxValue) - ((*this).Thumb))) });
        if ((unsafe { GaugeClass::Set_Value(this.cast::<GaugeClass>(), value) }) != 0) {
            (unsafe { SliderClass::Recalc_Thumb(this) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Recalc_Thumb(this: *mut Self) {
        let mut length: i32 = if ((*this).IsHorizontal != 0) {
            (*this).Width
        } else {
            (*this).Height
        };
        let mut size: i32 = ((unsafe {
            Fixed_To_Cardinal_6(
                (length as u32),
                (unsafe {
                    let _base: u32 = ((*this).MaxValue as u32);
                    let _cardinal: u32 = ((*this).Thumb as u32);
                    Cardinal_To_Fixed_5(_base, _cardinal)
                }),
            )
        }) as i32);
        (*this).ThumbSize = (unsafe { MAX_3(size, 4) });
        let mut start: i32 = ((unsafe {
            Fixed_To_Cardinal_6(
                (length as u32),
                (unsafe {
                    let _base: u32 = ((*this).MaxValue as u32);
                    let _cardinal: u32 = ((*this).CurValue as u32);
                    Cardinal_To_Fixed_5(_base, _cardinal)
                }),
            )
        }) as i32);
        (*this).ThumbStart = (unsafe { MIN_2(start, ((length) - ((*this).ThumbSize))) });
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass {
    pub Items: [*const c_char; 64],
    pub ActiveCount: i32,
}
impl DynamicVectorClass {
    pub unsafe fn Add(this: *mut Self, mut ptr: *const c_char) -> i32 {
        if (((*this).ActiveCount) < (64)) {
            (*this).Items[((*this).ActiveCount) as usize] = ptr;
        }
        return ((*this).ActiveCount.postfix_inc());
    }
    pub unsafe fn Delete(this: *mut Self, mut ptr: *const c_char) -> i32 {
        let mut index: i32 = 0;
        'loop_: while ((index) < ((*this).ActiveCount))
            && (((*this).Items[(index) as usize]) != (ptr))
        {
            index.postfix_inc();
        }
        if ((index) < ((*this).ActiveCount)) {
            'loop_: while (((index) + (1)) < ((*this).ActiveCount)) {
                (*this).Items[(index) as usize] = (*this).Items[((index) + (1)) as usize];
                index.postfix_inc();
            }
            (*this).ActiveCount.postfix_dec();
        }
        return ((*this).ActiveCount);
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn operator_index_5(this: *const Self, mut index: i32) -> *const c_char {
        return ((*this).Items[(index) as usize]);
    }
    pub unsafe fn operator_index_6(this: *mut Self, mut index: i32) -> *mut *const c_char {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl Default for DynamicVectorClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ListClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
    pub CNC_ID: u32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
    pub TextFlags: u16,
    pub Tabs: *const i32,
    pub List: DynamicVectorClass,
    pub LineHeight: i32,
    pub LineCount: i32,
    pub IsScrollActive: u32,
    pub SelectedIndex: i32,
    pub CurrentTopIndex: i32,
}
impl ListClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u16,
        mut up: *const c_void,
        mut down: *const c_void,
    ) {
        ControlClass::construct(this as *mut ListClass as *mut ControlClass,
            id as u32, x, y, w, h, 261_u32, 0_i32);
        (*this).List.ActiveCount = 0;
        (&raw mut (*this).TextFlags).write(0_u16);
        (&raw mut (*this).Tabs).write(std::ptr::null());
        
        (&raw mut (*this).LineHeight).write(0_i32);
        (&raw mut (*this).LineCount).write(0_i32);
        (&raw mut (*this).IsScrollActive).write(0_u32);
        (&raw mut (*this).SelectedIndex).write(0_i32);
        (&raw mut (*this).CurrentTopIndex).write(0_i32);
        (*this).TextFlags = flags;
        (*this).IsScrollActive = (false as u32);
        (*this).Tabs = std::ptr::null();
        (*this).SelectedIndex = 0;
        (*this).CurrentTopIndex = 0;
        (*this).LineHeight = (((crate::FONT_HEIGHT)
            + (crate::FONT_Y_SPACING))
            - (1));
        (*this).LineCount = (((h) - (1)) / ((*this).LineHeight));
    }
pub unsafe fn Count(this: *mut Self) -> i32 {
        return (unsafe { DynamicVectorClass::Count(&raw const (*this).List) });
    }
pub unsafe fn Add_Item(this: *mut Self, mut text: *const c_char) -> i32 {
        if !(text).is_null() {
            (unsafe { DynamicVectorClass::Add(&raw mut (*this).List, text) });
            (*this).IsToRepaint = (true as u32);
            (unsafe {
                crate::rec_item(
                    ((unsafe { DynamicVectorClass::Count(&raw const (*this).List) }) - (1)),
                    text,
                )
            });
        }
        return ((unsafe { DynamicVectorClass::Count(&raw const (*this).List) }) - (1));
    }
pub unsafe fn Current_Item(this: *mut Self) -> *const c_char {
        return (*(unsafe {
            let _index: i32 = (*this).SelectedIndex;
            DynamicVectorClass::operator_index_6(&raw mut (*this).List, _index)
        }));
    }
pub unsafe fn Get_Item(this: *const Self, mut index: i32) -> *const c_char {
        if ((unsafe { DynamicVectorClass::Count(&raw const (*this).List) }) == (0)) {
            return std::ptr::null();
        }
        index = (unsafe {
            MIN_2(
                index,
                ((unsafe { DynamicVectorClass::Count(&raw const (*this).List) }) - (1)),
            )
        });
        return (unsafe { DynamicVectorClass::operator_index_5(&raw const (*this).List, index) });
    }
pub unsafe fn Remove_Item(this: *mut Self, mut text: *const c_char) {
        if !(text).is_null() {
            (unsafe { DynamicVectorClass::Delete(&raw mut (*this).List, text) });
            (unsafe {
                crate::rec_freed((unsafe { DynamicVectorClass::Count(&raw const (*this).List) }))
            });
        }
    }
pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        if ((index) < (unsafe { DynamicVectorClass::Count(&raw const (*this).List) })) {
            (*this).SelectedIndex = index;
            (*this).IsToRepaint = (true as u32);
            (unsafe { crate::rec_set_selected(index) });
        }
    }
pub unsafe fn Set_Tabs(this: *mut Self, mut tabs: *const i32) {
        (*this).Tabs = tabs;
        (unsafe { crate::rec_set_tabs(3, tabs) });
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OptionsClass {
    pub GameSpeed: u32,
    pub ScrollRate: i32,
    pub Brightness: u8,
    pub Volume: u8,
    pub ScoreVolume: u8,
    pub Contrast: u8,
    pub Color: u8,
    pub Tint: u8,
    pub AutoScroll: u32,
    pub IsScoreRepeat: u32,
    pub IsScoreShuffle: u32,
    pub IsDeathAnnounce: u32,
    pub IsFreeScroll: u32,
}
impl OptionsClass {
pub unsafe fn Set_Shuffle(this: *mut Self, mut on: i32) {
        (*this).IsScoreShuffle = (on as u32);
        (unsafe { crate::rec_options(1, on) });
    }
pub unsafe fn Set_Repeat(this: *mut Self, mut on: i32) {
        (*this).IsScoreRepeat = (on as u32);
        (unsafe { crate::rec_options(2, on) });
    }
pub unsafe fn Set_Score_Volume(this: *mut Self, mut volume: i32) {
        volume = (unsafe { Bound_4(volume, 0, 255) });
        (*this).ScoreVolume = (volume as u8);
        (unsafe { crate::rec_options(3, volume) });
    }
pub unsafe fn Set_Sound_Volume(this: *mut Self, mut volume: i32, mut feedback: i32) {
        volume = (unsafe { Bound_4(volume, 0, 255) });
        (*this).Volume = (volume as u8);
        if (feedback != 0) {
            (unsafe { crate::rec_options(4, 1) });
        }
    }
pub unsafe fn Save_Settings(this: *mut Self) {
        (unsafe { crate::rec_options(5, 0) });
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ThemeClass {
    pub Score: i8,
    pub Pending: i8,
}
impl ThemeClass {
    pub unsafe fn Max_Themes(this: *mut Self) -> i32 {
        return ((anon_1_THEME_COUNT) as i32);
    }
    pub unsafe fn Is_Allowed(this: *const Self, mut index: i8) -> bool {
        return ((((index as u8) as i32) % (5)) != (2));
    }
    pub unsafe fn Track_Length(this: *mut Self, mut index: i8) -> i32 {
        return ((45) + (((index as u8) as i32) * (7)));
    }
    pub unsafe fn Full_Name(this: *const Self, mut index: i8) -> *const c_char {
        return (c"Theme").as_ptr();
    }
    pub unsafe fn What_Is_Playing(this: *mut Self) -> i8 {
        return ((*this).Score);
    }
    pub unsafe fn Queue_Song(this: *mut Self, mut index: i8) {
        (*this).Pending = index;
        (unsafe { crate::rec_theme(1, (index as i32)) });
    }
    pub unsafe fn Stop(this: *mut Self) {
        (*this).Score = (anon_1_THEME_NONE as i8);
        (*this).Pending = (anon_1_THEME_NONE as i8);
        (unsafe { crate::rec_theme(2, 0) });
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct MusicListClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
    pub CNC_ID: u32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
    pub TextFlags: u16,
    pub Tabs: *const i32,
    pub List: DynamicVectorClass,
    pub LineHeight: i32,
    pub LineCount: i32,
    pub IsScrollActive: u32,
    pub SelectedIndex: i32,
    pub CurrentTopIndex: i32,
}
impl MusicListClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        ListClass::construct(this as *mut MusicListClass as *mut ListClass,
            id, x, y, w, h, 22_u16, std::ptr::null(), std::ptr::null());
    }
pub unsafe fn Draw_Entry(&mut self, mut index: i32, x: i32, y: i32, width: i32, selected: i32) {
        if (((self.TextFlags as i32) & (6)) != 0) {
            let mut flags: u16 = self.TextFlags;
            if (selected != 0) {
                flags = (((flags as i32) | (8192)) as u16);
                (unsafe {
                    let _x1: i32 = x;
                    let _y1: i32 = y;
                    let _x2: i32 = (((x) + (width)) - (1));
                    let _y2: i32 = (((y) + (self.LineHeight)) - (1));
                    GraphicViewPortClass::Fill_Rect(
                        crate::logic_page(),
                        _x1,
                        _y1,
                        _x2,
                        _y2,
                        140,
                    )
                });
            } else {
                if !(((flags as i32) & (16384)) != 0) {
                    flags = (((flags as i32) | (4096)) as u16);
                }
            }
            (unsafe {
                let _text: *const c_char = ((unsafe {
                    Add_Long_To_Pointer_7(
                        ((*(unsafe {
                            DynamicVectorClass::operator_index_6(&raw mut self.List, index)
                        })) as *const c_void),
                        1,
                    )
                }) as *mut c_char)
                    .cast_const();
                let _tabs: *const i32 = self.Tabs;
                crate::rec_clip(
                    _text,
                    (x as u32),
                    (y as u32),
                    3_u32,
                    0_u32,
                    flags,
                    (width as u32),
                    _tabs,
                )
            });
        } else {
            (unsafe {
                let _text: *const c_char = ((unsafe {
                    Add_Long_To_Pointer_7(
                        ((*(unsafe {
                            DynamicVectorClass::operator_index_6(&raw mut self.List, index)
                        })) as *const c_void),
                        1,
                    )
                }) as *mut c_char)
                    .cast_const();
                let _flag: u16 = self.TextFlags;
                let _tabs: *const i32 = self.Tabs;
                crate::rec_clip(
                    _text,
                    (x as u32),
                    (y as u32),
                    ((if (selected != 0) { 11 } else { 15 }) as u32),
                    0_u32,
                    _flag,
                    (width as u32),
                    _tabs,
                )
            });
        }
    }
}
pub type SoundControlsClass_SoundControlsClassEnums = u32;
pub const SoundControlsClass_SoundControlsClassEnums_OPTION_WIDTH:
    SoundControlsClass_SoundControlsClassEnums = 292;
pub const SoundControlsClass_SoundControlsClassEnums_OPTION_HEIGHT:
    SoundControlsClass_SoundControlsClassEnums = 146;
pub const SoundControlsClass_SoundControlsClassEnums_OPTION_X:
    SoundControlsClass_SoundControlsClassEnums = 14;
pub const SoundControlsClass_SoundControlsClassEnums_OPTION_Y:
    SoundControlsClass_SoundControlsClassEnums = 27;
pub const SoundControlsClass_SoundControlsClassEnums_LISTBOX_X:
    SoundControlsClass_SoundControlsClassEnums = 1;
pub const SoundControlsClass_SoundControlsClassEnums_LISTBOX_Y:
    SoundControlsClass_SoundControlsClassEnums = 54;
pub const SoundControlsClass_SoundControlsClassEnums_LISTBOX_W:
    SoundControlsClass_SoundControlsClassEnums = 290;
pub const SoundControlsClass_SoundControlsClassEnums_LISTBOX_H:
    SoundControlsClass_SoundControlsClassEnums = 72;
pub const SoundControlsClass_SoundControlsClassEnums_BUTTON_WIDTH:
    SoundControlsClass_SoundControlsClassEnums = 85;
pub const SoundControlsClass_SoundControlsClassEnums_BUTTON_X:
    SoundControlsClass_SoundControlsClassEnums = 200;
pub const SoundControlsClass_SoundControlsClassEnums_BUTTON_Y:
    SoundControlsClass_SoundControlsClassEnums = 130;
pub const SoundControlsClass_SoundControlsClassEnums_STOP_X:
    SoundControlsClass_SoundControlsClassEnums = 5;
pub const SoundControlsClass_SoundControlsClassEnums_STOP_Y:
    SoundControlsClass_SoundControlsClassEnums = 129;
pub const SoundControlsClass_SoundControlsClassEnums_PLAY_X:
    SoundControlsClass_SoundControlsClassEnums = 23;
pub const SoundControlsClass_SoundControlsClassEnums_PLAY_Y:
    SoundControlsClass_SoundControlsClassEnums = 129;
pub const SoundControlsClass_SoundControlsClassEnums_ONOFF_WIDTH:
    SoundControlsClass_SoundControlsClassEnums = 25;
pub const SoundControlsClass_SoundControlsClassEnums_SHUFFLE_X:
    SoundControlsClass_SoundControlsClassEnums = 91;
pub const SoundControlsClass_SoundControlsClassEnums_SHUFFLE_Y:
    SoundControlsClass_SoundControlsClassEnums = 130;
pub const SoundControlsClass_SoundControlsClassEnums_REPEAT_X:
    SoundControlsClass_SoundControlsClassEnums = 166;
pub const SoundControlsClass_SoundControlsClassEnums_REPEAT_Y:
    SoundControlsClass_SoundControlsClassEnums = 130;
pub const SoundControlsClass_SoundControlsClassEnums_MSLIDER_X:
    SoundControlsClass_SoundControlsClassEnums = 147;
pub const SoundControlsClass_SoundControlsClassEnums_MSLIDER_Y:
    SoundControlsClass_SoundControlsClassEnums = 28;
pub const SoundControlsClass_SoundControlsClassEnums_MSLIDER_W:
    SoundControlsClass_SoundControlsClassEnums = 108;
pub const SoundControlsClass_SoundControlsClassEnums_MSLIDER_HEIGHT:
    SoundControlsClass_SoundControlsClassEnums = 5;
pub const SoundControlsClass_SoundControlsClassEnums_FXSLIDER_X:
    SoundControlsClass_SoundControlsClassEnums = 147;
pub const SoundControlsClass_SoundControlsClassEnums_FXSLIDER_Y:
    SoundControlsClass_SoundControlsClassEnums = 40;
pub const SoundControlsClass_SoundControlsClassEnums_FXSLIDER_W:
    SoundControlsClass_SoundControlsClassEnums = 108;
pub const SoundControlsClass_SoundControlsClassEnums_FXSLIDER_HEIGHT:
    SoundControlsClass_SoundControlsClassEnums = 5;
pub const SoundControlsClass_SoundControlsClassEnums_BUTTON_STOP:
    SoundControlsClass_SoundControlsClassEnums = 605;
pub const SoundControlsClass_SoundControlsClassEnums_BUTTON_PLAY:
    SoundControlsClass_SoundControlsClassEnums = 606;
pub const SoundControlsClass_SoundControlsClassEnums_BUTTON_SHUFFLE:
    SoundControlsClass_SoundControlsClassEnums = 607;
pub const SoundControlsClass_SoundControlsClassEnums_BUTTON_REPEAT:
    SoundControlsClass_SoundControlsClassEnums = 608;
pub const SoundControlsClass_SoundControlsClassEnums_BUTTON_OPTIONS:
    SoundControlsClass_SoundControlsClassEnums = 609;
pub const SoundControlsClass_SoundControlsClassEnums_SLIDER_MUSIC:
    SoundControlsClass_SoundControlsClassEnums = 610;
pub const SoundControlsClass_SoundControlsClassEnums_SLIDER_SOUND:
    SoundControlsClass_SoundControlsClassEnums = 611;
pub const SoundControlsClass_SoundControlsClassEnums_BUTTON_LISTBOX:
    SoundControlsClass_SoundControlsClassEnums = 612;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SoundControlsClass {
    pub Option_Width: i32,
    pub Option_Height: i32,
    pub Option_X: i32,
    pub Option_Y: i32,
    pub Listbox_X: i32,
    pub Listbox_Y: i32,
    pub Listbox_W: i32,
    pub Listbox_H: i32,
    pub Button_Width: i32,
    pub Button_X: i32,
    pub Button_Y: i32,
    pub Stop_X: i32,
    pub Stop_Y: i32,
    pub Play_X: i32,
    pub Play_Y: i32,
    pub OnOff_Width: i32,
    pub Shuffle_X: i32,
    pub Shuffle_Y: i32,
    pub Repeat_X: i32,
    pub Repeat_Y: i32,
    pub MSlider_X: i32,
    pub MSlider_Y: i32,
    pub MSlider_W: i32,
    pub MSlider_Height: i32,
    pub FXSlider_X: i32,
    pub FXSlider_Y: i32,
    pub FXSlider_W: i32,
    pub FXSlider_Height: i32,
}
impl Default for SoundControlsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SoundControlsClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
impl SoundControlsClass {
pub unsafe fn Init(this: *mut Self) -> i32 {
        let mut factor: i32 = if ((unsafe {
            GraphicViewPortClass::Get_Width(
                crate::seen_buff(),
            )
        }) == (320))
        {
            1
        } else {
            2
        };
        (*this).Option_Width = ((292) * (factor));
        (*this).Option_Height = ((146) * (factor));
        (*this).Option_X = (((unsafe {
            GraphicViewPortClass::Get_Width(
                crate::seen_buff(),
            )
        }) - ((*this).Option_Width))
            / (2));
        (*this).Option_Y = (((unsafe {
            GraphicViewPortClass::Get_Height(
                crate::seen_buff(),
            )
        }) - ((*this).Option_Height))
            / (2));
        (*this).Listbox_X = ((1) * (factor));
        (*this).Listbox_Y = ((54) * (factor));
        (*this).Listbox_W = ((290) * (factor));
        (*this).Listbox_H = ((73) * (factor));
        (*this).Button_Width = ((85) * (factor));
        (*this).Button_X = (((*this).Option_Width) - (((*this).Button_Width) + ((7) * (factor))));
        (*this).Button_Y = ((130) * (factor));
        (*this).Stop_X = ((5) * (factor));
        (*this).Stop_Y = ((129) * (factor));
        (*this).Play_X = ((23) * (factor));
        (*this).Play_Y = ((129) * (factor));
        (*this).OnOff_Width = ((25) * (factor));
        (*this).Shuffle_X = ((91) * (factor));
        (*this).Shuffle_Y = ((130) * (factor));
        (*this).Repeat_X = ((166) * (factor));
        (*this).Repeat_Y = ((130) * (factor));
        (*this).MSlider_X = ((147) * (factor));
        (*this).MSlider_Y = ((28) * (factor));
        (*this).MSlider_W = ((108) * (factor));
        (*this).MSlider_Height = ((5) * (factor));
        (*this).FXSlider_X = ((147) * (factor));
        (*this).FXSlider_Y = ((40) * (factor));
        (*this).FXSlider_W = ((108) * (factor));
        (*this).FXSlider_Height = ((5) * (factor));
        return (factor);
    }
pub unsafe fn Process(this: *mut Self) {
        let mut factor: i32 = if ((unsafe {
            GraphicViewPortClass::Get_Width(
                crate::seen_buff(),
            )
        }) == (320))
        {
            1
        } else {
            2
        };
        (unsafe { SoundControlsClass::Init(this) });
        let mut listbox: MusicListClass = std::mem::zeroed();
    MusicListClass::construct(&raw mut listbox, 
                0,
                (((*this).Option_X) + ((*this).Listbox_X)),
                (((*this).Option_Y) + ((*this).Listbox_Y)),
                (*this).Listbox_W,
                (*this).Listbox_H
            );
        let mut returnto: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut returnto, 
                (SoundControlsClass_SoundControlsClassEnums_BUTTON_OPTIONS as u32),
                182,
                (((6) | (16)) as u16),
                (((*this).Option_X) + ((*this).Button_X)),
                (((*this).Option_Y) + ((*this).Button_Y)),
                (*this).Button_Width,
                -1_i32,
                (false as i32)
            );
        let mut filename: [c_char; 30] = [(0 as c_char); 30];
        if ((factor) == (1)) {
            (unsafe { cnc_strcpy(filename.as_mut_ptr(), c"BTN-ST.SHP".as_ptr()) });
        } else {
            (unsafe { cnc_strcpy(filename.as_mut_ptr(), c"BTN-STH.SHP".as_ptr()) });
        }
        let mut stopbtn: ShapeButtonClass = std::mem::zeroed();
    ShapeButtonClass::construct(&raw mut stopbtn, 
                (SoundControlsClass_SoundControlsClassEnums_BUTTON_STOP as u32),
                (unsafe { crate::mixfile_retrieve((filename.as_mut_ptr()).cast_const(),) }),
                (((*this).Option_X) + ((*this).Stop_X)),
                (((*this).Option_Y) + ((*this).Stop_Y))
            );
        if ((factor) == (1)) {
            (unsafe { cnc_strcpy(filename.as_mut_ptr(), c"BTN-PL.SHP".as_ptr()) });
        } else {
            (unsafe { cnc_strcpy(filename.as_mut_ptr(), c"BTN-PLH.SHP".as_ptr()) });
        }
        let mut playbtn: ShapeButtonClass = std::mem::zeroed();
    ShapeButtonClass::construct(&raw mut playbtn, 
                (SoundControlsClass_SoundControlsClassEnums_BUTTON_PLAY as u32),
                (unsafe { crate::mixfile_retrieve((filename.as_mut_ptr()).cast_const(),) }),
                (((*this).Option_X) + ((*this).Play_X)),
                (((*this).Option_Y) + ((*this).Play_Y))
            );
        let mut shufflebtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut shufflebtn, 
                (SoundControlsClass_SoundControlsClassEnums_BUTTON_SHUFFLE as u32),
                190,
                (((6) | (16)) as u16),
                (((*this).Option_X) + ((*this).Shuffle_X)),
                (((*this).Option_Y) + ((*this).Shuffle_Y)),
                (*this).OnOff_Width,
                -1_i32,
                (false as i32)
            );
        let mut repeatbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut repeatbtn, 
                (SoundControlsClass_SoundControlsClassEnums_BUTTON_REPEAT as u32),
                190,
                (((6) | (16)) as u16),
                (((*this).Option_X) + ((*this).Repeat_X)),
                (((*this).Option_Y) + ((*this).Repeat_Y)),
                (*this).OnOff_Width,
                -1_i32,
                (false as i32)
            );
        let mut music: SliderClass = std::mem::zeroed();
    SliderClass::construct(&raw mut music, 
                (SoundControlsClass_SoundControlsClassEnums_SLIDER_MUSIC as u32),
                (((*this).Option_X) + ((*this).MSlider_X)),
                (((*this).Option_Y) + ((*this).MSlider_Y)),
                (*this).MSlider_W,
                (*this).MSlider_Height,
                (false as i32)
            );
        let mut sound: SliderClass = std::mem::zeroed();
    SliderClass::construct(&raw mut sound, 
                (SoundControlsClass_SoundControlsClassEnums_SLIDER_SOUND as u32),
                (((*this).Option_X) + ((*this).FXSlider_X)),
                (((*this).Option_Y) + ((*this).FXSlider_Y)),
                (*this).FXSlider_W,
                (*this).FXSlider_Height,
                (false as i32)
            );
        let mut area: GadgetClass = std::mem::zeroed();
    GadgetClass::construct(&raw mut area, 
                (*this).Option_X,
                (*this).Option_Y,
                (*this).Option_Width,
                (*this).Option_Height,
                (GadgetClass_FlagEnum_LEFTPRESS as u32),
                (false as i32)
            );
        let mut ctrl: ControlClass = std::mem::zeroed();
    ControlClass::construct(&raw mut ctrl, 
                (SoundControlsClass_SoundControlsClassEnums_BUTTON_OPTIONS as u32),
                0,
                0,
                (unsafe {
                    GraphicViewPortClass::Get_Width(
                        crate::seen_buff(),
                    )
                }),
                (unsafe {
                    GraphicViewPortClass::Get_Height(
                        crate::seen_buff(),
                    )
                }),
                (((GadgetClass_FlagEnum_RIGHTPRESS as i32)
                    | (GadgetClass_FlagEnum_LEFTPRESS as i32)) as u32),
                (false as i32)
            );
        shufflebtn.IsToggleType = (true as u32);
        if (crate::OPTIONS.IsScoreShuffle != 0) {
            (unsafe { ToggleClass::Turn_On((&raw mut shufflebtn).cast::<ToggleClass>()) });
        } else {
            (unsafe { ToggleClass::Turn_Off((&raw mut shufflebtn).cast::<ToggleClass>()) });
        }
        (unsafe {
            let _text: i32 = if (shufflebtn.IsOn != 0) { 189 } else { 190 };
            TextButtonClass::Set_Text_2(&raw mut shufflebtn, _text, false)
        });
        repeatbtn.IsToggleType = (true as u32);
        if (crate::OPTIONS.IsScoreRepeat != 0) {
            (unsafe { ToggleClass::Turn_On((&raw mut repeatbtn).cast::<ToggleClass>()) });
        } else {
            (unsafe { ToggleClass::Turn_Off((&raw mut repeatbtn).cast::<ToggleClass>()) });
        }
        (unsafe {
            let _text: i32 = if (repeatbtn.IsOn != 0) { 189 } else { 190 };
            TextButtonClass::Set_Text_2(&raw mut repeatbtn, _text, false)
        });
        (unsafe { SliderClass::Set_Maximum(&raw mut music, 255) });
        (unsafe { SliderClass::Set_Thumb_Size(&raw mut music, 16) });
        (unsafe {
            SliderClass::Set_Value(
                &raw mut music,
                (crate::OPTIONS.ScoreVolume as i32),
            )
        });
        (unsafe { SliderClass::Set_Maximum(&raw mut sound, 255) });
        (unsafe { SliderClass::Set_Thumb_Size(&raw mut sound, 16) });
        (unsafe {
            SliderClass::Set_Value(
                &raw mut sound,
                (crate::OPTIONS.Volume as i32),
            )
        });
        (unsafe {
            crate::set_logic_page(&mut (*crate::seen_buff()))
        });
        let mut optionsbtn: *mut GadgetClass = (&mut returnto as *mut TextButtonClass as *mut GadgetClass);
        (unsafe { GadgetClass::Add_Tail((&raw mut listbox).cast::<GadgetClass>(), &mut (*optionsbtn)) });
        (unsafe { GadgetClass::Add_Tail((&raw mut stopbtn).cast::<GadgetClass>(), &mut (*optionsbtn)) });
        (unsafe { GadgetClass::Add_Tail((&raw mut playbtn).cast::<GadgetClass>(), &mut (*optionsbtn)) });
        (unsafe { GadgetClass::Add_Tail((&raw mut shufflebtn).cast::<GadgetClass>(), &mut (*optionsbtn)) });
        (unsafe { GadgetClass::Add_Tail((&raw mut repeatbtn).cast::<GadgetClass>(), &mut (*optionsbtn)) });
        (unsafe { GadgetClass::Add_Tail((&raw mut music).cast::<GadgetClass>(), &mut (*optionsbtn)) });
        (unsafe { GadgetClass::Add_Tail((&raw mut sound).cast::<GadgetClass>(), &mut (*optionsbtn)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut area, &mut (*optionsbtn)) });
        (unsafe { GadgetClass::Add_Tail((&raw mut ctrl).cast::<GadgetClass>(), &mut (*optionsbtn)) });
        {
            let mut index: i8 = (anon_1_THEME_FIRST as i8);
            'loop_: while ((index as i32)
                < (unsafe {
                    ThemeClass::Max_Themes(
                        &raw mut crate::THEME,
                    )
                }))
            {
                'for_body: {
                    if (unsafe {
                        ThemeClass::Is_Allowed(
                            &raw const crate::THEME,
                            index,
                        )
                    }) {
                        let mut length: i32 = (unsafe {
                            ThemeClass::Track_Length(
                                &raw mut crate::THEME,
                                index,
                            )
                        });
                        let mut fullname: *const c_char = (unsafe {
                            ThemeClass::Full_Name(
                                &raw const crate::THEME,
                                index,
                            )
                        });
                        let mut ptr: *mut c_void = cnc_malloc(100);
                        if !(ptr).is_null() {
                            (unsafe {
                                cnc_sprintf(
                                    (ptr as *mut c_char),
                                    c"%cTrack %d\t%d:%02d\t%s".as_ptr(),
                                    Box::new([
                                        (index as i32).into(),
                                        ((unsafe { ListClass::Count((&raw mut listbox).cast::<ListClass>()) }) + (1))
                                            .into(),
                                        ((length) / (60)).into(),
                                        ((length) % (60)).into(),
                                        CrtArg::Str(fullname),
                                    ]),
                                )
                            });
                            (unsafe {
                                ListClass::Add_Item((&raw mut listbox).cast::<ListClass>(), (ptr as *const c_char))
                            });
                        }
                        if (((unsafe {
                            ThemeClass::What_Is_Playing(
                                &raw mut crate::THEME,
                            )
                        }) as i32)
                            == (index as i32))
                        {
                            (unsafe {
                                let _index: i32 =
                                    ((unsafe { ListClass::Count((&raw mut listbox).cast::<ListClass>()) }) - (1));
                                ListClass::Set_Selected_Index((&raw mut listbox).cast::<ListClass>(), _index)
                            });
                        }
                    }
                }
                index.postfix_inc();
            }
        };
        (unsafe {
            ListClass::Set_Tabs((&raw mut listbox).cast::<ListClass>(),
                crate::set_tabs(factor),
            )
        });
        let mut display: bool = true;
        let mut process: bool = true;
        'loop_: while process {
            if (crate::GAME_TO_PLAY == (0)) {
                (unsafe { crate::rec_call_back() });
            } else {
                if (unsafe { crate::main_loop() }) {
                    process = false;
                }
            }
            if (crate::ALL_SURFACES.SurfacesRestored
                != 0)
            {
                crate::ALL_SURFACES.SurfacesRestored =
                    0;
                display = true;
            }
            if display {
                (unsafe { crate::rec_hide_mouse() });
                (unsafe {
                    let _x: i32 = (*this).Option_X;
                    let _y: i32 = (*this).Option_Y;
                    let _w: i32 = (*this).Option_Width;
                    let _h: i32 = (*this).Option_Height;
                    crate::rec_dialog_box(_x, _y, _w, _h)
                });
                (unsafe {
                    let _x: i32 = (*this).Option_X;
                    let _y: i32 = (*this).Option_Y;
                    let _w: i32 = (*this).Option_Width;
                    crate::rec_caption(60, _x, _y, _w)
                });
                (unsafe {
                    let _x: u32 = (((((*this).Option_X) + ((*this).MSlider_X)) - (5)) as u32);
                    let _y: u32 = (((((*this).Option_Y) + ((*this).MSlider_Y)) - (2)) as u32);
                    crate::rec_fancy(
                        187,
                        _x,
                        _y,
                        3_u32,
                        0_u32,
                        (((((6) | (16384)) | (16)) | (512)) as u16),
                        Box::new([]),
                    )
                });
                (unsafe {
                    let _x: u32 = (((((*this).Option_X) + ((*this).FXSlider_X)) - (5)) as u32);
                    let _y: u32 = (((((*this).Option_Y) + ((*this).FXSlider_Y)) - (2)) as u32);
                    crate::rec_fancy(
                        188,
                        _x,
                        _y,
                        3_u32,
                        0_u32,
                        (((((6) | (16384)) | (16)) | (512)) as u16),
                        Box::new([]),
                    )
                });
                (unsafe {
                    let _x: u32 = (((((*this).Option_X) + ((*this).Shuffle_X)) - (5)) as u32);
                    let _y: u32 = (((((*this).Option_Y) + ((*this).Shuffle_Y)) + (1)) as u32);
                    crate::rec_fancy(
                        185,
                        _x,
                        _y,
                        3_u32,
                        0_u32,
                        (((((6) | (16384)) | (16)) | (512)) as u16),
                        Box::new([]),
                    )
                });
                (unsafe {
                    let _x: u32 = (((((*this).Option_X) + ((*this).Repeat_X)) - (5)) as u32);
                    let _y: u32 = (((((*this).Option_Y) + ((*this).Repeat_Y)) + (1)) as u32);
                    crate::rec_fancy(
                        186,
                        _x,
                        _y,
                        3_u32,
                        0_u32,
                        (((((6) | (16384)) | (16)) | (512)) as u16),
                        Box::new([]),
                    )
                });
                (unsafe { GadgetClass::Draw_All(&raw mut (*optionsbtn), true) });
                (unsafe { crate::rec_show_mouse() });
                display = false;
            }
            let mut input: i32 = (unsafe { GadgetClass::Input(&raw mut (*optionsbtn)) });
            'switch: {
                match { input } {
                    __v if __v == 4123
                        || __v
                            == ((SoundControlsClass_SoundControlsClassEnums_BUTTON_OPTIONS
                                as i32)
                                | (32768)) =>
                    {
                        process = false;
                        break 'switch;
                    }
                    __v if __v
                        == ((SoundControlsClass_SoundControlsClassEnums_SLIDER_MUSIC as i32)
                            | (32768)) =>
                    {
                        (unsafe {
                            OptionsClass::Set_Score_Volume(
                                &raw mut crate::OPTIONS,
                                (unsafe { GaugeClass::Get_Value((&raw const music).cast::<GaugeClass>()) }),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v
                        == ((SoundControlsClass_SoundControlsClassEnums_SLIDER_SOUND as i32)
                            | (32768)) =>
                    {
                        (unsafe {
                            OptionsClass::Set_Sound_Volume(
                                &raw mut crate::OPTIONS,
                                (unsafe { GaugeClass::Get_Value((&raw const sound).cast::<GaugeClass>()) }),
                                (true as i32),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v
                        == ((SoundControlsClass_SoundControlsClassEnums_BUTTON_LISTBOX as i32)
                            | (32768)) =>
                    {
                        break 'switch;
                    }
                    __v if __v
                        == ((SoundControlsClass_SoundControlsClassEnums_BUTTON_STOP as i32)
                            | (32768)) =>
                    {
                        (unsafe {
                            ThemeClass::Queue_Song(
                                &raw mut crate::THEME,
                                (anon_1_THEME_NONE as i8),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == 32
                        || __v
                            == ((SoundControlsClass_SoundControlsClassEnums_BUTTON_PLAY
                                as i32)
                                | (32768)) =>
                    {
                        if ((unsafe { ListClass::Count((&raw mut listbox).cast::<ListClass>()) }) != 0) {
                            (unsafe {
                                ThemeClass::Queue_Song(
                                    &raw mut crate::THEME,
                                    ((*((unsafe { ListClass::Current_Item((&raw mut listbox).cast::<ListClass>()) })
                                        as *mut u8)) as i8),
                                )
                            });
                        }
                        break 'switch;
                    }
                    __v if __v
                        == ((SoundControlsClass_SoundControlsClassEnums_BUTTON_SHUFFLE as i32)
                            | (32768)) =>
                    {
                        (unsafe {
                            let _text: i32 = if (shufflebtn.IsOn != 0) { 189 } else { 190 };
                            TextButtonClass::Set_Text_2(&raw mut shufflebtn, _text, false)
                        });
                        (unsafe {
                            OptionsClass::Set_Shuffle(
                                &raw mut crate::OPTIONS,
                                (shufflebtn.IsOn as i32),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v
                        == ((SoundControlsClass_SoundControlsClassEnums_BUTTON_REPEAT as i32)
                            | (32768)) =>
                    {
                        (unsafe {
                            let _text: i32 = if (repeatbtn.IsOn != 0) { 189 } else { 190 };
                            TextButtonClass::Set_Text_2(&raw mut repeatbtn, _text, false)
                        });
                        (unsafe {
                            OptionsClass::Set_Repeat(
                                &raw mut crate::OPTIONS,
                                (repeatbtn.IsOn as i32),
                            )
                        });
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
        if !(crate::OPTIONS.ScoreVolume != 0) {
            (unsafe {
                ThemeClass::Stop(
                    &raw mut crate::THEME,
                )
            });
        }
        (unsafe {
            OptionsClass::Save_Settings(
                &raw mut crate::OPTIONS,
            )
        });
        'loop_: while ((unsafe { ListClass::Count((&raw mut listbox).cast::<ListClass>()) }) != 0) {
            let mut ptr: *const c_char =
                (unsafe { ListClass::Get_Item((&raw const listbox).cast::<ListClass>(), 0) });
            (unsafe { ListClass::Remove_Item((&raw mut listbox).cast::<ListClass>(), ptr) });
            {
                let __p = (ptr as *mut c_void);
                if !__p.is_null() {
                    cnc_free(__p);
                }
            };
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {}
