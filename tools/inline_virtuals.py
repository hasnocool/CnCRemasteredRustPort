#!/usr/bin/env python3
"""Move inline virtual member bodies from a header to its TU, out-of-line.

cpp2rust does not emit bodies for inline virtual members of a module's own
class: it leaves call sites with no definition. Writing the body out-of-line
in the TU (``Ret Class::Name(args) const { body }``) makes cpp2rust emit the
method as an ordinary inherent method.

``rewrite_inline_virtuals(header_text, tu_text)`` finds
``virtual <ret> Name(<args>) [const] { body }`` at class scope in the header
(brace-matched, literal/comment-aware), replaces the body with a ``;``
declaration, and appends the out-of-line definition to the TU. It skips a
member whose out-of-line definition already exists in the TU (so re-running
is a no-op and pre-existing out-of-line overrides are not duplicated), and
skips pure virtuals (``= 0``) and declarations without bodies.

Usage: inline_virtuals.py HEADER TU   (both rewritten in place)
       inline_virtuals.py --selftest
"""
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


def _matching(text: str, open_index: int, opener: str, closer: str) -> int:
    """Index just past the closer matching the opener at `open_index`."""
    depth, i, n = 0, open_index, len(text)
    while i < n:
        skipped = _skip_noncode(text, i)
        if skipped is not None:
            i = skipped
            continue
        if text[i] == opener:
            depth += 1
        elif text[i] == closer:
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    raise ValueError("unbalanced %r" % opener)


def _class_bodies(text: str):
    """(name, body_start, body_end) for every class definition in `text`.

    body_start is just past the opening brace, body_end just past the
    matching closing brace. Forward declarations are skipped.
    """
    out = []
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
            # Scan to the opening brace or the ';' of a forward declaration.
            while k < n:
                skipped = _skip_noncode(text, k)
                if skipped is not None:
                    k = skipped
                    continue
                if text[k] == "{":
                    end = _matching(text, k, "{", "}")
                    out.append((name, k + 1, end - 1))
                    i = end
                    break
                if text[k] == ";":
                    i = k + 1
                    break
                k += 1
            else:
                break
            continue
        i += 1
    return out


def _parse_virtual(text: str, start: int, limit: int):
    """Parse the virtual member at `start` (the `virtual` keyword).

    Returns (name, ret, args, qualifiers, brace_index) or None when the
    member is a destructor, a declaration, a pure virtual, or not a plain
    member function.
    """
    m = re.match(r"virtual\s+", text[start:limit])
    if not m:
        return None
    pos = start + m.end()
    # Return type runs up to the member name: the last identifier before '('.
    paren = text.find("(", pos, limit)
    if paren == -1:
        return None
    head = text[pos:paren]
    nm = re.search(r"(~?\w+)\s*$", head)
    if not nm:
        return None
    name = nm.group(1)
    ret = head[:nm.start()].strip()
    if name.startswith("~") or not ret:
        return None
    try:
        close = _matching(text, paren, "(", ")")
    except ValueError:
        return None
    args = text[paren + 1:close - 1]
    # Qualifiers (const/override/final/noexcept...) up to '{', ';' or '='.
    k = close
    while k < limit:
        skipped = _skip_noncode(text, k)
        if skipped is not None:
            k = skipped
            continue
        if text[k] == "{":
            qualifiers = " ".join(text[close:k].split())
            return name, ret, args, qualifiers, k
        if text[k] in ";=":
            return None
        k += 1
    return None

def _strip_default_args(args: str) -> str:
    """Drop `= default` from each parameter (a definition may not repeat it)."""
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
    cleaned = []
    for part in parts:
        depth = 0
        for i, ch in enumerate(part):
            if ch in "([{":
                depth += 1
            elif ch in ")]}":
                depth -= 1
            elif ch == "=" and depth == 0:
                part = part[:i]
                break
        cleaned.append(part.strip())
    return ", ".join(cleaned)


def rewrite_inline_virtuals(header_text: str, tu_text: str):
    """Move inline virtual bodies from the header to the TU.

    Returns (header_text, tu_text, report) where report is
    {"moved": ["Class::Name", ...], "skipped_existing": [...],
     "skipped_pure": [...]}.
    """
    report = {"moved": [], "skipped_existing": [], "skipped_pure": []}
    edits = []  # (start, end, replacement) in header coordinates
    appends = []

    for cls, body_start, body_end in _class_bodies(header_text):
        i = body_start
        depth = 0
        while i < body_end:
            skipped = _skip_noncode(header_text, i)
            if skipped is not None:
                i = skipped
                continue
            ch = header_text[i]
            if ch == "{":
                depth += 1
                i += 1
                continue
            if ch == "}":
                depth -= 1
                i += 1
                continue
            if depth == 0 and header_text.startswith("virtual", i) and (
                    i == 0 or not (header_text[i - 1].isalnum()
                                   or header_text[i - 1] == "_")):
                parsed = _parse_virtual(header_text, i, body_end)
                if parsed is not None:
                    name, ret, args, qualifiers, brace = parsed
                    end = _matching(header_text, brace, "{", "}")
                    body = header_text[brace + 1:end - 1]
                    qualified = "%s::%s" % (cls, name)
                    if re.search(r"\b%s\s*\(" % re.escape(qualified), tu_text):
                        report["skipped_existing"].append(qualified)
                    else:
                        qual = (" " + qualifiers) if qualifiers else ""
                        appends.append(
                            "%s %s(%s)%s {%s}" % (ret, qualified,
                                                _strip_default_args(args),
                                                qual, body))
                        report["moved"].append(qualified)
                        # Consume a ';' right after the closing brace, and
                        # the blanks before the opening brace.
                        stop = end + 1 if header_text[end:end + 1] == ";" else end
                        begin = brace
                        while begin > i and header_text[begin - 1] in " \t":
                            begin -= 1
                        edits.append((begin, stop, ";"))
                    i = end
                    continue
                # Pure virtual or declaration: record pure virtuals.
                semi = header_text.find(";", i, body_end)
                if semi != -1 and re.search(r"=\s*0\s*$",
                                           header_text[i:semi].rstrip()):
                    nm = re.search(r"(\w+)\s*\(", header_text[i:semi])
                    if nm:
                        report["skipped_pure"].append(
                            "%s::%s" % (cls, nm.group(1)))
            i += 1

    for start, end, replacement in sorted(edits, reverse=True):
        header_text = header_text[:start] + replacement + header_text[end:]

    if appends:
        if tu_text and not tu_text.endswith("\n"):
            tu_text += "\n"
        tu_text += "".join("\n%s\n" % a for a in appends)
    return header_text, tu_text, report


def _selftest() -> int:
    header = (
        "class Root {\n"
        "public:\n"
        "\tint x;\n"
        "\tvirtual int Center(void) const { return x; };\n"
        "\tvirtual void AI(void) {};\n"
        "\tvirtual int WithDefault(int v = 3) const { return v; };\n"
        "\tvirtual void Tick(void) = 0;\n"
        "\tint Plain(void) { return x; }\n"
        "};\n"
        "class Other {\n"
        "public:\n"
        "\tvirtual int Get(void) const { return \"}\"; }\n"
        "};\n"
    )
    tu = "int Other::Get(void) const { return 2; }\n"
    new_header, new_tu, report = rewrite_inline_virtuals(header, tu)
    assert report["moved"] == ["Root::Center", "Root::AI",
                               "Root::WithDefault"], report
    assert report["skipped_existing"] == ["Other::Get"], report
    assert report["skipped_pure"] == ["Root::Tick"], report
    assert "virtual int Center(void) const;" in new_header, new_header
    assert "virtual void AI(void);" in new_header, new_header
    assert "virtual void Tick(void) = 0;" in new_header, new_header
    assert "int Plain(void) { return x; }" in new_header, new_header
    assert "int Root::Center(void) const { return x; }" in new_tu, new_tu
    assert "int Root::WithDefault(int v) const { return v; }" in new_tu, new_tu
    assert "virtual int WithDefault(int v = 3) const;" in new_header, new_header
    assert "void Root::AI(void) {}" in new_tu, new_tu
    # Idempotent: a second pass moves nothing and changes nothing.
    again_header, again_tu, again = rewrite_inline_virtuals(new_header, new_tu)
    assert again["moved"] == [], again
    assert again_header == new_header and again_tu == new_tu
    print("inline_virtuals selftest: ok (%d moved, %d skipped-existing, "
          "%d pure)" % (len(report["moved"]),
                        len(report["skipped_existing"]),
                        len(report["skipped_pure"])))
    return 0


def main() -> int:
    if len(sys.argv) == 2 and sys.argv[1] == "--selftest":
        return _selftest()
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    header_path, tu_path = Path(sys.argv[1]), Path(sys.argv[2])
    header_text = header_path.read_text()
    tu_text = tu_path.read_text()
    new_header, new_tu, report = rewrite_inline_virtuals(header_text, tu_text)
    if new_header != header_text:
        header_path.write_text(new_header)
    if new_tu != tu_text:
        tu_path.write_text(new_tu)
    print("inline_virtuals: %d moved, %d skipped-existing, %d pure-virtual "
          "skipped" % (len(report["moved"]), len(report["skipped_existing"]),
                       len(report["skipped_pure"])))
    for name in report["moved"]:
        print("  moved %s" % name)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
