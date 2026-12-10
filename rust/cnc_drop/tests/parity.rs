// read off the shipped function, not guessed
//
// `REDALERT/DROP.CPP` / `DROP.H`, with the reachable base bodies read off
// `EDIT.CPP:80-150`, `CONTROL.CPP:70-169`, `GADGET.CPP:101-868`,
// `TOGGLE.CPP:62-67`, `SHAPEBTN.CPP:55-116`, `GAUGE.CPP:59-125`,
// `SLIDER.CPP:63-185`, `LIST.CPP:79-920` and `LINK.CPP:81-420`. The pinned
// values are the shipped `9*RESFACTOR` = 18, `ALPHANUMERIC` = 7,
// `LEFTRELEASE` = 4 and `KN_BUTTON` = 0x8000; the shapes' header bytes supply
// the child geometry.

use std::ffi::{c_char, c_void};
use std::sync::Mutex;

use cnc_drop::{
    print_record, reset_print_record, set_font, DropList, LinkNode, ALPHANUMERIC, KN_BUTTON,
    LEFTRELEASE, LIST_EDGE, RESFACTOR, TEXT_CAPACITY,
};

/// The process-global font inputs and printer recorder need serial access.
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

/// The shipped `KeyFrameHeaderType` bytes (`2KEYFRAM.CPP:45-54`).
#[repr(C)]
struct Shape {
    frames: u16,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
    largest_frame_size: u16,
    flags: i16,
}

impl Shape {
    fn new(width: u16, height: u16) -> Self {
        Shape {
            frames: 1,
            x: 0,
            y: 0,
            width,
            height,
            largest_frame_size: 0,
            flags: 0,
        }
    }
}

fn text(bytes: &'static [u8]) -> *const c_char {
    bytes.as_ptr() as *const c_char
}

fn cstr(p: *const c_char) -> String {
    if p.is_null() {
        return String::from("(null)");
    }
    unsafe { std::ffi::CStr::from_ptr(p) }
        .to_string_lossy()
        .into_owned()
}

#[allow(clippy::self_named_constructors)]
#[allow(clippy::too_many_arguments)]
fn new_drop(
    font_h: i32,
    font_ys: i32,
    id: i32,
    text: *const c_char,
    max_len: i32,
    flags: u16,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    up: *const c_void,
    down: *const c_void,
) -> Box<DropList> {
    set_font(font_h, font_ys);
    reset_print_record();
    unsafe { DropList::new(id, text, max_len, flags, x, y, w, h, up, down) }
}

#[test]
fn the_constants_are_the_shipped_values() {
    assert_eq!(RESFACTOR, 2, "DEFINES.H:220-227: WIN32 RESFACTOR");
    assert_eq!(LIST_EDGE, 18, "9*RESFACTOR");
    assert_eq!(ALPHANUMERIC, 7, "EDIT.H:41-46: ALPHA|NUMERIC|MISC");
    assert_eq!(LEFTRELEASE, 0x0004, "GADGET.H:101-111");
    assert_eq!(KN_BUTTON, 0x8000, "WIN32LIB/KEYBOARD.H:655");
    assert_eq!(TEXT_CAPACITY, 64);
}

#[test]
fn the_shipped_constructor_state_is_pinned() {
    let _serial = serial();
    let up = Shape::new(9, 5);
    let down = Shape::new(11, 7);
    let mut drop = new_drop(
        5,
        3,
        7,
        text(b"abc\0"),
        32,
        0x0134,
        10,
        20,
        100,
        60,
        &up as *const Shape as *const c_void,
        &down as *const Shape as *const c_void,
    );

    assert_eq!(drop.x(), 10, "X");
    assert_eq!(drop.y(), 20, "Y");
    assert_eq!(drop.width(), 100, "Width");
    assert_eq!(drop.height(), 6, "Height is FontHeight+1 (`DROP.CPP:46`)");
    assert_eq!(drop.flags(), 1, "EditClass base flags are LEFTPRESS only");
    assert_eq!(drop.id(), 7, "ID");
    assert_eq!(drop.max_length(), 31, "MaxLength = max_len-1");
    assert_eq!(drop.length(), 3, "Length = strlen(String)");
    assert_eq!(cstr(drop.text()), "abc", "String");
    assert!(!drop.is_dropped(), "collapsed");
    assert_eq!(drop.list_height(), 60, "ListHeight = h");
    assert_eq!(drop.button_x(), 110, "button at x+w");
    assert_eq!(drop.button_y(), 20, "button at y");
    assert_eq!(drop.button_width(), 11, "down shape width");
    assert_eq!(drop.button_height(), 7, "down shape height");
    assert_eq!(drop.button_flags(), 5, "LEFTPRESS|LEFTRELEASE, sticky");
    assert_eq!(drop.list_x(), 10, "list at x");
    assert_eq!(drop.list_y(), 27, "list at y+down shape height");
    assert_eq!(drop.list_width(), 111, "list width is w+down shape width");
    assert_eq!(drop.list_height_field(), 60, "list height is h");
    assert_eq!(drop.list_line_height(), 7, "FontHeight+FontYSpacing-1");
    assert_eq!(drop.list_line_count(), 8, "(h-1)/LineHeight");
    assert_eq!(drop.text_flags(), 0x34, "TPF_CENTER cleared");
    assert_eq!(drop.peer_flags(), 3, "both children peer back");
    let rec = print_record();
    assert_eq!(rec.Calls, 1, "one Fancy_Text_Print");
    assert_eq!((rec.X, rec.Y, rec.Back), (0, 0, 0));
    assert_eq!(rec.Flag, 0x134, "the constructor flag is forwarded");
    assert_eq!(rec.ForeIsNull, 1, "fore is null");
    assert_eq!(rec.Text0, 0, "the empty string is printed");
    drop.zap();
}

#[test]
fn add_item_copies_and_appends() {
    let _serial = serial();
    let up = Shape::new(9, 5);
    let down = Shape::new(11, 7);
    let mut drop = new_drop(
        5,
        3,
        3,
        text(b"abc\0"),
        8,
        0,
        1,
        2,
        50,
        60,
        &up as *const Shape as *const c_void,
        &down as *const Shape as *const c_void,
    );
    assert_eq!(unsafe { drop.add_item(text(b"alpha\0")) }, 0);
    assert_eq!(unsafe { drop.add_item(text(b"beta\0")) }, 1);
    assert_eq!(drop.list_count(), 2);
    assert_eq!(cstr(drop.text()), "beta", "Add_Item writes through String");
    assert!(drop.is_to_repaint(), "Add_Item flags the redraw");
    assert_eq!(drop.list_selected_index(), 0);
    assert_eq!(cstr(drop.current_item()), "alpha");
    assert_eq!(drop.current_index(), 0);
}

#[test]
fn set_selected_index_is_the_shipped_body() {
    let _serial = serial();
    let up = Shape::new(9, 5);
    let down = Shape::new(11, 7);
    let mut drop = new_drop(
        5,
        3,
        4,
        text(b"x\0"),
        16,
        0,
        0,
        0,
        40,
        40,
        &up as *const Shape as *const c_void,
        &down as *const Shape as *const c_void,
    );
    unsafe { drop.add_item(text(b"alpha\0")) };
    unsafe { drop.add_item(text(b"beta\0")) };
    unsafe { drop.add_item(text(b"gamma\0")) };

    drop.set_selected_index(1);
    assert_eq!(drop.list_selected_index(), 1);
    assert_eq!(cstr(drop.text()), "beta", "the selected entry is copied");

    // The shipped out-of-range branch only empties String; it does not touch
    // the list's own selection (`DROP.CPP:100-107`).
    drop.set_selected_index(9);
    assert_eq!(cstr(drop.text()), "");
    assert_eq!(drop.list_selected_index(), 1, "List selection untouched");
}

#[test]
fn set_selected_index_text_matches_case_insensitively() {
    let _serial = serial();
    let up = Shape::new(9, 5);
    let down = Shape::new(11, 7);
    let mut drop = new_drop(
        5,
        3,
        5,
        text(b"x\0"),
        16,
        0,
        0,
        0,
        40,
        40,
        &up as *const Shape as *const c_void,
        &down as *const Shape as *const c_void,
    );
    unsafe { drop.add_item(text(b"Alpha\0")) };
    unsafe { drop.add_item(text(b"BETA\0")) };
    unsafe { drop.add_item(text(b"gamma\0")) };
    unsafe { drop.set_selected_index_text(text(b"beta\0")) };
    assert_eq!(drop.list_selected_index(), 1, "BETA matched by beta");
    assert_eq!(cstr(drop.text()), "BETA", "the stored spelling is copied");
}

#[test]
fn the_button_peer_expands_and_collapses_with_the_id_key() {
    let _serial = serial();
    let up = Shape::new(9, 5);
    let down = Shape::new(11, 7);
    let mut drop = new_drop(
        5,
        3,
        7,
        text(b"abc\0"),
        16,
        0,
        10,
        20,
        100,
        60,
        &up as *const Shape as *const c_void,
        &down as *const Shape as *const c_void,
    );
    assert_eq!(drop.peer_to_peer(LEFTRELEASE, 0x1111, 1), (0, 0x1111));
    assert!(drop.is_dropped());
    assert_eq!(drop.list_x(), 10, "Expanded list takes X");
    assert_eq!(drop.list_y(), 20 + 18, "Expanded list takes Y+9*RESFACTOR");
    assert_eq!(drop.list_width(), 100, "Expanded list takes Width");
    assert_eq!(
        drop.list_height_field(),
        60,
        "Expanded list takes ListHeight"
    );
    assert_eq!(
        drop.link_flags(),
        2 | 4 | 64 | 256,
        "list spliced after drop"
    );

    let (_, key) = drop.peer_to_peer(LEFTRELEASE, 0, 1);
    assert_eq!(key, 7 | 0x8000, "collapse answers ID|KN_BUTTON");
    assert!(!drop.is_dropped());
    assert_eq!(drop.link_flags(), 1 | 2 | 64 | 128, "list unlinked");
}

#[test]
fn the_list_peer_copies_the_current_item_and_answers_the_key() {
    let _serial = serial();
    let up = Shape::new(9, 5);
    let down = Shape::new(11, 7);
    let mut drop = new_drop(
        5,
        3,
        9,
        text(b"abc\0"),
        16,
        0,
        10,
        20,
        100,
        60,
        &up as *const Shape as *const c_void,
        &down as *const Shape as *const c_void,
    );
    unsafe { drop.add_item(text(b"one\0")) };
    unsafe { drop.add_item(text(b"two\0")) };
    drop.set_selected_index(1);
    let (_, key) = drop.peer_to_peer(0x0001, 0, 0);
    assert_eq!(key, 9 | 0x8000);
    assert_eq!(cstr(drop.text()), "two");
    assert!(drop.is_to_repaint());
}

#[test]
fn clear_focus_and_zap_collapse_and_clear_the_links() {
    let _serial = serial();
    let up = Shape::new(9, 5);
    let down = Shape::new(11, 7);
    let mut drop = new_drop(
        5,
        3,
        7,
        text(b"abc\0"),
        16,
        0,
        10,
        20,
        100,
        60,
        &up as *const Shape as *const c_void,
        &down as *const Shape as *const c_void,
    );
    drop.expand();
    drop.clear_focus();
    assert!(!drop.is_dropped());
    drop.expand();
    drop.zap();
    assert!(!drop.is_dropped());
    assert_eq!(drop.link_flags(), 1 | 2 | 64 | 128, "every link zeroed");
    assert_eq!(drop.peer_flags(), 3, "peers survive Zap");
}

#[test]
fn set_position_keeps_the_list_origin() {
    let _serial = serial();
    let up = Shape::new(9, 5);
    let down = Shape::new(11, 7);
    let mut drop = new_drop(
        5,
        3,
        7,
        text(b"abc\0"),
        16,
        0,
        10,
        20,
        100,
        60,
        &up as *const Shape as *const c_void,
        &down as *const Shape as *const c_void,
    );
    drop.set_position(50, 60);
    assert_eq!((drop.x(), drop.y()), (50, 60));
    assert_eq!((drop.button_x(), drop.button_y()), (150, 60));
    // The shipped `ListClass::Set_Position` only repositions its own gadgets;
    // the list's X/Y stay at their construction values (`LIST.CPP:132-142`).
    assert_eq!((drop.list_x(), drop.list_y()), (10, 27));
}

#[test]
fn the_copy_constructor_copies_shallowly_and_rebinds_peers() {
    let _serial = serial();
    let up = Shape::new(9, 5);
    let down = Shape::new(11, 7);
    let mut src = new_drop(
        5,
        3,
        11,
        text(b"abc\0"),
        16,
        0,
        10,
        20,
        100,
        60,
        &up as *const Shape as *const c_void,
        &down as *const Shape as *const c_void,
    );
    unsafe { src.add_item(text(b"one\0")) };
    src.set_selected_index(0);

    let cpy = DropList::copy_of(&src);
    assert_eq!(cpy.x(), src.x());
    assert_eq!(cpy.y(), src.y());
    assert_eq!(cpy.width(), src.width());
    assert_eq!(cpy.height(), src.height());
    assert_eq!(cpy.id(), src.id());
    assert_eq!(cpy.list_count(), 1);
    assert_eq!(cstr(cpy.text()), "one");
    assert_eq!(cpy.peer_flags(), 3, "peers rebound to the copy");
    assert_eq!(cpy.link_flags(), 1 | 2 | 64 | 128, "copy links are zeroed");
    assert_eq!(
        cpy.text(),
        src.text(),
        "the shipped copy is shallow: String aliases the source buffer"
    );
}

#[test]
fn the_assignment_copies_the_state_and_rebinds_peers() {
    let _serial = serial();
    let up = Shape::new(9, 5);
    let down = Shape::new(11, 7);
    let mut src = new_drop(
        5,
        3,
        12,
        text(b"src\0"),
        16,
        0,
        10,
        20,
        100,
        60,
        &up as *const Shape as *const c_void,
        &down as *const Shape as *const c_void,
    );
    unsafe { src.add_item(text(b"item\0")) };
    src.set_selected_index(0);
    let mut dst = new_drop(
        5,
        3,
        1,
        text(b"dst\0"),
        16,
        0,
        0,
        0,
        10,
        10,
        &up as *const Shape as *const c_void,
        &down as *const Shape as *const c_void,
    );
    dst.assign_from(&src);
    assert_eq!(dst.id(), 12);
    assert_eq!(
        (dst.x(), dst.y(), dst.width(), dst.height()),
        (10, 20, 100, 6)
    );
    assert_eq!(cstr(dst.text()), "item");
    assert_eq!(dst.list_count(), 1);
    assert_eq!(dst.peer_flags(), 3, "peers rebound to the destination");
}

#[test]
fn a_too_long_list_installs_the_scroll_bar() {
    let _serial = serial();
    let up = Shape::new(9, 5);
    let down = Shape::new(11, 7);
    let mut drop = new_drop(
        5,
        3,
        2,
        text(b"x\0"),
        16,
        0,
        10,
        20,
        100,
        8,
        &up as *const Shape as *const c_void,
        &down as *const Shape as *const c_void,
    );
    assert_eq!(drop.list_line_height(), 7);
    assert_eq!(drop.list_line_count(), 1);
    unsafe { drop.add_item(text(b"a\0")) };
    unsafe { drop.add_item(text(b"b\0")) };
    assert!(drop.list_is_scroll_active());
    assert_eq!(drop.list_width(), 100, "narrowed by the 11px slider");
    assert_eq!(drop.peer_flags(), 1 | 2 | 4 | 8 | 16);
}

#[test]
fn the_add_verbs_splice_the_intrusive_list() {
    let _serial = serial();
    let up = Shape::new(9, 5);
    let down = Shape::new(11, 7);
    let mut drop = new_drop(
        5,
        3,
        7,
        text(b"abc\0"),
        16,
        0,
        10,
        20,
        100,
        60,
        &up as *const Shape as *const c_void,
        &down as *const Shape as *const c_void,
    );
    let mut node = LinkNode::new();
    // The shipped verbs also add the drop button to the same list first
    // (`DROP.CPP:60-76`), so the drop follows the node and the button follows
    // the drop.
    drop.add(&mut node);
    assert_eq!(node.flags(&drop), 6, "node after the drop");
    assert_eq!(
        drop.link_flags(),
        16 | 64 | 128,
        "drop followed by its button"
    );
    drop.remove();
    assert_eq!(drop.link_flags(), 1 | 2 | 64 | 128, "unlinked");

    drop.add_tail(&mut node);
    assert_eq!(node.flags(&drop), 2, "the button is the node's next");
    assert_eq!(
        drop.link_flags(),
        1 | 32 | 64 | 128,
        "drop tail after the chain"
    );
    drop.remove();

    drop.add_head(&mut node);
    assert_eq!(
        node.flags(&drop),
        1,
        "the node keeps a null Next; its Prev is the button"
    );
    assert_eq!(
        drop.link_flags(),
        16 | 2 | 64 | 128,
        "drop heads the button"
    );
    drop.remove();
}

#[test]
fn null_shapes_leave_the_gadgets_at_zero_size() {
    let _serial = serial();
    let drop = new_drop(
        5,
        3,
        7,
        text(b"abc\0"),
        16,
        0,
        10,
        20,
        100,
        60,
        std::ptr::null(),
        std::ptr::null(),
    );
    assert_eq!((drop.button_width(), drop.button_height()), (0, 0));
    assert_eq!(drop.list_y(), 20, "y+0");
    assert_eq!(drop.list_width(), 100, "w+0");
}

#[test]
fn the_pseudo_key_is_the_id_or_the_button_bit() {
    let _serial = serial();
    let up = Shape::new(9, 5);
    let down = Shape::new(11, 7);
    let mut drop = new_drop(
        5,
        3,
        300,
        text(b"abc\0"),
        16,
        0,
        10,
        20,
        100,
        60,
        &up as *const Shape as *const c_void,
        &down as *const Shape as *const c_void,
    );
    drop.expand();
    let (_, key) = drop.peer_to_peer(LEFTRELEASE, 0, 1);
    assert_eq!(key, 300 | 0x8000);
}
