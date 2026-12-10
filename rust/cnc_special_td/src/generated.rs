use std::ffi::{c_char, c_void};
pub type SpecialClass_eHealthBarDisplayMode = u32;
pub const SpecialClass_eHealthBarDisplayMode_HB_DAMAGED: SpecialClass_eHealthBarDisplayMode = 0;
pub const SpecialClass_eHealthBarDisplayMode_HB_ALWAYS: SpecialClass_eHealthBarDisplayMode = 1;
pub const SpecialClass_eHealthBarDisplayMode_HB_SELECTED: SpecialClass_eHealthBarDisplayMode = 2;
pub type SpecialClass_eResourceBarDisplayMode = u32;
pub const SpecialClass_eResourceBarDisplayMode_RB_SELECTED: SpecialClass_eResourceBarDisplayMode =
    0;
pub const SpecialClass_eResourceBarDisplayMode_RB_ALWAYS: SpecialClass_eResourceBarDisplayMode = 1;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialClass {
    pub IsEasy: u32,
    pub IsDifficult: u32,
    pub IsSpeedBuild: u32,
    pub IsSeparate: u32,
    pub IsDefenderAdvantage: u32,
    pub IsNamed: u32,
    pub IsFromInstall: u32,
    pub IsCaptureTheFlag: u32,
    pub IsVisibleTarget: u32,
    pub IsJuvenile: u32,
    pub IsSmartDefense: u32,
    pub IsTreeTarget: u32,
    pub IsMCVDeploy: u32,
    pub IsVisceroids: u32,
    pub IsMonoEnabled: u32,
    pub IsInert: u32,
    pub IsShowPath: u32,
    pub IsThreePoint: u32,
    pub IsTGrowth: u32,
    pub IsTSpread: u32,
    pub IsTFast: u32,
    pub IsRoad: u32,
    pub IsScatter: u32,
    pub IsJurassic: u32,
    pub IsVariation: u32,
    pub IsGross: u32,
    pub IsScrollMod: u32,
    pub IsFromWChat: u32,
    pub IsEarlyWin: u32,
    pub HealthBarDisplayMode: SpecialClass_eHealthBarDisplayMode,
    pub ResourceBarDisplayMode: SpecialClass_eResourceBarDisplayMode,
    pub ModernBalance: u32,
    pub SaveLoadPadding: [u8; 124],
}
impl SpecialClass {
    pub unsafe fn Init(this: *mut Self) {
        (*this).IsScrollMod = (false as u32);
        (*this).IsGross = (false as u32);
        (*this).IsEasy = (false as u32);
        (*this).IsDifficult = (false as u32);
        (*this).IsSpeedBuild = (false as u32);
        (*this).IsDefenderAdvantage = (true as u32);
        (*this).IsVisibleTarget = (false as u32);
        (*this).IsVariation = (false as u32);
        (*this).IsJurassic = (false as u32);
        (*this).IsJuvenile = (false as u32);
        (*this).IsSmartDefense = (false as u32);
        (*this).IsTreeTarget = (false as u32);
        (*this).IsMCVDeploy = (false as u32);
        (*this).IsVisceroids = (false as u32);
        (*this).IsMonoEnabled = (false as u32);
        (*this).IsInert = (false as u32);
        (*this).IsShowPath = (false as u32);
        (*this).IsThreePoint = (false as u32);
        (*this).IsTGrowth = (true as u32);
        (*this).IsTSpread = (true as u32);
        (*this).IsTFast = (true as u32);
        (*this).IsRoad = (false as u32);
        (*this).IsScatter = (false as u32);
        (*this).IsCaptureTheFlag = (false as u32);
        (*this).IsNamed = (false as u32);
        (*this).IsFromInstall = (false as u32);
        (*this).IsSeparate = (false as u32);
        (*this).IsFromWChat = (false as u32);
        (*this).IsEarlyWin = (false as u32);
        (*this).HealthBarDisplayMode = SpecialClass_eHealthBarDisplayMode_HB_SELECTED;
        (*this).ResourceBarDisplayMode = SpecialClass_eResourceBarDisplayMode_RB_SELECTED;
        (*this).ModernBalance = (false as u32);
    }
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            SpecialClass {
                IsEasy: 0_u32,
                IsDifficult: 0_u32,
                IsSpeedBuild: 0_u32,
                IsSeparate: 0_u32,
                IsDefenderAdvantage: 0_u32,
                IsNamed: 0_u32,
                IsFromInstall: 0_u32,
                IsCaptureTheFlag: 0_u32,
                IsVisibleTarget: 0_u32,
                IsJuvenile: 0_u32,
                IsSmartDefense: 0_u32,
                IsTreeTarget: 0_u32,
                IsMCVDeploy: 0_u32,
                IsVisceroids: 0_u32,
                IsMonoEnabled: 0_u32,
                IsInert: 0_u32,
                IsShowPath: 0_u32,
                IsThreePoint: 0_u32,
                IsTGrowth: 0_u32,
                IsTSpread: 0_u32,
                IsTFast: 0_u32,
                IsRoad: 0_u32,
                IsScatter: 0_u32,
                IsJurassic: 0_u32,
                IsVariation: 0_u32,
                IsGross: 0_u32,
                IsScrollMod: 0_u32,
                IsFromWChat: 0_u32,
                IsEarlyWin: 0_u32,
                HealthBarDisplayMode: 0_u32,
                ResourceBarDisplayMode: 0_u32,
                ModernBalance: 0_u32,
                SaveLoadPadding: [0_u8; 124],
            }
        }
    }
}
pub type TextPrintType = u16;
pub const TextPrintType_TPF_6PT_GRAD: TextPrintType = 6;
pub const TextPrintType_TPF_NOSHADOW: TextPrintType = 16;
pub const TextPrintType_TPF_USE_GRAD_PAL: TextPrintType = 16384;
pub unsafe fn operator_bitor_0(mut a: TextPrintType, mut b: TextPrintType) -> TextPrintType {
    return (((a as i32) | (b as i32)) as TextPrintType);
}
pub type ColorType = u32;
pub const ColorType_TBLACK: ColorType = 0;
pub const ColorType_PURPLE: ColorType = 1;
pub const ColorType_CYAN: ColorType = 2;
pub const ColorType_GREEN: ColorType = 3;
pub const ColorType_LTGREEN: ColorType = 4;
pub const ColorType_YELLOW: ColorType = 5;
pub const ColorType_PINK: ColorType = 6;
pub const ColorType_BROWN: ColorType = 7;
pub const ColorType_RED: ColorType = 8;
pub const ColorType_LTCYAN: ColorType = 9;
pub const ColorType_LTBLUE: ColorType = 10;
pub const ColorType_BLUE: ColorType = 11;
pub const ColorType_BLACK: ColorType = 12;
pub const ColorType_GREY: ColorType = 13;
pub const ColorType_LTGREY: ColorType = 14;
pub const ColorType_WHITE: ColorType = 15;
pub const ColorType_COLOR_PADDING: ColorType = 4096;
pub type MouseType = c_char;
pub const MouseType_MOUSE_NORMAL: MouseType = 0;
pub type GameEnum = u8;
pub const GameEnum_GAME_NORMAL: GameEnum = 0;
pub const GameEnum_GAME_MODEM: GameEnum = 1;
pub const GameEnum_GAME_NULL_MODEM: GameEnum = 2;
pub const GameEnum_GAME_IPX: GameEnum = 3;
pub const GameEnum_GAME_INTERNET: GameEnum = 4;
pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 5;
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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SurfaceMonitorClass {
    pub SurfacesRestored: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicBufferClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DisplayClass {}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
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
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        (*this).Flags = flags;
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
pub unsafe fn Add(this: *mut Self, list: *mut GadgetClass) -> *mut GadgetClass {
        (unsafe {
            let _this_kind: i32 = ((*this).CNC_Kind as i32);
            let _this_id: i32 = ((*this).CNC_ID as i32);
            let _this_x: i32 = (*this).X;
            let _this_y: i32 = (*this).Y;
            let _this_w: i32 = (*this).Width;
            let _this_h: i32 = (*this).Height;
            let _list_kind: i32 = ((*list).CNC_Kind as i32);
            let _list_id: i32 = ((*list).CNC_ID as i32);
            let _list_x: i32 = (*list).X;
            let _list_y: i32 = (*list).Y;
            let _list_w: i32 = (*list).Width;
            let _list_h: i32 = (*list).Height;
            crate::rec_add(
                _this_kind, _this_id, _this_x, _this_y, _this_w, _this_h, _list_kind, _list_id,
                _list_x, _list_y, _list_w, _list_h,
            )
        });
        let mut ptr: *mut GadgetClass = (*list).Next;
        (*list).Next = this;
        (*this).Prev = (list);
        (*this).Next = ptr;
        if !(ptr).is_null() {
            (*ptr).Prev = this;
        }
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
            let mut redrew: i32 = if (*gadget).CNC_Kind == 5 {
            CheckBoxClass::Draw_Me(gadget as *mut CheckBoxClass, forced as i32)
        } else {
            GadgetClass::Draw_Me(&mut *gadget, forced as i32)
        };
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
unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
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
    Peer: *mut GadgetClass,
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
        GadgetClass::construct_1(this as *mut ControlClass as *mut GadgetClass,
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
    Peer: *mut GadgetClass,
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
        (unsafe { crate::rec_toggle(((*this).CNC_ID as i32), 1) });
        (unsafe { GadgetClass::Flag_To_Redraw(this as *mut GadgetClass) });
    }
pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = (false as u32);
        (unsafe { crate::rec_toggle(((*this).CNC_ID as i32), 0) });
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
    Peer: *mut GadgetClass,
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
    IsBlackBorder: u32,
    String: *const c_char,
    PrintFlags: TextPrintType,
}
impl TextButtonClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut text: i32,
        mut style: TextPrintType,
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
                (*this).Height = (((*crate::font_height())
                    + (*crate::font_y_spacing()))
                    + (2));
            }
        }
        (*this).CNC_Kind = 3_u32;
    }
pub unsafe fn Set_Text_3(this: *mut Self, mut text: *const c_char, mut resize: bool) {
        (*this).String = text;
        (unsafe { GadgetClass::Flag_To_Redraw(this as *mut GadgetClass) });
        if (resize) && (!((*this).String).is_null()) {
            (*this).Width = ((unsafe { crate::string_pixel_width((*this).String) }) + (8));
            (*this).Height = (((*crate::font_height())
                + (*crate::font_y_spacing()))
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
pub struct CheckBoxClass {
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
    Peer: *mut GadgetClass,
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
}
impl CheckBoxClass {
    pub unsafe fn construct(this: *mut Self, mut id: u32, mut x: i32, mut y: i32) {
        ToggleClass::construct(this as *mut CheckBoxClass as *mut ToggleClass,
            id, x, y, 7_i32, 7_i32);
        (*this).CNC_Kind = 5_u32;
        (unsafe {
            let _id: i32 = ((*this).CNC_ID as i32);
            let _x: i32 = (*this).X;
            let _y: i32 = (*this).Y;
            let _w: i32 = (*this).Width;
            let _h: i32 = (*this).Height;
            crate::rec_check_box(_id, _x, _y, _w, _h)
        });
    }
}
pub type EventClass_EventType = u8;
pub const EventClass_EventType_EMPTY: EventClass_EventType = 0;
pub const EventClass_EventType_SPECIAL: EventClass_EventType = 19;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventClass {
    pub Type: EventClass_EventType,
    pub Frame: u32,
    pub ID: u32,
    pub MPlayerID: u8,
    pub OptionsData: SpecialClass,
}
impl EventClass {
    pub unsafe fn construct_1(this: *mut Self, mut data: SpecialClass) {
        (&raw mut (*this).Type).write(0_u8);
        (&raw mut (*this).Frame).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).MPlayerID).write(0_u8);
        (&raw mut (*this).OptionsData).write(<SpecialClass>::default());
        (*this).Type = EventClass_EventType_SPECIAL;
        (*this).Frame = 0_u32;
        (*this).ID = 0_u32;
        (*this).MPlayerID = 0_u8;
        (*this).OptionsData = data;
    }
}
impl Default for EventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OutListClass {}

impl OutListClass {
    pub unsafe fn Add(this: *mut Self, event: *const EventClass) {
        (unsafe {
            crate::rec_event(
                ((&(*event).OptionsData as *const SpecialClass) as *const c_void),
            )
        });
    }
}
pub unsafe fn Special_Dialog_21() {
    let mut oldspecial: SpecialClass = (*crate::special());
    let mut buttons: *mut GadgetClass = std::ptr::null_mut();
    let mut ok: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut ok, 
            200_u32,
            37,
            (unsafe { operator_bitor_0(TextPrintType_TPF_6PT_GRAD, TextPrintType_TPF_NOSHADOW,) }),
            ((((320) - (236)) / (2)) + (5)),
            (((((200) - (162)) / (2)) + (162)) - (15)),
            -1_i32,
            -1_i32,
            (false as i32)
        );
    let mut cancel: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut cancel, 
            201_u32,
            27,
            (unsafe { operator_bitor_0(TextPrintType_TPF_6PT_GRAD, TextPrintType_TPF_NOSHADOW,) }),
            (((((320) - (236)) / (2)) + (236)) - (50)),
            (((((200) - (162)) / (2)) + (162)) - (15)),
            -1_i32,
            -1_i32,
            (false as i32)
        );
    buttons = (&mut ok as *mut TextButtonClass as *mut GadgetClass);
    (unsafe { GadgetClass::Add(&raw mut cancel as *mut GadgetClass, &mut (*buttons)) });
    let mut index: i32 = 0_i32;
    index = 0;
    'loop_: while ((index as usize)
        < ((::std::mem::size_of::<[anon_22; 10]>() as usize)
            .wrapping_div((::std::mem::size_of::<anon_22>() as usize))))
    {
        'for_body: {
            (*_options_23_get_mut())[(index) as usize]
                .Button = {
                let __p: *mut CheckBoxClass = crate::checkbox_storage(index);
                CheckBoxClass::construct(
                    __p,
                    (((100) + (index)) as u32),
                    ((((320) - (236)) / (2)) + (7)),
                    (((((200) - (162)) / (2)) + (20)) + ((index) * (10))),
                );
                __p
            };
            if !((*_options_23_get_mut())[(index) as usize]
                .Button)
                .is_null()
            {
                (unsafe {
                    GadgetClass::Add(
                        &raw mut (*(*_options_23_get_mut())[(index) as usize].Button) as *mut GadgetClass,
                        buttons,
                    )
                });
                let mut value: bool = false;
                'switch: {
                    match {
                        (*_options_23_get_mut())
                            [(index) as usize]
                            .Description
                    } {
                        __v if __v == 676 => {
                            value = ((*crate::special())
                                .IsSeparate
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 654 => {
                            value = ((*crate::special())
                                .IsNamed
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 653 => {
                            value = ((*crate::special())
                                .IsDefenderAdvantage
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 601 => {
                            value = ((*crate::special())
                                .IsVisibleTarget
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 602 => {
                            value = ((*crate::special())
                                .IsTreeTarget
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 603 => {
                            value = ((*crate::special())
                                .IsMCVDeploy
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 604 => {
                            value = ((*crate::special())
                                .IsSmartDefense
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 606 => {
                            value = ((*crate::special())
                                .IsThreePoint
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 607 => {
                            value = ((*crate::special())
                                .IsTGrowth
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 608 => {
                            value = ((*crate::special())
                                .IsTSpread
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 678 => {
                            value = ((*crate::special())
                                .IsTFast
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 609 => {
                            value = ((*crate::special())
                                .IsRoad
                                != 0);
                            break 'switch;
                        }
                        __v if __v == 610 => {
                            value = ((*crate::special())
                                .IsScatter
                                != 0);
                            break 'switch;
                        }
                        _ => {}
                    }
                };
                (*_options_23_get_mut())[(index) as usize]
                    .Setting = (value as i32);
                if value {
                    (unsafe {
                        ToggleClass::Turn_On(
                            &raw mut (*(*_options_23_get_mut())[(index) as usize].Button) as *mut ToggleClass,
                        )
                    });
                } else {
                    (unsafe {
                        ToggleClass::Turn_Off(
                            &raw mut (*(*_options_23_get_mut())[(index) as usize].Button) as *mut ToggleClass,
                        )
                    });
                }
            }
        }
        index.postfix_inc();
    }
    (unsafe {
        DisplayClass::Override_Mouse_Shape(
            &raw mut (*crate::map()),
            MouseType_MOUSE_NORMAL,
            false,
        )
    });
    (unsafe {
        crate::rec_set_logic_page(&mut (*crate::seen_buff()))
    });
    let mut recalc: bool = true;
    let mut display: bool = true;
    let mut process: bool = true;
    'loop_: while process {
        if ((*crate::all_surfaces()).SurfacesRestored != 0) {
            (*crate::all_surfaces()).SurfacesRestored = 0;
            display = true;
        }
        if (((*crate::game_to_play()) as i32)
            == (GameEnum_GAME_NORMAL as i32))
        {
            (unsafe { crate::rec_call_back() });
        } else {
            if (unsafe { crate::rec_main_loop() }) {
                process = false;
            }
        }
        if display {
            display = false;
            (unsafe { crate::rec_hide_mouse() });
            (unsafe { crate::rec_dialog_box((((320) - (236)) / (2)), (((200) - (162)) / (2)), 236, 162) });
            (unsafe {
                crate::rec_caption(600, (((320) - (236)) / (2)), (((200) - (162)) / (2)), 236)
            });
            index = 0;
            'loop__2: while ((index as usize)
                < ((::std::mem::size_of::<[anon_22; 10]>() as usize)
                    .wrapping_div((::std::mem::size_of::<anon_22>() as usize))))
            {
                'for_body: {
                    (unsafe {
                        let _text: i32 =
                            (*_options_23_get_mut())
                                [(index) as usize]
                                .Description;
                        let _x: u32 =
                            ((((*(*_options_23_get_mut())
                                [(index) as usize]
                                .Button)
                                .X)
                                + (10)) as u32);
                        let _y: u32 =
                            ((*(*_options_23_get_mut())
                                [(index) as usize]
                                .Button)
                                .Y as u32);
                        crate::rec_print(
                            _text,
                            _x,
                            _y,
                            3_u32,
                            (ColorType_TBLACK as u32),
                            (unsafe {
                                let _a: TextPrintType = (unsafe {
                                    operator_bitor_0(
                                        TextPrintType_TPF_6PT_GRAD,
                                        TextPrintType_TPF_USE_GRAD_PAL,
                                    )
                                });
                                operator_bitor_0(_a, TextPrintType_TPF_NOSHADOW)
                            }),
                        )
                    });
                }
                index.postfix_inc();
            }
            (unsafe { GadgetClass::Draw_All(&raw mut (*buttons), true) });
            (unsafe { crate::rec_show_mouse() });
        }
        let mut input: i32 = (unsafe { GadgetClass::Input(&raw mut (*buttons)) });
        'switch: {
            match { input } {
                __v if __v == 4123 || __v == ((200) | (32768)) => {
                    process = false;
                    index = 0;
                    'loop__3: while ((index as usize)
                        < ((::std::mem::size_of::<[anon_22; 10]>() as usize)
                            .wrapping_div((::std::mem::size_of::<anon_22>() as usize))))
                    {
                        'for_body: {
                            'switch_2: {
                                match {
                                    (*_options_23_get_mut())
                                        [(index) as usize]
                                        .Description
                                } {
                                    __v if __v == 676 => {
                                        oldspecial.IsSeparate = ((*_options_23_get_mut())[(index) as usize]
                                            .Setting
                                            as u32);
                                        break 'switch_2;
                                    }
                                    __v if __v == 654 => {
                                        oldspecial.IsNamed = ((*_options_23_get_mut())[(index) as usize]
                                            .Setting
                                            as u32);
                                        break 'switch_2;
                                    }
                                    __v if __v == 653 => {
                                        oldspecial.IsDefenderAdvantage =
                                            ((*_options_23_get_mut())[(index) as usize]
                                                .Setting
                                                as u32);
                                        break 'switch_2;
                                    }
                                    __v if __v == 601 => {
                                        oldspecial.IsVisibleTarget =
                                            ((*_options_23_get_mut())[(index) as usize]
                                                .Setting
                                                as u32);
                                        break 'switch_2;
                                    }
                                    __v if __v == 602 => {
                                        oldspecial.IsTreeTarget = ((*_options_23_get_mut())[(index) as usize]
                                            .Setting
                                            as u32);
                                        break 'switch_2;
                                    }
                                    __v if __v == 603 => {
                                        oldspecial.IsMCVDeploy = ((*_options_23_get_mut())[(index) as usize]
                                            .Setting
                                            as u32);
                                        break 'switch_2;
                                    }
                                    __v if __v == 604 => {
                                        oldspecial.IsSmartDefense =
                                            ((*_options_23_get_mut())[(index) as usize]
                                                .Setting
                                                as u32);
                                        break 'switch_2;
                                    }
                                    __v if __v == 606 => {
                                        oldspecial.IsThreePoint = ((*_options_23_get_mut())[(index) as usize]
                                            .Setting
                                            as u32);
                                        break 'switch_2;
                                    }
                                    __v if __v == 607 => {
                                        oldspecial.IsTGrowth = ((*_options_23_get_mut())[(index) as usize]
                                            .Setting
                                            as u32);
                                        break 'switch_2;
                                    }
                                    __v if __v == 608 => {
                                        oldspecial.IsTSpread = ((*_options_23_get_mut())[(index) as usize]
                                            .Setting
                                            as u32);
                                        break 'switch_2;
                                    }
                                    __v if __v == 678 => {
                                        oldspecial.IsTFast = ((*_options_23_get_mut())[(index) as usize]
                                            .Setting
                                            as u32);
                                        break 'switch_2;
                                    }
                                    __v if __v == 609 => {
                                        oldspecial.IsRoad = ((*_options_23_get_mut())[(index) as usize]
                                            .Setting
                                            as u32);
                                        break 'switch_2;
                                    }
                                    __v if __v == 610 => {
                                        oldspecial.IsScatter = ((*_options_23_get_mut())[(index) as usize]
                                            .Setting
                                            as u32);
                                        break 'switch_2;
                                    }
                                    _ => {}
                                }
                            };
                        }
                        index.postfix_inc();
                    }
                    (unsafe {
                        let mut _event: EventClass = std::mem::zeroed();
                        EventClass::construct_1(&raw mut _event, oldspecial);
                        OutListClass::Add(
                            &raw mut (*crate::out_list()),
                            &mut _event,
                        )
                    });
                    break 'switch;
                }
                __v if __v == ((201) | (32768)) => {
                    process = false;
                    break 'switch;
                }
                __v if __v == 0 => {
                    break 'switch;
                }
                _ => {
                    index = (((input) & (!32768)) - (100));
                    if (((index as u32) as usize)
                        < ((::std::mem::size_of::<[anon_22; 10]>() as usize)
                            .wrapping_div((::std::mem::size_of::<anon_22>() as usize))))
                    {
                        (*_options_23_get_mut())
                            [(index) as usize]
                            .Setting =
                            ((((*_options_23_get_mut())
                                [(index) as usize]
                                .Setting)
                                == (false as i32)) as i32);
                        if ((*_options_23_get_mut())
                            [(index) as usize]
                            .Setting
                            != 0)
                        {
                            (unsafe {
                                ToggleClass::Turn_On(
                                    &raw mut (*(*_options_23_get_mut())[(index) as usize].Button) as *mut ToggleClass,
                                )
                            });
                        } else {
                            (unsafe {
                                ToggleClass::Turn_Off(
                                    &raw mut (*(*_options_23_get_mut())[(index) as usize].Button) as *mut ToggleClass,
                                )
                            });
                        }
                    }
                    break 'switch;
                }
            }
        };
    }
    (unsafe {
        DisplayClass::Revert_Mouse_Shape(
            &raw mut (*crate::map()),
        )
    });
    (unsafe {
        GraphicBufferClass::Clear(
            &raw mut (*crate::hidden_page()),
        )
    });
    (unsafe {
        DisplayClass::Flag_To_Redraw(
            &raw mut (*crate::map()),
            true,
        )
    });
    (unsafe {
        DisplayClass::Render(&raw mut (*crate::map()))
    });
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_22 {
    pub Description: i32,
    pub Setting: i32,
    pub Button: *mut CheckBoxClass,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _options_23_SyncCell<T>(T);
impl<T> std::ops::Deref for _options_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _options_23_SyncCell<T> {}
unsafe impl<T> Send for _options_23_SyncCell<T> {}

unsafe fn __static_init__options_23() -> _options_23_SyncCell<[anon_22; 10]> {
    _options_23_SyncCell(unsafe { 
    [
        anon_22 {
            Description: 676,
            Setting: 0,
            Button: std::ptr::null_mut(),
        },
        anon_22 {
            Description: 601,
            Setting: 0,
            Button: std::ptr::null_mut(),
        },
        anon_22 {
            Description: 602,
            Setting: 0,
            Button: std::ptr::null_mut(),
        },
        anon_22 {
            Description: 603,
            Setting: 0,
            Button: std::ptr::null_mut(),
        },
        anon_22 {
            Description: 604,
            Setting: 0,
            Button: std::ptr::null_mut(),
        },
        anon_22 {
            Description: 606,
            Setting: 0,
            Button: std::ptr::null_mut(),
        },
        anon_22 {
            Description: 678,
            Setting: 0,
            Button: std::ptr::null_mut(),
        },
        anon_22 {
            Description: 609,
            Setting: 0,
            Button: std::ptr::null_mut(),
        },
        anon_22 {
            Description: 610,
            Setting: 0,
            Button: std::ptr::null_mut(),
        },
        anon_22 {
            Description: 654,
            Setting: 0,
            Button: std::ptr::null_mut(),
        },
    ]

    })
}

/// The static, initialised exactly once.
pub static _options_23: std::sync::OnceLock<_options_23_SyncCell<[anon_22; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _options_23_get() -> &'static [anon_22; 10] {
    &_options_23.get_or_init(|| unsafe { __static_init__options_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _options_23_get_mut() -> &'static mut [anon_22; 10] {
    let cell = _options_23.get_or_init(|| unsafe { __static_init__options_23() });
    &mut (*(cell as *const _options_23_SyncCell<[anon_22; 10]> as *mut _options_23_SyncCell<[anon_22; 10]>)).0
}
pub unsafe fn __cpp2rust_init_globals() {}

/* `CHECKBOX.CPP:58-67`, body verbatim over the flattened base layout. */
impl CheckBoxClass {
    pub unsafe fn Draw_Me(this: *mut Self, forced: i32) -> i32 {
        if (*(this as *mut GadgetClass)).Draw_Me(forced) != 0 {
            crate::rec_hide_mouse();
            crate::rec_box(
                (*this).X,
                (*this).Y,
                (*this).Width,
                (*this).Height,
                BoxStyleEnum_BOXSTYLE_GREEN_DOWN as i32,
                0,
            );
            crate::rec_fill(
                (*this).X + 1,
                (*this).Y + 1,
                (*this).X + (*this).Width - 2,
                (*this).Y + (*this).Height - 2,
                13,
            );
            if (*this).IsOn != 0 {
                crate::rec_line(
                    (*this).X + 1,
                    (*this).Y + 1,
                    (*this).X + (*this).Width - 2,
                    (*this).Y + (*this).Height - 2,
                    12,
                );
                crate::rec_line(
                    (*this).X + (*this).Width - 2,
                    (*this).Y + 1,
                    (*this).X + 1,
                    (*this).Y + (*this).Height - 2,
                    12,
                );
            }
            crate::rec_show_mouse();
            return 1;
        }
        0
    }
}
