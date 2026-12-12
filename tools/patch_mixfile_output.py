#!/usr/bin/env python3
"""Apply the closure-specific fixes the `MixFileClass` translation needs.

`MixFileClass` is the MIX archive reader. It is the deepest closure translated
so far: `mixfile.cpp` plus `mixfileglobals.h` / `mixfilestub.h` (the ten symbols
`function.h` supplied and the POSIX file object its FileClass chain is replaced
by), the whole stream layer (`straw.cpp`, `pipe.cpp`, `xstraw.cpp`, `xpipe.cpp`,
`b64straw.cpp`, `b64pipe.cpp`, `base64.cpp`, `blwstraw.cpp`, `blowfish.cpp`,
`rndstraw.cpp`, `random.cpp`, `pkstraw.cpp`, `pk.cpp`, `mp.cpp`, `int.cpp`,
`sha.cpp`, `shastraw.cpp`, `buff.cpp`, `crc.cpp`, `fixed.cpp`) and `listnode.h`
for the archive's own linked list.

`prepare_mixfile.py` gets it as far as compiling C++ (the umbrella/DOS headers
dropped and their ten symbols supplied, the bitfields masked, Win32 `long`
pinned, and the class de-templated so cpp2rust lowers its methods at all). The
translation still needs this pass, in order:

1.  **The base impl's braces.** `patch_pipe_dispatch.py` (the pass that gives
    `Straw` its virtual dispatch again) splices the base impl's method bodies in
    without the impl's own braces, and collapses the last two onto one line.
2.  **The dispatch shims.** Every derived straw in the closure is dispatched on
    through its own `Get`, so each needs the `<D>::Get_shim` entry point.
3.  **The base's data.** cpp2rust flattens `Node<T>`'s *methods* onto the
    derived type but drops the *fields* `GenericNode` contributes -- the LZW trap
    the feasibility note records, and the reason `BufferStraw` lost its chain
    pointers. `NextNode`/`PrevNode` are reinjected at the front of the derived
    struct (the base subobject's place, at offset zero), and `construct`
    initialises them to null the way `GenericNode()` does.
4.  **The list.** `List_MixFileClass_` is an empty struct and the module's static
    `List` an empty instance, so `Add_Tail` writes through a dangling sentinel.
    It becomes the two `GenericNode`s the base carries, linked in place
    (`construct_list`) -- the same move the INI slice makes, and for the same
    reason: a `Default` that linked a *local* hands out links into a dead frame.
5.  **The node prefix.** `Node_MixFileClass_`'s generated impl spells
    `Next`/`Is_Valid` over a prefix; `Prev` and `Unlink` are added beside them.
6.  **The prefix casts.** cpp2rust spells them `.cast_const()` and
    `(&mut x as *mut T)` -- shapes the crate has no helper for. Inside the
    `CRCEngine` impl they mean the engine, not a `GenericNode`, so that impl is
    done first.
7.  **The chain surgery.** `PKStraw` embeds a `BlowStraw` member and chains
    both objects through the base prefix -- the four casts the pk slice has.
8.  **`CryptRandom`.** `externs.h` declares the seeded random straw the
    encrypted header path draws from; the normaliser lowers it to a static it
    never finishes. The access sites are routed at the crate root's cell.
9.  **The digest's const_cast.** `SHAEngine::Result` is a `const` method that
    writes its cached digest through a cast, exactly as the original does; the
    write goes through a `*mut` derived from the `*const` receiver.
10. **The stub's own file I/O.** cpp2rust emits `<stdio.h>`'s calls qualified
    with `libc`, which this crate does not link; they land on the libc shim.

Usage: patch_mixfile_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

STRUCT = "pub struct MixFileClass {"
CONSTRUCT_SIG = "pub unsafe fn construct("
NODE_EMPTY = "pub struct Node_MixFileClass_ {}"
LIST_EMPTY = "pub struct List_MixFileClass_ {}"

LIST_STRUCT = """#[repr(C)]
#[derive(Clone, Copy)]
pub struct List_MixFileClass_ {
    pub FirstNode: GenericNode,
    pub LastNode: GenericNode,
}"""

LIST_CONSTRUCT = """impl List_MixFileClass_ {
    /// The list's two sentinels, linked in place.
    ///
    /// `GenericList()` is a constructor that links them into a closed ring, and
    /// a `Default` that linked a *local* would hand out links into a dead stack
    /// frame -- which is why the shipped module's static `List` is linked here,
    /// once, where it lives.
    pub unsafe fn construct_list(this: *mut Self) {
        std::ptr::write(this, Self {
            FirstNode: GenericNode { NextNode: std::ptr::null_mut(),
                                     PrevNode: std::ptr::null_mut() },
            LastNode: GenericNode { NextNode: std::ptr::null_mut(),
                                    PrevNode: std::ptr::null_mut() },
        });
        GenericNode::Link(&raw mut (*this).FirstNode, &raw mut (*this).LastNode);
    }
}"""

NODE_EXTRA = """    /// `Node<T>::Prev`.
    pub unsafe fn Prev(this: *const Self) -> *mut MixFileClass {
        return (unsafe { GenericNode::Prev((this as *const GenericNode).cast_const()) })
            as *mut MixFileClass;
    }
    /// `GenericNode::Unlink`, as the module's member reaches it.
    pub unsafe fn Unlink(this: *mut Self) {
        (unsafe { GenericNode::Unlink(this as *mut GenericNode) });
    }
}
"""

# The libc calls the stub's file I/O emits, mapped onto the shim. Each is the
# C library's own name, so the mapping is name-for-name.
LIBC_CALLS = (
    "fopen", "fclose", "fseek", "ftell", "fread", "strcasecmp", "isspace",
    "malloc", "free", "strlen", "strcmp", "memcmp", "memcpy", "strcpy",
    "strncmp", "strncpy", "strchr", "strdup", "strncat", "qsort", "toupper",
)

# Every straw segment the closure's chain can dispatch to. `Straw` itself is
# variant 0 and dispatched in the base impl.
DISPATCHED_STRAWS = ("FileStubStraw", "PKStraw", "SHAStraw", "BlowStraw",
                     "RandomStraw")

# The chain surgery `PKStraw` needs: it embeds a `BlowStraw` member and chains
# both objects through the base prefix. The same four `patch_pkstraw_output.py`
# casts, because it is the same translation of the same source.
PK_CHAIN_CASTS = (
    (
        "let _pipe: *mut Straw = &mut (*this).BF;\n"
        "            Straw::Get_From_4(this, _pipe)",
        "let _pipe: *mut Straw =\n"
        "                &mut (*this).BF as *mut BlowStraw as *mut Straw;\n"
        "            Straw::Get_From_4(this as *mut PKStraw as *mut Straw, _pipe)",
    ),
    (
        "self.BF.ChainFrom = (self as *mut PKStraw);",
        "self.BF.ChainFrom = (self as *mut PKStraw as *mut Straw);",
    ),
    (
        "self.ChainTo = (&mut self.BF as *mut BlowStraw);",
        "self.ChainTo = (&mut self.BF as *mut BlowStraw as *mut Straw);",
    ),
    (
        "(*self.BF.ChainTo).ChainFrom = (self as *mut PKStraw);",
        "(*self.BF.ChainTo).ChainFrom = (self as *mut PKStraw as *mut Straw);",
    ),
    # `PKStraw::Get`'s staging buffer is written through a pointer, so it must
    # be `mut`; cpp2rust emits the C++ local as immutable.
    (
        "let cbuffer: [c_char; 256] = [(0 as c_char); 256];",
        "let mut cbuffer: [c_char; 256] = [(0 as c_char); 256];",
    ),
)

def restore_base_impl(text: str) -> str:
    """Put back the braces `patch_pipe_dispatch.py` dropped."""
    text, n = re.subn(r"impl Straw\n(\s*pub unsafe fn Get_From_4)",
                      r"impl Straw {\n\1", text, count=1)
    if n != 1:
        raise SystemExit("patch_mixfile_output: base impl open brace not found")
    text, n = re.subn(r"(return\s*\(\s*0\s*\)\s*;)\s*\n\s*\}\}",
                      r"\1\n    }\n}", text, count=1)
    if n != 1:
        raise SystemExit("patch_mixfile_output: base impl closing braces not split")
    return text


def emit_dispatch_shims(text: str) -> str:
    """The dispatcher's entry into every derived `Get`."""
    emitted = 0
    for name in DISPATCHED_STRAWS:
        shim = (
            "impl %s {\n"
            "    /// The dispatcher's entry into the derived `Get`.\n"
            "    pub unsafe fn Get_shim(this: &mut Self, source: *mut c_void,"
            " length: i32) -> i32 {\n"
            "        %s::Get(this, source, length)\n"
            "    }\n"
            "}\n" % (name, name)
        )
        if shim not in text:
            text = text.rstrip() + "\n" + shim
            emitted += 1
    if emitted != len(DISPATCHED_STRAWS):
        raise SystemExit(
            "patch_mixfile_output: emitted %d of %d dispatch shims"
            % (emitted, len(DISPATCHED_STRAWS)))
    return text


def init_node_links(text: str) -> str:
    """`construct` initialises the links the way `GenericNode()` does."""
    at = text.index(CONSTRUCT_SIG)
    brace = text.index("{", text.index(")", at)) + 1
    init = ("\n        (&raw mut (*this).NextNode).write(std::ptr::null_mut());\n"
            "        (&raw mut (*this).PrevNode).write(std::ptr::null_mut());")
    return text[:brace] + init + text[brace:]


def fix_static_list(text: str) -> str:
    """The module's static `List` is linked in place, not by a moved value.

    The normaliser lowers a C++ static as an `OnceLock` whose initialiser
    *returns* the value, and `GenericList()` is a constructor that links its two
    sentinels to each other -- so linking them inside that initialiser leaves
    the links pointing into the initialiser's own frame, and the copy that is
    then moved into the static carries stale pointers. This is the hazard the
    INI slice documents from the other side (a `Default` that linked a local),
    and the fix is the same shape as the one that slice uses: link the sentinels
    where they actually live, once, before anything walks them. The accessors
    therefore link on their first use instead of trusting the value they were
    handed.
    """
    init = "unsafe fn __static_init_List_14() -> List_14_SyncCell<List_MixFileClass_> {"
    if init not in text:
        raise SystemExit("patch_mixfile_output: the static List initialiser is missing")
    old_init = (
        "    List_14_SyncCell(unsafe {\n"
        "        let mut list: List_MixFileClass_ = std::mem::zeroed();\n"
        "        List_MixFileClass_::construct_list(&raw mut list);\n"
        "        list\n"
        "    })\n")
    new_init = (
        "    // Zeroed: the sentinels are linked in place by the accessor\n"
        "    // below, because a value that was linked here would carry\n"
        "    // pointers into this initialiser's own frame.\n"
        "    List_14_SyncCell(unsafe { std::mem::zeroed() })\n")
    if old_init in text:
        text = text.replace(old_init, new_init, 1)
    elif new_init in text:
        pass
    elif "List_14_SyncCell(unsafe {  <List_MixFileClass_>::default()\n    })" in text:
        # The plain `default()` lowering, from before the two sentinels had a
        # linker to call.
        text = text.replace(
            "List_14_SyncCell(unsafe {  <List_MixFileClass_>::default()\n    })",
            new_init, 1)
    else:
        raise SystemExit("patch_mixfile_output: the static List body is unrecognised")

    # The accessors link on their first use.
    get = ("pub unsafe fn List_14_get() -> &'static List_MixFileClass_ {\n"
           "    &List_14.get_or_init(|| unsafe { __static_init_List_14() }).0\n}")
    if get not in text:
        raise SystemExit("patch_mixfile_output: the List_14_get accessor is missing")
    text = text.replace(
        get,
        "pub unsafe fn List_14_get() -> &'static List_MixFileClass_ {\n"
        "    let cell = List_14.get_or_init(|| unsafe { __static_init_List_14() });\n"
        "    link_static_list();\n"
        "    &cell.0\n}", 1)
    get_mut = ("pub unsafe fn List_14_get_mut() -> &'static mut List_MixFileClass_ {\n"
               "    let cell = List_14.get_or_init(|| unsafe { __static_init_List_14() });\n"
               "    &mut (*(cell as *const List_14_SyncCell<List_MixFileClass_> as *mut"
               " List_14_SyncCell<List_MixFileClass_>)).0\n}")
    if get_mut not in text:
        raise SystemExit("patch_mixfile_output: the List_14_get_mut accessor is missing")
    text = text.replace(
        get_mut,
        "pub unsafe fn List_14_get_mut() -> &'static mut List_MixFileClass_ {\n"
        "    let cell = List_14.get_or_init(|| unsafe { __static_init_List_14() });\n"
        "    link_static_list();\n"
        "    &mut (*(cell as *const List_14_SyncCell<List_MixFileClass_> as *mut"
        " List_14_SyncCell<List_MixFileClass_>)).0\n}", 1)

    helper = '''

/// The module's one static `List`, linked where it lives.
///
/// The sentinels must be linked into the storage the `OnceLock` hands out, not
/// into a value that is afterwards moved there, so this runs exactly once, and
/// only after the initialiser has placed that value: the address is taken
/// straight off the static, with no reference materialised on the way.
fn link_static_list() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| unsafe {
        let cell = &raw const List_14 as *mut List_14_SyncCell<List_MixFileClass_>;
        List_MixFileClass_::construct_list(&raw mut (*cell).0);
    });
}
'''
    text = text.rstrip() + "\n" + helper
    return text


def fix_crc_prefix(text: str) -> str:
    """The CRC engine's own prefix casts, which the lowering spells
    `.cast_const()` over a receiver that is already the engine."""
    at = text.index("impl CRCEngine {")
    end = text.index("\n}\n", text.index("{", at))
    body = text[at:end]
    for method in ("Value", "Buffer_Needs_Data"):
        body = body.replace(
            "CRCEngine::%s((this).cast_const())" % method,
            "CRCEngine::%s(this)" % method)
    for method in ("Value", "Buffer_Needs_Data"):
        if "CRCEngine::%s((this).cast_const())" % method in body:
            raise SystemExit(
                "patch_mixfile_output: %s's prefix cast survived" % method)
    return text[:at] + body + text[end:]


def fix_seek_cast(text: str) -> str:
    """The stub's `Seek` lowering: cpp2rust assumes a 32-bit `off_t` for the
    platform `long`, and the shim's `fseek` takes the 64-bit one.

    The stub has two `fseek` call sites -- `Seek(pos, whence)` positions the
    stream and `Bias(bias)` positions it at the bias -- and both spell their
    offset through `as i64` only to truncate it back to the `i32` cpp2rust
    assumed. Runs after `map_libc`, so the call is already the shim's spelling.
    """
    fixed = 0
    out = text
    for match in list(re.finditer(r"cnc_fseek\(", out)):
        opening = match.end() - 1
        depth = 0
        i = opening
        while i < len(out):
            if out[i] == "(":
                depth += 1
            elif out[i] == ")":
                depth -= 1
                if depth == 0:
                    break
            i += 1
        call = out[opening:i + 1]
        widened = call.replace(" as i64) as i32,", " as i64) as i64,")
        if widened == call:
            raise SystemExit(
                "patch_mixfile_output: a cnc_fseek kept a truncated offset")
        out = out[:opening] + widened + out[i + 1:]
        fixed += 1
    if fixed < 1:
        raise SystemExit("patch_mixfile_output: no cnc_fseek call found")
    if re.search(r"cnc_fseek\([^)]*as i64\) as i32", out):
        raise SystemExit("patch_mixfile_output: a truncated fseek offset survived")
    return out


def wrap_crc_arithmetic(text: str) -> str:
    """The CRC engine accumulates in 32-bit MSVC arithmetic, which wraps.

    The original's `CRC = _lrotl(CRC, 1) + word` overflows its `long` on every
    other word and folds around; in a Rust debug build the same `+` is a panic
    and in release it is a trap in the making. The accumulator and the staging
    union's `Composite` are both spelled plainly by cpp2rust, so both summing
    sites get `wrapping_add` -- the same fix `patch_crc_output.py` applies to the
    crate that carries `CRCEngine` on its own.
    """
    sites = (
        # `Value()`: the staged words folded into the accumulator.
        'return ((unsafe { cnc_lrotl_30((*this).CRC, 1) }) '
        '+ ((*this).StagingBuffer.Composite));',
        # the bulk loop's word-by-word accumulation.
        '((unsafe { cnc_lrotl_30((*this).CRC, 1) }) '
        '+ (*longptr.postfix_inc()));',
    )
    for old in sites:
        new = old.replace(") + (", ").wrapping_add(")
        if old not in text:
            raise SystemExit(
                "patch_mixfile_output: the CRC accumulation %r is missing" % old[:48])
        text = text.replace(old, new, 1)
    if "cnc_lrotl_30((*this).CRC, 1) }) + " in text:
        raise SystemExit("patch_mixfile_output: an unwrapped CRC sum survived")
    return text



def fix_array_frees(text: str) -> str:
    """Every `delete[]` spells the allocation its matching `new[]` made.

    The normaliser lowers a `delete[]` through `malloc_usable_size`, which the
    shim provides -- but it divides the released block's length by
    `size_of::<()>()`, which is zero, so the free aborts in a panic the function
    cannot unwind. The archive's arrays are allocated with known lengths (`new
    char[DataSize]` for the data block, `new SubBlock[Count]` for the index), so
    both are reclaimed as slices of exactly that length: the shape `delete[]`
    has, and the one the `cnc_buff` slice spells its frees with.
    """
    free = re.compile(
        r"(?P<indent>[ \t]*)let mut __p = \(\*this\)\.(?P<field>\w+);\n"
        r"[ \t]*if !__p\.is_null\(\) \{\n"
        r"[ \t]*::std::mem::drop\(Box::from_raw\(::std::slice::from_raw_parts_mut\(\n"
        r"[ \t]*__p,\n"
        r"[ \t]*cnc_malloc_usable_size\(__p as \*mut c_void\)\n"
        r"[ \t]*/ ::std::mem::size_of::<\(\)>\(\),\n"
        r"[ \t]*\)\)\)\n"
        r"[ \t]*\}\n")

    def replace(mo):
        indent = mo.group("indent")
        field = mo.group("field")
        # The index table's length is its entry count, the data block's its
        # byte size; both are the module's own fields.
        length = "DataSize" if field == "Data" else "Count"
        cast = " as *mut c_char" if field == "Data" else ""
        inner = indent + "        "
        body = indent + "    "
        return (
            f"{indent}let mut __p = (*this).{field};\n"
            f"{body}let mut __len = (*this).{length};\n"
            f"{body}if !__p.is_null() {{\n"
            f"{body}    let __len = (if __len < 0 {{ 0 }} else {{ __len }}) as usize;\n"
            f"{body}    ::std::mem::drop(Box::from_raw("
            f"::std::slice::from_raw_parts_mut(\n"
            f"{inner}__p{cast},\n"
            f"{inner}__len,\n"
            f"{inner})))\n"
            f"{body}}}\n")

    # Only the module's own arrays: `Buffer::Reset` has the same lowering over
    # its own length field, and it is not this closure's business.
    impl = text.index("impl MixFileClass {")
    end = text.index("\n}\n", text.index("{", impl))
    body, n = free.subn(replace, text[impl:end])
    if n < 1:
        raise SystemExit("patch_mixfile_output: no `malloc_usable_size` free found")
    text = text[:impl] + body + text[end:]
    if "size_of::<()>()" in text[impl:end]:
        raise SystemExit("patch_mixfile_output: a zero-length free survived")
    return text


def fix_pk_chain(text: str) -> str:
    """The chain surgery `PKStraw` needs, and its staging buffer's `mut`."""
    for old, new in PK_CHAIN_CASTS:
        if old in text:
            text = text.replace(old, new, 1)
    return text


def fix_blowfish_compare(text: str) -> str:
    """`BlowfishEngine`'s tail compares two buffers' addresses, which cpp2rust
    spells one `.cast_const()` too many qualification apart."""
    text, n = re.subn(
        r"if \(\(\(plaintext\)(?:\.cast_const\(\))?\) != \(cyphertext\)\) \{",
        "if ((plaintext as *const c_void) != (cyphertext)) {", text)
    text, m = re.subn(
        r"if \(\(plaintext\) != \(\(cyphertext\)(?:\.cast_const\(\))?\)\) \{",
        "if ((plaintext) != (cyphertext as *const c_void)) {", text)
    if n + m != 2:
        raise SystemExit(
            f"patch_mixfile_output: expected 2 address compares, found {n}+{m}")
    return text


def route_crypt_random(text: str) -> str:
    """`CryptRandom`: the seeded straw the encrypted path draws from."""
    if "CryptRandom_20" in text:
        text = text.replace(
            "std::cell::LazyCell::force_mut(&mut *&raw mut CryptRandom_20)",
            "crate::crypt_random_mut()", 1)
        text = text.replace("LazyCell::force(&*&raw const CryptRandom_20)",
                            "crate::crypt_random()", 1)
        text = text.replace("__static_init_CryptRandom_20()", "()", 1)
    if "CryptRandom_20" in text:
        raise SystemExit("patch_mixfile_output: CryptRandom_20 survived")
    return text


def map_libc(text: str) -> str:
    """The stub's file I/O, onto the libc shim."""
    for name in LIBC_CALLS:
        text = text.replace(f"libc::{name}(", f"cnc_{name}(")
    for name, value in (("EIO", "5"), ("SEEK_CUR", "1 /* SEEK_CUR */"),
                        ("SEEK_SET", "0 /* SEEK_SET */"),
                        ("FILE", "c_void"), ("c_long", "i32")):
        text = text.replace(f"::libc::{name}", value)
        text = text.replace(f"libc::{name}", value)
    if "libc::" in text:
        raise SystemExit("patch_mixfile_output: a libc-qualified name survived")
    return text


def drop_stray_derives(text: str) -> str:
    """A derive attribute can end up above an impl when a splice moves a
    struct; it is not applicable there."""
    lines = text.split("\n")
    cleaned = []
    for i, line in enumerate(lines):
        if line.strip() == "#[derive(Default)]":
            nxt = next((l for l in lines[i + 1:] if l.strip()), "")
            if nxt.startswith("impl "):
                continue
        cleaned.append(line)
    return "\n".join(cleaned)


def publish_api(text: str) -> str:
    """Make the module's own member and its private state reachable.

    cpp2rust leaves every non-virtual method private, and the wrapper (a sibling
    module of `generated`) needs the one member it drives -- `Unlink`, the base's
    relink the destructor calls -- plus the fields the queries read.
    """
    marker = "pub struct MixFileClass {"
    i = text.index(marker)
    j = text.index("\n}", i)
    body = text[i:j]
    published = body.replace("\n    Flags: u8,", "\n    pub Flags: u8,")
    published = published.replace("\n    Count: i32,", "\n    pub Count: i32,")
    published = published.replace("\n    DataSize: i32,", "\n    pub DataSize: i32,")
    published = published.replace("\n    DataStart: i32,", "\n    pub DataStart: i32,")
    published = published.replace(
        "\n    HeaderBuffer: *mut MixFileClass_SubBlock,",
        "\n    pub HeaderBuffer: *mut MixFileClass_SubBlock,")
    published = published.replace("\n    Data: *mut c_void,", "\n    pub Data: *mut c_void,")
    if published == body:
        raise SystemExit("patch_mixfile_output: no MixFileClass field was published")
    text = text[:i] + published + text[j:]
    # The one member the wrapper calls: `Node<MixFileClass>::Unlink()`, the
    # base's relink, reached through the module's own member. It is inside the
    # `impl MixFileClass` block, which is where it must be published -- the
    # generic `unsafe fn Unlink(this: *mut Self)` spelling also occurs on
    # `GenericNode` and on `Node_MixFileClass_`, and those stay private.
    impl = text.index("impl MixFileClass {")
    end = text.index("\n}\n", text.index("{", impl))
    body = text[impl:end]
    member = "\nunsafe fn Unlink(this: *mut Self) {"
    if member not in body:
        raise SystemExit("patch_mixfile_output: the Unlink member is missing")
    body = body.replace(member, "\npub unsafe fn Unlink(this: *mut Self) {", 1)
    return text[:impl] + body + text[end:]


# The segments the dispatcher can be asked for; the rest are embedded members or
# unlisted types whose tag would never be read.
DISPATCH_TARGETS = ("FileStubStraw", "PKStraw", "SHAStraw")


# The segments the dispatcher can be asked for; the rest are embedded members or
# unlisted types whose tag would never be read.
DISPATCH_TARGETS = ("FileStubStraw", "PKStraw", "SHAStraw")


# The segments the dispatcher can be asked for; the rest are embedded members or
# unlisted types whose tag would never be read.
DISPATCH_TARGETS = ("FileStubStraw", "PKStraw", "SHAStraw")


def install_missing_kinds(text: str) -> str:
    """A zero-initialised segment has no dispatch tag, so the dispatcher reads
    the base's own arm and runs the base implementation instead of the segment's
    override.

    `patch_pipe_dispatch.py` writes the tag from each derived type's
    constructor, and when cpp2rust lowered no constructor for a type it emits a
    `set_kind_shim` for the *wrapper* to call instead. Two of the segments in
    this closure have no constructor -- the `SHAStraw` the digest path builds on
    its own stack -- and the object they tag is a local of the generated code
    itself, so the call goes right after the declaration: without it the digest
    is hashed into an engine nothing ever looks at, and the archive fails its
    own digest check.
    """
    for name in DISPATCH_TARGETS:
        marker = "impl %s {" % name
        if marker not in text:
            continue
        start = text.index(marker)
        end = text.index("\n}\n", text.index("{", start))
        body = text[start:end]
        # Only a *constructor* writes the tag: `set_kind_shim` is the escape
        # hatch for a type whose constructor cpp2rust never lowered, and it
        # needs a caller of its own.
        has_construct = re.search(r"fn\s+construct\s*\(", body) is not None
        if has_construct and "StrawKind::%s" % name in body:
            continue
        if not has_construct:
            if "pub unsafe fn set_kind_shim(this: *mut Self)" not in body:
                raise SystemExit(
                    "patch_mixfile_output: %s has neither a constructor to write "
                    "its tag nor a set_kind_shim" % name)
            pattern = re.compile(
                r"(?P<indent>[ \t]*)let mut (?P<var>\w+): " + re.escape(name)
                + r" = std::mem::zeroed\(\);\n")
            text, n = pattern.subn(
                lambda mo, _t=name: (
                    "%(first)s\n%(indent)s%(type)s::set_kind_shim"
                    "(&raw mut %(var)s);\n"
                    % {"first": mo.group(0).rstrip("\n"),
                       "indent": mo.group("indent"), "type": _t,
                       "var": mo.group("var")}), text)
            if n < 1:
                raise SystemExit(
                    "patch_mixfile_output: no zero-initialised %s to tag" % name)
    return text



def init_sha_segments(text: str) -> str:
    """A `SHAStraw`'s engine is constructed by its member's constructor, not by
    the straw's own empty one -- and cpp2rust dropped both.

    `SHAStraw`'s constructor is `{}`, so the only work it does is the embedded
    `SHAEngine`'s, which loads SHA-1's five initial accumulator vectors. cpp2rust
    lowers the class with no constructor at all, so the closure's `let mut sha:
    SHAStraw = std::mem::zeroed()` leaves the accumulator at zero and the digest
    it produces is not SHA-1 of anything. Each such segment is initialised
    through the engine's own `Init` -- the placement-new `sha.h` spells, which
    `patch_sha_output.py` already restored as a field-wise construction.
    """
    pattern = re.compile(
        r"(?P<indent>[ \t]*)let mut (?P<var>\w+): SHAStraw = std::mem::zeroed\(\);\n")
    text, n = pattern.subn(
        lambda mo: (mo.group(0).rstrip("\n")
                    + "\n%(indent)sSHAStraw::init_shim(&raw mut %(var)s);\n"
                    % {"indent": mo.group("indent"), "var": mo.group("var")}), text)
    if n < 1:
        raise SystemExit("patch_mixfile_output: no zero-initialised SHAStraw found")
    shim = '''
impl SHAStraw {
    /// `SHAStraw()`: the embedded engine's construction, which is the only work
    /// the straw's own (empty) constructor does.
    pub unsafe fn init_shim(this: *mut Self) {
        SHAEngine::Init(&raw mut (*this).SHA);
    }
}
'''
    if "fn init_shim" not in text:
        text = text.rstrip() + "\n" + shim
    return text



def dispatch_base_receives(text: str) -> str:
    """A `*mut Straw` receiver is a virtual call, not a static one.

    cpp2rust lowers `straw->Get(...)` as `(*straw).Get(...)`, and the pointee
    type being `Straw` makes that the *base* implementation -- which forwards
    through `ChainTo` and reads nothing. The original's call dispatches on the
    object standing behind the pointer: the module's own `FileStubStraw`, the
    `SHAStraw` it chains in, and the `RandomStraw` the long-precision engine
    draws from. Every such call in this closure goes through the dispatcher
    instead, which is the same move `patch_ini_output.py` makes for the reader's
    own straw argument.

    `Get_From` is virtual too, but the base's own relink is what every segment
    inherits and what the other translated straw closures leave in place, so it
    keeps its static spelling here.
    """
    text, n = re.subn(r"\(\*(\w+)\)\.Get\(", r"straw_dispatch_Get(\1, ", text)
    if n < 1:
        raise SystemExit(
            "patch_mixfile_output: no base-pointer Get receiver to dispatch")
    # What is left must be base-prefix *field* access, not a method call.
    for left in re.findall(r"\(\*(\w+)\)\.Get\(", text):
        raise SystemExit(
            f"patch_mixfile_output: a base-pointer Get survived on {left}")
    return text


def pack_file_header(text: str) -> str:
    """`FileHeader` is 6 bytes wide, which is the width the header parse needs.

    The constructor reads the legacy header as a 4-byte prefix plus "the rest of
    `FileHeader`", so the split lands on the real bytes only if `size` sits at
    offset 2 -- which `#[repr(C)]` does not give it on this host (the `i32`
    aligns to 4, making the struct 8). The pre-pass pins the C++ side with
    `#pragma pack(1)`; this is the same pin for the translation, and without it
    both sides read the size out of the padding and report a nonsense data size
    for every archive in the game's own install.
    """
    marker = "struct MixFileClass_FileHeader {"
    if marker not in text:
        raise SystemExit("patch_mixfile_output: FileHeader is missing")
    at = text.index(marker)
    # the `#[repr(C)]` line is the attribute line the struct declaration follows,
    # with the derives in between, so walk back over the attribute list.
    attrs = text[:at].split("\n")[-4:]
    if not any("repr(C)" in a for a in attrs):
        raise SystemExit("patch_mixfile_output: FileHeader's repr is missing")
    text, n = re.subn(r"#\[repr\(C\)\]\n#\[derive\(Copy, Clone, Default\)\]\nstruct MixFileClass_FileHeader \{",
                      "#[repr(C, packed)]\n#[derive(Copy, Clone, Default)]\nstruct MixFileClass_FileHeader {",
                      text, count=1)
    if n != 1:
        raise SystemExit("patch_mixfile_output: FileHeader was not packed")
    return text


def make_nodes_copyable(text: str) -> str:
    """`GenericNode` is a pair of raw pointers, so it is trivially copyable --
    which is what C++'s implicit copy constructor gives it, and what the
    module-level `List` static's read at init needs: the normaliser emits
    `*X_get();` for every lowered static, which is a move out of a shared
    reference for any type that is not `Copy`."""
    marker = "#[repr(C)]\n\npub struct GenericNode {"
    if marker not in text:
        raise SystemExit("patch_mixfile_output: GenericNode is missing")
    text = text.replace(
        marker,
        "#[repr(C)]\n#[derive(Clone, Copy)]\npub struct GenericNode {", 1)
    if "#[derive(Clone, Copy)]\npub struct GenericNode {" not in text:
        raise SystemExit("patch_mixfile_output: GenericNode is not Copy")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if STRUCT not in text:
        raise SystemExit("patch_mixfile_output: the MixFileClass struct is missing")
    if NODE_EMPTY not in text:
        raise SystemExit("patch_mixfile_output: the empty Node base is missing")
    if LIST_EMPTY not in text:
        raise SystemExit("patch_mixfile_output: the empty List is missing")

    # 1. the braces the dispatch splice dropped.
    text = restore_base_impl(text)

    # 2. the dispatcher's entry points.
    text = emit_dispatch_shims(text)

    # 3/4/5. the base's links, the node prefix, and the list's sentinels.
    # NextNode/PrevNode hoisted by normalize --hierarchy (explicit GenericNode
    # pair); publish them as the old reinjection did (lib.rs reads them).
    for _field in ("NextNode", "PrevNode"):
        text, _n = re.subn(
            r"(pub struct MixFileClass \{[^}]*?\n\s*)%s:" % _field,
            r"\1pub %s:" % _field, text, count=1, flags=re.S)
        if _n != 1:
            raise SystemExit(
                "patch_mixfile_output: MixFileClass.%s not hoisted exactly once" % _field)
    node_impl_at = text.index("impl Node_MixFileClass_ {")
    node_end = text.index("\n}\n", text.index("{", node_impl_at))
    text = text[:node_end] + "\n" + NODE_EXTRA + text[node_end + 3:]
    list_at = text.index(LIST_EMPTY)
    start = text.rfind("#[", 0, list_at)
    end = text.index("\n", list_at) + 1
    text = text[:start] + LIST_STRUCT + "\n" + text[end:]
    first_at = text.index("impl List_MixFileClass_ {")
    text = text[:first_at] + LIST_CONSTRUCT + "\n" + text[first_at:]

    # `construct` initialises the links.
    text = init_node_links(text)

    # The module's static `List` is linked in place.
    text = fix_static_list(text)

    # 6. the prefix casts. The `CRCEngine` impl's own come first: the lowering
    #    spells them `.cast_const()` over a receiver that is already the
    #    engine, and the generic rewrite below would turn them into node
    #    prefix casts.
    text = fix_crc_prefix(text)

    # 7. the chain surgery.
    text = fix_pk_chain(text)
    text = wrap_crc_arithmetic(text)
    text = fix_array_frees(text)

    # 8. `CryptRandom`.
    text = route_crypt_random(text)

    # The stdio and intrinsic calls the stub and the CRC engine emit, mapped
    # onto the crate's own spelling: the shim's `cnc_fread` for the read, and
    # `_lrotl_31` for the MSVC rotate the CRC engine uses.
    text = text.replace("fread_unsafe(", "cnc_fread(")
    text = text.replace("_lrotl_31(", "cnc_lrotl32(")
    if "fread_unsafe" in text or "_lrotl_31" in text:
        raise SystemExit("patch_mixfile_output: an unresolved intrinsic survived")
    tail = """
/// `_lrotl`, the MSVC intrinsic the CRC engine uses: a 32-bit left rotate.
fn cnc_lrotl32(value: u64, shift: i32) -> u64 {
    let value = value as u32;
    ((value << shift) | (value >> (32 - shift))) as u64
}
"""
    text = text.rstrip() + "\n" + tail

    # `cpp2rust_exit` is the cpp2rust runtime's `exit`; the crate has no
    # runtime, so it is the process exit.
    text = text.replace("cpp2rust_exit(code);", "std::process::exit(code);")
    if "cpp2rust_exit" in text:
        raise SystemExit("patch_mixfile_output: cpp2rust_exit survived")

    # 10. the stub's file I/O, onto the libc shim.
    text = map_libc(text)
    # `_makepath`'s `strncat`: the normaliser keeps the C library's own numbered
    # wrapper for a call the shim has to spell `cnc_`.
    text = text.replace("strncat_37(", "cnc_strncat(")
    if "strncat_37" in text:
        raise SystemExit("patch_mixfile_output: strncat_37 survived")
    text = fix_seek_cast(text)
    text = fix_blowfish_compare(text)

    # A derive attribute can end up above an impl when a splice moves a
    # struct; it is not applicable there.
    text = drop_stray_derives(text)

    # Assertions: what this patch exists for has to be present afterwards.
    for required in ("pub NextNode: *mut GenericNode,",
                     "pub PrevNode: *mut GenericNode,",
                     "pub unsafe fn construct_list",
                     "pub FirstNode: GenericNode,",
                     "pub unsafe fn Prev(this: *const Self) -> *mut MixFileClass",
                     "pub unsafe fn Unlink(this: *mut Self)"):
        if required not in text:
            raise SystemExit(f"patch_mixfile_output: {required!r} missing afterwards")
    if "pub struct Node_MixFileClass_ {}" not in text:
        raise SystemExit("patch_mixfile_output: the node marker is missing")
    if "LazyCell" in text.replace("/// ", ""):
        # the doc comments name the lowering they replaced; code must not
        code = "\n".join(l for l in text.split("\n")
                         if not l.lstrip().startswith("///"))
        if "LazyCell" in code:
            raise SystemExit("patch_mixfile_output: a LazyCell survived in code")

    # The prefix casts. `List<T>`'s prefix is a `GenericList` and `Node<T>`'s a
    # `GenericNode`, and the typed straw families derive from `Straw` -- so each
    # prefix pointer is cast to the base the receiver wants. cpp2rust spells them
    # `.cast_const()`, which the crate has no helper for; `List<T>::First`, whose
    # prefix is the list rather than the node, is aligned first.
    text, n1 = re.subn(r"GenericList::First\(this as \*const GenericNode\)",
                       "GenericList::First(this as *const GenericList)", text)
    text, n2 = re.subn(r"GenericList::First\(\(this\)\.cast_const\(\)\)",
                       "GenericList::First(this as *const GenericList)", text)
    if n1 + n2 != 1:
        raise SystemExit(
            f"patch_mixfile_output: List::First's prefix cast not fixed ({n1}+{n2})")
    text = text.replace("(this as *const GenericNode).cast_const()",
                        "this as *const GenericNode")
    text = text.replace("(this as *mut GenericNode).cast::<GenericNode>()",
                        "this as *mut GenericNode")
    text = text.replace("(this).cast_const()", "this as *const GenericNode")
    if "GenericList::First(this as *const GenericNode)" in text:
        raise SystemExit("patch_mixfile_output: List::First's prefix cast not fixed")
    # The base's own methods spell their receiver's prefix as a
    # `.cast_const()` -- a raw-pointer cast the crate has no helper for. The
    # receiver is always the node prefix (`*mut GenericNode`), so the call is
    # one cast, and the calls are matched with the receiver included.
    text = re.sub(r"([A-Za-z_][\w.]*)\s*\.cast_const\(\)",
                  r"(\1 as *const GenericNode)", text)
    text = text.replace(").cast_const()),", ")),")
    text = text.replace(".cast_const()", "")
    if ".cast_const" in text:
        raise SystemExit("patch_mixfile_output: a cast_const call survived")
    # The straw families' prefixes are their base, so a prefix cast in an
    # argument position is one; and the derived types' prefixes are the node or
    # the list, so those casts are spelled the way the receiver wants.
    text = re.sub(r"(\(&mut (\w+) as \*mut (FileStubStraw|\w+Straw|PKStraw)\))(?=[);,])",
                  r"(\1 as *mut Straw)", text)
    # The sha closure's own casts: `SHAEngine::Process_Block` takes the engine,
    # so the receiver the lowering spells as a node prefix is the engine -- and
    # `SHAStraw::Result` reaches the engine's `Result` through a `&raw const`,
    # which is now a `*mut Self` receiver (patch_sha_output.py). The header is
    # pinned, so the digest's words are 32-bit and need no widening.
    text, nproc = re.subn(
        r"SHAEngine::Process_Block\(\s*this as \*const GenericNode\s*(,|\s*\))",
        "SHAEngine::Process_Block(this as *const SHAEngine\\1", text)
    if nproc < 1:
        raise SystemExit(
            "patch_mixfile_output: SHAEngine::Process_Block's prefix cast not fixed")
    text, nres = re.subn(
        r"SHAEngine::Result\(&raw const \(\*this\)\.SHA, result\)",
        "SHAEngine::Result(&raw const (*this).SHA as *mut SHAEngine, result)", text)
    if nres < 1:
        raise SystemExit(
            "patch_mixfile_output: SHAStraw::Result's engine call not fixed")
    # `Add_Tail` takes a `*mut GenericNode` on a `*mut GenericList`, and the
    # module hands it the derived pointer as the receiver. Both prefixes are at
    # offset zero, so both are one cast.
    text = text.replace(
        "GenericList::Add_Tail(\n                &raw mut (*List_14_get_mut()),\n                this,\n            )",
        "GenericList::Add_Tail(\n                &raw mut (*List_14_get_mut()) as *mut GenericList,\n                this as *mut GenericNode,\n            )")
    if "GenericList::Add_Tail(\n                &raw mut (*List_14_get_mut()),\n                this,\n            )" in text:
        raise SystemExit("patch_mixfile_output: Add_Tail's node argument not cast")
    text = text.replace("GenericNode::Unlink(this)",
                        "GenericNode::Unlink(this as *mut GenericNode)")
    # The node prefix's methods take the node prefix, so the module's `ptr`
    # (a `*mut MixFileClass`) is cast at the call.
    for method in ("Is_Valid", "Next"):
        text = text.replace(
            f"Node_MixFileClass_::{method}(&raw const (*ptr))",
            f"Node_MixFileClass_::{method}(&raw const (*(ptr as *const Node_MixFileClass_)))")
    # The typed straws' prefixes are their base, in the argument position too.
    text = re.sub(r"(&mut (\w+) as \*mut (\w+))\)(?=[);,])",
                  r"(\1 as *mut Straw)", text)
    text = text.replace("&raw mut (*(fstraw as *mut Straw))", "fstraw as *mut Straw")
    text = text.replace("Straw::Get_From_4(&raw mut sha, &mut fstraw)",
                        "Straw::Get_From_4((&raw mut sha).cast::<Straw>(), (&raw mut fstraw).cast::<Straw>())")
    text = text.replace("(&mut sha as *mut SHAStraw) as *mut Straw",
                        "(&mut sha as *mut SHAStraw).cast::<Straw>()")

    text = publish_api(text)
    text = make_nodes_copyable(text)
    text = dispatch_base_receives(text)
    text = install_missing_kinds(text)
    text = init_sha_segments(text)
    text = pack_file_header(text)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit(f"patch_mixfile_output: braces unbalanced by {depth}")
    dest.write_text(text)
    print(f"patch_mixfile_output: {len(text)} bytes written to {dest}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())