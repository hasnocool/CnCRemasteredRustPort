#!/usr/bin/env python3
"""Apply the closure-specific fixes the PKStraw translation needs.

The `pk` closure (pkstraw.cpp, pk.cpp, mp.cpp, blowfish.cpp, sha.cpp,
rndstraw.cpp, blwstraw.cpp, random.cpp, straw.cpp) is the largest one
translated so far, and it surfaces four gaps that the generic passes cannot
see:

1. **The base impl's braces.** `patch_pipe_dispatch.py` splices `Straw`'s
   method bodies into the derived impl without the impl's own braces, and
   leaves the last two collapsed onto one line. Restore both.

2. **The dispatcher's entry point.** `Kind::PKStraw` dispatches into
   `PKStraw::Get_shim`, which no C++ declaration corresponds to; emit it.

3. **`Int::Error`.** `int.h` declares `static int Error;` and assigns to it
   from inline methods, but no translation unit in the project defines it.
   cpp2rust lowers every reference to a `LazyCell` and emits no definition,
   so the generated file refers to a name that does not exist. Declare the
   lowered static and route the one assignment through it.

4. **The chain surgery.** `PKStraw` embeds a `BlowStraw` member and chains
   both objects through the base prefix. cpp2rust emits those stores as
   `&mut member as *mut BlowStraw`, which cannot be assigned to the base's
   `*mut Straw` pointer; both need the base-prefix cast the C++ implicit
   conversion provides.

Usage: patch_pkstraw_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

IMPL_STRAW_OPEN = re.compile(r"impl Straw \n(\s*pub unsafe fn Get_From_4)")


def restore_base_impl(text: str) -> str:
    """Put back the braces `patch_pipe_dispatch.py` dropped."""
    text, n = IMPL_STRAW_OPEN.subn("impl Straw {\n\\1", text, count=1)
    if n != 1:
        raise SystemExit("patch_pkstraw_output: base impl open brace not found")
    old = "return (0);\n    }}"
    if old not in text:
        raise SystemExit("patch_pkstraw_output: base impl closing braces not found")
    text = text.replace(old, "return (0);\n    }\n}", 1)
    return text


def emit_shims(text: str) -> str:
    """The dispatcher's derived-side entry point, and the cast the base needs."""
    shim = """
impl PKStraw {
    /// The dispatcher's entry into the derived `Get`.
    pub unsafe fn Get_shim(this: &mut Self, source: *mut c_void, length: i32) -> i32 {
        PKStraw::Get(this, source, length)
    }
}
"""
    if "fn Get_shim" not in text:
        text = text.rstrip() + "\n" + shim
    # The embedded blowfish member's own dispatch tag: the constructor writes
    # it so the base-prefix call in `PKStraw::Get` reaches the right segment.
    old_init = "(&raw mut (*this).Control).write(control);"
    if "StrawKind::BlowStraw" not in text:
        raise SystemExit("patch_pkstraw_output: dispatch arm missing")
    tagged = 0
    while old_init in text:
        text = text.replace(
            old_init,
            old_init + "\n        (&raw mut (*this).Kind).write(StrawKind::BlowStraw);",
            1,
        )
        tagged += 1
        # `BlowStraw::construct` is the only one that writes `Control` without
        # already having a `Kind` write next to it.
        if "(&raw mut (*this).Kind).write(StrawKind::BlowStraw);" in text:
            break
    if tagged == 0:
        raise SystemExit("patch_pkstraw_output: BlowStraw construct not found")

    # `BlowStraw::Key` leaks the engine (`Box::leak`), exactly as the original
    # `new BlowfishEngine` does, so the destructor must reclaim it.
    destroy = """
impl PKStraw {
    /// `~PKStraw`: frees the blowfish engine the first `Key` call allocated.
    pub unsafe fn destroy_shim(this: &mut Self) {
        if !(this.BF.BF).is_null() {
            drop(Box::from_raw(this.BF.BF));
            this.BF.BF = std::ptr::null_mut();
        }
    }
}
"""
    if "fn destroy_shim" not in text:
        text = text.rstrip() + "\n" + destroy
    # The wrapper reads the seed buffer back; emit the accessor for the
    # private `Random` field the way the normalizer does elsewhere.
    if "fn random_access" not in text:
        access = """
impl RandomStraw {
    /// Borrow the shuffled seed buffer, which is what `Get` serves.
    pub unsafe fn random_access(this: *const Self) -> *const std::ffi::c_char {
        (*this).Random.as_ptr().cast::<std::ffi::c_char>()
    }
}
"""
        text = text.rstrip() + "\n" + access
    casts = [
        # `PKStraw::construct`'s chain surgery.
        (
            "let _pipe: *mut Straw = &mut (*this).BF;\n            Straw::Get_From_4(this, _pipe)",
            "let _pipe: *mut Straw =\n                &mut (*this).BF as *mut BlowStraw as *mut Straw;\n"
            "            Straw::Get_From_4(this as *mut PKStraw as *mut Straw, _pipe)",
        ),
        # `Get_From_2`'s: the embedded BlowStraw chains in both directions.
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
        # `Get`'s staging buffer is written through a pointer, so it must be
        # `mut`; cpp2rust emits the C++ local as immutable.
        (
            "let cbuffer: [c_char; 256] = [(0 as c_char); 256];",
            "let mut cbuffer: [c_char; 256] = [(0 as c_char); 256];",
        ),
    ]
    for old, new in casts:
        if old in text:
            text = text.replace(old, new, 1)
    return text


def publish_api(text: str) -> str:
    """Make the crate's API methods reachable from the wrapper module.

    cpp2rust leaves every non-virtual method private, so the wrapper (a sibling
    module of `generated`) cannot call them. Only the classes the wrapper
    drives are published: `PKStraw`, `RandomStraw` and `BlowStraw`.
    """
    for name in ("PKStraw", "RandomStraw", "BlowStraw"):
        marker = "impl %s {" % name
        i = text.find(marker)
        if i < 0:
            raise SystemExit("patch_pkstraw_output: impl %s not found" % name)
        depth = 0
        j = i + len(marker) - 1
        end = None
        while j < len(text):
            c = text[j]
            if c == "{":
                depth += 1
            elif c == "}":
                depth -= 1
                if depth == 0:
                    end = j
                    break
            j += 1
        assert end is not None, "impl %s is unbalanced" % name
        body = text[i:end]
        body = re.sub(r"\n(\s*)unsafe fn ", "\n\\1pub unsafe fn ", body)
        body = re.sub(r"\n(\s*)fn ", "\n\\1pub fn ", body)
        text = text[:i] + body + text[end:]
    return text


# The base prefix every segment must share, in the same field order, because
# the dispatcher reads `Kind` through a `*mut Straw` prefix cast. The normalizer
# emits `Straw` with the `Source` field ahead of `Kind`, so `Kind` sits at
# offset 24; any segment whose own `Kind` sits at a different offset is
# dispatched on whatever field happens to be there.
BASE_PREFIX = """    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,

    /// A source straw's buffer state; null for every other segment.
    pub Source: *mut c_void,
    /// Dispatch tag (base prefix): which implementation actually backs this segment.
    pub Kind: StrawKind,
"""

# Where each flattened derived struct's own fields start.
DERIVED_ANCHORS = {
    "BlowStraw": "    BF: *mut BlowfishEngine,",
    "PKStraw": "    IsGettingKey: bool,",
    "RandomStraw": "    SeedBits: i32,",
}


def align_base_prefix(text: str) -> str:
    """Give every segment the same `Straw` prefix, field for field.

    cpp2rust flattens the base into each derived struct, and the normalizer's
    dispatch patch adds `Kind` to `Straw` only. Without this, the dispatcher's
    `(*p).Kind` reads a different offset in every segment type: in the closure
    as translated, `Straw`'s `Kind` is at offset 24 (behind the `Source` field)
    while `BlowStraw`'s is at 16, so dispatch on an embedded `BlowStraw` reads
    the low bytes of its engine pointer as a discriminant.
    """
    for name, anchor in DERIVED_ANCHORS.items():
        marker = "pub struct %s {" % name
        i = text.find(marker)
        if i < 0:
            raise SystemExit("patch_pkstraw_output: struct %s not found" % name)
        j = text.find(anchor, i)
        if j < 0 or text.find("\n}", i) < j:
            raise SystemExit("patch_pkstraw_output: %s derived anchor not found" % name)
        text = text[: i + len(marker)] + "\n" + BASE_PREFIX + text[j:]
    # `Straw` itself: replace the whole body with the canonical prefix.
    i = text.find("pub struct Straw {")
    if i < 0:
        raise SystemExit("patch_pkstraw_output: Straw not found")
    j = text.find("\n}", i)
    if j < 0:
        raise SystemExit("patch_pkstraw_output: Straw has no closing brace")
    text = text[: i + len("pub struct Straw {")] + "\n" + BASE_PREFIX + text[j:]
    # Every segment must now agree on where `Kind` lives.
    for name in ("Straw",) + tuple(DERIVED_ANCHORS):
        marker = "pub struct %s {" % name
        i = text.find(marker)
        j = text.find("\n}", i)
        if "pub Kind: StrawKind," not in text[i:j]:
            raise SystemExit("patch_pkstraw_output: %s lost its Kind tag" % name)
    return text


def add_source_segment(text: str) -> str:
    """Add the `Source` stub segment the chain dispatch routes to, and the
    dispatch tag the embedded `BlowStraw` is missing.

    Two of the closure's segments need tags the translation did not give them:

    * The closure supplies no straw that *produces* data -- `PKStraw` is a
      filter -- so without a `Source` segment the whole chain is
      unobservable. It is ordinary API, not migrated code: a `Straw` whose
      `Kind` is `Source` and whose `Source` field points at the buffer to
      serve.
    * `PKStraw` embeds a `BlowStraw` member and, after the key exchange, hands
      the payload to it with the original's explicit base-class call
      (`Straw::Get(source, length)`), which dispatches on the *next* segment's
      tag. `align_base_prefix` gives that member the tag, and this function
      adds the dispatcher arm that serves it.
    """
    old_field = """pub struct Straw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,
"""
    if "pub Source: *mut c_void" not in text:
        if old_field not in text:
            raise SystemExit("patch_pkstraw_output: Straw fields not found")
        text = text.replace(
            old_field,
            old_field + "\n    /// A source straw's buffer state; null for every other segment.\n"
            "    pub Source: *mut c_void,\n",
            1,
        )
    arm = "StrawKind::PKStraw => PKStraw::Get_shim(&mut *(p as *mut PKStraw), source, length),"
    if "StrawKind::Source" not in text:
        if arm not in text:
            raise SystemExit("patch_pkstraw_output: dispatch arm not found")
        variant = re.search(r"(pub enum StrawKind \{[^}]*?PKStraw = 1,)(\s*\})", text)
        if variant is None:
            raise SystemExit("patch_pkstraw_output: StrawKind variant anchor not found")
        text = text.replace(
            variant.group(0),
            variant.group(1) + "\n    Source = 2,\n    BlowStraw = 3,"
            + variant.group(2),
            1,
        )
        text = text.replace(
            arm,
            arm + "\n            StrawKind::Source => crate::source_get(p, source, length),"
            "\n            StrawKind::BlowStraw => BlowStraw::Get(&mut *(p as *mut BlowStraw),"
            " source, length),",
            1,
        )
    # The embedded blowfish member's tag and prefix are `align_base_prefix`'s
    # job; here only the dispatcher arm that serves it.
    return text


def fix_overlapping_memmove(text: str) -> str:
    """`BlowStraw::Get`'s partial-block shuffle must move, not copy.

    The original's `memmove(&Buffer[sizeof(Buffer)-incount], Buffer, incount)`
    deliberately overlaps: it slides a partial block to the end of the staging
    buffer. cpp2rust lowers that `memmove` to `copy_nonoverlapping`, which is
    undefined behaviour when the ranges overlap -- the debug build's precondition
    check aborts, and a release build is free to miscompile it. That is the whole
    reason `memmove` exists in C.

    The statement is recognised by its cpp2rust lowering: the destination is
    `&Buffer[len - incount]`, the source is `Buffer`, and the count is `incount`.
    """
    old = (
        "let mut __tmp_3 = { (self.Buffer.as_mut_ptr() as *const c_void) };\n"
        "                    let mut __tmp_4 = { (incount as usize) };\n"
        "                    if __tmp_4 != 0 {\n"
        "                        ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, __tmp_4)\n"
        "                    }"
    )
    new = (
        "let mut __tmp_3 = { (self.Buffer.as_mut_ptr() as *const c_void) };\n"
        "                    let mut __tmp_4 = { (incount as usize) };\n"
        "                    if __tmp_4 != 0 {\n"
        "                        ::std::ptr::copy(__tmp_3, __tmp_2, __tmp_4)\n"
        "                    }"
    )
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            f"patch_pkstraw_output: expected 1 overlapping memmove, found {count}")
    text = text.replace(old, new, 1)
    return text


def fix_error_static(text: str) -> str:
    """Declare the static `int.h` never defines and route the assignment."""
    if "Error_9" not in text:
        return text
    if "pub static Error_9:" not in text:
        decl = "pub static Error_9: std::sync::OnceLock<i32> = std::sync::OnceLock::new();\n"
        i = text.find("impl Int_64_ {")
        if i < 0:
            raise SystemExit("patch_pkstraw_output: Int_64_ impl not found")
        text = text[:i] + decl + text[i:]
    old = "(*std::cell::LazyCell::force_mut(&mut *&raw mut Error_9)) = (unsafe {"
    if old in text:
        new = (
            "{\n"
            "        let _e = Error_9.get_or_init(|| 0_i32);\n"
            "        unsafe { *(&raw const *_e as *mut i32) = (unsafe {"
        )
        text = text.replace(old, new, 1)
        tail = "                64,\n            )\n        });\n        return result;"
        fixed = "                64,\n            ) } );\n        }\n    }\n        return result;"
        if tail not in text:
            raise SystemExit("patch_pkstraw_output: exponent-mod tail not found")
        text = text.replace(tail, fixed, 1)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    text = fix_error_static(text)
    text = fix_overlapping_memmove(text)
    text = add_source_segment(text)
    text = align_base_prefix(text)
    text = restore_base_impl(text)
    text = emit_shims(text)
    text = publish_api(text)
    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit(f"patch_pkstraw_output: braces unbalanced by {depth}")
    if "Get_shim" not in text:
        raise SystemExit("patch_pkstraw_output: dispatcher shim lost")
    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())