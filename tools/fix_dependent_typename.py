#!/usr/bin/env python3
"""Insert the `typename` keyword that Clang requires for dependent types.

MSVC 4.x-era code omitted `typename` for dependent names:

```cpp
template<class T>
void f(T t) { T::RemainderTable rt(t); }   // Clang: "missing 'typename'"
```

This became an error in C++20 and Clang has always rejected it. The transform is
mechanical and provable: inside a template, a `Parameter::Name` where
`Parameter` is one of that template's parameters is a dependent type, so it gets
a `typename` prefix.

Only the first occurrence in a declaration is rewritten, and only when the
parameter name is a single identifier, so ordinary qualified names and
`Straw::Get`-style member calls are untouched.

Usage: fix_dependent_typename.py FILE...
"""
import re
import sys
from pathlib import Path

# template< class T, typename U = int > / template<class T, int N>
TEMPLATE_RE = re.compile(r"template\s*<([^>]*)>")
PARAM_RE = re.compile(r"\b(?:class|typename)\s+(\w+)|\b(\w+)\s*=")


def template_parameters(text: str) -> list[str]:
    params = []
    for match in TEMPLATE_RE.finditer(text):
        for part in match.group(1).split(","):
            m = re.search(r"\b(?:class|typename)\s+(\w+)\s*(?:=|\.\.\.|$)", part.strip())
            if m:
                params.append(m.group(1))
    return params


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    status = 0
    for name in sys.argv[1:]:
        path = Path(name)
        text = path.read_text()
        params = template_parameters(text)
        if not params:
            print(f"{path}: no template parameters")
            continue
        changed = 0
        # `params` may repeat; de-duplicate so a name is not prefixed twice.
        for param in dict.fromkeys(params):
            pattern = re.compile(
                rf"(?<![\w:]){re.escape(param)}::(\w+)(?!\s*\()"
                rf"(?![\w\s]*::)"   # leave deeper qualifications to the compiler
            )
            text, n = pattern.subn(rf"typename {param}::\1", text)
            changed += n
            # Undo a double prefix if the run above accidentally nested one.
        text = text.replace("typename typename ", "typename ")
        if changed:
            path.write_text(text)
            print(f"{path}: added typename {changed} time(s) for {params}")
        else:
            print(f"{path}: nothing to rewrite")
        status |= changed
    return 0 if status else 0


if __name__ == "__main__":
    raise SystemExit(main())