#!/usr/bin/env python3
"""Strip default arguments from `friend` declarations.

MSVC accepts

```cpp
friend Int<4> Generate_Prime(Straw & rng, int pbits, Int<4> const * = 0);
```

but Clang rejects it: `friend declaration specifying a default argument must be
a definition`. The default belongs on the *definition*, which in CnC's code is
in the .cpp and therefore unaffected.

This is a source-level C++ pedantry, not a Windows assumption, so it belongs in
a pre-pass rather than in the compiler flags. It is applied to any file that
needs it, and only inside friend declarations, so a real function definition's
default argument is left alone.

Usage: fix_friend_defaults.py FILE...
"""
import re
import sys
from pathlib import Path

FRIEND_RE = re.compile(r"\bfriend\b[^;{]*;", re.S)


def strip_defaults(declaration: str) -> str:
    # Remove `= expr` inside the parameter list of the friend declaration. Only
    # whitespace, identifiers, `*`, `&`, `<>`, `,`, `(`, `)` and digits appear in
    # the parameter lists CnC uses, so a conservative character class is enough.
    def clean(match: re.Match) -> str:
        return ""

    return re.sub(r"=\s*[^,()]+(?=[,)])", clean, declaration)


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    status = 0
    for name in sys.argv[1:]:
        path = Path(name)
        text = path.read_text()
        changed = 0
        for match in FRIEND_RE.finditer(text):
            declaration = match.group(0)
            cleaned = strip_defaults(declaration)
            if cleaned != declaration:
                text = text.replace(declaration, cleaned, 1)
                changed += 1
        if changed:
            path.write_text(text)
            print(f"{path}: cleaned {changed} friend declaration(s)")
        else:
            print(f"{path}: nothing to clean")
        status |= changed
    return 0 if status else 0


if __name__ == "__main__":
    raise SystemExit(main())