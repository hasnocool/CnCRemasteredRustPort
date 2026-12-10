extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct FileClass {
    pub FileName: [libc::c_char; 256],
}
impl FileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).FileName).write([(0 as libc::c_char); 256]);
        (*this).FileName[(0) as usize] = ('\0' as libc::c_char);
        if !(filename).is_null() {
            (unsafe {
                libc::snprintf(
                    (*this).FileName.as_mut_ptr() as *mut libc::c_char,
                    ::std::mem::size_of::<[libc::c_char; 256]>() as usize,
                    c"%s".as_ptr() as *const libc::c_char,
                    (filename),
                )
            });
        }
    }
}
impl DefaultConstructibleUnsafe for FileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).FileName).write([(0 as libc::c_char); 256]);
        (*this).FileName[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for FileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FileClass = <FileClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(*const libc::c_char , construct, value)]
pub struct RawFileClass {}
impl RawFileClass {
    pub unsafe fn construct(this: *mut Self, mut filename: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            .RawFileCtorCalls
            .postfix_inc();
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                    .LastRawFileName
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 256]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                ((*this).FileName.as_mut_ptr()),
            )
        });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct INIClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GadgetClass {
    pub IsPressed: bool,
    pub OnOff: i32,
}
impl GadgetClass {
    pub unsafe fn Turn_On(this: *mut Self) {
        (*this).OnOff = 1;
    }
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).OnOff = 0;
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {}
    pub unsafe fn Flag_List_To_Redraw(this: *mut Self) {}
    pub unsafe fn Draw_Me(this: *mut Self, mut forced: bool) {}
    pub unsafe fn Get_Color_Scheme() -> i32 {
        return 0;
    }
}
impl DefaultConstructibleUnsafe for GadgetClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsPressed).write(false);
        (&raw mut (*this).OnOff).write(0);
    }
}
impl Default for GadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GadgetClass = <GadgetClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn stricmp_1(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { tolower_2((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { tolower_2((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((((*a) as u8) as i32) - (((*b) as u8) as i32));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TextButtonClass {
    pub ButtonId: i32,
    pub TextId: i32,
    pub TextHash: i64,
    pub X: i32,
    pub Y: i32,
    pub W: i32,
    pub H: i32,
}
impl TextButtonClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut id: i32,
        mut text: i32,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).TextId).write(text);
        (&raw mut (*this).TextHash).write(0_i64);
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).W).write(w);
        (&raw mut (*this).H).write(h);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            .TextButtonCtorCalls
            .postfix_inc();
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut id: i32,
        mut text: *const libc::c_char,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).TextId).write(-1_i32);
        (&raw mut (*this).TextHash).write((unsafe { hash_cstr_3(text) }));
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).W).write(w);
        (&raw mut (*this).H).write(h);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            .TextButtonCtorCalls
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct ListClass {
    pub ButtonId: i32,
    pub SelectedIndex: i32,
    pub ItemCount: i32,
    pub LastItem: [libc::c_char; 128],
}
impl ListClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: i32,
        mut up: *const ::libc::c_void,
        mut down: *const ::libc::c_void,
    ) {
        (&raw mut (*this).ButtonId).write(id);
        (&raw mut (*this).SelectedIndex).write(0);
        (&raw mut (*this).ItemCount).write(0);
        (&raw mut (*this).LastItem).write([(0 as libc::c_char); 128]);
        (*this).LastItem[(0) as usize] = ('\0' as libc::c_char);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            .ListCtorCalls
            .postfix_inc();
    }
    pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
    }
    pub unsafe fn Current_Index(this: *mut Self) -> i32 {
        return (*this).SelectedIndex;
    }
}
impl Default for ListClass {
    fn default() -> Self {
        unsafe { <ListClass>::zero_init() }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct MFCD {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct PaletteClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct GraphicBufferClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct KeyboardClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct ThemeClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AllSurfacesClass {
    pub SurfacesRestored: bool,
}
impl DefaultConstructibleUnsafe for AllSurfacesClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SurfacesRestored).write(false);
    }
}
impl Default for AllSurfacesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AllSurfacesClass = <AllSurfacesClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct MpgsetStubRecord {
    pub IniLoadResult: i32,
    pub IniDeviceValue: [libc::c_char; 256],
    pub IniGetStringCalls: i32,
    pub LastGetSection: [libc::c_char; 64],
    pub LastGetKey: [libc::c_char; 64],
    pub IniPutStringCalls: i32,
    pub LastPutSection: [libc::c_char; 64],
    pub LastPutKey: [libc::c_char; 64],
    pub LastPutValue: [libc::c_char; 256],
    pub IniSaveCalls: i32,
    pub LoadTitleCalls: i32,
    pub DialogBoxCalls: i32,
    pub LastBoxX: i32,
    pub LastBoxY: i32,
    pub LastBoxW: i32,
    pub LastBoxH: i32,
    pub DrawCaptionCalls: i32,
    pub LastCaption: [libc::c_char; 64],
    pub FancyCalls: i32,
    pub LastFancyText: i32,
    pub LastFancyX: i32,
    pub LastFancyY: i32,
    pub LastFancyFore: i32,
    pub LastFancyBack: i32,
    pub LastFancyFlags: i32,
    pub HideMouseCalls: i32,
    pub ShowMouseCalls: i32,
    pub KeyboardClearCalls: i32,
    pub SetLogicPageCalls: i32,
    pub MFCDCalls: i32,
    pub LastMFCDName: [libc::c_char; 64],
    pub CallBackCalls: i32,
    pub ThemeFadeCalls: i32,
    pub QueueSongCalls: i32,
    pub LastSong: i32,
    pub VisibleClearCalls: i32,
    pub PaletteSetCalls: i32,
    pub InputCalls: i32,
    pub InputSeq: [i32; 16],
    pub InputSeqLen: i32,
    pub InputPos: i32,
    pub RawFileCtorCalls: i32,
    pub LastRawFileName: [libc::c_char; 256],
    pub TextButtonCtorCalls: i32,
    pub ListCtorCalls: i32,
    pub AddTailCalls: i32,
    pub AddItemCalls: i32,
    pub LastItem: [libc::c_char; 128],
    pub FlagListRedrawCalls: i32,
}
impl Default for MpgsetStubRecord {
    fn default() -> Self {
        unsafe {
            MpgsetStubRecord {
                IniLoadResult: 0_i32,
                IniDeviceValue: [(0 as libc::c_char); 256],
                IniGetStringCalls: 0_i32,
                LastGetSection: [(0 as libc::c_char); 64],
                LastGetKey: [(0 as libc::c_char); 64],
                IniPutStringCalls: 0_i32,
                LastPutSection: [(0 as libc::c_char); 64],
                LastPutKey: [(0 as libc::c_char); 64],
                LastPutValue: [(0 as libc::c_char); 256],
                IniSaveCalls: 0_i32,
                LoadTitleCalls: 0_i32,
                DialogBoxCalls: 0_i32,
                LastBoxX: 0_i32,
                LastBoxY: 0_i32,
                LastBoxW: 0_i32,
                LastBoxH: 0_i32,
                DrawCaptionCalls: 0_i32,
                LastCaption: [(0 as libc::c_char); 64],
                FancyCalls: 0_i32,
                LastFancyText: 0_i32,
                LastFancyX: 0_i32,
                LastFancyY: 0_i32,
                LastFancyFore: 0_i32,
                LastFancyBack: 0_i32,
                LastFancyFlags: 0_i32,
                HideMouseCalls: 0_i32,
                ShowMouseCalls: 0_i32,
                KeyboardClearCalls: 0_i32,
                SetLogicPageCalls: 0_i32,
                MFCDCalls: 0_i32,
                LastMFCDName: [(0 as libc::c_char); 64],
                CallBackCalls: 0_i32,
                ThemeFadeCalls: 0_i32,
                QueueSongCalls: 0_i32,
                LastSong: 0_i32,
                VisibleClearCalls: 0_i32,
                PaletteSetCalls: 0_i32,
                InputCalls: 0_i32,
                InputSeq: [0_i32; 16],
                InputSeqLen: 0_i32,
                InputPos: 0_i32,
                RawFileCtorCalls: 0_i32,
                LastRawFileName: [(0 as libc::c_char); 256],
                TextButtonCtorCalls: 0_i32,
                ListCtorCalls: 0_i32,
                AddTailCalls: 0_i32,
                AddItemCalls: 0_i32,
                LastItem: [(0 as libc::c_char); 128],
                FlagListRedrawCalls: 0_i32,
            }
        }
    }
}
pub static mut record_0: std::cell::LazyCell<MpgsetStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <MpgsetStubRecord>::default() });
pub static mut KeyboardInstance_10: std::cell::LazyCell<KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe { <KeyboardClass>::default() });
pub static mut SeenBuffStorage_11: std::cell::LazyCell<[libc::c_char; 8]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 8] });
pub static mut CCPalette_4: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe { <PaletteClass>::default() });
pub static mut VisiblePage_5: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicBufferClass>::default() });
pub static mut SeenBuff_6: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe {
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuffStorage_11)).as_mut_ptr()
            as *mut ::libc::c_void)
    });
pub static mut Keyboard_7: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_10))
            as *mut KeyboardClass)
    });
pub static mut Theme_8: std::cell::LazyCell<ThemeClass> =
    std::cell::LazyCell::new(|| unsafe { <ThemeClass>::default() });
pub static mut AllSurfaces_9: std::cell::LazyCell<AllSurfacesClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AllSurfacesClass = <AllSurfacesClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub unsafe fn hash_cstr_3(mut s: *const libc::c_char) -> i64 {
    let mut h: u64 = 5381_u64;
    if !(s).is_null() {
        {
            let mut p: *const u8 = (s as *const u8);
            'loop_: while ((*p) != 0) {
                'for_body: {
                    h = ((h).wrapping_mul(33_u64)).wrapping_add(((*p) as u64));
                }
                p.postfix_inc();
            }
        }
    }
    return (h as i64);
}
impl FileClass {}
impl RawFileClass {}
impl INIClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).IniLoadResult) != (0));
    }
}
impl INIClass {
    pub unsafe fn Get_String(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut key: *const libc::c_char,
        mut def: *const libc::c_char,
        mut buffer: *mut libc::c_char,
        mut size: u32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            .IniGetStringCalls
            .postfix_inc();
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                    .LastGetSection
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (if !(section).is_null() {
                    section
                } else {
                    c"".as_ptr()
                }),
            )
        });
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                    .LastGetKey
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (if !(key).is_null() { key } else { c"".as_ptr() }),
            )
        });
        if (!(buffer).is_null()) && ((size) > (0_u32)) {
            let mut src: *const libc::c_char =
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).IniDeviceValue
                    [(0) as usize]
                    != 0)
                {
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                        .IniDeviceValue
                        .as_mut_ptr())
                    .cast_const()
                } else {
                    (if !(def).is_null() { def } else { c"".as_ptr() })
                };
            (unsafe {
                libc::snprintf(
                    buffer as *mut libc::c_char,
                    (size as usize) as usize,
                    c"%s".as_ptr() as *const libc::c_char,
                    (src),
                )
            });
        }
    }
}
impl INIClass {
    pub unsafe fn Put_String(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut key: *const libc::c_char,
        mut value: *const libc::c_char,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            .IniPutStringCalls
            .postfix_inc();
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                    .LastPutSection
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (if !(section).is_null() {
                    section
                } else {
                    c"".as_ptr()
                }),
            )
        });
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                    .LastPutKey
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (if !(key).is_null() { key } else { c"".as_ptr() }),
            )
        });
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                    .LastPutValue
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 256]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (if !(value).is_null() {
                    value
                } else {
                    c"".as_ptr()
                }),
            )
        });
    }
}
impl INIClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            .IniSaveCalls
            .postfix_inc();
    }
}
impl GadgetClass {
    pub unsafe fn Input(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            .InputCalls
            .postfix_inc();
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).InputPos)
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).InputSeqLen))
        {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).InputSeq
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                    .InputPos
                    .postfix_inc()) as usize];
        }
        return 27;
    }
}
impl GadgetClass {
    pub unsafe fn Add_Tail(this: *mut Self, gadget: *mut GadgetClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            .AddTailCalls
            .postfix_inc();
    }
}
impl TextButtonClass {}
impl TextButtonClass {}
impl ListClass {}
impl ListClass {
    pub unsafe fn Add_Item(this: *mut Self, mut item: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            .AddItemCalls
            .postfix_inc();
        (*this).ItemCount.postfix_inc();
        (unsafe {
            libc::snprintf(
                (*this).LastItem.as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 128]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (if !(item).is_null() {
                    item
                } else {
                    c"".as_ptr()
                }),
            )
        });
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                    .LastItem
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 128]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (if !(item).is_null() {
                    item
                } else {
                    c"".as_ptr()
                }),
            )
        });
    }
}
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const libc::c_char) -> *const ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            .MFCDCalls
            .postfix_inc();
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                    .LastMFCDName
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (if !(filename).is_null() {
                    filename
                } else {
                    c"".as_ptr()
                }),
            )
        });
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuffStorage_11)).as_mut_ptr()
            as *const ::libc::c_void);
    }
}
impl PaletteClass {
    pub unsafe fn Set(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            .PaletteSetCalls
            .postfix_inc();
    }
}
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            .VisibleClearCalls
            .postfix_inc();
    }
}
impl KeyboardClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            .KeyboardClearCalls
            .postfix_inc();
    }
}
impl ThemeClass {
    pub unsafe fn Fade_Out(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            .ThemeFadeCalls
            .postfix_inc();
    }
}
impl ThemeClass {
    pub unsafe fn Queue_Song(this: *mut Self, mut theme: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            .QueueSongCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).LastSong = theme;
    }
}
pub unsafe fn Set_Logic_Page_12(mut page: *mut ::libc::c_void) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .SetLogicPageCalls
        .postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_6));
}
pub unsafe fn Fancy_Text_Print_13(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut fore: i32,
    mut back: i32,
    mut flags: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .FancyCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).LastFancyText = text;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).LastFancyX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).LastFancyY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).LastFancyFore = fore;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).LastFancyBack = back;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).LastFancyFlags = flags;
}
pub unsafe fn Dialog_Box_14(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .DialogBoxCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).LastBoxX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).LastBoxY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).LastBoxW = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).LastBoxH = h;
}
pub unsafe fn Draw_Caption_15(mut text: *const libc::c_char, mut x: i32, mut y: i32, mut w: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .DrawCaptionCalls
        .postfix_inc();
    (unsafe {
        libc::snprintf(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                .LastCaption
                .as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            c"%s".as_ptr() as *const libc::c_char,
            (if !(text).is_null() {
                text
            } else {
                c"".as_ptr()
            }),
        )
    });
}
pub unsafe fn Load_Title_Page_16(mut forced: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .LoadTitleCalls
        .postfix_inc();
}
pub unsafe fn Hide_Mouse_17() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_18() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Call_Back_19() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn CNC_MPGSET_Record_Get_20() -> *mut MpgsetStubRecord {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
        as *mut MpgsetStubRecord);
}
pub unsafe fn CNC_MPGSET_Record_Reset_21() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            as *mut MpgsetStubRecord) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MpgsetStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
            as *mut MpgsetStubRecord) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_9))
            as *mut AllSurfacesClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<AllSurfacesClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_9))
            as *mut AllSurfacesClass) as *mut ::libc::c_void)
    };
}
pub unsafe fn CNC_MPGSET_IniLoad_Set_22(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).IniLoadResult = result;
}
pub unsafe fn CNC_MPGSET_IniDevice_Set_23(mut value: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).IniDeviceValue[(0) as usize] =
        ('\0' as libc::c_char);
    if !(value).is_null() {
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0))
                    .IniDeviceValue
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 256]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (value),
            )
        });
    }
}
pub unsafe fn CNC_MPGSET_Input_Set_24(mut index: i32, mut keynum: i32) {
    if ((index) >= (0)) && ((index) < (16)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).InputSeq[(index) as usize] =
            keynum;
        if (((index) + (1))
            > ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).InputSeqLen))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).InputSeqLen =
                ((index) + (1));
        }
    }
}
pub unsafe fn CNC_MPGSET_Input_Clear_25() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).InputSeqLen = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_0)).InputPos = 0;
}
pub unsafe fn CNC_MPGSET_Surfaces_Set_26(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_9)).SurfacesRestored =
        ((value) != (0));
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(*const libc::c_char , construct_1, value)]
#[cpp_from(FileClass, construct_2, mut_ptr)]
pub struct MPGSettings {
    pub mDeviceName: *mut libc::c_char,
}
impl MPGSettings {
    pub unsafe fn construct_1(this: *mut Self, mut deviceName: *const libc::c_char) {
        (&raw mut (*this).mDeviceName).write(std::ptr::null_mut());
        (unsafe { MPGSettings::SetDeviceName(this, deviceName) });
    }
    pub unsafe fn construct_2(this: *mut Self, file: *mut FileClass) {
        (&raw mut (*this).mDeviceName).write(std::ptr::null_mut());
        let mut ini: INIClass = <INIClass>::default();
        let mut buffer: [libc::c_char; 256] = [(0 as libc::c_char); 256];
        let mut device: *mut libc::c_char = std::ptr::null_mut();
        buffer[(0) as usize] = ('\0' as libc::c_char);
        if (unsafe { INIClass::Load(&raw mut ini, file) }) {
            (unsafe {
                let _buffer: *mut libc::c_char = buffer.as_mut_ptr();
                let _size: u32 = (::std::mem::size_of::<[libc::c_char; 256]>() as u32);
                INIClass::Get_String(
                    &raw mut ini,
                    c"MovieSettings".as_ptr(),
                    c"Device".as_ptr(),
                    c"Default".as_ptr(),
                    _buffer,
                    _size,
                )
            });
        }
        if ((libc::strlen((buffer.as_mut_ptr()).cast_const())) != (0_usize))
            && ((unsafe { stricmp_1((buffer.as_mut_ptr()).cast_const(), c"Default".as_ptr()) })
                != (0))
        {}
        (unsafe { MPGSettings::SetDeviceName(this, (device).cast_const()) });
    }
    pub unsafe fn GetDeviceName(this: *const Self) -> *const libc::c_char {
        return ((*this).mDeviceName).cast_const();
    }
}
impl MPGSettings {}
impl MPGSettings {}
impl DestructibleUnsafe for MPGSettings {
    unsafe fn destroy(this: *mut Self) {
        if !((*this).mDeviceName).is_null() {
            libcc2rs::free_unsafe(((*this).mDeviceName as *mut ::libc::c_void));
        }
    }
}
impl MPGSettings {
    pub unsafe fn SetDeviceName(this: *mut Self, mut deviceName: *const libc::c_char) {
        if !((*this).mDeviceName).is_null() {
            libcc2rs::free_unsafe(((*this).mDeviceName as *mut ::libc::c_void));
        }
        (*this).mDeviceName = std::ptr::null_mut();
        if !(deviceName).is_null() {
            (*this).mDeviceName = libcc2rs::strdup_unsafe(deviceName);
        }
    }
}
impl MPGSettings {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        let mut ini: INIClass = <INIClass>::default();
        if (unsafe { INIClass::Load(&raw mut ini, file) }) {
            let mut device: *const libc::c_char =
                (unsafe { MPGSettings::GetDeviceName((this).cast_const()) });
            if !(device).is_null() {
                (unsafe {
                    INIClass::Put_String(
                        &raw mut ini,
                        c"MovieSettings".as_ptr(),
                        c"Device".as_ptr(),
                        device,
                    )
                });
            } else {
                (unsafe {
                    INIClass::Put_String(
                        &raw mut ini,
                        c"MovieSettings".as_ptr(),
                        c"Device".as_ptr(),
                        c"Default".as_ptr(),
                    )
                });
            }
            (unsafe { INIClass::Save(&raw mut ini, file) });
            return true;
        }
        return false;
    }
}
impl MPGSettings {
    pub unsafe fn Dialog(this: *mut Self) {
        let mut d_dialog_w: i32 = ((200) * (2));
        let mut d_dialog_h: i32 = ((100) * (2));
        let mut d_dialog_x: i32 = ((((320) * (2)) - (d_dialog_w)) / (2));
        let mut d_dialog_y: i32 = ((70) * (2));
        let mut d_dialog_cx: i32 = ((d_dialog_x) + ((d_dialog_w) / (2)));
        let mut d_txt6_h: i32 = ((7) * (2));
        let mut d_margin: i32 = ((7) * (2));
        let mut d_okay_w: i32 = ((40) * (2));
        let mut d_okay_h: i32 = ((9) * (2));
        let mut d_okay_x: i32 = (((d_dialog_x) + (d_margin)) + (20));
        let mut d_okay_y: i32 = (((d_dialog_y) + (d_dialog_h)) - ((d_okay_h) + (20)));
        let mut d_test_w: i32 = ((40) * (2));
        let mut d_test_h: i32 = ((9) * (2));
        let mut d_test_x: i32 = ((d_dialog_cx) - ((d_test_w) / (2)));
        let mut d_test_y: i32 = (((d_dialog_y) + (d_dialog_h)) - ((d_test_h) + (20)));
        let mut d_cancel_w: i32 = ((40) * (2));
        let mut d_cancel_h: i32 = ((9) * (2));
        let mut d_cancel_x: i32 =
            (((d_dialog_x) + (d_dialog_w)) - (((d_cancel_w) + (d_margin)) + (20)));
        let mut d_cancel_y: i32 = (((d_dialog_y) + (d_dialog_h)) - ((d_cancel_h) + (20)));
        let mut d_method_w: i32 = ((165) * (2));
        let mut d_method_h: i32 = ((50) * (2));
        let mut d_method_x: i32 = ((d_dialog_cx) - ((d_method_w) / (2)));
        let mut d_method_y: i32 = ((d_dialog_y) + (40));
        let mut num_of_buttons: i32 = (anon_27_NUM_OF_BUTTONS as i32);
        let mut input: i32 = 0_i32;
        let mut process: bool = false;
        let mut display: RedrawType = 0_u32;
        let mut selection: i32 = 0_i32;
        let mut pressed: bool = false;
        let mut curbutton: i32 = 0_i32;
        let mut buttons: [*mut TextButtonClass; 4] = [std::ptr::null_mut(); 4];
        let mut i: i32 = 0_i32;
        let mut origDevice: *mut libc::c_char = std::ptr::null_mut();
        let mut commands: *mut GadgetClass = std::ptr::null_mut();
        object_unsafe!(
            okaybtn,
            TextButtonClass::construct_1(
                (anon_27_BUTTON_OKAY as i32),
                100,
                4,
                d_okay_x,
                d_okay_y,
                d_okay_w,
                d_okay_h
            )
        );
        object_unsafe!(
            testbtn,
            TextButtonClass::construct_2(
                (anon_27_BUTTON_TEST as i32),
                c"Test".as_ptr(),
                4,
                d_test_x,
                d_test_y,
                d_test_w,
                d_test_h
            )
        );
        object_unsafe!(
            cancelbtn,
            TextButtonClass::construct_1(
                (anon_27_BUTTON_CANCEL as i32),
                101,
                4,
                d_cancel_x,
                d_cancel_y,
                d_cancel_w,
                d_cancel_h
            )
        );
        object_unsafe!(
            method,
            ListClass(
                (anon_27_BUTTON_METHOD as i32),
                d_method_x,
                d_method_y,
                d_method_w,
                d_method_h,
                2,
                (unsafe { MFCD::Retrieve(c"BTN-UP.SHP".as_ptr(),) }),
                (unsafe { MFCD::Retrieve(c"BTN-DN.SHP".as_ptr(),) })
            )
        );
        (unsafe {
            Set_Logic_Page_12((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_6)))
        });
        commands = (&mut okaybtn as *mut TextButtonClass);
        (unsafe { GadgetClass::Add_Tail(&raw mut testbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
        (unsafe { GadgetClass::Add_Tail(&raw mut method, &mut (*commands)) });
        curbutton = 0;
        buttons[(0) as usize] = (&mut okaybtn as *mut TextButtonClass);
        buttons[(1) as usize] = (&mut testbtn as *mut TextButtonClass);
        buttons[(2) as usize] = (&mut cancelbtn as *mut TextButtonClass);
        (unsafe { GadgetClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
        (unsafe {
            KeyboardClass::Clear(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_7))),
            )
        });
        (unsafe {
            Fancy_Text_Print_13(
                102,
                0,
                0,
                (unsafe { GadgetClass::Get_Color_Scheme() }),
                0,
                ((1) | (2)),
            )
        });
        (unsafe { ListClass::Add_Item(&raw mut method, c"DirectX Media (Default)".as_ptr()) });
        (unsafe { ListClass::Set_Selected_Index(&raw mut method, 0) });
        if !(unsafe { MPGSettings::GetDeviceName((this).cast_const()) }).is_null() {
            origDevice = libcc2rs::strdup_unsafe(
                (unsafe { MPGSettings::GetDeviceName((this).cast_const()) }),
            );
        }
        display = RedrawType_REDRAW_ALL;
        process = true;
        pressed = false;
        'loop_: while process {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_9)).SurfacesRestored {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_9)).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back_19() });
            if (display != 0) {
                (unsafe { Hide_Mouse_17() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe { Load_Title_Page_16(true) });
                    (unsafe {
                        PaletteClass::Set(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CCPalette_4)),
                        )
                    });
                    (unsafe { Dialog_Box_14(d_dialog_x, d_dialog_y, d_dialog_w, d_dialog_h) });
                    (unsafe {
                        Draw_Caption_15(
                            c"Movie Settings".as_ptr(),
                            d_dialog_x,
                            d_dialog_y,
                            d_dialog_w,
                        )
                    });
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    (unsafe { GadgetClass::Flag_List_To_Redraw(&raw mut (*commands)) });
                }
                (unsafe { Show_Mouse_18() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_27_BUTTON_OKAY as i32) | (32768)) => {
                        selection = (anon_27_BUTTON_OKAY as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == ((anon_27_BUTTON_TEST as i32) | (32768)) => {
                        selection = (anon_27_BUTTON_TEST as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == (27) || __v == ((anon_27_BUTTON_CANCEL as i32) | (32768)) => {
                        selection = (anon_27_BUTTON_CANCEL as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == 38 => {
                        (unsafe {
                            GadgetClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]))
                        });
                        (unsafe {
                            GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]))
                        });
                        curbutton.postfix_dec();
                        if ((curbutton) < (0)) {
                            curbutton = ((num_of_buttons) - (1));
                        }
                        (unsafe {
                            GadgetClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]))
                        });
                        (unsafe {
                            GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]))
                        });
                        break 'switch;
                    }
                    __v if __v == 40 => {
                        (unsafe {
                            GadgetClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]))
                        });
                        (unsafe {
                            GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]))
                        });
                        curbutton.postfix_inc();
                        if ((curbutton) > ((num_of_buttons) - (1))) {
                            curbutton = 0;
                        }
                        (unsafe {
                            GadgetClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]))
                        });
                        (unsafe {
                            GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]))
                        });
                        break 'switch;
                    }
                    __v if __v == 13 => {
                        selection = ((curbutton) + (anon_27_BUTTON_OKAY as i32));
                        pressed = true;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            if pressed {
                (unsafe { GadgetClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize])) });
                (unsafe { GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize])) });
                curbutton = ((selection) - (anon_27_BUTTON_OKAY as i32));
                (unsafe { GadgetClass::Turn_On(&raw mut (*buttons[(curbutton) as usize])) });
                (*buttons[(curbutton) as usize]).IsPressed = true;
                (unsafe { GadgetClass::Draw_Me(&raw mut (*buttons[(curbutton) as usize]), true) });
                'switch: {
                    match { selection } {
                        __v if __v == ((anon_27_BUTTON_TEST) as i32) => {
                            (*buttons[(curbutton) as usize]).IsPressed = false;
                            if ((unsafe { ListClass::Current_Index(&raw mut method) }) == (0)) {
                                (unsafe { MPGSettings::SetDeviceName(this, std::ptr::null()) });
                            } else {
                                i = (unsafe { ListClass::Current_Index(&raw mut method) });
                            }
                            (unsafe {
                                ThemeClass::Fade_Out(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Theme_8,
                                    )),
                                )
                            });
                            (unsafe { Hide_Mouse_17() });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut VisiblePage_5,
                                    )),
                                )
                            });
                            (unsafe {
                                KeyboardClass::Clear(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Keyboard_7,
                                    ))),
                                )
                            });
                            (unsafe { Show_Mouse_18() });
                            (unsafe {
                                ThemeClass::Queue_Song(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Theme_8,
                                    )),
                                    1,
                                )
                            });
                            display = RedrawType_REDRAW_ALL;
                            (unsafe {
                                GadgetClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]))
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(
                                    &raw mut (*buttons[(curbutton) as usize]),
                                )
                            });
                            (unsafe { GadgetClass::Turn_On(&raw mut (*buttons[(0) as usize])) });
                            curbutton = 0;
                            break 'switch;
                        }
                        __v if __v == ((anon_27_BUTTON_OKAY) as i32) => {
                            process = false;
                            if ((unsafe { ListClass::Current_Index(&raw mut method) }) == (0)) {
                                (unsafe { MPGSettings::SetDeviceName(this, std::ptr::null()) });
                            } else {
                                i = (unsafe { ListClass::Current_Index(&raw mut method) });
                            }
                            {
                                object_unsafe!(file, RawFileClass(c"REDALERT.INI".as_ptr()));
                                (unsafe { MPGSettings::Save(this, &mut file) });
                            }
                            break 'switch;
                        }
                        __v if __v == ((anon_27_BUTTON_CANCEL) as i32) => {
                            process = false;
                            (unsafe {
                                MPGSettings::SetDeviceName(this, (origDevice).cast_const())
                            });
                            break 'switch;
                        }
                        _ => {}
                    }
                };
                pressed = false;
            }
        }
        if !(origDevice).is_null() {
            libcc2rs::free_unsafe((origDevice as *mut ::libc::c_void));
        }
    }
}
pub type anon_27 = u32;
pub const anon_27_BUTTON_OKAY: anon_27 = 100;
pub const anon_27_BUTTON_TEST: anon_27 = 101;
pub const anon_27_BUTTON_CANCEL: anon_27 = 102;
pub const anon_27_BUTTON_METHOD: anon_27 = 103;
pub const anon_27_NUM_OF_BUTTONS: anon_27 = 4;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 1;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 2;
pub const RedrawType_REDRAW_ALL: RedrawType = 2;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const record_0);
    std::cell::LazyCell::force(&*&raw const KeyboardInstance_10);
    std::cell::LazyCell::force(&*&raw const SeenBuffStorage_11);
    std::cell::LazyCell::force(&*&raw const CCPalette_4);
    std::cell::LazyCell::force(&*&raw const VisiblePage_5);
    std::cell::LazyCell::force(&*&raw const SeenBuff_6);
    std::cell::LazyCell::force(&*&raw const Keyboard_7);
    std::cell::LazyCell::force(&*&raw const Theme_8);
    std::cell::LazyCell::force(&*&raw const AllSurfaces_9);
}
