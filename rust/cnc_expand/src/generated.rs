use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type anon_0 = u32;
pub const anon_0_TPF_6PT_GRAD: anon_0 = 6;
pub const anon_0_TPF_NOSHADOW: anon_0 = 16;
pub const anon_0_TPF_CENTER: anon_0 = 256;
pub const anon_0_TPF_MEDIUM_COLOR: anon_0 = 4096;
pub const anon_0_TPF_BRIGHT_COLOR: anon_0 = 8192;
pub const anon_0_TPF_USE_GRAD_PAL: anon_0 = 16384;
pub type anon_1 = u32;
pub const anon_1_LEFTPRESS: anon_1 = 1;
pub const anon_1_LEFTHELD: anon_1 = 2;
pub const anon_1_LEFTRELEASE: anon_1 = 4;
pub const anon_1_RIGHTPRESS: anon_1 = 16;
pub const anon_1_KEYBOARD: anon_1 = 256;
pub type ScenarioPlayerType = c_char;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_SPAIN: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCEN_PLAYER_GREECE: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCEN_PLAYER_USSR: ScenarioPlayerType = 2;
pub const ScenarioPlayerType_SCEN_PLAYER_JP: ScenarioPlayerType = 3;
pub const ScenarioPlayerType_SCEN_PLAYER_2PLAYER: ScenarioPlayerType = 4;
pub const ScenarioPlayerType_SCEN_PLAYER_MPLAYER: ScenarioPlayerType = 5;
pub const ScenarioPlayerType_SCEN_PLAYER_COUNT: ScenarioPlayerType = 6;
pub const ScenarioPlayerType_SCEN_PLAYER_FIRST: ScenarioPlayerType = 0;
pub type ScenarioDirType = c_char;
pub const ScenarioDirType_SCEN_DIR_NONE: ScenarioDirType = -1;
pub const ScenarioDirType_SCEN_DIR_EAST: ScenarioDirType = 0;
pub const ScenarioDirType_SCEN_DIR_WEST: ScenarioDirType = 1;
pub const ScenarioDirType_SCEN_DIR_COUNT: ScenarioDirType = 2;
pub const ScenarioDirType_SCEN_DIR_FIRST: ScenarioDirType = 0;
pub type ScenarioVarType = c_char;
pub const ScenarioVarType_SCEN_VAR_NONE: ScenarioVarType = -1;
pub const ScenarioVarType_SCEN_VAR_A: ScenarioVarType = 0;
pub const ScenarioVarType_SCEN_VAR_B: ScenarioVarType = 1;
pub const ScenarioVarType_SCEN_VAR_C: ScenarioVarType = 2;
pub const ScenarioVarType_SCEN_VAR_D: ScenarioVarType = 3;
pub const ScenarioVarType_SCEN_VAR_COUNT: ScenarioVarType = 4;
pub const ScenarioVarType_SCEN_VAR_LOSE: ScenarioVarType = 5;
pub const ScenarioVarType_SCEN_VAR_FIRST: ScenarioVarType = 0;
pub type HousesType = c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_SPAIN: HousesType = 0;
pub const HousesType_HOUSE_GREECE: HousesType = 1;
pub const HousesType_HOUSE_USSR: HousesType = 2;
pub const HousesType_HOUSE_ENGLAND: HousesType = 3;
pub const HousesType_HOUSE_UKRAINE: HousesType = 4;
pub const HousesType_HOUSE_GERMANY: HousesType = 5;
pub const HousesType_HOUSE_FRANCE: HousesType = 6;
pub const HousesType_HOUSE_TURKEY: HousesType = 7;
pub const HousesType_HOUSE_GOOD: HousesType = 8;
pub const HousesType_HOUSE_BAD: HousesType = 9;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 10;
pub const HousesType_HOUSE_JP: HousesType = 11;
pub const HousesType_HOUSE_MULTI1: HousesType = 12;
pub const HousesType_HOUSE_MULTI2: HousesType = 13;
pub const HousesType_HOUSE_MULTI3: HousesType = 14;
pub const HousesType_HOUSE_MULTI4: HousesType = 15;
pub const HousesType_HOUSE_MULTI5: HousesType = 16;
pub const HousesType_HOUSE_MULTI6: HousesType = 17;
pub const HousesType_HOUSE_MULTI7: HousesType = 18;
pub const HousesType_HOUSE_MULTI8: HousesType = 19;
pub const HousesType_HOUSE_COUNT: HousesType = 20;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type BoxStyleEnum = u32;
pub const BoxStyleEnum_BOXSTYLE_DOWN: BoxStyleEnum = 0;
pub const BoxStyleEnum_BOXSTYLE_RAISED: BoxStyleEnum = 1;
pub const BoxStyleEnum_BOXSTYLE_DIS_DOWN: BoxStyleEnum = 2;
pub const BoxStyleEnum_BOXSTYLE_DIS_RAISED: BoxStyleEnum = 3;
pub const BoxStyleEnum_BOXSTYLE_BOX: BoxStyleEnum = 4;
pub const BoxStyleEnum_BOXSTYLE_BORDER: BoxStyleEnum = 5;
pub const BoxStyleEnum_BOXSTYLE_COUNT: BoxStyleEnum = 6;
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
pub type CNC_Expand_EventKind = u32;
pub const CNC_Expand_EventKind_CNC_EV_FILE_QUERY: CNC_Expand_EventKind = 1;
pub const CNC_Expand_EventKind_CNC_EV_FILE_READ: CNC_Expand_EventKind = 2;
pub const CNC_Expand_EventKind_CNC_EV_GADGET: CNC_Expand_EventKind = 3;
pub const CNC_Expand_EventKind_CNC_EV_LINK: CNC_Expand_EventKind = 4;
pub const CNC_Expand_EventKind_CNC_EV_ITEM: CNC_Expand_EventKind = 5;
pub const CNC_Expand_EventKind_CNC_EV_DRAW_ALL: CNC_Expand_EventKind = 6;
pub const CNC_Expand_EventKind_CNC_EV_VISIT: CNC_Expand_EventKind = 7;
pub const CNC_Expand_EventKind_CNC_EV_PRINT: CNC_Expand_EventKind = 8;
pub const CNC_Expand_EventKind_CNC_EV_FILL: CNC_Expand_EventKind = 9;
pub const CNC_Expand_EventKind_CNC_EV_WINDOW: CNC_Expand_EventKind = 10;
pub const CNC_Expand_EventKind_CNC_EV_INPUT: CNC_Expand_EventKind = 11;
pub const CNC_Expand_EventKind_CNC_EV_TEXT_STRING: CNC_Expand_EventKind = 12;
pub const CNC_Expand_EventKind_CNC_EV_CS_PRESENT: CNC_Expand_EventKind = 13;
pub const CNC_Expand_EventKind_CNC_EV_SCENARIO: CNC_Expand_EventKind = 14;
pub const CNC_Expand_EventKind_CNC_EV_ITEM_NAME: CNC_Expand_EventKind = 15;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_Expand_Event {
    pub Kind: i32,
    pub A: i32,
    pub B: i32,
    pub C: i32,
    pub D: i32,
    pub E: i32,
    pub F: i32,
    pub G: i32,
    pub H: i32,
    pub TextLength: i32,
    pub Text: [c_char; 192],
}
impl Default for CNC_Expand_Event {
    fn default() -> Self {
        unsafe {
            CNC_Expand_Event {
                Kind: 0_i32,
                A: 0_i32,
                B: 0_i32,
                C: 0_i32,
                D: 0_i32,
                E: 0_i32,
                F: 0_i32,
                G: 0_i32,
                H: 0_i32,
                TextLength: 0_i32,
                Text: [(0 as c_char); 192],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_Expand_Record {
    pub Count: i32,
    pub Event: [CNC_Expand_Event; 1024],
}
impl Default for CNC_Expand_Record {
    fn default() -> Self {
        unsafe {
            CNC_Expand_Record {
                Count: 0_i32,
                Event: [<CNC_Expand_Event>::default(); 1024],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SurfaceMonitorClass {
    pub SurfacesRestored: i32,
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
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct PaletteClass {}
pub unsafe fn WWGetPrivateProfileString_9(
    mut section: *const c_char,
    mut entry: *const c_char,
    mut def: *const c_char,
    mut retbuffer: *mut c_char,
    mut retlen: i32,
    mut profile: *mut c_char,
) -> *mut c_char {
    if !(retbuffer).is_null() {
        if !(def).is_null() {
            (unsafe { cnc_strncpy(retbuffer, def, (retlen as usize)) });
        }
        (*retbuffer.offset(((retlen) - (1)) as isize)) = ('\0' as c_char);
    }
    if ((!(!(profile).is_null())) || (!(!(section).is_null()))) || (!(!(entry).is_null())) {
        return (retbuffer);
    }
    let mut ptr: *mut c_char = profile;
    'loop_: while ((*ptr) != 0) {
        if (((*ptr) as i32) == (('[' as c_char) as i32)) {
            let mut name: *mut c_char = ptr.offset((1) as isize);
            let mut close: *mut c_char = name;
            'loop__2: while ((*close) != 0) && (((*close) as i32) != ((']' as c_char) as i32)) {
                close.postfix_inc();
            }
            let mut match_: i32 = ((((*close) as i32) == ((']' as c_char) as i32)) as i32);
            if (match_ != 0) {
                let mut i: i32 = 0;
                'loop__3: while ((*section.offset((i) as isize)) != 0) {
                    let mut a: c_char = (*name.offset((i) as isize));
                    let mut b: c_char = (*section.offset((i) as isize));
                    if ((a as i32) >= (('A' as c_char) as i32))
                        && ((a as i32) <= (('Z' as c_char) as i32))
                    {
                        a = (((a as i32)
                            + ((('a' as c_char) as i32) - (('A' as c_char) as i32)))
                            as c_char);
                    }
                    if ((b as i32) >= (('A' as c_char) as i32))
                        && ((b as i32) <= (('Z' as c_char) as i32))
                    {
                        b = (((b as i32)
                            + ((('a' as c_char) as i32) - (('A' as c_char) as i32)))
                            as c_char);
                    }
                    if ((a as i32) != (b as i32)) {
                        match_ = 0;
                        break;
                    }
                    i.postfix_inc();
                }
                if (match_ != 0) && ((name.offset((i) as isize)) != (close)) {
                    match_ = 0;
                }
            }
            if (match_ != 0) {
                let mut line: *mut c_char = close.offset((1) as isize);
                'loop__4: while ((*line) != 0)
                    && (((*line) as i32) != (('\n' as c_char) as i32))
                {
                    line.postfix_inc();
                }
                if (((*line) as i32) == (('\n' as c_char) as i32)) {
                    line.postfix_inc();
                }
                'loop__5: while ((*line) != 0) && (((*line) as i32) != (('[' as c_char) as i32))
                {
                    let mut value: *mut c_char = line;
                    let mut i: i32 = 0;
                    let mut same: i32 = 1;
                    'loop__6: while ((*entry.offset((i) as isize)) != 0) {
                        let mut a: c_char = (*line.offset((i) as isize));
                        let mut b: c_char = (*entry.offset((i) as isize));
                        if ((a as i32) >= (('A' as c_char) as i32))
                            && ((a as i32) <= (('Z' as c_char) as i32))
                        {
                            a = (((a as i32)
                                + ((('a' as c_char) as i32) - (('A' as c_char) as i32)))
                                as c_char);
                        }
                        if ((b as i32) >= (('A' as c_char) as i32))
                            && ((b as i32) <= (('Z' as c_char) as i32))
                        {
                            b = (((b as i32)
                                + ((('a' as c_char) as i32) - (('A' as c_char) as i32)))
                                as c_char);
                        }
                        if ((a as i32) != (b as i32)) {
                            same = 0;
                            break;
                        }
                        i.postfix_inc();
                    }
                    if (same != 0)
                        && (((*line.offset((i) as isize)) as i32) == (('=' as c_char) as i32))
                    {
                        value = line.offset((i) as isize).offset((1) as isize);
                        let mut out: i32 = 0;
                        'loop__7: while (((*value) != 0)
                            && (((*value) as i32) != (('\r' as c_char) as i32)))
                            && (((*value) as i32) != (('\n' as c_char) as i32))
                        {
                            if ((out) < ((retlen) - (1))) {
                                (*retbuffer.offset((out.postfix_inc()) as isize)) = (*value);
                            }
                            value.postfix_inc();
                        }
                        (*retbuffer.offset((out) as isize)) = ('\0' as c_char);
                        return (retbuffer);
                    }
                    'loop__8: while ((*line) != 0)
                        && (((*line) as i32) != (('\n' as c_char) as i32))
                    {
                        line.postfix_inc();
                    }
                    if (((*line) as i32) == (('\n' as c_char) as i32)) {
                        line.postfix_inc();
                    }
                }
                break;
            }
        }
        'loop__9: while ((*ptr) != 0) && (((*ptr) as i32) != (('\n' as c_char) as i32)) {
            ptr.postfix_inc();
        }
        if (((*ptr) as i32) == (('\n' as c_char) as i32)) {
            ptr.postfix_inc();
        }
    }
    return std::ptr::null_mut();
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {
    pub Name: [c_char; 64],
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).Name).write([(0 as c_char); 64]);
        (unsafe { CCFileClass::Set_Name(this, filename) });
    }
    pub unsafe fn Set_Name(this: *mut Self, mut filename: *const c_char) {
        (unsafe {
            let ___dest: *mut c_char = (*this).Name.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(
                ___dest,
                if !(filename).is_null() {
                    filename
                } else {
                    c"".as_ptr()
                },
                ___n,
            )
        });
        (*this).Name
            [((::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as c_char);
    }
    pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        return (unsafe { crate::file_is_available(((*this).Name.as_mut_ptr()).cast_const()) });
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
        return (unsafe {
            crate::file_read(((*this).Name.as_mut_ptr()).cast_const(), buffer, size)
        });
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScenarioClass {
    pub Scenario: i32,
    pub ScenarioName: [c_char; 256],
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_const_char_ptr_ {
    Items: [*const c_char; 128],
    ActiveCount: i32,
}
impl DynamicVectorClass_const_char_ptr_ {
    pub unsafe fn Add(this: *mut Self, object: *const *const c_char) -> i32 {
        if (((*this).ActiveCount) >= (128)) {
            return ((false) as i32);
        }
        (*this).Items[((*this).ActiveCount.postfix_inc()) as usize] = (*object);
        return ((true) as i32);
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn operator_index_4(this: *mut Self, mut index: u32) -> *mut *const c_char {
        return &mut ((*this).Items[(index) as usize]);
    }
    pub unsafe fn operator_index_5(
        this: *const Self,
        mut index: u32,
    ) -> *const *const c_char {
        return &((*this).Items[(index) as usize]);
    }
}
impl Default for DynamicVectorClass_const_char_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_const_char_ptr_ =
                    std::mem::zeroed();

                __v
            }
        }
    }
}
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
}
impl GadgetClass {
pub unsafe fn Get_Next(this: *const Self) -> *mut GadgetClass {
        return (*this).Next;
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = (true as u32);
    }
pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ColorScheme_6))
            as *mut RemapControlType);
    }
pub unsafe fn Add(this: *mut Self, object: *mut GadgetClass) -> *mut GadgetClass {
        let mut ptr: *mut GadgetClass = std::ptr::null_mut();
        ptr = (*object).Next;
        (*object).Next = this;
        (*this).Prev = (object);
        (*this).Next = ptr;
        if !(ptr).is_null() {
            (*ptr).Prev = this;
        }
        (unsafe {
            let _a: i32 = ((*this).CNC_Kind as i32);
            let _b: i32 = ((*object).CNC_Kind as i32);
            let _c: i32 = (*this).X;
            let _d: i32 = (*this).Y;
            let _e: i32 = (*this).Width;
            let _f: i32 = (*this).Height;
            crate::push_event(
                (CNC_Expand_EventKind_CNC_EV_LINK as i32),
                _a,
                _b,
                _c,
                _d,
                _e,
                _f,
                0,
                0,
                std::ptr::null(),
                0,
            )
        });
        return &mut (*(unsafe { GadgetClass::Head_Of_List(this) }));
    }
pub unsafe fn Head_Of_List(this: *mut Self) -> *mut GadgetClass {
        let mut link: *mut GadgetClass = this;
        'loop_: while !((*link).Prev).is_null() {
            link = (*link).Prev;
        }
        return (link);
    }
pub unsafe fn Draw_All(this: *mut Self, mut forced: bool) {
        (unsafe {
            crate::push_event(
                (CNC_Expand_EventKind_CNC_EV_DRAW_ALL as i32),
                if forced { 1 } else { 0 },
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                std::ptr::null(),
                0,
            )
        });
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            // `gadget->Draw_Me(forced)` (`GADGET.CPP:452`): de-virtualised on
            // the observability kind -- 4 is the list, whose override draws
            // entries.
            let mut redrew: i32 = if (*gadget).CNC_Kind == 4 {
                (unsafe {
                    EListClass::Draw_Me(&mut *(gadget as *mut EListClass), forced as i32)
                })
            } else {
                (unsafe { GadgetClass::Draw_Me(&mut *gadget, forced as i32) })
            };
            (unsafe {
                let _a: i32 = (*gadget).X;
                let _b: i32 = (*gadget).Y;
                let _c: i32 = (*gadget).Width;
                let _d: i32 = (*gadget).Height;
                let _f: i32 = ((*gadget).IsToRepaint as i32);
                crate::push_event(
                    (CNC_Expand_EventKind_CNC_EV_VISIT as i32),
                    _a,
                    _b,
                    _c,
                    _d,
                    redrew,
                    _f,
                    0,
                    0,
                    std::ptr::null(),
                    0,
                )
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
unsafe fn Input(&mut self) -> i32 {
        let key: i32 = (unsafe { crate::next_input() });
        (unsafe {
            crate::push_event(
                (CNC_Expand_EventKind_CNC_EV_INPUT as i32),
                (key as i32),
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                std::ptr::null(),
                0,
            )
        });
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
        (&raw mut (*this).ID).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((anon_1_LEFTPRESS as i32) | (anon_1_LEFTRELEASE as i32)) as u32);
        }
        (*this).ID = id;
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
        (*this).CNC_Kind = 1_u32;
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
        // `ToggleClass(...) : ControlClass(id, x, y, w, h,
        //   LEFTPRESS|LEFTRELEASE, true)` from `TOGGLE.CPP:62-68`.
        ControlClass::construct(
            this as *mut ControlClass, id, x, y, w, h,
            ((anon_1_LEFTPRESS as u32) | (anon_1_LEFTRELEASE as u32)), true as i32,
        );
        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));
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
    pub ID: u32,
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
    pub String: *const c_char,
    pub PrintFlags: u16,
    pub IsBlackBorder: u32,
    pub TextID: i32,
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
        // `TextButtonClass(...) : ToggleClass(id, x, y, w, h)`
        // from `TEXTBTN.CPP:140-158`.
        ToggleClass::construct(this as *mut ToggleClass, id, x, y, w, h);
        (&raw mut (*this).String).write(std::ptr::null());
        (&raw mut (*this).PrintFlags).write(0_u16);
        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));
        (&raw mut (*this).TextID).write(0_i32);
        (*this).PrintFlags = style;
        (unsafe { TextButtonClass::Set_Text(this, text, false) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((w) == (-1_i32)) {
                (*this).Width = ((unsafe { crate::string_pixel_width((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height = (((unsafe { crate::font_height() })
                    + (unsafe { crate::font_spacing() }))
                    + (2));
            }
        }
        (*this).CNC_Kind = 3_u32;
        (unsafe {
            let _b: i32 = ((*this).ID as i32);
            let _c: i32 = (*this).X;
            let _d: i32 = (*this).Y;
            let _e: i32 = (*this).Width;
            let _f: i32 = (*this).Height;
            crate::push_event(
                (CNC_Expand_EventKind_CNC_EV_GADGET as i32),
                3,
                _b,
                _c,
                _d,
                _e,
                _f,
                text,
                0,
                std::ptr::null(),
                0,
            )
        });
    }
pub unsafe fn Set_Text(this: *mut Self, mut text: i32, mut resize: bool) {
        if ((text) != (0)) {
            (*this).TextID = text;
            (*this).String = (unsafe { crate::text_string(text) });
            (unsafe { GadgetClass::Flag_To_Redraw(this as *mut TextButtonClass as *mut GadgetClass) });
            if (resize) && (!((*this).String).is_null()) {
                (*this).Width = ((unsafe { crate::string_pixel_width((*this).String) }) + (8));
                (*this).Height = (((unsafe { crate::font_height() })
                    + (unsafe { crate::font_spacing() }))
                    + (2));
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
    pub Next: *mut ListClass,
    pub Prev: *mut ListClass,
    pub CNC_Kind: u32,
    pub ID: u32,

    pub TextFlags: u16,
    pub Tabs: *const i32,
    pub List: DynamicVectorClass_const_char_ptr_,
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
        // `ListClass(...) : ControlClass(id, x, y, w, h,
        //   LEFTPRESS|LEFTRELEASE|KEYBOARD, false)` from `LIST.CPP:79-80`.
        ControlClass::construct(
            this as *mut ControlClass, id as u32, x, y, w, h,
            (((anon_1_LEFTPRESS as i32) | (anon_1_LEFTRELEASE as i32))
                | (anon_1_KEYBOARD as i32)) as u32,
            false as i32,
        );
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
        (*this).LineHeight = (unsafe { crate::line_height() });
        (*this).LineCount = (((h) - (1)) / ((*this).LineHeight));
        (*this).CNC_Kind = 4_u32;
        (unsafe {
            let _b: i32 = ((*this).ID as i32);
            let _c: i32 = (*this).X;
            let _d: i32 = (*this).Y;
            let _e: i32 = (*this).Width;
            let _f: i32 = (*this).Height;
            let _g: i32 = (*this).LineHeight;
            let _h: i32 = (*this).LineCount;
            crate::push_event(
                (CNC_Expand_EventKind_CNC_EV_GADGET as i32),
                4,
                _b,
                _c,
                _d,
                _e,
                _f,
                _g,
                _h,
                std::ptr::null(),
                0,
            )
        });
    }
pub unsafe fn Count(this: *mut Self) -> i32 {
        return (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const (*this).List) });
    }
unsafe fn Add_Item_2(&mut self, mut text: *const c_char) -> i32 {
        if !(text).is_null() {
            (unsafe { DynamicVectorClass_const_char_ptr_::Add(&raw mut self.List, &text) });
            (unsafe { GadgetClass::Flag_To_Redraw((self as *mut ListClass as *mut GadgetClass)) });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            - (1));
    }
unsafe fn Add_Item_3(&mut self, mut text: i32) -> i32 {
        if ((text) != (0)) {
            (unsafe { self.Add_Item_2((unsafe { crate::text_string(text) })) });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            - (1));
    }
pub unsafe fn Get_Item(this: *const Self, mut index: i32) -> *const c_char {
        if ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const (*this).List) }) == (0))
        {
            return std::ptr::null();
        }
        index = if ((index)
            < ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const (*this).List) })
                - (1)))
        {
            index
        } else {
            ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const (*this).List) }) - (1))
        };
        return (*(unsafe {
            DynamicVectorClass_const_char_ptr_::operator_index_5(
                &raw const (*this).List,
                (index as u32),
            )
        }));
    }
pub unsafe fn Current_Item(this: *const Self) -> *const c_char {
        if ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const (*this).List) })
            <= ((*this).SelectedIndex))
        {
            return std::ptr::null();
        }
        return (*(unsafe {
            let _index: u32 = ((*this).SelectedIndex as u32);
            DynamicVectorClass_const_char_ptr_::operator_index_5(&raw const (*this).List, _index)
        }));
    }
unsafe fn Draw_Entry(&mut self, mut index: i32, x: i32, y: i32, width: i32, selected: i32) {
        if (((self.TextFlags as i32) & (anon_0_TPF_6PT_GRAD as i32)) != 0) {
            let mut flags: u16 = self.TextFlags;
            if (selected != 0) {
                flags = (((flags as i32) | (anon_0_TPF_BRIGHT_COLOR as i32)) as u16);
                (unsafe {
                    let _sx: i32 = x;
                    let _sy: i32 = y;
                    let _dx: i32 = (((x) + (width)) - (1));
                    let _dy: i32 = (((y) + (self.LineHeight)) - (1));
                    crate::fill_rect(_sx, _sy, _dx, _dy, 1)
                });
            } else {
                if !(((flags as i32) & (anon_0_TPF_USE_GRAD_PAL as i32)) != 0) {
                    flags = (((flags as i32) | (anon_0_TPF_MEDIUM_COLOR as i32)) as u16);
                }
            }
            (unsafe {
                let _text: *const c_char = (*(unsafe {
                    DynamicVectorClass_const_char_ptr_::operator_index_4(
                        &raw mut self.List,
                        (index as u32),
                    )
                }));
                let _tabs: *const i32 = self.Tabs;
                crate::print_text(
                    _text,
                    (x as u32),
                    (y as u32),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ColorScheme_6))
                        as *mut RemapControlType),
                    0_u32,
                    flags,
                    width,
                    _tabs,
                )
            });
        } else {
            (unsafe {
                let _text: *const c_char = (*(unsafe {
                    DynamicVectorClass_const_char_ptr_::operator_index_4(
                        &raw mut self.List,
                        (index as u32),
                    )
                }));
                let _flag: u16 = self.TextFlags;
                let _tabs: *const i32 = self.Tabs;
                crate::print_text(
                    _text,
                    (x as u32),
                    (y as u32),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ColorScheme_6))
                        as *mut RemapControlType),
                    0_u32,
                    _flag,
                    width,
                    _tabs,
                )
            });
        }
    }
unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        // `GadgetClass::Draw_Me(forced)` (`LIST.CPP:358`), rebound to the base.
        if ((unsafe {
            GadgetClass::Draw_Me(&mut *(self as *mut ListClass as *mut GadgetClass), forced)
        }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_4))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = ((self.X) + (self.Width));
                    let _y2: i32 = ((self.Y) + (self.Height));
                    crate::conditional_hide_mouse(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                let _w: i32 = self.Width;
                let _h: i32 = self.Height;
                crate::draw_box(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_BOX, true)
            });
            if ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }) != 0) {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index) < (self.LineCount)) {
                        'for_body: {
                            let mut line: i32 = ((self.CurrentTopIndex) + (index));
                            if ((unsafe {
                                DynamicVectorClass_const_char_ptr_::Count(&raw const self.List)
                            }) > (line))
                            {
                                (unsafe {
                                    let _index: i32 = line;
                                    let _x: i32 = ((self.X) + (1));
                                    let _y: i32 =
                                        (((self.Y) + ((self.LineHeight) * (index))) + (1));
                                    let _width: i32 = ((self.Width) - (2));
                                    let _selected: i32 = (((line) == (self.SelectedIndex)) as i32);
                                    // `Draw_Entry(...)` (`LIST.CPP:379`), the
                                    // EListClass override this closure instantiates.
                                    EListClass::Draw_Entry(
                                        &mut *(self as *mut ListClass as *mut EListClass),
                                        _index, _x, _y, _width, _selected,
                                    )
                                });
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_4))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { crate::conditional_show_mouse() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}

pub unsafe fn Expansion_CS_Present_26() -> bool {
    return (unsafe { crate::cs_installed() });
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ExpandNames_28_SyncCell<T>(T);
impl<T> std::ops::Deref for ExpandNames_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ExpandNames_28_SyncCell<T> {}
unsafe impl<T> Send for ExpandNames_28_SyncCell<T> {}

unsafe fn __static_init_ExpandNames_28() -> ExpandNames_28_SyncCell<[*const c_char; 17]> {
    ExpandNames_28_SyncCell(unsafe {
        [
            c"SCG20EA".as_ptr(),
            c"SCG21EA".as_ptr(),
            c"SCG22EA".as_ptr(),
            c"SCG23EA".as_ptr(),
            c"SCG24EA".as_ptr(),
            c"SCG26EA".as_ptr(),
            c"SCG27EA".as_ptr(),
            c"SCG28EA".as_ptr(),
            c"SCU31EA".as_ptr(),
            c"SCU32EA".as_ptr(),
            c"SCU33EA".as_ptr(),
            c"SCU34EA".as_ptr(),
            c"SCU35EA".as_ptr(),
            c"SCU36EA".as_ptr(),
            c"SCU37EA".as_ptr(),
            c"SCU38EA".as_ptr(),
            std::ptr::null(),
        ]

    })
}

/// The static, initialised exactly once.
pub static ExpandNames_28: std::sync::OnceLock<ExpandNames_28_SyncCell<[*const c_char; 17]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ExpandNames_28_get() -> &'static [*const c_char; 17] {
    &ExpandNames_28.get_or_init(|| unsafe { __static_init_ExpandNames_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ExpandNames_28_get_mut() -> &'static mut [*const c_char; 17] {
    let cell = ExpandNames_28.get_or_init(|| unsafe { __static_init_ExpandNames_28() });
    &mut (*(cell as *const ExpandNames_28_SyncCell<[*const c_char; 17]> as *mut ExpandNames_28_SyncCell<[*const c_char; 17]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TestNames2_29_SyncCell<T>(T);
impl<T> std::ops::Deref for TestNames2_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TestNames2_29_SyncCell<T> {}
unsafe impl<T> Send for TestNames2_29_SyncCell<T> {}

unsafe fn __static_init_TestNames2_29() -> TestNames2_29_SyncCell<[*const c_char; 18]> {
    TestNames2_29_SyncCell(unsafe {
        [
            c"SCG01EA".as_ptr(),
            c"SCG02EA".as_ptr(),
            c"SCG03EA".as_ptr(),
            c"SCG04EA".as_ptr(),
            c"SCG05EA".as_ptr(),
            c"SCG06EA".as_ptr(),
            c"SCG07EA".as_ptr(),
            c"SCG08EA".as_ptr(),
            c"SCU01EA".as_ptr(),
            c"SCU02EA".as_ptr(),
            c"SCU03EA".as_ptr(),
            c"SCU04EA".as_ptr(),
            c"SCU05EA".as_ptr(),
            c"SCU06EA".as_ptr(),
            c"SCU07EA".as_ptr(),
            c"SCU08EA".as_ptr(),
            c"SCU09EA".as_ptr(),
            std::ptr::null(),
        ]

    })
}

/// The static, initialised exactly once.
pub static TestNames2_29: std::sync::OnceLock<TestNames2_29_SyncCell<[*const c_char; 18]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TestNames2_29_get() -> &'static [*const c_char; 18] {
    &TestNames2_29.get_or_init(|| unsafe { __static_init_TestNames2_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TestNames2_29_get_mut() -> &'static mut [*const c_char; 18] {
    let cell = TestNames2_29.get_or_init(|| unsafe { __static_init_TestNames2_29() });
    &mut (*(cell as *const TestNames2_29_SyncCell<[*const c_char; 18]> as *mut TestNames2_29_SyncCell<[*const c_char; 18]>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EObjectClass {
    pub House: HousesType,
    pub Scenario: i32,
    pub Name: [c_char; 128],
    pub FullName: [c_char; 128],
}
impl Default for EObjectClass {
    fn default() -> Self {
        unsafe {
            EObjectClass {
                House: (0 as c_char),
                Scenario: 0_i32,
                Name: [(0 as c_char); 128],
                FullName: [(0 as c_char); 128],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct EListClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut ListClass,
    pub Prev: *mut ListClass,
    pub CNC_Kind: u32,
    pub ID: u32,

    pub TextFlags: u16,
    pub Tabs: *const i32,
    pub List: DynamicVectorClass_const_char_ptr_,
    pub LineHeight: i32,
    pub LineCount: i32,
    pub IsScrollActive: u32,
    pub SelectedIndex: i32,
    pub CurrentTopIndex: i32,
}
impl EListClass {
    /// `ListClass::Draw_Me` over the identical flattened layout.
    pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        ListClass::Draw_Me(&mut *(self as *mut EListClass as *mut ListClass), forced)
    }

    /// `ListClass::Count` over the identical flattened layout.
    pub unsafe fn Count(this: *mut Self) -> i32 {
        ListClass::Count(this as *mut ListClass)
    }

    /// `ListClass::Add_Item(char const *)` over the identical flattened layout.
    pub unsafe fn Add_Item_2(this: *mut Self, text: *const c_char) -> i32 {
        ListClass::Add_Item_2(&mut *(this as *mut ListClass), text)
    }

    /// `ListClass::Add_Item(int)` over the identical flattened layout.
    pub unsafe fn Add_Item_3(this: *mut Self, text: i32) -> i32 {
        ListClass::Add_Item_3(&mut *(this as *mut ListClass), text)
    }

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
        // `EListClass(...) : ListClass(id, x, y, w, h, flags, up, down)`
        // from `EXPAND.CPP:330-333`; the flattened layout is identical.
        ListClass::construct(
            this as *mut ListClass, id, x, y, w, h, flags, up, down,
        );
    }
unsafe fn Add_Object(&mut self, obj: *mut EObjectClass) -> i32 {
        (unsafe {
            let _a: i32 = (*obj).Scenario;
            let _b: i32 = ((*obj).House as i32);
            let _data: *const c_void = ((*obj).Name.as_mut_ptr() as *const c_void);
            let _length: i32 =
                (((cnc_strlen(((*obj).Name.as_mut_ptr()).cast_const())) as i32) + (1));
            crate::push_event(
                (CNC_Expand_EventKind_CNC_EV_ITEM as i32),
                _a,
                _b,
                0,
                0,
                0,
                0,
                0,
                0,
                _data,
                _length,
            )
        });
        (unsafe {
            let _a: i32 = (*obj).Scenario;
            let _data: *const c_void =
                ((*obj).FullName.as_mut_ptr() as *const c_void);
            let _length: i32 =
                (((cnc_strlen(((*obj).FullName.as_mut_ptr()).cast_const())) as i32) + (1));
            crate::push_event(
                (CNC_Expand_EventKind_CNC_EV_ITEM_NAME as i32),
                _a,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                _data,
                _length,
            )
        });
        return (unsafe { EListClass::Add_Item_2(self, (obj as *const c_char)) });
    }
unsafe fn Get_Object(&self, mut index: i32) -> *mut EObjectClass {
        return ((unsafe { ListClass::Get_Item(self as *const EListClass as *const ListClass, index) })
            as *mut EObjectClass);
    }
unsafe fn Current_Object(&mut self) -> *mut EObjectClass {
        return ((unsafe { ListClass::Current_Item(self as *mut EListClass as *const ListClass) })
            as *mut EObjectClass);
    }
unsafe fn Draw_Entry(&mut self, mut index: i32, x: i32, y: i32, width: i32, selected: i32) {
        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
        let scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        let mut text: i32 = 0;
        if (((*(unsafe { self.Get_Object(index) })).House as i32) == (HousesType_HOUSE_GOOD as i32))
        {
            text = 473;
        } else {
            text = 474;
        }
        (unsafe {
            cnc_sprintf(
                buffer.as_mut_ptr(),
                c"%s: %s".as_ptr(),
                Box::new([
                    crate::libcshim::CrtArg::Str(unsafe { crate::text_string(text) }),
                    crate::libcshim::CrtArg::Str(
                        (*(unsafe { self.Get_Object(index) })).Name.as_mut_ptr(),
                    ),
                ]),
            )
        });
        let mut flags: u16 = self.TextFlags;
        if (selected != 0) {
            flags = (((flags as i32) | (anon_0_TPF_BRIGHT_COLOR as i32)) as u16);
            (unsafe {
                let _sx: i32 = x;
                let _sy: i32 = y;
                let _dx: i32 = (((x) + (width)) - (1));
                let _dy: i32 = (((y) + (self.LineHeight)) - (1));
                crate::fill_rect(_sx, _sy, _dx, _dy, 1)
            });
        } else {
            if !(((flags as i32) & (anon_0_TPF_USE_GRAD_PAL as i32)) != 0) {
                flags = (((flags as i32) | (anon_0_TPF_MEDIUM_COLOR as i32)) as u16);
            }
        }
        (unsafe {
            crate::print_text(
                (buffer.as_mut_ptr()).cast_const(),
                (((x) + (100)) as u32),
                (y as u32),
                scheme,
                0_u32,
                (((flags as i32) & (!((anon_0_TPF_CENTER) as i32))) as u16),
                width,
                self.Tabs,
            )
        });
    }
unsafe fn Add_Item_6(&mut self, mut text: *const c_char) -> i32 {
        return (unsafe { EListClass::Add_Item_2(self, text) });
    }
unsafe fn Add_Item_7(&mut self, mut text: i32) -> i32 {
        return (unsafe { EListClass::Add_Item_3(self, text) });
    }
unsafe fn Current_Item(&self) -> *const c_char {
        return (unsafe { ListClass::Current_Item(self as *const EListClass as *const ListClass) });
    }
unsafe fn Get_Item(&self, mut index: i32) -> *const c_char {
        return (unsafe { ListClass::Get_Item(self as *const EListClass as *const ListClass, index) });
    }
}
pub unsafe fn Expansion_Dialog_31() -> bool {
    let mut buttons: *mut GadgetClass = std::ptr::null_mut();
    let mut ok: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut ok,
            200_u32,
            37,
            ((((anon_0_TPF_CENTER as i32) | (anon_0_TPF_6PT_GRAD as i32))
                | (anon_0_TPF_NOSHADOW as i32)) as u16),
            ((((640) - (560)) / (2)) + (40)),
            (((((400) - (300)) / (2)) + (300)) - (50)),
            -1_i32,
            -1_i32,
            (false as i32)
        );
    let mut cancel: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut cancel,
            201_u32,
            27,
            ((((anon_0_TPF_CENTER as i32) | (anon_0_TPF_6PT_GRAD as i32))
                | (anon_0_TPF_NOSHADOW as i32)) as u16),
            (((((640) - (560)) / (2)) + (560)) - (85)),
            (((((400) - (300)) / (2)) + (300)) - (50)),
            -1_i32,
            -1_i32,
            (false as i32)
        );
    let mut list: EListClass = std::mem::zeroed();
    EListClass::construct(&raw mut list,
            202,
            ((((640) - (560)) / (2)) + (35)),
            ((((400) - (300)) / (2)) + (30)),
            ((560) - (70)),
            ((300) - (85)),
            ((((anon_0_TPF_CENTER as i32) | (anon_0_TPF_6PT_GRAD as i32))
                | (anon_0_TPF_NOSHADOW as i32)) as u16),
            (unsafe { crate::mfcd_retrieve(c"BTN-UP.SHP".as_ptr(),) }),
            (unsafe { crate::mfcd_retrieve(c"BTN-DN.SHP".as_ptr(),) })
        );
    buttons = (&mut ok as *mut TextButtonClass as *mut GadgetClass);
    (unsafe { GadgetClass::Add(
            &raw mut cancel as *mut TextButtonClass as *mut GadgetClass,
            &mut (*buttons),
        ) });
    (unsafe { GadgetClass::Add(
            &raw mut list as *mut EListClass as *mut GadgetClass,
            &mut (*buttons),
        ) });
    let mut file: CCFileClass = std::mem::zeroed();
    let mut buffer: [c_char; 128] = [(0 as c_char); 128];
    let mut buffer2: [c_char; 128] = [(0 as c_char); 128];
    let mut sbuffer: *mut c_char =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_5));
    {
        let mut index: i32 = 20;
        'loop_: while ((index) < (36)) {
            'for_body: {
                (unsafe {
                    cnc_strcpy(
                        buffer.as_mut_ptr(),
                        (*ExpandNames_28_get_mut())
                            [((index) - (20)) as usize],
                    )
                });
                (unsafe {
                    cnc_strcpy(
                        buffer2.as_mut_ptr(),
                        (*ExpandNames_28_get_mut())
                            [((index) - (20)) as usize],
                    )
                });
                if buffer[0] == 0 {
                    break 'loop_;
                }
                (unsafe { crate::strcat(buffer.as_mut_ptr(), c".INI".as_ptr()) });
                (unsafe { crate::strcat(buffer2.as_mut_ptr(), c".INI".as_ptr()) });
                (unsafe {
                    crate::set_scenario_name(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_13)),
                        (buffer.as_mut_ptr()).cast_const(),
                    )
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_13)).Scenario = index;
                (unsafe {
                    CCFileClass::Set_Name(&raw mut file, (buffer.as_mut_ptr()).cast_const())
                });
                if ((unsafe { CCFileClass::Is_Available(&raw mut file, (false as i32)) }) != 0) {
                    let mut obj: *mut EObjectClass =
                        (Box::leak(Box::new(<EObjectClass>::default())) as *mut EObjectClass);
                    'switch: {
                        match { (buffer[(2) as usize] as i32) } {
                            __v if __v == (('G' as c_char) as i32)
                                || __v == (('g' as c_char) as i32) =>
                            {
                                (unsafe {
                                    CCFileClass::Read(
                                        &raw mut file,
                                        (sbuffer as *mut c_void),
                                        2000,
                                    )
                                });
                                (*sbuffer.offset((2000) as isize)) = ('\r' as c_char);
                                (*sbuffer.offset(((2000) + (1)) as isize)) = ('\n' as c_char);
                                (*sbuffer.offset(((2000) + (2)) as isize)) = ('\0' as c_char);
                                (unsafe {
                                    let _retbuffer: *mut c_char = buffer.as_mut_ptr();
                                    let _retlen: i32 =
                                        (::std::mem::size_of::<[c_char; 128]>() as i32);
                                    WWGetPrivateProfileString_9(
                                        c"Basic".as_ptr(),
                                        c"Name".as_ptr(),
                                        c"x".as_ptr(),
                                        _retbuffer,
                                        _retlen,
                                        sbuffer,
                                    )
                                });
                                (unsafe {
                                    cnc_strcpy(
                                        (*obj).Name.as_mut_ptr(),
                                        (buffer.as_mut_ptr()).cast_const(),
                                    )
                                });
                                (unsafe {
                                    cnc_strcpy(
                                        (*obj).FullName.as_mut_ptr(),
                                        (buffer2.as_mut_ptr()).cast_const(),
                                    )
                                });
                                (*obj).House = HousesType_HOUSE_GOOD;
                                (*obj).Scenario = index;
                                (unsafe { list.Add_Object(obj) });
                                break 'switch;
                            }
                            __v if __v == (('U' as c_char) as i32)
                                || __v == (('u' as c_char) as i32) =>
                            {
                                (unsafe {
                                    CCFileClass::Read(
                                        &raw mut file,
                                        (sbuffer as *mut c_void),
                                        2000,
                                    )
                                });
                                (*sbuffer.offset((2000) as isize)) = ('\r' as c_char);
                                (*sbuffer.offset(((2000) + (1)) as isize)) = ('\n' as c_char);
                                (*sbuffer.offset(((2000) + (2)) as isize)) = ('\0' as c_char);
                                (unsafe {
                                    let _retbuffer: *mut c_char = buffer.as_mut_ptr();
                                    let _retlen: i32 =
                                        (::std::mem::size_of::<[c_char; 128]>() as i32);
                                    WWGetPrivateProfileString_9(
                                        c"Basic".as_ptr(),
                                        c"Name".as_ptr(),
                                        c"x".as_ptr(),
                                        _retbuffer,
                                        _retlen,
                                        sbuffer,
                                    )
                                });
                                (unsafe {
                                    cnc_strcpy(
                                        (*obj).Name.as_mut_ptr(),
                                        (buffer.as_mut_ptr()).cast_const(),
                                    )
                                });
                                (unsafe {
                                    cnc_strcpy(
                                        (*obj).FullName.as_mut_ptr(),
                                        (buffer2.as_mut_ptr()).cast_const(),
                                    )
                                });
                                (*obj).House = HousesType_HOUSE_BAD;
                                (*obj).Scenario = index;
                                (unsafe { list.Add_Object(obj) });
                                break 'switch;
                            }
                            _ => {
                                break 'switch;
                            }
                        }
                    };
                }
            }
            index.postfix_inc();
        }
    }
    (unsafe {
        crate::set_logic_page(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2)))
    });
    let mut recalc: bool = true;
    let mut display: bool = true;
    let mut process: bool = true;
    let mut okval: bool = true;
    'loop_: while process {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_7)).SurfacesRestored != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_7)).SurfacesRestored = 0;
            display = true;
        }
        (unsafe { crate::call_back() });
        if display {
            display = false;
            (unsafe { crate::hide_mouse() });
            (unsafe { crate::load_title_page(false) });
            (unsafe {
                crate::palette_set(0)
            });
            (unsafe { crate::dialog_box((((640) - (560)) / (2)), (((400) - (300)) / (2)), 560, 300) });
            (unsafe {
                crate::draw_caption(362, (((640) - (560)) / (2)), (((400) - (300)) / (2)), 560)
            });
            (unsafe { GadgetClass::Draw_All(&raw mut (*buttons), true) });
            (unsafe { crate::show_mouse() });
        }
        let mut input: i32 = (unsafe { (*buttons).Input() });
        'switch: {
            match { input } {
                __v if __v == ((200) | (32768)) => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_14)) =
                        (*(unsafe { list.Current_Object() })).House;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_13)).Scenario =
                        (*(unsafe { list.Current_Object() })).Scenario;
                    (unsafe {
                        cnc_strcpy(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_13))
                                .ScenarioName
                                .as_mut_ptr(),
                            ((*(unsafe { list.Current_Object() })).FullName.as_mut_ptr())
                                .cast_const(),
                        )
                    });
                    process = false;
                    okval = true;
                    break 'switch;
                }
                __v if __v == 27 || __v == ((201) | (32768)) => {
                    process = false;
                    okval = false;
                    break 'switch;
                }
                __v if __v == (13) => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_14)) =
                        (*(unsafe { list.Current_Object() })).House;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_13)).Scenario =
                        (*(unsafe { list.Current_Object() })).Scenario;
                    (unsafe {
                        cnc_strcpy(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_13))
                                .ScenarioName
                                .as_mut_ptr(),
                            ((*(unsafe { list.Current_Object() })).FullName.as_mut_ptr())
                                .cast_const(),
                        )
                    });
                    process = false;
                    okval = true;
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
    {
        let mut index: i32 = 0;
        'loop_: while ((index) < (unsafe { EListClass::Count(&raw mut list) })) {
            'for_body: {
                {
                    let mut __p = (unsafe { list.Get_Object(index) });
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
            index.postfix_inc();
        }
    }
    return (okval);
}

// The extern closure globals of `EXPAND.CPP` (`EXTERNS.H`, `SCENARIO.H`),
// supplied here because cpp2rust emits them as lazy statics with no
// definition. They are the harness-visible state: `Scenario`, `ScenarioName`
// and `Whom` are what the accept/cancel branches write.
static mut EXPAND_SHAPE_STORAGE: [c_char; 4096] = [0; 4096];

pub static mut SeenBuff_2: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| GraphicViewPortClass {
        Width: 320,
        Height: 200,
    });
pub static mut LogicPage_4: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
    });
pub static mut _ShapeBuffer_5: std::cell::LazyCell<*mut c_char> =
    std::cell::LazyCell::new(|| unsafe { &raw mut EXPAND_SHAPE_STORAGE as *mut c_char });
pub static mut CNC_ColorScheme_6: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| RemapControlType::default());
pub static mut AllSurfaces_7: std::cell::LazyCell<SurfaceMonitorClass> =
    std::cell::LazyCell::new(|| SurfaceMonitorClass { SurfacesRestored: 0 });
pub static mut CCPalette_8: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| PaletteClass {});
pub static mut Scen_13: std::cell::LazyCell<ScenarioClass> =
    std::cell::LazyCell::new(|| ScenarioClass {
        Scenario: 0,
        ScenarioName: [0; 256],
    });
pub static mut Whom_14: std::cell::LazyCell<HousesType> =
    std::cell::LazyCell::new(|| HousesType_HOUSE_GOOD);

// Stable entry aliases: the translator's numeric suffixes shift when the
// closure changes; the wrapper and the parity tests call these names.
pub unsafe fn cnc_expand_entry_present() -> bool {
    Expansion_CS_Present_26()
}
pub unsafe fn cnc_expand_entry_dialog() -> bool {
    Expansion_Dialog_31()
}

pub unsafe fn __cpp2rust_init_globals() {
    *ExpandNames_28_get();
    *TestNames2_29_get();
}
