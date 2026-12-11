#!/usr/bin/env python3
"""Rename shadowed Rust loop/block labels to unique names, scope-aware.

cpp2rust emits the same label name (`'loop_`, `'for_body`, `'switch`, ...)
for every nested loop/block, so an inner declaration shadows the outer one
(rustc warning: "label name `'x` shadows a label name that is already in
scope"). This pass keeps the first (outermost) declaration of each name,
renames later shadowers to `name_2`, `name_3`, ..., and rewrites the
`break`/`continue`/`goto!` references bound to each declaration.

Binding is scope-aware: tokens are scanned with a brace stack (comments,
strings, char literals and raw strings are skipped), each declaration is
registered in the frame enclosing it, and each reference binds to the nearest
enclosing declaration of the same original name (deepest frame; within a
frame, the nearest declaration by position, so forward `goto!` jumps bind to
the declaration they jump to).

Usage: fix_label_shadows.py FILE...   (rewrites files in place)
       fix_label_shadows.py --check FILE...
Exits non-zero if the self-check (no remaining shadowed declaration, every
bound reference still bound) fails.
"""

import re
import sys
from pathlib import Path

_IDENT = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")


class Tok:
    __slots__ = ("kind", "text", "start", "end", "frames")

    def __init__(self, kind, text, start, end):
        self.kind = kind  # 'ident' | 'label' | 'punct' | 'num'
        self.text = text
        self.start = start
        self.end = end
        self.frames = ()


def _skip_string(text, i):
    # text[i] == '"'; return index just past closing quote.
    i += 1
    n = len(text)
    while i < n:
        c = text[i]
        if c == "\\":
            i += 2
            continue
        if c == '"':
            return i + 1
        i += 1
    return n


def _raw_string_end(text, i):
    # At 'r' or 'br' start; match r###"..."### / br###"..."###. Return end or None.
    j = i + (2 if text.startswith("br", i) else 1)
    hashes = 0
    while j < len(text) and text[j] == "#":
        hashes += 1
        j += 1
    if j >= len(text) or text[j] != '"':
        return None
    close = '"' + "#" * hashes
    k = text.find(close, j + 1)
    return len(text) if k < 0 else k + len(close)


def tokenize(text):
    toks = []
    i, n = 0, len(text)
    while i < n:
        c = text[i]
        if c in " \t\r\n":
            i += 1
            continue
        if text.startswith("//", i):
            j = text.find("\n", i)
            i = n if j < 0 else j
            continue
        if text.startswith("/*", i):
            depth, i = 1, i + 2
            while i < n and depth:
                if text.startswith("/*", i):
                    depth += 1
                    i += 2
                elif text.startswith("*/", i):
                    depth -= 1
                    i += 2
                else:
                    i += 1
            continue
        if c == '"':
            i = _skip_string(text, i)
            continue
        if c == "'":
            # Char literal: 'x' or '\n' / '\'' etc. Otherwise label/lifetime.
            if i + 1 < n and text[i + 1] == "\\":
                j = i + 2
                while j < n and text[j] != "'":
                    j += 1
                i = j + 1
                continue
            if i + 2 < n and text[i + 2] == "'" and text[i + 1] != "'":
                i += 3
                continue
            m = _IDENT.match(text, i + 1)
            if m:
                toks.append(Tok("label", text[i:m.end()], i, m.end()))
                i = m.end()
                continue
            toks.append(Tok("punct", "'", i, i + 1))
            i += 1
            continue
        if c.isalpha() or c == "_":
            m = _IDENT.match(text, i)
            word = m.group(0)
            if word in ("r", "br"):
                end = _raw_string_end(text, i)
                if end is not None:
                    i = end
                    continue
            if word == "b" and m.end() < n and text[m.end()] == '"':
                i = _skip_string(text, m.end())
                continue
            toks.append(Tok("ident", word, i, m.end()))
            i = m.end()
            continue
        if c.isdigit():
            j = i + 1
            while j < n and (text[j].isalnum() or text[j] in "._"):
                j += 1
            toks.append(Tok("num", text[i:j], i, j))
            i = j
            continue
        if text.startswith("::", i):
            toks.append(Tok("punct", "::", i, i + 2))
            i += 2
            continue
        toks.append(Tok("punct", c, i, i + 1))
        i += 1
    return toks


def _assign_frames(toks):
    stack = []
    next_id = 0
    for t in toks:
        if t.kind == "punct" and t.text == "}":
            if stack:
                stack.pop()
            t.frames = tuple(stack)
            continue
        t.frames = tuple(stack)
        if t.kind == "punct" and t.text == "{":
            stack.append(next_id)
            next_id += 1
    return next_id


def _is_decl(toks, i):
    # 'name: loop|for|while|unsafe|{  and not a lifetime bound ('a: 'b).
    if i + 2 >= len(toks):
        return False
    if toks[i + 1].kind != "punct" or toks[i + 1].text != ":":
        return False
    nxt = toks[i + 2]
    if nxt.kind == "punct" and nxt.text == "{":
        pass
    elif nxt.kind == "ident" and nxt.text in ("loop", "for", "while", "unsafe"):
        pass
    else:
        return False
    if i > 0 and toks[i - 1].kind == "punct" and toks[i - 1].text in ("<", ",", "(", "::"):
        return False
    return True


def _is_ref(toks, i):
    if i == 0:
        return False
    prev = toks[i - 1]
    if prev.kind == "ident" and prev.text in ("break", "continue"):
        return True
    # goto!('name) / crate::goto!('name)
    if (
        prev.kind == "punct" and prev.text == "("
        and i >= 3
        and toks[i - 2].kind == "punct" and toks[i - 2].text == "!"
        and toks[i - 3].kind == "ident" and toks[i - 3].text == "goto"
    ):
        return True
    return False


def _body_frame(toks, i):
    # Frame id of the labelled construct's body: first '{' after the decl
    # colon (loop/for/while headers in generated code contain no '{').
    depth = 0
    for j in range(i + 2, min(len(toks), i + 500)):
        tk = toks[j]
        if tk.kind == "punct" and tk.text in ("(", "["):
            depth += 1
        elif tk.kind == "punct" and tk.text in (")", "]"):
            depth -= 1
        elif depth == 0 and tk.kind == "punct" and tk.text == ";":
            return None
        elif depth == 0 and tk.kind == "punct" and tk.text == "{":
            if j + 1 < len(toks) and toks[j + 1].frames:
                return toks[j + 1].frames[-1]
            return None
    return None


def analyze(text):
    """Return (toks, decls, refs). decl: dict(tok, orig, frames, body_frame,
    unique). ref: dict(tok, orig, decl or None). A declaration's scope is the
    body of the construct it labels; a reference binds to the declaration
    whose body frame is deepest in the reference's frame stack."""
    toks = tokenize(text)
    _assign_frames(toks)
    decls = []
    for i, t in enumerate(toks):
        if t.kind == "label" and _is_decl(toks, i):
            bf = _body_frame(toks, i)
            if bf is None:
                bf = t.frames[-1] if t.frames else -1
            decls.append({"tok": i, "orig": t.text[1:], "frames": t.frames,
                          "body_frame": bf, "unique": None})
    all_origs = {d["orig"] for d in decls}
    by_orig = {}
    for d in decls:
        by_orig.setdefault(d["orig"], []).append(d)
    for d in decls:
        shadowed = any(e is not d and e["body_frame"] in d["frames"]
                       for e in by_orig[d["orig"]])
        if not shadowed:
            d["unique"] = d["orig"]
        else:
            taken = all_origs | {e["unique"] for e in decls if e["unique"]}
            k = 2
            while f"{d['orig']}_{k}" in taken:
                k += 1
            d["unique"] = f"{d['orig']}_{k}"
    refs = []
    for i, t in enumerate(toks):
        if t.kind != "label" or not _is_ref(toks, i):
            continue
        if any(d["tok"] == i for d in decls):
            continue
        orig = t.text[1:]
        cands = [d for d in by_orig.get(orig, []) if d["body_frame"] in t.frames]
        bound = None
        if cands:
            def depth(d):
                return t.frames.index(d["body_frame"])
            deepest = max(depth(d) for d in cands)
            cands = [d for d in cands if depth(d) == deepest]
            before = [d for d in cands if d["tok"] < i]
            after = [d for d in cands if d["tok"] > i]
            is_goto = i >= 3 and toks[i - 3].text == "goto"
            if is_goto and after:
                bound = min(after, key=lambda d: d["tok"])
            elif before:
                bound = max(before, key=lambda d: d["tok"])
            elif after:
                bound = min(after, key=lambda d: d["tok"])
        refs.append({"tok": i, "orig": orig, "decl": bound})
    return toks, decls, refs


def _remaining_stats(text):
    """(shadowed decls, unbound refs) still present in `text`."""
    _, decls, refs = analyze(text)
    by_orig = {}
    for d in decls:
        by_orig.setdefault(d["orig"], []).append(d)
    shadowed = sum(
        1 for d in decls
        if any(e is not d and e["body_frame"] in d["frames"] for e in by_orig[d["orig"]])
    )
    unbound = sum(1 for r in refs if r["decl"] is None)
    return shadowed, unbound


def uniqueify_labels(text):
    """Return (new_text, stats). Renames shadowed labels and their refs.

    Stats carry `remaining_shadowed`/`unbound_refs` measured on the output so
    callers (normalize_cpp2rust) can refuse to emit ambiguous labels instead
    of silently discarding them.
    """
    toks, decls, refs = analyze(text)
    edits = {}  # tok index -> new label text (without quote)
    renamed = 0
    for d in decls:
        if d["unique"] != d["orig"]:
            edits[d["tok"]] = d["unique"]
            renamed += 1
    for r in refs:
        if r["decl"] is not None and r["decl"]["unique"] != r["orig"]:
            edits[r["tok"]] = r["decl"]["unique"]
    if edits:
        out = []
        last = 0
        for idx in sorted(edits):
            t = toks[idx]
            out.append(text[last:t.start])
            out.append("'" + edits[idx])
            last = t.end
        out.append(text[last:])
        new_text = "".join(out)
    else:
        new_text = text
    errors = self_check(text, new_text)
    if errors:
        raise ValueError("label unique-ification self-check failed: " + "; ".join(errors[:5]))
    remaining_shadowed, unbound_refs = _remaining_stats(new_text)
    return new_text, {"decls": len(decls), "refs": len(refs), "renamed": renamed,
                      "remaining_shadowed": remaining_shadowed,
                      "unbound_refs": unbound_refs}


def self_check(old_text, new_text):
    errors = []
    _, decls, refs = analyze(new_text)
    by_orig = {}
    for d in decls:
        by_orig.setdefault(d["orig"], []).append(d)
    for d in decls:
        if any(e is not d and e["body_frame"] in d["frames"]
               for e in by_orig[d["orig"]]):
            errors.append(f"still shadowed: '{d['orig']} at token {d['tok']}")
    _, _, old_refs = analyze(old_text)
    unbound_before = sum(1 for r in old_refs if r["decl"] is None)
    unbound_after = sum(1 for r in refs if r["decl"] is None)
    if unbound_after > unbound_before:
        errors.append(f"unbound refs grew {unbound_before} -> {unbound_after}")
    if len(tokenize(old_text)) != len(tokenize(new_text)):
        errors.append("token count changed")
    return errors


def main(argv):
    check = "--check" in argv
    files = [a for a in argv if a != "--check"]
    if not files:
        print(__doc__)
        return 2
    rc = 0
    for name in files:
        p = Path(name)
        text = p.read_text(encoding="utf-8", errors="surrogateescape")
        try:
            new_text, stats = uniqueify_labels(text)
        except ValueError as e:
            print(f"{name}: {e}")
            rc = 1
            continue
        print(f"{name}: decls={stats['decls']} refs={stats['refs']} renamed={stats['renamed']} remaining_shadowed={stats['remaining_shadowed']} unbound_refs={stats['unbound_refs']}")
        if check:
            if new_text != text:
                rc = 1
        elif new_text != text:
            p.write_text(new_text, encoding="utf-8", errors="surrogateescape")
    return rc


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
