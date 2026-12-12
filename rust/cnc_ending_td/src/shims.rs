//! The closure shims `generated.rs` calls.
//!
//! `generated.rs` is the literal cpp2rust translation of the shipped unit: the
//! movie choice, the selection arithmetic and the countdown loops are kept
//! exactly. The names below are the call sites the translation emits; each one
//! records the same event the C++ recorder in
//! `cpp/extracted/ending_td/ending_tdstub.cpp` records, with the same opcode
//! and the same argument slots.

use crate::generated;
use crate::{add_event, object_id, sample_id};
use std::ffi::{c_char, c_void};

const BLACK_PALETTE_ADDR: usize = 0x2001;
const SCORE_FONT_ADDR: usize = 0x2003;
const DUMMY_FONT_ADDR: usize = 0x1004;
const KANEFINL_ADDR: usize = 0x1001;
const LOOPIE6M_ADDR: usize = 0x1002;

fn name_ptr(name: *const c_char) -> *const c_char {
    name
}

impl generated::CCFileClass {
    pub unsafe fn construct(this: *mut Self, name: *const c_char) {
        (*this).Name = name;
    }

    pub unsafe fn Is_Available(this: *mut Self, _forced: i32) -> i32 {
        let available = crate::TRAILER_AVAILABLE;
        add_event(2, (*this).Name, &[available as i64]);
        available
    }
}

impl generated::CountDownTimerClass {
    pub unsafe fn Set(this: *mut Self, set: i32, start: i32) -> i32 {
        add_event(7, std::ptr::null(), &[set as i64, start as i64]);
        (*this).DelayTime = crate::CLOCK_TICKS as i32;
        set
    }

    pub unsafe fn Time(this: *mut Self) -> i32 {
        let value = (*this).DelayTime;
        add_event(8, std::ptr::null(), &[value as i64]);
        if (*this).DelayTime > 0 {
            (*this).DelayTime -= 1;
        }
        value
    }
}

impl generated::GraphicBufferClass {
    pub unsafe fn construct(this: *mut Self, w: i32, h: i32, buffer: *mut c_void) {
        (*this).Width = w;
        (*this).Height = h;
        (*this).Buffer = buffer;
    }

    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        (*this).Width
    }

    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        (*this).Height
    }

    pub unsafe fn Clear(this: *mut Self) {
        add_event(13, std::ptr::null(), &[object_id(this)]);
    }

    pub unsafe fn Blit(this: *mut Self, dest: *mut Self) {
        add_event(16, std::ptr::null(), &[object_id(this), object_id(dest)]);
    }

    pub unsafe fn Scale(
        this: *mut Self,
        dest: *mut Self,
        src_x: i32,
        src_y: i32,
        dst_x: i32,
        dst_y: i32,
        src_w: i32,
        src_h: i32,
        dst_w: i32,
        dst_h: i32,
    ) {
        add_event(
            5,
            std::ptr::null(),
            &[
                object_id(this),
                object_id(dest),
                src_x as i64,
                src_y as i64,
                dst_x as i64,
                dst_y as i64,
                src_w as i64,
                src_h as i64,
                dst_w as i64,
                dst_h as i64,
            ],
        );
    }

    pub unsafe fn Fill_Rect(this: *mut Self, sx: i32, sy: i32, dx: i32, dy: i32, color: u8) {
        add_event(
            37,
            std::ptr::null(),
            &[
                object_id(this),
                sx as i64,
                sy as i64,
                dx as i64,
                dy as i64,
                color as i64,
            ],
        );
    }
}

impl generated::TextBlitClass {
    pub unsafe fn Clear(this: *mut Self) {
        let _ = this;
        add_event(14, std::ptr::null(), &[]);
    }
}

impl generated::ScoreClass {
    pub unsafe fn Presentation(this: *mut Self) {
        let _ = this;
        add_event(1, std::ptr::null(), &[]);
    }
}

impl generated::ScorePrintClass {
    pub unsafe fn construct(
        this: *mut Self,
        string: *const c_void,
        xpos: i32,
        ypos: i32,
        palette: *const c_void,
        background: i32,
    ) {
        let _ = (this, background);
        let pal = palette as *const u8;
        let mut packed = 0i64;
        if !pal.is_null() {
            for i in 0..4 {
                packed |= (*pal.add(i) as i64) << (8 * i);
            }
        }
        add_event(
            30,
            string as *const c_char,
            &[xpos as i64, ypos as i64, packed],
        );
    }
}

impl generated::Keyboard {
    pub unsafe fn Get() -> i32 {
        let key = crate::KEY_VALUE;
        add_event(32, std::ptr::null(), &[key as i64]);
        key
    }

    pub unsafe fn Check() -> i32 {
        let checked = if crate::KEYBOARD_FALSE_CALLS > 0 {
            crate::KEYBOARD_FALSE_CALLS -= 1;
            0
        } else {
            1
        };
        add_event(33, std::ptr::null(), &[checked as i64]);
        checked
    }

    pub unsafe fn Clear() {
        add_event(27, std::ptr::null(), &[]);
    }
}

// ---------------------------------------------------------------------------
// The free-function closure.
// ---------------------------------------------------------------------------

pub unsafe fn Play_Movie_18(name: *const c_char, theme: generated::ThemeType, clrscrn: bool) {
    add_event(0, name, &[theme as i64, clrscrn as i64]);
}

pub unsafe extern "C" fn Call_Back_20() {
    add_event(9, std::ptr::null(), &[]);
}

pub unsafe fn Fade_Palette_To_19(
    palette: *mut c_void,
    delay: u32,
    callback: Option<unsafe extern "C" fn()>,
) {
    let value = palette as usize;
    let which = if value == crate::BLACK_PALETTE as usize {
        0
    } else if value == crate::PALETTE as usize {
        1
    } else {
        2
    };
    add_event(
        3,
        std::ptr::null(),
        &[which, delay as i64, callback.is_some() as i64],
    );
}

pub unsafe fn Call_Back_Delay_40(time: i32) {
    add_event(10, std::ptr::null(), &[time as i64]);
}

pub unsafe fn Hide_Mouse_29() {
    add_event(18, std::ptr::null(), &[]);
}

pub unsafe fn Show_Mouse_32() {
    add_event(19, std::ptr::null(), &[]);
}

pub unsafe fn Wait_Vert_Blank_30() {
    add_event(20, std::ptr::null(), &[]);
}

pub unsafe fn Set_Palette_31(palette: *mut c_void) {
    let which = if palette == crate::LOADED_PALETTE {
        3
    } else {
        0
    };
    add_event(21, std::ptr::null(), &[which]);
}

pub unsafe fn Increase_Palette_Luminance_33(
    palette: *mut u8,
    red: i32,
    green: i32,
    blue: i32,
    cap: i32,
) {
    add_event(
        24,
        std::ptr::null(),
        &[
            (!palette.is_null()) as i64,
            red as i64,
            green as i64,
            blue as i64,
            cap as i64,
        ],
    );
}

pub unsafe fn Read_Interpolation_Palette_34(name: *const c_char) {
    add_event(25, name, &[]);
}

pub unsafe fn Interpolate_2X_Scale_35(
    source: *mut generated::GraphicBufferClass,
    dest: *mut generated::GraphicBufferClass,
    name: *const c_char,
) {
    add_event(26, name, &[object_id(source), object_id(dest)]);
}

pub unsafe fn Set_Font_25(fontptr: *const c_void) -> *mut c_void {
    let which = if fontptr as usize == crate::SCORE_FONT_PTR as usize {
        0
    } else if fontptr.is_null() {
        1
    } else {
        2
    };
    add_event(11, std::ptr::null(), &[which, 1]);
    DUMMY_FONT_ADDR as *mut c_void
}

pub unsafe fn Clear_KeyBuffer_22() {
    add_event(6, std::ptr::null(), &[]);
}

pub unsafe fn Load_Uncompress_21(
    file: *mut generated::CCFileClass,
    uncomp: *mut generated::GraphicBufferClass,
    dest: *mut generated::GraphicBufferClass,
    reserved: *mut c_void,
) -> i64 {
    let reserved_flag = if reserved as usize == crate::PALETTE as usize {
        1
    } else {
        0
    };
    add_event(
        4,
        name_ptr((*file).Name),
        &[4, object_id(uncomp), object_id(dest), reserved_flag],
    );
    0
}

pub unsafe fn Load_Uncompress_27(
    file: *mut generated::CCFileClass,
    uncomp: *mut generated::GraphicBufferClass,
    dest: *mut generated::GraphicBufferClass,
) -> i64 {
    add_event(
        4,
        name_ptr((*file).Name),
        &[3, object_id(uncomp), object_id(dest)],
    );
    0
}

pub unsafe fn Load_Alloc_Data_26(file: *mut generated::CCFileClass) -> *mut c_void {
    add_event(15, name_ptr((*file).Name), &[1]);
    let palette = Box::into_raw(Box::new([0u8; 16])) as *mut c_void;
    crate::LOADED_PALETTE = palette;
    palette
}

pub unsafe fn Load_Sample_28(name: *const c_char) -> *mut c_void {
    crate::SAMPLE_COUNTER += 1;
    let sample = if crate::SAMPLE_COUNTER == 1 {
        KANEFINL_ADDR
    } else {
        LOOPIE6M_ADDR
    };
    add_event(17, name, &[sample_id(sample as *const c_void)]);
    sample as *mut c_void
}

pub unsafe fn Free_Sample_41(sample: *const c_void) {
    add_event(34, std::ptr::null(), &[sample_id(sample)]);
}

pub unsafe fn Play_Sample_36(
    sample: *const c_void,
    priority: i32,
    volume: i32,
    _panloc: i16,
) -> i32 {
    add_event(
        28,
        std::ptr::null(),
        &[sample_id(sample), priority as i64, volume as i64],
    );
    1
}

pub unsafe fn Is_Sample_Playing_37(sample: *const c_void) -> i32 {
    let id = sample_id(sample);
    let playing = if id == 1 {
        crate::KANEFINL_PLAYING
    } else if id == 2 {
        crate::LOOPIE6M_PLAYING
    } else {
        0
    };
    add_event(29, std::ptr::null(), &[id, playing as i64]);
    playing
}

pub unsafe fn Alloc_Object_38(object: *mut generated::ScorePrintClass) -> i32 {
    for i in 0..8 {
        if crate::SCORE_OBJS[i].is_null() {
            crate::SCORE_OBJS[i] = object;
            add_event(31, std::ptr::null(), &[i as i64]);
            return i as i32;
        }
    }
    0
}

pub unsafe fn Text_String_39(string: i32) -> *const c_char {
    if string == 675 {
        b"Select a target\0".as_ptr() as *const c_char
    } else {
        b"\0".as_ptr() as *const c_char
    }
}

/// cpp2rust lowers `sprintf(fname, "NODEND%d", selection)` to this helper.
pub unsafe fn cnc_sprintf(dest: *mut c_char, _format: *const c_char, args: Box<[i64; 1]>) -> i32 {
    let mut digits = [0u8; 24];
    let number = args[0];
    let negative = number < 0;
    let mut value = if negative { -number } else { number } as u64;
    let mut count = 0;
    loop {
        digits[count] = b'0' + (value % 10) as u8;
        value /= 10;
        count += 1;
        if value == 0 {
            break;
        }
    }
    let mut out = [0u8; 40];
    let prefix = b"NODEND";
    let mut i = 0;
    for byte in prefix {
        out[i] = *byte;
        i += 1;
    }
    if negative {
        out[i] = b'-';
        i += 1;
    }
    while count > 0 {
        count -= 1;
        out[i] = digits[count];
        i += 1;
    }
    for j in 0..=i {
        *dest.add(j) = out[j] as c_char;
    }
    i as i32
}
