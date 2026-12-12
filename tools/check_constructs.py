#!/usr/bin/env python3
"""Fail loud on constructs cpp2rust cannot translate faithfully.

Probes, on literal-stripped text (comments and string/char literal
contents blanked, newlines preserved so line numbers stay true):

  bitfield  declaration-anchored regex from categorize_modules.py:
            type + name before colon, e.g. `unsigned O1:6;`
  volatile  the `volatile` keyword

Usage:
    from check_constructs import scan
    findings = scan(text, allowlist=())   # unallowlisted findings only

CLI:
    python3 tools/check_constructs.py FILE...
    python3 tools/check_constructs.py FILE... --allow bitfield:FILE:LINE:reason

Exit 1 with `file:line` sites listed unless every site is allowlisted
with a reason. `--selftest` runs inline unit tests.
"""
import re
import sys
from dataclasses import dataclass
from pathlib import Path

_SEGMENT = re.compile(
    r"/\*.*?\*/|//[^\n]*"
    r'|"(?:\\[^\n]|[^"\\\n])*"'
    r"|'(?:\\[^\n]|[^\'\\\n])*'", re.S)
_BITFIELD = re.compile(r"\b\w+\s+\w+\s*:\s*\d+\s*;")
_VOLATILE = re.compile(r"\bvolatile\b")
_KINDS = {"bitfield": "bitfield", "bitfields": "bitfield",
          "volatile": "volatile"}


def _blank(text):
    def repl(m):
        return "".join("\n" if c == "\n" else " " for c in m.group(0))
    return _SEGMENT.sub(repl, text)


@dataclass(frozen=True)
class Finding:
    kind: str
    line: int
    text: str = ""
    file: str = ""
    col: int = 0

    def site(self):
        name = self.file or (chr(60) + "text" + chr(62))
        return "%s:%d" % (name, self.line)


def _parse_allow(entry):
    if isinstance(entry, (tuple, list)):
        parts = list(entry)
        kind = _KINDS.get(str(parts[0]).lower(), str(parts[0]).lower())
        fname = str(parts[1]) if len(parts) > 1 else ""
        line = int(parts[2]) if len(parts) > 2 else 0
        reason = str(parts[3]) if len(parts) > 3 else ""
        return kind, fname, line, reason
    s = str(entry)
    bits = s.split(":", 3)
    if len(bits) >= 3 and bits[0].lower() in _KINDS:
        kind = _KINDS[bits[0].lower()]
        try:
            line = int(bits[2])
        except ValueError:
            return None
        reason = bits[3] if len(bits) > 3 else ""
        return kind, bits[1], line, reason
    return None


def _allowed(f, parsed):
    for kind, fname, line, reason in parsed:
        if kind != f.kind or line != f.line:
            continue
        if fname in ("", "*") or not f.file or fname == f.file:
            return True
        if Path(fname).name == Path(f.file).name:
            return True
    return False


def scan(text, allowlist=(), filename=""):
    probe = _blank(text)
    lines = text.splitlines()
    found = []
    for kind, pat in (("bitfield", _BITFIELD), ("volatile", _VOLATILE)):
        for m in pat.finditer(probe):
            line = probe.count("\n", 0, m.start()) + 1
            col = m.start() - probe.rfind("\n", 0, m.start())
            snippet = lines[line - 1].strip() if len(lines) > line - 1 else ""
            found.append(Finding(kind, line, snippet, filename, col))
    parsed = [p for p in (_parse_allow(e) for e in allowlist) if p]
    found = [f for f in found if not _allowed(f, parsed)]
    found.sort(key=lambda f: (f.line, f.col, f.kind))
    return found


def _selftest():
    ternary = "int x = a ? b : 3;\n"
    assert scan(ternary) == [], scan(ternary)
    bf = "struct S { unsigned O1:6; };\n"
    got = scan(bf, filename="s.h")
    assert len(got) == 1 and got[0].kind == "bitfield", got
    assert got[0].line == 1 and got[0].site() == "s.h:1", got
    assert scan(bf, allowlist=("bitfield:s.h:1:packed format",)) == []
    vol = "volatile int p;\n// volatile int q;\n"
    got = scan(vol, filename="v.c")
    assert len(got) == 1 and got[0].kind == "volatile", got
    assert got[0].line == 1, got
    assert scan(vol, allowlist=[("volatile", "v.c", 1, "mmio")]) == []
    assert scan('const char *s = "volatile unsigned X:6;";\n') == []
    assert scan("/* volatile */\nint y;\n") == []
    print("check_constructs selftest ok")


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    if argv == ["--selftest"]:
        _selftest()
        return 0
    allow = []
    files = []
    i = 0
    while len(argv) > i:
        arg = argv[i]
        if arg == "--allow":
            i += 1
            if i >= len(argv):
                raise SystemExit("check_constructs: --allow needs a value")
            allow.append(argv[i])
        elif arg.startswith("--allow="):
            allow.append(arg.split("=", 1)[1])
        else:
            files.append(arg)
        i += 1
    if not files:
        print(__doc__)
        return 2
    bad = []
    for name in files:
        text = Path(name).read_text(errors="replace")
        bad += scan(text, allowlist=allow, filename=name)
    if bad:
        sites = "\n".join("%s  %s: %s" % (f.site(), f.kind, f.text)
                          for f in bad)
        raise SystemExit("check_constructs: %d unallowlisted site(s):\n%s"
                         % (len(bad), sites))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
