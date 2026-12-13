#!/usr/bin/env python3
"""Normalise cpp2rust (unsafe model) output into a standalone Rust module.

The unsafe model emits a fixed prelude, `libc::*` names, `libcc2rs` derives and
`postfix_inc`/`postfix_dec` helper calls. For small, dependency-free modules we
strip what is unused and map the remainder onto `std`:

  * drop the cpp2rust prelude (libc, libcc2rs, BTreeMap, io, rc)
  * `libc::c_void` / `libc::c_char` -> `std::ffi::{c_void, c_char}`
  * drop derives, attributes and trait impls that only exist for cpp2rust's
    runtime (`*Unsafe`, `#[cpp_from]`, `#[cpp_into]`, `zero_init`)
  * `postfix_inc` / `postfix_dec` are provided by `crate::postfix`

`zero_init()` is replaced with `std::mem::zeroed()`, which has the same
semantics for the generated `#[repr(C)]` types.

Usage: normalize_cpp2rust.py RAW.rs OUT.rs [--hierarchy MANIFEST.json]
"""
import argparse
import json
import re
import sys
from pathlib import Path

DROP_DERIVES = {
    "VaArg",
    "FnPtrArg",
    "ZeroInitializationUnsafe",
    "TriviallyDefaultConstructibleUnsafe",
    "TriviallyCopyableUnsafe",
    "DestructibleUnsafe",
    "MemberwiseUnsafe",
    "CopyConstructibleUnsafe",
    "MovableUnsafe",
    "SwappableUnsafe",
    "DefaultInitializableUnsafe",
    "CopyableUnsafe",
    "DefaultConstructibleUnsafe",
    "CppFromUnsafe",
    "CppIntoUnsafe",
    "MoveConstructibleUnsafe",
    "MoveAssignableUnsafe",
    "CopyAssignableUnsafe",
}

# Runtime traits that only exist to support cpp2rust's callable/conversion
# machinery. Their impls are dropped with the trait name in `DROP_IMPL_TRAITS`.
DROP_IMPL_TRAITS = {
    "DefaultConstructibleUnsafe",
    "CopyConstructibleUnsafe",
    "MovableUnsafe",
    "SwappableUnsafe",
    "DestructibleUnsafe",
    "CopyableUnsafe",
    "DefaultInitializableUnsafe",
    "MoveConstructibleUnsafe",
    "MoveAssignableUnsafe",
    "CopyAssignableUnsafe",
    "LessThanComparableUnsafe",
    "PartiallyOrderedWithUnsafe",
    "WeaklyEqualityComparableWithUnsafe",
}

# Operator helper calls cpp2rust lowers through its runtime traits. The
# arguments are raw pointers to `#[repr(C)] Copy` types, so the plain operator
# on the pointed-to values is the same comparison.
# Operator helper calls cpp2rust lowers through its runtime traits. The
# arguments span several lines and contain block expressions, so they are
# rewritten structurally rather than with a regex. Each argument evaluates to a
# pointer (`&(*{...})`, `&raw const (*x)`, or a bare `*const T` parameter), so
# the rewrite dereferences it once and compares the values.
COMPARISON_CALLS = {
    "LessThanComparableUnsafe::less": "<",
    "PartiallyOrderedWithUnsafe::less": "<",
    "PartiallyOrderedWithUnsafe::greater": ">",
    "PartiallyOrderedWithUnsafe::greater_equal": ">=",
    "PartiallyOrderedWithUnsafe::less_equal": "<=",
    "WeaklyEqualityComparableWithUnsafe::equal": "==",
    "WeaklyEqualityComparableWithUnsafe::not_equal": "!=",
}

# Symbols implemented in assembly (or otherwise outside the translated
# closure). A call survives translation but no definition is emitted, so the
# module needs an extern declaration to link. Everything here is a *known* gap
# recorded at link time.
ASM_SYMBOLS = [
    ("LCW_Comp", "(source: *const c_void, dest: *mut c_void, length: i32) -> i32"),
]


PRELUDE_RE = re.compile(
    r"\A\s*(?:extern crate (?:libc|libcc2rs);\s*|use (?:libc|libcc2rs)::\*;\s*"
    r"|use std::(?:collections::BTreeMap|io::\{[^}]*\}|io::prelude::\*|os::fd::\{[^}]*\}|rc::\{[^}]*\}|rc::Rc);\s*)+",
    re.MULTILINE,
)


def strip_derives(text: str) -> str:
    def repl(match: re.Match) -> str:
        attrs = [a.strip() for a in match.group(1).split(",") if a.strip()]
        keep = [a for a in attrs if a not in DROP_DERIVES]
        return f"#[derive({', '.join(keep)})]" if keep else ""

    return re.sub(r"#\[derive\(([^)]*)\)\]", repl, text)


def strip_cpp_attributes(text: str) -> str:
    text = re.sub(r"#\[cpp_(?:from|into)\([^\]]*\)\]\s*", "", text)
    # `memberwise(copy_assign)` and friends describe cpp2rust's own copy/assign
    # lowering, which is already the Rust default for `Copy` types.
    text = re.sub(r"#\[memberwise\([^\]]*\)\]\s*", "", text)
    # `#[destroy]` marks a field whose destructor the runtime would call.
    # Translated types here are plain data, so the marker is inert.
    text = re.sub(r"#\[destroy\]\s*", "", text)
    # `DestructibleUnsafe::destroy(p)` is cpp2rust's spelling of `delete p`, and
    # it always precedes the `drop(Box::from_raw(p))` the normalizer generates
    # for the same statement. The impls for the trait are dropped with the rest
    # of the runtime, so the call is removed rather than left dangling.
    # The argument can span lines and its own `;` is the statement's, which
    # `[^;]*` would stop short of, so the argument is walked by parentheses
    # instead: a `delete` of a static's initialiser registers that destructor
    # through a multi-line `force_mut(...)` call.
    while True:
        match = re.search(r"DestructibleUnsafe::destroy\s*\(", text)
        if match is None:
            break
        depth = 0
        i = match.end() - 1
        while i < len(text):
            if text[i] == "(":
                depth += 1
            elif text[i] == ")":
                depth -= 1
                if depth == 0:
                    break
            i += 1
        end = i + 1
        while end < len(text) and text[end] in " \t\r\n":
            end += 1
        if end < len(text) and text[end] == ";":
            end += 1
        text = text[:match.start()] + text[end:]
    return text


def find_block_end(text: str, open_brace: int) -> int:
    """Return the index just past the `}` matching the `{` at open_brace.

    String and character literals are skipped: a `'{'` inside a quoted spelling
    (a format string, a `match` pattern) is data, not a brace, and counting it
    desynchronises every block boundary after it.
    """
    depth = 0
    i = open_brace
    while i < len(text):
        ch = text[i]
        if ch == '"':
            i += 1
            while i < len(text) and text[i] != '"':
                if text[i] == "\\":
                    i += 1
                i += 1
            i += 1
            continue
        if ch == "'" and i + 2 < len(text) and text[i + 2] == "'":
            i += 3
            continue
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    raise ValueError("unbalanced braces")


def strip_runtime_impls(text: str) -> str:
    pattern = re.compile(
        r"\bimpl\s+(" + "|".join(map(re.escape, DROP_IMPL_TRAITS)) + r")\s+for\s+",
    )
    while True:
        match = pattern.search(text)
        if match is None:
            return text
        brace = text.find("{", match.end())
        if brace == -1:
            raise ValueError("impl without body")
        end = find_block_end(text, brace)
        # Consume the trailing newline so no blank gap is left behind.
        if end < len(text) and text[end] == "\n":
            end += 1
        text = text[: match.start()] + text[end:]


# cpp2rust marks a base-class relationship with an empty `unsafe impl Base for
# Derived {}` block. Where the base is an interface with no data members the
# methods have already been flattened onto the derived type, so the marker is
# inert and the block is dropped. (Where the base *has* data members cpp2rust
# silently drops them — that is the documented unsupported case, and it shows up
# as missing fields rather than as this marker.)
INHERITANCE_MARKER_RE = re.compile(
    r"^[ \t]*unsafe impl \w+ for \w+ \{\}[ \t]*\n", re.MULTILINE
)


# cpp2rust's `goto_block!` lowers C labels/gotos. It expands to its argument,
# which is already valid Rust (labelled blocks), so route it to the identity
# macro `cnc_support` exports rather than leaving an undefined macro call.
def _rust_skip_noncode(text: str, i: int):
    """Index just past the string/comment/char literal at `i`, else None.

    Lifetimes/labels (`'a`) are code, not char literals, and return None.
    """
    n = len(text)
    if text.startswith("//", i):
        j = text.find("\n", i)
        return n if j < 0 else j
    if text.startswith("/*", i):
        depth, j = 1, i + 2
        while j < n and depth:
            if text.startswith("/*", j):
                depth += 1
                j += 2
            elif text.startswith("*/", j):
                depth -= 1
                j += 2
            else:
                j += 1
        return j
    # Raw / byte strings: r".." r#".."#, br#".."#, b".."
    if text[i] in "rb" and (i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_")):
        j = i + (2 if text.startswith("br", i) else 1)
        if text[i] == "b" and j < n and text[j] == '"':
            j += 1
            while j < n:
                if text[j] == "\\":
                    j += 2
                    continue
                if text[j] == '"':
                    return j + 1
                j += 1
            return n
        hashes = 0
        while j < n and text[j] == "#":
            hashes += 1
            j += 1
        if j < n and text[j] == '"':
            close = '"' + "#" * hashes
            k = text.find(close, j + 1)
            return n if k < 0 else k + len(close)
    if text[i] == '"':
        j = i + 1
        while j < n:
            if text[j] == "\\":
                j += 2
                continue
            if text[j] == '"':
                return j + 1
            j += 1
        return n
    if text[i] == "'":
        if i + 1 < n and text[i + 1] == "\\":
            j = i + 2
            while j < n and text[j] != "'":
                j += 1
            return j + 1 if j < n else n
        if i + 2 < n and text[i + 2] == "'" and text[i + 1] != "'":
            return i + 3
    return None


def _matching_brace_end(text: str, open_brace: int) -> int:
    depth, i = 0, open_brace
    while i < len(text):
        skipped = _rust_skip_noncode(text, i)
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


def _fn_body_spans(text: str):
    """(start, end) spans of every `fn` body, nested fns included."""
    spans = []
    i, n = 0, len(text)
    while i < n:
        skipped = _rust_skip_noncode(text, i)
        if skipped is not None:
            i = skipped
            continue
        if (
            text.startswith("fn", i)
            and (i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_"))
            and (i + 2 >= n or not (text[i + 2].isalnum() or text[i + 2] == "_"))
        ):
            j, depth, brace = i + 2, 0, -1
            while j < n:
                skipped = _rust_skip_noncode(text, j)
                if skipped is not None:
                    j = skipped
                    continue
                c = text[j]
                if c in "([":
                    depth += 1
                elif c in ")]":
                    depth -= 1
                elif depth == 0 and c == "{":
                    brace = j
                    break
                elif depth == 0 and c in ";}":
                    break
                j += 1
            if brace >= 0:
                spans.append((brace, _matching_brace_end(text, brace)))
                i = brace + 1
                continue
            i += 2
            continue
        i += 1
    return spans


def _noncode_spans(text: str):
    """(start, end) spans of strings/comments/char literals in `text`."""
    spans = []
    i, n = 0, len(text)
    while i < n:
        skipped = _rust_skip_noncode(text, i)
        if skipped is not None:
            spans.append((i, skipped))
            i = skipped
        else:
            i += 1
    return spans


def strip_goto_block(text: str) -> str:
    text = text.replace("goto_block!", "crate::goto_block!")
    text = re.sub(r"(?<![\w:.])goto!", "crate::goto!", text)
    # goto_block! declares block labels, and goto!('label) forward-jumps into
    # the labelled block. `continue` can only target a `loop`, so a label that
    # is *actually jumped to* must be promoted to a labelled loop; falling off
    # its end exits it, which is the "no jump taken" case.
    #
    # Promoting every label is wrong: cpp2rust also emits plain labelled blocks
    # for loop bodies (`'for_body: { ... }`), and turning one of those into a
    # `loop` deletes its exit condition -- an infinite loop that runs the body
    # until it writes past the end of an array. Only jump targets are promoted,
    # and only within the function that jumps to them: the same label name in
    # another function is a plain block there and must stay one. Matches
    # inside strings/comments are not jumps or declarations.
    goto_re = re.compile(r"crate::goto!\('([A-Za-z_][A-Za-z0-9_]*)\)")
    decl_re = re.compile(r"(?<![\w])'([A-Za-z_][A-Za-z0-9_]*): \{")
    spans = _fn_body_spans(text)
    noncode = _noncode_spans(text)

    def in_noncode(pos: int) -> bool:
        return any(start <= pos < end for start, end in noncode)

    def scope_of(pos: int):
        best = None
        for idx, (start, end) in enumerate(spans):
            if start <= pos < end and (
                best is None or end - start < spans[best][1] - spans[best][0]
            ):
                best = idx
        return best  # None: outside any fn body (its own scope)

    jumped = {}
    for match in goto_re.finditer(text):
        if not in_noncode(match.start()):
            jumped.setdefault(scope_of(match.start()), set()).add(match.group(1))
    if not jumped:
        return text
    out, last = [], 0
    for match in decl_re.finditer(text):
        if not in_noncode(match.start()) and match.group(1) in jumped.get(scope_of(match.start()), ()):
            out.append(text[last:match.start()])
            out.append("'" + match.group(1) + ": loop {")
            last = match.end()
    out.append(text[last:])
    return "".join(out)


def strip_inheritance_markers(text: str) -> str:
    """Flatten the base/derived relationship cpp2rust leaves behind.

    cpp2rust emits a base-class relationship in two shapes:

        unsafe impl Straw for BufferStraw {}                  -- empty marker
        unsafe impl Straw for BufferStraw { fn Get(...) {} }  -- the overrides

    Neither is valid Rust when `Straw` is a struct rather than a trait. The
    overrides are the payload the derived type needs, so both become a plain
    `impl Derived`. The base/derived pairs are collected on the way through so
    the caller can also hoist the base's fields.
    """
    pairs = list(dict.fromkeys(re.findall(r"unsafe impl (\w+) for (\w+) \{", text)))
    text = re.sub(r"unsafe impl (\w+) for (\w+) \{", r"impl \2 {", text)
    text = re.sub(r"^[ \t]*impl \w+ \{\}[ \t]*\n", "", text, flags=re.MULTILINE)
    text = INHERITANCE_MARKER_RE.sub("", text)
    return text, pairs


def _deref_argument(expr: str) -> str:
    expr = expr.strip()
    if expr.startswith("&raw const ("):
        inner = expr[len("&raw const ("):-1]
        return f"({inner})"
    if expr.startswith("&"):
        inner = expr[1:].strip()
        if inner.startswith("(") and inner.endswith(")"):
            return inner
        return f"(*({inner}))" if inner[0] != "(" else inner
    return f"(*({expr}))"


# Operator helper calls cpp2rust lowers through its runtime traits. The
# arguments span several lines and contain block expressions, so they are
# rewritten structurally rather than with a regex. Each argument evaluates to a
# pointer (`&(*{...})`, `&raw const (*x)`, or a bare `*const T` parameter), so
# the rewrite dereferences it once and compares the values.
COMPARISON_CALLS = {
    "LessThanComparableUnsafe::less": "<",
    "PartiallyOrderedWithUnsafe::less": "<",
    "PartiallyOrderedWithUnsafe::greater": ">",
    "PartiallyOrderedWithUnsafe::greater_equal": ">=",
    "PartiallyOrderedWithUnsafe::less_equal": "<=",
    "WeaklyEqualityComparableWithUnsafe::equal": "==",
    "WeaklyEqualityComparableWithUnsafe::not_equal": "!=",
}


def strip_comparison_helpers(text: str) -> str:
    for name, operator in COMPARISON_CALLS.items():
        start = text.find(name + "(")
        while start != -1:
            open_index = start + len(name)
            try:
                close = _matching_paren(text, open_index)
            except ValueError:
                break
            args = _split_top_level(text[open_index + 1:close])
            if len(args) != 2:
                break
            rewritten = (
                f"({_deref_argument(args[0])}) {operator} ({_deref_argument(args[1])})"
            )
            text = text[:start] + rewritten + text[close + 1:]
            start = text.find(name + "(")
    text = re.sub(r"assign_unsafe!\((.+)\)\s*;?\s*$", r"\1;", text, flags=re.M)
    return text


def _matching_paren(text: str, open_index: int) -> int:
    depth = 0
    for i in range(open_index, len(text)):
        if text[i] == "(":
            depth += 1
        elif text[i] == ")":
            depth -= 1
            if depth == 0:
                return i
    raise ValueError("unbalanced parentheses")


def _split_top_level(args: str) -> list[str]:
    parts, depth, start = [], 0, 0
    for i, ch in enumerate(args):
        if ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth -= 1
        elif ch == "," and depth == 0:
            parts.append(args[start:i])
            start = i + 1
    parts.append(args[start:])
    return [p.strip() for p in parts if p.strip()]




# cpp2rust emits its own wrappers for the C library calls a module makes, with
# a per-call-site numeric suffix. Rename them to the `cnc_support::libcshim`
# functions so the translated module needs no external crates.
LIBC_SHIM_RENAMES = {
    "isspace": "cnc_isspace",
    "isdigit": "cnc_isdigit",
    "isxdigit": "cnc_isxdigit",
    "isalpha": "cnc_isalpha",
    "isalnum": "cnc_isalnum",
    "isupper": "cnc_isupper",
    "islower": "cnc_islower",
    "atoi": "cnc_atoi",
    "strlen": "cnc_strlen",
    "strncpy": "cnc_strncpy",
    "snprintf": "cnc_snprintf",
    "sprintf": "cnc_sprintf",
    "vsprintf": "cnc_vsprintf",
    "memcpy": "cnc_memcpy",
    "memset": "cnc_memset",
    "memmove": "cnc_memmove",
    "bsearch": "cnc_bsearch",
    "free": "cnc_free",
    "malloc_usable_size": "cnc_malloc_usable_size",
    "qsort": "cnc_qsort",
    "strdup_unsafe": "cnc_strdup",
    "tolower": "cnc_tolower",
    "strcpy": "cnc_strcpy",
    "strcat": "cnc_strcat",
    "strncat": "cnc_strncat",
    "strchr": "cnc_strchr",
    "strcmp": "cnc_strcmp",
    "strncmp": "cnc_strncmp",
    "strstr": "cnc_strstr",
}


def strip_libc_calls(text: str) -> str:
    for old, new in LIBC_SHIM_RENAMES.items():
        text = re.sub(rf"(?<![\w:])(?:libc::)?{old}_\d+\(", f"{new}(", text)
        text = re.sub(rf"(?<![\w:])libc::{old}\(", f"{new}(", text)
        # Some libraries' names are emitted bare, with no numeric suffix and no
        # `libc::` prefix (`strdup_unsafe` is cpp2rust's spelling of `strdup`).
        # The bare spelling is only safe for the names that are never a module's
        # own function, which the mapping's keys are not: every one of them is a
        # C library name, and a module's own function of the same name would be
        # numbered.
        text = re.sub(rf"(?<![\w:]){old}\(", f"{new}(", text)
    return text


def _rewrite_calls(text: str, name: str, rewrite) -> None:
    """Replace every `name(...)` call by applying `rewrite(args)` to its arguments.

    Uses paren matching rather than a regex, so arguments may span lines and
    contain nested parenthesised or braced expressions.
    """
    token = name + "("
    start = text.find(token)
    while start != -1:
        open_index = start + len(name)
        close = _matching_paren(text, open_index)
        args = _split_top_level(text[open_index + 1:close])
        replacement = rewrite(args)
        if replacement is None:
            start = text.find(token, start + 1)
            continue
        text = text[:start] + replacement + text[close + 1:]
        start = text.find(token)
    return text


# `DefaultConstructibleUnsafe::default_constructor(&raw mut x)` runs the type's
# default constructor; the impl it lived in has been dropped, so inline the one
# statement it performed (zero the storage).
def strip_default_constructor(text: str) -> str:
    # `let mut __v: fixed = zeroed();` already zeroes the storage, which is what
    # the dropped default-constructor impl did, so the call is a no-op.
    return re.sub(
        r"DefaultConstructibleUnsafe::default_constructor\([^;]*\)\s*;", "", text
    )


# `assign_unsafe!(expr)` is a plain assignment. The expression spans many lines
# and contains nested braces, so find the macro's arguments structurally (the
# line-anchored regex silently misses them and leaves the macro undefined).
def strip_assign_unsafe(text: str) -> str:
    token = "assign_unsafe!("
    start = text.find(token)
    while start != -1:
        open_index = start + len(token) - 1
        try:
            close = _matching_paren(text, open_index)
        except ValueError:
            break
        text = text[:start] + text[open_index + 1:close] + text[close + 1:]
        start = text.find(token)
    return text


# cpp2rust numbers a definition (`Type::to_X_3`) when the same name is overloaded
# or converted, but leaves call sites unnumbered (`Type::to_X`). Rewrite any call
# site that has no matching definition to the numbered one that does. This is
# generic and mechanical: it only fires when the plain name is undefined and
# exactly one numbered variant exists.
def resolve_numbered_anon_consts(text: str) -> str:
    """Rewrite references to an `anon_N_NAME` that was never defined.

    cpp2rust numbers anonymous enums per translation unit; when a closure
    carries several TUs that each contribute an anonymous enum, a use can keep
    a stale number (`anon_0_SA` while the definition is `anon_2_SA`). Rewrite
    references for which no definition exists to the defined one, but only when
    exactly one definition of that name exists -- never when it is ambiguous.
    """
    changed = True
    while changed:
        changed = False
        for match in re.finditer(r"\banon_(\d+)_(\w+)\b", text):
            stale, name = match.group(1), match.group(2)
            defined = re.findall(rf"pub const anon_(\d+)_" + re.escape(name) + r"\b", text)
            if stale in defined:
                continue
            unique = sorted(set(defined))
            if len(unique) != 1:
                continue
            stale_ref = f"anon_{stale}_{name}"
            text = text.replace(stale_ref, f"anon_{unique[0]}_{name}", 1)
            changed = True
            break
    return text


def resolve_numbered_definitions(text: str) -> str:
    changed = True
    while changed:
        changed = False
        for match in re.finditer(r"(\w+)::(\w+)\(", text):
            type_name, ident = match.group(1), match.group(2)
            plain = f"{type_name}::{ident}("
            if f"fn {ident}(" in text or f"fn {ident}<" in text:
                pass
            # Is the plain name defined anywhere as a method of that type?
            defined = re.search(rf"fn {re.escape(ident)}\s*\(", text)
            if defined:
                continue
            numbered = re.findall(
                rf"fn {re.escape(ident)}_(\d+)\s*\(", text
            )
            if len(set(numbered)) == 1:
                replacement = f"{type_name}::{ident}_{numbered[0]}("
                text = text.replace(plain, replacement, 1)
                changed = True
                break
    return text


# cpp2rust lowers `*--ptr` (and `*++ptr`) as `*(*ptr.prefix_dec())`, with a
# doubled dereference. The prefix helper already returns the new pointer value,
# so the inner star is a bug: it dereferences a pointer and then dereferences
# the resulting value. Collapse it.
PREFIX_DEREF_RE = re.compile(
    r"\*\(\s*\*\s*(\w+)\.prefix_(dec|inc)\(\)\s*\)"
)
# `(*x.prefix_dec())` and `(*(*x).prefix_inc())` are the same lowering with the
# stars in the other order, so route them through the helper as well.
PREFIX_DEREF_ALT_RES = [
    # `*x.prefix_dec()` — a scalar with a spurious dereference. cpp2rust also
    # emits the whitespace-padded form `* x .prefix_dec()`, which the same
    # pattern must catch (lzo's `while (--t > 0)` loops are the case in point).
    (re.compile(r"\*\s*(\w+)\s*\.prefix_(dec|inc)\(\)"), r"(\1.prefix_\2_deref())"),
    # `*(*x).prefix_inc()` — the stars grouped the other way round.
    (
        re.compile(r"\*\(\*(\w+)\)\.prefix_(dec|inc)\(\)"),
        r"(\1.prefix_\2_deref())",
    ),
]
# And the scalar form: cpp2rust emits `*(*x.prefix_dec())` where the C++ was
# `*--x` on a value, which needs no dereference at all.
PREFIX_DEREF_BARE_RE = re.compile(r"\*\(\s*\*\s*(\w+\.prefix_(?:dec|inc)\(\))\s*\)")


def strip_double_prefix_deref(text: str) -> str:
    text = PREFIX_DEREF_RE.sub(r"(\1.prefix_\2_deref())", text)
    for pattern, replacement in PREFIX_DEREF_ALT_RES:
        text = pattern.sub(replacement, text)

    # The helper returns a value, so it cannot be assigned to. `*--x = v` needs
    # the pointer form, which is a place: restore it on the left of an `=`.
    for op in ("dec", "inc"):
        # Allow the extra parentheses cpp2rust wraps the operand in.
        text = re.sub(
            rf"\(+(\w+)\.prefix_{op}_deref\(\)\)+\s*=",
            rf"*(\1.prefix_{op}()) =",
            text,
        )
    return text


def strip_runtime_macros(text: str) -> str:
    """Replace the two libcc2rs copy-construction macros with plain `std::ptr`.

    `object_unsafe!(temp, Type, src)` builds a local `Type` from `src`, and
    `ConstructFromUnsafe::construct_from(dst, &value)` copies it out. The types
    involved are `#[repr(C)] Copy` structs, so `std::ptr::read` / `std::ptr::write`
    are exactly the same operations.
    """
    text = re.sub(
        r"object_unsafe!\(\s*(\w+)\s*,\s*([\w:]+(?:<[^>]*>)?)\s*,\s*([^;]+?)\)\s*;",
        r"let mut \1: \2 = unsafe { std::ptr::read(\3) };",
        text,
    )
    # `object_unsafe!(name, Type::method(args))` zero-initialises the local and
    # then runs the named constructor.
    def construct_call(match: re.Match) -> str:
        name, path, args = match.group(1), match.group(2), match.group(3)
        # `object_unsafe!(local, Type::ctor(args))` zero-initialises `local` and
        # then runs `Type::ctor` on it: the libcc2rs shape is
        # `$ty::$ctor(&raw mut $name, $($args),*)`.
        type_name, sep, ctor = path.rpartition("::")
        if not sep:
            # `Type(args)` with no explicit constructor: libcc2rs calls
            # `Type::construct`.
            type_name, ctor = path, "construct"
        return (
            f"let mut {name}: {type_name} = std::mem::zeroed();\n    "
            f"{type_name}::{ctor}(&raw mut {name}, {args});"
        )

    # Balanced scan (args may contain nested calls with parens).
    def _expand_object_unsafe(s):
        out = []
        i = 0
        needle = "object_unsafe!("
        while True:
            j = s.find(needle, i)
            if j < 0:
                out.append(s[i:])
                break
            k = j + len(needle)
            m = re.match(r"\s*(\w+)\s*,\s*([\w:]+)\(", s[k:])
            if not m:
                out.append(s[i:j + len(needle)])
                i = j + len(needle)
                continue
            name, path = m.group(1), m.group(2)
            args_start = k + m.end()
            depth = 1
            q = args_start
            while q < len(s) and depth > 0:
                if s[q] == "(":
                    depth += 1
                elif s[q] == ")":
                    depth -= 1
                q += 1
            # q is past the ctor-call close; expect macro close + semicolon.
            args = s[args_start:q - 1]
            r = q
            while r < len(s) and s[r] in " \t\n\r":
                r += 1
            if r >= len(s) or s[r] != ")":
                out.append(s[i:j + len(needle)])
                i = j + len(needle)
                continue
            r += 1
            while r < len(s) and s[r] in " \t\n\r":
                r += 1
            if r < len(s) and s[r] == ";":
                r += 1
            out.append(s[i:j])
            out.append(construct_call(type("M", (), {"group": lambda self, n, _n=name, _p=path, _a=args: (_n, _p, _a)[n - 1]})()))
            i = r
        return "".join(out)
    text = _expand_object_unsafe(text)
    # `object_unsafe!(name, Type)` (no initialiser) is a zero-initialised local.
    # The type must be a bare name: a qualified `Type::method(...)` is handled
    # by the rule above, and matching it here would mangle it.
    text = re.sub(
        r"object_unsafe!\(\s*(\w+)\s*,\s*([A-Za-z_]\w*(?:<[^>]*>)?)\s*\)\s*;",
        r"let mut \1: \2 = std::mem::zeroed();",
        text,
    )

    def construct_from(args: list[str]):
        if len(args) != 2:
            return None
        dst, src = args[0], args[1]
        if src.startswith("&(") and src.endswith(")"):
            src = src[2:-1]
        elif not src.startswith(("*", "&")):
            # A bare `*const T` / `*mut T` argument: copy the pointed-to value.
            src = f"*{src}"
        # `std::ptr::write(dst, *src)` moves out of `*src`, which the compiler
        # rejects for any struct that does not implement `Copy`. These are
        # `#[repr(C)]` PODs, so a bitwise copy is exactly the C++ copy
        # construction; `std::ptr::copy` expresses it without the move check.
        m = re.fullmatch(r"\*(\w+)", src)
        if m:
            return f"std::ptr::copy({m.group(1)}, {dst}, 1);"
        return f"std::ptr::write({dst}, {src});"

    text = _rewrite_calls(text, "ConstructFromUnsafe::construct_from", construct_from)

    # The same move-out shape arrives directly from cpp2rust for
    # copy-constructing members (`std::ptr::write(&raw mut (*this).Field,
    # *buffer);`), with the same resolution.
    text = re.sub(
        r"std::ptr::write\(\s*(&raw mut \([^)]+\))\s*,\s*\*(\w+)\s*\)",
        r"std::ptr::copy(\2, \1, 1)",
        text,
    )
    return text


def hoist_base_fields(text: str, pairs) -> str:
    """Copy a base class's fields into every derived struct.

    cpp2rust drops a base class's data members from a derived struct -- the
    documented unsupported case -- while *keeping* the derived methods that use
    them. The result compiles by accident when nothing touches the base's state
    and silently misbehaves when something does. This performs the flatten at the
    Rust level: copy the base's fields into each derived struct.

    The base/derived pairs are recovered from the struct bodies: a struct's
    fields are hoisted into another struct that lacks them. Only names the
    derived struct does not already declare are copied, so a derived class that
    shadows one keeps its own.

    Fixpoint: a base that is itself derived gains its own base's fields when
    hoisted, so a single pass leaves grandchildren short. Recompute the
    structs from the updated text each iteration until nothing is added,
    capped at chain depth + 1 iterations; exceeding the cap means a cycle.
    A field arriving from two bases with different type lines is a diamond
    conflict and raises; the same line from two bases dedupes to one copy.
    A missing base struct raises rather than silently skipping the hoist.
    """
    def parse_structs(body_text: str) -> dict:
        structs = {}
        for match in re.finditer(r"pub struct (\w+) \{", body_text):
            name = match.group(1)
            brace = match.end() - 1
            depth = 0
            for i in range(brace, len(body_text)):
                if body_text[i] == "{":
                    depth += 1
                elif body_text[i] == "}":
                    depth -= 1
                    if depth == 0:
                        structs[name] = body_text[brace + 1:i]
                        break
        return structs

    def names(body: str) -> set:
        return set(re.findall(r"^\s*(?:pub\s+)?(\w+)\s*:", body, re.M))

    def field_lines(body: str) -> dict:
        out = {}
        for line in body.splitlines():
            m = re.match(r"\s*(pub\s+)?(\w+)\s*:", line)
            if m:
                out[m.group(2)] = line.strip().rstrip(",")
        return out

    # Only an actual base contributes fields: `pairs` holds the
    # (base, derived) relationships cpp2rust emitted, in first-seen order.
    bases_of = {}
    for base, derived in pairs:
        lst = bases_of.setdefault(derived, [])
        if base not in lst:
            lst.append(base)
    if not bases_of:
        return text

    def chain_depth(name: str, visiting: frozenset) -> int:
        if name in visiting:
            raise ValueError(
                f"hoist_base_fields: inheritance cycle involving {name!r}"
            )
        bases = bases_of.get(name, [])
        if not bases:
            return 0
        return 1 + max(
            chain_depth(b, visiting | {name}) for b in bases
        )

    cap = max(chain_depth(d, frozenset()) for d in bases_of) + 1

    for _iteration in range(cap):
        structs = parse_structs(text)
        if len(structs) < 2 and bases_of:
            # Still validate bases below; fall through with what we have.
            pass
        total_added = 0
        for derived, base_names in bases_of.items():
            for base in base_names:
                if base not in structs:
                    raise ValueError(
                        f"hoist_base_fields: missing base struct {base!r} "
                        f"for derived {derived!r}"
                    )
            if derived not in structs:
                continue
            have = names(structs[derived])
            # Collect every base's fields first so a diamond conflict is
            # caught even after the field was hoisted in an earlier pass.
            from_bases = {}
            for base in base_names:
                for field, line in field_lines(structs[base]).items():
                    if field in from_bases and from_bases[field] != line:
                        raise ValueError(
                            f"hoist_base_fields: diamond conflict for field "
                            f"{field!r} in derived {derived!r}: "
                            f"{from_bases[field]!r} vs {line!r} (base {base!r})"
                        )
                    from_bases[field] = line
            additions = [
                line for field, line in from_bases.items() if field not in have
            ]
            if not additions:
                continue
            total_added += len(additions)
            # Insert the hoisted fields right after the derived struct's
            # opening brace, so no existing text is rewritten. Base fields
            # land at the top, ahead of the derived struct's own fields.
            marker = f"pub struct {derived} {{"
            at = text.index(marker) + len(marker)
            text = text[:at] + "\n    " + ",\n    ".join(additions) + ",\n" + text[at:]
        if total_added == 0:
            return text
    raise ValueError(
        "hoist_base_fields: exceeded fixpoint cap "
        f"({cap} iterations); inheritance cycle suspected"
    )

# Constructors cpp2rust lowers under these names are never cloned onto a
# derived type: a derived constructor is its own, and cloning the base's
# would silently replace it.
REBIND_SKIP_PREFIXES = ("construct", "new", "from_raw", "default_constructor")


def _inherent_impl_blocks(text: str):
    """(type_name, start, end, brace) for each inherent `impl T { ... }`."""
    blocks = []
    pattern = re.compile(r"^[ \t]*impl\s+(?:<[^>]*>\s+)?(\w+)\s*\{", re.MULTILINE)
    for match in pattern.finditer(text):
        brace = text.find("{", match.start())
        blocks.append((match.group(1), match.start(),
                       find_block_end(text, brace), brace))
    return blocks


def _self_impl_blocks(text: str, name: str):
    """(start, end) of every impl block whose Self type is `name`.

    Covers inherent `impl name { ... }` and trait impls
    `impl Trait for name { ... }` / `unsafe impl Trait for name { ... }`
    (the translator lowers virtual overrides into trait impls, and their
    bodies reference the struct's fields exactly like inherent methods).
    """
    blocks = []
    for pattern in (re.compile(r"^[ \t]*impl\s+(?:<[^>]*>\s+)?(\w+)\s*\{",
                               re.MULTILINE),
                    re.compile(r"^[ \t]*(?:unsafe\s+)?impl\s+(?:<[^>]*>\s+)?"
                               r"[\w:<>]+\s+for\s+(\w+)\s*\{", re.MULTILINE)):
        for match in pattern.finditer(text):
            if match.group(1) != name:
                continue
            brace = text.find("{", match.start())
            blocks.append((match.start(), find_block_end(text, brace)))
    return sorted(set(blocks))


def rebind_methods(text: str, pairs) -> str:
    """Clone base methods onto derived types for concrete hierarchy pairs.

    cpp2rust drops a non-virtual base's methods from the derived type (the
    marker impl carries no overrides), so a derived-typed call lowered as
    `Base::Method(&raw mut (*d))` has no `Derived` method to land on. For
    each (base, derived) pair, clone every inherent base method the derived
    impl does not already define (overrides win; constructors are skipped),
    then rewrite qualified calls to cloned methods from `Base::Name(` to
    `Derived::Name(`.

    The call rewrite is global for cloned names: a call genuinely made on a
    base-typed receiver through the same qualified spelling would be
    rebound too. That is the documented risk of this pass; it is opt-in via
    `--hierarchy`, and the cloned method body is identical either way, so
    the only breakage is a receiver whose type is exactly the base.
    """
    pairs = [(b, d) for b, d in pairs if b != d]
    cloned_calls = []
    for _iteration in range(len(pairs) + 1):
        changed = False
        for base, derived in pairs:
            base_members = {}
            derived_have = set()
            derived_block = None
            for type_name, start, end, brace in _inherent_impl_blocks(text):
                if type_name not in (base, derived):
                    continue
                members = split_impl_members(text[brace + 1:end - 1])
                if type_name == base:
                    for member_name, member_text in members:
                        base_members[member_name] = member_text
                else:
                    derived_have.update(n for n, _ in members)
                    if derived_block is None:
                        derived_block = (start, end)
            clones = [
                (n, t) for n, t in base_members.items()
                if n not in derived_have
                and not n.startswith(REBIND_SKIP_PREFIXES)
                and not n.startswith("__")
            ]
            if not clones:
                continue
            joined = "\n".join(t.rstrip() for _, t in clones)
            if derived_block is not None:
                at = derived_block[1] - 1
                text = text[:at] + joined + "\n" + text[at:]
            else:
                struct = re.search(rf"pub struct {re.escape(derived)} \{{", text)
                if not struct:
                    continue
                at = find_block_end(text, struct.end() - 1)
                text = (text[:at] + f"\nimpl {derived} {{\n{joined}\n}}\n"
                        + text[at:])
            cloned_calls.extend((base, derived, n) for n, _ in clones)
            changed = True
        if not changed:
            break
    for base, derived, name in dict.fromkeys(cloned_calls):
        text = re.sub(rf"\b{re.escape(base)}::{re.escape(name)}\(",
                      f"{derived}::{name}(", text)
    return text


def add_repr_c_to_unions(text: str) -> str:
    """Insert `#[repr(C)]` before any `pub union` lacking it (idempotent)."""
    out, last = [], 0
    for match in re.finditer(r"(?m)^[ \t]*pub union\b", text):
        before = text[:match.start()].rstrip()
        # Already attributed if the nearest preceding attribute is repr(C),
        # allowing other attributes between it and the union.
        tail = before.rsplit("\n", 1)[-1] if before else ""
        if "#[repr(C)]" in tail or before.endswith("#[repr(C)]"):
            continue
        # Walk back over attribute lines looking for repr(C).
        attributed = False
        for line in reversed(before.splitlines()):
            stripped = line.strip()
            if stripped.startswith("#["):
                if "#[repr(C)]" in stripped:
                    attributed = True
                continue
            break
        if attributed:
            continue
        indent = re.match(r"[ \t]*", text[match.start():]).group(0)
        out.append(text[last:match.start()])
        out.append(f"{indent}#[repr(C)]\n")
        last = match.start()
    out.append(text[last:])
    return "".join(out)


def warn_dropped_virtuals(text: str) -> None:
    """Warn (stderr, never fail) about called-but-undefined methods.

    Virtuals cpp2rust drops leave call sites (`(*this).X(`, `self.X(`,
    `Type::X(`) with no definition in any impl block. Normalize runs before
    per-module patch appendices supply those definitions, so this is a
    warning only.
    """
    defined = set()
    for match in re.finditer(r"\bimpl\s+(?:\w+\s+for\s+)?(\w+)\s*\{", text):
        brace = match.end() - 1
        depth = 0
        end = len(text)
        for i in range(brace, len(text)):
            if text[i] == "{":
                depth += 1
            elif text[i] == "}":
                depth -= 1
                if depth == 0:
                    end = i
                    break
        body = text[brace + 1:end]
        defined.update(
            re.findall(
                r"(?:pub\s+)?(?:unsafe\s+)?(?:extern\s+\"[^\"]*\"\s+)?fn\s+(\w+)\s*\(",
                body,
            )
        )
    called = []
    patterns = (
        r"\(\*this\)\.(\w+)\s*\(",
        r"\bself\.(\w+)\s*\(",
        r"\b[A-Z]\w*::(\w+)\s*\(",
    )
    for pattern in patterns:
        for name in re.findall(pattern, text):
            if name not in defined and name not in called:
                called.append(name)
    if called:
        print(
            "warning: normalize_cpp2rust: called-but-undefined methods "
            "(dropped virtuals?): " + ", ".join(called),
            file=sys.stderr,
        )


def _skip_quoted(text: str, i: int) -> int:
    """Index just past the string, char literal or label starting at `i`.

    A Rust loop label (`'loop_`) also starts with a single quote. Skipping it as
    a char literal would swallow everything up to the next quote -- which is why
    an earlier version of this parser "ate" the second `Get` in the Base64Straw
    override.
    """
    if text[i] == "'" and i + 1 < len(text) and (text[i + 1].isalpha() or text[i + 1] == "_"):
        j = i + 1
        while j < len(text) and (text[j].isalnum() or text[j] == "_"):
            j += 1
        return j
    quote = text[i]
    i += 1
    while i < len(text):
        ch = text[i]
        if ch == "\\":
            i += 2
            continue
        if ch == quote:
            return i + 1
        i += 1
    return i


def _skip_line_comment(text: str, i: int) -> int:
    nl = text.find("\n", i)
    return len(text) if nl == -1 else nl


def _skip_block_comment(text: str, i: int) -> int:
    end = text.find("*/", i + 2)
    return len(text) if end == -1 else end + 2


# A method signature: optionally `pub`, then `fn`/`unsafe fn`, then the name.
# It is NOT anchored to the line start: cpp2rust emits a class's methods on one
# physical line when the whole impl is a single line, and requiring
# start-of-line hid every method after the first -- which truncated the impl at
# the first stray `}` and silently dropped the rest of the methods (this cost
# `PKStraw::Get` in the pk family). The `(?<![\w.])` guard keeps it from
# matching inside a longer identifier.
METHOD_SIG_RE = re.compile(
    r"(?<![\w.])(?:pub(?:\s*\([^)]*\))?\s+)?(?:unsafe\s+)?(?:extern\s+\"[^\"]*\"\s+)?"
    r"(?:const\s+)?(?:async\s+)?fn\s+(\w+)"
)


def split_impl_members(body: str) -> list[tuple[str, str]]:
    """Split an impl block body into (name, text) members.

    Braces inside string literals (`c"}"`), char literals (`'{'`) and comments
    are skipped, so none of them can end a method early. Members whose bodies
    contain nested braces are returned whole.
    """
    members = []
    i, n = 0, len(body)
    while i < n:
        ch = body[i]
        if ch in "\"'":
            i = _skip_quoted(body, i)
            continue
        if ch == "/" and i + 1 < n and body[i + 1] == "/":
            i = _skip_line_comment(body, i)
            continue
        if ch == "/" and i + 1 < n and body[i + 1] == "*":
            i = _skip_block_comment(body, i)
            continue
        if ch == "}":
            break  # end of the impl body
        match = METHOD_SIG_RE.match(body, i)
        if match:
            start = i
            depth = 0
            bdepth = 0
            j = i
            while j < n:
                c = body[j]
                if c in "\"'":
                    j = _skip_quoted(body, j)
                    continue
                if c == "/" and j + 1 < n and body[j + 1] == "/":
                    j = _skip_line_comment(body, j)
                    continue
                if c == "/" and j + 1 < n and body[j + 1] == "*":
                    j = _skip_block_comment(body, j)
                    continue
                if c == "[":
                    bdepth += 1
                elif c == "]":
                    bdepth -= 1
                elif c == "{":
                    depth += 1
                elif c == "}":
                    depth -= 1
                    if depth == 0:
                        break
                elif c == ";" and depth == 0 and bdepth == 0:
                    break  # a declaration with no body
                j += 1
            members.append((match.group(1), body[start:j + 1]))
            i = j + 1
            continue
        i += 1
    return members


def merge_same_type_impls(text: str) -> str:
    """Merge runs of `impl X { ... }` blocks for the same type into one block.

    Two things produce several impl blocks per type: cpp2rust itself sometimes
    emits a class's methods across several `impl X` blocks, and rewriting
    `unsafe impl Straw for Base64Straw` to `impl Base64Straw` adds another.
    Rust rejects duplicate method *definitions* across impl blocks of the same
    type, so the members are merged and duplicate *names* resolved with the
    later declaration winning -- which is C++ override semantics.

    Only *adjacent* runs are merged into a single span. Blocks for one type can
    be separated by other types' blocks (cpp2rust interleaves them), and
    replacing from the first block to the last would swallow everything in
    between. For a separated pair, the non-first block is emptied instead, and
    its members are appended to the first.
    """
    impl_re = re.compile(r"^[ \t]*impl ([\w:<>, &]+) \{", re.MULTILINE)
    blocks = []
    for match in impl_re.finditer(text):
        name = match.group(1)
        brace = text.find("{", match.start())
        end = find_block_end(text, brace)
        blocks.append((match.start(), end, match.group(0), name,
                        text[brace + 1:end - 1]))

    # Group by type, keeping source order.
    by_type: dict[str, list] = {}
    for block in blocks:
        by_type.setdefault(block[3], []).append(block)

    edits = []  # (start, end, replacement)
    for name, entries in by_type.items():
        if len(entries) < 2:
            continue
        order: list[str] = []
        latest: dict[str, str] = {}
        for _, _, _, _, body in entries:
            for member_name, member_text in split_impl_members(body):
                if member_name not in latest:
                    order.append(member_name)
                latest[member_name] = member_text
        joined = "\n".join(m.rstrip() for m in (latest[n] for n in order))
        merged = entries[0][2] + "\n" + joined + "\n}"
        # The first block gains every member; the rest are removed outright,
        # which is safe because they are separate spans.
        edits.append((entries[0][0], entries[0][1], merged))
        for (start_, end_, _, _, _) in entries[1:]:
            edits.append((start_, end_, ""))

    for start_, end_, replacement in sorted(edits, key=lambda e: e[0], reverse=True):
        text = text[:start_] + replacement + text[end_:]
    return text

def add_mut_to_reassigned_locals(text: str) -> str:
    """Make a local declaration mutable when its variable is assigned later.

    cpp2rust declares every local as `let x = ...;` even where the C++ code
    assigns to it afterwards, so a faithful translation fails to compile with
    "cannot assign twice to immutable variable". Only variables that are actually
    assigned again become `mut`, so the module keeps the compiler's own
    "unnecessary mut" warnings away.
    """
    # Names declared with `let` (without `mut`).
    decl_re = re.compile(r"\blet (mut )?(\w+)\s*(?::[^=]+)?=")
    decls = [(m.group(2), m.start(2), m.end(2), bool(m.group(1)))
             for m in decl_re.finditer(text)]

    # Names that appear on the left of an assignment or a compound assignment.
    assign_re = re.compile(r"(?<![\w.])(\w+)\s*(?:[-+*/%&|^]|[<>]{2})?=(?!=)")
    assigned = set()
    for m in assign_re.finditer(text):
        name = m.group(1).strip()
        if name:
            assigned.add(name)

    # Names whose address is taken mutably (`&mut x as *mut T`, or `&mut x`
    # passed as an out-parameter): Rust requires the binding itself to be
    # `mut` for that, where the C++ took the address of a plain local.
    mutref_re = re.compile(r"&mut\s*(\w+)\b")
    for m in mutref_re.finditer(text):
        name = m.group(1)
        if name:
            assigned.add(name)
    # Names a pre/post fix increment or decrement is called on: the helpers
    # take `&mut self`, so the binding must be mutable.
    postfix_re = re.compile(r"(\w+)\s*\.\s*(?:post|pre)fix_(?:inc|dec)\s*\(")
    for m in postfix_re.finditer(text):
        name = m.group(1)
        if name:
            assigned.add(name)

    edits = []
    for name, start, end, has_mut in decls:
        if has_mut:
            continue
        if name in assigned:
            edits.append((start, end, "mut " + name))
    for start, end, replacement in sorted(edits, key=lambda e: e[0], reverse=True):
        text = text[:start] + replacement + text[end:]

    # Function parameters: cpp2rust emits `mut` only for parameters the C++
    # assigned through, and drops it where the C++ still mutated the binding
    # (arguments are mutable lvalues there, so it was never needed). Add it
    # back for the same set of mutated names, inside a function signature.
    out = []
    pos = 0
    scalar = r"(?:[iu](?:8|16|32|64|size)|usize|bool|isize|f32|f64)"
    for m in re.finditer(
        r"(unsafe fn \w+|pub unsafe fn \w+)(\s*\([^)]*\))", text, re.S
    ):
        header, params = m.group(1), m.group(2)
        if not any(name in params for name in assigned):
            continue

        # Rewrite each matching parameter in this signature only.
        def fix_param(pm: "re.Match[str]") -> str:
            name = pm.group(1)
            if name not in assigned:
                return pm.group(0)
            # Skip when the parameter already carries a `mut ` -- the match
            # starts at the name, so look at the text just before it inside
            # the signature.
            lead = params[max(0, pm.start() - 7):pm.start()]
            if lead.rstrip("( \t").endswith("mut"):
                return pm.group(0)
            return "mut " + pm.group(0)
        fixed = re.sub(r"\b(?!mut\b)([A-Za-z_]\w*)\s*:\s*" + scalar + r"\b",
                       fix_param, params)
        out.append(text[pos:m.start(2)])
        out.append(fixed)
        pos = m.end(2)
    out.append(text[pos:])
    return "".join(out)


def find_matching_paren(text: str, open_index: int) -> int:
    """Index of the `)` matching the `(` at `open_index`, skipping strings."""
    depth = 0
    i = open_index
    while i < len(text):
        ch = text[i]
        if ch in "\"'":
            i = _skip_quoted(text, i)
            continue
        if ch == "/" and i + 1 < len(text) and text[i + 1] == "/":
            i = _skip_line_comment(text, i)
            continue
        if ch == "/" and i + 1 < len(text) and text[i + 1] == "*":
            i = _skip_block_comment(text, i)
            continue
        if ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    raise ValueError("unbalanced parentheses")


def add_mut_to_reassigned_args(text: str) -> str:
    """Make a `fn` argument mutable when the body assigns to it.

    cpp2rust emits `fn f(x: T)` for a C++ by-value parameter that the body
    assigns to, which Rust rejects with "cannot assign to immutable argument".
    Only arguments that are actually reassigned become `mut`, so the module keeps
    the "unnecessary mut" warnings away.

    The parameter list is extracted per `fn` signature, which is what keeps this
    from touching array literals or match arms that merely contain `: `.
    """
    assign_re = re.compile(r"(?<![\w.])(\w+)\s*(?:[-+*/%&|^]|[<>]{2})?=(?!=)")
    assigned = {m.group(1) for m in assign_re.finditer(text) if m.group(1)}

    # `fn` signatures: `[(] ... [)]` after the name, possibly across newlines.
    sig_re = re.compile(r"(?<!\w)fn\s+\w+\s*(?:<[^>(]*>)?\s*\(", re.MULTILINE)
    edits = []
    for sig in sig_re.finditer(text):
        open_paren = sig.end() - 1
        close = find_matching_paren(text, open_paren)
        params = text[open_paren + 1:close]
        for pm in re.finditer(r"\b(mut\s+)?(\w+)\s*:", params):
            if pm.group(1):
                continue
            if pm.group(2) in assigned:
                edits.append((open_paren + 1 + pm.start(2),
                              open_paren + 1 + pm.end(2), "mut " + pm.group(2)))
    for start_, end_, replacement in sorted(edits, key=lambda e: e[0], reverse=True):
        text = text[:start_] + replacement + text[end_:]
    return text


def fix_box_leak(text: str) -> str:
    """Rewrite cpp2rust's `Box::leak(collect ...)` allocation shape.

    cpp2rust lowers `new T[n]` as `Box::leak((0..n).map(|_| init)
    .collect::<Box<[T]>>())`, which does not type-check when the destination
    field is a raw pointer: a `Box<[T]>` is not a `*mut c_void`. Replace it with
    a `Vec`-backed allocation whose layout matches C++ `new[]` and leak it, so
    the field's pointer is the allocation's address exactly as in the original.

    The three pieces are located by splitting on `.collect::<...>` and then on
    `.map(` and `|_|`, because the range expression contains parenthesised casts
    (`as usize`) that a single character class cannot span.
    """
    out = []
    pos = 0
    marker = "Box::leak("
    collect_re = re.compile(r"\.collect::<Box<\[\s*([\w:]+(?:<[^>]*>)?)\s*\]>>\(\)")
    while True:
        i = text.find(marker, pos)
        if i == -1:
            out.append(text[pos:])
            break
        open_paren = text.find("(", i)
        close = find_matching_paren(text, open_paren)
        inner = text[open_paren + 1:close]

        cm = collect_re.search(inner)
        mi = inner.find(".map(")
        mp = inner.find("|_|")
        if cm is None or mi == -1 or mp == -1 or mp < mi or cm.start() < mp:
            out.append(text[pos:close + 1])
            pos = close + 1
            continue

        elem_ty = cm.group(1).replace("libc::", "")
        range_expr = inner[:mi].strip()
        raw_init = inner[mp + 3:cm.start()].strip()
        # The map expression is `|_| init)`: its closing paren belongs to `.map`,
        # so drop it from the init value.
        init = raw_init[:-1].rstrip() if raw_init.endswith(")") else raw_init
        if not (range_expr.startswith("(") and range_expr.endswith(")")):
            out.append(text[pos:close + 1])
            pos = close + 1
            continue
        range_expr = range_expr[1:-1].strip()

        # Consume any method chain hanging off the leak (`Box::leak(...).
        # as_mut_ptr()` is how a `new T[n]` assigned to a raw pointer arrives);
        # otherwise the chain is left dangling without its receiver.
        end = close + 1
        while True:
            m2 = re.match(r"\s*\.\s*(\w+)\s*\(", text[end:])
            if m2 is None:
                break
            method_close = find_matching_paren(text, end + m2.end() - 1)
            end = method_close + 1

        replacement = (
            f"({{ let mut __v: ::std::vec::Vec<{elem_ty}> = "
            f"::std::vec::from_elem({init}, ({range_expr}).count()); "
            f"let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }})"
        )
        out.append(text[pos:i])
        out.append(replacement)
        pos = end
    return "".join(out)



def stub_asm_symbols(text: str) -> str:
    """Declare symbols that are implemented in assembly and cannot be translated.

    `LCW_Comp` lives in `LCWCOMP.ASM`. cpp2rust emits a call to it but no
    definition, so the module does not link. Declaring it as an `extern "C"`
    function lets the *decode* path -- the part that is migrating -- link, and
    makes the missing encoder explicit at link time rather than hiding it.

    Returns the list of symbols that were stubbed.
    """
    stubbed = []
    for name, signature in ASM_SYMBOLS:
        # cpp2rust numbers overridden calls (`LCW_Comp_2`), so match the suffix.
        calls = set(re.findall(rf"\b({name}_\d+)\s*\(", text))
        if not calls:
            continue
        defined = set(re.findall(rf"\bfn ({name}_\d+)\s*\(", text))
        missing = sorted(calls - defined)
        if not missing:
            continue
        for symbol in missing:
            text += f'\nextern "C" {{ pub fn {symbol}{signature}; }}\n'
            stubbed.append(symbol)
    return text


def rename_keyword_labels(text: str) -> str:
    """Rename loop labels that collide with Rust keywords.

    `goto_block!` lowers C `goto` into Rust labelled blocks, and cpp2rust keeps
    the C label names: `'match:`, `'switch:`, `'loop:`. `match` and `loop` are
    Rust keywords, so the module fails with "labels cannot use keyword names".
    Appending an underscore keeps the label unique without changing control
    flow, since a label's name is only used by `goto!`/`continue`/`break`.
    """
    keywords = {"abstract", "as", "async", "await", "become", "box", "break",
                "const", "continue", "crate", "do", "dyn", "else", "enum",
                "extern", "false", "final", "fn", "for", "gen", "if", "impl",
                "in", "let", "loop", "macro", "match", "mod", "move", "mut",
                "override", "priv", "pub", "ref", "return", "self", "Self",
                "static", "struct", "super", "trait", "true", "try", "type",
                "typeof", "union", "unsafe", "unsized", "use", "virtual",
                "where", "while", "yield"}
    renamed = {}
    # Label declarations: 'name: { ... }
    for m in re.finditer(r"'([a-z_][a-z0-9_]*):", text):
        name = m.group(1)
        if name in keywords:
            renamed[f"'{name}:"] = f"'{name}_kw:"
    # Loop labels: 'name: while ... / 'name: loop ...
    for m in re.finditer(r"'([a-z_][a-z0-9_]*): while", text):
        name = m.group(1)
        if name in keywords:
            renamed[f"'{name}: while"] = f"'{name}_kw: while"
    for old, new in renamed.items():
        text = text.replace(old, new)
    # The goto! call sites must use the renamed label too.
    for old, new in renamed.items():
        target = old.rstrip(':').lstrip("'")
        renamed_target = new.rstrip(':').lstrip("'")
        text = text.replace(f"goto!('{target})", f"goto!('{renamed_target})")
    return text


def fix_static_lazy_cells(text: str) -> str:
    """Make cpp2rust's lowered C++ statics initialise exactly once, safely.

    cpp2rust lowers a class-static const array such as

        uint32_t const BlowfishEngine::P_Init[ROUNDS+2] = {...};

    to

        static mut P_Init_2: std::cell::LazyCell<[u32; 18]> =
            std::cell::LazyCell::new(|| unsafe { ... });

    and reaches it through `LazyCell::force_mut(&mut *&raw mut P_Init_2)`,
    which takes a `&mut` to shared mutable state. In C++ a static is
    initialised exactly once, before any use, regardless of how many threads
    run. Here the first caller initialises it and every later caller races on
    the same `&mut` -- so two threads entering at once, which is what the test
    harness does, is a data race and behaves nondeterministically.

    The fix is the standard one for "initialise once, share immutably after":
    a `OnceLock` holding the value, an explicit init function carrying the
    original closure, and an accessor returning `&T`. The accessor matters:
    replacing the access with `NAME.get_or_init(...)` yields `&__Sync<T>`, and
    dereferencing that gives the wrapper rather than `T`, which breaks every
    arithmetic and comparison site. Returning `&T` from a helper keeps `*X`
    meaning exactly what it meant before.

    Returns (text, [names converted]).
    """
    # cpp2rust emits `pub static mut NAME : std::cell::LazyCell< TY > = ...`,
    # with spaces around the colon and inside the generics, so the pattern has
    # to tolerate them.
    pattern = re.compile(
        r"static\s+mut\s+(\w+)\s*:\s*std::cell::LazyCell\s*<\s*"
        r"([^<>]*(?:<[^<>]*>)?[^<>]*?)\s*>\s*=\s*"
        r"std::cell::LazyCell::new\(\|\|\s*unsafe\s*\{")

    # Collect every declaration first, then rewrite from the end backwards so
    # earlier offsets stay valid. Rewriting in document order silently corrupts
    # the tail of the file -- the second declaration gets spliced into the
    # first one's replacement.
    decls = []
    for m in pattern.finditer(text):
        name = m.group(1)
        ty = m.group(2).strip()
        brace = text.index("{", m.end() - 1)
        depth = 0
        body_end = None
        # The body is scanned by the same literal-aware walker the impl stripper
        # uses: a `'{'` inside a quoted spelling is data, not a brace, and a
        # static whose body registers a destructor carries a `"{ }"` -- the
        # in-place construction of an empty class -- which a brace-counting scan
        # would take for the end of the initialiser and then cut the static in
        # half.
        try:
            body_end = find_block_end(text, brace) - 1
        except ValueError:
            continue
        # consume the closing `);` of LazyCell::new(...) and any trailing `;`
        tail = text.index(";", body_end) + 1
        decls.append((m.start(), tail, name, ty, text[brace + 1:body_end]))

    converted = []
    out = text
    for start, tail, name, ty, body in reversed(decls):
        init_fn = f"__static_init_{name}"
        getter = f"{name}_get"
        # `OnceLock<T>` requires `T: Send + Sync` for the static to be usable,
        # and the lowered types include raw pointers, which are neither. The
        # value is wrapped in a newtype asserting both and derefs to `T`; the
        # accessor below unwraps it, so callers never see the wrapper.
        replacement = (
            f"/// `Send + Sync` wrapper for a lowered C++ static's value. See\n"
            f"/// `fix_static_lazy_cells`.\n"
            f"#[allow(non_camel_case_types)]\n"
            f"struct {name}_SyncCell<T>(T);\n"
            f"impl<T> std::ops::Deref for {name}_SyncCell<T> {{\n"
            f"    type Target = T;\n"
            f"    fn deref(&self) -> &T {{ &self.0 }}\n"
            f"}}\n"
            f"unsafe impl<T> Sync for {name}_SyncCell<T> {{}}\n"
            f"unsafe impl<T> Send for {name}_SyncCell<T> {{}}\n\n"
            f"unsafe fn {init_fn}() -> {name}_SyncCell<{ty}> {{\n"
            f"    {name}_SyncCell(unsafe {{ {body}\n    }})\n"
            f"}}\n\n"
            f"/// The static, initialised exactly once.\n"
            f"pub static {name}: std::sync::OnceLock<{name}_SyncCell<{ty}>> ="
            f" std::sync::OnceLock::new();\n\n"
            f"/// Accessor: hands out `&T` so every read site keeps its shape.\n"
            f"#[allow(non_snake_case)]\n"
            f"pub unsafe fn {getter}() -> &'static {ty} {{\n"
            f"    &{name}.get_or_init(|| unsafe {{ {init_fn}() }}).0\n"
            f"}}\n\n"
            # A second accessor for the sites that reached the static through
            # `LazyCell::force_mut`, which hands out `&mut`. Most such sites are
            # reads and take the shared accessor, but some genuinely write
            # through the pointer (`fixed::As_ASCII` returns a `*mut c_char` into
            # a static scratch buffer), so `&mut` has to stay available.
            #
            # The cast is not sound in general -- two `&mut` to the same static
            # would alias -- but it is exactly what `force_mut(&mut *&raw mut
            # STATIC)` did, so it preserves the original's behaviour rather than
            # silently changing it.
            f"\n\n"
            f"/// `&mut` accessor for the sites cpp2rust lowered through\n"
            f"/// `LazyCell::force_mut`. See the note on the cast in\n"
            f"/// `fix_static_lazy_cells`.\n"
            f"#[allow(non_snake_case)]\n"
            f"pub unsafe fn {getter}_mut() -> &'static mut {ty} {{\n"
            f"    let cell = {name}.get_or_init(|| unsafe {{ {init_fn}() }});\n"
            f"    &mut (*(cell as *const {name}_SyncCell<{ty}> as *mut {name}_SyncCell<{ty}>)).0\n"
            f"}}"
        )
        # `pub static mut ...` leaves the `pub ` before the match start, so the
        # replacement has to swallow it -- otherwise the file begins with an
        # orphaned `pub` and nothing compiles.
        head_start = start
        prefix_in_src = text[:start]
        if prefix_in_src.endswith("pub "):
            head_start = start - len("pub ")
        out = out[:head_start] + replacement + out[tail:]
        converted.append(name)

    for name in converted:
        getter = f"{name}_get"
        # Both the starred and unstarred forms appear at access sites; both are
        # rewritten to a plain dereference of the accessor, which is what the
        # original expression meant.
        # Access sites appear in two layouts -- cpp2rust wraps the call in an
        # extra `(* ... )` that the *single-line* form also has, but a call can
        # wrap across lines with a trailing comma. Exact-string matching misses
        # those, so the rewrites are regexes that tolerate interior whitespace
        # and a trailing comma. The replacement keeps the same shape, because
        # the surrounding code depends on where the dereference sits:
        # `(*X)` stays `(*X)` and a bare `X` stays bare.
        for kind, mode in (("mut", "force_mut"), ("const", "force")):
            ref = "&mut *&raw mut" if kind == "mut" else "&*&raw const"
            getter = f"{name}_get_mut" if kind == "mut" else f"{name}_get"
            wrapped = re.compile(
                r"\(\s*\*\s*std::cell::LazyCell::" + mode +
                r"\s*\(\s*" + re.escape(ref) + r"\s+" + re.escape(name) +
                r"\s*,?\s*\)\s*\)")
            bare = re.compile(
                r"std::cell::LazyCell::" + mode +
                r"\s*\(\s*" + re.escape(ref) + r"\s+" + re.escape(name) +
                r"\s*,?\s*\)")
            out = wrapped.sub(f"(*{getter}())", out)
            out = bare.sub(f"*{getter}()", out)
    return out, converted


def split_top_level_decls(text: str) -> str:
    """Put every top-level item on its own line.

    cpp2rust's line wrapping varies run to run: sometimes `pub struct X { ... }
    impl X { ... }` arrives as one physical line, sometimes as many. Several
    downstream passes (the pipe patches, per-module line cuts) anchor on
    line starts, so normalise the layout up front: after any `}` or `;` at
    brace depth zero, start a new line before the next item keyword.
    """
    keywords = ("impl", "pub ", "#[", "unsafe fn", "pub unsafe fn")

    def at_keyword(pos: int) -> bool:
        # A keyword must end on a token boundary: `_simple_76` contains
        # `impl`, and splitting it in half produced `static mut _s` +
        # `imple_76`, which does not compile.
        for keyword in keywords:
            if text.startswith(keyword, pos):
                after = text[pos + len(keyword):pos + len(keyword) + 1]
                if not (after.isalnum() or after == "_"):
                    return True
        return False

    out = []
    depth = 0
    i = 0
    n = len(text)
    line_has_content = False
    prev_nonspace = ""
    while i < n:
        ch = text[i]
        if ch == '"':
            # Copy string literals verbatim.
            j = i + 1
            while j < n and text[j] != '"':
                if text[j] == "\\":
                    j += 1
                j += 1
            out.append(text[i:j + 1])
            line_has_content = True
            i = j + 1
            continue
        # At depth zero, an item keyword that is not already at the start of
        # its own line begins a new line. At depth >= 1, a `pub ` field does,
        # when it follows a `,` or `{` -- cpp2rust packs several struct
        # fields onto one physical line, and the downstream passes want one
        # field per line.
        if (
            at_keyword(i)
            and line_has_content
            and (
                depth == 0
                or (text.startswith("pub ", i) and prev_nonspace in ",{")
            )
        ):
            out.append("\n")
            line_has_content = False
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
        out.append(ch)
        if ch == "\n":
            line_has_content = False
        elif not ch.isspace():
            line_has_content = True
            prev_nonspace = ch
        i += 1
        if depth == 0 and ch in "};":
            # Peek past whitespace for the next item keyword.
            j = i
            while j < n and text[j] in " \t":
                j += 1
            if at_keyword(j):
                if text[j:j + 2] != "//" and not text[i:].startswith("\n"):
                    out.append("\n")
                    line_has_content = False
    return "".join(out)


def join_pub_item(text: str) -> str:
    """Rejoin `pub` from the item it qualifies.

    cpp2rust sometimes wraps `pub` onto its own physical line
    (`pub \\nunsafe fn ...`); downstream passes look for `pub unsafe fn ...`
    as one unit, so keep them together.
    """
    return re.sub(
        r"pub\s*\n\s*(unsafe\s+fn|fn|struct|enum|const|type|static)\b",
        r"pub \1",
        text,
    )

def uniqueify_shadowed_labels(text: str) -> str:
    """Final pass: rename shadowed loop/block labels to unique names.

    cpp2rust reuses `'loop_`/`'for_body`/`'switch` for every nested construct,
    so inner declarations shadow outer ones. `tools/fix_label_shadows.py`
    holds the scope-aware implementation (brace-stack binding of
    break/continue/goto! references); load it from this directory so the
    standalone fixer and this pipeline can never drift apart.
    """
    import importlib.util

    path = Path(__file__).with_name("fix_label_shadows.py")
    spec = importlib.util.spec_from_file_location("fix_label_shadows", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    new_text, stats = module.uniqueify_labels(text)
    remaining = stats.get("remaining_shadowed", 0)
    unbound = stats.get("unbound_refs", 0)
    if unbound:
        # Unbound refs (e.g. goto! to a label cpp2rust dropped) may be
        # resolved downstream by per-module patches that inline the arm;
        # warn instead of refusing to emit. Shadowed labels stay fatal.
        _, _, refs = module.analyze(new_text)
        labels = sorted({r["orig"] for r in refs if r["decl"] is None})
        print(
            "warning: uniqueify_labels left %d unbound label ref(s) (%s); "
            "deferring to per-module patches" % (unbound, ", ".join(labels)),
            file=sys.stderr,
        )
    if remaining:
        raise ValueError(
            "uniqueify_labels left %d shadowed label(s); "
            "refusing to emit ambiguous labels" % remaining
        )
    return new_text

# --- Manifest-driven bitfield lowering (--bitfields) -----------------------
# Ported from /tmp/bitfield-proto/normalize_bitfields.py, extended with
# mixed-struct run-splitting. Union-anon structs (coord's CELL_COMPOSITE)
# rewrite `.Sub.F` sites globally; plain/mixed structs rewrite `.F` sites
# only inside the target type's inherent impl blocks (a bare `.F` is not
# type-attributable textually -- e.g. BuildingClass.IsActive is a plain
# field sharing AbstractClass's bitfield name) and fail loud on any
# terminal `.F` outside them. Each run becomes one in-place Bits word
# (storage = the run type's unsigned counterpart, one MSVC container).
BF_RECV = r"(?:[A-Za-z_]\w*(?:\s*\([^()]*\))?|\([^()]*\)(?:\.[A-Za-z_]\w*)*)"
BF_OPS = r"(?:\|=|&=|\+=|-=|\^=|<<=|>>=)"


def _bf_struct_present(text, entry):
    if entry.get("union_name") and re.search(
            r"pub union %s \{" % re.escape(entry["union_name"]), text):
        return True
    if entry.get("struct_name") and re.search(
            r"pub struct %s \{" % re.escape(entry["struct_name"]), text):
        return True
    return False


def _bf_find_struct(text, entry):
    if entry.get("union_name") and entry.get("union_field"):
        m = re.search(r"pub union %s \{([^}]*)\}"
                      % re.escape(entry["union_name"]), text, re.S)
        if m:
            fm = re.search(r"pub %s:\s*([A-Za-z_]\w*)"
                           % re.escape(entry["union_field"]), m.group(1))
            if fm:
                return fm.group(1), "union-linkage"
    if entry.get("struct_name") and re.search(
            r"pub struct %s \{" % re.escape(entry["struct_name"]), text):
        return entry["struct_name"], "struct-name"
    names = [f["name"] for f in entry["fields"]]
    hits = []
    for m in re.finditer(r"pub struct ([A-Za-z_]\w*) \{([^}]*)\}", text, re.S):
        fnames = re.findall(r"(?:pub\s+)?([A-Za-z_]\w*):", m.group(2))
        if fnames == names or set(names) <= set(fnames):
            hits.append(m.group(1))
    if len(hits) == 1:
        return hits[0], "field-match"
    return None, "ambiguous:%s" % hits


def _bf_struct_span(text, name):
    m = re.search(r"pub struct %s \{" % re.escape(name), text)
    if not m:
        return None
    start = m.start()
    lines_start = text.rfind("\n", 0, start) + 1
    need = 0
    while True:
        prev_end = lines_start - 1
        if prev_end <= 0:
            break
        prev_start = text.rfind("\n", 0, prev_end) + 1
        prev = text[prev_start:prev_end].strip()
        if need > 0 or prev.startswith("#[") or prev.endswith(")]"):
            need -= (prev.count("[") + prev.count("(")
                     - prev.count("]") - prev.count(")"))
            if need < 0:
                need = 0
            lines_start = prev_start
        else:
            break
    depth = 0
    i = m.end() - 1
    while i < len(text):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                return (lines_start, i + 1)
        i += 1
    return None


def _bf_accessors(run, bits_field, raw_types):
    st = run["storage"]
    sbits = int(st[1:])
    signed_st = "i" + st[1:]
    out = []
    for f in run["fields"]:
        mask = (1 << f["width"]) - 1
        if f["cpp_type"].strip() == "bool":
            out += ["    #[inline]",
                    "    pub fn get_%s(&self) -> bool {" % f["name"],
                    "        ((self.%s >> %d) & 0x%x%s) != 0"
                    % (bits_field, f["offset"], mask, st),
                    "    }", ""]
            out += ["    #[inline]",
                    "    pub fn set_%s(&mut self, value: bool) {" % f["name"],
                    "        self.%s = (self.%s & !((0x%x%s) << %d)) | "
                    "(((value as %s) & 0x%x%s) << %d);"
                    % (bits_field, bits_field, mask, st, f["offset"],
                       st, mask, st, f["offset"]),
                    "    }", ""]
            continue
        rt = raw_types.get(f["name"], "u32")
        if f["signed"]:
            sh = sbits - f["width"]
            out += ["    #[inline]",
                    "    pub fn get_%s(&self) -> %s {" % (f["name"], rt),
                    "        ((((self.%s >> %d) & 0x%x%s) as %s) << %d >> %d) as %s"
                    % (bits_field, f["offset"], mask, st, signed_st, sh, sh, rt),
                    "    }", ""]
        else:
            out += ["    #[inline]",
                    "    pub fn get_%s(&self) -> %s {" % (f["name"], rt),
                    "        (((self.%s >> %d) & 0x%x%s) as %s)"
                    % (bits_field, f["offset"], mask, st, rt),
                    "    }", ""]
        out += ["    #[inline]",
                "    pub fn set_%s(&mut self, value: %s) {" % (f["name"], rt),
                "        self.%s = (self.%s & !((0x%x%s) << %d)) | "
                "((((value & 0x%x%s) as %s)) << %d);"
                % (bits_field, bits_field, mask, st, f["offset"],
                   mask, rt, st, f["offset"]),
                "    }", ""]
    return out


def _bf_scan_rhs(seg, i):
    """Index of the `;` ending the expression starting at `i`, balanced
    over (), {} and [] (string literals skipped); -1 if unbalanced.

    A `[^;]*` capture truncates at the first `;` inside a multi-statement
    unsafe block used as an assignment RHS (`x.F = ((unsafe { let ...
    }); ...}) as u32);`), mangling the statement -- scan instead.
    """
    dp = db = dk = 0
    j = i
    while j < len(seg):
        c = seg[j]
        if c == '"':
            j += 1
            while j < len(seg):
                if seg[j] == "\\":
                    j += 2
                    continue
                if seg[j] == '"':
                    break
                j += 1
        elif c == "(":
            dp += 1
        elif c == ")":
            dp -= 1
            if dp < 0:
                return -1
        elif c == "{":
            db += 1
        elif c == "}":
            if db == 0:
                return -1
            db -= 1
        elif c == "[":
            dk += 1
        elif c == "]":
            dk -= 1
            if dk < 0:
                return -1
        elif c == ";" and dp == 0 and db == 0 and dk == 0:
            return j
        j += 1
    return -1


def _bf_assign_pass(seg, recv_re, mid, alt, counts, count_double_eval=False):
    """Rewrite plain/compound assignments for one receiver pattern.

    `recv_re` is the receiver regex (without a capture group); the match's
    receiver text is reused verbatim in the setter call.
    """
    pat = re.compile(r"(?P<recv>%s)%s\s*\.\s*(?P<field>%s)\s*"
                     r"(?P<op>\|=|&=|\+=|-=|\^=|<<=|>>=|=(?![=>]))"
                     % (recv_re, mid, alt))
    out = []
    pos = 0
    for m in pat.finditer(seg):
        if m.start() < pos:
            continue
        end = _bf_scan_rhs(seg, m.end())
        if end < 0:
            continue
        rhs = seg[m.end():end]
        recv = m.group("recv")
        field = m.group("field")
        op = m.group("op")
        if op == "=":
            counts["assign"] += 1
            repl = "%s%s.set_%s(%s);" % (recv, mid, field, rhs)
        else:
            counts["compound_assign"] += 1
            if count_double_eval and "(" in recv:
                counts["compound_assign_call_recv_double_eval"] += 1
            repl = "%s%s.set_%s(%s%s.get_%s() %s %s);" % (
                recv, mid, field, recv, mid, field, op[:-1], rhs)
        out.append(seg[pos:m.start()])
        out.append(repl)
        pos = end + 1
    out.append(seg[pos:])
    return "".join(out)


def _bf_rewrite_sites(seg, fields, mid, counts, fails, whole, base,
                      extra_recv=None, defer_res=(), cast_name=None):
    """Rewrite bitfield sites in `seg` (a slice of `whole` at offset `base`).

    `mid` is ".Sub" for union-anon structs, "" for plain/mixed structs.
    `extra_recv` is an optional additional receiver regex (attributed
    no-arg accessor calls like `(*Map_20_get_mut())` whose return type is
    this packed struct), folded into recv_re for this segment.
    """
    alt = "|".join(re.escape(f) for f in fields)
    path = re.escape(mid) if mid else ""
    recv_re = ("(?:%s|%s)" % (BF_RECV, extra_recv)) if extra_recv else BF_RECV

    def line_of(pos):
        return whole[:base + pos].count("\n") + 1

    def write_repl(m):
        counts["raw_write"] += 1
        return "%s%s.set_%s(%s);" % (m.group("recv"), mid,
                                     m.group("field"), m.group("rhs"))

    seg = re.sub(r"\(\s*&raw\s+(?:mut|const)\s+(?P<recv>%s)%s\.(?P<field>%s)"
                 r"\s*\)\.write\((?P<rhs>[^;]*)\);"
                 % (recv_re, path, alt), write_repl, seg)

    def raw_read_repl(m):
        counts["raw_read"] += 1
        return "%s%s.get_%s()" % (m.group("recv"), mid, m.group("field"))

    seg = re.sub(r"\(\s*&raw\s+(?:const|mut)\s+(?P<recv>%s)%s\.(?P<field>%s)"
                 r"\s*\)\.read\(\)" % (recv_re, path, alt), raw_read_repl, seg)
    for fname in fields:
        for m in re.finditer(r"&\s*(?:raw\s+(?:const|mut)\s+|mut\s+)?%s%s\.%s\b"
                             % (recv_re, path, re.escape(fname)), seg):
            fails.append("address-of-bitfield line %d: %s"
                         % (line_of(m.start()), m.group(0).strip()[:100]))
        for m in re.finditer(r"%s%s\.%s\s*(?:\+\+|--)"
                             % (recv_re, path, re.escape(fname)), seg):
            fails.append("post-inc-dec-bitfield line %d: %s"
                         % (line_of(m.start()), m.group(0).strip()[:100]))
        for m in re.finditer(r"(?:\+\+|--)\s*%s%s\.%s\b"
                             % (recv_re, path, re.escape(fname)), seg):
            fails.append("pre-inc-dec-bitfield line %d: %s"
                         % (line_of(m.start()), m.group(0).strip()[:100]))
    counts["chained_nonbitfield_left"] += len(
        re.findall(r"%s\.(?:%s)\." % (path, alt), seg))

    def chained(m):
        # `RECV.F = { RECV.G = v; RECV.G };` -- cpp2rust's spelling of a
        # C++ chained assignment `obj.F = obj.G = v`. The generic assign
        # rewrite below cannot span the inner `;`, and matching up to it
        # would mangle the outer assignment, so lower the whole shape to
        # two setter statements first.
        counts["assign"] += 2
        counts["read"] += 1
        line_start = seg.rfind("\n", 0, m.start()) + 1
        indent = seg[line_start:m.start()]
        if indent.strip():
            indent = ""
        return ("%s%s.set_%s(%s);\n%s%s%s.set_%s(%s%s.get_%s());"
                % (m.group("recv"), mid, m.group("inner"),
                   m.group("rhs").strip(), indent,
                   m.group("recv"), mid, m.group("outer"),
                   m.group("recv"), mid, m.group("inner")))

    seg = re.sub(r"(?P<recv>%s)(?P<mid>%s)\.(?P<outer>%s)\s*=\s*"
                 r"\{\s*(?P=recv)(?P=mid)\.(?P<inner>%s)\s*=\s*"
                 r"(?P<rhs>[^;]*?)\s*;\s*(?P=recv)(?P=mid)\.(?P=inner)\s*"
                 r"\}\s*;"
                 % (recv_re, path, alt, alt), chained, seg)

    def postfix(m):
        # `RECV.F.postfix_inc()` (cpp2rust's spelling of `RECV.F++`):
        # lower to a block yielding the old value, like C++.
        counts["assign"] += 1
        counts["read"] += 1
        op = "wrapping_add" if m.group("postop") == "inc" else "wrapping_sub"
        r = "%s%s" % (m.group("recv"), mid)
        return ("{ let __bf_old = %s.get_%s(); %s.set_%s(__bf_old.%s(1)); "
                "__bf_old }" % (r, m.group("field"), r, m.group("field"), op))

    seg = re.sub(r"(?P<recv>%s)%s\.(?P<field>%s)\.postfix_(?P<postop>inc|dec)\(\)"
                 % (recv_re, path, alt), postfix, seg)

    seg = _bf_assign_pass(seg, recv_re, path, alt, counts,
                          count_double_eval=True)

    def read(m):
        counts["read"] += 1
        return "%s%s.get_%s()" % (m.group("recv"), mid, m.group("field"))

    seg = re.sub(r"(?P<recv>%s)%s\.(?P<field>%s)\b(?!\s*\.)(?!\s*\()"
                 r"(?!\s*(?:%s|=(?![=>])))" % (recv_re, path, alt, BF_OPS),
                 read, seg)
    for m in re.finditer(r"%s\.(%s)\b(?!\s*\.)" % (path, alt), seg):
        # Deferred receivers (manifest chain_roots of another entry) are
        # rewritten by the attributed pass for that entry, after this
        # segment scan -- do not fail them here.
        window = seg[max(0, m.start() - 260):m.start()]
        if any(re.search(pat + r"\s*$", window) for pat in defer_res):
            continue
        # Cast receivers of this entry's struct are rewritten by the
        # attributed pass (the cast declares the type).
        if cast_name and re.search(
                r"\(\*\([^()]*\bas\s+\*(?:mut|const)\s+%s\b[^()]*\)\)\s*$"
                % re.escape(cast_name), window):
            continue
        fails.append("residual-bitfield-access line %d: %s"
                     % (line_of(m.start()),
                        seg[m.start():m.start() + 80].strip()[:100]))
    return seg


def _bf_bits_name(runs, run, word_name=None):
    if len(runs) == 1:
        # A manifest-declared word name lets two packed ancestors coexist
        # in flattened derived structs (foot: AbstractClass's word must
        # not collide with FootClass's `Bits`).
        return word_name or "Bits"
    return "Bits_" + run["fields"][0]["name"]


def _bf_gen_packed(entry, name, runs, raw_types):
    run = runs[0]
    st = entry.get("storage") or run["storage"]
    out = ["#[repr(C)]", "#[derive(Copy, Clone, Default)]",
           "pub struct %s {" % name,
           "    /// Packed bitfields: %s." % ", ".join(
               "%s bits %d..%d" % (f["name"], f["offset"],
                                   f["offset"] + f["width"])
               for f in run["fields"]),
           "    pub Bits: %s," % st, "}", "", "impl %s {" % name]
    out += _bf_accessors({**run, "storage": st}, "Bits", raw_types)
    out.append("}")
    return "\n".join(out) + "\n"


def _bf_replace_runs(block, runs, fails, name, word_name=None):
    lines = block.split("\n")
    for run in runs:
        bits = _bf_bits_name(runs, run, word_name)
        idxs = []
        # cpp2rust emits a field `pub` only when the C++ member is public
        # (PowerClass.IsActive is private, IsToRedraw public), so `pub` is
        # optional here. The replacement Bits word is `pub` iff any field
        # in the run was `pub`, else private -- preserving the widest
        # visibility the run's fields had.
        any_pub = False
        for f in run["fields"]:
            found = []
            for i, l in enumerate(lines):
                if l is None:
                    continue
                m = re.match(r"\s*(pub\s+)?%s\s*:" % re.escape(f["name"]), l)
                if m:
                    found.append((i, bool(m.group(1))))
            if len(found) != 1:
                fails.append("bitfield field line for %s.%s not found "
                             "exactly once (%d)" % (name, f["name"], len(found)))
                return None
            idxs.append(found[0][0])
            any_pub = any_pub or found[0][1]
        first = min(idxs)
        indent = re.match(r"\s*", lines[first]).group(0)
        comment = (indent + "/// Packed bitfields: %s." % ", ".join(
            "%s bits %d..%d" % (f["name"], f["offset"], f["offset"] + f["width"])
            for f in run["fields"]))
        vis = "pub " if any_pub else ""
        lines[first] = comment + "\n" + indent + "%s%s: %s," % (vis, bits, run["storage"])
        for i in idxs:
            if i != first:
                lines[i] = None
    return "\n".join(l for l in lines if l is not None)


def _bf_gen_impl(name, runs, raw_types, word_name=None):
    out = ["impl %s {" % name]
    for run in runs:
        out += _bf_accessors(run, _bf_bits_name(runs, run, word_name), raw_types)
    out.append("}")
    return "\n".join(out) + "\n"


def _bf_fn_spans(text):
    """(start, end, params) for every fn item with a body in `text`."""
    spans = []
    for m in re.finditer(r"(?:pub\s+)?(?:unsafe\s+)?fn\s+\w+\s*\(", text):
        depth = 0
        j = m.end() - 1
        while j < len(text):
            if text[j] == "(":
                depth += 1
            elif text[j] == ")":
                depth -= 1
                if depth == 0:
                    break
            j += 1
        if j >= len(text):
            continue
        params = text[m.end():j]
        k = text.find("{", j)
        if k < 0 or ";" in text[j:k]:
            continue
        depth = 0
        e = k
        while e < len(text):
            if text[e] == "{":
                depth += 1
            elif text[e] == "}":
                depth -= 1
                if depth == 0:
                    break
            e += 1
        if e >= len(text):
            continue
        spans.append((m.start(), e + 1, params))
    return spans


def _bf_typed_decls(seg, params, name):
    """All (ident, type) parameter/`let`/cast-assignment declarations."""
    decls = []
    plist = []
    cur = ""
    depth = 0
    for ch in params:
        if ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth -= 1
        if ch == "," and depth == 0:
            plist.append(cur)
            cur = ""
        else:
            cur += ch
    if cur.strip():
        plist.append(cur)
    for p in plist:
        mm = re.match(r"\s*(?:mut\s+)?(\w+)\s*:\s*(.+)$", p, re.S)
        if mm:
            decls.append((mm.group(1), mm.group(2)))
    for mm in re.finditer(r"let\s+(?:mut\s+)?(\w+)\s*:\s*([^=;\n]+?)\s*=", seg):
        decls.append((mm.group(1), mm.group(2)))
    # Cast assignments (`event = (buf as *mut EventClass);`) also type the
    # identifier for the rest of the function.
    for mm in re.finditer(r"(?<![\w.])(\w+)\s*=\s*[^;]{0,200}?\bas\s+"
                          r"\*(?:mut|const)\s+%s\b" % re.escape(name), seg, re.S):
        decls.append((mm.group(1), "*mut " + name))
    return decls


def _bf_typed_bindings(seg, params, name):
    """Identifiers in `seg` whose parameter/`let` type names `name`.

    An identifier also declared with a conflicting pointer/class type in
    the same function is dropped (ambiguous attribution fails loud
    downstream instead of being guessed).
    """
    bound = set()
    conflict = set()
    for ident, ty in _bf_typed_decls(seg, params, name):
        if re.search(r"\b%s\b" % re.escape(name), ty):
            bound.add(ident)
        elif "Class" in ty or "*mut" in ty or "*const" in ty:
            conflict.add(ident)
    return bound - conflict


def _bf_all_typed(seg, params, name):
    """ident -> declared type text, for the residual-scan exemption."""
    typed = {}
    for ident, ty in _bf_typed_decls(seg, params, name):
        typed.setdefault(ident, ty)
    return typed


def _bf_call_group_receivers(seg, call_names):
    """Outermost `(*...)` groups in `seg` wrapping an attributed call.

    Queue-shaped receivers: `(*(unsafe { QueueClass_...::First(...) }))`.
    The call's own signature may be patch-defined (invisible here), so the
    attribution comes from the manifest's `call_returns` map instead.
    """
    groups = []
    i = 0
    while True:
        m = re.search(r"\(\s*\*", seg[i:])
        if not m:
            break
        i += m.start()
        depth = 0
        j = i
        while j < len(seg):
            if seg[j] == "(":
                depth += 1
            elif seg[j] == ")":
                depth -= 1
                if depth == 0:
                    break
            j += 1
        if j < len(seg) and depth == 0:
            inner = seg[i:j + 1]
            if any(re.search(r"\b%s\s*\(" % re.escape(cn), inner)
                   for cn in call_names):
                groups.append((i, j + 1, inner))
            i = j + 1
        else:
            i += 2
    groups.sort(key=lambda g: (-(g[1] - g[0]), g[0]))
    kept = []
    for g in groups:
        if any(k[0] <= g[0] and g[1] <= k[1] for k in kept):
            continue
        kept.append(g)
    return [g[2] for g in kept]


def _bf_rewrite_receiver(seg, recv, alt, counts, recv_is_regex=False):
    """Rewrite `.F` sites for one receiver in `seg`.

    `recv` is an exact receiver text, or a regex when `recv_is_regex`
    (manifest-declared indexed globals, whose index expression varies per
    site); replacements use the matched receiver text either way.
    """
    if recv_is_regex:
        R = "(?P<recv>%s)" % recv
        R2 = "(?P=recv)"

        def recv_of(m):
            return m.group("recv")
    else:
        R = re.escape(recv)
        if not recv.startswith("("):
            # Bare identifiers must not match the tail of a longer name.
            R = r"(?<![A-Za-z0-9_])" + R
        R2 = R

        def recv_of(_m, _recv=recv):
            return _recv

    def write_repl(m):
        counts["raw_write"] += 1
        return "%s.set_%s(%s);" % (recv_of(m), m.group("field"), m.group("rhs"))

    seg = re.sub(r"\(\s*&raw\s+(?:mut|const)\s+%s\s*\.\s*(?P<field>%s)"
                 r"\s*\)\.write\((?P<rhs>[^;]*)\);" % (R, alt),
                 write_repl, seg)

    def raw_read_repl(m):
        counts["raw_read"] += 1
        return "%s.get_%s()" % (recv_of(m), m.group("field"))

    seg = re.sub(r"\(\s*&raw\s+(?:const|mut)\s+%s\s*\.\s*(?P<field>%s)"
                 r"\s*\)\.read\(\)" % (R, alt), raw_read_repl, seg)

    def chained(m):
        counts["assign"] += 2
        counts["read"] += 1
        return ("%s.set_%s(%s); %s.set_%s(%s.get_%s());"
                % (recv_of(m), m.group("inner"), m.group("rhs").strip(),
                   recv_of(m), m.group("outer"), recv_of(m), m.group("inner")))

    seg = re.sub(r"%s\s*\.\s*(?P<outer>%s)\s*=\s*"
                 r"\{\s*%s\s*\.\s*(?P<inner>%s)\s*=\s*"
                 r"(?P<rhs>[^;]*?)\s*;\s*%s\s*\.\s*(?P=inner)\s*\}\s*;"
                 % (R, alt, R2, alt, R2), chained, seg)

    def postfix_r(m):
        counts["assign"] += 1
        counts["read"] += 1
        op = "wrapping_add" if m.group("postop") == "inc" else "wrapping_sub"
        r = recv_of(m)
        return ("{ let __bf_old = %s.get_%s(); %s.set_%s(__bf_old.%s(1)); "
                "__bf_old }" % (r, m.group("field"), r, m.group("field"), op))

    seg = re.sub(r"%s\s*\.\s*(?P<field>%s)\s*\.\s*postfix_(?P<postop>inc|dec)\(\)"
                 % (R, alt), postfix_r, seg)

    seg = _bf_assign_pass(seg, recv if recv_is_regex else R, "", alt, counts)

    def read(m):
        counts["read"] += 1
        return "%s.get_%s()" % (recv_of(m), m.group("field"))

    seg = re.sub(r"%s\s*\.\s*(?P<field>%s)\b(?!\s*\.)(?!\s*\()"
                 r"(?!\s*(?:%s|=(?![=>])))" % (R, alt, BF_OPS),
                 read, seg)
    return seg


def _bf_attributed_rewrites(text, name, fields, counts, entry):
    alt = "|".join(re.escape(f) for f in fields)
    # The resolved generated name may differ from the manifest's C++ name
    # (StripClass -> SidebarClass_StripClass): accept either spelling in
    # manifest type fields.
    type_names = {name, entry.get("struct_name")} - {None}
    call_returns = entry.get("call_returns") or {}
    call_names = [cn for cn, ret in call_returns.items() if ret in type_names]
    # Manifest-declared indexed globals of the target type
    # (`MissionControl_7[i].F`): the static is patch-defined, so its
    # element type is declared data, matched numeric-suffix-insensitively.
    indexed_res = []
    for static_base, ty in (entry.get("indexed_roots") or {}).items():
        if ty not in type_names:
            continue
        esc = re.escape(static_base)
        indexed_res.append(
            r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut %s"
            r"(?:_\d+)?\)\)\s*\[[^\[\]]*\]" % esc)
        indexed_res.append(
            r"(?<![A-Za-z0-9_])%s(?:_\d+)?\s*\[[^\[\]]*\]" % esc)
    # Method short names of the packed struct and any manifest copy impls,
    # for `this: *mut Self` free-standing method attribution.
    method_names = set()
    for owner in [name] + list(entry.get("copy_impls") or []):
        for (s, e) in _self_impl_blocks(text, owner):
            for fm in re.finditer(r"\bfn\s+(\w+)\s*\(", text[s:e]):
                method_names.add(fm.group(1))
    # Counter-evidence: method names owned by OTHER structs (e.g.
    # DisplayClass clones accessing DisplayClass::IsToRedraw, a different
    # field with the same name). A free fn whose name belongs to another
    # struct is never bound to the packed receiver.
    method_names_other = set()
    packed_owners = {name} | set(entry.get("copy_impls") or [])
    for owner in re.findall(r"\bimpl\s+(\w+)\s*\{", text):
        if owner in packed_owners:
            continue
        for (s, e) in _self_impl_blocks(text, owner):
            for fm in re.finditer(r"\bfn\s+(\w+)\s*\(", text[s:e]):
                method_names_other.add(fm.group(1))
    for (s, e, params) in reversed(_bf_fn_spans(text)):
        seg = text[s:e]
        idents = _bf_typed_bindings(seg, params, name)        # Free-standing methods (`pub unsafe fn Radar_Activate(this:
        # *mut Self, ...)`, `unsafe fn AI(&mut self, ...)`) carry no type
        # name, but their short name is a method of the packed struct (or
        # of a manifest copy impl), or the body accesses packed fields
        # through the receiver: bind it from that evidence.
        head = re.match(r"(?:#\[[^\]]*\]\s*)*(?:pub\s+)?(?:unsafe\s+)?fn\s+(\w+)",
                        seg.lstrip())
        recv_access = re.search(
            r"(?:\(\*this\)|\(\*self\)|\bthis|\bself)\s*\.\s*(?:%s)\b" % alt, seg)
        if (head and "this" not in idents
                and re.search(r"\bthis\s*:\s*\*mut\s+Self\b", params)
                and head.group(1) not in method_names_other
                and (head.group(1) in method_names or recv_access)):
            idents.add("this")
        if ("self" not in idents
                and re.search(r"&\s*(?:mut\s+)?self\b", params)
                and recv_access
                and (head is None or head.group(1) not in method_names_other)):
            idents.add("self")
        for ident in sorted(idents):
            seg = _bf_rewrite_receiver(seg, "(*%s)" % ident, alt, counts)
            seg = _bf_rewrite_receiver(seg, ident, alt, counts)
        if call_names:
            for recv in _bf_call_group_receivers(seg, call_names):
                seg = _bf_rewrite_receiver(seg, recv, alt, counts)
        for recv_re in indexed_res:
            seg = _bf_rewrite_receiver(seg, recv_re, alt, counts,
                                       recv_is_regex=True)
        # Manifest-declared field-chain receivers of the target type
        # (`(*Map_44_get_mut()).Column[i].F`): the pattern is data from
        # prepare (evidence in the module headers), matched as a regex.
        for cr in entry.get("chain_roots") or []:
            if cr.get("type") in type_names:
                seg = _bf_rewrite_receiver(seg, cr["pattern"], alt, counts,
                                           recv_is_regex=True)
        # Manifest-declared target-typed globals (`PlayerPtr_60`):
        # whole-object receivers through the force_mut static form
        # (`(*(*std::cell::LazyCell::force_mut(&mut *&raw mut
        # PlayerPtr_60))).F`); the static is patch-defined, so its type
        # is declared data, matched numeric-suffix-insensitively.
        for static_base, ty in (entry.get("target_roots") or {}).items():
            if ty not in type_names:
                continue
            esc = re.escape(static_base)
            for recv_re in (
                    r"\(\*\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut %s(?:_\d+)?\)\)\)" % esc,
                    r"\(\*%s(?:_\d+)?\)" % esc):
                seg = _bf_rewrite_receiver(seg, recv_re, alt, counts,
                                           recv_is_regex=True)
        # Cast receivers: the cast itself declares the type
        # (`(*(object as *mut TechnoClass)).F`).
        for tn in type_names:
            seg = _bf_rewrite_receiver(
                seg,
                r"\(\*\([^()]*\bas\s+\*(?:mut|const)\s+%s\b[^()]*\)\)"
                % re.escape(tn), alt, counts, recv_is_regex=True)
        text = text[:s] + seg + text[e:]
    return text


_BF_CHAIN_KEYWORDS = {"unsafe", "mut", "const", "raw", "std", "cell",
                      "LazyCell", "force_mut", "self", "this", "ptr",
                      "null_mut", "cast_const", "as"}


def _bf_other_typed_site(text, pos, name, spans, typed_cache, other_roots,
                         packed_names=(), other_methods=()):
    """True when the `.F` site at `pos` sits on a provably other-typed
    receiver: a same-function typed binding to a different class, or a
    manifest-declared other global root (numeric-suffix-insensitive, for
    patch-defined statics like queue's `PlayerPtr_11`). Sites bound to any
    packed copy (`packed_names`) are never exempt -- they should have
    been rewritten by that copy's attributed pass.
    """
    typed = {}
    for idx, (s, e, params) in enumerate(spans):
        if s <= pos < e:
            if idx not in typed_cache:
                typed_cache[idx] = _bf_all_typed(text[s:e], params, name)
            typed = typed_cache[idx]
            # A free-standing method of another struct (its name is owned
            # by a non-packed impl) accesses its own same-named field.
            head = re.match(r"(?:#\[[^\]]*\]\s*)*(?:pub\s+)?(?:unsafe\s+)?fn\s+(\w+)",
                            text[s:e].lstrip())
            if head and head.group(1) in other_methods:
                return True
            break
    start = pos
    limit = max(0, pos - 240)
    chain_chars = set("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"
                      "0123456789_.*()[]: \t\n&")
    # Walk back over the receiver chain. Commas are only crossed inside
    # parentheses (call arguments), never at depth 0, so the walk stays
    # within the receiver expression.
    depth = 0
    while start > limit:
        ch = text[start - 1]
        if ch == ")":
            depth += 1
        elif ch == "(":
            depth -= 1
            if depth < 0:
                break
        elif ch == ",":
            if depth == 0:
                break
        elif ch not in chain_chars:
            break
        start -= 1
    chain = text[start:pos]
    for ident in re.findall(r"[A-Za-z_]\w*", chain):
        if ident in _BF_CHAIN_KEYWORDS or ident == name:
            continue
        ty = typed.get(ident)
        if ty and "Class" in ty and not re.search(r"\b%s\b" % re.escape(name), ty):
            if not any(re.search(r"\b%s\b" % re.escape(pn), ty)
                       for pn in packed_names):
                return True
            continue
        base = re.sub(r"_\d+$", "", ident)
        if base in other_roots and other_roots[base] != name:
            return True
    return False


def _bf_fn_return_types(text):
    """Map fn short name -> declared return-type text, from signatures."""
    out = {}
    for m in re.finditer(r"\bfn\s+(\w+)\s*\((?:[^()]|\([^()]*\))*\)"
                         r"\s*(?:->\s*([^\{;]+?))?\s*[\{;]", text, re.S):
        out[m.group(1)] = (m.group(2) or "").strip()
    return out


def _bf_fold_literal(lit, runs, word_name):
    """Fold integer-literal packed-field inits in one struct literal into
    word inits. Returns (text, ok); ok=False leaves the literal untouched
    (the caller's literal scan then fails loud)."""
    for run in runs:
        word = _bf_bits_name(runs, run, word_name)
        if re.search(r"\n\s*%s\s*:" % re.escape(word), lit):
            return lit, False
        combined = 0
        spans = []
        for f in run["fields"]:
            m = re.search(r"^([ \t]*)%s\s*:\s*([^,\n]+),[ \t]*$" % re.escape(f["name"]),
                          lit, re.M)
            if not m:
                continue
            expr = m.group(2).strip()
            # Accept plain integers and the cpp2rust cast spellings
            # (`(true as u32)`, `(0 as u32)`, `0_u32`).
            cm = re.fullmatch(r"\(\s*([^()]+?)\s*(?:as\s+\w+)?\s*\)", expr)
            if cm:
                expr = cm.group(1).strip()
            if expr == "true":
                val = 1
            elif expr == "false":
                val = 0
            else:
                im = re.fullmatch(r"(0x[0-9a-fA-F_]+|\d+)(?:_u32|_u64|_u16|_u8|_i32|_i64)?", expr)
                if not im:
                    return lit, False
                val = int(im.group(1).replace("_", ""), 0)
            mask = (1 << f["width"]) - 1
            combined |= (val & mask) << f["offset"]
            spans.append(m)
        if not spans:
            continue
        storage = run.get("storage") or "u32"
        indent = spans[0].group(1)
        insert_at = spans[0].start()
        # remove from the end so earlier spans stay valid
        for m in reversed(spans):
            lit = lit[:m.start()] + lit[m.end():]
        lit = (lit[:insert_at] + "%s%s: %d_%s,\n" % (indent, word, combined, storage)
               + lit[insert_at:])
    return lit, True


def _bf_fix_literals(text, name, runs, word_name):
    """Fold packed-field integer literal inits in `name` literals."""
    span = _bf_struct_span(text, name)
    out = []
    pos = 0
    changed = False
    for m in re.finditer(r"\b%s\s*\{" % re.escape(name), text):
        if span and span[0] <= m.start() < span[1]:
            continue
        if m.start() < pos:
            continue
        # `impl Default for Name {` is an impl header, not a literal.
        if re.search(r"\bfor\s*$", text[max(0, m.start() - 40):m.start()]):
            continue
        depth = 0
        j = m.end() - 1
        while j < len(text):
            if text[j] == "{":
                depth += 1
            elif text[j] == "}":
                depth -= 1
                if depth == 0:
                    break
            j += 1
        if j >= len(text):
            continue
        lit = text[m.start():j + 1]
        new_lit, ok = _bf_fold_literal(lit, runs, word_name)
        if ok and new_lit != lit:
            out.append(text[pos:m.start()])
            out.append(new_lit)
            pos = j + 1
            changed = True
    if not changed:
        return text
    out.append(text[pos:])
    return "".join(out)


def _bf_process(text, entry, counts, fails, defer_res=()):
    label = entry.get("union_name") or entry.get("struct_name") or "?"
    if entry.get("status") != "ok":
        if _bf_struct_present(text, entry):
            fails.append("manifest-%s for %s" % (entry.get("status"), label))
        return text
    name, how = _bf_find_struct(text, entry)
    if not name:
        if _bf_struct_present(text, entry):
            fails.append("struct-not-found/ambiguous (%s) for %s" % (how, label))
        return text
    span = _bf_struct_span(text, name)
    if not span:
        fails.append("struct-block-not-found %s" % name)
        return text
    block = text[span[0]:span[1]]
    raw_types = dict(re.findall(r"(?:pub\s+)?([A-Za-z_]\w*):\s*([A-Za-z_]\w*)", block))
    runs = entry.get("runs") or [{
        "storage": entry.get("storage"), "cpp_type": entry["fields"][0]["cpp_type"],
        "fields": entry["fields"]}]
    fields = [f["name"] for f in entry["fields"]]
    if not entry.get("union_name"):
        text = _bf_fix_literals(text, name, runs, entry.get("word_name"))
        span = _bf_struct_span(text, name)
        if not span:
            fails.append("struct-block-not-found %s" % name)
            return text
    body = text[:span[0]] + text[span[1]:]
    for m in re.finditer(r"\b%s\s*\{[^}]*\b(?:%s)\s*:"
                         % (re.escape(name), "|".join(fields)), body):
        fails.append("struct-literal-bitfield line %d: %s"
                     % (body[:m.start()].count("\n") + 1,
                        m.group(0).strip()[:100]))
    if entry.get("union_name") and entry.get("union_field"):
        mid = "." + entry["union_field"]
        text = (text[:span[0]] + _bf_gen_packed(entry, name, runs, raw_types)
                + text[span[1]:])
        return _bf_rewrite_sites(text, fields, mid, counts, fails, text, 0,
                                  defer_res=defer_res, cast_name=name)
    # Packed copies (gated by the manifest): cpp2rust flattens inheritance,
    # so a derived struct (MapClass : RadarClass) carries its own copy of
    # the run fields. Pack every such copy identically, with accessors on
    # each packed struct. Off by default -- modules whose patches already
    # rename hoisted duplicates (foot) must not double-pack.
    packed_names = [name]
    if entry.get("pack_copies"):
        for cand in re.findall(r"pub struct (\w+) \{", text):
            if cand == name or cand in packed_names:
                continue
            cspan = _bf_struct_span(text, cand)
            if not cspan:
                continue
            cblock = text[cspan[0]:cspan[1]]
            if all(len(re.findall(r"\n\s*(?:pub\s+)?%s\s*:"
                                  % re.escape(f["name"]), cblock)) == 1
                   for run in runs for f in run["fields"]):
                packed_names.append(cand)
    # Attributed accessor calls (declared in the manifest, plus any fn
    # whose declared return type names a packed struct): their
    # `(*NAME_get_mut())` receivers rewrite in impl segments too, not only
    # in the attributed pass.
    merged_calls = dict(entry.get("call_returns") or {})
    if entry.get("pack_copies"):
        for fnname, rettype in _bf_fn_return_types(text).items():
            for pn in packed_names:
                if re.search(r"\b%s\b" % re.escape(pn), rettype):
                    merged_calls.setdefault(fnname, pn)

    def extra_for(*tnames):
        names = [cn for cn, ret in merged_calls.items() if ret in tnames]
        if not names:
            return None
        return r"\(\*\s*(?:%s)\s*\(\s*\)\)" % "|".join(
            re.escape(n) for n in names)

    for tname in packed_names:
        tspan = _bf_struct_span(text, tname)
        tblock = text[tspan[0]:tspan[1]]
        traw = dict(re.findall(r"(?:pub\s+)?([A-Za-z_]\w*):\s*([A-Za-z_]\w*)",
                               tblock))
        new_block = _bf_replace_runs(tblock, runs, fails, tname,
                                     entry.get("word_name"))
        if new_block is None:
            return text
        text = text[:tspan[0]] + new_block + text[tspan[1]:]
        text = _bf_fix_literals(text, tname, runs, entry.get("word_name"))
        # Any literal that could not be folded (non-literal initializers)
        # still fails loud here.
        _body = text[:_bf_struct_span(text, tname)[0]] + text[_bf_struct_span(text, tname)[1]:]
        for _m in re.finditer(r"\b%s\s*\{[^}]*\b(?:%s)\s*:"
                              % (re.escape(tname), "|".join(fields)), _body):
            fails.append("struct-literal-bitfield line %d: %s"
                         % (_body[:_m.start()].count("\n") + 1,
                            _m.group(0).strip()[:100]))
        impls_t = _self_impl_blocks(text, tname)
        for (s, e) in reversed(impls_t):
            seg = _bf_rewrite_sites(text[s:e], fields, "", counts, fails,
                                    text, s, extra_recv=extra_for(tname),
                                    defer_res=defer_res, cast_name=tname)
            text = text[:s] + seg + text[e:]
        span2 = _bf_struct_span(text, tname)
        text = (text[:span2[1]] + "\n" + _bf_gen_impl(
                    tname, runs, traw, entry.get("word_name"))
                + text[span2[1]:])
    # Sites outside the impl blocks whose receiver is typed by a parameter
    # or `let` declaration in the same function (`let mut event: *mut
    # EventClass`, `diff: *mut DifficultyClass`): rewrite those receivers
    # only. Anything not attributable this way still fails loud below --
    # a bare `.F` is never guessed at. With packed copies, also attribute
    # calls by their declared return type (global accessors like
    # `Map_20_get_mut() -> &'static mut MapClass`).
    entry2 = dict(entry)
    entry2["call_returns"] = merged_calls
    for pn in packed_names:
        text = _bf_attributed_rewrites(text, pn, fields, counts, entry2)
    # Copy impls (patch-synthesized structs, e.g. radar's MapClass): rewrite
    # this/self sites inside their impl blocks to the same accessors. The
    # patch MUST add the packed fields + accessors for the copy or its own
    # guards fail -- normalize only rewrites the sites.
    copy_impls = list(entry.get("copy_impls") or []) if entry.get("pack_copies") else []
    for cn in copy_impls:
        for (s, e) in reversed(_self_impl_blocks(text, cn)):
            seg = _bf_rewrite_sites(text[s:e], fields, "", counts, fails,
                                    text, s, extra_recv=extra_for(cn, name),
                                    defer_res=defer_res, cast_name=name)
            text = text[:s] + seg + text[e:]
    impls = []
    for pn in packed_names + copy_impls:
        impls += _self_impl_blocks(text, pn)
    alt = "|".join(re.escape(f) for f in fields)
    other_roots = entry.get("other_roots") or {}
    spans = _bf_fn_spans(text)
    typed_cache = {}
    # Method names owned by non-packed structs: their same-named fields
    # (DisplayClass::IsToRedraw) must not fail the scan -- see
    # _bf_attributed_rewrites for the binding-side counter-evidence.
    other_methods = set()
    packed_owners = set(packed_names) | set(copy_impls)
    for owner in re.findall(r"\bimpl\s+(\w+)\s*\{", text):
        if owner in packed_owners:
            continue
        for (s, e) in _self_impl_blocks(text, owner):
            for fm in re.finditer(r"\bfn\s+(\w+)\s*\(", text[s:e]):
                other_methods.add(fm.group(1))
    for m in re.finditer(r"\.(%s)\b(?!\s*\.)" % alt, text):
        if any(s <= m.start() < e for s, e in impls):
            continue
        if _bf_other_typed_site(text, m.start(), name, spans, typed_cache,
                                other_roots, packed_names + copy_impls,
                                other_methods):
            continue
        fails.append("residual-bitfield-access outside impl %s line %d: %s"
                     % (name, text[:m.start()].count("\n") + 1,
                        text[m.start():m.start() + 80].strip()[:100]))
    return text


def apply_bitfields(text, manifest):
    counts = {"assign": 0, "compound_assign": 0,
              "compound_assign_call_recv_double_eval": 0, "read": 0,
              "raw_write": 0, "raw_read": 0, "chained_nonbitfield_left": 0}
    fails = []
    defer_res = tuple(cr["pattern"]
                      for e in manifest for cr in (e.get("chain_roots") or [])) + tuple(
        pat
        for e in manifest
        for _base in (e.get("target_roots") or {})
        for pat in (
            r"\(\*\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut %s(?:_\d+)?\)\)\)"
            % re.escape(_base),
            r"\(\*%s(?:_\d+)?\)" % re.escape(_base)))
    for entry in manifest:
        text = _bf_process(text, entry, counts, fails, defer_res=defer_res)
    if fails:
        raise SystemExit("normalize_cpp2rust: bitfield pass failed:\n"
                         + "\n".join("  - " + f for f in fails))
    print("normalize_cpp2rust: bitfields: %s" % counts, file=sys.stderr)
    return text


def normalize(text: str, hierarchy=None, bitfields=None) -> str:
    text = PRELUDE_RE.sub("", text, count=1)
    text = text.replace("::libc::c_void", "c_void").replace("::libc::c_char", "c_char")
    text = text.replace("libc::c_void", "c_void").replace("libc::c_char", "c_char")
    # `libcc2rs` helpers map onto the libc shim; only `malloc_usable_size`
    # recurs (the `new T[]` destructor shape), and it is a plain libc call.
    text = text.replace("::libcc2rs::", "").replace("libcc2rs::", "")
    text = strip_derives(text)
    text = strip_cpp_attributes(text)
    text = strip_runtime_impls(text)
    text, inheritance_pairs = strip_inheritance_markers(text)
    text = split_top_level_decls(text)
    text = join_pub_item(text)
    text = merge_same_type_impls(text)
    # Hierarchy manifest (optional): concrete pairs join the marker pairs
    # for the field hoist and feed method rebinding; hoist-only pairs join
    # the hoist but are excluded from rebinding (no method cloning, no
    # qualified-call rewrite); pure-virtual pairs are skipped with a
    # warning -- a pure interface has no struct to hoist from, and treating
    # it as concrete crashed on the missing base.
    # A concrete/hoist-only pair whose derived struct is absent belongs to
    # another TU and is skipped; a present derived with a missing base
    # still fails loud in hoist_base_fields.
    hoist_pairs = list(inheritance_pairs)
    rebind_pairs = []
    if hierarchy:
        for pair in hierarchy.get("pairs", []):
            base, derived = pair.get("base"), pair.get("derived")
            if not base or not derived:
                continue
            if pair.get("kind") == "pure_virtual":
                if (base, derived) in hoist_pairs:
                    hoist_pairs.remove((base, derived))
                if (base, derived) in inheritance_pairs or re.search(
                        rf"pub struct {re.escape(derived)} \{{", text):
                    print(
                        "warning: normalize_cpp2rust: skipping hoist for "
                        f"pure-virtual base {base!r} of {derived!r}",
                        file=sys.stderr)
                continue
            if (base, derived) not in hoist_pairs and re.search(
                    rf"pub struct {re.escape(derived)} \{{", text):
                hoist_pairs.append((base, derived))
            if pair.get("kind") == "hoist_only":
                continue
            rebind_pairs.append((base, derived))
    text = hoist_base_fields(text, hoist_pairs)
    if rebind_pairs:
        text = rebind_methods(text, rebind_pairs)
    text = strip_goto_block(text)
    text = resolve_numbered_definitions(text)
    text = strip_comparison_helpers(text)
    text = resolve_numbered_anon_consts(text)
    # `*--ptr` lowers to `*(*ptr.prefix_dec())` -- a doubled dereference that
    # does not compile. This pass has existed in this file but was never
    # registered in the chain, which is why `*--ptr` sites were broken.
    text = strip_double_prefix_deref(text)
    # `assign_unsafe!(expr)` is a plain assignment with a multi-line argument,
    # so it needs the structural strip rather than the line-anchored regex. This
    # pass had also been left out of the chain.
    text = strip_assign_unsafe(text)
    text = add_mut_to_reassigned_locals(text)
    text = add_mut_to_reassigned_args(text)
    text = fix_box_leak(text)
    text, _lazy = fix_static_lazy_cells(text)
    text = stub_asm_symbols(text)
    text = rename_keyword_labels(text)
    text = strip_default_constructor(text)
    text = strip_runtime_macros(text)
    text = strip_libc_calls(text)
    text = re.sub(r"<[^<>]+>::zero_init\(\)", "std::mem::zeroed()", text)
    # Manifest-driven bitfield lowering (scan_bitfields.py output): packed
    # Bits word + get_/set_ accessors, use sites rewritten, fail-loud on
    # address-of/inc-dec/struct-literal/residual sites. Runs late so every
    # other pass has left sites in their final textual shape.
    if bitfields:
        text = apply_bitfields(text, bitfields)
    text = add_repr_c_to_unions(text)
    # Final pass: unique-ify shadowed labels (see uniqueify_shadowed_labels).
    text = uniqueify_shadowed_labels(text)

    # Only import the FFI aliases the module actually uses.
    imports = [name for name in ("c_char", "c_void") if re.search(rf"\b{name}\b", text)]
    prefix = f"use std::ffi::{{{', '.join(imports)}}};\n" if imports else ""
    text = prefix + text.lstrip()
    text = re.sub(r"\n{3,}", "\n\n", text)
    warn_dropped_virtuals(text)
    return text


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("src")
    parser.add_argument("dst")
    parser.add_argument("--hierarchy", metavar="PATH",
                        help="class hierarchy manifest JSON (class_hierarchy.py)")
    parser.add_argument("--bitfields", metavar="PATH",
                        help="bitfield manifest JSON (scan_bitfields.py)")
    args = parser.parse_args()
    hierarchy = None
    if args.hierarchy:
        hierarchy = json.loads(Path(args.hierarchy).read_text())
    bitfields = None
    if args.bitfields:
        bitfields = json.loads(Path(args.bitfields).read_text())
    src, dst = Path(args.src), Path(args.dst)
    # Final-output choke point: strip trailing whitespace from every line so
    # emitted artifacts (e.g. SyncCell lazy-static bodies carrying the source
    # line's indent) never reintroduce `git diff --check` failures.
    text = "\n".join(line.rstrip() for line in
                     normalize(src.read_text(), hierarchy, bitfields)
                     .split("\n"))
    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
