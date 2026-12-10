use std::ffi::{c_char, c_void};
pub type anon_0 = u32;
pub const anon_0_GAME_NORMAL: anon_0 = 0;
pub const anon_0_GAME_MODEM: anon_0 = 1;
pub const anon_0_GAME_NULL_MODEM: anon_0 = 2;
pub const anon_0_GAME_IPX: anon_0 = 3;
pub const anon_0_GAME_INTERNET: anon_0 = 4;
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
pub type OptionControlType = i32;
pub const OptionControlType_OPTION_NONE: OptionControlType = -1;
pub const OptionControlType_OPTION_DIALOG: OptionControlType = 0;
pub const OptionControlType_OPTION_CONTROLS: OptionControlType = 2;
pub const OptionControlType_OPTION_DELETE: OptionControlType = 4;
pub const OptionControlType_OPTION_SERIAL: OptionControlType = 6;
pub const OptionControlType_OPTION_PHONE: OptionControlType = 8;
pub const OptionControlType_OPTION_VISUAL: OptionControlType = 10;
pub const OptionControlType_OPTION_NETWORK: OptionControlType = 12;
pub const OptionControlType_OPTION_JOIN_NETWORK: OptionControlType = 14;
pub const OptionControlType_OPTION_SOUND: OptionControlType = 16;
pub unsafe fn MAX_1(mut a: i32, mut b: i32) -> i32 {
    return if ((b) < (a)) { b } else { a };
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNC_GOptions_Button {
    pub id: i32,
    pub text: i32,
    pub style: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNC_GOptions_AddTail {
    pub this_kind: i32,
    pub this_id: i32,
    pub this_x: i32,
    pub this_y: i32,
    pub this_w: i32,
    pub this_h: i32,
    pub list_kind: i32,
    pub list_id: i32,
    pub list_x: i32,
    pub list_y: i32,
    pub list_w: i32,
    pub list_h: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNC_GOptions_Visit {
    pub kind: i32,
    pub id: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub redrew: i32,
    pub repaint: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNC_GOptions_ShapeCall {
    pub frame: i32,
    pub x: i32,
    pub y: i32,
    pub window: i32,
    pub flags: i32,
    pub shape_is_options: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNC_GOptions_Record {
    pub SetLogicPageCalls: i32,
    pub SetWindowCalls: i32,
    pub WinID: i32,
    pub WinX: i32,
    pub WinY: i32,
    pub WinW: i32,
    pub WinH: i32,
    pub CallBacks: i32,
    pub MainLoopCalls: i32,
    pub MainLoopLast: i32,
    pub KeyboardClearCalls: i32,
    pub FancyCalls: i32,
    pub FancyText: i32,
    pub FancyX: i32,
    pub FancyY: i32,
    pub FancyFore: i32,
    pub FancyBack: i32,
    pub FancyFlag: i32,
    pub FancyVersionCalls: i32,
    pub FancyVersionX: i32,
    pub FancyVersionY: i32,
    pub FancyVersionFore: i32,
    pub FancyVersionBack: i32,
    pub FancyVersionFlag: i32,
    pub FancyVersionScenIsSet: i32,
    pub FancyVersionNumber: i32,
    pub FancyVersionTextIsSet: i32,
    pub HiddenClearCalls: i32,
    pub MapRedrawCalls: i32,
    pub MapRedrawLast: i32,
    pub MapRenderCalls: i32,
    pub WindowBoxCalls: i32,
    pub WindowBoxWindow: i32,
    pub WindowBoxStyle: i32,
    pub ShapeCalls: i32,
    pub Shapes: [CNC_GOptions_ShapeCall; 4],
    pub DrawLineCalls: i32,
    pub DrawLineX0: i32,
    pub DrawLineY0: i32,
    pub DrawLineX1: i32,
    pub DrawLineY1: i32,
    pub DrawLineColor: i32,
    pub MixRetrieveCalls: i32,
    pub MixLastIsOptions: i32,
    pub HideMouseCalls: i32,
    pub ShowMouseCalls: i32,
    pub HiliteTabCalls: i32,
    pub HiliteTabID: i32,
    pub ButtonCreations: i32,
    pub Buttons: [CNC_GOptions_Button; 8],
    pub AddTailCalls: i32,
    pub AddTail: [CNC_GOptions_AddTail; 16],
    pub DrawAllCalls: i32,
    pub DrawAllForced: [i32; 8],
    pub VisitCalls: i32,
    pub Visits: [CNC_GOptions_Visit; 32],
    pub InputCalls: i32,
    pub InputKeys: [i32; 16],
    pub TurnOnCalls: i32,
    pub TurnOnIDs: [i32; 16],
    pub TurnOffCalls: i32,
    pub TurnOffIDs: [i32; 16],
    pub DeleteListCalls: i32,
    pub DeleteListCount: i32,
    pub DeleteListKinds: [i32; 16],
    pub DeleteListIDs: [i32; 16],
    pub LoadProcessCalls: i32,
    pub LoadModes: [i32; 8],
    pub LoadResults: [i32; 8],
    pub GameControlsCalls: i32,
    pub RestateCalls: i32,
    pub RestateScenIsSet: i32,
    pub RestateText1: i32,
    pub RestateText2: i32,
    pub SprintfCalls: i32,
    pub SprintfArgIsBrief: i32,
    pub FileAvailableCalls: i32,
    pub FileCheckIsBriefVQA: i32,
    pub FileAvailableResult: i32,
    pub PlayMovieCalls: i32,
    pub PlayMovieWhich: [i32; 4],
    pub MemsetCalls: i32,
    pub MemsetVals: [i32; 4],
    pub MemsetNs: [i32; 4],
    pub SetPaletteCalls: i32,
    pub ThemeSongCalls: i32,
    pub ThemeSongLast: i32,
    pub SurrenderCalls: i32,
    pub MessageBoxCalls: i32,
    pub MBArgs0: i32,
    pub MBArgs1: i32,
    pub MBArgs2: i32,
    pub MBArgs3: i32,
    pub ConfirmationCalls: i32,
    pub ConfirmationArg: i32,
    pub QueueExitCalls: i32,
    pub OutListAddCalls: i32,
    pub OutListKinds: [i32; 8],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Keyboard {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MapClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ThemeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AllSurfacesClass {
    pub SurfacesRestored: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MixFileClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCFileClass {
    pub CNC_Name: *mut c_char,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TabClass {}
pub type EventClass_EventType = u32;
pub const EventClass_EventType_EMPTY: EventClass_EventType = 0;
pub const EventClass_EventType_ALLY: EventClass_EventType = 1;
pub const EventClass_EventType_MEGAMISSION: EventClass_EventType = 2;
pub const EventClass_EventType_IDLE: EventClass_EventType = 3;
pub const EventClass_EventType_SCATTER: EventClass_EventType = 4;
pub const EventClass_EventType_DESTRUCT: EventClass_EventType = 5;
pub const EventClass_EventType_DEPLOY: EventClass_EventType = 6;
pub const EventClass_EventType_PLACE: EventClass_EventType = 7;
pub const EventClass_EventType_OPTIONS: EventClass_EventType = 8;
pub const EventClass_EventType_GAMESPEED: EventClass_EventType = 9;
pub const EventClass_EventType_PRODUCE: EventClass_EventType = 10;
pub const EventClass_EventType_SUSPEND: EventClass_EventType = 11;
pub const EventClass_EventType_ABANDON: EventClass_EventType = 12;
pub const EventClass_EventType_PRIMARY: EventClass_EventType = 13;
pub const EventClass_EventType_SPECIAL_PLACE: EventClass_EventType = 14;
pub const EventClass_EventType_EXIT: EventClass_EventType = 15;
pub const EventClass_EventType_ANIMATION: EventClass_EventType = 16;
pub const EventClass_EventType_REPAIR: EventClass_EventType = 17;
pub const EventClass_EventType_SELL: EventClass_EventType = 18;
pub const EventClass_EventType_SELLCELL: EventClass_EventType = 19;
pub const EventClass_EventType_SPECIAL: EventClass_EventType = 20;
pub const EventClass_EventType_FRAMESYNC: EventClass_EventType = 21;
pub const EventClass_EventType_MESSAGE: EventClass_EventType = 22;
pub const EventClass_EventType_RESPONSE_TIME: EventClass_EventType = 23;
pub const EventClass_EventType_FRAMEINFO: EventClass_EventType = 24;
pub const EventClass_EventType_SAVEGAME: EventClass_EventType = 25;
pub const EventClass_EventType_ARCHIVE: EventClass_EventType = 26;
pub const EventClass_EventType_ADDPLAYER: EventClass_EventType = 27;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventClass {
    pub Type: i32,
}
impl EventClass {
    pub unsafe fn construct(this: *mut Self, mut type_: EventClass_EventType) {
        (&raw mut (*this).Type).write(0_i32);
        (*this).Type = (type_ as i32);
    }
}
impl Default for EventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventClass = std::mem::zeroed();
                EventClass::construct(&raw mut __v, EventClass_EventType_EMPTY);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct EventListClass {}
pub type LoadOptionsClass_OperationModeEnum = u32;
pub const LoadOptionsClass_OperationModeEnum_NONE: LoadOptionsClass_OperationModeEnum = 0;
pub const LoadOptionsClass_OperationModeEnum_LOAD: LoadOptionsClass_OperationModeEnum = 1;
pub const LoadOptionsClass_OperationModeEnum_SAVE: LoadOptionsClass_OperationModeEnum = 2;
pub const LoadOptionsClass_OperationModeEnum_WWDELETE: LoadOptionsClass_OperationModeEnum = 3;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct LoadOptionsClass {
    pub Mode: i32,
}
impl LoadOptionsClass {
    pub unsafe fn construct(this: *mut Self, mut style: LoadOptionsClass_OperationModeEnum) {
        (&raw mut (*this).Mode).write(0_i32);
        (*this).Mode = (style as i32);
    }
}
impl Default for LoadOptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LoadOptionsClass = std::mem::zeroed();
                LoadOptionsClass::construct(&raw mut __v, LoadOptionsClass_OperationModeEnum_NONE);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GameControlsClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCMessageBox {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ConfirmationClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OptionsClass {}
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
pub unsafe fn Get_Prev(this: *const Self) -> *mut GadgetClass {
        return (*this).Prev;
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = (true as u32);
    }
pub unsafe fn Clear_Focus(this: *mut Self) {}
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
            let mut redrew: i32 = (unsafe { (*gadget).Draw_Me((forced as i32)) });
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
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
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
pub unsafe fn Delete_List(this: *mut Self) {
        let mut g: *mut GadgetClass = this;
        'loop_: while !(unsafe { GadgetClass::Get_Prev(&raw const (*(g).cast_const())) }).is_null()
        {
            g = (unsafe { GadgetClass::Get_Prev(&raw const (*(g).cast_const())) });
        }
        let mut kinds: [i32; 16] = [0_i32; 16];
        let mut ids: [i32; 16] = [0_i32; 16];
        let mut count: i32 = 0;
        let mut walker: *mut GadgetClass = g;
        'loop_: while !(walker).is_null() {
            if ((count) < (16)) {
                kinds[(count) as usize] = ((*walker).CNC_Kind as i32);
                ids[(count) as usize] = ((*walker).CNC_ID as i32);
            }
            count.postfix_inc();
            walker = (unsafe { GadgetClass::Get_Next(&raw const (*(walker).cast_const())) });
        }
        (unsafe { crate::rec_delete_list(kinds.as_mut_ptr(), ids.as_mut_ptr(), count) });
        'loop_: while !(g).is_null() {
            let mut temp: *mut GadgetClass = g;
            g = (unsafe { GadgetClass::Get_Next(&raw const (*(g).cast_const())) });
            {
                let _ = temp;
            };
        }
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
        GadgetClass::construct_1(this as *mut ControlClass as *mut GadgetClass,
            x, y, w, h, flags, sticky);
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
        ControlClass::construct(this as *mut ToggleClass as *mut ControlClass,
            id, x, y, w, h, 5_u32, 1_i32);
        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));
        (*this).CNC_Kind = 2_u32;
    }
pub unsafe fn Turn_On(this: *mut Self) {
        (*this).IsOn = (true as u32);
        (unsafe { crate::rec_turn_on(((*this).CNC_ID as i32)) });
        (unsafe { GadgetClass::Flag_To_Redraw(this as *mut ToggleClass as *mut GadgetClass) });
    }
pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = (false as u32);
        (unsafe { crate::rec_turn_off(((*this).CNC_ID as i32)) });
        (unsafe { GadgetClass::Flag_To_Redraw(this as *mut ToggleClass as *mut GadgetClass) });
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
        ToggleClass::construct(this as *mut TextButtonClass as *mut ToggleClass,
            id, x, y, w, h);
        (&raw mut (*this).String).write(std::ptr::null());
        (&raw mut (*this).PrintFlags).write(0_u32);
        (&raw mut (*this).IsBlackBorder).write(0_u32);
        (*this).PrintFlags = (style as u32);
        (*this).IsBlackBorder = (blackborder as u32);
        (unsafe { TextButtonClass::Set_Text(this, text, false) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((w) == (-1_i32)) {
                (*this).Width = ((unsafe { crate::string_pixel_width((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height =
                    (((*crate::font_height())
                        + (*crate::font_spacing()))
                        + (2));
            }
        }
        (*this).CNC_Kind = 3_u32;
        (unsafe {
            let _w: i32 = (*this).Width;
            let _h: i32 = (*this).Height;
            crate::rec_button((id as i32), text, (style as i32), x, y, _w, _h)
        });
    }
pub unsafe fn Set_Text(this: *mut Self, mut text: i32, mut resize: bool) {
        if ((text) != (-1_i32)) {
            (*this).String = (unsafe { crate::text_string(text) });
            (unsafe { GadgetClass::Flag_To_Redraw(this as *mut TextButtonClass as *mut GadgetClass) });
            if (resize) && (!((*this).String).is_null()) {
                (*this).Width = ((unsafe { crate::string_pixel_width((*this).String) }) + (8));
                (*this).Height =
                    (((*crate::font_height())
                        + (*crate::font_spacing()))
                        + (2));
            }
        }
    }
}

pub type GameOptionsClass_GameOptionsButtonEnum = u32;
pub const GameOptionsClass_GameOptionsButtonEnum_BUTTON_LOAD:
    GameOptionsClass_GameOptionsButtonEnum = 1;
pub const GameOptionsClass_GameOptionsButtonEnum_BUTTON_SAVE:
    GameOptionsClass_GameOptionsButtonEnum = 2;
pub const GameOptionsClass_GameOptionsButtonEnum_BUTTON_DELETE:
    GameOptionsClass_GameOptionsButtonEnum = 3;
pub const GameOptionsClass_GameOptionsButtonEnum_BUTTON_GAME:
    GameOptionsClass_GameOptionsButtonEnum = 4;
pub const GameOptionsClass_GameOptionsButtonEnum_BUTTON_QUIT:
    GameOptionsClass_GameOptionsButtonEnum = 5;
pub const GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESUME:
    GameOptionsClass_GameOptionsButtonEnum = 6;
pub const GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESTATE:
    GameOptionsClass_GameOptionsButtonEnum = 7;
pub const GameOptionsClass_GameOptionsButtonEnum_BUTTON_COUNT:
    GameOptionsClass_GameOptionsButtonEnum = 8;
pub type GameOptionsClass_GameOptionsEnum = u32;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GameOptionsClass {
    pub OptionWidth: i32,
    pub OptionHeight: i32,
    pub OptionX: i32,
    pub OptionY: i32,
    pub ButtonWidth: i32,
    pub OButtonHeight: i32,
    pub CaptionYPos: i32,
    pub ButtonY: i32,
    pub Border1Len: i32,
    pub Border2Len: i32,
    pub ButtonResumeY: i32,
}
impl Default for GameOptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GameOptionsClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
impl GameOptionsClass {
pub unsafe fn Adjust_Variables_For_Resolution(this: *mut Self) {
        let mut factor: i32 = if ((unsafe {
            crate::seen_width(
                &raw mut (*crate::seen_buff()),
            )
        }) == (320))
        {
            1
        } else {
            2
        };
        (*this).OptionWidth = (((216) + (8)) * (factor));
        (*this).OptionHeight = ((100) * (factor));
        (*this).OptionX = (((unsafe {
            crate::seen_width(
                &raw mut (*crate::seen_buff()),
            )
        }) - ((*this).OptionWidth))
            / (2));
        (*this).OptionY = (((unsafe {
            crate::seen_height(
                &raw mut (*crate::seen_buff()),
            )
        }) - ((*this).OptionHeight))
            / (2));
        (*this).ButtonWidth = ((130) * (factor));
        (*this).OButtonHeight = ((9) * (factor));
        (*this).CaptionYPos = ((5) * (factor));
        (*this).ButtonY = ((21) * (factor));
        (*this).Border1Len = ((72) * (factor));
        (*this).Border2Len = ((16) * (factor));
        (*this).ButtonResumeY = (((*this).OptionHeight) - ((15) * (factor)));
    }
pub unsafe fn Process(this: *mut Self) {
        let mut buttons: *mut TextButtonClass = std::ptr::null_mut();
        let mut selection: i32 = 0_i32;
        let mut pressed: bool = false;
        let mut curbutton: i32 = 6;
        let mut y: i32 = 0_i32;
        let mut buttonsel: [*mut TextButtonClass; 7] = [std::ptr::null_mut(); 7];
        (unsafe {
            crate::rec_set_logic_page(&mut (*crate::seen_buff()))
        });
        let mut maxwidth: i32 = 0;
        let mut resfactor: i32 = if ((unsafe {
            crate::seen_width(
                &raw mut (*crate::seen_buff()),
            )
        }) == (320))
        {
            1
        } else {
            2
        };
        {
            let mut index: i32 = 0;
            'loop_: while ((index as usize)
                < ((::std::mem::size_of::<[anon_31; 7]>() as usize)
                    .wrapping_div((::std::mem::size_of::<anon_31>() as usize))))
            {
                'for_body: {
                    let mut text: i32 =
                        (*_constants_32_get_mut())
                            [(index) as usize]
                            .Text;
                    buttonsel[(index) as usize] = std::ptr::null_mut();
                    if ((*crate::game_to_play())
                        != (anon_0_GAME_NORMAL as i32))
                        && (!((*_constants_32_get_mut())
                            [(index) as usize]
                            .Multiplay))
                    {
                        buttonsel[(index) as usize] = std::ptr::null_mut();
                        break 'for_body;
                    }
                    if ((*crate::game_to_play())
                        != (anon_0_GAME_NORMAL as i32))
                        && ((text) == (55))
                    {
                        text = 677;
                    }
                    if ((index) < (5)) {
                        y = (((((unsafe {
                            crate::seen_height(
                                &raw mut (*crate::seen_buff()),
                            )
                        }) - ((*this).OptionHeight))
                            / (2))
                            + ((*this).ButtonY))
                            + ((((*this).OButtonHeight) + (2)) * (index)));
                    } else {
                        y = (((*this).OptionY) + ((*this).ButtonResumeY));
                    }
                    let mut g: *mut TextButtonClass = {
                        let mut __p: *mut TextButtonClass =
                            Box::leak(Box::new(std::mem::zeroed()));
                        TextButtonClass::construct(
                            __p,
                            ((*_constants_32_get_mut())
                                [(index) as usize]
                                .ID as u32),
                            text,
                            (((6) | (16)) as u16),
                            0,
                            y,
                            -1_i32,
                            -1_i32,
                            (false as i32),
                        );
                        __p
                    };
                    if (((*g).Width) > (maxwidth)) {
                        maxwidth = (*g).Width;
                    }
                    if !(!(buttons).is_null()) {
                        buttons = g;
                    } else {
                        (unsafe { GadgetClass::Add_Tail(&raw mut (*g) as *mut TextButtonClass as *mut GadgetClass, &mut (*buttons) as *mut TextButtonClass as *mut GadgetClass) });
                    }
                    buttonsel[(index) as usize] = g;
                }
                index.postfix_inc();
            }
        }
        (unsafe { ToggleClass::Turn_On(&raw mut (*buttonsel[((curbutton) - (1)) as usize]) as *mut TextButtonClass as *mut ToggleClass) });
        let mut g: *mut GadgetClass = buttons as *mut TextButtonClass as *mut GadgetClass;
        'loop_: while !(g).is_null() {
            (*g).Width = (unsafe { MAX_1(maxwidth, ((90) * (resfactor))) });
            (*g).X = (((*this).OptionX) + ((((*this).OptionWidth) - ((*g).Width)) / (2)));
            g = (unsafe { GadgetClass::Get_Next(&raw const (*(g).cast_const())) });
        }
        (*buttonsel
            [((GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESUME as i32) - (1)) as usize])
            .Width = ((90) * (resfactor));
        (*buttonsel
            [((GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESUME as i32) - (1)) as usize])
            .X = (((*this).OptionX) + ((5) * (resfactor)));
        if ((*crate::game_to_play())
            == (anon_0_GAME_NORMAL as i32))
        {
            (*buttonsel[((GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESTATE as i32) - (1))
                as usize])
                .Width = ((90) * (resfactor));
            (*buttonsel[((GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESTATE as i32) - (1))
                as usize])
                .X = ((((*this).OptionX) + ((*this).OptionWidth))
                - (((*buttonsel[((GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESTATE as i32)
                    - (1)) as usize])
                    .Width)
                    + ((5) * (resfactor))));
        }
        (unsafe {
            GadgetClass::Add_Tail(
                &raw mut (*({
                    let mut __p: *mut GadgetClass = Box::leak(Box::new(std::mem::zeroed()));
                    GadgetClass::construct_1(
                        __p,
                        (*this).OptionX,
                        (*this).OptionY,
                        (*this).OptionWidth,
                        (*this).OptionHeight,
                        (GadgetClass_FlagEnum_LEFTPRESS as u32),
                        (false as i32),
                    );
                    __p
                })),
                &mut (*buttons) as *mut TextButtonClass as *mut GadgetClass,
            )
        });
        (unsafe {
            GadgetClass::Add_Tail(
                &raw mut (*({
                    let mut __p: *mut ControlClass = Box::leak(Box::new(std::mem::zeroed()));
                    ControlClass::construct(
                        __p,
                        (GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESUME as u32),
                        0,
                        0,
                        (unsafe {
                            crate::seen_width(
                                &raw mut (*crate::seen_buff()),
                            )
                        }),
                        (unsafe {
                            crate::seen_height(
                                &raw mut (*crate::seen_buff()),
                            )
                        }),
                        (((GadgetClass_FlagEnum_LEFTPRESS as i32)
                            | (GadgetClass_FlagEnum_RIGHTPRESS as i32))
                            as u32),
                        (false as i32),
                    );
                    __p
                })) as *mut ControlClass as *mut GadgetClass,
                &mut (*buttons) as *mut TextButtonClass as *mut GadgetClass,
            )
        });
        (unsafe { crate::keyboard_clear() });
        (unsafe { crate::rec_fancy(0, 0, 0, 3, 0_u32, ((((256) | (6)) | (16384)) | (16))) });
        let mut display: bool = true;
        let mut process: bool = true;
        pressed = false;
        'loop_: while process {
            if (*crate::all_surfaces()).SurfacesRestored {
                (*crate::all_surfaces()).SurfacesRestored =
                    false;
                display = true;
            }
            if ((*crate::game_to_play())
                == (anon_0_GAME_NORMAL as i32))
            {
                (unsafe { crate::rec_call_back() });
            } else {
                if ((unsafe { crate::main_loop() }) != 0) {
                    process = false;
                }
            }
            if display {
                (unsafe {
                    crate::hidden_clear(
                        &raw mut (*crate::hidden_page()),
                    )
                });
                (unsafe {
                    crate::map_redraw(
                        &raw mut (*crate::map()),
                        true,
                    )
                });
                (unsafe {
                    crate::map_render(
                        &raw mut (*crate::map()),
                    )
                });
                (unsafe {
                    let _x: i32 = (*this).OptionX;
                    let _y: i32 = (*this).OptionY;
                    let _w: i32 = (*this).OptionWidth;
                    let _h: i32 = (*this).OptionHeight;
                    crate::rec_set_window(5, _x, _y, _w, _h)
                });
                (unsafe { crate::rec_hide_mouse() });
                (unsafe { crate::rec_window_box(5, BoxStyleEnum_BOXSTYLE_GREEN_BORDER) });
                (unsafe {
                    let _x: i32 = (*this).OptionX;
                    let _y: i32 = (*this).OptionY;
                    let _w: i32 = (*this).OptionWidth;
                    Draw_Caption_40(65, _x, _y, _w)
                });
                (unsafe {
                    let _x: i32 =
                        (((((*crate::window_list())
                            [(5) as usize][(0) as usize])
                            + ((*crate::window_list())
                                [(5) as usize][(2) as usize]))
                            << (3))
                            - ((3) * (resfactor)));
                    let _y: i32 =
                        ((((*crate::window_list())
                            [(5) as usize][(1) as usize])
                            + ((*crate::window_list())
                                [(5) as usize][(3) as usize]))
                            - (if ((*crate::game_to_play())
                                == (anon_0_GAME_NORMAL as i32))
                            {
                                ((32) * (resfactor))
                            } else {
                                ((24) * (resfactor))
                            }));
                    crate::rec_fancy_version(_x, _y, 13, 0_u32, (((2) | (16)) | (512)), (*crate::scenario_name()), (unsafe { crate::version_number() }), ((crate::version_text())
                                ))
                });
                (unsafe { GadgetClass::Draw_All(&raw mut (*buttons) as *mut TextButtonClass as *mut GadgetClass, true) });
                (unsafe { crate::hilite_tab(0) });
                (unsafe { crate::rec_show_mouse() });
                display = false;
            }
            let mut input: i32 = (unsafe { GadgetClass::Input(&raw mut (*buttons) as *mut TextButtonClass as *mut GadgetClass) });
            'switch: {
                match { input } {
                    __v if __v
                        == ((GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESTATE as i32)
                            | (32768)) =>
                    {
                        selection = (GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESTATE as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v
                        == ((GameOptionsClass_GameOptionsButtonEnum_BUTTON_LOAD as i32)
                            | (32768)) =>
                    {
                        selection = (GameOptionsClass_GameOptionsButtonEnum_BUTTON_LOAD as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v
                        == ((GameOptionsClass_GameOptionsButtonEnum_BUTTON_SAVE as i32)
                            | (32768)) =>
                    {
                        selection = (GameOptionsClass_GameOptionsButtonEnum_BUTTON_SAVE as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v
                        == ((GameOptionsClass_GameOptionsButtonEnum_BUTTON_DELETE as i32)
                            | (32768)) =>
                    {
                        selection = (GameOptionsClass_GameOptionsButtonEnum_BUTTON_DELETE as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v
                        == ((GameOptionsClass_GameOptionsButtonEnum_BUTTON_QUIT as i32)
                            | (32768)) =>
                    {
                        selection = (GameOptionsClass_GameOptionsButtonEnum_BUTTON_QUIT as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v
                        == ((GameOptionsClass_GameOptionsButtonEnum_BUTTON_GAME as i32)
                            | (32768)) =>
                    {
                        selection = (GameOptionsClass_GameOptionsButtonEnum_BUTTON_GAME as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == (4123)
                        || __v
                            == ((GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESUME as i32)
                                | (32768)) =>
                    {
                        selection = (GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESUME as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == (4134) => {
                        (unsafe {
                            ToggleClass::Turn_Off(
                                &raw mut (*buttonsel[((curbutton) - (1)) as usize]) as *mut TextButtonClass as *mut ToggleClass,
                            )
                        });
                        (unsafe {
                            GadgetClass::Flag_To_Redraw(
                                &raw mut (*buttonsel[((curbutton) - (1)) as usize]) as *mut TextButtonClass as *mut GadgetClass,
                            )
                        });
                        curbutton.postfix_dec();
                        if ((*crate::game_to_play())
                            == (anon_0_GAME_NORMAL as i32))
                        {
                            if ((curbutton)
                                < (GameOptionsClass_GameOptionsButtonEnum_BUTTON_LOAD as i32))
                            {
                                curbutton = ((GameOptionsClass_GameOptionsButtonEnum_BUTTON_COUNT
                                    as i32)
                                    - (1));
                            }
                        } else {
                            if ((curbutton)
                                < (GameOptionsClass_GameOptionsButtonEnum_BUTTON_DELETE as i32))
                            {
                                curbutton =
                                    (GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESUME as i32);
                            }
                        }
                        (unsafe {
                            ToggleClass::Turn_On(
                                &raw mut (*buttonsel[((curbutton) - (1)) as usize]) as *mut TextButtonClass as *mut ToggleClass,
                            )
                        });
                        (unsafe {
                            GadgetClass::Flag_To_Redraw(
                                &raw mut (*buttonsel[((curbutton) - (1)) as usize]) as *mut TextButtonClass as *mut GadgetClass,
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (4136) => {
                        (unsafe {
                            ToggleClass::Turn_Off(
                                &raw mut (*buttonsel[((curbutton) - (1)) as usize]) as *mut TextButtonClass as *mut ToggleClass,
                            )
                        });
                        (unsafe {
                            GadgetClass::Flag_To_Redraw(
                                &raw mut (*buttonsel[((curbutton) - (1)) as usize]) as *mut TextButtonClass as *mut GadgetClass,
                            )
                        });
                        curbutton.postfix_inc();
                        if ((*crate::game_to_play())
                            == (anon_0_GAME_NORMAL as i32))
                        {
                            if ((curbutton)
                                >= (GameOptionsClass_GameOptionsButtonEnum_BUTTON_COUNT as i32))
                            {
                                curbutton =
                                    (GameOptionsClass_GameOptionsButtonEnum_BUTTON_LOAD as i32);
                            }
                        } else {
                            if ((curbutton)
                                > (GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESUME as i32))
                            {
                                curbutton =
                                    (GameOptionsClass_GameOptionsButtonEnum_BUTTON_DELETE as i32);
                            }
                        }
                        (unsafe {
                            ToggleClass::Turn_On(
                                &raw mut (*buttonsel[((curbutton) - (1)) as usize]) as *mut TextButtonClass as *mut ToggleClass,
                            )
                        });
                        (unsafe {
                            GadgetClass::Flag_To_Redraw(
                                &raw mut (*buttonsel[((curbutton) - (1)) as usize]) as *mut TextButtonClass as *mut GadgetClass,
                            )
                        });
                        break 'switch;
                    }
                    __v if __v == (4109) => {
                        (*buttonsel[((curbutton) - (1)) as usize]).IsPressed = (true as u32);
                        (unsafe {
                            GadgetClass::Draw_Me(&mut *(buttonsel[((curbutton) - (1)) as usize] as *mut TextButtonClass as *mut GadgetClass), (true as i32))
                        });
                        selection = curbutton;
                        pressed = true;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            if pressed {
                (unsafe {
                    ToggleClass::Turn_Off(&raw mut (*buttonsel[((curbutton) - (1)) as usize]) as *mut TextButtonClass as *mut ToggleClass)
                });
                (unsafe {
                    GadgetClass::Flag_To_Redraw(&raw mut (*buttonsel[((curbutton) - (1)) as usize]) as *mut TextButtonClass as *mut GadgetClass)
                });
                curbutton = selection;
                (unsafe {
                    ToggleClass::Turn_On(&raw mut (*buttonsel[((curbutton) - (1)) as usize]) as *mut TextButtonClass as *mut ToggleClass)
                });
                (unsafe {
                    GadgetClass::Flag_To_Redraw(&raw mut (*buttonsel[((curbutton) - (1)) as usize]) as *mut TextButtonClass as *mut GadgetClass)
                });
                'switch: {
                    match { selection } {
                        __v if __v
                            == (GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESTATE as i32) =>
                        {
                            display = true;
                            if !((unsafe {
                                crate::restate_mission(
                                    (*crate::scenario_name()),
                                    642,
                                    65,
                                )
                            }) != 0)
                            {
                                (*crate::breakout_allowed()) = true;
                                let mut buffer: [c_char; 25] = [(0 as c_char); 25];
                                (unsafe {
                                    crate::sprintf(buffer.as_mut_ptr(), ((crate::brief_movie())
                                        ))
                                });
                                if {
                                    let mut __tmp_0: CCFileClass = std::mem::zeroed();
                                    ((unsafe {
                                        crate::ccfile_is_available(
                                            &mut (*{
                                                crate::ccfile_construct(
                                                    &raw mut __tmp_0,
                                                    buffer.as_mut_ptr(),
                                                );
                                                &mut __tmp_0
                                            }),
                                        )
                                    }) != 0)
                                } {
                                    (unsafe {
                                        crate::play_movie(
                                            (crate::brief_movie()),
                                        )
                                    });
                                } else {
                                    (unsafe {
                                        crate::play_movie(
                                            (crate::action_movie()),
                                        )
                                    });
                                }
                                (unsafe {
                                    crate::memset(
                                        ((*crate::black_palette())
                                            as *mut c_void),
                                        1,
                                        768_usize,
                                    )
                                });
                                (unsafe {
                                    crate::set_palette(
                                        (*crate::black_palette()),
                                    )
                                });
                                (unsafe {
                                    crate::memset(
                                        ((*crate::black_palette())
                                            as *mut c_void),
                                        0,
                                        768_usize,
                                    )
                                });
                                (unsafe {
                                    crate::set_palette(
                                        (*crate::black_palette()),
                                    )
                                });
                                (unsafe {
                                    crate::map_redraw(
                                        &raw mut (*crate::map()),
                                        true,
                                    )
                                });
                                (unsafe {
                                    crate::theme_song(
                                        &raw mut (*crate::theme()),
                                        (-2_i32),
                                    )
                                });
                                process = false;
                            }
                            break 'switch;
                        }
                        __v if __v
                            == ((GameOptionsClass_GameOptionsButtonEnum_BUTTON_LOAD) as i32) =>
                        {
                            display = true;
                            if {
                                let mut __tmp_1: LoadOptionsClass = std::mem::zeroed();
                                ((unsafe {
                                    crate::load_process(
                                        &mut (*{
                                            LoadOptionsClass::construct(
                                                &raw mut __tmp_1,
                                                LoadOptionsClass_OperationModeEnum_LOAD,
                                            );
                                            &mut __tmp_1
                                        }),
                                    )
                                }) != 0)
                            } {
                                process = false;
                            }
                            break 'switch;
                        }
                        __v if __v
                            == ((GameOptionsClass_GameOptionsButtonEnum_BUTTON_SAVE) as i32) =>
                        {
                            display = true;
                            {
                                let mut __tmp_2: LoadOptionsClass = std::mem::zeroed();
                                (unsafe {
                                    crate::load_process(
                                        &mut (*{
                                            LoadOptionsClass::construct(
                                                &raw mut __tmp_2,
                                                LoadOptionsClass_OperationModeEnum_SAVE,
                                            );
                                            &mut __tmp_2
                                        }),
                                    )
                                })
                            };
                            break 'switch;
                        }
                        __v if __v
                            == ((GameOptionsClass_GameOptionsButtonEnum_BUTTON_DELETE) as i32) =>
                        {
                            display = true;
                            if ((*crate::game_to_play())
                                != (anon_0_GAME_NORMAL as i32))
                            {
                                if ((unsafe { crate::surrender_dialog() }) != 0) {
                                    (unsafe {
                                        let mut _ev: EventClass = std::mem::zeroed();
                                        EventClass::construct(
                                            &raw mut _ev,
                                            EventClass_EventType_DESTRUCT,
                                        );
                                        crate::outlist_add(
                                            &raw mut (*crate::out_list()),
                                            &mut _ev,
                                        )
                                    });
                                }
                                process = false;
                            } else {
                                {
                                    let mut __tmp_3: LoadOptionsClass =
                                        std::mem::zeroed();
                                    (unsafe {
                                        crate::load_process(
                                            &mut (*{
                                                LoadOptionsClass::construct(
                                                    &raw mut __tmp_3,
                                                    LoadOptionsClass_OperationModeEnum_WWDELETE,
                                                );
                                                &mut __tmp_3
                                            }),
                                        )
                                    })
                                };
                            }
                            break 'switch;
                        }
                        __v if __v
                            == ((GameOptionsClass_GameOptionsButtonEnum_BUTTON_QUIT) as i32) =>
                        {
                            if ((*crate::game_to_play())
                                == (anon_0_GAME_NORMAL as i32))
                            {
                                'switch_2: {
                                    match {
                                        (unsafe {
                                            crate::message_box_process(
                                                &mut <CCMessageBox>::default(),
                                                216,
                                                704,
                                                27,
                                                705,
                                            )
                                        })
                                    } {
                                        __v if __v == 2 => {
                                            display = true;
                                            break 'switch_2;
                                        }
                                        __v if __v == 0 => {
                                            process = false;
                                            (unsafe { crate::queue_exit() });
                                            break 'switch_2;
                                        }
                                        __v if __v == 1 => {
                                            (*crate::player_restarts()) = true;
                                            process = false;
                                            break 'switch_2;
                                        }
                                        _ => {}
                                    }
                                };
                            } else {
                                if ((unsafe {
                                    crate::confirmation_process(
                                        &mut <ConfirmationClass>::default(),
                                        216,
                                    )
                                }) != 0)
                                {
                                    process = false;
                                    (unsafe { crate::queue_exit() });
                                } else {
                                    display = true;
                                }
                            }
                            break 'switch;
                        }
                        __v if __v
                            == ((GameOptionsClass_GameOptionsButtonEnum_BUTTON_GAME) as i32) =>
                        {
                            display = true;
                            (unsafe {
                                crate::game_controls_process(&mut <GameControlsClass>::default())
                            });
                            break 'switch;
                        }
                        __v if __v
                            == ((GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESUME) as i32) =>
                        {
                            process = false;
                            display = true;
                            break 'switch;
                        }
                        _ => {}
                    }
                };
                pressed = false;
                (*buttonsel[((curbutton) - (1)) as usize]).IsPressed = (false as u32);
                (unsafe {
                    ToggleClass::Turn_On(&raw mut (*buttonsel[((curbutton) - (1)) as usize]) as *mut TextButtonClass as *mut ToggleClass)
                });
                (unsafe {
                    GadgetClass::Flag_To_Redraw(&raw mut (*buttonsel[((curbutton) - (1)) as usize]) as *mut TextButtonClass as *mut GadgetClass)
                });
            }
        }
        (unsafe { GadgetClass::Delete_List(&raw mut (*buttons) as *mut TextButtonClass as *mut GadgetClass) });
        (unsafe { crate::keyboard_clear() });
        (unsafe { crate::rec_call_back() });
        (unsafe {
            crate::hidden_clear(
                &raw mut (*crate::hidden_page()),
            )
        });
        (unsafe { crate::rec_call_back() });
        (unsafe {
            crate::map_redraw(
                &raw mut (*crate::map()),
                true,
            )
        });
        (unsafe {
            crate::map_render(&raw mut (*crate::map()))
        });
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_31 {
    pub ID: i32,
    pub Text: i32,
    pub Multiplay: bool,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _constants_32_SyncCell<T>(T);
impl<T> std::ops::Deref for _constants_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _constants_32_SyncCell<T> {}
unsafe impl<T> Send for _constants_32_SyncCell<T> {}

unsafe fn __static_init__constants_32() -> _constants_32_SyncCell<[anon_31; 7]> {
    _constants_32_SyncCell(unsafe { 
    [
        anon_31 {
            ID: (GameOptionsClass_GameOptionsButtonEnum_BUTTON_LOAD as i32),
            Text: 53,
            Multiplay: false,
        },
        anon_31 {
            ID: (GameOptionsClass_GameOptionsButtonEnum_BUTTON_SAVE as i32),
            Text: 54,
            Multiplay: false,
        },
        anon_31 {
            ID: (GameOptionsClass_GameOptionsButtonEnum_BUTTON_DELETE as i32),
            Text: 55,
            Multiplay: true,
        },
        anon_31 {
            ID: (GameOptionsClass_GameOptionsButtonEnum_BUTTON_GAME as i32),
            Text: 59,
            Multiplay: true,
        },
        anon_31 {
            ID: (GameOptionsClass_GameOptionsButtonEnum_BUTTON_QUIT as i32),
            Text: 63,
            Multiplay: true,
        },
        anon_31 {
            ID: (GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESUME as i32),
            Text: 61,
            Multiplay: true,
        },
        anon_31 {
            ID: (GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESTATE as i32),
            Text: 636,
            Multiplay: false,
        },
    ]

    })
}

/// The static, initialised exactly once.
pub static _constants_32: std::sync::OnceLock<_constants_32_SyncCell<[anon_31; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _constants_32_get() -> &'static [anon_31; 7] {
    &_constants_32.get_or_init(|| unsafe { __static_init__constants_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _constants_32_get_mut() -> &'static mut [anon_31; 7] {
    let cell = _constants_32.get_or_init(|| unsafe { __static_init__constants_32() });
    &mut (*(cell as *const _constants_32_SyncCell<[anon_31; 7]> as *mut _constants_32_SyncCell<[anon_31; 7]>)).0
}
pub unsafe fn Draw_Caption_40(mut text: i32, mut x: i32, mut y: i32, mut w: i32) {
    let mut option: OptionControlType = OptionControlType_OPTION_NONE;
    let mut factor: i32 = if ((unsafe {
        crate::seen_width(
            &raw mut (*crate::seen_buff()),
        )
    }) == (320))
    {
        1
    } else {
        2
    };
    'switch: {
        match { text } {
            __v if __v == 59 || __v == 65 => {
                option = OptionControlType_OPTION_CONTROLS;
                break 'switch;
            }
            __v if __v == 53 || __v == 54 || __v == 55 => {
                option = OptionControlType_OPTION_DELETE;
                break 'switch;
            }
            __v if __v == 0 || __v == 251 || __v == 250 || __v == 303 => {
                option = OptionControlType_OPTION_DIALOG;
                break 'switch;
            }
            __v if __v == 315 || __v == 318 => {
                option = OptionControlType_OPTION_SERIAL;
                break 'switch;
            }
            __v if __v == 307 || __v == 319 || __v == 326 => {
                option = OptionControlType_OPTION_PHONE;
                break 'switch;
            }
            __v if __v == 254 => {
                option = OptionControlType_OPTION_JOIN_NETWORK;
                break 'switch;
            }
            __v if __v == 279 => {
                option = OptionControlType_OPTION_NETWORK;
                break 'switch;
            }
            __v if __v == 62 => {
                option = OptionControlType_OPTION_VISUAL;
                break 'switch;
            }
            __v if __v == 60 => {
                option = OptionControlType_OPTION_SOUND;
                break 'switch;
            }
            _ => {
                option = OptionControlType_OPTION_DIALOG;
                break 'switch;
            }
        }
    };
    if ((option as i32) != (OptionControlType_OPTION_NONE as i32)) {
        (unsafe {
            crate::rec_shape(
                (unsafe { crate::mix_retrieve(c"OPTIONS.SHP".as_ptr()) }),
                (option as i32),
                ((x) + (12)),
                ((y) + (11)),
                0,
                32,
            )
        });
        (unsafe {
            crate::rec_shape(
                (unsafe { crate::mix_retrieve(c"OPTIONS.SHP".as_ptr()) }),
                ((option as i32) + (1)),
                (((x) + (w)) - (14)),
                ((y) + (11)),
                0,
                32,
            )
        });
    }
    if ((text) != (0)) {
        (unsafe {
            crate::rec_fancy(
                text,
                (((w) / (2)) + (x)),
                (((5) * (factor)) + (y)),
                3,
                0_u32,
                ((((256) | (6)) | (16384)) | (16)),
            )
        });
        let mut length: i32 = (unsafe { crate::string_pixel_width((unsafe { crate::text_string(text) })) });
        (unsafe {
            let _x0: i32 = (((x) + ((w) / (2))) - ((length) / (2)));
            let _y0: i32 = ((((y)
                + (*crate::font_height()))
                + (*crate::font_spacing()))
                + ((5) * (factor)));
            let _x1: i32 = (((x) + ((w) / (2))) + ((length) / (2)));
            let _y1: i32 = ((((y)
                + (*crate::font_height()))
                + (*crate::font_spacing()))
                + ((5) * (factor)));
            crate::draw_line(
                &raw mut (*(*crate::logic_page())),
                _x0,
                _y0,
                _x1,
                _y1,
                3,
            )
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
