#!/usr/bin/env python3
"""Pin Win32 `long` widths to 32 bits, shared by prepare scripts.

Win32 `long` is 32-bit; on LP64 hosts it is 64-bit. Struct layout,
file formats, and wire values using bare `long` change size there.
Rewrite, in code only (comments and string/char literals untouched):

    unsigned long  -> cnc_ulong   (typedef uint32_t cnc_ulong;)
    signed long    -> cnc_long    (typedef int32_t  cnc_long;)
    long           -> cnc_long
    long long, unsigned long long, signed long long -> preserved

Injected typedefs carry static_assert sizeof pins (pattern:
prepare_abstract.py PIN_PROBE):

    static_assert(sizeof(cnc_long) == 4, "cnc_long width");
    static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");

Usage:
    from cnc_long import pin_long, pin_long_file, inject_typedefs
    text = pin_long(text)                  # rewrite + inject typedefs
    text = pin_long(text, inject=False)    # rewrite only
    pin_long_file(path)                    # rewrite file in place

CLI:
    python3 tools/cnc_long.py FILE...  # files in place
    python3 tools/cnc_long.py  # no args: filter stdin to stdout
"""
import re
import sys
from pathlib import Path

_SEGMENT = re.compile(
    r"/\*.*?\*/|//[^\n]*"
    r'|"(?:\\[^\n]|[^"\\\n])*"'
    r"|'(?:\\[^\n]|[^\'\\\n])*'", re.S)
_LL = re.compile(r"\b(?:unsigned|signed)?\s*long\s+long\b|\blong\s+long\b")
_TYPEDEFS = {
    "cnc_long": "typedef int32_t cnc_long;",
    "cnc_ulong": "typedef uint32_t cnc_ulong;",
}
_ASSERTS = {
    "cnc_long": 'static_assert(sizeof(cnc_long) == 4, "cnc_long width");',
    "cnc_ulong": 'static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");',
}


def _transform_code(code, kinds):
    saved = []

    def stash(m):
        saved.append(m.group(0))
        return "\x00%d\x00" % (len(saved) - 1)

    code = _LL.sub(stash, code)
    code = re.sub(r"\bunsigned\s+long\b",
                  lambda m: kinds.add("cnc_ulong") or "cnc_ulong", code)
    code = re.sub(r"\bsigned\s+long\b",
                  lambda m: kinds.add("cnc_long") or "cnc_long", code)
    code = re.sub(r"\blong\b",
                  lambda m: kinds.add("cnc_long") or "cnc_long", code)
    for i, orig in enumerate(saved):
        code = code.replace("\x00%d\x00" % i, orig)
    return code


def _bare_long_sites(text):
    sites = []
    pos = 0
    for m in _SEGMENT.finditer(text):
        sites += _scan_code(text[pos:m.start()], pos, text)
        pos = m.end()
    sites += _scan_code(text[pos:], pos, text)
    return sites


def _scan_code(code, base, text):
    blank = lambda m: "".join("\n" if c == "\n" else " " for c in m.group(0))
    code = _LL.sub(blank, code)
    return [text.count("\n", 0, base + m.start()) + 1
            for m in re.finditer(r"\blong\b", code)]


def ws_eq(a, b):
    """Byte-equality ignoring per-line trailing whitespace.

    Prepared-file guards compare pinned text computed fresh from upstream
    against on-disk files written by earlier pipeline runs; the pipeline
    strips trailing whitespace on its outputs (git diff --check hygiene),
    so the guards must not treat that stripping as extraction drift.
    """
    enc = lambda x: x.encode("utf-8", "surrogateescape") if isinstance(x, str) else x
    strip = lambda x: b"\n".join(l.rstrip() for l in enc(x).split(b"\n"))
    return strip(a) == strip(b)


_PREAMBLE_RE = re.compile(
    rb"#include <stdint\.h>\n"
    rb"(?:typedef (?:u?int32_t) cnc_long;\n"
    rb"static_assert\(sizeof\(cnc_long\) == 4, \"cnc_long width\"\);\n)?"
    rb"(?:typedef (?:u?int32_t) cnc_ulong;\n"
    rb"static_assert\(sizeof\(cnc_ulong\) == 4, \"cnc_ulong width\"\);\n)?"
)


def without_preamble(b):
    """
    The cnc_long pin pass inserts `#include <stdint.h>` + typedef/static_assert
    width pins at the top of extracted TUs. Verbatim-routing guards computed
    from pristine upstream lack it, so guards comparing against upstream must
    strip it before comparing.
    """
    enc = lambda x: x.encode("utf-8", "surrogateescape") if isinstance(x, str) else x
    return _PREAMBLE_RE.sub(b"", enc(b), count=1)


def clean_text(b):
    """Apply _clean_line to every line (trailing ws + indent de-mix).

    Guards compare against pinned text produced through _clean_line; on-disk
    files written by older pipeline runs may still carry unmixed indents.
    """
    enc = lambda x: x.encode("utf-8", "surrogateescape") if isinstance(x, str) else x
    return b"\n".join(_clean_line(l.decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape") for l in enc(b).split(b"\n"))


def _clean_line(line):
    """Strip trailing whitespace and unmix indent tabs/spaces.

    `git diff --check` rejects a space before a tab inside an indent; drop
    spaces that sit between or directly before tabs in the leading span.
    """
    line = line.rstrip()
    m = re.match(r"[ \t]+", line)
    if not m:
        return line
    indent = re.sub(r"(?<=\t) +(?=\t)|^ +(?=\t)", "", m.group(0))
    return indent + line[m.end():]


def pin_long(text, inject=True):
    kinds = set()
    out = []
    pos = 0
    for m in _SEGMENT.finditer(text):
        out.append(_transform_code(text[pos:m.start()], kinds))
        out.append(m.group(0))
        pos = m.end()
    out.append(_transform_code(text[pos:], kinds))
    result = "".join(out)
    sites = _bare_long_sites(result)
    if sites:
        raise ValueError("cnc_long: bare long remains at line(s) "
                         + ", ".join(str(s) for s in sites))
    if inject and kinds:
        result = inject_typedefs(result, kinds=kinds)
    # Output choke point: rewrite lines previously kept the upstream line's
    # trailing whitespace (e.g. tabs after `cnc_ulong` declarations), and
    # upstream indents mixing tabs with spaces (`git diff --check` flags a
    # space before a tab in an indent). Strip both so pinned files are
    # always `git diff --check` clean.
    result = "\n".join(_clean_line(line) for line in result.split("\n"))
    return result


def inject_typedefs(text, kinds=None):
    if kinds is None:
        kinds = {k for k in _TYPEDEFS if re.search(r"\b%s\b" % k, text)}
        if not kinds:
            kinds = set(_TYPEDEFS)
    # Idempotent: typedef already present anywhere -> skip that kind.
    # If every needed kind already typedef'd, skip injection entirely.
    lines = []
    for k in ("cnc_long", "cnc_ulong"):
        if k in kinds and _TYPEDEFS[k] not in text:
            lines.append(_TYPEDEFS[k])
            lines.append(_ASSERTS[k])
    if not lines:
        return text
    block = "\n".join(lines) + "\n"
    hdr = "#include " + chr(60) + "stdint.h" + chr(62) + "\n"
    # Prepend at top (before any use; before #pragma once is legal).
    # Duplicate stdint include later is harmless (guarded header).
    return hdr + block + text


def pin_long_file(path, inject=True):
    p = Path(path)
    result = pin_long(p.read_bytes().decode("utf-8", "surrogateescape"),
                      inject=inject)
    p.write_bytes(result.encode("utf-8", "surrogateescape"))
    return result


def _selftest():
    src = ("long a; unsigned long b; signed long c;\n"
           "long long d; unsigned long long e;\n"
           "// long unsigned long\n"
           "/* long */ const char *s = \"long unsigned long\";\n"
           "char q = 'l';\n")
    out = pin_long(src, inject=False)
    assert "cnc_long a;" in out, out
    assert "cnc_ulong b;" in out, out
    assert "cnc_long c;" in out, out
    assert "long long d;" in out, out
    assert "unsigned long long e;" in out, out
    assert "// long unsigned long" in out, out
    assert "/* long */" in out, out
    assert '"long unsigned long"' in out, out
    assert not _bare_long_sites(out), _bare_long_sites(out)
    full = pin_long(src)
    assert "typedef int32_t cnc_long;" in full, full
    assert "typedef uint32_t cnc_ulong;" in full, full
    assert "sizeof(cnc_long) == 4" in full, full
    assert "sizeof(cnc_ulong) == 4" in full, full
    assert "stdint.h" in full, full
    assert pin_long(full) == full, "not idempotent"
    assert inject_typedefs(full) == full, "inject not idempotent"
    plain = pin_long("int x;\n")
    assert "cnc_long" not in plain, plain
    # First use at line 21, stdint only at line 58: typedef must precede use.
    hdr_lines = ["// filler %d" % i for i in range(20)]
    late = "\n".join(hdr_lines) + "\nlong x;\n" + "// pad\n" * 36
    late += "#include " + chr(60) + "stdint.h" + chr(62) + "\n"
    out2 = pin_long(late)
    assert out2.splitlines()[1].startswith("typedef int32_t cnc_long;"), out2
    assert out2.splitlines()[0].startswith("#include"), out2
    import tempfile
    raw = b"// caf\xda long\nlong y;\n"
    with tempfile.TemporaryDirectory() as d:
        p = Path(d) / "t.cpp"
        p.write_bytes(raw)
        pin_long_file(p)
        got = p.read_bytes()
        assert b"\xda" in got, got
        assert b"cnc_long y;" in got, got
        first = got
        pin_long_file(p)
        assert p.read_bytes() == first, "file not idempotent"
    print("cnc_long selftest ok")


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    if argv == ["--selftest"]:
        _selftest()
        return 0
    if not argv:
        data = sys.stdin.buffer.read().decode("utf-8", "surrogateescape")
        sys.stdout.buffer.write(pin_long(data).encode("utf-8", "surrogateescape"))
        return 0
    for name in argv:
        pin_long_file(name)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())