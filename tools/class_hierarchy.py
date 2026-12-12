#!/usr/bin/env python3
"""Scan C++ headers for class inheritance and emit a hierarchy manifest.

``scan_hierarchy(header_texts, hoist_only_pairs=())`` takes
``{path: text}`` and returns
``{"pairs": [{"derived": D, "base": B, "kind": ...}, ...]}`` for every
``class D : public B`` (private/protected and multiple bases included).
``kind`` is ``"pure_virtual"`` when the base class declares at least one
pure virtual (``= 0``) and zero non-static data fields -- an interface with
no state to hoist -- ``"hoist_only"`` when the pair is listed in
``hoist_only_pairs`` (``(derived, base)`` tuples or ``"Derived:Base"``
strings; overrides the other kinds), and ``"concrete"`` otherwise
(including a base not defined in any scanned header).

The manifest feeds ``normalize_cpp2rust.py --hierarchy``: concrete pairs
hoist base fields and rebind base methods onto the derived type,
hoist-only pairs hoist base fields but are excluded from method
rebinding and qualified-call rewriting, while pure-virtual pairs are
skipped (with a warning) instead of crashing on the missing base struct.

Usage: class_hierarchy.py [--hoist-only Derived:Base]... HEADER...
       class_hierarchy.py --selftest

"""
import json
import re
import sys
from pathlib import Path


def _skip_noncode(text: str, i: int):
    """Index just past the comment/string/char literal at `i`, else None."""
    n = len(text)
    if text.startswith("//", i):
        nl = text.find("\n", i)
        return n if nl == -1 else nl
    if text.startswith("/*", i):
        end = text.find("*/", i + 2)
        return n if end == -1 else end + 2
    if text[i] in "\"'":
        quote = text[i]
        j = i + 1
        while j < n:
            if text[j] == "\\":
                j += 2
                continue
            if text[j] == quote:
                return j + 1
            j += 1
        return n
    return None


def _matching(text: str, open_index: int) -> int:
    """Index just past the `}` matching the `{` at `open_index`."""
    depth, i, n = 0, open_index, len(text)
    while i < n:
        skipped = _skip_noncode(text, i)
        if skipped is not None:
            i = skipped
            continue
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    raise ValueError("unbalanced braces")


def _strip_comments(text: str) -> str:
    out, i, n = [], 0, len(text)
    while i < n:
        if text.startswith("/*", i):
            end = text.find("*/", i + 2)
            i = n if end == -1 else end + 2
            out.append(" ")
            continue
        if text.startswith("//", i):
            nl = text.find("\n", i)
            i = n if nl == -1 else nl
            continue
        out.append(text[i])
        i += 1
    return "".join(out)


def _split_top_level(text: str, sep: str = ",") -> list:
    parts, depth, start = [], 0, 0
    for i, ch in enumerate(text):
        if ch in "<([{":
            depth += 1
        elif ch in ">)]}":
            depth -= 1
        elif ch == sep and depth == 0:
            parts.append(text[start:i])
            start = i + 1
    parts.append(text[start:])
    return parts


def _base_name(entry: str):
    """Base class name from one base-specifier, else None."""
    entry = entry.strip()
    entry = re.sub(r"^(?:public|private|protected|virtual)\s+", "", entry)
    entry = re.sub(r"^(?:public|private|protected|virtual)\s+", "", entry)
    m = re.match(r"(\w+)", entry)
    return m.group(1) if m else None


def _class_info(body: str):
    """(has_pure_virtual, has_data_field) for a class body (comments off)."""
    has_pure = bool(re.search(r"\bvirtual\b[^;{]*=\s*0\s*;", body))
    has_data = False
    # Walk top-level statements: ';' ends a declaration, '{' a function or
    # nested-type body (skipped whole).
    i, n, start = 0, len(body), 0
    while i < n:
        ch = body[i]
        if ch == "{":
            i = _matching(body, i)
            start = i
            continue
        if ch == ";":
            seg = body[start:i]
            # Drop preprocessor lines and access labels.
            seg = re.sub(r"(?m)^[ \t]*#[^\n]*", "", seg)
            seg = re.sub(r"\b(?:public|private|protected)\s*:\s*", " ", seg)
            seg = seg.strip()
            if seg and "(" not in seg:
                first = seg.split(None, 1)[0]
                if first not in ("typedef", "using", "static", "friend",
                                 "enum", "struct", "class", "union"):
                    has_data = True
            start = i + 1
        i += 1
    return has_pure, has_data


def _hoist_only_set(pairs) -> set:
    """Normalise hoist-only specs to a set of (derived, base) tuples."""
    out = set()
    for spec in pairs or ():
        if isinstance(spec, str):
            derived, sep, base = spec.partition(":")
            if not sep or not derived.strip() or not base.strip():
                raise ValueError(
                    f"hoist-only spec must be Derived:Base, got {spec!r}")
            out.add((derived.strip(), base.strip()))
        elif isinstance(spec, dict):
            out.add((spec["derived"], spec["base"]))
        else:
            derived, base = spec
            out.add((derived, base))
    return out


def scan_hierarchy(header_texts: dict, hoist_only_pairs=()) -> dict:
    """Build the inheritance manifest from ``{path: text}`` headers.

    Pairs in ``hoist_only_pairs`` (``(derived, base)`` tuples or
    ``"Derived:Base"`` strings) get kind ``"hoist_only"``.
    """
    hoist_only = _hoist_only_set(hoist_only_pairs)
    classes = {}   # name -> {"bases": [...], "pure": bool, "data": bool}
    order = []     # derived names in first-definition order

    for text in header_texts.values():
        i, n = 0, len(text)
        while i < n:
            skipped = _skip_noncode(text, i)
            if skipped is not None:
                i = skipped
                continue
            if text.startswith("class", i) and (
                    i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_")):
                j = i + 5
                if j < n and (text[j].isalnum() or text[j] == "_"):
                    i += 1
                    continue
                m = re.match(r"\s*(\w+)", text[j:])
                if not m:
                    i = j
                    continue
                name = m.group(1)
                k = j + m.end()
                while k < n:
                    skipped = _skip_noncode(text, k)
                    if skipped is not None:
                        k = skipped
                        continue
                    if text[k] == "{":
                        end = _matching(text, k)
                        header = _strip_comments(text[j + m.end():k])
                        bases = []
                        colon = header.find(":")
                        if colon != -1:
                            for entry in _split_top_level(header[colon + 1:]):
                                base = _base_name(entry)
                                if base and base not in bases:
                                    bases.append(base)
                        pure, data = _class_info(
                            _strip_comments(text[k + 1:end - 1]))
                        info = classes.setdefault(
                            name, {"bases": [], "pure": False, "data": False})
                        if name not in order:
                            order.append(name)
                        for base in bases:
                            if base not in info["bases"]:
                                info["bases"].append(base)
                        info["pure"] = info["pure"] or pure
                        info["data"] = info["data"] or data
                        i = end
                        break
                    if text[k] == ";":
                        i = k + 1
                        break
                    k += 1
                continue
            i += 1

    pairs = []
    for derived in order:
        for base in classes[derived]["bases"]:
            info = classes.get(base)
            kind = "concrete"
            if info and info["pure"] and not info["data"]:
                kind = "pure_virtual"
            if (derived, base) in hoist_only:
                kind = "hoist_only"
            pairs.append({"derived": derived, "base": base, "kind": kind})
    return {"pairs": pairs}


def _selftest() -> int:
    headers = {"repro.h": (
        "class Base { public: int base_field; void Base_Method(void) {} };\n"
        "class Derived : public Base { public: int derived_field; };\n"
        "class Interface { public: virtual void Tick(void) = 0; };\n"
        "class Impl : public Interface { public: void Tick(void) override {} };\n"
        "class Multi : public Base, private Interface { public: int m; };\n"
        "class WithData { public: int x; virtual void F(void) = 0; };\n"
        "class SubData : protected WithData {};\n"
        "class Unknown : public Missing {};\n"
    )}
    manifest = scan_hierarchy(headers)
    got = {(p["derived"], p["base"]): p["kind"] for p in manifest["pairs"]}
    assert got == {
        ("Derived", "Base"): "concrete",
        ("Impl", "Interface"): "pure_virtual",
        ("Multi", "Base"): "concrete",
        ("Multi", "Interface"): "pure_virtual",
        ("SubData", "WithData"): "concrete",
        ("Unknown", "Missing"): "concrete",
    }, got
    manifest = scan_hierarchy(
        headers, hoist_only_pairs=[("Derived", "Base"), "Impl:Interface"])
    got = {(p["derived"], p["base"]): p["kind"] for p in manifest["pairs"]}
    assert got[("Derived", "Base")] == "hoist_only", got
    assert got[("Impl", "Interface")] == "hoist_only", got
    assert got[("Multi", "Base")] == "concrete", got
    assert got[("Multi", "Interface")] == "pure_virtual", got
    print("class_hierarchy selftest: ok (%d pairs)" % len(manifest["pairs"]))


def main() -> int:
    import argparse
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--selftest", action="store_true")
    parser.add_argument("--hoist-only", action="append", default=[],
                        metavar="Derived:Base",
                        help="mark pair hoist-only (repeatable)")
    parser.add_argument("headers", nargs="*")
    args = parser.parse_args()
    if args.selftest:
        return _selftest()
    if not args.headers:
        parser.print_help()
        return 2
    texts = {}
    for arg in args.headers:
        path = Path(arg)
        texts[str(path)] = path.read_text()
    print(json.dumps(
        scan_hierarchy(texts, hoist_only_pairs=args.hoist_only), indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
