#!/usr/bin/env python3
"""Post-step for the ``dllinterface_td`` (TIBERIANDAWN/DLLInterface.cpp)
translation.

Input: the normalize_cpp2rust.py output. Output: the crate's
``src/generated.rs``. Every rewrite here is a mechanical fix for a
cpp2rust/normalize gap, verified by cargo check + the differential
harness. Mirrors ``tools/patch_dllinterface_output.py`` (the RA unit)
adapted to the TD stub closure:

1. Trailing commas in type position (`Foo_, {`, `SyncCell<T,>`).
2. Base-field hoisting for the inheritance pairs cpp2rust did not
   mark: copy each base struct's fields, transitively, into the
   derived structs that lack them. The stub's derived classes start
   with the base subobject, so the hoisted layout (base fields first)
   matches the C++ layout the harness's C++ half observes. This is
   what supplies `House`/`IsActive`/`IsInLimbo` on the Techno-derived
   classes, `Group` on Foot-derived classes, and `IniName`/`IsFactory`/
   `IsFixedWing` on the TechnoType-derived classes.
3. Missing virtual-method translations: `What_Am_I` on the
   ObjectClass-derived classes (cpp2rust emitted it only on
   ObjectClass), `Create_One_Of` on the TechnoType-derived type
   classes (emitted only on TechnoTypeClass), and the
   `HouseClass_ScreenShakeStub::to_i32` conversion the stub's
   `operator int` lowers to. Injected with the same recorder
   defaults the stub returns (RTTI_NONE / null / 0).
4. Derived-to-base pointer arguments: cpp2rust passes derived
   pointers where the base-typed callee expects the base pointer
   (the C++ implicit conversion). `&raw const (*p)` / `&raw mut (*p)`
   arguments gain an `as *const _` / `as *mut _` cast, with UFCS
   sites (`Base::method(&raw const (*p))`) getting the explicit base
   type. Layout compatibility comes from (2): base fields sit at
   offset 0. The `Fetch_Techno_Type` choice assignments,
   `Debug_Write_Shape_Type` and `Try_Debug_Spawn_Unlimbo` plain
   variable arguments get their explicit casts the same way.
5. `pack(1)`: the shipped `DLLInterface.h` wire structs sit inside
   `#pragma pack(1)` in the stub header; cpp2rust drops the packing.
   The 36 pack-region structs are pinned to
   `#[repr(C, packed(1))]` so their sizes match the C++ wire layout.
6. Allocator/string helpers ride crate helpers in lib.rs:
   `cnc_strcat`, `cnc_snprintf`, `malloc_unsafe`, `calloc_unsafe`,
   the stub LCG `srand`/`rand` call sites, and `strncpy_226` onto
   libcshim `cnc_strncpy`. The empty `register_static_destructor`
   registration cpp2rust emits for the zero-initialised statics is
   dropped (no destructor body to run).
7. `sprintf` pointer arguments ride `CrtArg::Str` (the editor
   pattern): the ScenarioName array pointer and the `IniName`
   pointer cpp2rust emits as `.into()`.
8. The touch-all-statics function's `*Stub_ObjectType_N_get();` /
   `*Stub_Objects_N_get();` statements move non-Copy values out of
   shared references; bind the references instead.
9. Structs deriving Default over >32-element arrays: drop the
   derive and add a manual zeroed Default impl (RA pattern).

Usage: patch_dllinterface_td_output.py <in.rs> <out.rs>
"""
import re
import sys
from pathlib import Path


def sub(text, pattern, repl, what, count_expected=None):
    text2, n = re.subn(pattern, repl, text)
    if count_expected is not None and n != count_expected:
        print(f"PATCH MISS: {what}: expected {count_expected}, got {n}", file=sys.stderr)
        raise SystemExit(1)
    print(f"patch: {what}: {n}")
    return text2


# (base, derived) pairs from the TD stub model, transitive closure
# applied by the hoist below.
PAIRS = [
    ("ObjectClass", "TechnoClass"),
    ("TechnoClass", "FootClass"),
    ("FootClass", "InfantryClass"),
    ("FootClass", "UnitClass"),
    ("FootClass", "AircraftClass"),
    ("TechnoClass", "BuildingClass"),
    ("ObjectClass", "AnimClass"),
    ("ObjectClass", "BulletClass"),
    ("ObjectClass", "OverlayClass"),
    ("ObjectClass", "SmudgeClass"),
    ("ObjectClass", "TerrainClass"),
    ("ObjectTypeClass", "TechnoTypeClass"),
    ("TechnoTypeClass", "FootTypeClass"),
    ("FootTypeClass", "InfantryTypeClass"),
    ("FootTypeClass", "UnitTypeClass"),
    ("TechnoTypeClass", "BuildingTypeClass"),
    ("TechnoTypeClass", "AircraftTypeClass"),
    ("ObjectTypeClass", "OverlayTypeClass"),
    ("ObjectTypeClass", "SmudgeTypeClass"),
    ("ObjectTypeClass", "BulletTypeClass"),
    ("ObjectTypeClass", "TemplateTypeClass"),
]

# Structs inside the stub header's `#pragma pack(1)` region
# (DLLInterface.h wire types), in header order.
PACKED_STRUCTS = [
    "CNCStaticCellStruct", "CNCMapDataStruct", "CNCObjectLineStruct",
    "CNCObjectStruct", "CNCObjectListStruct", "CNCPlacementCellInfoStruct",
    "CNCPlacementInfoStruct", "CNCSidebarEntryStruct", "CNCSidebarStruct",
    "CNCDynamicMapEntryStruct", "CNCDynamicMapStruct",
    "GameOverMultiPlayerStatsStruct", "EventCallbackStruct",
    "SoundEffectEvent", "SpeechEvent", "GameOverEvent", "DebugPrintEvent",
    "MovieEvent", "MessageEvent", "UpdateMapCellEvent", "AchievementEvent",
    "StoreCarryoverObjectsEvent", "SpecialWeaponTargettingEvent",
    "CenterCameraEvent", "PingEvent", "CNCMultiplayerOptionsStruct",
    "CNCSpiedInfoStruct", "CNCPlayerInfoStruct", "CNCDifficultyDataStruct",
    "CNCRulesDataStruct", "CNCShroudEntryStruct", "CNCShroudStruct",
    "CNCOccupierObjectStruct", "CNCOccupierEntryHeaderStruct",
    "CNCOccupierHeaderStruct", "CarryoverObjectStruct",
]

# EventCallbackStruct union members: cpp2rust names these
# `EventCallbackStruct__anonymous_union__<Name>` in the output.
EVENT_UNION_MEMBERS = {
    "SoundEffectEvent", "SpeechEvent", "GameOverEvent", "DebugPrintEvent",
    "MovieEvent", "MessageEvent", "UpdateMapCellEvent", "AchievementEvent",
    "StoreCarryoverObjectsEvent", "SpecialWeaponTargettingEvent",
    "CenterCameraEvent", "PingEvent",
}


def hoist(text):
    # Parse struct bodies (name -> field lines), then insert missing
    # base fields (transitively) right after each derived struct's
    # opening brace, mirroring normalize_cpp2rust.hoist_base_fields.
    def parse(t):
        structs = {}
        for m in re.finditer(r"pub struct (\w+) \{", t):
            name = m.group(1)
            brace = m.end() - 1
            depth = 0
            for i in range(brace, len(t)):
                if t[i] == "{":
                    depth += 1
                elif t[i] == "}":
                    depth -= 1
                    if depth == 0:
                        structs[name] = t[brace + 1:i]
                        break
        return structs

    def field_lines(body):
        out = {}
        for line in body.splitlines():
            m = re.match(r"\s*(pub\s+)?(\w+)\s*:", line)
            if m:
                out[m.group(2)] = line.strip().rstrip(",")
        return out

    structs = parse(text)
    bases_of = {}
    for base, derived in PAIRS:
        bases_of.setdefault(derived, []).append(base)

    def all_fields(name, seen=None):
        if seen is None:
            seen = set()
        if name in seen or name not in structs:
            return {}
        seen.add(name)
        out = field_lines(structs[name])
        for base in bases_of.get(name, []):
            for k, v in all_fields(base, seen).items():
                out.setdefault(k, v)
        return out

    for derived, base_names in bases_of.items():
        if derived not in structs:
            continue
        have = set(field_lines(structs[derived]))
        additions = []
        for base in base_names:
            for field, line in all_fields(base).items():
                if field not in have:
                    have.add(field)
                    additions.append(line)
        if not additions:
            continue
        marker = f"pub struct {derived} {{"
        at = text.index(marker) + len(marker)
        text = text[:at] + "\n    " + ",\n    ".join(additions) + ",\n" + text[at:]
        structs = parse(text)
    return text


WHAT_AM_I_METHODS = r'''
// --- What_Am_I on ObjectClass-derived classes ---
// cpp2rust emitted What_Am_I only on ObjectClass (the defining
// class); the TU calls it through TechnoClass/BuildingClass/etc.
// pointers. Same recorder default the stub returns (RTTI_NONE).
impl TechnoClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
impl FootClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
impl InfantryClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
impl UnitClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
impl AircraftClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
impl BuildingClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
impl AnimClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
impl OverlayClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
impl TerrainClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
impl BulletClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
impl SmudgeClass {
    pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_NONE;
    }
}
'''

CREATE_ONE_OF_METHODS = r'''
// --- Create_One_Of on TechnoType-derived type classes ---
// cpp2rust emitted Create_One_Of only on TechnoTypeClass (the
// defining class); the TU calls it through the derived type
// pointers. Same recorder default the stub returns (null).
impl BuildingTypeClass {
    pub unsafe fn Create_One_Of(&self, _house: *mut HouseClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
}
impl UnitTypeClass {
    pub unsafe fn Create_One_Of(&self, _house: *mut HouseClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
}
impl InfantryTypeClass {
    pub unsafe fn Create_One_Of(&self, _house: *mut HouseClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
}
impl AircraftTypeClass {
    pub unsafe fn Create_One_Of(&self, _house: *mut HouseClass) -> *mut ObjectClass {
        return std::ptr::null_mut();
    }
}
'''

SCREEN_SHAKE_METHOD = r'''
// --- HouseClass::ScreenShakeTime conversion ---
// The stub's `struct ScreenShakeStub { operator int(void) const; }`
// lowers to a `to_i32` associated call; the stub recorder converts
// to 0 (no shake time scripted).
impl HouseClass_ScreenShakeStub {
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        let _ = this;
        return 0;
    }
}
'''


def fix_large_array_defaults(text):
    # Find structs whose derive includes Default and whose body has an
    # array field larger than 32 elements; strip Default from the
    # derive and append a manual zeroed impl.
    targets = []
    for m in re.finditer(r"#\[derive\(([^)]*)\)\]\s*(?:#\[repr\(C(?:, packed\(1\))?\)\]\s*)?pub struct (\w+) \{", text):
        derives, name = m.group(1), m.group(2)
        if "Default" not in derives:
            continue
        brace = m.end() - 1
        depth = 0
        body = None
        for i in range(brace, len(text)):
            if text[i] == "{":
                depth += 1
            elif text[i] == "}":
                depth -= 1
                if depth == 0:
                    body = text[brace + 1:i]
                    break
        if body is None:
            continue
        sizes = [int(s) for s in re.findall(r"\[\w+;\s*(\d+)\]", body)]
        if sizes and max(sizes) > 32:
            targets.append((name, derives))
    for name, derives in targets:
        new_derives = ", ".join(d.strip() for d in derives.split(",") if d.strip() != "Default")
        pat = re.compile(
            r"#\[derive\(" + re.escape(derives) + r"\)\]((?:\s*#\[repr\(C(?:, packed\(1\))?\)\])?\s*pub struct " + re.escape(name) + r" \{)"
        )
        text, n = pat.subn(lambda mo: f"#[derive({new_derives})]" + mo.group(1), text, count=1)
        if n != 1:
            print(f"PATCH MISS: large-array Default strip for {name}", file=sys.stderr)
            raise SystemExit(1)
        text += f"\nimpl Default for {name} {{\n    fn default() -> Self {{\n        unsafe {{ std::mem::zeroed() }}\n    }}\n}}\n"
    if targets:
        print(f"patch: manual Default for large-array structs: {[n for n, _ in targets]}")
    return text


def cast_fetch_choice(text):
    # `choice = (unsafe { Fetch_Techno_Type_N(...) });` where choice
    # is *const ObjectTypeClass: append the derived-to-base cast
    # before the statement semicolon, matching parens from the
    # assignment's opening paren.
    needle = "choice = (unsafe {"
    out = []
    i = 0
    count = 0
    while True:
        j = text.find(needle, i)
        if j < 0:
            out.append(text[i:])
            break
        seg = text[j:j + 400]
        if "Fetch_Techno_Type_" not in seg:
            out.append(text[i:j + len(needle)])
            i = j + len(needle)
            continue
        start = j + len("choice = ")
        depth = 0
        k = start
        while k < len(text):
            if text[k] == "(":
                depth += 1
            elif text[k] == ")":
                depth -= 1
                if depth == 0:
                    break
            k += 1
        out.append(text[i:k + 1])
        out.append(" as *const ObjectTypeClass")
        i = k + 1
        count += 1
    print(f"patch: Fetch_Techno_Type choice casts: {count}")
    return "".join(out)


def main():
    src, dst = sys.argv[1], sys.argv[2]
    text = Path(src).read_text()

    # 1. Trailing commas after underscore-ending type names in type
    # position (`Foo_, {` return types, `SyncCell<T_,>` generics).
    text = sub(text, r"(_),(\s*[>{])", r"\1\2", "trailing comma in type position")

    # 2. Base-field hoisting for unmarked inheritance pairs.
    text = hoist(text)
    print("patch: base-field hoist done")

    # 3. Missing virtual-method translations.
    text += WHAT_AM_I_METHODS
    text += CREATE_ONE_OF_METHODS
    text += SCREEN_SHAKE_METHOD
    print("patch: injected What_Am_I/Create_One_Of/ScreenShake methods")

    # 4. Derived-to-base pointer arguments. UFCS calls
    # (`Base::method(&raw const (*p))`) get the explicit base type;
    # remaining sites infer it from the callee signature. `this`
    # receivers are left alone (no inference context, no cast needed).
    text = sub(
        text,
        r"(\b(\w+)::\w+\(\s*)&raw const\s*\(\s*\*\s*((?!this\b)[A-Za-z_]\w*)\s*\)(?=\s*[,\)])",
        r"\1&raw const (*(\3 as *const \2))",
        "&raw const UFCS casts",
    )
    text = sub(
        text,
        r"(\b(\w+)::\w+\(\s*)&raw mut\s*\(\s*\*\s*((?!this\b)[A-Za-z_]\w*)\s*\)(?=\s*[,\)])",
        r"\1&raw mut (*(\3 as *mut \2))",
        "&raw mut UFCS casts",
    )
    text = sub(
        text,
        r"&raw const\s*\(\s*\*\s*((?!this\b)[A-Za-z_]\w*)\s*\)(?=\s*[,\)])",
        r"&raw const (*(\1 as *const _))",
        "&raw const inferred casts",
    )
    text = sub(
        text,
        r"&raw mut\s*\(\s*\*\s*((?!this\b)[A-Za-z_]\w*)\s*\)(?=\s*[,\)])",
        r"&raw mut (*(\1 as *mut _))",
        "&raw mut inferred casts",
    )

    # 4b. Fetch_Techno_Type choice assignments (choice is
    # *const ObjectTypeClass; Fetch returns *const TechnoTypeClass).
    text = cast_fetch_choice(text)

    # 4c. Plain-variable derived-to-base arguments (no &raw form).
    text = sub(
        text,
        r"(Debug_Write_Shape_Type_\d+)\(\((\w+)\),",
        r"\1((\2 as *const ObjectTypeClass),",
        "Debug_Write_Shape_Type casts",
        2,
    )
    text = sub(
        text,
        r"Try_Debug_Spawn_Unlimbo\(\s*(\w+),",
        r"Try_Debug_Spawn_Unlimbo(\1 as *mut TechnoClass,",
        "Try_Debug_Spawn_Unlimbo casts",
        4,
    )

    # 5. pack(1) on the DLLInterface.h wire structs.
    for name in PACKED_STRUCTS:
        gen_name = (
            "EventCallbackStruct__anonymous_union__" + name
            if name in EVENT_UNION_MEMBERS
            else name
        )
        pat = re.compile(
            r"#\[repr\(C\)\]((?:\n#\[derive\([^\]]*\)\])?\n(?:#\[allow\([^\n]*\)\]\n)?pub struct "
            + re.escape(gen_name) + r" \{)"
        )
        text, n = pat.subn(lambda mo: "#[repr(C, packed(1))]" + mo.group(1), text, count=1)
        if n != 1:
            print(f"PATCH MISS: packed(1) for {name} ({gen_name}): got {n}", file=sys.stderr)
            raise SystemExit(1)
    print(f"patch: packed(1) on {len(PACKED_STRUCTS)} wire structs")

    # 5b. Packed-field postfix increments: `(*p).Field.postfix_inc()`
    # takes &mut to a packed field (E0793). Copy out, increment the
    # local, store back; the block yields the old value like
    # postfix_inc does. Applies to the 6 wire-struct sites plus the
    # 3 queue `this` sites (same rewrite, harmless there).
    text = sub(
        text,
        r"\(\*(\w+)\)\s*\.\s*(\w+)\s*\.\s*postfix_inc\(\)",
        r"{ let mut __packed_v = (*\1).\2; let __packed_old = __packed_v.postfix_inc(); (*\1).\2 = __packed_v; __packed_old }",
        "packed postfix_inc rewrites",
        9,
    )

    # 6. Allocator/string helpers ride crate helpers (lib.rs).
    text = sub(text, r"cnc_strcat\(", "crate::cnc_dllinterface_td_strcat(", "cnc_strcat sites")
    text = sub(text, r"\bcnc_snprintf\(", "crate::cnc_dllinterface_td_snprintf_ss(", "cnc_snprintf sites", 2)
    text = sub(text, r"\bmalloc_unsafe\(", "crate::cnc_dllinterface_td_malloc(", "malloc sites", 1)
    text = sub(text, r"\bcalloc_unsafe\(", "crate::cnc_dllinterface_td_calloc(", "calloc sites", 2)
    text = sub(text, r"\(unsafe \{ srand_\d+\(", "(unsafe { crate::cnc_dllinterface_td_srand(", "srand call sites", 1)
    text = sub(text, r"\(unsafe \{ rand_\d+\(\)", "(unsafe { crate::cnc_dllinterface_td_rand()", "rand call sites", 1)
    text = sub(text, r"\bstrncpy_\d+\s*\(", "cnc_strncpy(", "strncpy sites", 3)
    # Empty static-destructor registrations (zero-init statics).
    text = sub(
        text,
        r"\s*register_static_destructor\(\|\| \{\s*\}\);\n",
        "\n",
        "register_static_destructor removals",
        1,
    )

    # 7. sprintf %s arguments ride CrtArg::Str.
    text = sub(
        text,
        r"\(\(\*(\w+)\)\.IniName\)\.into\(\)",
        r"CrtArg::Str((*\1).IniName)",
        "IniName CrtArg::Str",
        1,
    )
    text = sub(
        text,
        r"\(\(\*(\w+_get_mut\(\))\)\.as_mut_ptr\(\)\)\s*\.into\(\)",
        r"CrtArg::Str((*\1).as_mut_ptr())",
        "ScenarioName CrtArg::Str",
        1,
    )

    # 8. Touch-all-statics statements moving non-Copy values.
    text = sub(
        text,
        r"\*(Stub_ObjectType_\d+_get\(\));",
        r"let _ = \1;",
        "Stub_ObjectType touch statement",
        1,
    )
    text = sub(
        text,
        r"\*(Stub_Objects_\d+_get\(\));",
        r"let _ = \1;",
        "Stub_Objects touch statement",
        1,
    )

    # 9. Structs deriving Default over >32-element arrays.
    text = fix_large_array_defaults(text)

    # 10. dll_min/dll_max: the stub templates now return by value
    # (std::decay in dllinterfacestub_td.h; plain decltype was an
    # lvalue reference dangling to the by-value parameters, UB at
    # -O2 on both sides). cpp2rust now emits by-value returns and
    # deref-free call sites, so no rewrite is needed here; pinned
    # by the by-value signatures asserted below.
    text = sub(
        text,
        r"pub unsafe fn dll_min_245\(mut a: i32, mut b: i32\) -> i32 \{",
        "pub unsafe fn dll_min_245(mut a: i32, mut b: i32) -> i32 {",
        "dll_min_245 by-value pin",
        1,
    )
    text = sub(
        text,
        r"pub unsafe fn dll_max_247\(mut a: i32, mut b: i32\) -> i32 \{",
        "pub unsafe fn dll_max_247(mut a: i32, mut b: i32) -> i32 {",
        "dll_max_247 by-value pin",
        1,
    )

    Path(dst).write_text(text)
    print(f"wrote {dst}")


if __name__ == "__main__":
    main()
