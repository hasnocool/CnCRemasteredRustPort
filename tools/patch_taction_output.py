#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/TACTION.CPP (cnc_taction).

  * `strtok`: saved-cursor helper (the normaliser leaves it
    undefined; `Read_INI` walks one buffer through successive calls).
  * `Conquer_Clip_Text_Print`'s `snprintf("%s", text)` reroutes to
    `cnc_sprintf`.
  * The `Triggers.Ptr(index)->Class == Trigger` comparison in
    TACTION_DESTROY_TRIGGER is mis-translated (truncated field,
    unbalanced parens); rewritten as a direct wrapped-pointer
    compare, matching CCPtr::operator==.
  * The `Data` union (REDALERT/TACTION.H:106-116) keeps its
    shipped overlay: cpp2rust emits a true union once the stub
    declares one. Its `Default` restores the shipped ctor bits
    (`Data.Theme = THEME_NONE; Data.Value = -1;` -- one storage,
    all bits set), which the zeroed union default would lose.
    `Value` is the Win32 `long`, pinned to i32 in the stub.

Usage: patch_taction_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_taction_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)

def fix_data_union(text):
    m = re.search(r"pub struct TActionClass \{[^}]*pub Data: (\w+),", text, re.S)
    if not m:
        raise SystemExit("patch_taction_output: TActionClass Data field missing")
    name = m.group(1)
    um = re.search(r"pub union %s \{([^}]*)\}" % name, text, re.S)
    if not um or "pub Value: i32," not in um.group(1):
        raise SystemExit("patch_taction_output: Data union %s missing or Value not i32" % name)
    old = ("impl Default for %s {\n"
           "    fn default() -> Self {\n"
           "        unsafe { std::mem::zeroed() }\n"
           "    }\n"
           "}") % name
    new = ("impl Default for %s {\n"
           "    fn default() -> Self {\n"
           "        unsafe { %s { Value: -1 } }\n"
           "    }\n"
           "}") % (name, name)
    return replace_n(text, old, new, 1, "Data union Default impl")


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "strtok_56(" not in text:
        raise SystemExit("patch_taction_output: strtok_56 call sites missing")
    text = fix_data_union(text)

    text = replace_n(text,
        """            cnc_snprintf(
                (*record_15_get_mut())
                    .LastClipText
                    .as_mut_ptr() as *mut c_char,
                ::std::mem::size_of::<[c_char; 64]>() as usize,
                c"%s".as_ptr() as *const c_char,
                (text),
            )""",
        """            cnc_sprintf(
                (*record_15_get_mut())
                    .LastClipText
                    .as_mut_ptr() as *mut c_char,
                c"%s".as_ptr(),
                Box::new([CrtArg::Str(text)]),
            )""",
        1, "snprintf %s site")

    text = replace_n(text,
        """                                    if (unsafe {
                                        ((*(unsafe {
                                                DynamicVectorClass_TriggerClass_ptr_::Ptr(
                                                    &raw const (*Triggers_3_get_mut()),
                                                    index,
                                                )
                                            }))
                                            .Clas)) == ((*this).Trigger)
                                    }) {""",
        """                                    if (((*((unsafe {
                                        DynamicVectorClass_TriggerClass_ptr_::Ptr(
                                            &raw const (*Triggers_3_get_mut()),
                                            index,
                                        )
                                    })))
                                        .Class
                                        .Ptr_)
                                        == ((*this).Trigger.Ptr_))
                                    {""",
        1, "broken CCPtr compare")

    text += '''
/// `strtok` with the C library's saved-cursor semantics.
static mut CNC_STRTOK_SAVE: *mut c_char = std::ptr::null_mut();

/// # Safety
/// `s` must be writable NUL-terminated on the first call; `delim` NUL-terminated.
pub unsafe fn strtok_56(s: *mut c_char, delim: *const c_char) -> *mut c_char {
    unsafe {
        let mut cursor = if s.is_null() { CNC_STRTOK_SAVE } else { s };
        if cursor.is_null() || delim.is_null() {
            return std::ptr::null_mut();
        }
        let delimiters = std::ffi::CStr::from_ptr(delim).to_bytes();
        let is_delim = |c: u8| delimiters.contains(&c);
        while *cursor != 0 && is_delim(*cursor as u8) {
            cursor = cursor.add(1);
        }
        if *cursor == 0 {
            CNC_STRTOK_SAVE = cursor;
            return std::ptr::null_mut();
        }
        let token = cursor;
        while *cursor != 0 && !is_delim(*cursor as u8) {
            cursor = cursor.add(1);
        }
        if *cursor == 0 {
            CNC_STRTOK_SAVE = cursor;
        } else {
            *cursor = 0;
            CNC_STRTOK_SAVE = cursor.add(1);
        }
        token
    }
}
'''
    # Flatten TechnoClass into its four derived classes (base fields
    # first, matching the C++ layout).
    def struct_fields(name):
        m = re.search(r"pub struct %s \{\n(.*?)\n\}" % name, text, re.S)
        if m is None:
            if re.search(r"pub struct %s \{\}" % name, text):
                return ""
            raise SystemExit("patch_taction_output: struct %s not found" % name)
        return m.group(1)

    techno = struct_fields("TechnoClass")
    for derived in ("BuildingClass", "UnitClass", "InfantryClass", "AircraftClass"):
        own = struct_fields(derived)
        body = techno + ("\n" + own if own else "")
        if own:
            old = "pub struct %s {\n%s\n}" % (derived, own)
        else:
            old = "pub struct %s {}" % derived
        new = "pub struct %s {\n%s\n}" % (derived, body)
        text = replace_n(text, old, new, 1, "%s flatten" % derived)

    # Take_Damage upcasts (TechnoClass method on derived pointers).
    text, n = re.subn(r"(TechnoClass::Take_Damage\(\s*&raw mut \(\*\w+\))",
                      r"\1 as *mut TechnoClass", text)
    if n < 1:
        raise SystemExit("patch_taction_output: Take_Damage upcasts %d" % n)

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
