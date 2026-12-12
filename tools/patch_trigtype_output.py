#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert `TriggerTypeClass` needs.

Usage: patch_trigtype_output.py <in.rs> <out.rs>

1. asserts the shipped shape -- the enumerations, the layouts, the
   `Read_INI` fixup loop, `Fill_In`'s token order, `Write_INI`,
   `Build_INI_Entry`, `Init`, `From_Name`, `As_Target`, `Detach` and
   `Attaches_To` -- before touching anything;
2. restores the flattened `AbstractTypeClass` prefix the translator
   dropped from `TriggerTypeClass` (the `TYPE.H:50-110` fields) and the
   base initialisation in the default constructor
   (`RTTI_TRIGGERTYPE`, `TriggerTypes.ID(this)`, `TXT_NONE`, `"x"`), and
   routes the reached `Name()`/`Set_Name()` calls through the restored
   fields;
3. lowers `new TriggerTypeClass()` in `Read_INI` onto the pool's
   `operator new` plus the default constructor;
4. maps the remaining library calls (`strtok`, `strcasecmp`, `free`)
   onto the crate's shim, and defines the globals the translation
   reaches but could not define (`NewINIFormat`, `TeamTypes`,
   `TriggerTypes`).
"""
import re
import sys
from pathlib import Path

RTTI_PINS = (("RTTI_TEAM", 20), ("RTTI_TRIGGERTYPE", 27))
MULTI_PINS = (("MULTI_ONLY", 0), ("MULTI_AND", 1), ("MULTI_OR", 2),
              ("MULTI_LINKED", 3))
PERSIST_PINS = (("VOLATILE", 0), ("SEMIPERSISTANT", 1), ("PERSISTANT", 2))

RAFT_HEADER = """\
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
//
// `TRIGTYPE.CPP` names the INI-format counter and the team/trigger-type
// heaps through `function.h`/`EXTERNS.H`; the event/action parsers reach
// the same heaps. They are defined here so the shipped bodies keep their
// spelling; `lib.rs` drives them through the accessors below, and the
// C++ harness drives its own definitions from
// `cpp/extracted/trigtype/trigtypestub.cpp`.
// ---------------------------------------------------------------------------

/// `EXTERNS.H:92`'s INI-format counter; the shipped default is 0
/// (`GLOBALS.CPP:162`).
pub static mut NewINIFormat_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);

/// `EXTERNS.H`'s `TeamTypes` heap.
pub static mut TeamTypes_10: std::cell::LazyCell<TeamHeap> =
    std::cell::LazyCell::new(|| TeamHeap::default());

/// `EXTERNS.H`'s `TriggerTypes` heap.
pub static mut TriggerTypes_12: std::cell::LazyCell<TriggerHeap> =
    std::cell::LazyCell::new(|| TriggerHeap::default());

/// The shipped `strtok` is the C library's; the fixture is the crate's
/// equivalent (`crate::cnc_strtok`), the same stand-in the `ccini` and
/// `base` modules use.
pub unsafe fn strtok_16(s: *mut c_char, delim: *const c_char) -> *mut c_char {
    crate::cnc_strtok(s, delim)
}
"""

MARKER = "// The object-model state the translation reaches but could not define."

BASE_FIELDS = """pub struct TriggerTypeClass {
    // `TYPE.H:50-110`, the flattened `AbstractTypeClass` prefix the
    // translator dropped; `As_Target`, `From_Name` and `Write_INI`
    // reach these fields through the derived object.
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,"""

CONSTRUCT_2 = """    /// The shipped default constructor (`TRIGTYPE.CPP:71-78`): the
    /// normaliser dropped the `DefaultConstructibleUnsafe` impl, so the
    /// body is restored here. `IsActive` is set by the pool's
    /// `operator new` before construction and is not clobbered.
    pub unsafe fn construct_2(this: *mut Self) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_TRIGGERTYPE);
        (&raw mut (*this).ID).write(unsafe {
            TriggerHeap::ID(
                &raw const (*std::cell::LazyCell::force_mut(
                    &mut *&raw mut TriggerTypes_12,
                )),
                this.cast_const(),
            )
        });
        (&raw mut (*this).IniName).write([(0 as c_char); 24]);
        cnc_strncpy(
            (*this).IniName.as_mut_ptr(),
            c"x".as_ptr(),
            ::std::mem::size_of::<[c_char; 24]>(),
        );
        (&raw mut (*this).FullName).write(0);
        (&raw mut (*this).IsPersistant).write(TriggerTypeClass_PersistantType_VOLATILE);
        (&raw mut (*this).House).write(HousesType_HOUSE_SPAIN);
        {
            let noinit = NoInitClass {};
            TEventClass::construct_1(&raw mut (*this).Event1, &noinit);
            TEventClass::construct_1(&raw mut (*this).Event2, &noinit);
        }
        (&raw mut (*this).EventControl).write(MultiStyleType_MULTI_ONLY);
        {
            let noinit = NoInitClass {};
            TActionClass::construct_1(&raw mut (*this).Action1, &noinit);
            TActionClass::construct_1(&raw mut (*this).Action2, &noinit);
        }
        (&raw mut (*this).ActionControl).write(MultiStyleType_MULTI_ONLY);
    }
"""

NAME_METHODS = """    /// `TYPE.H:86`: the type's INI name, restored with the flattened
    /// base prefix.
    pub unsafe fn Name(this: *const Self) -> *const c_char {
        return ((*this).IniName.as_ptr());
    }
    /// `TYPE.H:87-90`: `Set_Name`, restored with the flattened base
    /// prefix.
    pub unsafe fn Set_Name(this: *const Self, mut buf: *const c_char) {
        cnc_strncpy(
            ((*this).IniName.as_ptr()).cast_mut(),
            buf,
            ::std::mem::size_of::<[c_char; 24]>(),
        );
        ((*this).IniName.as_ptr().cast_mut().add(23)).write((0 as c_char));
    }
"""

NEW_OLD = """                    trigger = {
                        let __p: *mut TriggerTypeClass =
                            Box::leak(Box::new(std::mem::zeroed()));

                        __p
                    };"""

NEW_NEW = """                    trigger = {
                        let __p: *mut TriggerTypeClass =
                            TriggerTypeClass::operator_new_4(
                                ::std::mem::size_of::<TriggerTypeClass>(),
                            ) as *mut TriggerTypeClass;
                        if !__p.is_null() {
                            TriggerTypeClass::construct_2(__p);
                        }
                        __p
                    };"""


def struct_body(text: str, name: str) -> str:
    marker = "pub struct %s {" % name
    if marker not in text:
        raise SystemExit(
            "patch_trigtype_output: the %s struct is missing" % name)
    i = text.index(marker)
    j = text.index("\n}\n", i)
    return text[i:j]


def assert_constants(text: str) -> None:
    for name, value in RTTI_PINS:
        pattern = r"pub const RTTIType_%s: RTTIType = %d;" % (
            re.escape(name), value)
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_trigtype_output: %s is not the shipped %d" % (name, value))
    for name, value in MULTI_PINS:
        pattern = r"pub const MultiStyleType_%s: MultiStyleType = %d;" % (
            re.escape(name), value)
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_trigtype_output: %s is not the shipped %d" % (name, value))
    for name, value in PERSIST_PINS:
        pattern = (r"pub const TriggerTypeClass_PersistantType_%s: "
                   r"TriggerTypeClass_PersistantType = %d;" % (re.escape(name), value))
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_trigtype_output: PersistantType::%s is not %d" % (name, value))
    for name, value in (("AttachType_ATTACH_MAP", 4),
                        ("AttachType_ATTACH_GENERAL", 16),
                        ("AttachType_ATTACH_TEAM", 32),
                        ("TActionType_TACTION_ALLOWWIN", 15),
                        ("TEventType_TEVENT_ANY", 8),
                        ("TEventType_TEVENT_LEAVES_MAP", 23),
                        ("HousesType_HOUSE_SPAIN", 0)):
        pattern = r"pub const %s: [A-Za-z]+ = %s;" % (
            re.escape(name), r"-?\d+" if value >= 0 else r"-1")
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_trigtype_output: %s is not the shipped %d" % (name, value))

    kind = struct_body(text, "TriggerTypeClass")
    for field, ty in (("IsPersistant", "TriggerTypeClass_PersistantType"),
                      ("House", "HousesType"), ("Event1", "TEventClass"),
                      ("Event2", "TEventClass"),
                      ("EventControl", "MultiStyleType"),
                      ("Action1", "TActionClass"), ("Action2", "TActionClass"),
                      ("ActionControl", "MultiStyleType")):
        if not re.search(r"\n\s*(?:pub )?%s:\s*%s," % (field, re.escape(ty)),
                         kind):
            raise SystemExit(
                "patch_trigtype_output: TriggerTypeClass::%s is not %s"
                % (field, ty))

    # The pools' reached surfaces.
    for needle in ("pub unsafe fn Allocate(this: *mut Self) -> *mut c_void",
                   "pub unsafe fn Free(this: *mut Self, mut pointer: *mut c_void) -> i32",
                   "pub unsafe fn Free_All(this: *mut Self) -> i32",
                   "pub unsafe fn ID(this: *const Self, mut pointer: *const TriggerTypeClass) -> i32",
                   "pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut TriggerTypeClass",
                   "pub unsafe fn Logical_ID(this: *const Self, mut pointer: *const TriggerTypeClass) -> i32",
                   "pub unsafe fn Entry_Count(this: *const Self, mut section: *const c_char) -> i32",
                   "pub unsafe fn Put_String("):
        if needle not in text:
            raise SystemExit(
                "patch_trigtype_output: the reached surface `%s` is missing" % needle)

    # The shipped bodies' shapes.
    for needle, why in (
            ("Build_Target_3(RTTIType_RTTI_TRIGGERTYPE, (*this).ID)",
             "As_Target is not Build_Target(RTTI_TRIGGERTYPE, ID)"),
            ("TActionClass::Detach(&raw mut (*this).Action1, target)",
             "Detach lost the first action detach"),
            ("TActionClass::Detach(&raw mut (*this).Action2, target)",
             "Detach lost the second action detach"),
            ("Attaches_To_19((*this).Event1.Event)",
             "Attaches_To lost the first event"),
            ("MultiStyleType_MULTI_ONLY",
             "Attaches_To lost the MULTI_ONLY test"),
            ("CCINIClass::Entry_Count(",
             "Read_INI lost the entry count"),
            ("CCINIClass::Get_String(",
             "Read_INI lost the entry read"),
            ("TriggerTypeClass::Fill_In(",
             "Read_INI lost the Fill_In call"),
            ("NewINIFormat_1",
             "Read_INI lost the NewINIFormat fixup gate"),
            ("CCPtr_TriggerTypeClass_::Raw(&raw const (*trigger).Action1.Trigger)",
             "the fixup lost the first raw trigger"),
            ("CCPtr_TriggerTypeClass_::Raw(&raw const (*trigger).Action2.Trigger)",
             "the fixup lost the second raw trigger"),
            ("TriggerTypeClass::From_Name((ptr).cast_const())",
             "the fixup lost the name resolution"),
            ("AbstractTypeClass::Set_Name(this,",
             "Fill_In lost the Set_Name call"),
            ("TEventClass::Read_INI(&raw mut (*this).Event1)",
             "Fill_In lost the first event read"),
            ("TActionClass::Read_INI(&raw mut (*this).Action2)",
             "Fill_In lost the second action read"),
            ("CCINIClass::Clear(",
             "Write_INI lost the clear"),
            ("CCINIClass::Put_String(",
             "Write_INI lost the entry write"),
            ("TEventClass::Build_INI_Entry(&raw const (*this).Event1, buffer)",
             "Build_INI_Entry lost the first event"),
            ("TActionClass::Build_INI_Entry(&raw const (*this).Action2, buffer)",
             "Build_INI_Entry lost the second action"),
            ("TriggerHeap::Free_All(",
             "Init lost the Free_All"),
            ("stricmp_2(",
             "From_Name lost the name comparison")):
        if needle not in text:
            raise SystemExit("patch_trigtype_output: " + why)


def fix_base(text: str) -> str:
    marker = "pub struct TriggerTypeClass {\n"
    if marker not in text:
        raise SystemExit(
            "patch_trigtype_output: the TriggerTypeClass struct is missing")
    text = text.replace(marker, BASE_FIELDS + "\n", 1)


    text = text.replace("AbstractTypeClass::Set_Name(this,",
                        "TriggerTypeClass::Set_Name(this,", 1)
    text = text.replace("AbstractTypeClass::Name(",
                        "TriggerTypeClass::Name(", 1)

    ini_name = "pub unsafe fn INI_Name() -> *mut c_char {"
    if ini_name not in text:
        raise SystemExit(
            "patch_trigtype_output: INI_Name is missing")
    text = text.replace(ini_name, NAME_METHODS + CONSTRUCT_2 + ini_name, 1)
    return text


def fix_new(text: str) -> str:
    if NEW_OLD not in text:
        raise SystemExit(
            "patch_trigtype_output: Read_INI's new lowering moved")
    return text.replace(NEW_OLD, NEW_NEW, 1)

# cnc_long pin: Stored/Set_Raw/Raw long -> i32.

TEAM_RAW_OLD = """    pub unsafe fn Set_Raw(this: *mut Self, mut value: i32) {
        (*this).Stored = value;
    }
"""

TEAM_RAW_NEW = """    pub unsafe fn Set_Raw(this: *mut Self, mut value: i32) {
        (*this).Stored = value;
    }
    pub unsafe fn Raw(this: *const Self) -> i32 {
        return ((*this).Stored);
    }
"""


def fix_team_raw(text: str) -> str:
    # The translator only emitted `Raw` for the trigger pointer (the
    # only one the shipped bodies read); the team pointer's stored ID
    # is observable through the same surface, so restore it.
    if "CCPtr_TeamTypeClass_::Raw" in text:
        raise SystemExit(
            "patch_trigtype_output: the team Raw surface already exists")
    if TEAM_RAW_OLD not in text:
        raise SystemExit(
            "patch_trigtype_output: the team Set_Raw surface moved")
    return text.replace(TEAM_RAW_OLD, TEAM_RAW_NEW, 1)

def fix_trigger_stored(text: str) -> str:
    # cnc_long pin fallout (monoc pattern): the trigger CCPtr Stored
    # holds either a heap ID or a strdup'd name pointer (old-format
    # Fill_In). Pinned to i32 it truncates the pointer on LP64 and the
    # parity test segfaults reading it back; widen Stored to usize.
    old_struct = "pub struct CCPtr_TriggerTypeClass_ {\n    Stored: i32,\n}"
    if text.count(old_struct) != 1:
        raise SystemExit(
            "patch_trigtype_output: trigger CCPtr struct shape moved")
    text = text.replace(old_struct,
        "pub struct CCPtr_TriggerTypeClass_ {\n    Stored: usize,\n}", 1)
    start = text.index("impl CCPtr_TriggerTypeClass_ {")
    end = text.index("impl Default for CCPtr_TriggerTypeClass_ {", start)
    seg = text[start:end]
    for old, new in (
            ("write(-1_i32)", "write(usize::MAX)"),
            ("}) as i32)", "}) as usize)"),
            ("-1_i32", "usize::MAX"),
            ("if (((*this).Stored) < (0))",
             "if (((*this).Stored) == (usize::MAX))"),
            ("pub unsafe fn Raw(this: *const Self) -> i32 {",
             "pub unsafe fn Raw(this: *const Self) -> usize {"),
            ("pub unsafe fn Set_Raw(this: *mut Self, mut value: i32) {",
             "pub unsafe fn Set_Raw(this: *mut Self, mut value: usize) {")):
        if seg.count(old) != 1:
            raise SystemExit(
                "patch_trigtype_output: trigger CCPtr shape moved: %s" % old)
        seg = seg.replace(old, new, 1)
    text = text[:start] + seg + text[end:]
    old_strdup = "((cnc_strdup(\n                                (unsafe { strtok_16(std::ptr::null_mut(), c\",\".as_ptr()) })\n                                    .cast_const(),\n                            )) as i32),"
    if text.count(old_strdup) != 1:
        raise SystemExit(
            "patch_trigtype_output: the strdup Set_Raw site moved")
    text = text.replace(old_strdup, old_strdup.replace("as i32", "as usize"), 1)
    old_atoi = """                        CCPtr_TriggerTypeClass_::Set_Raw(
                            &raw mut (*this).Trigger,
                            (unsafe {
                                cnc_atoi(
                                    (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) })
                                        .cast_const(),
                                )
                            }),
                        )"""
    if text.count(old_atoi) != 1:
        raise SystemExit(
            "patch_trigtype_output: the atoi Set_Raw site moved")
    new_atoi = """                        CCPtr_TriggerTypeClass_::Set_Raw(
                            &raw mut (*this).Trigger,
                            ((unsafe {
                                cnc_atoi(
                                    (unsafe { strtok_16(std::ptr::null_mut(), c",".as_ptr()) })
                                        .cast_const(),
                                )
                            }) as usize),
                        )"""
    text = text.replace(old_atoi, new_atoi, 1)
    return text



def fix_libc(text: str) -> str:
    if "libc::strcasecmp(a, b)" not in text:
        raise SystemExit(
            "patch_trigtype_output: stricmp's strcasecmp call moved")
    text = text.replace("libc::strcasecmp(a, b)", "cnc_strcasecmp(a, b)", 1)
    if "free_unsafe(" not in text:
        raise SystemExit(
            "patch_trigtype_output: the fixup's free call moved")
    text = text.replace("free_unsafe(", "cnc_free(", -1)
    return text


def append_raft(text: str) -> str:
    if MARKER in text:
        raise SystemExit(
            "patch_trigtype_output: the RAFT header is already present")
    marker = "pub unsafe fn __cpp2rust_init_globals() {"
    i = text.find(marker)
    if i < 0:
        raise SystemExit(
            "patch_trigtype_output: __cpp2rust_init_globals is missing")
    return text[:i] + RAFT_HEADER + "\n" + text[i:]


def check_shape(text: str) -> None:
    if re.search(r"\b(?:libc|libcc2rs)::", text):
        raise SystemExit(
            "patch_trigtype_output: an unresolved libc reference remains")
    if "strtok_16" not in text:
        raise SystemExit("patch_trigtype_output: the strtok wrapper is missing")
    depth = 0
    for ch in text:
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
        if depth < 0:
            break
    if depth != 0:
        raise SystemExit(
            "patch_trigtype_output: the braces do not balance (%d open)" % depth)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_trigtype_output.py <in.rs> <out.rs>",
              file=sys.stderr)
        return 2
    text = Path(sys.argv[1]).read_text()
    assert_constants(text)
    text = fix_base(text)
    text = fix_new(text)
    text = fix_team_raw(text)
    text = fix_trigger_stored(text)
    text = fix_libc(text)
    text = append_raft(text)
    check_shape(text)
    Path(sys.argv[2]).write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
