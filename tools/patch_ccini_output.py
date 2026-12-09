#!/usr/bin/env python3
"""Apply the closure-specific fixes the ``ccini`` translation needs.

``REDALERT/CCINI.CPP`` is the typed INI database: the `Get_*`/`Put_*`
conversions over the `INIClass` base, and the SHA message digest. The closure
carries the whole `cnc_ini` database plus this unit.

Two things cpp2rust gets wrong for this shape:

1. **The base is flattened away.** `CCINIClass : INIClass` is emitted with
   only its own two fields, so every `INIClass::Load(this, ...)` /
   `INIClass::Save(this, ...)` call treats the derived pointer as a base
   pointer into a struct that does not carry the base's `SectionList` /
   `SectionIndex`. The post-pass copies the base prefix into the derived
   struct -- the same flatten-the-base fix `patch_ini_output.py` makes for the
   `GenericList`/`GenericNode` templates.
2. **The constructor is dropped.** The normaliser removes the
   `DefaultConstructibleUnsafe` body; the shipped `CCINIClass()` only sets
   `IsDigestPresent(false)`, but the base `INIClass()` links its section
   list's sentinels, and a zeroed list is not the same object. The post-pass
   restores a constructor that zeroes the object and links the base list.

The de-virtualised type database and the digest helper are outside this unit;
cpp2rust emits them with numeric suffixes and the post-pass routes every call
at the crate's spelling.

Usage: patch_ccini_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

BASE_FIELDS = (
    "    pub SectionList: List_INIClass_INISection_,",
    "    pub SectionIndex: IndexClass_INIClass_INISection_ptr_,",
)

# The de-virtualised type database and the digest helper, with the suffixes
# cpp2rust assigns when `ccini.cpp` is the last translation unit in the
# closure. The mapping is deterministic for that fixed order.
REBINDS = (
    ("Owner_From_Name_144(", "crate::Owner_From_Name("),
    ("House_Name_146(", "crate::House_Name("),
    ("Armor_Name_147(", "crate::Armor_Name("),
    ("Armor_From_Name_148(", "crate::Armor_From_Name("),
    ("Voc_Name_149(", "crate::Voc_Name("),
    ("Voc_From_Name_150(", "crate::Voc_From_Name("),
    ("Anim_Name_151(", "crate::Anim_Name("),
    ("Anim_From_Name_152(", "crate::Anim_From_Name("),
    ("Unit_Name_153(", "crate::Unit_Name("),
    ("Unit_From_Name_154(", "crate::Unit_From_Name("),
    ("Weapon_From_Name_155(", "crate::Weapon_From_Name("),
    ("Weapon_Name_156(", "crate::Weapon_Name("),
    ("stricmp_157(", "cnc_strcasecmp("),
    ("Warhead_Name_158(", "crate::Warhead_Name("),
    ("Overlay_From_Name_159(", "crate::Overlay_From_Name("),
    ("Overlay_Name_160(", "crate::Overlay_Name("),
    ("Bullet_Name_161(", "crate::Bullet_Name("),
    ("House_From_Name_162(", "crate::House_From_Name("),
    ("VQ_Name_163(", "crate::VQ_Name("),
    ("Theater_From_Name_164(", "crate::Theater_From_Name("),
    ("Theater_Name_165(", "crate::Theater_Name("),
    ("Trigger_From_Name_166(", "crate::Trigger_From_Name("),
    ("Trigger_Name_167(", "crate::Trigger_Name("),
    ("Theme_From_Name_168(", "crate::Theme_From_Name("),
    ("Theme_Base_Name_169(", "crate::Theme_Base_Name("),
    ("Source_From_Name_170(", "crate::Source_From_Name("),
    ("Source_Name_171(", "crate::Source_Name("),
    ("Crate_From_Name_172(", "crate::Crate_From_Name("),
    ("Crate_Name_173(", "crate::Crate_Name("),
    ("Terrain_From_Name_174(", "crate::Terrain_From_Name("),
    ("Terrain_Name_175(", "crate::Terrain_Name("),
    ("Building_From_Name_176(", "crate::Building_From_Name("),
    ("Building_IniName_177(", "crate::Building_IniName("),
    ("Calculate_Digest_178(", "crate::Calculate_Digest("),
    ("strtok_143(", "crate::cnc_strtok("),
)

CONSTRUCT = '''impl CCINIClass {
    /// `CCINIClass()` (`CCINI.H:49`): the digest flag is false, and the
    /// `INIClass` base links its section list's sentinels.
    pub unsafe fn construct(this: *mut Self) {
        std::ptr::write(this, std::mem::zeroed());
        List_INIClass_INISection_::construct_list(&raw mut (*this).SectionList);
    }
}
'''

DEFAULT = '''impl Default for CCINIClass {
    fn default() -> Self {
        unsafe {
            let mut __v: CCINIClass = std::mem::zeroed();
            CCINIClass::construct(&raw mut __v);
            __v
        }
    }
}
'''


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    src = Path(sys.argv[1])
    dst = Path(sys.argv[2])
    text = src.read_text()

    # --- shape assertions -------------------------------------------------
    old_struct = """pub struct CCINIClass {
    IsDigestPresent: bool,
    Digest: [u8; 20],
}"""
    if old_struct not in text:
        raise SystemExit("patch_ccini: the CCINIClass struct is not the expected shape")
    if "pub struct INIClass {" not in text:
        raise SystemExit("patch_ccini: the INIClass base is missing")
    for call, _ in REBINDS:
        if call not in text:
            raise SystemExit("patch_ccini: `%s` is missing" % call)
    for method in ("Load", "Save", "Get_Buildings", "Put_Buildings",
                   "Get_Owners", "Put_Owners", "Get_Lepton", "Put_Lepton",
                   "Get_MPHType", "Put_MPHType", "Get_Unique_ID",
                   "Calculate_Message_Digest", "Invalidate_Message_Digest"):
        if "fn %s(" % method not in text:
            raise SystemExit("patch_ccini: `%s` is missing" % method)

    # --- flatten the base prefix -----------------------------------------
    new_struct = "pub struct CCINIClass {\n" + "\n".join(BASE_FIELDS) + """
    IsDigestPresent: bool,
    Digest: [u8; 20],
}"""
    text = text.replace(old_struct, new_struct, 1)

    # --- restore the constructor -----------------------------------------
    pattern = re.compile(r"impl Default for CCINIClass \{.*?\n\}\n", re.S)
    if not pattern.search(text):
        raise SystemExit("patch_ccini: the normalised Default impl is missing")
    text = pattern.sub(CONSTRUCT + "\n" + DEFAULT, text, count=1)

    # --- the base receiver casts -----------------------------------------
    # The derived pointer is a `*mut CCINIClass`; every base call takes the
    # `INIClass` pointer. The flattened prefix makes the cast a no-op. The
    # negative lookbehind keeps `CCINIClass::` out of the rewrite.
    text = re.sub(
        r"(?<![A-Za-z_])INIClass::(\w+\()(\s*)this,",
        r"INIClass::\1\2this as *mut INIClass,", text)
    text = re.sub(
        r"(?<![A-Za-z_])INIClass::Save\(\(this\)\.cast_const\(\),",
        "INIClass::Save(this as *const INIClass,", text)
    text = re.sub(
        r"(?<![A-Za-z_])INIClass::Calculate_Message_Digest\(this\)",
        "INIClass::Calculate_Message_Digest(this as *mut INIClass)", text)
    text = re.sub(
        r"(?<![A-Za-z_])INIClass::Invalidate_Message_Digest\(this\)",
        "INIClass::Invalidate_Message_Digest(this as *mut INIClass)", text)
    text = text.replace(
        "INIClass::Clear(\n                &raw mut (*(this as *mut CCINIClass)),",
        "INIClass::Clear(\n                this as *mut INIClass,")
    text = text.replace(
        "INIClass::Put_UUBlock(\n                &raw mut (*(this as *mut CCINIClass)),",
        "INIClass::Put_UUBlock(\n                this as *mut INIClass,")
    text = text.replace(
        "INIClass::Calculate_Message_Digest(&raw mut (*(this as *mut CCINIClass)))",
        "INIClass::Calculate_Message_Digest(this as *mut INIClass)")
    # The two exact patterns above are substrings of `CCINIClass::`; put the
    # derived-class calls back.
    text = text.replace(
        "CCINIClass::Calculate_Message_Digest(this as *mut INIClass)",
        "CCINIClass::Calculate_Message_Digest(this as *mut CCINIClass)")

    # --- the buffer segments join the dispatch -----------------------------
    # `BufferStraw`/`BufferPipe` are the chain ends the UU-block code builds.
    # `patch_ini_output` only tags the segments the INI database itself drives,
    # so the buffer ends had no `Kind` field and the dispatcher read past them.
    old_bstraw = """pub struct BufferStraw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,

    BufferPtr: Buffer,"""
    new_bstraw = """pub struct BufferStraw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,

    /// Dispatch tag (base prefix): this segment is a buffer source.
    pub Kind: StrawKind,

    BufferPtr: Buffer,"""
    if old_bstraw not in text:
        raise SystemExit("patch_ccini: BufferStraw is not the expected shape")
    text = text.replace(old_bstraw, new_bstraw, 1)

    old_bpipe = """pub struct BufferPipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,

    BufferPtr: Buffer,"""
    new_bpipe = """pub struct BufferPipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,

    /// Dispatch tag (base prefix): this segment is a buffer sink.
    pub Kind: PipeKind,

    BufferPtr: Buffer,"""
    if old_bpipe not in text:
        raise SystemExit("patch_ccini: BufferPipe is not the expected shape")
    text = text.replace(old_bpipe, new_bpipe, 1)

    # Tag both buffer constructors. The two `construct_1` shapes are
    # class-scoped, so patch them inside their impl blocks.
    text = text.replace(
        "impl BufferStraw {\npub unsafe fn construct_1(this: *mut Self, mut buffer: *const Buffer) {\n        std::ptr::copy",
        "impl BufferStraw {\npub unsafe fn construct_1(this: *mut Self, mut buffer: *const Buffer) {\n        (&raw mut (*this).Kind).write(StrawKind::BufferStraw);\n        std::ptr::copy",
        1)
    text = text.replace(
        "impl BufferPipe {\npub unsafe fn construct_1(this: *mut Self, mut buffer: *const Buffer) {\n        std::ptr::copy",
        "impl BufferPipe {\npub unsafe fn construct_1(this: *mut Self, mut buffer: *const Buffer) {\n        (&raw mut (*this).Kind).write(PipeKind::BufferPipe);\n        std::ptr::copy",
        1)
    text = text.replace(
        "pub unsafe fn construct_2(this: *mut Self, mut buffer: *const c_void, mut length: i32) {\n        Buffer::construct_1",
        "pub unsafe fn construct_2(this: *mut Self, mut buffer: *const c_void, mut length: i32) {\n        (&raw mut (*this).Kind).write(StrawKind::BufferStraw);\n        Buffer::construct_1",
        1)
    text = text.replace(
        "pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut c_void, mut length: i32) {\n        Buffer::construct_1",
        "pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut c_void, mut length: i32) {\n        (&raw mut (*this).Kind).write(PipeKind::BufferPipe);\n        Buffer::construct_1",
        1)

    text = text.replace("    Source = 3,\n}", "    Source = 3,\n    BufferStraw = 4,\n}", 1)
    text = text.replace("    Sink = 2,\n}", "    Sink = 2,\n    BufferPipe = 3,\n}", 1)
    text = text.replace(
        "            StrawKind::Source => crate::source_get(p, source, length),",
        "            StrawKind::Source => crate::source_get(p, source, length),\n"
        "            StrawKind::BufferStraw => BufferStraw::Get(&mut *(p as *mut BufferStraw), source, length),",
        1)
    text = text.replace(
        "            PipeKind::Sink => crate::sink_put(p, source, length),",
        "            PipeKind::Sink => crate::sink_put(p, source, length),\n"
        "            PipeKind::BufferPipe => BufferPipe::Put(&mut *(p as *mut BufferPipe), source, length),",
        1)

    # --- the `fixed` union's little-endian field order --------------------
    # `FIXED.H:221-231` puts `Fraction` before `Whole` on the shipped
    # little-endian build; cpp2rust emitted the `BIG_ENDIAN` order, which makes
    # every fixed value read its fraction as the whole part.
    old_fixed = """pub struct anon_44 {
    pub Whole: u16,
    pub Fraction: u16,
}"""
    new_fixed = """pub struct anon_44 {
    pub Fraction: u16,
    pub Whole: u16,
}"""
    if old_fixed not in text:
        raise SystemExit("patch_ccini: the fixed composite is not the expected shape")
    text = text.replace(old_fixed, new_fixed, 1)

    # --- the CRC engine's unaligned word read -----------------------------
    # `CRCEngine::operator()(void*, int)` reinterprets the remaining bytes as
    # `i32*`; the shipped x86 code tolerates an unaligned read, Rust's debug
    # build does not. Read the word unaligned, then advance the pointer.
    old_crc = """                    ((unsafe { cnc_lrotl_45((*this).CRC, 1) }) + (*longptr.postfix_inc()));"""
    new_crc = """                    ((unsafe { cnc_lrotl_45((*this).CRC, 1) }).wrapping_add(longptr.read_unaligned()));
                longptr = longptr.add(1);"""
    if old_crc not in text:
        raise SystemExit("patch_ccini: the CRC word read is not the expected shape")
    text = text.replace(old_crc, new_crc, 1)

    # --- the ABI boundary -------------------------------------------------
    for old, new in REBINDS:
        text = text.replace(old, new)
    for name in ("Building_From_Name", "Calculate_Digest", "cnc_strtok",
                 "stricmp_", "Owner_From_Name_", "House_Name_"):
        if re.search(name + r"_\d+\(", text):
            raise SystemExit("patch_ccini: a suffixed `%s` survived" % name)

    # --- post-state ------------------------------------------------------
    if "pub SectionList: List_INIClass_INISection_," not in text:
        raise SystemExit("patch_ccini: the base prefix was not flattened")
    if re.search(r"(?<![A-Za-z_])INIClass::\w+\(\s*this,", text):
        raise SystemExit("patch_ccini: an uncast base receiver survived")
    if "pub unsafe fn construct(this: *mut Self)" not in text:
        raise SystemExit("patch_ccini: the constructor was not restored")
    if "List_INIClass_INISection_::construct_list(&raw mut (*this).SectionList)" not in text:
        raise SystemExit("patch_ccini: the base list is not linked")
    for _, new in REBINDS:
        if new not in text:
            raise SystemExit("patch_ccini: `%s` was not rebound" % new)

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
