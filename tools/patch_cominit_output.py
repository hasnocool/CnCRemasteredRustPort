#!/usr/bin/env python3
"""Apply the closure-specific fixes the `ComInit` translation needs.

`REDALERT/COMINIT.CPP` is nine live lines: an empty class, a constructor whose
whole body is `OleInitialize(NULL)`, a destructor whose whole body is
`OleUninitialize()`, and the file-scope instance that makes both run at load and
unload. `tools/prepare_cominit.py` gets it as far as compiling C++ by routing
`<objbase.h>` at `cominitstub.h`, which spells the four SDK names the live code
reaches -- `HRESULT`, `OleInitialize`, `OleUninitialize`, `NULL` -- and defines
the two functions so both paths can be observed.

What the translation still needs:

1. **The two calls, restored.** Measured, cpp2rust's unsafe model maps the
   shipped `~ComInit()` body to `DestructibleUnsafe::destroy`, and the
   normaliser strips `DestructibleUnsafe::destroy(...)` calls -- the convention
   for `delete p`, which for this unit is the destructor *itself*. Likewise it
   maps the constructor to `DefaultConstructibleUnsafe::default_constructor`,
   which drops the ctor bodies with the trait's impls. So the shipped bodies are
   supplied here, statement for statement, as ordinary members: `construct`
   calls `OleInitialize(NULL)` and `destroy` calls `OleUninitialize()`. The
   `HRESULT` result is ignored at the one call site (`(void)` cast in the
   extraction) -- the shipped program never examines it.
2. **`HRESULT` narrowed to the shipped width.** `objbase.h` includes
   `winerror.h`, which spells `typedef long HRESULT;`, and on the game's Windows
   target `long` is **32 bits**; this host's `long` is 64 and cpp2rust spells the
   typedef `i64`. The value is never read, but the width is the shipped one and
   is pinned here.
3. **The file-scope instance.** cpp2rust lowers `Global_COM_Initializer` to a
   `LazyCell` whose initialiser constructs it, while the normaliser keeps the
   value in a `OnceLock` but has already lost the constructor body it would have
   run. The constructor is called from the initialiser here, so the C++ rule --
   the object is constructed exactly once, before any use -- holds and the
   destructor path is reached through the explicit `destroy`.
4. **The stub's symbols, routed.** The stub's counting entry points are C
   symbols (`ole_initialize`/`ole_uninitialize`); they are declared here, and
   the harness defines them, so the two paths can be told apart from Rust's
   `cnc_cominit_*` entry points and counted on each side.

Usage: patch_cominit_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The file-scope instance, matched by name rather than by cpp2rust's numeric
# suffix: measured, that suffix moved from `_2` to `_4` when the stub grew a
# second TU (the suffix is a translation-local counter, not a property of the
# source).
STATIC_RE = re.compile(r"Global_COM_Initializer_\d+")

MEMBERS = (
    """
impl ComInit {
    /// `ComInit::ComInit` -- the shipped constructor, which calls
    /// `OleInitialize(NULL)` and ignores the `HRESULT`, exactly as the shipped
    /// body does. The file-scope instance below is what calls it, once.
    pub unsafe fn construct() -> ComInit {
        let hres: HRESULT = ole_initialize(std::ptr::null_mut());
        let _ = hres;
        ComInit {}
    }

    /// `ComInit::~ComInit` -- the shipped destructor, which calls
    /// `OleUninitialize()`.
    pub unsafe fn destroy(&mut self) {
        ole_uninitialize();
    }
}
""",
)

DECLS = (
    """
/// The closure's two entry points, as `cominitstub.h` defines them.
///
/// The stub counts each call (`s_ole_initialize_calls`, `s_ole_uninitialize_calls`)
/// so the harness can prove the constructor and destructor paths reached them;
/// the C++ side calls the same two symbols.
unsafe extern "C" {
    #[link_name = "OleInitialize"]
    fn ole_initialize(pv_reserved: *mut c_void) -> i32;
    #[link_name = "OleUninitialize"]
    fn ole_uninitialize();
}

use std::ffi::c_void;
"""
)


def assert_members(text: str) -> None:
    """The class, its two members and the file-scope instance, all present."""
    if "pub struct ComInit {}" not in text:
        raise SystemExit("patch_cominit_output: the `ComInit` class is missing")
    match = STATIC_RE.search(text)
    if match is None:
        raise SystemExit(
            "patch_cominit_output: the file-scope `Global_COM_Initializer` is "
            "missing")
    if not re.search(r"pub static %s\s*:" % match.group(0), text):
        raise SystemExit(
            "patch_cominit_output: the file-scope `Global_COM_Initializer` is "
            "missing")
    if not re.search(r"unsafe fn __static_init_%s\(\)" % match.group(0), text):
        raise SystemExit(
            "patch_cominit_output: the instance's initialiser is missing")


def restore_members(text: str) -> str:
    """Put the shipped constructor and destructor back.

    The normaliser strips `DestructibleUnsafe::destroy(...)` -- the `delete p`
    convention -- and for this unit the destructor *is* that call; likewise it
    drops the ctor bodies with the runtime impls. Both are supplied here, and
    the assertions below are the shipped shape: one `OleInitialize(NULL)` call
    in the constructor and one `OleUninitialize()` call in the destructor.
    """
    if "pub unsafe fn construct() -> ComInit {" in text:
        return text          # already restored: idempotent
    anchor = "\nimpl ComInit {\n"
    if anchor not in text:
        text = text.rstrip() + "\n" + MEMBERS[0]
    return text


def narrow_hresult(text: str) -> str:
    # cpp2rust spells the typedef with the *host's* `long`; the shipped target's
    # is 32 bits. A translation that carries `i64` is refused rather than
    # rewritten, because the width is the shipped fact, not a local detail.
    if "pub type HRESULT = i64;" in text:
        raise SystemExit(
            "patch_cominit_output: HRESULT is 64-bit; winerror.h's long is 32 "
            "bits on the shipped target and this host's is not")
    if "pub type HRESULT = i32;" not in text:
        text = "/// `winerror.h`'s `typedef long HRESULT;`, narrowed to the 32-bit\n" \
               "/// `long` the game's Windows target has (this host's is 64).\n" \
               "pub type HRESULT = i32;\n" + text
    return text


def install_initialiser(text: str) -> str:
    """Construct the object inside the static's initialiser, exactly once.

    The normaliser's initialiser carries the *value* it was handed; the C++
    constructor that came with it was dropped with the runtime impl it lived in.
    Installing the call here is the C++ rule stated directly: the object is
    constructed exactly once, before any use.
    """
    marker = "unsafe fn __static_init_%s()" % STATIC_RE.search(text).group(0)
    if marker not in text:
        raise SystemExit("patch_cominit_output: the initialiser is missing")
    at = text.index(marker)
    brace = text.index("{", at)
    end = find_block_end(text, brace) - 1
    body = text[brace:end]
    if "ComInit::construct()" in body:
        return text
    # The destructor registration the normaliser stripped has left an empty
    # closure call behind -- a block with nothing in it, where the shipped
    # program had nothing at all (the destructor runs at unload, and the
    # translation spells that as `destroy`, which the harness calls). It goes.
    body = re.sub(r"\n\s*register_static_destructor\(\|\| \{\s*\}\);", "",
                  body)
    if "let mut __v: ComInit = std::mem::zeroed();" not in body:
        raise SystemExit(
            "patch_cominit_output: the initialiser no longer carries the "
            "zeroed local it constructs in place")
    body = body.replace(
        "let mut __v: ComInit = std::mem::zeroed();",
        "let mut __v: ComInit = ComInit::construct();", 1)
    text = text[:brace] + body + text[end:]
    return text


def find_block_end(text: str, open_brace: int) -> int:
    """Return the index just past the `}` matching the `{` at open_brace."""
    depth = 0
    i = open_brace
    while i < len(text):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    raise SystemExit("patch_cominit_output: unbalanced braces in the initialiser")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_members(text)
    text = restore_members(text)
    text = narrow_hresult(text)
    text = install_initialiser(text)

    if "unsafe extern \"C\" {" not in text:
        anchor = "impl ComInit {"
        # The extern block carries a doc comment, which rustdoc rejects on an
        # `extern` block, so its prose is an ordinary comment.
        decls = DECLS.strip().replace("///", "//")
        text = text[:text.index(anchor)] + decls + "\n\n" + \
            text[text.index(anchor):]

    # The shipped shape, asserted: one initialiser call with a null pointer, and
    # one uninitialise call, both inside the members put back above.
    if text.count("ole_initialize(std::ptr::null_mut())") != 1:
        raise SystemExit(
            "patch_cominit_output: the constructor no longer calls "
            "OleInitialize(NULL) exactly once")
    if text.count("ole_uninitialize();") != 2:
        raise SystemExit(
            "patch_cominit_output: the destructor no longer calls "
            "OleUninitialize() exactly once")
    if text.count("fn ole_initialize(") != 1 or text.count("fn ole_uninitialize(") != 1:
        raise SystemExit(
            "patch_cominit_output: the stub's two declarations are not unique")

    # `__cpp2rust_init_globals` is the translator's "touch every static"
    # prelude. The normaliser spells the touch as a dereference, which moves a
    # non-`Copy` class out of a shared reference; the call itself is what
    # constructs the file-scope instance, so it stays and the dereference goes.
    text = re.sub(r"(?m)^    \*Global_COM_Initializer_\d+_get\(\);$",
                  lambda m: "    let _ = " + m.group(0).strip()[1:], text)

    # cpp2rust's runtime names must all be gone: the impls that carried the ctor
    # and dtor are stripped, and the calls that referred to them are replaced.
    for bad in ("DestructibleUnsafe", "DefaultConstructibleUnsafe",
                "register_static_destructor", "libc::"):
        if bad in text:
            raise SystemExit(
                "patch_cominit_output: `%s` survived the normaliser" % bad)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_cominit_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_cominit_output: %d bytes written to %s (constructor, destructor, "
          "file-scope instance, 32-bit HRESULT)" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
