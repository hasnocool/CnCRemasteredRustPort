use std::ffi::{c_char};
pub type anon_0 = u32;
pub const anon_0_GAME_NORMAL: anon_0 = 0;
pub const anon_0_GAME_MODEM: anon_0 = 1;
pub const anon_0_GAME_NULL_MODEM: anon_0 = 2;
pub const anon_0_GAME_IPX: anon_0 = 3;
pub const anon_0_GAME_INTERNET: anon_0 = 4;
pub const anon_0_GAME_SKIRMISH: anon_0 = 5;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RemapControlType {
    pub BrightColor: u8,
    pub Color: u8,
    pub RemapTable: [u8; 256],
    pub FontRemap: [u8; 16],
    pub Shadow: u8,
    pub Background: u8,
    pub Corners: u8,
    pub Highlight: u8,
    pub Box: u8,
    pub Bright: u8,
    pub Underline: u8,
    pub Bar: u8,
}
impl Default for RemapControlType {
    fn default() -> Self {
        unsafe {
            RemapControlType {
                BrightColor: 0_u8,
                Color: 0_u8,
                RemapTable: [0_u8; 256],
                FontRemap: [0_u8; 16],
                Shadow: 0_u8,
                Background: 0_u8,
                Corners: 0_u8,
                Highlight: 0_u8,
                Box: 0_u8,
                Bright: 0_u8,
                Underline: 0_u8,
                Bar: 0_u8,
            }
        }
    }
}
pub unsafe fn max_1(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) > (value2)) {
        return (value1);
    }
    return (value2);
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
    pub FancyForeIsScheme: i32,
    pub FancyBack: i32,
    pub FancyFlag: i32,
    pub HidClearCalls: i32,
    pub MapRedrawCalls: i32,
    pub MapRedrawLast: i32,
    pub MapRenderCalls: i32,
    pub DialogBoxCalls: i32,
    pub DialogX: i32,
    pub DialogY: i32,
    pub DialogW: i32,
    pub DialogH: i32,
    pub CaptionCalls: i32,
    pub CaptionID: i32,
    pub CaptionX: i32,
    pub CaptionY: i32,
    pub CaptionW: i32,
    pub HideMouseCalls: i32,
    pub ShowMouseCalls: i32,
    pub HiliteTabCalls: i32,
    pub HiliteTabID: i32,
    pub SurfacesRestoredSeen: i32,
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
    pub PlayMovieCalls: i32,
    pub PlayMovieArgIsBrief: i32,
    pub PaletteAdjustCalls: i32,
    pub PaletteAdjustArgs: [i32; 8],
    pub PaletteAdjustWithPal: [i32; 8],
    pub PaletteSetCalls: i32,
    pub PaletteSetWhich: [i32; 8],
    pub ThemeSongCalls: i32,
    pub ThemeSongLast: i32,
    pub SurrenderCalls: i32,
    pub SurrenderArgs: [i32; 8],
    pub MessageBoxCalls: i32,
    pub MBArgs0: i32,
    pub MBArgs1: i32,
    pub MBArgs2: i32,
    pub MBArgs3: i32,
    pub QueueExitCalls: i32,
    pub SaveSettingsCalls: i32,
    pub OutListAddCalls: i32,
    pub OutListKinds: [i32; 8],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct KeyboardClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MapClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct PaletteClass {
    pub CNC_PaletteID: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ThemeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct PlayerStub_PlayerInfo {
    pub ID: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct PlayerStub {
    pub Player: PlayerStub_PlayerInfo,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PlayerListClass {
    pub Items: [PlayerStub; 8],
    pub N: i32,
}
impl PlayerListClass {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut PlayerStub {
        return (&mut (*this).Items[(index) as usize] as *mut PlayerStub);
    }
}
impl Default for PlayerListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PlayerListClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SessionClass {
    pub Type: i32,
    pub Players: PlayerListClass,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseClass {
    pub IsDefeated: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ScenarioClass {
    pub ScenarioName: *mut c_char,
    pub BriefMovie: *mut c_char,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AllSurfacesClass {
    pub SurfacesRestored: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TabClass {}
pub type EventClass_EventType = u32;
pub const EventClass_EventType_EMPTY: EventClass_EventType = 0;
pub const EventClass_EventType_ALLY: EventClass_EventType = 1;
pub const EventClass_EventType_MEGAMISSION: EventClass_EventType = 2;
pub const EventClass_EventType_MEGAMISSION_F: EventClass_EventType = 3;
pub const EventClass_EventType_IDLE: EventClass_EventType = 4;
pub const EventClass_EventType_SCATTER: EventClass_EventType = 5;
pub const EventClass_EventType_DESTRUCT: EventClass_EventType = 6;
pub const EventClass_EventType_DEPLOY: EventClass_EventType = 7;
pub const EventClass_EventType_PLACE: EventClass_EventType = 8;
pub const EventClass_EventType_OPTIONS: EventClass_EventType = 9;
pub const EventClass_EventType_GAMESPEED: EventClass_EventType = 10;
pub const EventClass_EventType_PRODUCE: EventClass_EventType = 11;
pub const EventClass_EventType_SUSPEND: EventClass_EventType = 12;
pub const EventClass_EventType_ABANDON: EventClass_EventType = 13;
pub const EventClass_EventType_PRIMARY: EventClass_EventType = 14;
pub const EventClass_EventType_SPECIAL_PLACE: EventClass_EventType = 15;
pub const EventClass_EventType_EXIT: EventClass_EventType = 16;
pub const EventClass_EventType_ANIMATION: EventClass_EventType = 17;
pub const EventClass_EventType_REPAIR: EventClass_EventType = 18;
pub const EventClass_EventType_SELL: EventClass_EventType = 19;
pub const EventClass_EventType_SELLCELL: EventClass_EventType = 20;
pub const EventClass_EventType_SPECIAL: EventClass_EventType = 21;
pub const EventClass_EventType_FRAMESYNC: EventClass_EventType = 22;
pub const EventClass_EventType_MESSAGE: EventClass_EventType = 23;
pub const EventClass_EventType_RESPONSE_TIME: EventClass_EventType = 24;
pub const EventClass_EventType_FRAMEINFO: EventClass_EventType = 25;
pub const EventClass_EventType_SAVEGAME: EventClass_EventType = 26;
pub const EventClass_EventType_ARCHIVE: EventClass_EventType = 27;
pub const EventClass_EventType_ADDPLAYER: EventClass_EventType = 28;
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
pub struct WWMessageBox {}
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
pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (crate::color_scheme());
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
pub const GameOptionsClass_GameOptionsEnum_OPTION_WIDTH: GameOptionsClass_GameOptionsEnum = 224;
pub const GameOptionsClass_GameOptionsEnum_OPTION_HEIGHT: GameOptionsClass_GameOptionsEnum = 100;
pub const GameOptionsClass_GameOptionsEnum_OPTION_X: GameOptionsClass_GameOptionsEnum = 48;
pub const GameOptionsClass_GameOptionsEnum_OPTION_Y: GameOptionsClass_GameOptionsEnum = 50;
pub const GameOptionsClass_GameOptionsEnum_BUTTON_WIDTH: GameOptionsClass_GameOptionsEnum = 130;
pub const GameOptionsClass_GameOptionsEnum_NUMBER_OF_BUTTONS: GameOptionsClass_GameOptionsEnum = 6;
pub const GameOptionsClass_GameOptionsEnum_CAPTION_Y_POS: GameOptionsClass_GameOptionsEnum = 5;
pub const GameOptionsClass_GameOptionsEnum_BUTTON_Y: GameOptionsClass_GameOptionsEnum = 21;
pub const GameOptionsClass_GameOptionsEnum_BORDER1_LEN: GameOptionsClass_GameOptionsEnum = 72;
pub const GameOptionsClass_GameOptionsEnum_BORDER2_LEN: GameOptionsClass_GameOptionsEnum = 16;
pub const GameOptionsClass_GameOptionsEnum_BUTTON_RESUME_Y: GameOptionsClass_GameOptionsEnum = 85;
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RedrawOptionsMenu_30_SyncCell<T>(T);
impl<T> std::ops::Deref for RedrawOptionsMenu_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RedrawOptionsMenu_30_SyncCell<T> {}
unsafe impl<T> Send for RedrawOptionsMenu_30_SyncCell<T> {}

unsafe fn __static_init_RedrawOptionsMenu_30() -> RedrawOptionsMenu_30_SyncCell<bool> {
    RedrawOptionsMenu_30_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static RedrawOptionsMenu_30: std::sync::OnceLock<RedrawOptionsMenu_30_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RedrawOptionsMenu_30_get() -> &'static bool {
    &RedrawOptionsMenu_30.get_or_init(|| unsafe { __static_init_RedrawOptionsMenu_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RedrawOptionsMenu_30_get_mut() -> &'static mut bool {
    let cell = RedrawOptionsMenu_30.get_or_init(|| unsafe { __static_init_RedrawOptionsMenu_30() });
    &mut (*(cell as *const RedrawOptionsMenu_30_SyncCell<bool> as *mut RedrawOptionsMenu_30_SyncCell<bool>)).0
}
impl GameOptionsClass {
pub unsafe fn Process(this: *mut Self) {
        let mut buttons: *mut TextButtonClass = std::ptr::null_mut();
        let mut selection: i32 = 0_i32;
        let mut pressed: bool = false;
        let mut curbutton: i32 = 6;
        let mut y: i32 = 0_i32;
        let mut buttonsel: [*mut TextButtonClass; 7] = [std::ptr::null_mut(); 7];
        let mut num_players: i32 = 0;
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                PlayerListClass::Count(
                    &raw mut (*crate::session()).Players,
                )
            }))
        {
            'for_body: {
                if !(((*(unsafe {
                    crate::house_as_pointer(
                        (*(unsafe {
                            PlayerListClass::operator_index(
                                &raw mut (*crate::session())
                                .Players,
                                i,
                            )
                        }))
                        .Player
                        .ID,
                    )
                }))
                .IsDefeated)
                    != 0)
                {
                    num_players.postfix_inc();
                }
            }
            i.postfix_inc();
        }
        (unsafe {
            crate::rec_set_logic_page(&mut (*crate::seen_buff()))
        });
        let mut maxwidth: i32 = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (*num_buttons_33_get_mut()))
            {
                'for_body: {
                    let mut text: i32 =
                        (*_constants_32_get_mut())
                            [(index) as usize]
                            .Text;
                    buttonsel[(index) as usize] = std::ptr::null_mut();
                    if (((*crate::session()).Type)
                        != (anon_0_GAME_NORMAL as i32))
                        && (!((*_constants_32_get_mut())
                            [(index) as usize]
                            .Multiplay))
                    {
                        break 'for_body;
                    }
                    if ((((*crate::session()).Type)
                        == (anon_0_GAME_SKIRMISH as i32))
                        || (((*crate::session()).Type)
                            == (anon_0_GAME_INTERNET as i32)))
                        && ((text) == (36))
                    {
                        break 'for_body;
                    }
                    if (((*crate::session()).Type)
                        == (anon_0_GAME_SKIRMISH as i32))
                        && ((text) == (37))
                    {
                        break 'for_body;
                    }
                    if (((*crate::session()).Type)
                        != (anon_0_GAME_NORMAL as i32))
                        && ((text) == (37))
                    {
                        text = 327;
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
                            ((((256) | (6)) | (16)) as u16),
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
                    if (buttons).is_null() {
                        buttons = g;
                    } else {
                        (unsafe { GadgetClass::Add_Tail(&raw mut (*g) as *mut TextButtonClass as *mut GadgetClass, &mut (*buttons) as *mut TextButtonClass as *mut GadgetClass) });
                    }
                    buttonsel[(index) as usize] = g;
                }
                index.postfix_inc();
            }
        }
        'loop_: while !(!(buttonsel[((curbutton) - (1)) as usize]).is_null()) {
            curbutton.postfix_dec();
        }
        (unsafe { ToggleClass::Turn_On(&raw mut (*buttonsel[((curbutton) - (1)) as usize]) as *mut TextButtonClass as *mut ToggleClass) });
        let mut g: *mut GadgetClass = buttons as *mut TextButtonClass as *mut GadgetClass;
        'loop_: while !((g).is_null()) {
            (*g).Width = (unsafe { max_1(maxwidth, ((90) * (2))) });
            (*g).X = (((*this).OptionX) + ((((*this).OptionWidth) - ((*g).Width)) / (2)));
            g = (unsafe { GadgetClass::Get_Next(&raw const (*(g).cast_const())) });
        }
        (*buttonsel
            [((GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESUME as i32) - (1)) as usize])
            .Width = ((90) * (2));
        (*buttonsel
            [((GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESUME as i32) - (1)) as usize])
            .X = (((*this).OptionX) + ((17) * (2)));
        if (((*crate::session()).Type)
            == (anon_0_GAME_NORMAL as i32))
        {
            (*buttonsel[((GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESTATE as i32) - (1))
                as usize])
                .Width = ((90) * (2));
            (*buttonsel[((GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESTATE as i32) - (1))
                as usize])
                .X = ((((*this).OptionX) + ((*this).OptionWidth))
                - (((*buttonsel[((GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESTATE as i32)
                    - (1)) as usize])
                    .Width)
                    + ((17) * (2))));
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
        (unsafe {
            crate::keyboard_clear(
                &raw mut (*(*crate::keyboard())),
            )
        });
        (unsafe {
            crate::rec_fancy(
                0,
                0,
                0,
                (unsafe { GadgetClass::Get_Color_Scheme() }),
                0_u32,
                (((256) | ((6) | (16))) as u16),
            )
        });
        let mut display: bool = true;
        let mut process: bool = true;
        pressed = false;
        'loop_: while process {
            if (((*crate::session()).Type)
                == (anon_0_GAME_NORMAL as i32))
                || (((*crate::session()).Type)
                    == (anon_0_GAME_SKIRMISH as i32))
            {
                (unsafe { crate::rec_call_back() });
            } else {
                if ((unsafe { crate::main_loop() }) != 0) {
                    process = false;
                }
            }
            if (*crate::all_surfaces()).SurfacesRestored {
                (*crate::all_surfaces()).SurfacesRestored =
                    false;
                display = true;
            }
            if (display) || (*RedrawOptionsMenu_30_get_mut()) {
                (unsafe {
                    crate::hid_clear(
                        &raw mut (*crate::hid_page()),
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
                (unsafe {
                    let _x: i32 = (*this).OptionX;
                    let _y: i32 = (*this).OptionY;
                    let _w: i32 = (*this).OptionWidth;
                    let _h: i32 = (*this).OptionHeight;
                    crate::rec_dialog_box(_x, _y, _w, _h)
                });
                (unsafe {
                    let _x: i32 = (*this).OptionX;
                    let _y: i32 = (*this).OptionY;
                    let _w: i32 = (*this).OptionWidth;
                    crate::rec_caption(47, _x, _y, _w)
                });
                (unsafe { GadgetClass::Draw_All(&raw mut (*buttons) as *mut TextButtonClass as *mut GadgetClass, true) });
                (unsafe { crate::hilite_tab(0) });
                (unsafe { crate::rec_show_mouse() });
                display = false;
                (*RedrawOptionsMenu_30_get_mut()) = false;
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
                    __v if __v == (27)
                        || __v
                            == ((GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESUME as i32)
                                | (32768)) =>
                    {
                        selection = (GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESUME as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == (38) => {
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
                        let mut __do_while = true;
                        'loop__2: while __do_while
                            || (!(!(buttonsel[((curbutton) - (1)) as usize]).is_null()))
                        {
                            __do_while = false;
                            curbutton.postfix_dec();
                            if ((curbutton) < (1)) {
                                curbutton = (*num_buttons_33_get_mut());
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
                    __v if __v == (40) => {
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
                        let mut __do_while = true;
                        'loop__3: while __do_while
                            || (!(!(buttonsel[((curbutton) - (1)) as usize]).is_null()))
                        {
                            __do_while = false;
                            curbutton.postfix_inc();
                            if ((curbutton)
                                > (*num_buttons_33_get_mut()))
                            {
                                curbutton = 1;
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
                    __v if __v == (13) => {
                        (*buttonsel[((curbutton) - (1)) as usize]).IsPressed = (true as u32);
                        (unsafe {
                            GadgetClass::Draw_Me(&mut *(buttonsel[((curbutton) - (1)) as usize] as *mut TextButtonClass as *mut GadgetClass), (true as i32))
                        });
                        selection = curbutton;
                        pressed = true;
                        (unsafe {
                            crate::keyboard_clear(
                                &raw mut (*(*crate::keyboard())),
                            )
                        });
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
                                    (*crate::scen())
                                        .ScenarioName,
                                    299,
                                    43,
                                )
                            }) != 0)
                            {
                                (*crate::breakout_allowed()) = true;
                                (unsafe {
                                    crate::play_movie(
                                        (*crate::scen())
                                            .BriefMovie,
                                    )
                                });
                                (unsafe {
                                    crate::palette_adjust2(
                                        &raw mut (*crate::black_palette()),
                                        8,
                                        &(*crate::white_palette()),
                                    )
                                });
                                (unsafe {
                                    crate::palette_set(
                                        &raw mut (*crate::black_palette()),
                                    )
                                });
                                (unsafe {
                                    crate::palette_adjust1(
                                        &raw mut (*crate::black_palette()),
                                        255,
                                    )
                                });
                                (unsafe {
                                    crate::palette_set(
                                        &raw mut (*crate::black_palette()),
                                    )
                                });
                                (unsafe {
                                    crate::palette_set(
                                        &raw mut (*crate::game_palette()),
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
                            } else {
                                (unsafe {
                                    crate::palette_adjust2(
                                        &raw mut (*crate::black_palette()),
                                        8,
                                        &(*crate::white_palette()),
                                    )
                                });
                                (unsafe {
                                    crate::palette_set(
                                        &raw mut (*crate::black_palette()),
                                    )
                                });
                                (unsafe {
                                    crate::palette_adjust1(
                                        &raw mut (*crate::black_palette()),
                                        255,
                                    )
                                });
                                (unsafe {
                                    crate::palette_set(
                                        &raw mut (*crate::black_palette()),
                                    )
                                });
                                (unsafe {
                                    crate::palette_set(
                                        &raw mut (*crate::game_palette()),
                                    )
                                });
                                (unsafe {
                                    crate::map_redraw(
                                        &raw mut (*crate::map()),
                                        true,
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
                                let mut __tmp_0: LoadOptionsClass = std::mem::zeroed();
                                ((unsafe {
                                    crate::load_process(
                                        &mut (*{
                                            LoadOptionsClass::construct(
                                                &raw mut __tmp_0,
                                                LoadOptionsClass_OperationModeEnum_LOAD,
                                            );
                                            &mut __tmp_0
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
                            if (((*crate::session()).Type)
                                == (anon_0_GAME_NORMAL as i32))
                            {
                                {
                                    let mut __tmp_1: LoadOptionsClass =
                                        std::mem::zeroed();
                                    (unsafe {
                                        crate::load_process(
                                            &mut (*{
                                                LoadOptionsClass::construct(
                                                    &raw mut __tmp_1,
                                                    LoadOptionsClass_OperationModeEnum_SAVE,
                                                );
                                                &mut __tmp_1
                                            }),
                                        )
                                    })
                                };
                            } else {
                                (unsafe {
                                    let mut _ev: EventClass = std::mem::zeroed();
                                    EventClass::construct(
                                        &raw mut _ev,
                                        EventClass_EventType_SAVEGAME,
                                    );
                                    crate::outlist_add(
                                        &raw mut (*crate::out_list()),
                                        &mut _ev,
                                    )
                                });
                                process = false;
                            }
                            break 'switch;
                        }
                        __v if __v
                            == ((GameOptionsClass_GameOptionsButtonEnum_BUTTON_DELETE) as i32) =>
                        {
                            display = true;
                            if (((*crate::session()).Type)
                                != (anon_0_GAME_NORMAL as i32))
                            {
                                if ((unsafe { crate::surrender_dialog(312) }) != 0) {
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
                                    let mut __tmp_2: LoadOptionsClass =
                                        std::mem::zeroed();
                                    (unsafe {
                                        crate::load_process(
                                            &mut (*{
                                                LoadOptionsClass::construct(
                                                    &raw mut __tmp_2,
                                                    LoadOptionsClass_OperationModeEnum_WWDELETE,
                                                );
                                                &mut __tmp_2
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
                            if (((*crate::session()).Type)
                                == (anon_0_GAME_NORMAL as i32))
                            {
                                'switch_2: {
                                    match {
                                        (unsafe {
                                            crate::message_box_process(
                                                &mut <WWMessageBox>::default(),
                                                159,
                                                354,
                                                19,
                                                355,
                                            )
                                        })
                                    } {
                                        __v if __v == 1 => {
                                            display = true;
                                            break 'switch_2;
                                        }
                                        __v if __v == 0 => {
                                            process = false;
                                            (unsafe { crate::queue_exit() });
                                            break 'switch_2;
                                        }
                                        __v if __v == 2 => {
                                            (*crate::player_restarts()) = true;
                                            process = false;
                                            break 'switch_2;
                                        }
                                        _ => {}
                                    }
                                };
                            } else {
                                if ((unsafe { crate::surrender_dialog(159) }) != 0) {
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
                            (unsafe { crate::save_settings(this as *mut GameOptionsClass as *mut OptionsClass) });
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
                    ToggleClass::Turn_Off(&raw mut (*buttonsel[((curbutton) - (1)) as usize]) as *mut TextButtonClass as *mut ToggleClass)
                });
                (unsafe {
                    GadgetClass::Flag_To_Redraw(&raw mut (*buttonsel[((curbutton) - (1)) as usize]) as *mut TextButtonClass as *mut GadgetClass)
                });
            }
        }
        (unsafe { GadgetClass::Delete_List(&raw mut (*buttons) as *mut TextButtonClass as *mut GadgetClass) });
        (unsafe {
            crate::keyboard_clear(
                &raw mut (*(*crate::keyboard())),
            )
        });
        (unsafe {
            crate::hid_clear(
                &raw mut (*crate::hid_page()),
            )
        });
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
pub unsafe fn Adjust_Variables_For_Resolution(this: *mut Self) {
        (*this).OptionWidth = (((216) + (8)) * (2));
        (*this).OptionHeight = ((100) * (2));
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
        (*this).ButtonWidth = ((130) * (2));
        (*this).OButtonHeight = ((9) * (2));
        (*this).CaptionYPos = ((5) * (2));
        (*this).ButtonY = ((21) * (2));
        (*this).Border1Len = ((72) * (2));
        (*this).Border2Len = ((16) * (2));
        (*this).ButtonResumeY = (((*this).OptionHeight) - ((19) * (2)));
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
            Text: 35,
            Multiplay: false,
        },
        anon_31 {
            ID: (GameOptionsClass_GameOptionsButtonEnum_BUTTON_SAVE as i32),
            Text: 36,
            Multiplay: false,
        },
        anon_31 {
            ID: (GameOptionsClass_GameOptionsButtonEnum_BUTTON_DELETE as i32),
            Text: 37,
            Multiplay: true,
        },
        anon_31 {
            ID: (GameOptionsClass_GameOptionsButtonEnum_BUTTON_GAME as i32),
            Text: 41,
            Multiplay: true,
        },
        anon_31 {
            ID: (GameOptionsClass_GameOptionsButtonEnum_BUTTON_QUIT as i32),
            Text: 45,
            Multiplay: true,
        },
        anon_31 {
            ID: (GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESUME as i32),
            Text: 43,
            Multiplay: true,
        },
        anon_31 {
            ID: (GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESTATE as i32),
            Text: 293,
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct num_buttons_33_SyncCell<T>(T);
impl<T> std::ops::Deref for num_buttons_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for num_buttons_33_SyncCell<T> {}
unsafe impl<T> Send for num_buttons_33_SyncCell<T> {}

unsafe fn __static_init_num_buttons_33() -> num_buttons_33_SyncCell<i32> {
    num_buttons_33_SyncCell(unsafe { 
    (((::std::mem::size_of::<[anon_31; 7]>() as usize)
        .wrapping_div((::std::mem::size_of::<anon_31>() as usize))) as i32)

    })
}

/// The static, initialised exactly once.
pub static num_buttons_33: std::sync::OnceLock<num_buttons_33_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn num_buttons_33_get() -> &'static i32 {
    &num_buttons_33.get_or_init(|| unsafe { __static_init_num_buttons_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn num_buttons_33_get_mut() -> &'static mut i32 {
    let cell = num_buttons_33.get_or_init(|| unsafe { __static_init_num_buttons_33() });
    &mut (*(cell as *const num_buttons_33_SyncCell<i32> as *mut num_buttons_33_SyncCell<i32>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *RedrawOptionsMenu_30_get();
}
