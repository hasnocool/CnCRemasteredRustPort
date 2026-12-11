#!/usr/bin/env python3
"""Post-step for the ``dllinterface`` (REDALERT/DLLInterface.cpp) translation.

Input: the normalize_cpp2rust.py output. Output: the crate's
``src/generated.rs``. Every rewrite here is a mechanical fix for a
cpp2rust/normalize gap, verified by cargo check + the differential
harness:

1. Trailing commas in type position (`Foo_, {`, `SyncCell<T,>`):
   cpp2rust emits them for the template-instantiated statics; Rust
   rejects the return-type ones and drops the items, cascading into
   "cannot find ..._get_mut" at every call site.
2. Base-field hoisting for the inheritance pairs cpp2rust did not
   mark (only ObjectClass->TechnoClass carries an `unsafe impl`
   marker): copy each base struct's fields, transitively, into the
   derived structs that lack them. The stub's derived classes start
   with the base subobject, so the hoisted layout (base fields first)
   matches the C++ layout the harness's C++ half observes.
3. Missing virtual-method translations on ObjectClass (Class_Of,
   Can_Player_Move/Fire, Can_Demolish, Can_Demolish_Unit, Can_Repair),
   AnimClass::Class_Of and BuildingClass::Can_Repair/Can_Demolish:
   cpp2rust only emitted them on TechnoClass (the overriding class).
   Injected with the same recorder defaults the stub returns.
4. The std::set<int64> wrapper type cpp2rust references but never
   defines (MessagesSent): a BTreeSet-backed definition with the
   find_46/insert_34/end/clear surface the generated code calls.
5. std::string assignment/append lowering in On_Message: the
   `localized_text_name = "literal"` sites assign a *const c_char to
   the Vec<c_char> the string was lowered to, and the append site
   calls a nonexistent append_89. Rerouted to to_bytes_with_nul()
   vectors and Vec::append (dropping the base NUL first, matching
   std::string::append semantics).
6. Derived-to-base pointer arguments: cpp2rust passes derived
   pointers where the base-typed callee expects the base pointer
   (the C++ implicit conversion). `&raw const (*p)` / `&raw mut (*p)`
   arguments gain an `as *const _` / `as *mut _` cast on the pointer,
   with the target type inferred from the callee signature. Layout
   compatibility comes from (2): base fields sit at offset 0.
7. `cnc_strcat` rides a crate helper (lib.rs), like the editor unit.
8. pack(1) wire layout: the vendor DLLInterface.h body sits inside
   `#pragma pack(1)` (REDALERT/DLLInterface.h:55-941; stub lines
   133-1016), but cpp2rust drops the pragma and emits plain
   `#[repr(C)]`. Every struct/union in that body (the CNC*Struct
   wire types, GameOverMultiPlayerStatsStruct, CarryoverObjectStruct,
   EventCallbackStruct, its anonymous-union members and the union
   itself) is rewritten to `#[repr(C, packed(1))]` below, so sizes
   and offsets match the C++ side (verified by the harness).
   Win32 `long` fields are pinned in the stub itself
   (cnc_long=int32_t / cnc_ulong=uint32_t in dllinterfacestub.h,
   the drawmisc pattern), so they arrive as i32/u32. Fields left
   i64/u64 are genuine 64-bit wire fields, NOT Win32 longs:
   EventCallbackStruct.GlyphXPlayerID and MessageEvent.MessageParam1
   are `__int64` in the vendor header, and
   CNCPlayerInfoStruct.GlyphxPlayerID is `unsigned __int64`.
   Internal i64 locals (TARGET is cnc_long=i32 since the pin;
   chrono/set wrappers) are not wire fields.

Usage: patch_dllinterface_output.py <in.rs> <out.rs>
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


# (base, derived) pairs from the stub model, transitive closure applied
# by the hoist below. ObjectClass->TechnoClass is already hoisted by
# normalize_cpp2rust.py; re-hoisting is a no-op (names already present).
PAIRS = [
    ("ObjectClass", "TechnoClass"),
    ("TechnoClass", "FootClass"),
    ("FootClass", "InfantryClass"),
    ("FootClass", "UnitClass"),
    ("TechnoClass", "BuildingClass"),
    ("TechnoClass", "AircraftClass"),
    ("TechnoClass", "VesselClass"),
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
    ("TechnoTypeClass", "VesselTypeClass"),
    ("ObjectTypeClass", "OverlayTypeClass"),
    ("ObjectTypeClass", "SmudgeTypeClass"),
    ("ObjectTypeClass", "AnimTypeClass"),
    ("ObjectTypeClass", "HouseTypeClass"),
    ("ObjectTypeClass", "BulletTypeClass"),
    ("ObjectTypeClass", "WeaponTypeClass"),
    ("SidebarGlyphxClass", "MouseClass"),
]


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
    # Transitive field sets per struct.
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


SET_WRAPPER = r'''
// --- std::set<int64> wrapper (MessagesSent) ---
// cpp2rust references this type for the DLLExportClass::MessagesSent
// static but never defines it. BTreeSet-backed, with the
// find_46/insert_34/end/clear surface the generated code calls.
#[derive(Default)]
pub struct std_set_long_long__std_less_long_long___std_allocator_long_long__ {
    pub inner: std::collections::BTreeSet<i64>,
}
impl std_set_long_long__std_less_long_long___std_allocator_long_long__ {
    pub unsafe fn clear(&mut self) {
        self.inner.clear();
    }
    pub unsafe fn find_46(&self, value: &i64) -> Option<i64> {
        self.inner.get(value).copied()
    }
    pub unsafe fn end(&self) -> Option<i64> {
        None
    }
    pub unsafe fn insert_34(&mut self, value: &i64) -> bool {
        self.inner.insert(*value)
    }
}
'''

OBJECTCLASS_METHODS = r'''
impl ObjectClass {
    pub unsafe fn Class_Of(&self) -> *mut ObjectTypeClass {
        static INSTANCE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        let addr = INSTANCE.get_or_init(|| Box::into_raw(Box::new(unsafe { std::mem::zeroed::<ObjectTypeClass>() })) as usize);
        *addr as *mut ObjectTypeClass
    }
    pub unsafe fn Can_Player_Move(&self) -> bool {
        return false;
    }
    pub unsafe fn Can_Player_Fire(&self) -> bool {
        return false;
    }
    pub unsafe fn Can_Demolish(&self) -> bool {
        return false;
    }
    pub unsafe fn Can_Demolish_Unit(&self) -> bool {
        return false;
    }
    pub unsafe fn Can_Repair(&self) -> bool {
        return false;
    }
}
'''

ANIMCLASS_METHODS = r'''
impl AnimClass {
    pub unsafe fn Class_Of(&self) -> *mut AnimTypeClass {
        static INSTANCE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        let addr = INSTANCE.get_or_init(|| Box::into_raw(Box::new(unsafe { std::mem::zeroed::<AnimTypeClass>() })) as usize);
        *addr as *mut AnimTypeClass
    }
}
'''

BUILDINGCLASS_METHODS = r'''
impl BuildingClass {
    pub unsafe fn Can_Repair(&self) -> bool {
        return false;
    }
    pub unsafe fn Can_Demolish(&self) -> bool {
        return false;
    }
    pub unsafe fn Can_Demolish_Unit(&self) -> bool {
        return false;
    }
    pub unsafe fn Can_Player_Move(&self) -> bool {
        return false;
    }
    pub unsafe fn Can_Player_Fire(&self) -> bool {
        return false;
    }
}
'''

CHRONO_TYPES = r'''
// --- std::chrono time_point/duration types (GetRandSeed) ---
// cpp2rust names the std::chrono types but never defines them.
// Nanosecond/microsecond counts since the epoch, mirroring the
// system_clock::now() -> time_since_epoch().count() chain the TU uses.
#[derive(Copy, Clone, Default)]
pub struct std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn count(&self) -> i64 {
        self.count_
    }
}
#[derive(Copy, Clone, Default)]
pub struct std_chrono_duration_long__std_ratio_1__1000000__ {
    pub count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1000000__ {
    pub unsafe fn count(&self) -> i64 {
        self.count_
    }
}
#[derive(Copy, Clone, Default)]
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ {
    pub ns_: i64,
}
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ {
    pub unsafe fn time_since_epoch(&self) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
        std_chrono_duration_long__std_ratio_1__1000000000__ { count_: self.ns_ }
    }
}
#[derive(Copy, Clone, Default)]
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000___ {
    pub us_: i64,
}
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000___ {
    pub unsafe fn time_since_epoch(&self) -> std_chrono_duration_long__std_ratio_1__1000000__ {
        std_chrono_duration_long__std_ratio_1__1000000__ { count_: self.us_ }
    }
}
pub mod std_chrono_system_clock {
    pub unsafe fn now() -> super::std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ {
        let dur = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        super::std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ {
            ns_: dur.as_nanos() as i64,
        }
    }
}
pub unsafe fn time_point_cast_162(
    tp: &std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___,
) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000___ {
    std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000___ {
        us_: tp.ns_ / 1000,
    }
}
'''

def fix_large_array_defaults(text):
    # Find structs whose derive includes Default and whose body has an
    # array field larger than 32 elements; strip Default from the
    # derive and append a manual zeroed impl.
    targets = []
    for m in re.finditer(r"#\[derive\(([^)]*)\)\]\s*(?:#\[repr\(C\)\]\s*)?pub struct (\w+) \{", text):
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
            r"#\[derive\(" + re.escape(derives) + r"\)\]((?:\s*#\[repr\(C\)\])?\s*pub struct " + re.escape(name) + r" \{)"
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
    # `choice = (unsafe { Fetch_Techno_Type_14x(...) });` where choice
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
        if "Fetch_Techno_Type_14" not in seg:
            out.append(text[i:j + len(needle)])
            i = j + len(needle)
            continue
        # Find the matching close paren for the '(' at j+len("choice = ").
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
    # Restricted to a preceding underscore so argument-separator
    # commas before block arguments (`f(x, { ... })`) survive.
    text = sub(text, r"(_),(\s*[>{])", r"\1\2", "trailing comma in type position")

    # 2. Base-field hoisting for unmarked inheritance pairs.
    text = hoist(text)
    print("patch: base-field hoist done")

    # 3. Missing virtual-method translations.
    text += OBJECTCLASS_METHODS
    text += ANIMCLASS_METHODS
    text += BUILDINGCLASS_METHODS
    print("patch: injected ObjectClass/AnimClass/BuildingClass methods")

    # 4. std::set wrapper type and std::chrono types.
    text += SET_WRAPPER
    text += CHRONO_TYPES
    print("patch: appended std::set wrapper and chrono types")

    # 5. std::string lowering in On_Message.
    text = sub(
        text,
        r'localized_text_name = (c"(?:[^"\\]|\\.)*")\.as_ptr\(\);',
        r"localized_text_name = \1.to_bytes_with_nul().iter().map(|__b| *__b as c_char).collect();",
        "localized_text_name literal assignments",
        5,
    )
    text = sub(
        text,
        r"localized_text_name\.append_89\(&mut ___str\)",
        "{ localized_text_name.pop(); localized_text_name.append(&mut ___str); }",
        "localized_text_name append",
        1,
    )

    # 6. Derived-to-base pointer casts on &raw arguments. UFCS calls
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

    # 6b. Fetch_Techno_Type returns *const TechnoTypeClass; the

    # 6d. Plain-variable derived-to-base arguments (no &raw form).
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
        5,
    )
    text = sub(
        text,
        r"SidebarClass::Activate\(\s*&raw mut \(\*Map_35_get_mut\(\)\)",
        r"SidebarClass::Activate(&raw mut (*(Map_35_get_mut() as *mut MouseClass as *mut SidebarClass))",
        "SidebarClass::Activate casts",
        2,
    )

    # 6e. The two unlabeled `break ;` statements inside switch!
    # match arms (Construction_Action): ending the arm exits the
    # match, which is the C++ break-out-of-switch semantics.
    text = sub(text, r"\nbreak ;\n", "\n", "switch arm break (ABANDON)", 1)
    text = sub(text, r"\} break ;", "}", "switch arm break (SUSPEND)", 1)
    # `choice` sites assign it to *const ObjectTypeClass (the C++
    # derived-to-base conversion). Cast at those assignments.
    text = cast_fetch_choice(text)

    # 6c. Code_Pointers' lowered `*MessagesSent_176_get();` statement
    # moves the set out of a shared reference; bind it instead.
    text = sub(text, r"\*MessagesSent_\d+_get\(\);", "let _ = MessagesSent_179_get();", "MessagesSent get statement", 1)

    # 7. EventClass::zero_init has no generated helper; zeroed() is
    # the same value-initialisation the other sites use.
    text = sub(text, r"<EventClass>::zero_init\(\s*\)", "std::mem::zeroed()", "EventClass zero_init", 1)

    # 8. sprintf %s argument rides CrtArg::Str (editor pattern).
    text = sub(
        text,
        r"\(\(\*(\w+)\)\.IniName\.as_ptr\(\)\)\.into\(\)",
        r"CrtArg::Str((*\1).IniName.as_ptr())",
        "IniName CrtArg::Str",
        1,
    )

    # 9. Structs deriving Default over >32-element arrays: this
    # toolchain has no Default for [T; 64]+. Drop the derive and add
    # a manual zeroed Default impl.
    text = fix_large_array_defaults(text)

    # 9b. pack(1) wire structs (see docstring item 8): the vendor
    # DLLInterface.h body is `#pragma pack(1)` in C++; cpp2rust emits
    # plain #[repr(C)]. Rewrite each wire struct/union to
    # #[repr(C, packed(1))] so sizes/offsets match the C++ side.
    # Names are the generated forms: the anonymous-union members of
    # EventCallbackStruct become
    # EventCallbackStruct__anonymous_union__<Member>Event and the
    # union itself is `anon_1`.
    pack1_names = [
        "CNCStaticCellStruct", "CNCMapDataStruct", "CNCObjectLineStruct",
        "CNCObjectStruct", "CNCObjectListStruct",
        "CNCPlacementCellInfoStruct", "CNCPlacementInfoStruct",
        "CNCSidebarEntryStruct", "CNCSidebarStruct",
        "CNCDynamicMapEntryStruct", "CNCDynamicMapStruct",
        "GameOverMultiPlayerStatsStruct", "EventCallbackStruct",
        "EventCallbackStruct__anonymous_union__SoundEffectEvent",
        "EventCallbackStruct__anonymous_union__SpeechEvent",
        "EventCallbackStruct__anonymous_union__GameOverEvent",
        "EventCallbackStruct__anonymous_union__DebugPrintEvent",
        "EventCallbackStruct__anonymous_union__MovieEvent",
        "EventCallbackStruct__anonymous_union__MessageEvent",
        "EventCallbackStruct__anonymous_union__UpdateMapCellEvent",
        "EventCallbackStruct__anonymous_union__AchievementEvent",
        "EventCallbackStruct__anonymous_union__StoreCarryoverObjectsEvent",
        "EventCallbackStruct__anonymous_union__SpecialWeaponTargettingEvent",
        "EventCallbackStruct__anonymous_union__CenterCameraEvent",
        "EventCallbackStruct__anonymous_union__PingEvent",
        "anon_1",
        "CNCMultiplayerOptionsStruct", "CNCSpiedInfoStruct",
        "CNCPlayerInfoStruct", "CNCDifficultyDataStruct",
        "CNCRulesDataStruct", "CNCShroudEntryStruct", "CNCShroudStruct",
        "CNCOccupierObjectStruct", "CNCOccupierEntryHeaderStruct",
        "CNCOccupierHeaderStruct", "CarryoverObjectStruct",
    ]
    for name in pack1_names:
        text = sub(
            text,
            r"#\[repr\(C\)\](\s*\n(?:#\[derive\([^\]]*\)\]\s*\n)?pub (?:struct|union) "
            + re.escape(name) + r"\b)",
            r"#[repr(C, packed(1))]\1",
            f"pack(1) {name}",
            1,
        )

    # 9c. Packed-field access fallout from 9b (E0793): cpp2rust emits
    # `&mut packed.field` for out-pointer locals and
    # `packed.field.postfix_inc()` (which takes &mut self) for `x++`
    # on wire fields. `&mut` becomes `&raw mut` (raw pointer, no
    # alignment requirement); postfix_inc on a packed field becomes
    # copy-out / increment / copy-back, which is exactly the
    # unaligned load+store the C++ `x++` compiles to.
    text = sub(
        text,
        r"&mut new_event\.anon_1\.SpecialWeaponTargetting\.WeaponType",
        r"&raw mut new_event.anon_1.SpecialWeaponTargetting.WeaponType",
        "packed &mut WeaponType (new_event)",
        1,
    )
    text = sub(
        text,
        r"&mut \(\*sidebar_entry_out\)\.SuperWeaponType",
        r"&raw mut (*sidebar_entry_out).SuperWeaponType",
        "packed &mut SuperWeaponType",
        1,
    )
    text = sub(
        text,
        r"\(\*new_object\)\.OccupyListLength\.postfix_inc\(\);",
        r"{ let mut __tmp_pack = (*new_object).OccupyListLength; __tmp_pack.postfix_inc(); (*new_object).OccupyListLength = __tmp_pack; }",
        "packed postfix_inc OccupyListLength",
        1,
    )
    text = sub(
        text,
        r"\(\*base_object\)\.NumPips\.postfix_inc\(\);",
        r"{ let mut __tmp_pack = (*base_object).NumPips; __tmp_pack.postfix_inc(); (*base_object).NumPips = __tmp_pack; }",
        "packed postfix_inc NumPips",
        1,
    )
    text = sub(
        text,
        r"\(\*sidebar_entry\)\s*\.PlacementListLength\s*\.postfix_inc\(\);",
        r"{ let mut __tmp_pack = (*sidebar_entry).PlacementListLength; __tmp_pack.postfix_inc(); (*sidebar_entry).PlacementListLength = __tmp_pack; }",
        "packed postfix_inc PlacementListLength",
        2,
    )
    text = sub(
        text,
        r"\(\*entry\)\.Count\.postfix_inc\(\)",
        r"{ let mut __tmp_pack = (*entry).Count; __tmp_pack.postfix_inc(); (*entry).Count = __tmp_pack; }",
        "packed postfix_inc entry.Count",
        1,
    )
    text = sub(
        text,
        r"\(\*occupiers\)\.Count\.postfix_inc\(\)",
        r"{ let mut __tmp_pack = (*occupiers).Count; __tmp_pack.postfix_inc(); (*occupiers).Count = __tmp_pack; }",
        "packed postfix_inc occupiers.Count",
        1,
    )

    # 10. strcat/snprintf/srand/rand/malloc ride crate helpers.
    text = sub(text, r"cnc_strcat\(", "crate::cnc_dllinterface_strcat(", "cnc_strcat sites")
    text = sub(text, r"\bcnc_snprintf\(", "crate::cnc_dllinterface_snprintf_ss(", "cnc_snprintf sites", 1)
    # srand/rand resolve to the stub's own LCG definitions
    # (srand_96/rand_97 in the generated output); no reroute needed.
    text = sub(text, r"\bmalloc_unsafe\(", "crate::cnc_dllinterface_malloc(", "malloc sites", 1)

    Path(dst).write_text(text)
    print(f"wrote {dst}")


if __name__ == "__main__":
    main()
