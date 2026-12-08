#!/usr/bin/env python3
"""Rewrite calls from a derived pipe/straw method back onto its base class.

cpp2rust flattens base-class fields into the derived struct but leaves the
method *calls* as `self.Method(...)`. That resolves to the derived override,
which is infinite recursion for every pipe-family member that exists precisely
to intercept the traffic. The original C++ writes `Pipe::Put(...)` /
`Straw::Get(...)` -- an explicit base-class call -- so the translation must do
the same: reinterpret the derived reference as the base prefix and call the
base method on it.

Usage:
    patch_pipe_inherited.py SRC DEST [BASE_TYPE:method,...]

Methods default to the whole `base_type` impl block's method set; an explicit
list restricts which methods are rewritten.
"""
import re
import sys
from pathlib import Path


def find_impl(text, name):
    """Locate `impl <name> {` and return (open_brace_index, close_index).

    The impl block does not have to start a line -- cpp2rust's line wrapping
    varies run to run -- so the block is found by brace matching rather than
    by an anchored regex.
    """
    for m in re.finditer(r"impl\s+" + re.escape(name) + r"\s*\{", text):
        start = m.end() - 1
        depth = 0
        for i in range(start, len(text)):
            if text[i] == "{":
                depth += 1
            elif text[i] == "}":
                depth -= 1
                if depth == 0:
                    return start, i
        break
    return None


def base_methods(text, base):
    """Collect the method names declared in `impl <base> { ... }`."""
    span = find_impl(text, base)
    if not span:
        return []
    start, end = span
    body = text[start:end]
    names = re.findall(r"fn\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(", body)
    return [n for n in names if n != "construct"]


def patch(text, base, derived, methods):
    """Rewrite `self.<m>(` -> `<base>::<m>(chain, ` inside `impl <derived>`."""
    span = find_impl(text, derived)
    if not span:
        raise SystemExit("no impl block for " + derived)
    start, end = span
    body = text[start:end]
    # `self` inside a method whose receiver is `&mut Self`; the base prefix cast
    # needs a mutable reference derived from it. It must be a RAW pointer, not a
    # `&mut`: a live `&mut` alias of `self` is undefined behaviour (the
    # derived method keeps using `self` for its own state), and with
    # successive `&mut`s live the optimizer is free to assume they do not
    # alias and reorder the derived writes around the base calls, which
    # silently produces wrong output in release builds. Raw pointers carry no
    # borrow, and each `&mut *chain` at a call site is a temporary that ends
    # immediately.
    cast = ("let chain: *mut {b} = unsafe {{ std::ptr::from_mut(self)"
            ".cast::<{b}>() }};\n        ").format(b=base)
    for name in sorted(methods, key=len, reverse=True):
        # Only a *receiver* call (`.Name(`) -- not `Foo::Name(` and not a
        # field access followed by a call on something else. cpp2rust's
        # spacing varies run to run (`self . Put ( ... )`), so the pattern is
        # whitespace-tolerant.
        body = re.sub(r"\bself\s*\.\s*(" + re.escape(name) + r")\s*\(",
                      lambda mo: "{b}::{n}(&mut *chain, ".format(b=base, n=mo.group(1)),
                      body)
        # The same call in a method whose receiver is `this: *mut Self`: the
        # original writes an unqualified call there too, and `this` already is
        # the pointer the base method wants. The base method may take either
        # `&mut self` (a receiver method) or `this: *mut Self` (a lowering for a
        # static-style declaration), so match whichever spelling the base uses.
        base_span = find_impl(text, base)
        base_body = text[base_span[0]:base_span[1]]
        takes_ref = re.search(
            r"fn\s+" + re.escape(name) + r"\s*\(\s*&(mut\s+)?self", base_body) is not None
        if takes_ref:
            replacement = "{b}::{n}(&mut *(this as *mut {d} as *mut {b}), ".format(
                b=base, d=derived, n=name)
        else:
            replacement = "{b}::{n}(this as *mut {d} as *mut {b}, ".format(
                b=base, d=derived, n=name)
        body = re.sub(
            r"\(\s*\*\s*this\s*\)\s*\.\s*" + re.escape(name) + r"\s*\(",
            lambda mo, _r=replacement: _r, body)

    # Insert the cast once at the top of each method body that now references it.
    out_lines = []
    for line in body.split("\n"):
        out_lines.append(line)
    body = "\n".join(out_lines)

    # `chain` must be declared in each method that uses it, right after the
    # method's opening brace. cpp2rust's layout varies: the brace may sit on
    # the signature line or lines below, so scan for the first `{` that
    # follows each rewritten method signature.
    lines = body.split("\n")
    result = []
    i = 0
    while i < len(lines):
        line = lines[i]
        result.append(line)
        if re.match(r"\s*(pub\s+)?unsafe\s+fn\s+\w+\s*\(", line) and "self" in line:
            # find the opening brace of this fn, on this line or below
            j = i
            placed = False
            while j < len(lines):
                probe = lines[j]
                at = probe.find("{")
                if at != -1:
                    head, tail = probe[:at + 1], probe[at + 1:]
                    if j == i:
                        result[-1] = head + "\n        " + cast.rstrip("\n") + tail
                    else:
                        result.append(head + "\n        " + cast.rstrip("\n") + tail)
                    placed = True
                    i = j
                    break
                result.append(probe)
                j += 1
            if not placed:
                i = j - 1 if j > i else i
        i += 1
    body = "\n".join(result)
    return text[:start] + body + text[end:]


def main():
    if len(sys.argv) < 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    specs = []
    for arg in sys.argv[3:]:
        base, _, rest = arg.partition(":")
        derived, _, methods = rest.partition(":")
        specs.append((base, derived, [m for m in methods.split(",") if m]))
    if not specs:
        raise SystemExit("need BASE:derived[,methods]")
    for base, derived, methods in specs:
        if not methods:
            methods = base_methods(text, base)
            assert methods, "no methods found on " + base
        text = patch(text, base, derived, methods)
    dest.write_text(text)
    print("%s -> %s (%d bytes)" % (src, dest, len(text)))
    return 0


if __name__ == "__main__":
    sys.exit(main())