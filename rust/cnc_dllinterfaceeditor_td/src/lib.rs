//! `TIBERIANDAWN/DLLInterfaceEditor.cpp` -- the Tiberian Dawn map-editor
//! DLL boundary: map load by faction/scenario name, cell/template
//! queries, the cell texture buffer palette expansion into a COM
//! SAFEARRAY, and the scenario-name sweep.
//!
//! Measured with `tools/measure_units.py --defines shipped
//! TIBERIANDAWN/DLLInterfaceEditor.cpp`: **497 own live lines**. The
//! umbrella closure is the recorded wall (Lane H1: clang++ 1770 errors,
//! cpp2rust abort at `rawfile.h:269 INVALID_HANDLE_VALUE`); the
//! stub-header route closes it the way the RA twin's closure closes:
//! `cpp/extracted/dllinterfaceeditor_td/dllinterfaceeditorstub_td.h`/`.cpp`
//! supplies the flattened reached slice -- Map/Cell/Template/CCFile/
//! MixFile/GraphicBuffer/GraphicViewPort recorders over scripted state,
//! the flat GamePalette seam, the placement-new palette allocation, and
//! the malloc-backed SAFEARRAY surface -- translated with the unit so
//! both halves of the differential harness run the identical closure.
//! `tools/prepare_dllinterfaceeditor_td.py` routes the umbrellas and
//! asserts the extraction; `tools/patch_dllinterfaceeditor_td_output.py`
//! pins the shipped values and routes the sprintf/snprintf/stdio sites
//! onto the helpers below.
//!
//! Shipped quirks the translation keeps, pinned by the harness:
//!
//! * `CNC_Editor_Startup` allocates the four 768-byte palettes with
//!   `new(MEM_CLEAR|MEM_REAL)`, fills WhitePalette with 63, calls
//!   `Set_Palette(GamePalette)` and nulls the theater pointers, returning
//!   SUCCESS (the RA twin's body is commented out and returns FAILURE).
//! * `CNC_Editor_Load_Map_By_Scenario_Name` is a stub returning FAILURE.
//! * The NOD scenario-81 hack rewrites the index to 21 before the CD
//!   selection falls through to CD5.
//! * `CNC_Editor_Load_Map` leaves `CD` at its initial 1 when the house
//!   name matches none of GDI/NOD/MULTI/JUR (ScenPlayer/GameToPlay keep
//!   their previous values); the harness drives matched names plus the
//!   CD-default path through JUR.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

use std::ffi::{c_char, c_void};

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
    include!("generated.rs");
}

pub use generated::*;

// ---------------------------------------------------------------------------
// snprintf/fprintf helpers the patch reroutes onto (see
// tools/patch_dllinterfaceeditor_td_output.py). Each formats through
// cnc_sprintf into a stack buffer, then truncates (snprintf) or writes
// (fprintf) exactly as the shipped libc call would.
// ---------------------------------------------------------------------------

unsafe fn format_into_temp(
    fmt: *const c_char,
    args: Box<[libcshim::CrtArg]>,
    temp: &mut [c_char],
) -> i32 {
    unsafe { libcshim::cnc_sprintf(temp.as_mut_ptr(), fmt, args) }
}

unsafe fn copy_truncated(dst: *mut c_char, size: usize, temp: &[c_char], n: i32) -> i32 {
    if dst.is_null() || size == 0 {
        return n;
    }
    let len = if n < 0 { 0 } else { n as usize };
    let take = len.min(temp.len().saturating_sub(1)).min(size - 1);
    unsafe {
        std::ptr::copy_nonoverlapping(temp.as_ptr(), dst, take);
        *dst.add(take) = 0;
    }
    n
}

/// `snprintf(dst, size, fmt, arg, value)` for the `"%s-%04d"` site.
/// # Safety: `dst` valid for `size` bytes; `fmt`/`arg` NUL-terminated.
#[allow(clippy::missing_safety_doc)]
pub unsafe fn cnc_editor_snprintf_sd(
    dst: *mut c_char,
    size: usize,
    fmt: *const c_char,
    arg: *const c_char,
    value: i32,
) -> i32 {
    let mut temp = [0 as c_char; 4096];
    let n = unsafe {
        format_into_temp(
            fmt,
            Box::new([libcshim::CrtArg::Str(arg), libcshim::CrtArg::from(value)]),
            &mut temp,
        )
    };
    unsafe { copy_truncated(dst, size, &temp, n) }
}

/// `snprintf(dst, size, fmt, value)` for the disk-names file path site.
/// # Safety: `dst` valid for `size` bytes; `fmt` NUL-terminated.
#[allow(clippy::missing_safety_doc)]
pub unsafe fn cnc_editor_snprintf_d(
    dst: *mut c_char,
    size: usize,
    fmt: *const c_char,
    value: i32,
) -> i32 {
    let mut temp = [0 as c_char; 4096];
    let n = unsafe { format_into_temp(fmt, Box::new([libcshim::CrtArg::from(value)]), &mut temp) };
    unsafe { copy_truncated(dst, size, &temp, n) }
}

/// `fprintf(stream, fmt, arg)` for the one-string sweep lines.
/// # Safety: `stream`/`fmt`/`arg` valid as for `fprintf`.
#[allow(clippy::missing_safety_doc)]
pub unsafe fn cnc_editor_fprintf_s(
    stream: *mut c_void,
    fmt: *const c_char,
    arg: *const c_char,
) -> i32 {
    let mut temp = [0 as c_char; 4096];
    let n = unsafe { format_into_temp(fmt, Box::new([libcshim::CrtArg::Str(arg)]), &mut temp) };
    if n > 0 {
        unsafe {
            libcshim::cnc_fwrite(temp.as_ptr().cast::<c_void>(), 1, n as usize, stream);
        }
    }
    n
}

/// `fprintf(stream, fmt, arg1, arg2)` for the sweep header line.
/// # Safety: `stream`/`fmt`/`arg1`/`arg2` valid as for `fprintf`.
#[allow(clippy::missing_safety_doc)]
pub unsafe fn cnc_editor_fprintf_ss(
    stream: *mut c_void,
    fmt: *const c_char,
    arg1: *const c_char,
    arg2: *const c_char,
) -> i32 {
    let mut temp = [0 as c_char; 4096];
    let n = unsafe {
        format_into_temp(
            fmt,
            Box::new([libcshim::CrtArg::Str(arg1), libcshim::CrtArg::Str(arg2)]),
            &mut temp,
        )
    };
    if n > 0 {
        unsafe {
            libcshim::cnc_fwrite(temp.as_ptr().cast::<c_void>(), 1, n as usize, stream);
        }
    }
    n
}

/// `fprintf(stream, fmt)` with no conversion (the sweep's blank line).
/// # Safety: `stream`/`fmt` valid as for `fprintf`.
#[allow(clippy::missing_safety_doc)]
pub unsafe fn cnc_editor_fprintf_0(stream: *mut c_void, fmt: *const c_char) -> i32 {
    let mut temp = [0 as c_char; 4096];
    let n = unsafe { format_into_temp(fmt, Box::new([] as [libcshim::CrtArg; 0]), &mut temp) };
    if n > 0 {
        unsafe {
            libcshim::cnc_fwrite(temp.as_ptr().cast::<c_void>(), 1, n as usize, stream);
        }
    }
    n
}

/// `calloc(nmemb, size)`: the stub's SAFEARRAY/pixel-buffer/palette
/// allocation (libcshim carries no calloc).
/// # Safety: arguments as for `calloc`.
#[allow(clippy::missing_safety_doc)]
pub unsafe fn cnc_editor_calloc(nmemb: usize, size: usize) -> *mut c_void {
    unsafe extern "C" {
        #[link_name = "calloc"]
        fn libc_calloc(nmemb: usize, size: usize) -> *mut c_void;
    }
    unsafe { libc_calloc(nmemb, size) }
}

/// `strcat(dest, src)`: the stub MixFile Free log appends through it.
/// # Safety: both NUL-terminated; `dest` has room for `src`.
#[allow(clippy::missing_safety_doc)]
pub unsafe fn cnc_editor_strcat(dest: *mut c_char, src: *const c_char) -> *mut c_char {
    unsafe {
        let mut d = dest;
        while *d != 0 {
            d = d.add(1);
        }
        let mut s = src;
        loop {
            *d = *s;
            if *s == 0 {
                break;
            }
            d = d.add(1);
            s = s.add(1);
        }
        dest
    }
}

// ---------------------------------------------------------------------------
// Friendly wrappers over the shipped definitions.
// ---------------------------------------------------------------------------

pub fn startup() -> i32 {
    unsafe { CNC_Editor_Startup_97() }
}
pub fn cleanup() -> i32 {
    unsafe { CNC_Editor_Cleanup_98() }
}
pub fn load_mix_files() {
    unsafe { CNC_Editor_Load_Mix_Files_99() }
}
/// # Safety: both strings NUL-terminated.
pub unsafe fn setup_content_directory_named(
    cncdata_directory: *mut c_char,
    cd_directory: *mut c_char,
) {
    unsafe { CNC_Editor_Setup_Content_Directory_100(cncdata_directory, cd_directory) }
}
/// # Safety: `cncdata_directory` NUL-terminated.
pub unsafe fn setup_content_directory(cncdata_directory: *mut c_char, cd_index: i32) {
    unsafe { CNC_Editor_Setup_Content_Directory_102(cncdata_directory, cd_index) }
}
/// # Safety: all string arguments NUL-terminated.
pub unsafe fn load_map(
    cncdata_directory: *mut c_char,
    house_name: *mut c_char,
    scenario_index: i32,
    east_west: *mut c_char,
    variant: *mut c_char,
) -> i32 {
    unsafe {
        CNC_Editor_Load_Map_103(
            cncdata_directory,
            house_name,
            scenario_index,
            east_west,
            variant,
        )
    }
}
/// # Safety: both string arguments NUL-terminated.
pub unsafe fn load_map_by_scenario_name(
    cncdata_directory: *mut c_char,
    scenario_name: *mut c_char,
) -> i32 {
    unsafe { CNC_Editor_Load_Map_By_Scenario_Name_105(cncdata_directory, scenario_name) }
}
pub fn clear_map() -> i32 {
    unsafe { CNC_Editor_Clear_Map_104() }
}
/// # Safety: the three out-pointers valid.
pub unsafe fn get_map_stats(map_width: *mut i32, map_height: *mut i32, theater: *mut i32) -> i32 {
    unsafe { CNC_Editor_Get_Map_Stats_106(map_width, map_height, theater) }
}
/// # Safety: `cell_name` valid for `cell_name_size` bytes; out-pointers valid.
pub unsafe fn get_cell_data_by_index(
    cell_index: i32,
    cell_name: *mut c_char,
    cell_name_size: u64,
    template_type: *mut i32,
    template_icon_index: *mut i32,
) -> i32 {
    unsafe {
        CNC_Editor_Get_Cell_Data_By_Index_107(
            cell_index,
            cell_name,
            cell_name_size as u32,
            template_type,
            template_icon_index,
        )
    }
}
/// # Safety: `cell_name` valid for `cell_name_size` bytes; out-pointers valid.
pub unsafe fn get_cell_data(
    x: i32,
    y: i32,
    cell_name: *mut c_char,
    cell_name_size: u64,
    template_type: *mut i32,
    template_icon_index: *mut i32,
) -> i32 {
    unsafe {
        CNC_Editor_Get_Cell_Data_108(
            x,
            y,
            cell_name,
            cell_name_size as u32,
            template_type,
            template_icon_index,
        )
    }
}
/// # Safety: out-pointers valid; the SAFEARRAY out-slot valid.
pub unsafe fn get_cell_texture_buffer(
    x: i32,
    y: i32,
    out_width: *mut i32,
    out_height: *mut i32,
    out_texture_array: *mut *mut tagSAFEARRAY,
) -> i32 {
    unsafe {
        CNC_Editor_Get_Cell_Texture_Buffer_109(x, y, out_width, out_height, out_texture_array)
    }
}
/// # Safety: `template_points` slot valid.
pub unsafe fn get_template_data(
    template_type_index: i32,
    template_points: *mut *mut tagSAFEARRAY,
) -> i32 {
    unsafe { CNC_Editor_Get_Template_Data_110(template_type_index, template_points) }
}
/// # Safety: `cncdata_directory` NUL-terminated.
pub unsafe fn get_scenario_names(cncdata_directory: *mut c_char, cd: i32) -> i32 {
    unsafe { CNC_Editor_Get_Scenario_Names_111(cncdata_directory, cd) }
}

pub fn xy_cell(x: i32, y: i32) -> i16 {
    unsafe { XY_Cell_73(x, y) }
}
pub fn cell_x(cell: i16) -> i32 {
    unsafe { Cell_X_74(cell) }
}
pub fn cell_y(cell: i16) -> i32 {
    unsafe { Cell_Y_75(cell) }
}

// ---------------------------------------------------------------------------
// Stub control seam: setters/getters over the translated stub recorders.
// The C++ reference exposes the same state as the `Stub_*` globals and
// struct fields in dllinterfaceeditorstub_td.h.
// ---------------------------------------------------------------------------

unsafe fn copy_to_array(dst: *mut c_char, cap: usize, src: *const c_char) {
    if dst.is_null() || cap == 0 {
        return;
    }
    if src.is_null() {
        unsafe { *dst = 0 };
        return;
    }
    let mut n = 0usize;
    while n + 1 < cap {
        let ch = unsafe { *src.add(n) };
        unsafe { *dst.add(n) = ch };
        if ch == 0 {
            return;
        }
        n += 1;
    }
    unsafe { *dst.add(cap - 1) = 0 };
}

pub fn stub_reset() {
    unsafe { Stub_ResetRecorders_91() }
}
pub fn stub_set_ccfile_available(v: i32) {
    unsafe { *Stub_CCFileAvailable_27_get_mut() = v };
}
pub fn stub_set_safe_array_fail_access(v: i32) {
    unsafe { *Stub_SafeArrayFailAccess_23_get_mut() = v };
}
pub fn stub_set_map_fields(x: i32, y: i32, w: i32, h: i32, theater: i32) {
    unsafe {
        let map = Map_48_get_mut();
        (*map).MapCellX = x;
        (*map).MapCellY = y;
        (*map).MapCellWidth = w;
        (*map).MapCellHeight = h;
        (*map).Theater = theater;
    }
}
pub fn stub_set_editor_map_initialized(v: i32) {
    unsafe { *EditorMapInitialized_93_get_mut() = v != 0 };
}
/// # Safety: `name` NUL-terminated or null; `image_data` recorded verbatim.
pub unsafe fn stub_set_cell(
    cell: i32,
    has_info: i32,
    name: *const c_char,
    icon: i32,
    ttype: i32,
    image_data: *const c_void,
) {
    unsafe {
        let map = Map_48_get_mut();
        let idx = (cell as u16) as usize;
        let cells = MapClass::Ensure_Cells(map);
        let c = &mut *cells.add(idx);
        c.Stub_HasTemplateInfo = has_info != 0;
        copy_to_array(c.Stub_TemplateName.as_mut_ptr(), 16, name);
        c.Stub_TemplateIcon = icon;
        c.TType = ttype;
        c.Stub_ImageData = image_data as *mut c_void;
    }
}
/// # Safety: `occupy` points at a REFRESH_EOL-terminated short list (or null).
pub unsafe fn stub_set_template(image_data: *const c_void, occupy: *const i16) {
    unsafe {
        let t = Stub_TemplateInstance_45_get_mut();
        (*t).Stub_ImageData = image_data as *mut c_void;
        (*t).Stub_OccupyList = occupy;
    }
}
pub fn stub_set_palette_byte(index: u32, value: u8) {
    unsafe { Stub_SetPaletteByte_89(index, value) }
}
pub fn stub_zero_palette() {
    unsafe { Stub_ZeroPalette_90() }
}
/// Null the four palette pointers without freeing (harness reset seam;
/// the previous allocations leak, as a test-process reset may).
pub fn stub_set_palette_pointers_null() {
    unsafe {
        *BlackPalette_1_get_mut() = std::ptr::null_mut();
        *GamePalette_2_get_mut() = std::ptr::null_mut();
        *OriginalPalette_3_get_mut() = std::ptr::null_mut();
        *WhitePalette_4_get_mut() = std::ptr::null_mut();
    }
}
/// # Safety: `data` valid for `len` bytes.
pub unsafe fn stub_set_file_read_data(data: *const c_char, len: i32) {
    unsafe { Stub_SetFileReadData_82(data, len) }
}
pub fn stub_set_map_read_binary_ok(v: i32) {
    unsafe { *Stub_MapReadBinaryOK_54_get_mut() = v };
}
pub fn stub_set_map_read_binary_crc(v: u64) {
    unsafe { *Stub_MapReadBinaryCRC_55_get_mut() = v as u32 };
}
pub fn stub_set_read_movies_ok(v: i32) {
    unsafe { *Stub_ReadMoviesOK_68_get_mut() = v };
}
/// # Safety: `s` NUL-terminated or null.
pub unsafe fn stub_set_scen_name_script(s: *const c_char) {
    unsafe {
        let arr = Stub_ScenarioNameScript_62_get_mut();
        copy_to_array(arr.as_mut_ptr(), arr.len(), s);
    }
}
/// `which`: 0 IntroMovie, 1 ActionMovie, 2 BriefMovie, 3 WinMovie,
/// 4 LoseMovie, 5 MovieThemeName (EXTERNS.H order).
/// # Safety: `s` NUL-terminated or null.
pub unsafe fn stub_set_movie_name(which: i32, s: *const c_char) {
    unsafe {
        match which {
            0 => copy_to_array(IntroMovie_12_get_mut().as_mut_ptr(), 512, s),
            1 => copy_to_array(ActionMovie_13_get_mut().as_mut_ptr(), 512, s),
            2 => copy_to_array(BriefMovie_14_get_mut().as_mut_ptr(), 512, s),
            3 => copy_to_array(WinMovie_15_get_mut().as_mut_ptr(), 512, s),
            4 => copy_to_array(LoseMovie_16_get_mut().as_mut_ptr(), 512, s),
            _ => copy_to_array(MovieThemeName_17_get_mut().as_mut_ptr(), 512, s),
        }
    }
}

pub fn stub_get_editor_map_initialized() -> i32 {
    unsafe {
        if *EditorMapInitialized_93_get() {
            1
        } else {
            0
        }
    }
}
pub fn stub_get_scen_player() -> i32 {
    unsafe { *ScenPlayer_5_get() as i32 }
}
pub fn stub_get_game_to_play() -> i32 {
    unsafe { *GameToPlay_6_get() as i32 }
}
pub fn stub_get_scenario() -> i32 {
    unsafe { *Scenario_7_get() as i32 }
}
pub fn stub_get_scen_dir() -> i32 {
    unsafe { *ScenDir_8_get() as i32 }
}
pub fn stub_get_scenario_crc() -> u64 {
    unsafe { (*ScenarioCRC_10_get()).into() }
}
pub fn stub_set_scenario_crc(v: u64) {
    unsafe { *ScenarioCRC_10_get_mut() = v as u32 };
}
pub fn stub_get_build_level() -> i32 {
    unsafe { *BuildLevel_11_get() }
}
/// # Safety: `dst` valid for `cap` bytes.
pub unsafe fn stub_get_scenario_name(dst: *mut c_char, cap: usize) {
    unsafe { copy_to_array(dst, cap, ScenarioName_9_get().as_ptr()) }
}
pub fn stub_get_theater_data_null() -> i32 {
    unsafe {
        if (*TheaterData_39_get()).is_null() {
            1
        } else {
            0
        }
    }
}
pub fn stub_get_low_theater_data_null() -> i32 {
    unsafe {
        if (*LowTheaterData_40_get()).is_null() {
            1
        } else {
            0
        }
    }
}
pub fn stub_get_theater_icons_null() -> i32 {
    unsafe {
        if (*TheaterIcons_41_get()).is_null() {
            1
        } else {
            0
        }
    }
}
pub fn stub_get_black_palette_null() -> i32 {
    unsafe {
        if (*BlackPalette_1_get()).is_null() {
            1
        } else {
            0
        }
    }
}
pub fn stub_get_game_palette_null() -> i32 {
    unsafe {
        if (*GamePalette_2_get()).is_null() {
            1
        } else {
            0
        }
    }
}
pub fn stub_get_original_palette_null() -> i32 {
    unsafe {
        if (*OriginalPalette_3_get()).is_null() {
            1
        } else {
            0
        }
    }
}
pub fn stub_get_white_palette_null() -> i32 {
    unsafe {
        if (*WhitePalette_4_get()).is_null() {
            1
        } else {
            0
        }
    }
}
pub fn stub_get_white_palette_byte(index: usize) -> i32 {
    unsafe {
        let p = *WhitePalette_4_get();
        if p.is_null() || index >= 768 {
            -1
        } else {
            *p.add(index) as i32
        }
    }
}
pub fn stub_get_game_palette_byte(index: usize) -> i32 {
    unsafe {
        let p = *GamePalette_2_get();
        if p.is_null() || index >= 768 {
            -1
        } else {
            *p.add(index) as i32
        }
    }
}
pub fn stub_get_window_list(window: usize, index: usize) -> i32 {
    unsafe { WindowList_0_get()[window & 0xF][index & 0x7] }
}
pub fn stub_set_window_list(window: usize, index: usize, v: i32) {
    unsafe { WindowList_0_get_mut()[window & 0xF][index & 0x7] = v };
}

macro_rules! counter_getter {
    ($name:ident, $acc:ident) => {
        pub fn $name() -> i32 {
            unsafe { *$acc() }
        }
    };
}

counter_getter!(stub_get_ccfile_ctor_count, Stub_CCFileCtorCount_24_get);
counter_getter!(
    stub_get_ccfile_is_available_count,
    Stub_CCFileIsAvailableCount_28_get
);
counter_getter!(
    stub_get_clear_search_drives_count,
    Stub_ClearSearchDrivesCount_29_get
);
counter_getter!(stub_get_reset_raw_path_count, Stub_ResetRawPathCount_30_get);
counter_getter!(
    stub_get_set_search_drives_count,
    Stub_SetSearchDrivesCount_31_get
);
counter_getter!(stub_get_file_read_count, Stub_FileReadCount_35_get);
counter_getter!(stub_get_file_read_last_size, Stub_FileReadLastSize_36_get);
counter_getter!(stub_get_mixfile_ctor_count, Stub_MixFileCtorCount_37_get);
counter_getter!(stub_get_mixfile_cache_count, Stub_MixFileCacheCount_42_get);
counter_getter!(stub_get_mixfile_free_count, Stub_MixFileFreeCount_43_get);
counter_getter!(stub_get_template_ref_count, Stub_TemplateRefCount_46_get);
counter_getter!(stub_get_template_last_index, Stub_TemplateLastIndex_47_get);
counter_getter!(
    stub_get_map_one_time_editor_count,
    Stub_MapOneTimeEditorCount_49_get
);
counter_getter!(stub_get_map_init_clear_count, Stub_MapInitClearCount_50_get);
counter_getter!(stub_get_map_read_ini_count, Stub_MapReadINICount_51_get);
counter_getter!(
    stub_get_map_read_binary_count,
    Stub_MapReadBinaryCount_53_get
);
counter_getter!(
    stub_get_set_scenario_name_count,
    Stub_SetScenarioNameCount_57_get
);
counter_getter!(
    stub_get_set_scenario_name_last_scenario,
    Stub_SetScenarioNameLastScenario_58_get
);
counter_getter!(
    stub_get_set_scenario_name_last_player,
    Stub_SetScenarioNameLastPlayer_59_get
);
counter_getter!(
    stub_get_set_scenario_name_last_dir,
    Stub_SetScenarioNameLastDir_60_get
);
counter_getter!(
    stub_get_set_scenario_name_last_var,
    Stub_SetScenarioNameLastVar_61_get
);
counter_getter!(stub_get_set_palette_count, Stub_SetPaletteCount_63_get);
counter_getter!(
    stub_get_set_shape_buffer_count,
    Stub_SetShapeBufferCount_65_get
);
counter_getter!(
    stub_get_set_shape_buffer_last_size,
    Stub_SetShapeBufferLastSize_66_get
);
counter_getter!(stub_get_read_movies_count, Stub_ReadMoviesCount_67_get);
counter_getter!(
    stub_get_read_movies_last_fresh,
    Stub_ReadMoviesLastFresh_70_get
);
counter_getter!(stub_get_draw_stamp_count, Stub_DrawStampCount_71_get);
counter_getter!(stub_get_draw_stamp_last_icon, Stub_DrawStampLastIcon_72_get);
counter_getter!(
    stub_get_safe_array_create_count,
    Stub_SafeArrayCreateCount_18_get
);
counter_getter!(stub_get_safe_array_last_vt, Stub_SafeArrayLastVT_19_get);
counter_getter!(
    stub_get_safe_array_access_count,
    Stub_SafeArrayAccessCount_21_get
);
counter_getter!(
    stub_get_safe_array_unaccess_count,
    Stub_SafeArrayUnaccessCount_22_get
);

pub fn stub_get_safe_array_last_elements() -> u64 {
    unsafe { (*Stub_SafeArrayLastElements_20_get()).into() }
}
pub fn stub_get_map_read_ini_checksum() -> u64 {
    unsafe { (*Stub_MapReadINIChecksum_52_get()).into() }
}

/// # Safety: `dst` valid for `cap` bytes.
pub unsafe fn stub_get_ccfile_last_name(dst: *mut c_char, cap: usize) {
    unsafe { copy_to_array(dst, cap, Stub_CCFileLastName_25_get().as_ptr()) }
}
/// # Safety: `dst` valid for `cap` bytes.
pub unsafe fn stub_get_set_search_drives_last(dst: *mut c_char, cap: usize) {
    unsafe { copy_to_array(dst, cap, Stub_SetSearchDrivesLast_32_get().as_ptr()) }
}
/// # Safety: `dst` valid for `cap` bytes.
pub unsafe fn stub_get_mixfile_last_ctor(dst: *mut c_char, cap: usize) {
    unsafe { copy_to_array(dst, cap, Stub_MixFileLastCtor_38_get().as_ptr()) }
}
/// # Safety: `dst` valid for `cap` bytes.
pub unsafe fn stub_get_mixfile_free_log(dst: *mut c_char, cap: usize) {
    unsafe { copy_to_array(dst, cap, Stub_MixFileFreeLog_44_get().as_ptr()) }
}
/// # Safety: `dst` valid for `cap` bytes.
pub unsafe fn stub_get_map_read_binary_last_root(dst: *mut c_char, cap: usize) {
    unsafe { copy_to_array(dst, cap, Stub_MapReadBinaryLastRoot_56_get().as_ptr()) }
}
/// # Safety: `dst` valid for `cap` bytes.
pub unsafe fn stub_get_read_movies_last_root(dst: *mut c_char, cap: usize) {
    unsafe { copy_to_array(dst, cap, Stub_ReadMoviesLastRoot_69_get().as_ptr()) }
}

/// SAFEARRAY readers for the harness/parity (the struct is malloc-backed
/// by the stub's SafeArrayCreate).
///
/// # Safety: `arr` a SafeArrayCreate result (or null).
pub unsafe fn safearray_elements(arr: *const tagSAFEARRAY) -> u64 {
    unsafe {
        if arr.is_null() {
            0
        } else {
            (*arr).cElements.into()
        }
    }
}
/// # Safety: `arr` a SafeArrayCreate result (or null).
pub unsafe fn safearray_vt(arr: *const tagSAFEARRAY) -> i32 {
    unsafe {
        if arr.is_null() {
            -1
        } else {
            (*arr).vt as i32
        }
    }
}
/// # Safety: `arr` a SafeArrayCreate result; `index` within the data.
pub unsafe fn safearray_byte(arr: *const tagSAFEARRAY, index: usize) -> i32 {
    unsafe {
        if arr.is_null() || (*arr).data.is_null() {
            -1
        } else {
            *((*arr).data as *const u8).add(index) as i32
        }
    }
}
/// # Safety: `arr` a VT_I4 SafeArrayCreate result; `index` within the data.
pub unsafe fn safearray_int(arr: *const tagSAFEARRAY, index: usize) -> i32 {
    unsafe {
        if arr.is_null() || (*arr).data.is_null() {
            -1
        } else {
            *((*arr).data as *const i32).add(index)
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI surface for the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_startup() -> i32 {
    startup()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_cleanup() -> i32 {
    cleanup()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_load_mix_files() {
    load_mix_files()
}
/// # Safety: see `setup_content_directory_named`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_setup_content_directory_named(
    cncdata_directory: *mut c_char,
    cd_directory: *mut c_char,
) {
    unsafe { setup_content_directory_named(cncdata_directory, cd_directory) }
}
/// # Safety: see `setup_content_directory`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_setup_content_directory(
    cncdata_directory: *mut c_char,
    cd_index: i32,
) {
    unsafe { setup_content_directory(cncdata_directory, cd_index) }
}
/// # Safety: see `load_map`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_load_map(
    cncdata_directory: *mut c_char,
    house_name: *mut c_char,
    scenario_index: i32,
    east_west: *mut c_char,
    variant: *mut c_char,
) -> i32 {
    unsafe {
        load_map(
            cncdata_directory,
            house_name,
            scenario_index,
            east_west,
            variant,
        )
    }
}
/// # Safety: see `load_map_by_scenario_name`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_load_map_by_scenario_name(
    cncdata_directory: *mut c_char,
    scenario_name: *mut c_char,
) -> i32 {
    unsafe { load_map_by_scenario_name(cncdata_directory, scenario_name) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_clear_map() -> i32 {
    clear_map()
}
/// # Safety: see `get_map_stats`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_get_map_stats(
    map_width: *mut i32,
    map_height: *mut i32,
    theater: *mut i32,
) -> i32 {
    unsafe { get_map_stats(map_width, map_height, theater) }
}
/// # Safety: see `get_cell_data_by_index`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_get_cell_data_by_index(
    cell_index: i32,
    cell_name: *mut c_char,
    cell_name_size: u64,
    template_type: *mut i32,
    template_icon_index: *mut i32,
) -> i32 {
    unsafe {
        get_cell_data_by_index(
            cell_index,
            cell_name,
            cell_name_size,
            template_type,
            template_icon_index,
        )
    }
}
/// # Safety: see `get_cell_data`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_get_cell_data(
    x: i32,
    y: i32,
    cell_name: *mut c_char,
    cell_name_size: u64,
    template_type: *mut i32,
    template_icon_index: *mut i32,
) -> i32 {
    unsafe {
        get_cell_data(
            x,
            y,
            cell_name,
            cell_name_size,
            template_type,
            template_icon_index,
        )
    }
}
/// # Safety: see `get_cell_texture_buffer`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_get_cell_texture_buffer(
    x: i32,
    y: i32,
    out_width: *mut i32,
    out_height: *mut i32,
    out_texture_array: *mut *mut tagSAFEARRAY,
) -> i32 {
    unsafe { get_cell_texture_buffer(x, y, out_width, out_height, out_texture_array) }
}
/// # Safety: see `get_template_data`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_get_template_data(
    template_type_index: i32,
    template_points: *mut *mut tagSAFEARRAY,
) -> i32 {
    unsafe { get_template_data(template_type_index, template_points) }
}
/// # Safety: see `get_scenario_names`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_get_scenario_names(
    cncdata_directory: *mut c_char,
    cd: i32,
) -> i32 {
    unsafe { get_scenario_names(cncdata_directory, cd) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_xy_cell(x: i32, y: i32) -> i16 {
    xy_cell(x, y)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_cell_x(cell: i16) -> i32 {
    cell_x(cell)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_cell_y(cell: i16) -> i32 {
    cell_y(cell)
}

#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_reset() {
    stub_reset()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_set_ccfile_available(v: i32) {
    stub_set_ccfile_available(v)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_set_safe_array_fail_access(v: i32) {
    stub_set_safe_array_fail_access(v)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_set_map_fields(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    theater: i32,
) {
    stub_set_map_fields(x, y, w, h, theater)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_set_editor_map_initialized(v: i32) {
    stub_set_editor_map_initialized(v)
}
/// # Safety: see `stub_set_cell`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_stub_set_cell(
    cell: i32,
    has_info: i32,
    name: *const c_char,
    icon: i32,
    ttype: i32,
    image_data: *const c_void,
) {
    unsafe { stub_set_cell(cell, has_info, name, icon, ttype, image_data) }
}
/// # Safety: see `stub_set_template`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_stub_set_template(
    image_data: *const c_void,
    occupy: *const i16,
) {
    unsafe { stub_set_template(image_data, occupy) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_set_palette_byte(index: u32, value: u8) {
    stub_set_palette_byte(index, value)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_zero_palette() {
    stub_zero_palette()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_set_palette_pointers_null() {
    stub_set_palette_pointers_null()
}
/// # Safety: see `stub_set_file_read_data`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_stub_set_file_read_data(
    data: *const c_char,
    len: i32,
) {
    unsafe { stub_set_file_read_data(data, len) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_set_map_read_binary_ok(v: i32) {
    stub_set_map_read_binary_ok(v)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_set_map_read_binary_crc(v: u64) {
    stub_set_map_read_binary_crc(v)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_set_read_movies_ok(v: i32) {
    stub_set_read_movies_ok(v)
}
/// # Safety: see `stub_set_scen_name_script`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_stub_set_scen_name_script(s: *const c_char) {
    unsafe { stub_set_scen_name_script(s) }
}
/// # Safety: see `stub_set_movie_name`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_stub_set_movie_name(
    which: i32,
    s: *const c_char,
) {
    unsafe { stub_set_movie_name(which, s) }
}

#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_editor_map_initialized() -> i32 {
    stub_get_editor_map_initialized()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_scen_player() -> i32 {
    stub_get_scen_player()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_game_to_play() -> i32 {
    stub_get_game_to_play()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_scenario() -> i32 {
    stub_get_scenario()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_scen_dir() -> i32 {
    stub_get_scen_dir()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_scenario_crc() -> u64 {
    stub_get_scenario_crc()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_set_scenario_crc(v: u64) {
    stub_set_scenario_crc(v)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_build_level() -> i32 {
    stub_get_build_level()
}
/// # Safety: `dst` valid for `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_stub_get_scenario_name(
    dst: *mut c_char,
    cap: usize,
) {
    unsafe { stub_get_scenario_name(dst, cap) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_theater_data_null() -> i32 {
    stub_get_theater_data_null()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_low_theater_data_null() -> i32 {
    stub_get_low_theater_data_null()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_theater_icons_null() -> i32 {
    stub_get_theater_icons_null()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_black_palette_null() -> i32 {
    stub_get_black_palette_null()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_game_palette_null() -> i32 {
    stub_get_game_palette_null()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_original_palette_null() -> i32 {
    stub_get_original_palette_null()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_white_palette_null() -> i32 {
    stub_get_white_palette_null()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_white_palette_byte(index: usize) -> i32 {
    stub_get_white_palette_byte(index)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_game_palette_byte(index: usize) -> i32 {
    stub_get_game_palette_byte(index)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_window_list(
    window: usize,
    index: usize,
) -> i32 {
    stub_get_window_list(window, index)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_ccfile_ctor_count() -> i32 {
    stub_get_ccfile_ctor_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_set_window_list(
    window: usize,
    index: usize,
    v: i32,
) {
    stub_set_window_list(window, index, v)
}
/// # Safety: `dst` valid for `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_stub_get_ccfile_last_name(
    dst: *mut c_char,
    cap: usize,
) {
    unsafe { stub_get_ccfile_last_name(dst, cap) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_ccfile_is_available_count() -> i32 {
    stub_get_ccfile_is_available_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_clear_search_drives_count() -> i32 {
    stub_get_clear_search_drives_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_reset_raw_path_count() -> i32 {
    stub_get_reset_raw_path_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_set_search_drives_count() -> i32 {
    stub_get_set_search_drives_count()
}
/// # Safety: `dst` valid for `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_stub_get_set_search_drives_last(
    dst: *mut c_char,
    cap: usize,
) {
    unsafe { stub_get_set_search_drives_last(dst, cap) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_file_read_count() -> i32 {
    stub_get_file_read_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_file_read_last_size() -> i32 {
    stub_get_file_read_last_size()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_mixfile_ctor_count() -> i32 {
    stub_get_mixfile_ctor_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_mixfile_cache_count() -> i32 {
    stub_get_mixfile_cache_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_mixfile_free_count() -> i32 {
    stub_get_mixfile_free_count()
}
/// # Safety: `dst` valid for `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_stub_get_mixfile_last_ctor(
    dst: *mut c_char,
    cap: usize,
) {
    unsafe { stub_get_mixfile_last_ctor(dst, cap) }
}
/// # Safety: `dst` valid for `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_stub_get_mixfile_free_log(
    dst: *mut c_char,
    cap: usize,
) {
    unsafe { stub_get_mixfile_free_log(dst, cap) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_template_ref_count() -> i32 {
    stub_get_template_ref_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_template_last_index() -> i32 {
    stub_get_template_last_index()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_map_one_time_editor_count() -> i32 {
    stub_get_map_one_time_editor_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_map_init_clear_count() -> i32 {
    stub_get_map_init_clear_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_map_read_ini_count() -> i32 {
    stub_get_map_read_ini_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_map_read_ini_checksum() -> u64 {
    stub_get_map_read_ini_checksum()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_map_read_binary_count() -> i32 {
    stub_get_map_read_binary_count()
}
/// # Safety: `dst` valid for `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_stub_get_map_read_binary_last_root(
    dst: *mut c_char,
    cap: usize,
) {
    unsafe { stub_get_map_read_binary_last_root(dst, cap) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_set_scenario_name_count() -> i32 {
    stub_get_set_scenario_name_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_set_scenario_name_last_scenario() -> i32 {
    stub_get_set_scenario_name_last_scenario()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_set_scenario_name_last_player() -> i32 {
    stub_get_set_scenario_name_last_player()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_set_scenario_name_last_dir() -> i32 {
    stub_get_set_scenario_name_last_dir()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_set_scenario_name_last_var() -> i32 {
    stub_get_set_scenario_name_last_var()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_set_palette_count() -> i32 {
    stub_get_set_palette_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_set_shape_buffer_count() -> i32 {
    stub_get_set_shape_buffer_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_set_shape_buffer_last_size() -> i32 {
    stub_get_set_shape_buffer_last_size()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_read_movies_count() -> i32 {
    stub_get_read_movies_count()
}
/// # Safety: `dst` valid for `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_stub_get_read_movies_last_root(
    dst: *mut c_char,
    cap: usize,
) {
    unsafe { stub_get_read_movies_last_root(dst, cap) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_read_movies_last_fresh() -> i32 {
    stub_get_read_movies_last_fresh()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_draw_stamp_count() -> i32 {
    stub_get_draw_stamp_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_draw_stamp_last_icon() -> i32 {
    stub_get_draw_stamp_last_icon()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_safe_array_create_count() -> i32 {
    stub_get_safe_array_create_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_safe_array_last_vt() -> i32 {
    stub_get_safe_array_last_vt()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_safe_array_last_elements() -> u64 {
    stub_get_safe_array_last_elements()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_safe_array_access_count() -> i32 {
    stub_get_safe_array_access_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_td_stub_get_safe_array_unaccess_count() -> i32 {
    stub_get_safe_array_unaccess_count()
}
/// # Safety: see `safearray_elements`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_safearray_elements(
    arr: *const tagSAFEARRAY,
) -> u64 {
    unsafe { safearray_elements(arr) }
}
/// # Safety: see `safearray_vt`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_safearray_vt(arr: *const tagSAFEARRAY) -> i32 {
    unsafe { safearray_vt(arr) }
}
/// # Safety: see `safearray_byte`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_safearray_byte(
    arr: *const tagSAFEARRAY,
    index: usize,
) -> i32 {
    unsafe { safearray_byte(arr, index) }
}
/// # Safety: see `safearray_int`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_td_safearray_int(
    arr: *const tagSAFEARRAY,
    index: usize,
) -> i32 {
    unsafe { safearray_int(arr, index) }
}
