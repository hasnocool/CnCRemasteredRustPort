//! `REDALERT/DLLInterfaceEditor.cpp` -- the Red Alert map-editor DLL
//! boundary: map load by faction/scenario name, cell/template queries,
//! the cell texture buffer palette expansion into a COM SAFEARRAY, and
//! the scenario-name sweep.
//!
//! Measured with `tools/measure_units.py --defines shipped
//! REDALERT/DLLInterfaceEditor.cpp`: **511 own live lines**. The umbrella
//! closure is the recorded wall (Lane H1: clang++ 2270 errors, cpp2rust
//! abort at `win32lib/ddraw.h:46 CLSID_DirectDraw`); the stub-header route
//! closes it the way the other units' closures close: `cpp/extracted/
//! dllinterfaceeditor/dllinterfaceeditorstub.h`/`.cpp` supplies the
//! flattened reached slice -- Map/Scen/Cell/Template/CCFile/CCINI/MFCD/
//! GraphicBuffer/GraphicViewPort/Palette recorders over scripted state,
//! the malloc-backed SAFEARRAY surface, and DLL_Startup -- translated
//! with the unit so both halves of the differential harness run the
//! identical closure. `tools/prepare_dllinterfaceeditor.py` routes the
//! umbrellas and asserts the extraction; `tools/
//! patch_dllinterfaceeditor_output.py` pins the shipped values and routes
//! the sprintf/snprintf/stdio sites onto the helpers below.
//!
//! Shipped quirks the translation keeps, pinned by the harness:
//!
//! * `CNC_Editor_Startup` sets `RunningFromEditor` and returns
//!   `EDITOR_COMMMAND_FAILURE` (1) -- the RA body is commented out and the
//!   failure return is live.
//! * `CNC_Editor_Get_Scenario_Names` calls the content-directory setup
//!   with `false` (CD 0), which the switch's default arm reads as CD1.
//! * `LoadScenario` accepts an INI load result of 2 (digest warning) only
//!   for multiplayer maps 1..24 (`ScenarioName[2] != 'M' || Scenario >=
//!   25` fails).
//! * `CNC_Editor_Load_Map` leaves `scen_player` uninitialised when the
//!   house name matches none of SPAIN/GREECE/ALLY/USSR/MULTI/JAPAN; the
//!   translation keeps the read as-is (the harness only drives matched
//!   names, where the shipped value is defined).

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
// tools/patch_dllinterfaceeditor_output.py). Each formats through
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

/// `snprintf(dst, size, fmt, arg)` for the `"%s.ini"` site.
/// # Safety: `dst` valid for `size` bytes; `fmt`/`arg` NUL-terminated.
#[allow(clippy::missing_safety_doc)]
pub unsafe fn cnc_editor_snprintf_s(
    dst: *mut c_char,
    size: usize,
    fmt: *const c_char,
    arg: *const c_char,
) -> i32 {
    let mut temp = [0 as c_char; 4096];
    let n = unsafe { format_into_temp(fmt, Box::new([libcshim::CrtArg::Str(arg)]), &mut temp) };
    unsafe { copy_truncated(dst, size, &temp, n) }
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

/// `fprintf(stream, fmt, arg)` for the one-string scenario-name line.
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

/// `calloc(nmemb, size)`: the stub's SAFEARRAY/pixel-buffer allocation.
/// # Safety: arguments as for `calloc`.
#[allow(clippy::missing_safety_doc)]
pub unsafe fn cnc_editor_calloc(nmemb: usize, size: usize) -> *mut c_void {
    unsafe extern "C" {
        #[link_name = "calloc"]
        fn libc_calloc(nmemb: usize, size: usize) -> *mut c_void;
    }
    unsafe { libc_calloc(nmemb, size) }
}

/// `strcat(dest, src)`: the stub MFCD Free log appends through it.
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
    unsafe { CNC_Editor_Startup_74() }
}
pub fn cleanup() -> i32 {
    unsafe { CNC_Editor_Cleanup_75() }
}
pub fn load_mix_files() {
    unsafe { CNC_Editor_Load_Mix_Files_76() }
}
/// # Safety: `cncdata_directory` NUL-terminated; `out` valid for 260 bytes.
pub unsafe fn setup_content_directory(cncdata_directory: *mut c_char, cd: i32, out: *mut c_char) {
    unsafe {
        CNC_Editor_Setup_Content_Directory_77(cncdata_directory, cd, out.cast::<[c_char; 260]>())
    }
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
        CNC_Editor_Load_Map_79(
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
    unsafe { CNC_Editor_Load_Map_By_Scenario_Name_82(cncdata_directory, scenario_name) }
}
pub fn load_scenario() -> i32 {
    unsafe { LoadScenario_81() }
}
pub fn clear_map() -> i32 {
    unsafe { CNC_Editor_Clear_Map_80() }
}
/// # Safety: the three out-pointers valid.
pub unsafe fn get_map_stats(map_width: *mut i32, map_height: *mut i32, theater: *mut i32) -> i32 {
    unsafe { CNC_Editor_Get_Map_Stats_83(map_width, map_height, theater) }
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
        CNC_Editor_Get_Cell_Data_By_Index_84(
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
        CNC_Editor_Get_Cell_Data_85(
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
    unsafe { CNC_Editor_Get_Cell_Texture_Buffer_86(x, y, out_width, out_height, out_texture_array) }
}
/// # Safety: `template_points` slot valid.
pub unsafe fn get_template_data(
    template_type_index: i32,
    template_points: *mut *mut tagSAFEARRAY,
) -> i32 {
    unsafe { CNC_Editor_Get_Template_Data_87(template_type_index, template_points) }
}
/// # Safety: `cncdata_directory` NUL-terminated.
pub unsafe fn get_scenario_names(cncdata_directory: *mut c_char) -> i32 {
    unsafe { CNC_Editor_Get_Scenario_Names_88(cncdata_directory) }
}

pub fn xy_cell(x: i32, y: i32) -> i16 {
    unsafe { XY_Cell_54(x, y) }
}
pub fn cell_x(cell: i16) -> i32 {
    unsafe { Cell_X_55(cell) }
}
pub fn cell_y(cell: i16) -> i32 {
    unsafe { Cell_Y_56(cell) }
}

// ---------------------------------------------------------------------------
// Stub control seam: setters/getters over the translated stub recorders.
// The C++ reference exposes the same state as the `Stub_*` globals and
// struct fields in dllinterfaceeditorstub.h.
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

unsafe fn copy_from_array(dst: *mut c_char, cap: usize, src: *const c_char) {
    copy_to_array(dst, cap, src);
}

pub fn stub_reset() {
    unsafe { Stub_ResetRecorders_65() }
}
pub fn stub_set_ccfile_available(v: i32) {
    unsafe { *Stub_CCFileAvailable_15_get_mut() = v };
}
pub fn stub_set_ini_load_result(v: i32) {
    unsafe { *Stub_INILoadResult_21_get_mut() = v };
}
/// `-999` restores the pass-through-the-default behaviour (the stub's
/// scripted sentinel).
pub fn stub_set_ini_get_int(v: i32) {
    unsafe { *Stub_INIGetIntValue_22_get_mut() = v };
}
/// # Safety: `s` NUL-terminated or null.
pub unsafe fn stub_set_scen_name_script(s: *const c_char) {
    unsafe {
        let arr = Stub_ScenNameScript_47_get_mut();
        copy_to_array(arr.as_mut_ptr(), arr.len(), s);
    }
}
pub fn stub_set_dll_startup_result(v: i32) {
    unsafe { *Stub_DLLStartupResult_53_get_mut() = v };
}
pub fn stub_set_safe_array_fail_access(v: i32) {
    unsafe { *Stub_SafeArrayFailAccess_11_get_mut() = v };
}
pub fn stub_set_map_fields(x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        let map = Map_37_get_mut();
        (*map).MapCellX = x;
        (*map).MapCellY = y;
        (*map).MapCellWidth = w;
        (*map).MapCellHeight = h;
    }
}
pub fn stub_set_scen_theater(v: i32) {
    unsafe { (*Scen_41_get_mut()).Theater = v };
}
pub fn stub_set_scen_scenario(v: i32) {
    unsafe { (*Scen_41_get_mut()).Scenario = v };
}
/// # Safety: `s` NUL-terminated or null.
pub unsafe fn stub_set_scen_name(s: *const c_char) {
    unsafe {
        let scen = Scen_41_get_mut();
        copy_to_array((*scen).ScenarioName.as_mut_ptr(), 512, s);
    }
}
pub fn stub_set_editor_map_initialized(v: i32) {
    unsafe { *EditorMapInitialized_67_get_mut() = v != 0 };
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
        let map = Map_37_get_mut();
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
        let t = Stub_TemplateInstance_34_get_mut();
        (*t).Stub_ImageData = image_data as *mut c_void;
        (*t).Stub_OccupyList = occupy;
    }
}
pub fn stub_set_palette_rgb(index: i32, r: u8, g: u8, b: u8) {
    unsafe {
        let pal = GamePalette_50_get_mut();
        let c = &mut (*pal).Colors[(index as usize) & 0xFF];
        c.Red = r;
        c.Green = g;
        c.Blue = b;
    }
}
pub fn stub_set_whom(v: i32) {
    unsafe { *Whom_3_get_mut() = v as HousesType };
}
pub fn stub_set_new_ini_format(v: i32) {
    unsafe { *NewINIFormat_5_get_mut() = v };
}
pub fn stub_set_running_from_editor(v: i32) {
    unsafe { *RunningFromEditor_2_get_mut() = v != 0 };
}
pub fn stub_set_window_list(window: usize, index: usize, v: i32) {
    unsafe { WindowList_0_get_mut()[window & 0xF][index & 0x7] = v };
}
pub fn stub_set_build_level(v: i32) {
    unsafe { *BuildLevel_4_get_mut() = v };
}

pub fn stub_get_editor_map_initialized() -> i32 {
    unsafe {
        if *EditorMapInitialized_67_get() {
            1
        } else {
            0
        }
    }
}
pub fn stub_get_whom() -> i32 {
    unsafe { *Whom_3_get() as i32 }
}
pub fn stub_get_build_level() -> i32 {
    unsafe { *BuildLevel_4_get() }
}
pub fn stub_get_new_ini_format() -> i32 {
    unsafe { *NewINIFormat_5_get() }
}
pub fn stub_get_running_from_editor() -> i32 {
    unsafe {
        if *RunningFromEditor_2_get() {
            1
        } else {
            0
        }
    }
}
pub fn stub_get_scen_scenario() -> i32 {
    unsafe { (*Scen_41_get()).Scenario }
}
pub fn stub_get_scen_theater() -> i32 {
    unsafe { (*Scen_41_get()).Theater }
}
/// # Safety: `dst` valid for `cap` bytes.
pub unsafe fn stub_get_scen_name(dst: *mut c_char, cap: usize) {
    unsafe {
        let scen = Scen_41_get();
        copy_from_array(dst, cap, (*scen).ScenarioName.as_ptr());
    }
}
/// # Safety: `dst` valid for `cap` bytes.
pub unsafe fn stub_get_redalert_ini(dst: *mut c_char, cap: usize) {
    unsafe {
        let arr = RedAlertINI_73_get();
        copy_from_array(dst, cap, arr.as_ptr());
    }
}
pub fn stub_get_window_list(window: usize, index: usize) -> i32 {
    unsafe { WindowList_0_get()[window & 0xF][index & 0x7] }
}

macro_rules! counter_getter {
    ($name:ident, $acc:ident) => {
        pub fn $name() -> i32 {
            unsafe { *$acc() }
        }
    };
}

counter_getter!(stub_get_ccfile_ctor_count, Stub_CCFileCtorCount_12_get);
counter_getter!(
    stub_get_ccfile_is_available_count,
    Stub_CCFileIsAvailableCount_16_get
);
counter_getter!(
    stub_get_clear_search_drives_count,
    Stub_ClearSearchDrivesCount_17_get
);
counter_getter!(stub_get_reset_raw_path_count, Stub_ResetRawPathCount_18_get);
counter_getter!(
    stub_get_set_search_drives_count,
    Stub_SetSearchDrivesCount_19_get
);
counter_getter!(stub_get_ini_load_count, Stub_INILoadCount_23_get);
counter_getter!(stub_get_ini_get_int_count, Stub_INIGetIntCount_24_get);
counter_getter!(stub_get_ini_get_int_last_def, Stub_INIGetIntLastDef_28_get);
counter_getter!(stub_get_mfcd_ctor_count, Stub_MFCDCtorCount_29_get);
counter_getter!(stub_get_mfcd_cache_count, Stub_MFCDCacheCount_31_get);
counter_getter!(stub_get_mfcd_free_count, Stub_MFCDFreeCount_32_get);
counter_getter!(stub_get_template_ref_count, Stub_TemplateRefCount_35_get);
counter_getter!(stub_get_template_last_index, Stub_TemplateLastIndex_36_get);
counter_getter!(stub_get_map_one_time_count, Stub_MapOneTimeCount_38_get);
counter_getter!(stub_get_map_init_clear_count, Stub_MapInitClearCount_39_get);
counter_getter!(stub_get_map_read_ini_count, Stub_MapReadINICount_40_get);
counter_getter!(stub_get_scen_set_name_count, Stub_ScenSetNameCount_42_get);
counter_getter!(
    stub_get_scen_set_name_last_scenario,
    Stub_ScenSetNameLastScenario_43_get
);
counter_getter!(
    stub_get_scen_set_name_last_player,
    Stub_ScenSetNameLastPlayer_44_get
);
counter_getter!(
    stub_get_scen_set_name_last_dir,
    Stub_ScenSetNameLastDir_45_get
);
counter_getter!(
    stub_get_scen_set_name_last_var,
    Stub_ScenSetNameLastVar_46_get
);
counter_getter!(stub_get_draw_stamp_count, Stub_DrawStampCount_48_get);
counter_getter!(stub_get_draw_stamp_last_icon, Stub_DrawStampLastIcon_49_get);
counter_getter!(stub_get_dll_startup_count, Stub_DLLStartupCount_51_get);
counter_getter!(
    stub_get_safe_array_create_count,
    Stub_SafeArrayCreateCount_6_get
);
counter_getter!(stub_get_safe_array_last_vt, Stub_SafeArrayLastVT_7_get);
counter_getter!(
    stub_get_safe_array_access_count,
    Stub_SafeArrayAccessCount_9_get
);
counter_getter!(
    stub_get_safe_array_unaccess_count,
    Stub_SafeArrayUnaccessCount_10_get
);

pub fn stub_get_safe_array_last_elements() -> u64 {
    unsafe { (*Stub_SafeArrayLastElements_8_get()).into() }
}

/// # Safety: `dst` valid for `cap` bytes.
pub unsafe fn stub_get_ccfile_last_name(dst: *mut c_char, cap: usize) {
    unsafe { copy_from_array(dst, cap, Stub_CCFileLastName_13_get().as_ptr()) }
}
/// # Safety: `dst` valid for `cap` bytes.
pub unsafe fn stub_get_set_search_drives_last(dst: *mut c_char, cap: usize) {
    unsafe { copy_from_array(dst, cap, Stub_SetSearchDrivesLast_20_get().as_ptr()) }
}
/// # Safety: `dst` valid for `cap` bytes.
pub unsafe fn stub_get_ini_load_last_file(dst: *mut c_char, cap: usize) {
    unsafe { copy_from_array(dst, cap, Stub_INILoadLastFile_25_get().as_ptr()) }
}
/// # Safety: `dst` valid for `cap` bytes.
pub unsafe fn stub_get_ini_get_int_last_section(dst: *mut c_char, cap: usize) {
    unsafe { copy_from_array(dst, cap, Stub_INIGetIntLastSection_26_get().as_ptr()) }
}
/// # Safety: `dst` valid for `cap` bytes.
pub unsafe fn stub_get_ini_get_int_last_key(dst: *mut c_char, cap: usize) {
    unsafe { copy_from_array(dst, cap, Stub_INIGetIntLastKey_27_get().as_ptr()) }
}
/// # Safety: `dst` valid for `cap` bytes.
pub unsafe fn stub_get_mfcd_last_ctor(dst: *mut c_char, cap: usize) {
    unsafe { copy_from_array(dst, cap, Stub_MFCDLastCtor_30_get().as_ptr()) }
}
/// # Safety: `dst` valid for `cap` bytes.
pub unsafe fn stub_get_mfcd_free_log(dst: *mut c_char, cap: usize) {
    unsafe { copy_from_array(dst, cap, Stub_MFCDFreeLog_33_get().as_ptr()) }
}
/// # Safety: `dst` valid for `cap` bytes.
pub unsafe fn stub_get_dll_startup_last(dst: *mut c_char, cap: usize) {
    unsafe { copy_from_array(dst, cap, Stub_DLLStartupLast_52_get().as_ptr()) }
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
pub extern "C" fn cnc_dllinterfaceeditor_startup() -> i32 {
    startup()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_cleanup() -> i32 {
    cleanup()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_load_mix_files() {
    load_mix_files()
}
/// # Safety: see `setup_content_directory`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_setup_content_directory(
    cncdata_directory: *mut c_char,
    cd: i32,
    out: *mut c_char,
) {
    unsafe { setup_content_directory(cncdata_directory, cd, out) }
}
/// # Safety: see `load_map`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_load_map(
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
pub unsafe extern "C" fn cnc_dllinterfaceeditor_load_map_by_scenario_name(
    cncdata_directory: *mut c_char,
    scenario_name: *mut c_char,
) -> i32 {
    unsafe { load_map_by_scenario_name(cncdata_directory, scenario_name) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_load_scenario() -> i32 {
    load_scenario()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_clear_map() -> i32 {
    clear_map()
}
/// # Safety: see `get_map_stats`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_get_map_stats(
    map_width: *mut i32,
    map_height: *mut i32,
    theater: *mut i32,
) -> i32 {
    unsafe { get_map_stats(map_width, map_height, theater) }
}
/// # Safety: see `get_cell_data_by_index`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_get_cell_data_by_index(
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
pub unsafe extern "C" fn cnc_dllinterfaceeditor_get_cell_data(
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
pub unsafe extern "C" fn cnc_dllinterfaceeditor_get_cell_texture_buffer(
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
pub unsafe extern "C" fn cnc_dllinterfaceeditor_get_template_data(
    template_type_index: i32,
    template_points: *mut *mut tagSAFEARRAY,
) -> i32 {
    unsafe { get_template_data(template_type_index, template_points) }
}
/// # Safety: see `get_scenario_names`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_get_scenario_names(
    cncdata_directory: *mut c_char,
) -> i32 {
    unsafe { get_scenario_names(cncdata_directory) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_xy_cell(x: i32, y: i32) -> i16 {
    xy_cell(x, y)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_cell_x(cell: i16) -> i32 {
    cell_x(cell)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_cell_y(cell: i16) -> i32 {
    cell_y(cell)
}

#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_reset() {
    stub_reset()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_set_ccfile_available(v: i32) {
    stub_set_ccfile_available(v)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_set_ini_load_result(v: i32) {
    stub_set_ini_load_result(v)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_set_ini_get_int(v: i32) {
    stub_set_ini_get_int(v)
}
/// # Safety: see `stub_set_scen_name_script`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_stub_set_scen_name_script(s: *const c_char) {
    unsafe { stub_set_scen_name_script(s) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_set_dll_startup_result(v: i32) {
    stub_set_dll_startup_result(v)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_set_safe_array_fail_access(v: i32) {
    stub_set_safe_array_fail_access(v)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_set_map_fields(x: i32, y: i32, w: i32, h: i32) {
    stub_set_map_fields(x, y, w, h)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_set_scen_theater(v: i32) {
    stub_set_scen_theater(v)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_set_scen_scenario(v: i32) {
    stub_set_scen_scenario(v)
}
/// # Safety: see `stub_set_scen_name`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_stub_set_scen_name(s: *const c_char) {
    unsafe { stub_set_scen_name(s) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_set_editor_map_initialized(v: i32) {
    stub_set_editor_map_initialized(v)
}
/// # Safety: see `stub_set_cell`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_stub_set_cell(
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
pub unsafe extern "C" fn cnc_dllinterfaceeditor_stub_set_template(
    image_data: *const c_void,
    occupy: *const i16,
) {
    unsafe { stub_set_template(image_data, occupy) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_set_palette_rgb(index: i32, r: u8, g: u8, b: u8) {
    stub_set_palette_rgb(index, r, g, b)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_set_whom(v: i32) {
    stub_set_whom(v)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_set_build_level(v: i32) {
    stub_set_build_level(v)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_set_new_ini_format(v: i32) {
    stub_set_new_ini_format(v)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_set_running_from_editor(v: i32) {
    stub_set_running_from_editor(v)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_set_window_list(window: usize, index: usize, v: i32) {
    stub_set_window_list(window, index, v)
}

#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_editor_map_initialized() -> i32 {
    stub_get_editor_map_initialized()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_whom() -> i32 {
    stub_get_whom()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_build_level() -> i32 {
    stub_get_build_level()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_new_ini_format() -> i32 {
    stub_get_new_ini_format()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_running_from_editor() -> i32 {
    stub_get_running_from_editor()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_scen_scenario() -> i32 {
    stub_get_scen_scenario()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_scen_theater() -> i32 {
    stub_get_scen_theater()
}
/// # Safety: `dst` valid for `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_stub_get_scen_name(dst: *mut c_char, cap: usize) {
    unsafe { stub_get_scen_name(dst, cap) }
}
/// # Safety: `dst` valid for `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_stub_get_redalert_ini(
    dst: *mut c_char,
    cap: usize,
) {
    unsafe { stub_get_redalert_ini(dst, cap) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_window_list(window: usize, index: usize) -> i32 {
    stub_get_window_list(window, index)
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_ccfile_ctor_count() -> i32 {
    stub_get_ccfile_ctor_count()
}
/// # Safety: `dst` valid for `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_stub_get_ccfile_last_name(
    dst: *mut c_char,
    cap: usize,
) {
    unsafe { stub_get_ccfile_last_name(dst, cap) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_ccfile_is_available_count() -> i32 {
    stub_get_ccfile_is_available_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_clear_search_drives_count() -> i32 {
    stub_get_clear_search_drives_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_reset_raw_path_count() -> i32 {
    stub_get_reset_raw_path_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_set_search_drives_count() -> i32 {
    stub_get_set_search_drives_count()
}
/// # Safety: `dst` valid for `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_stub_get_set_search_drives_last(
    dst: *mut c_char,
    cap: usize,
) {
    unsafe { stub_get_set_search_drives_last(dst, cap) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_ini_load_count() -> i32 {
    stub_get_ini_load_count()
}
/// # Safety: `dst` valid for `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_stub_get_ini_load_last_file(
    dst: *mut c_char,
    cap: usize,
) {
    unsafe { stub_get_ini_load_last_file(dst, cap) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_ini_get_int_count() -> i32 {
    stub_get_ini_get_int_count()
}
/// # Safety: `dst` valid for `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_stub_get_ini_get_int_last_section(
    dst: *mut c_char,
    cap: usize,
) {
    unsafe { stub_get_ini_get_int_last_section(dst, cap) }
}
/// # Safety: `dst` valid for `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_stub_get_ini_get_int_last_key(
    dst: *mut c_char,
    cap: usize,
) {
    unsafe { stub_get_ini_get_int_last_key(dst, cap) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_ini_get_int_last_def() -> i32 {
    stub_get_ini_get_int_last_def()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_mfcd_ctor_count() -> i32 {
    stub_get_mfcd_ctor_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_mfcd_cache_count() -> i32 {
    stub_get_mfcd_cache_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_mfcd_free_count() -> i32 {
    stub_get_mfcd_free_count()
}
/// # Safety: `dst` valid for `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_stub_get_mfcd_last_ctor(
    dst: *mut c_char,
    cap: usize,
) {
    unsafe { stub_get_mfcd_last_ctor(dst, cap) }
}
/// # Safety: `dst` valid for `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_stub_get_mfcd_free_log(
    dst: *mut c_char,
    cap: usize,
) {
    unsafe { stub_get_mfcd_free_log(dst, cap) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_template_ref_count() -> i32 {
    stub_get_template_ref_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_template_last_index() -> i32 {
    stub_get_template_last_index()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_map_one_time_count() -> i32 {
    stub_get_map_one_time_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_map_init_clear_count() -> i32 {
    stub_get_map_init_clear_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_map_read_ini_count() -> i32 {
    stub_get_map_read_ini_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_scen_set_name_count() -> i32 {
    stub_get_scen_set_name_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_scen_set_name_last_scenario() -> i32 {
    stub_get_scen_set_name_last_scenario()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_scen_set_name_last_player() -> i32 {
    stub_get_scen_set_name_last_player()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_scen_set_name_last_dir() -> i32 {
    stub_get_scen_set_name_last_dir()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_scen_set_name_last_var() -> i32 {
    stub_get_scen_set_name_last_var()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_draw_stamp_count() -> i32 {
    stub_get_draw_stamp_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_draw_stamp_last_icon() -> i32 {
    stub_get_draw_stamp_last_icon()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_dll_startup_count() -> i32 {
    stub_get_dll_startup_count()
}
/// # Safety: `dst` valid for `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_stub_get_dll_startup_last(
    dst: *mut c_char,
    cap: usize,
) {
    unsafe { stub_get_dll_startup_last(dst, cap) }
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_safe_array_create_count() -> i32 {
    stub_get_safe_array_create_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_safe_array_last_vt() -> i32 {
    stub_get_safe_array_last_vt()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_safe_array_last_elements() -> u64 {
    stub_get_safe_array_last_elements()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_safe_array_access_count() -> i32 {
    stub_get_safe_array_access_count()
}
#[no_mangle]
pub extern "C" fn cnc_dllinterfaceeditor_stub_get_safe_array_unaccess_count() -> i32 {
    stub_get_safe_array_unaccess_count()
}
/// # Safety: see `safearray_elements`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_safearray_elements(
    arr: *const tagSAFEARRAY,
) -> u64 {
    unsafe { safearray_elements(arr) }
}
/// # Safety: see `safearray_vt`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_safearray_vt(arr: *const tagSAFEARRAY) -> i32 {
    unsafe { safearray_vt(arr) }
}
/// # Safety: see `safearray_byte`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_safearray_byte(
    arr: *const tagSAFEARRAY,
    index: usize,
) -> i32 {
    unsafe { safearray_byte(arr, index) }
}
/// # Safety: see `safearray_int`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterfaceeditor_safearray_int(
    arr: *const tagSAFEARRAY,
    index: usize,
) -> i32 {
    unsafe { safearray_int(arr, index) }
}
