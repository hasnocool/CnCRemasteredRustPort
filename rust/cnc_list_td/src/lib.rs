//! `ListClass` -- `TIBERIANDAWN/LIST.CPP` / `LIST.H`, translated.
//!
//! The module is the Windows-style list box. The `*Class` set reaching it
//! is `ListClass` (the module), `ControlClass` (its direct base),
//! `GadgetClass` and `LinkClass` (the chain the
//! `Add`/`Add_Head`/`Add_Tail`/`Remove` forwards walk).
//!
//! **The closure** (`cpp/extracted/list_td/liststub.h`) de-virtualises the
//! bases the way `cnc_cheklist`'s stub does: `LinkClass` and `GadgetClass`
//! with their shipped bodies, `ControlClass` flattened over them, and the
//! owned `ShapeButtonClass` arrows plus the `GaugeClass`/`SliderClass`
//! scroll thumb flattened to the reached surface. The display layer
//! (`Draw_Box`, `Conquer_Clip_Text_Print`, `Fancy_Text_Print`,
//! `LogicPage->Fill_Rect`, the mouse hide/show pair, `Get_Mouse_Y`, the
//! font globals and the shape-frame probes) is supplied by `liststub.cpp`
//! as recorders and translated with the module, so the Rust side owns the
//! same recorder state the C++ harness reads.
//!
//! The Tiberian Dawn copy differs from its Red Alert twin: no copy
//! constructor, no `Set_Position`, no `Remove_Item(int)` (the text
//! overload deletes by pointer), no `Set_Selected_Index(char const *)`
//! and no `Flag_To_Redraw` override; the constructor calls
//! `Fancy_Text_Print` live; `Draw_Me` draws `BOXSTYLE_GREEN_BOX` (10);
//! `Current_Item`/`Current_Index` are non-const and `Current_Item` is
//! unguarded; `Set_View_Index` bounds against `List.Count() - LineCount`
//! with no `max(0, ...)` clamp; `Set_Selected_Index(int)` keeps the old
//! selection out of range; `Draw_Entry` branches on `TPF_6PT_GRAD`
//! (gradient: `CC_GREEN` fore, `CC_GREEN_SHADOW` fill; else `BLUE`/
//! `WHITE` fore). The font-derived line height is
//! `FontHeight + FontYSpacing - 1`.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    use crate::{VaArg, VaArgAccess};
    include!("generated.rs");
}

// C varargs, lowered by cpp2rust to a `Box<[VaArg]>`. The TD constructor
// calls `Fancy_Text_Print(TXT_NONE, 0, 0, TBLACK, TBLACK, TextFlags)` with
// no vararg.
#[derive(Copy, Clone)]
pub enum VaArg {
    Int(i64),
    UInt(u64),
    Str(*const c_char),
    Ptr(*const c_void),
    Float(f64),
}

impl From<*mut c_char> for VaArg {
    fn from(value: *mut c_char) -> Self {
        VaArg::Str(value as *const c_char)
    }
}

pub trait FromVaArg {
    unsafe fn from_va(arg: &VaArg) -> Self;
}

impl FromVaArg for *const c_char {
    unsafe fn from_va(arg: &VaArg) -> Self {
        match *arg {
            VaArg::Str(p) => p,
            VaArg::Ptr(p) => p as *const c_char,
            VaArg::Int(v) => v as usize as *const c_char,
            VaArg::UInt(v) => v as usize as *const c_char,
            VaArg::Float(_) => std::ptr::null(),
        }
    }
}

pub trait VaArgAccess {
    fn arg<T: FromVaArg>(&self) -> T;
}

impl VaArgAccess for *const VaArg {
    fn arg<T: FromVaArg>(&self) -> T {
        unsafe { T::from_va(&**self) }
    }
}

pub use generated::{
    BoxStyleEnum, BoxStyleEnum_BOXSTYLE_GREEN_BOX, CNC_List_Record, GadgetClass, KeyNumType,
    KeyNumType_KN_BUTTON, KeyNumType_KN_DOWN, KeyNumType_KN_NONE, KeyNumType_KN_UP, LinkClass,
    ListClass, RemapControlType, SliderClass,
};

use generated::*;
use std::ffi::{c_char, c_void};

/// `LEFTPRESS` (`GADGET.H:100`).
pub const LEFTPRESS: u32 = 0x0001;
/// `LEFTHELD` (`GADGET.H:101`).
pub const LEFTHELD: u32 = 0x0002;
/// `LEFTRELEASE` (`GADGET.H:102`).
pub const LEFTRELEASE: u32 = 0x0004;
/// `RIGHTPRESS` (`GADGET.H:104`).
pub const RIGHTPRESS: u32 = 0x0010;
/// `KEYBOARD` (`GADGET.H:108`).
pub const KEYBOARD: u32 = 0x0100;

/// `TPF_MEDIUM_COLOR` (`DEFINES.H:2873`).
pub const TPF_MEDIUM_COLOR: u32 = 0x1000;
/// `TPF_BRIGHT_COLOR` (`DEFINES.H:2874`).
pub const TPF_BRIGHT_COLOR: u32 = 0x2000;
/// `TPF_USE_GRAD_PAL` (`DEFINES.H:2875`).
pub const TPF_USE_GRAD_PAL: u32 = 0x4000;

/// `BOXSTYLE_GREEN_BOX` (`DEFINES.H`), the style `Draw_Me` draws.
pub const BOXSTYLE_GREEN_BOX: i32 = 10;
/// `TPF_6PT_GRAD` (`DEFINES.H`), the `Draw_Entry` gradient branch selector.
pub const TPF_6PT_GRAD: u32 = 0x0006;
/// `GREEN` (`WWSTD.H` ColorType) = `CC_GREEN`.
pub const GREEN: u32 = 3;
/// `BLUE` (`WWSTD.H` ColorType).
pub const BLUE: u32 = 11;
/// `WHITE` (`WWSTD.H` ColorType).
pub const WHITE: u32 = 15;
/// `CC_GREEN_SHADOW` (`DEFINES.H`), the gradient selected-line fill.
pub const CC_GREEN_SHADOW: u32 = 140;

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

/// Construct a `ListClass` (`LIST.CPP` constructor).
pub fn create(
    id: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    flags: u16,
    up: *const c_void,
    down: *const c_void,
) -> *mut ListClass {
    init();
    let mut boxed: Box<ListClass> = unsafe { Box::new(std::mem::zeroed()) };
    unsafe {
        ListClass::construct(&mut *boxed, id, x, y, w, h, flags, up, down);
    }
    Box::into_raw(boxed)
}

/// Destroy a `ListClass`: the shipped destructor runs `Remove_Scroll_Bar`
/// (`LIST.CPP` destructor).
pub fn destroy(list: *mut ListClass) {
    if list.is_null() {
        return;
    }
    unsafe {
        ListClass::destruct(list);
        drop(Box::from_raw(list));
    }
}

// --- recorder / input plumbing (the stub TU's C ABI) -----------------------

/// The shared display recorder; layout identical to `CNC_List_Record` in
/// `cpp/extracted/list_td/liststub.h`.
pub fn record_get() -> *const CNC_List_Record {
    unsafe { generated::CNC_List_Record_Get_39() }
}

pub fn record_reset() {
    unsafe { generated::CNC_List_Record_Reset_40() }
}

pub fn mouse_y_set(y: i32) {
    unsafe { generated::CNC_List_Mouse_Y_Set_32(y) }
}

pub fn font_set(height: i32, spacing: i32) {
    unsafe { generated::CNC_List_Font_Set_33(height, spacing) }
}

pub fn frame_set(width: u16, height: u16) {
    unsafe { generated::CNC_List_Frame_Set_34(width, height) }
}

pub fn scheme_set(shadow: u8) {
    unsafe { generated::CNC_List_Scheme_Set_35(shadow) }
}

pub fn logic_seen_set(seen: i32) {
    unsafe { generated::CNC_List_LogicSeen_Set_36(seen) }
}

// --- C ABI for the differential harness ------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_create(
    id: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    flags: u16,
    up: *const c_void,
    down: *const c_void,
) -> *mut ListClass {
    create(id, x, y, w, h, flags, up, down)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_destroy(list: *mut ListClass) {
    destroy(list)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_add_item_text(
    list: *mut ListClass,
    text: *const c_char,
) -> i32 {
    (*list).Add_Item_3(text)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_add_item_int(list: *mut ListClass, text: i32) -> i32 {
    (*list).Add_Item_4(text)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_remove_item_text(list: *mut ListClass, text: *const c_char) {
    (*list).Remove_Item(text)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_count(list: *mut ListClass) -> i32 {
    (*list).Count()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_current_index(list: *mut ListClass) -> i32 {
    (*list).Current_Index()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_current_item(list: *mut ListClass) -> *const c_char {
    (*list).Current_Item()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_item(list: *mut ListClass, index: i32) -> *const c_char {
    (*list).Get_Item(index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_raw_item(list: *mut ListClass, index: i32) -> *const c_char {
    *DynamicVectorClass_const_char_ptr_::operator_index_7(&raw mut (*list).List, index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_set_selected_index_int(list: *mut ListClass, index: i32) {
    (*list).Set_Selected_Index(index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_step_selected_index(list: *mut ListClass, step: i32) -> i32 {
    (*list).Step_Selected_Index(step)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_set_view_index(list: *mut ListClass, index: i32) -> i32 {
    (*list).Set_View_Index(index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_bump(list: *mut ListClass, up: i32) {
    (*list).Bump(up)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_step(list: *mut ListClass, up: i32) {
    (*list).Step(up)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_action(
    list: *mut ListClass,
    flags: u32,
    key: *mut u32,
) -> i32 {
    (*list).Action(flags, key as *mut KeyNumType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_draw_me(list: *mut ListClass, forced: i32) -> i32 {
    (*list).Draw_Me(forced)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_draw_entry(
    list: *mut ListClass,
    index: i32,
    x: i32,
    y: i32,
    width: i32,
    selected: i32,
) {
    (*list).Draw_Entry(index, x, y, width, selected)
}

/// `peer_kind`: 0 = an unrelated control (the list itself), 1 = up arrow,
/// 2 = down arrow, 3 = scroll gadget.
#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_peer_to_peer(
    list: *mut ListClass,
    flags: u32,
    key: *mut u32,
    peer_kind: i32,
) {
    let whom: *mut generated::ControlClass = match peer_kind {
        1 => &raw mut (*list).UpGadget as *mut generated::ControlClass,
        2 => &raw mut (*list).DownGadget as *mut generated::ControlClass,
        3 => &raw mut (*list).ScrollGadget as *mut generated::ControlClass,
        _ => list as *mut generated::ControlClass,
    };
    (*list).Peer_To_Peer(flags, key as *mut KeyNumType, whom)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_add_scroll_bar(list: *mut ListClass) -> i32 {
    (*list).Add_Scroll_Bar()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_remove_scroll_bar(list: *mut ListClass) -> i32 {
    (*list).Remove_Scroll_Bar()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_set_tabs(list: *mut ListClass, tabs: *const i32) {
    (*list).Set_Tabs(tabs)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_flag_to_redraw(list: *mut ListClass) {
    GadgetClass::Flag_To_Redraw(list as *mut GadgetClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_add(list: *mut ListClass, other: *mut c_void) -> *mut c_void {
    (*list).Add(other as *mut LinkClass) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_add_head(
    list: *mut ListClass,
    other: *mut c_void,
) -> *mut c_void {
    (*list).Add_Head(other as *mut LinkClass) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_add_tail(
    list: *mut ListClass,
    other: *mut c_void,
) -> *mut c_void {
    (*list).Add_Tail(other as *mut LinkClass) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_remove(list: *mut ListClass) -> *mut c_void {
    (*list).Remove() as *mut c_void
}

// --- state getters for the harness ------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_x(list: *mut ListClass) -> i32 {
    (*list).X
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_y(list: *mut ListClass) -> i32 {
    (*list).Y
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_width(list: *mut ListClass) -> i32 {
    (*list).Width
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_height(list: *mut ListClass) -> i32 {
    (*list).Height
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_id(list: *mut ListClass) -> u32 {
    (*list).ID
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_flags(list: *mut ListClass) -> u32 {
    (*list).Flags
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_is_to_repaint(list: *mut ListClass) -> u32 {
    (*list).IsToRepaint
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_is_sticky(list: *mut ListClass) -> u32 {
    (*list).IsSticky
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_is_disabled(list: *mut ListClass) -> u32 {
    (*list).IsDisabled
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_text_flags(list: *mut ListClass) -> u32 {
    (*list).TextFlags as u32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_tabs_is_null(list: *mut ListClass) -> i32 {
    ((*list).Tabs.is_null()) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_line_height(list: *mut ListClass) -> i32 {
    (*list).LineHeight
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_line_count(list: *mut ListClass) -> i32 {
    (*list).LineCount
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_is_scroll_active(list: *mut ListClass) -> u32 {
    (*list).IsScrollActive
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_selected_index(list: *mut ListClass) -> i32 {
    (*list).SelectedIndex
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_current_top_index(list: *mut ListClass) -> i32 {
    (*list).CurrentTopIndex
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_up_x(list: *mut ListClass) -> i32 {
    (*list).UpGadget.X
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_up_y(list: *mut ListClass) -> i32 {
    (*list).UpGadget.Y
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_up_width(list: *mut ListClass) -> i32 {
    (*list).UpGadget.Width
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_up_height(list: *mut ListClass) -> i32 {
    (*list).UpGadget.Height
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_up_is_to_repaint(list: *mut ListClass) -> u32 {
    (*list).UpGadget.IsToRepaint
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_down_x(list: *mut ListClass) -> i32 {
    (*list).DownGadget.X
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_down_y(list: *mut ListClass) -> i32 {
    (*list).DownGadget.Y
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_down_width(list: *mut ListClass) -> i32 {
    (*list).DownGadget.Width
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_down_height(list: *mut ListClass) -> i32 {
    (*list).DownGadget.Height
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_down_is_to_repaint(list: *mut ListClass) -> u32 {
    (*list).DownGadget.IsToRepaint
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_scroll_x(list: *mut ListClass) -> i32 {
    (*list).ScrollGadget.X
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_scroll_y(list: *mut ListClass) -> i32 {
    (*list).ScrollGadget.Y
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_scroll_width(list: *mut ListClass) -> i32 {
    (*list).ScrollGadget.Width
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_scroll_height(list: *mut ListClass) -> i32 {
    (*list).ScrollGadget.Height
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_scroll_is_to_repaint(list: *mut ListClass) -> u32 {
    (*list).ScrollGadget.IsToRepaint
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_scroll_value(list: *mut ListClass) -> i32 {
    (*list).ScrollGadget.CurValue
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_scroll_maximum(list: *mut ListClass) -> i32 {
    (*list).ScrollGadget.MaxValue
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_scroll_thumb(list: *mut ListClass) -> i32 {
    (*list).ScrollGadget.Thumb
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_scroll_thumb_size(list: *mut ListClass) -> i32 {
    (*list).ScrollGadget.ThumbSize
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_scroll_thumb_start(list: *mut ListClass) -> i32 {
    (*list).ScrollGadget.ThumbStart
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_scroll_is_horizontal(list: *mut ListClass) -> u32 {
    (*list).ScrollGadget.IsHorizontal
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_up_peer_is_list(list: *mut ListClass) -> i32 {
    ((*list).UpGadget.Peer as *const c_void == list as *const c_void) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_down_peer_is_list(list: *mut ListClass) -> i32 {
    ((*list).DownGadget.Peer as *const c_void == list as *const c_void) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_scroll_peer_is_list(list: *mut ListClass) -> i32 {
    ((*list).ScrollGadget.Peer as *const c_void == list as *const c_void) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_get_up_peer_is_self_copy(list: *mut ListClass) -> i32 {
    ((*list).UpGadget.Peer as *const c_void == list as *const c_void) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_record_get() -> *const CNC_List_Record {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_mouse_y_set(y: i32) {
    mouse_y_set(y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_font_set(height: i32, spacing: i32) {
    font_set(height, spacing)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_frame_set(width: u16, height: u16) {
    frame_set(width, height)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_scheme_set(shadow: u8) {
    scheme_set(shadow)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_logic_seen_set(seen: i32) {
    logic_seen_set(seen)
}

// --- chain-walk getters for the harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_link_next(link: *mut c_void) -> *mut c_void {
    (*(link as *mut LinkClass)).Next as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_link_prev(link: *mut c_void) -> *mut c_void {
    (*(link as *mut LinkClass)).Prev as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_link_x(link: *mut c_void) -> i32 {
    (*(link as *mut GadgetClass)).X
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_link_y(link: *mut c_void) -> i32 {
    (*(link as *mut GadgetClass)).Y
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_link_width(link: *mut c_void) -> i32 {
    (*(link as *mut GadgetClass)).Width
}

#[no_mangle]
pub unsafe extern "C" fn cnc_list_td_link_height(link: *mut c_void) -> i32 {
    (*(link as *mut GadgetClass)).Height
}
