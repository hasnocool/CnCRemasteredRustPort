#!/usr/bin/env python3
"""Post-cpp2rust fixes for the Red Alert ``FootClass`` translation.

Asserts the generated shape, then:
1. restores the base-class field prefixes the translator dropped from
   derived structs (the Radio/Mission/Object chain plus Techno's
   Flasher/Stage/Cargo/Door/Crew bases), as in `patch_techno_td_output.py`;
2. defines the object-model globals the bodies reach (Map, PlayerPtr,
   Options, Special, type tables, ...) as suffixed `LazyCell` statics;
3. restores the `TechnoClass(house)` base initialiser in the normal
   constructor and adds the shipped default constructor/destructor the
   normaliser drops;
4. spells the derived-to-base pointer casts the shipped hierarchy implies;
5. publishes the `FootClass` methods for the wrapper.

Usage: patch_foot_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

BASE = {
    "ObjectClass": "AbstractClass",
    "StageClass": "ObjectClass",
    "MissionClass": "StageClass",
    "CargoClass": "MissionClass",
    "FlasherClass": "CargoClass",
    "DoorClass": "FlasherClass",
    "RadioClass": "DoorClass",
    "TechnoClass": "RadioClass",
    "FootClass": "TechnoClass",
    "DriveClass": "FootClass",
    "TurretClass": "DriveClass",
    "TarComClass": "TurretClass",
    "UnitClass": "TarComClass",
    "InfantryClass": "FootClass",
    "AircraftClass": "FootClass",
    "VesselClass": "FootClass",
    "BuildingClass": "TechnoClass",
    "AnimClass": "ObjectClass",
    "BulletClass": "ObjectClass",
    "SmudgeClass": "ObjectClass",
    "TeamClass": "AbstractClass",
    "ObjectTypeClass": "AbstractTypeClass",
    "TechnoTypeClass": "ObjectTypeClass",
    "BuildingTypeClass": "TechnoTypeClass",
    "UnitTypeClass": "TechnoTypeClass",
    "InfantryTypeClass": "TechnoTypeClass",
    "AircraftTypeClass": "TechnoTypeClass",
    "VesselTypeClass": "TechnoTypeClass",
    "BulletTypeClass": "ObjectTypeClass",
    "OverlayTypeClass": "ObjectTypeClass",
    "SmudgeTypeClass": "ObjectTypeClass",
    "TeamTypeClass": "AbstractTypeClass",
    "RadarClass": "SidebarClass",
    "MapClass": "RadarClass",
}

TECHNO_EXTRA_BASES = ()

RAFT = r'''
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
// Defined here so the shipped bodies keep their spelling; `lib.rs` drives
// them through the accessors, and the C++ harness drives its own
// definitions from `cpp/extracted/foot/footstub.cpp`.
// ---------------------------------------------------------------------------

macro_rules! switch {
    ($e:expr) => {
        {
            'switch: loop {
                $e;
                break 'switch;
            }
        }
    };
}

pub static mut AllowVoice_51: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Frame_53: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OutList_72: std::cell::LazyCell<FootOutList> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Map_75: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut PlayerPtr_83: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut MissionControl_86: std::cell::LazyCell<[MissionControlEntry; 64]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Rule_87: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Session_88: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut SpecialFlag_92: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut ScenarioInit_93: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MapTriggerID_104: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut MapTriggers_105: std::cell::LazyCell<DynamicVectorClass_TriggerClass_ptr_> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut HouseTypes_175: std::cell::LazyCell<[HouseTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut BuildingTypes_176: std::cell::LazyCell<[BuildingTypeClass; 87]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut UnitTypes_177: std::cell::LazyCell<[UnitTypeClass; 22]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut InfantryTypes_178: std::cell::LazyCell<[InfantryTypeClass; 20]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut AircraftTypes_179: std::cell::LazyCell<[AircraftTypeClass; 5]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut OverlayTypes_181: std::cell::LazyCell<[OverlayTypeClass; 30]> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
'''




def fail(msg):
    raise SystemExit("patch_foot_output: " + msg)


def struct_block(text, name):
    m = re.search(r"pub struct " + re.escape(name) + r" \{[^}]*\}", text, re.S)
    if not m:
        fail("struct %s not found" % name)
    return m.group(0)


def impl_blocks(text, name):
    """Spans of every inherent `impl name { ... }` block. The normalize
    --bitfields accessor impl now precedes the translator's impls, and the
    translator splits methods across several impl blocks, so callers must
    not rely on the first `impl name {` being the only one. Trait impls
    (`impl Trait for name {`, e.g. the `unsafe impl TechnoClass for
    FootClass` virtual-override block) do not carry the `impl name {`
    header and are skipped on purpose: trait methods cannot take `pub`."""
    blocks = []
    for m in re.finditer(r"^[ \t]*impl %s \{[ \t]*$" % re.escape(name),
                         text, re.M):
        start = m.start()
        brace = text.index("{", m.start())
        depth = 0
        i = brace
        while i < len(text):
            if text[i] == "{":
                depth += 1
            elif text[i] == "}":
                depth -= 1
                if depth == 0:
                    blocks.append((start, i + 1))
                    break
            i += 1
    return blocks


def struct_fields(text, name):
    m = re.search(r"pub struct " + re.escape(name) + r" \{([^}]*)\}", text, re.S)
    if not m:
        fail("struct %s not found" % name)
    fields = []
    for line in m.group(1).splitlines():
        line = line.strip()
        if re.match(r"(pub )?[A-Za-z_]\w*\s*:", line):
            fields.append(line)
    return fields


def chain(name):
    base = BASE.get(name)
    if base is None:
        return []
    out = chain(base)
    out.append(base)
    if name == "TechnoClass":
        out.extend(TECHNO_EXTRA_BASES)
    return out


def main():
    if len(sys.argv) != 3:
        fail("usage: patch_foot_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()

    for needle, why in (
            ("pub struct FootClass {", "FootClass struct missing"),
            ("pub struct TechnoClass {", "TechnoClass struct missing"),
            ("HousesType_HOUSE_COUNT: HousesType = 20", "HOUSE_COUNT is not 20"),
            ("StructType_STRUCT_COUNT: StructType = 87", "STRUCT_COUNT is not 87"),
            ("pub unsafe fn construct_2(", "FootClass normal constructor missing"),
            ("pub Speed:", "FootClass Speed missing"),
            ("Map_75", "Map global missing")):
        if needle not in text:
            fail(why)

    # --- restore dropped base-class prefixes ---
    own = {}
    for name in list(BASE) + list(BASE.values()) + list(TECHNO_EXTRA_BASES):
        if name not in own:
            try:
                own[name] = struct_fields(text, name)
            except SystemExit:
                own[name] = []
    for name in BASE:
        if not own.get(name) and name not in ("FootClass", "TechnoClass"):
            continue
        flat = []
        seen = set()
        for anc in chain(name):
            for f in own.get(anc, []):
                fname = f.split(":")[0].replace("pub ", "").strip()
                if fname in seen:
                    f = f.replace(fname + ":", fname + "_" + anc + ":", 1)
                    fname = fname + "_" + anc
                seen.add(fname)
                flat.append(f)
        for f in own[name]:
            fname = f.split(":")[0].replace("pub ", "").strip()
            if fname in seen:
                f = f.replace(fname + ":", fname + "_" + name + ":", 1)
                fname = fname + "_" + name
            seen.add(fname)
            flat.append(f)
        if name == "FootClass":
            flat = [("pub " + f if f.startswith("HeadToCoord:") else f) for f in flat]
        body = "\n".join("    " + f for f in flat)
        new_block = "pub struct %s {\n%s\n}" % (name, body)
        text, n = re.subn(r"pub struct " + re.escape(name) + r" \{[^}]*\}",
                          new_block.replace("\\", "\\\\"), text, count=1)
        if n != 1:
            fail("could not rewrite struct %s" % name)

    # --- AbstractClass flag accessors on FootClass ---------------------------
    # FootClass's own methods assert/read the flattened AbstractClass
    # IsActive flag (`self.IsActive` in impl FootClass); normalize leaves
    # those sites (the field only exists after the restore above).
    # Duplicate AbstractClass's accessors onto FootClass (its struct now
    # carries Bits_IsActive) and rewrite the remaining unpacked reads.
    acc = re.search(
        r"impl AbstractClass \{[\s\S]*?pub fn get_IsActive[\s\S]*?\n\}", text)
    if not acc:
        fail("the AbstractClass bitfield accessors are missing")
    foot_acc = acc.group(0).replace(
        "impl AbstractClass {", "impl FootClass {", 1)
    fpos = text.index("pub struct FootClass {")
    fend = text.index("\n}\n", fpos) + 3
    text = text[:fend] + foot_acc + "\n" + text[fend:]
    text = text.replace("self.IsActive", "self.get_IsActive()")
    text = text.replace("(*this).IsActive", "(*this).get_IsActive()")
    text = text.replace("self.IsRecentlyCreated", "self.get_IsRecentlyCreated()")
    text = text.replace("(*this).IsRecentlyCreated", "(*this).get_IsRecentlyCreated()")

    # --- packed FOOT.H bitfield word guards -------------------------------
    # The normalize --bitfields pass (manifest from prepare_foot.py)
    # lowered FOOT.H's 13 `unsigned Is...:1` members (IsScanLimited..
    # IsMovingOntoBridge, FOOT.H:64..155) into one `pub Bits: u32` word
    # with get_/set_ accessors on FootClass. The base-field restore above
    # copies that word into every flattened derived struct; each must end
    # up with exactly one word and no unpacked field may survive.
    for _cls in ("FootClass", "DriveClass", "TurretClass", "UnitClass",
                 "InfantryClass", "AircraftClass", "VesselClass"):
        if struct_block(text, _cls).count("pub Bits: u32,") != 1:
            fail("packed Bits word missing for %s "
                 "(normalize --bitfields did not run?)" % _cls)
    for _acc in ("get_IsScanLimited", "set_IsScanLimited",
                 "get_IsMovingOntoBridge", "set_IsMovingOntoBridge"):
        if not re.search(r"pub fn %s\(&(?:mut )?self[,)]" % _acc, text):
            fail("bitfield accessor %s is missing" % _acc)

    # AbstractClass's two flags (IsActive, IsRecentlyCreated) pack into
    # Bits_IsActive (manifest word_name in prepare_foot.py -- distinct
    # from FootClass's Bits so the restore rename cannot rebind either
    # accessor set to the wrong word). The restore copies it into every
    # flattened derived struct alongside FootClass's Bits.
    if struct_block(text, "AbstractClass").count("pub Bits_IsActive: u32,") != 1:
        fail("packed Bits_IsActive word missing for AbstractClass")
    for _cls in ("FootClass", "DriveClass", "TurretClass", "UnitClass",
                 "InfantryClass", "AircraftClass", "VesselClass"):
        if struct_block(text, _cls).count("pub Bits_IsActive: u32,") != 1:
            fail("packed Bits_IsActive word missing for %s "
                 "(base-field restore did not copy it)" % _cls)
        if struct_block(text, _cls).count("pub Bits_FootClass: u32,") != 0:
            fail("%s carries a renamed Bits_FootClass duplicate" % _cls)
    for _acc in ("get_IsActive", "set_IsActive",
                 "get_IsRecentlyCreated", "set_IsRecentlyCreated"):
        if not re.search(r"pub fn %s\(&(?:mut )?self[,)]" % _acc, text):
            fail("bitfield accessor %s is missing" % _acc)
    if re.search(r"\.(?:IsActive|IsRecentlyCreated)\b", text):
        fail("an unpacked ABSTRACT.H bitfield access survived the pass")
    if re.search(r"\.(?:%s)\b" % "|".join((
            "IsScanLimited", "IsInitiated", "IsNewNavCom",
            "IsPlanningToLook", "IsDeploying", "IsFiring", "IsRotating",
            "IsDriving", "IsUnloading", "IsFormationMove",
            "IsNavQueueLoop", "IsScattering", "IsMovingOntoBridge")), text):
        fail("an unpacked FOOT.H bitfield access survived the pass")

    def sub(pat, repl, flags=0, why="", required=False):
        nonlocal text
        text, n = re.subn(pat, repl, text, flags=flags)
        if n == 0 and required:
            fail("pattern not found: " + (why or pat[:60]))
        return n

    # --- constructors ---
    anchor2 = "pub unsafe fn construct_2(\n        this: *mut Self,\n        mut rtti: RTTIType,\n        mut id: i32,\n        mut house: HousesType,\n    ) {"
    if anchor2 not in text:
        fail("FootClass construct_2 anchor missing")
    text = text.replace(anchor2, anchor2 + "\n        TechnoClass::construct_2(this as *mut TechnoClass, rtti, id, house);", 1)
    anchor1 = "pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {"
    if anchor1 not in text:
        fail("FootClass construct_1 anchor missing")
    text = text.replace(anchor1, anchor1 + "\n        TechnoClass::construct_1(this as *mut TechnoClass, x);", 1)

    # --- generic derived-to-base casts (techno_td precedent) ---
    sub(r"ObjectClass::Class_Of\(this\)",
        "ObjectClass::Class_Of(this as *const ObjectClass)")
    sub(r"MissionClass::Assign_Mission\(this,",
        "MissionClass::Assign_Mission(this as *mut MissionClass,")
    sub(r"let _object: \*mut ObjectClass = this;",
        "let _object: *mut ObjectClass = (this as *mut ObjectClass);")
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(\(this\)\.cast_const\(\),",
        lambda m: "%s::%s((this).cast_const() as *const %s," % (m.group(1), m.group(2), m.group(1)))
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(this,",
        lambda m: "%s::%s(this as *mut %s," % (m.group(1), m.group(2), m.group(1)))
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(this\)",
        lambda m: "%s::%s(this as *mut %s)" % (m.group(1), m.group(2), m.group(1)))
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(\(this\)\.cast_const\(\)\)",
        lambda m: "%s::%s((this).cast_const() as *const %s)" % (m.group(1), m.group(2), m.group(1)))
    sub(r"AbstractClass::What_Am_I\(\s*&raw const \(\*([A-Za-z_]\w*)\)\)",
        lambda m: "AbstractClass::What_Am_I(&raw const (*(%s as *const AbstractClass)))" % m.group(1))
    sub(r"AbstractClass::What_Am_I\(\(self as \*const FootClass\)\)",
        "AbstractClass::What_Am_I((self as *const FootClass) as *const AbstractClass)")
    for base in ("AbstractClass", "ObjectClass", "MissionClass", "RadioClass",
                 "CrewClass", "FootClass", "TechnoClass"):
        sub(r"(%s::[A-Za-z_][A-Za-z0-9_]*)\(\s*&raw const \(\*([A-Za-z_]\w*)\)" % base,
            lambda m, b=base: "%s(&raw const (*(%s as *const %s))" % (m.group(1), m.group(2), b))
        sub(r"(%s::[A-Za-z_][A-Za-z0-9_]*)\(\s*&raw mut \(\*([A-Za-z_]\w*)\)" % base,
            lambda m, b=base: "%s(&raw mut (*(%s as *mut %s))" % (m.group(1), m.group(2), b))

    # self casts through the flattened FootClass pointer
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(\s*\(self as \*mut FootClass\)",
        lambda m: "%s::%s(((self as *mut FootClass) as *mut %s)" % (m.group(1), m.group(2), m.group(1)))
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(\s*\(self as \*const FootClass\)",
        lambda m: "%s::%s(((self as *const FootClass) as *const %s)" % (m.group(1), m.group(2), m.group(1)))
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(\s*\(self as \*mut FootClass\),",
        lambda m: "%s::%s(((self as *mut FootClass) as *mut %s)," % (m.group(1), m.group(2), m.group(1)))
    sub(r"([A-Z][A-Za-z0-9_]*Class)::([A-Za-z_][A-Za-z0-9_]*)\(\s*\(self as \*const FootClass\),",
        lambda m: "%s::%s(((self as *const FootClass) as *const %s)," % (m.group(1), m.group(2), m.group(1)))
    # Map Pick_Up/Place_Down object argument is `this` as ObjectClass*
    sub(r"MapClass::(Pick_Up|Place_Down)\((.*?)(\(self as \*mut FootClass\))",
        lambda m: "MapClass::%s(%s((self as *mut FootClass) as *mut ObjectClass)" % (m.group(1), m.group(2)), flags=re.S)
    # Is_Ally_4 object arguments
    sub(r"(HouseClass::Is_Ally_4\(\s*&raw const \(\*\(self\.House\)\.cast_const\(\)\),\s*)(source|techno)",
        lambda m: "%s(%s as *const ObjectClass)" % (m.group(1), m.group(2)))
    # In_Range_40 source argument
    sub(r"(TechnoClass::In_Range_40\([^,]+,\s*)(source)",
        lambda m: "%s(%s as *const ObjectClass)" % (m.group(1), m.group(2)), flags=re.S)
    # Contact_With_Whom results read as ObjectClass*/AbstractClass*
    sub(r"&raw const \(\*\(unsafe \{\s*RadioClass::Contact_With_Whom\((.*?)\)\s*\}\)\)",
        lambda m: "&raw const (*(unsafe { RadioClass::Contact_With_Whom(%s) } as *mut ObjectClass))" % m.group(1), flags=re.S)
    sub(r"AbstractClass::What_Am_I\(\s*&raw const \(\*\(unsafe \{\s*RadioClass::Contact_With_Whom\((.*?)\)\s*\} as \*mut ObjectClass\)\)",
        lambda m: "AbstractClass::What_Am_I(&raw const (*(unsafe { RadioClass::Contact_With_Whom(%s) } as *const AbstractClass))" % m.group(1), flags=re.S)
    sub(r"let _object: \*const AbstractClass = \(unsafe \{\s*RadioClass::Contact_With_Whom\((.*?)\)\s*\}\)",
        lambda m: "let _object: *const AbstractClass = (unsafe { RadioClass::Contact_With_Whom(%s) } as *const AbstractClass)" % m.group(1), flags=re.S)
    sub(r"(RadioMessageType_RADIO_DOCKING,\s*)(contact,)",
        lambda m: "%s(contact as *mut RadioClass)" % m.group(1))

    # Class_Of() field reads through the derived type classes
    sub(r"\(\*\(unsafe \{ ObjectClass::Class_Of\(\(\(self as \*mut FootClass\) as \*mut ObjectClass\)\) \}\)\)\.Type",
        "(*(unsafe { ObjectClass::Class_Of(((self as *mut FootClass) as *mut ObjectClass)) } as *const InfantryTypeClass)).Type")
    sub(r"ObjectClass::Class_Of\(&raw const \(\*\(techno as \*const ObjectClass\)\)\)",
        "(ObjectClass::Class_Of(&raw const (*(techno as *const ObjectClass))) as *const TechnoTypeClass)")
    sub(r"\(\*\(unsafe \{ ObjectClass::Class_Of\(\(\(self as \*const FootClass\) as \*const ObjectClass\)\) \}\)\)(\s*)\.IsCivilian",
        lambda m: "(*(unsafe { ObjectClass::Class_Of(((self as *const FootClass) as *const ObjectClass)) } as *const InfantryTypeClass)).IsCivilian")
    # HeadToCoord default writes
    sub(r"\(Default::default\(\) as u32\)", "(0_u32)")
    # free-function recorder routing to the crate root
    sub(r"\b(Target_Legal_38|As_Techno_46|As_Coord_61|As_Cell_58|As_Building_64|As_Target_39|Speak_40|Speak_50|Speak_51|IRandom_55|Sound_Effect_52|Dir_Facing_139|Direction_141|Distance_68|Get_Mouse_X_42|Get_Mouse_Y_43)\(",
        r"crate::\1(")

    # --- publish FootClass methods (every inherent impl block: the
    # normalize --bitfields accessor impl precedes the translator's, and
    # the translator splits the shipped methods across several blocks) ---
    for (_s, _e) in reversed(impl_blocks(text, "FootClass")):
        block = text[_s:_e]
        block2 = re.sub(r"\n(    |)unsafe fn ", r"\npub unsafe fn ", block)
        block2 = block2.replace("\nunsafe fn ", "\npub unsafe fn ")
        block2 = block2.replace("(&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);",
                                "(&raw mut (*this).SaveLoadPadding_FootClass).write([0_u8; 16]);")
        block2 = re.sub(r"\n(    |)unsafe fn construct_1", r"\npub unsafe fn construct_1", block2)
        text = text[:_s] + block2 + text[_e:]

    sub(r"#\[derive\(Clone\)\]\npub struct TCountDownTimerClass",
        "#[derive(Copy, Clone, Default)]\npub struct TCountDownTimerClass")

    sub(r"self\.Owner\(\)",
        "ObjectClass::Owner(((self as *const FootClass) as *const ObjectClass))")
    sub(r"ObjectClass::Class_Of\(\(\(self as \*mut FootClass\) as \*const ObjectClass\)\)\.Type",
        "(*(ObjectClass::Class_Of(((self as *mut FootClass) as *const ObjectClass)) as *const BuildingTypeClass)).Type")
    sub(r"ObjectClass::Class_Of\(this as \*const ObjectClass\)",
        "ObjectClass::Class_Of(this as *const ObjectClass)")

    sub(r"pub unsafe fn Debug_Dump\(&self, mono: \*mut MonoClass\) \{",
        "#[allow(unconditional_panic)]\npub unsafe fn Debug_Dump(&self, mono: *mut MonoClass) {")

    sub(r"\(self\.Speed\) = \(speed as u8\);", "(self.Speed) = (speed as i32);")
    sub(r"\(\(obj\) != \(this\)\)", "((obj) != (this as *mut ObjectClass))")
    sub(r"CrewClass::construct_1\(&raw mut \(\*\(this as \*mut CrewClass\)\)\.Crew, x\);",
        "CrewClass::construct_1(&raw mut (*this).Crew, x);")
    sub(r"CrewClass::Made_A_Kill\(&raw mut \(\*\(this as \*mut CrewClass\)\)\.Crew\)",
        "CrewClass::Made_A_Kill(&raw mut (*this).Crew)")
    sub(r"#\[repr\(C\)\]\n\npub struct fixed",
        "#[repr(C)]\n#[derive(Copy, Clone)]\npub struct fixed")
    # Per-class SaveLoadPadding writes target the class's own (renamed) field.
    for _cls in list(BASE):
        _anc = chain(_cls)
        if not any(any(f.split(":")[0].replace("pub ", "").strip() == "SaveLoadPadding" for f in own.get(a, [])) for a in _anc):
            continue
        for (_s, _e) in reversed(impl_blocks(text, _cls)):
            _block = text[_s:_e].replace("(&raw mut (*this).SaveLoadPadding).write([0_u8; 16]);",
                                         "(&raw mut (*this).SaveLoadPadding_%s).write([0_u8; 16]);" % _cls)
            text = text[:_s] + _block + text[_e:]
    sub(r"\b(Target_Legal_77|As_Target_78|As_Target_85|As_Techno_97|As_Cell_84|As_Coord_101|As_Building_106|Speak_80|Speak_89|Distance_109|Bound_191|Sound_Effect_90|Get_Mouse_X_81|Get_Mouse_Y_82|Is_Target_Cell_98)\(",
        r"crate::\1(")

    # Default impls for restored classes: zeroed bodies (the translator's
    # field lists predate the restore).
    for _cls in list(BASE):
        text = re.sub(r"impl Default for %s \{\n    fn default\(\) -> Self \{\n        unsafe \{\n            %s \{.*?\n            \}\n        \}\n    \}\n\}" % (_cls, _cls),
                   "impl Default for %s {\n    fn default() -> Self { unsafe { std::mem::zeroed() } }\n}" % _cls, text, flags=re.S)
    sub(r"pub unsafe fn Greatest_Threat\(&self, mut method: ThreatType\)",
        "pub unsafe fn Greatest_Threat(&mut self, mut method: ThreatType)")
    sub(r"let _object: \*mut ObjectClass = \(self as \*mut FootClass\);",
        "let _object: *mut ObjectClass = ((self as *mut FootClass) as *mut ObjectClass);")
    sub(r"(HouseClass::Is_Ally_5\(.*?)(\(self as \*mut FootClass\))",
        lambda m: "%s((&raw mut *self) as *const FootClass)" % m.group(1), flags=re.S)

    sub(r"(TechnoClass::In_Range_60\(.*?)(source, primary, true)",
        lambda m: "%s(source as *const ObjectClass), primary, true" % m.group(1), flags=re.S)

    # HOUSE.H HouseControl.MaxUnit: the stub closure drops it (foot bodies
    # never reach it), but the harness drives it via
    # cnc_foot_house_set_max_unit, so restore the shipped field.
    sub(r"(pub struct HouseClass_HouseControl \{\n    pub TechLevel: i32,\n)",
        r"\1    pub MaxUnit: u32,\n", required=True,
        why="HouseClass_HouseControl TechLevel anchor missing")
    # Sell_Back's shipped `delete this`: the translator lowers it to a
    # Box::from_raw drop of the inner FootClass pointer, but the wrapper
    # owns the Box<Foot> allocation (and the harness inspects/destroys the
    # object after the call, as on the TD side where Delete_This is a
    # recorder). Elide the free; the wrapper's destroy owns it.
    sub(r"\n            \{\n                let mut __p = \(self as \*mut FootClass\);\n                if !__p\.is_null\(\) \{\n                    ::std::mem::drop\(Box::from_raw\(__p\)\)\n                \}\n            \};",
        "", required=True, why="Sell_Back delete-this block missing")

    # --- raft globals after the first line ---
    first_nl = text.index("\n")
    text = text[:first_nl + 1] + RAFT + text[first_nl + 1:]

    for bad in ("libc::", "libcc2rs"):
        if bad in text:
            fail("stray %s route remains" % bad)
    if text.count("{") != text.count("}"):
        fail("braces do not balance")

    Path(sys.argv[2]).write_text(text)
    print("patch_foot_output: wrote %s" % sys.argv[2])


if __name__ == "__main__":
    main()
