use std::ffi::{c_char, c_void};
pub type BoxStyleEnum = u32;
pub const BoxStyleEnum_BOXSTYLE_DOWN: BoxStyleEnum = 0;
pub const BoxStyleEnum_BOXSTYLE_RAISED: BoxStyleEnum = 1;
pub const BoxStyleEnum_BOXSTYLE_BLUE_UP: BoxStyleEnum = 2;
pub const BoxStyleEnum_BOXSTYLE_DIS_DOWN: BoxStyleEnum = 3;
pub const BoxStyleEnum_BOXSTYLE_DIS_RAISED: BoxStyleEnum = 4;
pub const BoxStyleEnum_BOXSTYLE_RAISED_ARROW: BoxStyleEnum = 5;
pub const BoxStyleEnum_BOXSTYLE_GREEN_DOWN: BoxStyleEnum = 6;
pub const BoxStyleEnum_BOXSTYLE_GREEN_RAISED: BoxStyleEnum = 7;
pub const BoxStyleEnum_BOXSTYLE_GREEN_DIS_DOWN: BoxStyleEnum = 8;
pub const BoxStyleEnum_BOXSTYLE_GREEN_DIS_RAISED: BoxStyleEnum = 9;
pub const BoxStyleEnum_BOXSTYLE_GREEN_BOX: BoxStyleEnum = 10;
pub const BoxStyleEnum_BOXSTYLE_GREEN_BORDER: BoxStyleEnum = 11;
pub const BoxStyleEnum_BOXSTYLE_COUNT: BoxStyleEnum = 12;
pub type GameType = u32;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_SKIRMISH: GameType = 5;
pub const GameType_GAME_TEN: GameType = 6;
pub const GameType_GAME_MPATH: GameType = 7;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 8;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn construct_1(this: *mut Self, mut width: i32, mut height: i32) {
        (&raw mut (*this).Width).write(width);
        (&raw mut (*this).Height).write(height);
    }
    pub unsafe fn Get_Width(this: *const Self) -> i32 {
        return (*this).Width;
    }
    pub unsafe fn Get_Height(this: *const Self) -> i32 {
        return (*this).Height;
    }
}
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SurfaceMonitorClass {
    pub SurfacesRestored: i32,
}
pub unsafe fn Cardinal_To_Fixed_6(mut base: u32, mut cardinal: u32) -> u32 {
    if ((base) == (0_u32)) {
        return (65535_u32);
    }
    return (((cardinal) << (8)).wrapping_div(base));
}
pub unsafe fn Fixed_To_Cardinal_7(mut base: u32, mut fixed: u32) -> u32 {
    let mut product: u32 = (base as u32).wrapping_mul((fixed as u32));
    product = (product).wrapping_add((128_u32 as u32));
    if (((product) & (4278190080_u32)) != 0) {
        return (65535_u32);
    }
    return (((product) >> (8)) as u32);
}
pub unsafe fn Bound_8(mut original: i32, mut minval: i32, mut maxval: i32) -> i32 {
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OptionsClass {
    pub Brightness: u8,
    pub Volume: u8,
    pub ScoreVolume: u8,
    pub Contrast: u8,
    pub Color: u8,
    pub Tint: u8,
}
impl OptionsClass {
    pub unsafe fn Set_Brightness(this: *mut Self, mut brightness: i32) {
        (*this).Brightness = (((64_u32)
            .wrapping_add((unsafe { Fixed_To_Cardinal_7(128_u32, (brightness as u32)) })))
            as u8);
        (unsafe {
            let _brightness: u8 = (*this).Brightness;
            let _color: u8 = (*this).Color;
            let _tint: u8 = (*this).Tint;
            let _contrast: u8 = (*this).Contrast;
            OptionsClass::Adjust_Palette(
                (this).cast_const(),
                ((*crate::original_palette())
                    as *mut c_void),
                ((*crate::in_game_palette())
                    as *mut c_void),
                _brightness,
                _color,
                _tint,
                _contrast,
            )
        });
        if (*crate::in_main_loop()) {
            (unsafe {
                crate::rec_set_palette(
                    ((*crate::in_game_palette())
                        as *mut c_void),
                )
            });
        }
        (unsafe { crate::rec_option(4, ((*this).Brightness as i32)) });
    }
    pub unsafe fn Get_Brightness(this: *const Self) -> i32 {
        let mut value: i32 = ((unsafe {
            Cardinal_To_Fixed_6(128_u32, ((((*this).Brightness as i32) - (64)) as u32))
        }) as i32);
        (unsafe { crate::rec_option(0, value) });
        return (value);
    }
    pub unsafe fn Set_Color(this: *mut Self, mut color: i32) {
        (*this).Color = (color as u8);
        (unsafe {
            let _brightness: u8 = (*this).Brightness;
            let _color: u8 = (*this).Color;
            let _tint: u8 = (*this).Tint;
            let _contrast: u8 = (*this).Contrast;
            OptionsClass::Adjust_Palette(
                (this).cast_const(),
                ((*crate::original_palette())
                    as *mut c_void),
                ((*crate::in_game_palette())
                    as *mut c_void),
                _brightness,
                _color,
                _tint,
                _contrast,
            )
        });
        if (*crate::in_main_loop()) {
            (unsafe {
                crate::rec_set_palette(
                    ((*crate::in_game_palette())
                        as *mut c_void),
                )
            });
        }
        (unsafe { crate::rec_option(5, ((*this).Color as i32)) });
    }
    pub unsafe fn Get_Color(this: *const Self) -> i32 {
        (unsafe { crate::rec_option(1, ((*this).Color as i32)) });
        return (((*this).Color) as i32);
    }
    pub unsafe fn Set_Contrast(this: *mut Self, mut contrast: i32) {
        (*this).Contrast = (((64_u32)
            .wrapping_add((unsafe { Fixed_To_Cardinal_7(128_u32, (contrast as u32)) })))
            as u8);
        (unsafe {
            let _brightness: u8 = (*this).Brightness;
            let _color: u8 = (*this).Color;
            let _tint: u8 = (*this).Tint;
            let _contrast: u8 = (*this).Contrast;
            OptionsClass::Adjust_Palette(
                (this).cast_const(),
                ((*crate::original_palette())
                    as *mut c_void),
                ((*crate::in_game_palette())
                    as *mut c_void),
                _brightness,
                _color,
                _tint,
                _contrast,
            )
        });
        if (*crate::in_main_loop()) {
            (unsafe {
                crate::rec_set_palette(
                    ((*crate::in_game_palette())
                        as *mut c_void),
                )
            });
        }
        (unsafe { crate::rec_option(6, ((*this).Contrast as i32)) });
    }
    pub unsafe fn Get_Contrast(this: *const Self) -> i32 {
        let mut value: i32 =
            ((unsafe { Cardinal_To_Fixed_6(128_u32, ((((*this).Contrast as i32) - (64)) as u32)) })
                as i32);
        (unsafe { crate::rec_option(2, value) });
        return (value);
    }
    pub unsafe fn Set_Tint(this: *mut Self, mut tint: i32) {
        (*this).Tint = (tint as u8);
        (unsafe {
            let _brightness: u8 = (*this).Brightness;
            let _color: u8 = (*this).Color;
            let _tint: u8 = (*this).Tint;
            let _contrast: u8 = (*this).Contrast;
            OptionsClass::Adjust_Palette(
                (this).cast_const(),
                ((*crate::original_palette())
                    as *mut c_void),
                ((*crate::in_game_palette())
                    as *mut c_void),
                _brightness,
                _color,
                _tint,
                _contrast,
            )
        });
        if (*crate::in_main_loop()) {
            (unsafe {
                crate::rec_set_palette(
                    ((*crate::in_game_palette())
                        as *mut c_void),
                )
            });
        }
        (unsafe { crate::rec_option(7, ((*this).Tint as i32)) });
    }
    pub unsafe fn Get_Tint(this: *const Self) -> i32 {
        (unsafe { crate::rec_option(3, ((*this).Tint as i32)) });
        return (((*this).Tint) as i32);
    }
    unsafe fn Adjust_Palette(
        this: *const Self,
        mut oldpal: *mut c_void,
        mut newpal: *mut c_void,
        mut brightness: u8,
        mut color: u8,
        mut tint: u8,
        mut contrast: u8,
    ) {
    }
}
impl Default for OptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OptionsClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTHELD: GadgetClass_FlagEnum = 2;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
pub const GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;
#[repr(C)]
#[derive(Copy, Clone)]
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
pub unsafe fn construct_1(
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
pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (unsafe {
            let _kind: i32 = ((*this).CNC_Kind as i32);
            let _id: i32 = ((*this).CNC_ID as i32);
            crate::rec_flag_to_redraw(_kind, _id)
        });
        (*this).IsToRepaint = (true as u32);
    }
}
impl Default for GadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GadgetClass = std::mem::zeroed();
                
                __v
            }
        }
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
        GadgetClass::construct_1(this as *mut ControlClass as *mut GadgetClass, x, y, w, h, flags, sticky);
        (&raw mut (*this).ID).write(id);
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
        ControlClass::construct(this as *mut ToggleClass as *mut ControlClass, id, x, y, w, h, 5_u32, 1_i32);
        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));
        (*this).CNC_Kind = 2_u32;
        (*this).CNC_ID = id;
    }
pub unsafe fn Turn_On(this: *mut Self) {
        (unsafe { crate::rec_toggle(((*this).CNC_ID as i32), 1) });
        (*this).IsOn = (true as u32);
        (unsafe { GadgetClass::Flag_To_Redraw(this as *mut GadgetClass) });
    }
pub unsafe fn Turn_Off(this: *mut Self) {
        (unsafe { crate::rec_toggle(((*this).CNC_ID as i32), 0) });
        (*this).IsOn = (false as u32);
        (unsafe { GadgetClass::Flag_To_Redraw(this as *mut GadgetClass) });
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
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
    pub String: *const c_char,
    pub PrintFlags: u32,
    pub IsBlackBorder: u32,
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
        ToggleClass::construct(this as *mut TextButtonClass as *mut ToggleClass, id, x, y, w, h);
        (&raw mut (*this).String).write(std::ptr::null());
        (&raw mut (*this).PrintFlags).write(0_u32);
        (&raw mut (*this).IsBlackBorder).write(0_u32);
        (*this).PrintFlags = (style as u32);
        (*this).IsBlackBorder = (blackborder as u32);
        (unsafe { TextButtonClass::Set_Text(this, text) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((w) == (-1_i32)) {
                (*this).Width = ((unsafe { crate::string_pixel_width((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height =
                    ((crate::FONT_HEIGHT
                        + crate::FONT_Y_SPACING)
                        + (2));
            }
        }
        (*this).CNC_Kind = 3_u32;
        (*this).CNC_ID = id;
        (unsafe {
            let _w: i32 = (*this).Width;
            let _h: i32 = (*this).Height;
            crate::rec_text_button((id as i32), text, (style as i32), x, y, _w, _h)
        });
    }
pub unsafe fn Set_Text(this: *mut Self, mut text: i32) {
        if ((text) != (0)) {
            (*this).String = (unsafe { crate::text_string(text) });
            (unsafe { GadgetClass::Flag_To_Redraw(this as *mut GadgetClass) });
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
        ControlClass::construct(this as *mut GaugeClass as *mut ControlClass, id, x, y, w, h, 7_u32, 1_i32);
        (&raw mut (*this).IsColorized).write(0_u32);
        (&raw mut (*this).HasThumb).write(0_u32);
        (&raw mut (*this).IsHorizontal).write(0_u32);
        (&raw mut (*this).MaxValue).write(0_i32);
        (&raw mut (*this).CurValue).write(0_i32);
        (&raw mut (*this).ClickDiff).write(0_i32);
        (*this).MaxValue = 0;
        (*this).CurValue = 0;
        (unsafe { GaugeClass::Set_Maximum(this, 255) });
        (unsafe { GaugeClass::Set_Value(this, 0) });
        (*this).HasThumb = (true as u32);
        (*this).IsHorizontal = (((w) > (h)) as u32);
        (*this).IsColorized = (true as u32);
        (*this).ClickDiff = 0;
    }
pub unsafe fn Get_Value(this: *const Self) -> i32 {
        return (*this).CurValue;
    }
pub unsafe fn Set_Maximum(this: *mut Self, mut value: i32) -> i32 {
        if ((value) != ((*this).MaxValue)) {
            (*this).MaxValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw(this as *mut GadgetClass) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Set_Value(this: *mut Self, mut value: i32) -> i32 {
        value = (unsafe { Bound_8(value, 0, (*this).MaxValue) });
        if ((value) != ((*this).CurValue)) {
            (*this).CurValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw(this as *mut GadgetClass) });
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
    pub IsColorized: u32,
    pub HasThumb: u32,
    pub IsHorizontal: u32,
    pub MaxValue: i32,
    pub CurValue: i32,
    pub ClickDiff: i32,
    pub BelongToList: u32,
    pub Thumb: i32,
    pub ThumbSize: i32,
    pub ThumbStart: i32,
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
        GaugeClass::construct(this as *mut SliderClass as *mut GaugeClass, id, x, y, w, h);
        (&raw mut (*this).BelongToList).write(0_u32);
        (&raw mut (*this).Thumb).write(0_i32);
        (&raw mut (*this).ThumbSize).write(0_i32);
        (&raw mut (*this).ThumbStart).write(0_i32);
        (*this).CNC_Kind = 5_u32;
        (*this).CNC_ID = id;
        (unsafe { crate::rec_slider_create((id as i32), x, y, w, h, belong_to_list) });
        (*this).BelongToList = (if (belong_to_list != 0) { true } else { false } as u32);
        if !((*this).BelongToList != 0) {
            (unsafe {
                let _plus_x: i32 = ((((*this).X) + ((*this).Width)) + (2));
                let _plus_y: i32 = (*this).Y;
                let _minus_x: i32 = (((*this).X) - (6));
                let _minus_y: i32 = (*this).Y;
                crate::rec_slider_shape((id as i32), _plus_x, _plus_y, _minus_x, _minus_y)
            });
        }
        (unsafe { SliderClass::Set_Thumb_Size(this, 1) });
        (unsafe { SliderClass::Recalc_Thumb(this) });
        (*this).IsColorized = 0_u32;
    }
pub unsafe fn Set_Thumb_Size(this: *mut Self, mut value: i32) {
        (*this).Thumb = (if ((value) < ((*this).MaxValue)) {
            (value)
        } else {
            ((*this).MaxValue)
        });
        (*this).Thumb = (if (((*this).Thumb) > (1)) {
            ((*this).Thumb)
        } else {
            (1)
        });
        (unsafe { GadgetClass::Flag_To_Redraw(this as *mut GadgetClass) });
        (unsafe { SliderClass::Recalc_Thumb(this) });
        (unsafe {
            let _id: i32 = ((*this).CNC_ID as i32);
            let _thumb: i32 = (*this).Thumb;
            let _thumb_size: i32 = (*this).ThumbSize;
            crate::rec_slider_thumb(_id, _thumb, _thumb_size)
        });
    }
pub unsafe fn Set_Value(this: *mut Self, mut value: i32) -> i32 {
        value = (if ((value) < (((*this).MaxValue) - ((*this).Thumb))) {
            (value)
        } else {
            (((*this).MaxValue) - ((*this).Thumb))
        });
        let mut changed: i32 = (unsafe { GaugeClass::Set_Value(this as *mut SliderClass as *mut GaugeClass, value) });
        if (changed != 0) {
            (unsafe { SliderClass::Recalc_Thumb(this) });
        }
        (unsafe {
            let _id: i32 = ((*this).CNC_ID as i32);
            let _value: i32 = (*this).CurValue;
            crate::rec_slider_value(_id, _value, changed)
        });
        return (changed);
    }
unsafe fn Recalc_Thumb(this: *mut Self) {
        let mut length: i32 = if ((*this).IsHorizontal != 0) {
            (*this).Width
        } else {
            (*this).Height
        };
        let mut size: i32 = ((unsafe {
            Fixed_To_Cardinal_7(
                (length as u32),
                (unsafe {
                    let _base: u32 = ((*this).MaxValue as u32);
                    let _cardinal: u32 = ((*this).Thumb as u32);
                    Cardinal_To_Fixed_6(_base, _cardinal)
                }),
            )
        }) as i32);
        (*this).ThumbSize = (if ((size) > (4)) { (size) } else { (4) });
        let mut start: i32 = ((unsafe {
            Fixed_To_Cardinal_7(
                (length as u32),
                (unsafe {
                    let _base: u32 = ((*this).MaxValue as u32);
                    let _cardinal: u32 = ((*this).CurValue as u32);
                    Cardinal_To_Fixed_6(_base, _cardinal)
                }),
            )
        }) as i32);
        (*this).ThumbStart = (if ((start) < ((length) - ((*this).ThumbSize))) {
            (start)
        } else {
            ((length) - ((*this).ThumbSize))
        });
    }
pub unsafe fn Bump(this: *mut Self, mut up: i32) -> i32 {
        let mut changed: i32 = if (up != 0) {
            (unsafe {
                let _value: i32 = (((*this).CurValue) - ((*this).Thumb));
                SliderClass::Set_Value(this, _value)
            })
        } else {
            (unsafe {
                let _value: i32 = (((*this).CurValue) + ((*this).Thumb));
                SliderClass::Set_Value(this, _value)
            })
        };
        (unsafe {
            let _id: i32 = ((*this).CNC_ID as i32);
            let _value: i32 = (*this).CurValue;
            crate::rec_slider_bump(_id, up, changed, _value)
        });
        return (changed);
    }
}

pub type VisualControlsClass_VisualControlEnums = u32;
pub const VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS:
    VisualControlsClass_VisualControlEnums = 1;
pub const VisualControlsClass_VisualControlEnums_BUTTON_COLOR:
    VisualControlsClass_VisualControlEnums = 2;
pub const VisualControlsClass_VisualControlEnums_BUTTON_CONTRAST:
    VisualControlsClass_VisualControlEnums = 3;
pub const VisualControlsClass_VisualControlEnums_BUTTON_TINT:
    VisualControlsClass_VisualControlEnums = 4;
pub const VisualControlsClass_VisualControlEnums_BUTTON_RESET:
    VisualControlsClass_VisualControlEnums = 5;
pub const VisualControlsClass_VisualControlEnums_BUTTON_OPTIONS:
    VisualControlsClass_VisualControlEnums = 6;
pub const VisualControlsClass_VisualControlEnums_OPTION_WIDTH:
    VisualControlsClass_VisualControlEnums = 216;
pub const VisualControlsClass_VisualControlEnums_OPTION_HEIGHT:
    VisualControlsClass_VisualControlEnums = 122;
pub const VisualControlsClass_VisualControlEnums_OPTION_X: VisualControlsClass_VisualControlEnums =
    52;
pub const VisualControlsClass_VisualControlEnums_OPTION_Y: VisualControlsClass_VisualControlEnums =
    39;
pub const VisualControlsClass_VisualControlEnums_TEXT_X: VisualControlsClass_VisualControlEnums =
    80;
pub const VisualControlsClass_VisualControlEnums_TEXT_Y: VisualControlsClass_VisualControlEnums =
    69;
pub const VisualControlsClass_VisualControlEnums_SLIDER_X: VisualControlsClass_VisualControlEnums =
    157;
pub const VisualControlsClass_VisualControlEnums_SLIDER_Y: VisualControlsClass_VisualControlEnums =
    69;
pub const VisualControlsClass_VisualControlEnums_SLIDER_WIDTH:
    VisualControlsClass_VisualControlEnums = 70;
pub const VisualControlsClass_VisualControlEnums_SLIDER_HEIGHT:
    VisualControlsClass_VisualControlEnums = 5;
pub const VisualControlsClass_VisualControlEnums_SLIDER_Y_SPACING:
    VisualControlsClass_VisualControlEnums = 11;
pub const VisualControlsClass_VisualControlEnums_BUTTON_X: VisualControlsClass_VisualControlEnums =
    115;
pub const VisualControlsClass_VisualControlEnums_BUTTON_Y: VisualControlsClass_VisualControlEnums =
    141;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct VisualControlsClass {
    pub Option_Width: i32,
    pub Option_Height: i32,
    pub Option_X: i32,
    pub Option_Y: i32,
    pub Text_X: i32,
    pub Text_Y: i32,
    pub Slider_X: i32,
    pub Slider_Y: i32,
    pub Slider_Width: i32,
    pub Slider_Height: i32,
    pub Slider_Y_Spacing: i32,
    pub Button_X: i32,
    pub Button_Y: i32,
}
impl Default for VisualControlsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VisualControlsClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
impl VisualControlsClass {
pub unsafe fn Init(this: *mut Self) -> i32 {
        let mut factor: i32 = if ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw const (*crate::seen_buff()),
            )
        }) == (320))
        {
            1
        } else {
            2
        };
        (*this).Option_Width = ((216) * (factor));
        (*this).Option_Height = ((122) * (factor));
        (*this).Option_X = (((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw const (*crate::seen_buff()),
            )
        }) - ((*this).Option_Width))
            / (2));
        (*this).Option_Y = (((unsafe {
            GraphicViewPortClass::Get_Height(
                &raw const (*crate::seen_buff()),
            )
        }) - ((*this).Option_Height))
            / (2));
        (*this).Text_X = (((*this).Option_X) + ((28) * (factor)));
        (*this).Text_Y = (((*this).Option_Y) + ((30) * (factor)));
        (*this).Slider_X = (((*this).Option_X) + ((105) * (factor)));
        (*this).Slider_Y = (((*this).Option_Y) + ((30) * (factor)));
        (*this).Slider_Width = ((70) * (factor));
        (*this).Slider_Height = ((5) * (factor));
        (*this).Slider_Y_Spacing = ((11) * (factor));
        (*this).Button_X = (((*this).Option_X) + ((63) * (factor)));
        (*this).Button_Y = (((*this).Option_Y) + ((102) * (factor)));
        return (factor);
    }
pub unsafe fn Process(this: *mut Self) {
        let mut selection: i32 = 0_i32;
        let mut factor: i32 = 0_i32;
        let mut pressed: bool = false;
        let mut curbutton: i32 = 0_i32;
        let mut buttons: [*mut TextButtonClass; 6] = [std::ptr::null_mut(); 6];
        let mut buttonsliders: [*mut SliderClass; 6] = [std::ptr::null_mut(); 6];
        factor = (unsafe { VisualControlsClass::Init(this) });
        (unsafe {
            crate::rec_set_logic_page(&mut (*crate::seen_buff()))
        });
        let mut optionsbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut optionsbtn, 
                (VisualControlsClass_VisualControlEnums_BUTTON_OPTIONS as u32),
                59,
                (((6) | (16)) as u16),
                0,
                (*this).Button_Y,
                -1_i32,
                -1_i32,
                (false as i32)
            );
        let mut resetbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut resetbtn, 
                (VisualControlsClass_VisualControlEnums_BUTTON_RESET as u32),
                214,
                (((6) | (16)) as u16),
                0,
                (*this).Button_Y,
                -1_i32,
                -1_i32,
                (false as i32)
            );
        optionsbtn.X = (((*this).Option_X)
            + ((((*this).Option_Width) - (optionsbtn.Width)) - ((15) * (factor))));
        resetbtn.X = (((*this).Option_X) + ((15) * (factor)));
        (unsafe { GadgetClass::Add_Tail(&raw mut resetbtn as *mut TextButtonClass as *mut GadgetClass, &mut optionsbtn as *mut TextButtonClass as *mut GadgetClass) });
        let mut brightness: SliderClass = std::mem::zeroed();
    SliderClass::construct(&raw mut brightness, 
                (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as u32),
                (*this).Slider_X,
                (((*this).Slider_Y) + (((*this).Slider_Y_Spacing) * (0))),
                (*this).Slider_Width,
                (*this).Slider_Height,
                (false as i32)
            );
        (unsafe { SliderClass::Set_Thumb_Size(&raw mut brightness, 20) });
        (unsafe {
            SliderClass::Set_Value(
                &raw mut brightness,
                (unsafe {
                    OptionsClass::Get_Brightness(
                        &raw const (*crate::options()),
                    )
                }),
            )
        });
        (unsafe { GadgetClass::Add_Tail(&raw mut brightness as *mut SliderClass as *mut GadgetClass, &mut optionsbtn as *mut TextButtonClass as *mut GadgetClass) });
        let mut color: SliderClass = std::mem::zeroed();
    SliderClass::construct(&raw mut color, 
                (VisualControlsClass_VisualControlEnums_BUTTON_COLOR as u32),
                (*this).Slider_X,
                (((*this).Slider_Y) + (((*this).Slider_Y_Spacing) * (1))),
                (*this).Slider_Width,
                (*this).Slider_Height,
                (false as i32)
            );
        (unsafe { SliderClass::Set_Thumb_Size(&raw mut color, 20) });
        (unsafe {
            SliderClass::Set_Value(
                &raw mut color,
                (unsafe {
                    OptionsClass::Get_Color(
                        &raw const (*crate::options()),
                    )
                }),
            )
        });
        (unsafe { GadgetClass::Add_Tail(&raw mut color as *mut SliderClass as *mut GadgetClass, &mut optionsbtn as *mut TextButtonClass as *mut GadgetClass) });
        let mut contrast: SliderClass = std::mem::zeroed();
    SliderClass::construct(&raw mut contrast, 
                (VisualControlsClass_VisualControlEnums_BUTTON_CONTRAST as u32),
                (*this).Slider_X,
                (((*this).Slider_Y) + (((*this).Slider_Y_Spacing) * (2))),
                (*this).Slider_Width,
                (*this).Slider_Height,
                (false as i32)
            );
        (unsafe { SliderClass::Set_Thumb_Size(&raw mut contrast, 20) });
        (unsafe {
            SliderClass::Set_Value(
                &raw mut contrast,
                (unsafe {
                    OptionsClass::Get_Contrast(
                        &raw const (*crate::options()),
                    )
                }),
            )
        });
        (unsafe { GadgetClass::Add_Tail(&raw mut contrast as *mut SliderClass as *mut GadgetClass, &mut optionsbtn as *mut TextButtonClass as *mut GadgetClass) });
        let mut tint: SliderClass = std::mem::zeroed();
    SliderClass::construct(&raw mut tint, 
                (VisualControlsClass_VisualControlEnums_BUTTON_TINT as u32),
                (*this).Slider_X,
                (((*this).Slider_Y) + (((*this).Slider_Y_Spacing) * (3))),
                (*this).Slider_Width,
                (*this).Slider_Height,
                (false as i32)
            );
        (unsafe { SliderClass::Set_Thumb_Size(&raw mut tint, 20) });
        (unsafe {
            SliderClass::Set_Value(
                &raw mut tint,
                (unsafe {
                    OptionsClass::Get_Tint(
                        &raw const (*crate::options()),
                    )
                }),
            )
        });
        (unsafe { GadgetClass::Add_Tail(&raw mut tint as *mut SliderClass as *mut GadgetClass, &mut optionsbtn as *mut TextButtonClass as *mut GadgetClass) });
        let mut dialog: GadgetClass = std::mem::zeroed();
    GadgetClass::construct_1(&raw mut dialog, 
                (*this).Option_X,
                (*this).Option_Y,
                (*this).Option_Width,
                (*this).Option_Height,
                (GadgetClass_FlagEnum_LEFTPRESS as u32),
                (false as i32)
            );
        (unsafe { GadgetClass::Add_Tail(&raw mut dialog, &mut optionsbtn as *mut TextButtonClass as *mut GadgetClass) });
        let mut background: ControlClass = std::mem::zeroed();
    ControlClass::construct(&raw mut background, 
                (VisualControlsClass_VisualControlEnums_BUTTON_OPTIONS as u32),
                0,
                0,
                (unsafe {
                    GraphicViewPortClass::Get_Width(
                        &raw const (*crate::seen_buff()),
                    )
                }),
                (unsafe {
                    GraphicViewPortClass::Get_Height(
                        &raw const (*crate::seen_buff()),
                    )
                }),
                (((GadgetClass_FlagEnum_LEFTPRESS as i32)
                    | (GadgetClass_FlagEnum_RIGHTPRESS as i32)) as u32),
                (false as i32)
            );
        (unsafe { GadgetClass::Add_Tail(&raw mut background as *mut ControlClass as *mut GadgetClass, &mut optionsbtn as *mut TextButtonClass as *mut GadgetClass) });
        curbutton = 0;
        buttons[(0) as usize] = std::ptr::null_mut();
        buttons[(1) as usize] = std::ptr::null_mut();
        buttons[(2) as usize] = std::ptr::null_mut();
        buttons[(3) as usize] = std::ptr::null_mut();
        buttons[(4) as usize] = (&mut resetbtn as *mut TextButtonClass);
        buttons[(5) as usize] = (&mut optionsbtn as *mut TextButtonClass);
        buttonsliders[(0) as usize] = (&mut brightness as *mut SliderClass);
        buttonsliders[(1) as usize] = (&mut color as *mut SliderClass);
        buttonsliders[(2) as usize] = (&mut contrast as *mut SliderClass);
        buttonsliders[(3) as usize] = (&mut tint as *mut SliderClass);
        buttonsliders[(4) as usize] = std::ptr::null_mut();
        buttonsliders[(5) as usize] = std::ptr::null_mut();
        let mut display: bool = true;
        let mut process: bool = true;
        let mut partial: bool = true;
        pressed = false;
        'loop_: while process {
            if (((*crate::game_to_play()) as i32)
                == (GameType_GAME_NORMAL as i32))
            {
                (unsafe { crate::rec_call_back() });
            } else {
                if (unsafe { crate::main_loop() }) {
                    process = false;
                }
            }
            if ((*crate::all_surfaces()).SurfacesRestored
                != 0)
            {
                (*crate::all_surfaces()).SurfacesRestored =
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
                    crate::rec_caption(62, _x, _y, _w)
                });
                (unsafe { crate::rec_show_mouse() });
                display = false;
                partial = true;
            }
            if partial {
                (unsafe { crate::rec_hide_mouse() });
                {
                    let mut i: i32 = 0;
                    'loop__2: while ((i as usize)
                        < ((::std::mem::size_of::<[i32; 4]>() as usize)
                            .wrapping_div((::std::mem::size_of::<i32>() as usize))))
                    {
                        'for_body: {
                            (unsafe {
                                let _text: i32 =
                                    (*_titles_29_get_mut())
                                        [(i) as usize];
                                let _x: u32 = ((((*this).Slider_X) - (8)) as u32);
                                let _y: u32 = ((((*this).Text_Y)
                                    + ((i) * ((*this).Slider_Y_Spacing)))
                                    as u32);
                                let _flag: u16 = (((((6) | (512)) | (16))
                                    | (if ((curbutton) == (i)) { 8192 } else { 16384 }))
                                    as u16);
                                Fancy_Text_Print_38(
                                    _text,
                                    _x,
                                    _y,
                                    3_u32,
                                    0_u32,
                                    _flag,
                                    Box::new([]),
                                )
                            });
                        }
                        i.postfix_inc();
                    }
                }
                (unsafe { GadgetClass::Draw_All(&mut optionsbtn as *mut TextButtonClass as *mut GadgetClass, true) });
                (unsafe { crate::rec_show_mouse() });
                partial = false;
            }
            let mut input: i32 = (unsafe { GadgetClass::Input(&mut optionsbtn as *mut TextButtonClass as *mut GadgetClass) });
            'switch: {
                match { input } {
                    __v if __v
                        == ((VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32)
                            | (32768)) =>
                    {
                        (unsafe {
                            OptionsClass::Set_Brightness(
                                &raw mut (*crate::options()),
                                (unsafe { GaugeClass::Get_Value(&raw const brightness as *const GaugeClass) }),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v
                        == ((VisualControlsClass_VisualControlEnums_BUTTON_COLOR as i32)
                            | (32768)) =>
                    {
                        (unsafe {
                            OptionsClass::Set_Color(
                                &raw mut (*crate::options()),
                                (unsafe { GaugeClass::Get_Value(&raw const color as *const GaugeClass) }),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v
                        == ((VisualControlsClass_VisualControlEnums_BUTTON_CONTRAST as i32)
                            | (32768)) =>
                    {
                        (unsafe {
                            OptionsClass::Set_Contrast(
                                &raw mut (*crate::options()),
                                (unsafe { GaugeClass::Get_Value(&raw const contrast as *const GaugeClass) }),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v
                        == ((VisualControlsClass_VisualControlEnums_BUTTON_TINT as i32)
                            | (32768)) =>
                    {
                        (unsafe {
                            OptionsClass::Set_Tint(
                                &raw mut (*crate::options()),
                                (unsafe { GaugeClass::Get_Value(&raw const tint as *const GaugeClass) }),
                            )
                        });
                        break 'switch;
                    }
                    __v if __v
                        == ((VisualControlsClass_VisualControlEnums_BUTTON_RESET as i32)
                            | (32768)) =>
                    {
                        selection = (VisualControlsClass_VisualControlEnums_BUTTON_RESET as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == 4123
                        || __v
                            == ((VisualControlsClass_VisualControlEnums_BUTTON_OPTIONS as i32)
                                | (32768)) =>
                    {
                        selection = (VisualControlsClass_VisualControlEnums_BUTTON_OPTIONS as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == (4133) => {
                        if ((curbutton)
                            <= ((VisualControlsClass_VisualControlEnums_BUTTON_TINT as i32)
                                - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                    as i32)))
                        {
                            (unsafe {
                                SliderClass::Bump(
                                    &raw mut (*buttonsliders[(curbutton) as usize]),
                                    1,
                                )
                            });
                            'switch_2: {
                                match { curbutton  } { __v if __v == ( ( ( ( VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32 ) ) - ( ( VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32 ) ) ) )  => { ( unsafe { OptionsClass :: Set_Brightness ( &raw mut (*crate::options()) , ( unsafe { GaugeClass::Get_Value(&raw const brightness as *const GaugeClass) } ) , ) } ) ;
break 'switch_2 ;
}, __v if __v == ( ( ( ( VisualControlsClass_VisualControlEnums_BUTTON_COLOR as i32 ) ) - ( ( VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32 ) ) ) )  => { ( unsafe { OptionsClass :: Set_Color ( &raw mut (*crate::options()) , ( unsafe { GaugeClass::Get_Value(&raw const color as *const GaugeClass) } ) , ) } ) ;
break 'switch_2 ;
}, __v if __v == ( ( ( ( VisualControlsClass_VisualControlEnums_BUTTON_CONTRAST as i32 ) ) - ( ( VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32 ) ) ) )  => { ( unsafe { OptionsClass :: Set_Contrast ( &raw mut (*crate::options()) , ( unsafe { GaugeClass::Get_Value(&raw const contrast as *const GaugeClass) } ) , ) } ) ;
break 'switch_2 ;
}, __v if __v == ( ( ( ( VisualControlsClass_VisualControlEnums_BUTTON_TINT as i32 ) ) - ( ( VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32 ) ) ) )  => { ( unsafe { OptionsClass :: Set_Tint ( &raw mut (*crate::options()) , ( unsafe { GaugeClass::Get_Value(&raw const tint as *const GaugeClass) } ) , ) } ) ;
break 'switch_2 ;
},  _ => {} }
                            };
                        } else {
                            (unsafe {
                                ToggleClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut ToggleClass)
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut GadgetClass)
                            });
                            curbutton.postfix_dec();
                            if ((curbutton)
                                < ((VisualControlsClass_VisualControlEnums_BUTTON_RESET as i32)
                                    - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                        as i32)))
                            {
                                curbutton = ((VisualControlsClass_VisualControlEnums_BUTTON_OPTIONS
                                    as i32)
                                    - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                        as i32));
                            }
                            (unsafe {
                                ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut ToggleClass)
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut GadgetClass)
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == (4135) => {
                        if ((curbutton)
                            <= ((VisualControlsClass_VisualControlEnums_BUTTON_TINT as i32)
                                - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                    as i32)))
                        {
                            (unsafe {
                                SliderClass::Bump(
                                    &raw mut (*buttonsliders[(curbutton) as usize]),
                                    0,
                                )
                            });
                            'switch_3: {
                                match { curbutton  } { __v if __v == ( ( ( ( VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32 ) ) - ( ( VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32 ) ) ) )  => { ( unsafe { OptionsClass :: Set_Brightness ( &raw mut (*crate::options()) , ( unsafe { GaugeClass::Get_Value(&raw const brightness as *const GaugeClass) } ) , ) } ) ;
break 'switch_3 ;
}, __v if __v == ( ( ( ( VisualControlsClass_VisualControlEnums_BUTTON_COLOR as i32 ) ) - ( ( VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32 ) ) ) )  => { ( unsafe { OptionsClass :: Set_Color ( &raw mut (*crate::options()) , ( unsafe { GaugeClass::Get_Value(&raw const color as *const GaugeClass) } ) , ) } ) ;
break 'switch_3 ;
}, __v if __v == ( ( ( ( VisualControlsClass_VisualControlEnums_BUTTON_CONTRAST as i32 ) ) - ( ( VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32 ) ) ) )  => { ( unsafe { OptionsClass :: Set_Contrast ( &raw mut (*crate::options()) , ( unsafe { GaugeClass::Get_Value(&raw const contrast as *const GaugeClass) } ) , ) } ) ;
break 'switch_3 ;
}, __v if __v == ( ( ( ( VisualControlsClass_VisualControlEnums_BUTTON_TINT as i32 ) ) - ( ( VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32 ) ) ) )  => { ( unsafe { OptionsClass :: Set_Tint ( &raw mut (*crate::options()) , ( unsafe { GaugeClass::Get_Value(&raw const tint as *const GaugeClass) } ) , ) } ) ;
break 'switch_3 ;
},  _ => {} }
                            };
                        } else {
                            (unsafe {
                                ToggleClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut ToggleClass)
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut GadgetClass)
                            });
                            curbutton.postfix_inc();
                            if ((curbutton)
                                > ((VisualControlsClass_VisualControlEnums_BUTTON_OPTIONS as i32)
                                    - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                        as i32)))
                            {
                                curbutton = ((VisualControlsClass_VisualControlEnums_BUTTON_RESET
                                    as i32)
                                    - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                        as i32));
                            }
                            (unsafe {
                                ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut ToggleClass)
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut GadgetClass)
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == (4134) => {
                        if ((curbutton)
                            <= ((VisualControlsClass_VisualControlEnums_BUTTON_TINT as i32)
                                - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                    as i32)))
                        {
                            partial = true;
                        } else {
                            (unsafe {
                                ToggleClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut ToggleClass)
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut GadgetClass)
                            });
                        }
                        curbutton.postfix_dec();
                        if ((curbutton)
                            == ((VisualControlsClass_VisualControlEnums_BUTTON_RESET as i32)
                                - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                    as i32)))
                        {
                            curbutton.postfix_dec();
                        }
                        if ((curbutton) < (0)) {
                            curbutton = ((VisualControlsClass_VisualControlEnums_BUTTON_RESET
                                as i32)
                                - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                    as i32));
                        }
                        if ((curbutton)
                            <= ((VisualControlsClass_VisualControlEnums_BUTTON_TINT as i32)
                                - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                    as i32)))
                        {
                            partial = true;
                        } else {
                            (unsafe {
                                ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut ToggleClass)
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut GadgetClass)
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == (4136) => {
                        if ((curbutton)
                            <= ((VisualControlsClass_VisualControlEnums_BUTTON_TINT as i32)
                                - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                    as i32)))
                        {
                            partial = true;
                        } else {
                            (unsafe {
                                ToggleClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut ToggleClass)
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut GadgetClass)
                            });
                        }
                        curbutton.postfix_inc();
                        if ((curbutton)
                            > ((VisualControlsClass_VisualControlEnums_BUTTON_RESET as i32)
                                - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                    as i32)))
                        {
                            curbutton = 0;
                        }
                        if ((curbutton)
                            <= ((VisualControlsClass_VisualControlEnums_BUTTON_TINT as i32)
                                - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                    as i32)))
                        {
                            partial = true;
                        } else {
                            (unsafe {
                                ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut ToggleClass)
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut GadgetClass)
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == (4109) => {
                        selection = ((curbutton)
                            + (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32));
                        pressed = true;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            if pressed {
                'switch: {
                    match { selection } {
                        __v if __v
                            == ((VisualControlsClass_VisualControlEnums_BUTTON_RESET) as i32) =>
                        {
                            (unsafe { SliderClass::Set_Value(&raw mut brightness, 128) });
                            (unsafe { SliderClass::Set_Value(&raw mut contrast, 128) });
                            (unsafe { SliderClass::Set_Value(&raw mut color, 128) });
                            (unsafe { SliderClass::Set_Value(&raw mut tint, 128) });
                            (unsafe {
                                OptionsClass::Set_Brightness(
                                    &raw mut (*crate::options()),
                                    128,
                                )
                            });
                            (unsafe {
                                OptionsClass::Set_Contrast(
                                    &raw mut (*crate::options()),
                                    128,
                                )
                            });
                            (unsafe {
                                OptionsClass::Set_Color(
                                    &raw mut (*crate::options()),
                                    128,
                                )
                            });
                            (unsafe {
                                OptionsClass::Set_Tint(
                                    &raw mut (*crate::options()),
                                    128,
                                )
                            });
                            break 'switch;
                        }
                        __v if __v
                            == ((VisualControlsClass_VisualControlEnums_BUTTON_OPTIONS) as i32) =>
                        {
                            process = false;
                            break 'switch;
                        }
                        _ => {}
                    }
                };
                pressed = false;
            }
        }
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _titles_29_SyncCell<T>(T);
impl<T> std::ops::Deref for _titles_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _titles_29_SyncCell<T> {}
unsafe impl<T> Send for _titles_29_SyncCell<T> {}

unsafe fn __static_init__titles_29() -> _titles_29_SyncCell<[i32; 4]> {
    _titles_29_SyncCell(unsafe {  [72, 79, 76, 75] 
    })
}

/// The static, initialised exactly once.
pub static _titles_29: std::sync::OnceLock<_titles_29_SyncCell<[i32; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _titles_29_get() -> &'static [i32; 4] {
    &_titles_29.get_or_init(|| unsafe { __static_init__titles_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _titles_29_get_mut() -> &'static mut [i32; 4] {
    let cell = _titles_29.get_or_init(|| unsafe { __static_init__titles_29() });
    &mut (*(cell as *const _titles_29_SyncCell<[i32; 4]> as *mut _titles_29_SyncCell<[i32; 4]>)).0
}
pub type anon_30 = u32;
pub const anon_30_NUM_OF_BUTTONS: anon_30 = 6;
pub unsafe fn __cpp2rust_init_globals() {}

/// `FUNCTION.H:449`'s renderer, routed onto the recorder. The shipped `fore`
/// is the colour index, an `unsigned`, not a scheme pointer. The call has no
/// varargs at this site; the translation passes an empty array.
pub unsafe fn Fancy_Text_Print_38(
    text: i32,
    x: u32,
    y: u32,
    fore: u32,
    back: u32,
    flag: u16,
    _varargs: Box<[c_char; 0]>,
) {
    crate::rec_fancy_text(text, x as i32, y as i32, fore as i32, back as i32, flag as i32);
}
