#!/usr/bin/env python3
"""Apply the closure-specific fixes the `wolstrng` translation needs.

`REDALERT/WOLSTRNG.CPP` is a **string table**: 187 `const char[]` definitions,
no function and no class. Measured, the live closure is empty, so the translation
has nothing to route and nothing to re-spell -- what it has is a shape that has
to be asserted, because the table *is* the unit:

* every one of the 187 entries is present, with the shipped bytes and the
  shipped array length (the length is the string plus its NUL, and cpp2rust
  spells it in the type: `[c_char; 9]` for `"Internet"`);
* every entry is a `const char[]`, so it is **read-only** on the C++ side. The
  translation's `_get_mut` accessors are what cpp2rust emits for a static it
  lowered through `LazyCell::force_mut`; there is no such site in this unit, and
  handing a caller a `&mut` to a shipped constant would let it rewrite the table
  in place. So they are dropped, and no read path is lost: nothing in the unit
  reads the entries at all, and the wrapper's read API goes through `_get`;
* the generated file's `__cpp2rust_init_globals`, which is the table's own
  "touch every static" prologue, is dropped with them -- it exists only to force
  the `OnceLock`s, and every accessor already does that with `get_or_init`;
* the table is re-spelled as **literal entries**: the wrapper's `TEXTS` is built
  from the same bytes the initialisers transmute, so the crate's data does not
  depend on 187 `get_or_init` calls at runtime. The patch derives that list from
  the initialisers rather than typing it, and refuses a translation where an
  entry's literal is not exactly its declared length.

What is deliberately **not** changed: the `OnceLock` initialisation, the
`SyncCell` wrapper, and the `transmute(*b"...\\0")` spelling of the literal. They
are the translator's shape for a C++ `const char[]`, and the entries are
byte-compared against the shipped source by the pre-pass and the harness.

Usage: patch_wolstrng_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

ENTRIES = 187

# `pub static mut TXT_WOL_X_N: ... [c_char; LEN]` -- the declared array length.
STATIC = re.compile(
    r"^pub static (TXT_WOL_[A-Z0-9_]+)_(\d+): std::sync::OnceLock<"
    r"[A-Za-z0-9_]+_SyncCell<\[c_char; (\d+)\]>> =", re.M)

MUT_ACCESSOR = re.compile(
    r"^/// `&mut` accessor[^\n]*\n(?:^///(?:[^\n]*)\n)*"
    r"^#\[allow\(non_snake_case\)\]\n"
    r"^pub unsafe fn (TXT_WOL_[A-Z0-9_]+_\d+)_get_mut\(\) -> "
    r"&'static mut \[c_char; \d+\] \{\n"
    r"(?:    [^\n]*\n)*?\}\n", re.M)

INIT = re.compile(
    r"^pub unsafe fn __cpp2rust_init_globals\(\) \{\n(?:    [^\n]*\n)*\}\n",
    re.M)


def check_shape(text: str) -> None:
    stats = STATIC.findall(text)
    if len(stats) != ENTRIES:
        raise SystemExit(
            "patch_wolstrng_output: %d statics, the shipped table has %d"
            % (len(stats), ENTRIES))
    names = [name for name, _, _ in stats]
    if len(set(names)) != ENTRIES:
        raise SystemExit(
            "patch_wolstrng_output: a name repeats; the shipped table has 187 "
            "distinct entries")
    # The suffix is the translator's numbering and moves whenever the closure
    # grows; the name is stable, so the table is checked by name.

    # Every entry initialises from the literal its length names: the `_SyncCell`
    # type is `[c_char; LEN]` and the init transmute is a `*b"..."` of exactly
    # that length. A one-byte length change is the failure that silently drops
    # a NUL or truncates a message.
    for name, suffix, length in stats:
        init = re.search(
            r"^unsafe fn __static_init_%s_%s\(\) -> [A-Za-z0-9_]+_SyncCell<"
            r"\[c_char; (\d+)\]> \{\n(.*?)\n\}"
            % (name, suffix), text, re.S | re.M)
        if init is None:
            raise SystemExit(
                "patch_wolstrng_output: %s has no initialiser" % name)
        if init.group(1) != length:
            raise SystemExit(
                "patch_wolstrng_output: %s's static and initialiser disagree on "
                "the array length" % name)
        literal = re.search(r'\*b"((?:\\.|[^"\\])*)"', init.group(2))
        if literal is None:
            raise SystemExit(
                "patch_wolstrng_output: %s does not initialise from a literal"
                % name)
        # The literal's byte count, with the escapes the translator emits: a
        # backslash before any character is that one byte, and a Rust `\0` or
        # `\x00` is the terminating NUL.
        raw = literal.group(1).replace("\\0", "\0")
        raw = re.sub(r"\\x([0-9A-Fa-f]{2})",
                     lambda m: chr(int(m.group(1), 16)), raw)
        raw = re.sub(r"\\(.)", r"\1", raw)
        if len(raw.encode("latin1")) != int(length):
            raise SystemExit(
                "patch_wolstrng_output: %s's literal is %d bytes but its "
                "declared length is %s"
                % (name, len(raw.encode("latin1")), length))
        if not raw.endswith("\0"):
            raise SystemExit(
                "patch_wolstrng_output: %s's literal lost its NUL" % name)


def literal_table(text: str) -> str:
    """The entries as `(name, literal)' pairs, derived from the initialisers.

    The wrapper includes this file inside its `entries!` macro, so the bytes are
    the translator's own -- there is no second transcription to drift.
    """
    rows = ["entries! {\n"]
    for name, suffix, length in STATIC.findall(text):
        init = re.search(
            r"^unsafe fn __static_init_%s_%s\(\) -> [A-Za-z0-9_]+_SyncCell<"
            r"\[c_char; (\d+)\]> \{\n(.*?)\n\}" % (name, suffix),
            text, re.S | re.M)
        literal = re.search(r'\*b"((?:\\.|[^"\\])*)"', init.group(2))
        rows.append('    ("%s", b"%s"),\n' % (name, literal.group(1)))
    rows.append("}\n")
    return "".join(rows)


def drop_mut_accessors(text: str) -> str:
    text, count = MUT_ACCESSOR.subn("", text)
    if count != ENTRIES:
        raise SystemExit(
            "patch_wolstrng_output: %d `_get_mut` accessors, expected %d"
            % (count, ENTRIES))
    return text


def drop_init(text: str) -> str:
    text, count = INIT.subn("", text)
    if count != 1:
        raise SystemExit(
            "patch_wolstrng_output: %d `__cpp2rust_init_globals`, expected 1"
            % count)
    return text


def main() -> int:
    # With `--table` the crate's table is re-derived on its own (used when the
    # wrapper's one line changes); the shape assertions still run, because a
    # table derived from a broken translation is exactly what must not ship.
    only_table = "--table" in sys.argv
    argv = [arg for arg in sys.argv if arg != "--table"]
    if only_table:
        if len(argv) != 3:
            print(__doc__)
            return 2
        src, table_path = Path(argv[1]), Path(argv[2])
        text = src.read_text()
        check_shape(text)
        table_path.write_text(literal_table(text))
        print("patch_wolstrng_output: %s re-derived (%d entries)"
              % (table_path, ENTRIES))
        return 0
    if len(argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(argv[1]), Path(argv[2])
    text = src.read_text()

    check_shape(text)

    if re.search(r"\blibc::", text):
        raise SystemExit("patch_wolstrng_output: a libc-qualified name survived")

    table = literal_table(text)
    text = drop_mut_accessors(text)
    text = drop_init(text)

    # The literal table is written next to the patched file, under the name the
    # wrapper includes.
    table_path = dest.with_name("wolstrng_table.rs")
    table_path.write_text(table)

    if "_get_mut" in text:
        raise SystemExit(
            "patch_wolstrng_output: a `_get_mut` accessor survived; the shipped "
            "entries are `const char[]`")
    if "__cpp2rust_init_globals" in text:
        raise SystemExit(
            "patch_wolstrng_output: the global-touch prologue survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_wolstrng_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_wolstrng_output: %d bytes written to %s, %s; %d entries, each "
          "literal its declared length, no mutable accessor"
          % (len(text), dest, table_path, ENTRIES))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
