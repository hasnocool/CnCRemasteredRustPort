#!/usr/bin/env python3
"""Spell the shipped `bignum` static definitions the way clang wants them.

`REDALERT/INT.CPP` defines the four statics `int.h` declares on the `Int<>`
template -- `Error`, `Carry`, `Borrow` and `Remainder` -- through the `bignum`
typedef:

```cpp
int bignum::Error = 0;
bool bignum::Carry = false;
bool bignum::Borrow = false;
bignum bignum::Remainder;
```

MSVC accepts that. Clang does not: defining a static member of a *typedef* of a
template specialization needs the explicit-specialization prefix, and without it
the error is `template specialization requires 'template<>'` -- which is what
stopped every closure that carries `int.h` from translating `INT.CPP` at all.

So `INT.CPP` never made it into any closure, and the statics it defines were
assumed missing: the `pk` and `ini` closures each carry a hand-written
`Int::Error` (a `OnceLock` static on the Rust side, a
`template<> int Int<64>::Error = 0;` on the C++ reference side). With this
pre-pass the definitions are translated from the shipped source instead, which
is the same thing measured rather than assumed.

Unlike `tools/fix_friend_defaults.py` and `tools/fix_dependent_typename.py` this
one rewrites the *definition site*, not the declaration, so it applies to any
translation unit that defines `bignum`'s statics.

Usage: fix_template_specialization.py <file> [...]
"""
import sys
from pathlib import Path

REWRITES = (
    ("int bignum::Error = 0;", "template<> int bignum::Error = 0;"),
    ("bool bignum::Carry = false;", "template<> bool bignum::Carry = false;"),
    ("bool bignum::Borrow = false;", "template<> bool bignum::Borrow = false;"),
    ("bignum bignum::Remainder;", "template<> bignum bignum::Remainder;"),
)


def fix(path: Path) -> bool:
    text = path.read_text()
    out = text
    for old, new in REWRITES:
        if new in out:
            # Already rewritten: the pass is idempotent, because a re-run over
            # an extraction that was already fixed must not fail.
            continue
        out = out.replace(old, new)
    if out == text:
        return False
    path.write_text(out)
    return True


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    changed = 0
    for name in sys.argv[1:]:
        path = Path(name)
        if not path.exists():
            raise SystemExit(f"fix_template_specialization: {name} not found")
        if fix(path):
            print(f"fix_template_specialization: rewrote {name}")
            changed += 1
    if changed == 0:
        print("fix_template_specialization: nothing to rewrite")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())