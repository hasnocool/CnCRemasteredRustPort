#!/usr/bin/env python3
"""Apply the closure-specific fixes the `cdfile` translation needs.

`REDALERT/CDFILE.CPP` is `CDFileClass`, the multiple-directory search layer over
`BufferIOFileClass`. `tools/prepare_cdfile.py` routes the base at
`cdfilestub.h`, a non-virtual inline POSIX spelling, so cpp2rust emits the
base's members into `impl BufferIOFileClass` and keeps the module's qualified
calls' spelling. This patch supplies what that shape still needs:

1. **The base's three fields hoisted to the derived's offset zero** (done
   by the normaliser via `hierarchy.json`, hoist_only pair), in
   declaration order. The qualified `BufferIOFileClass::X(this, ...)`
   calls reinterpret `*mut CDFileClass` as `*mut BufferIOFileClass`,
   which C++'s single inheritance makes sound because the base sits
   first; the Rust struct has to spell that layout.
2. **The receiver cast.** Inside `impl CDFileClass` the receiver is
   `*mut CDFileClass`; each qualified base call spells `this as *mut
   BufferIOFileClass`.
3. **The fields published.** cpp2rust leaves them private; the wrapper reads
   and writes them.
4. **`libc`/CRT spellings onto `cnc_support::libcshim`.**
5. **The two string routines the shim does not carry.** `strcat` and `strtok`
   are supplied by the crate (`crate::cnc_strcat`, `crate::cnc_strtok`);
   `strtok` keeps libc's static cursor contract because the module relies on
   the `strtok(NULL, ";")` continuation.
6. **The CD probe.** cpp2rust suffixes the extern with an overload index
   (`cnc_cdfile_get_cd_index_1`); the call is routed at the crate's
   `#[no_mangle]` symbol, which is also what the C++ side links.

Usage: patch_cdfile_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

BASE = "BufferIOFileClass"
DERIVED = "CDFileClass"

BASE_FIELDS = ("Rights", "Filename", "Handle")
DERIVED_FIELDS = BASE_FIELDS + ("IsDisabled",)

CONSTANTS = (
    ("EACCES", "13"),
    ("EBADF", "9"),
    ("EINVAL", "22"),
    ("EIO", "5"),
    ("ENOENT", "2"),
    ("ENOMEM", "12"),
    ("ENOSPC", "28"),
    ("SEEK_CUR", "1 /* SEEK_CUR */"),
    ("SEEK_SET", "0 /* SEEK_SET */"),
    ("SEEK_END", "2 /* SEEK_END */"),
)




def strip_hoist_blank_lines(text, expected):
    """Remove blank lines the normaliser's hoist inserted in derived
    struct bodies (one after each hoisted block)."""
    for name, count in expected.items():
        marker = "pub struct %s {" % name
        i = text.index(marker)
        brace = i + len(marker) - 1
        depth = 0
        for k in range(brace, len(text)):
            if text[k] == "{":
                depth += 1
            elif text[k] == "}":
                depth -= 1
                if depth == 0:
                    break
        lines = text[brace + 1:k].split("\n")
        inner = lines[1:-1]
        kept = [line for line in inner if line.strip()]
        removed = len(inner) - len(kept)
        if removed != count:
            raise SystemExit(
                "patch_cdfile_output: %s has %d hoist blank lines, "
                "expected %d" % (name, removed, count))
        text = (text[:brace + 1] + "\n" + "\n".join(kept) + "\n"
                + text[k:])
    return text


def impl_blocks(text):
    for match in re.finditer(r"^impl (\w+) \{", text, re.M):
        brace = match.end() - 1
        depth = 0
        for k in range(brace, len(text)):
            if text[k] == "{":
                depth += 1
            elif text[k] == "}":
                depth -= 1
                if depth == 0:
                    yield (match.start(), k + 1, match.group(1))
                    break


def cast_receiver(text):
    out = text
    blocks = sorted(impl_blocks(text), reverse=True)
    for start, end, kind in blocks:
        if kind != DERIVED:
            continue
        block = out[start:end]
        block = re.sub(
            r"\b%s::(\w+)\(this\b" % re.escape(BASE),
            lambda m: "%s::%s(this as *mut %s" % (BASE, m.group(1), BASE),
            block)
        block = re.sub(
            r"\b%s::(\w+)\(\(this\)\.cast_const\(\)\)" % re.escape(BASE),
            lambda m: "%s::%s(this as *const %s)" % (BASE, m.group(1), BASE),
            block)
        out = out[:start] + block + out[end:]
    if "this as *mut BufferIOFileClass" not in out:
        raise SystemExit("patch_cdfile_output: no mutable receiver was cast")
    return out


def publish_state(text):
    for struct_name, fields in ((BASE, BASE_FIELDS), (DERIVED, DERIVED_FIELDS)):
        marker = "pub struct %s {" % struct_name
        i = text.index(marker)
        j = text.index("\n}\n", i)
        body = text[i:j]
        for name in fields:
            body = re.sub(r"\n(\s*)(pub\s+)?%s:" % re.escape(name),
                          lambda m: "\n%spub %s:" % (m.group(1), name), body)
        text = text[:i] + body + text[j:]
    for name in DERIVED_FIELDS:
        if re.search(r"\n\s*pub %s\s*:" % re.escape(name), text) is None:
            raise SystemExit("patch_cdfile_output: %s is still private" % name)
    return text


def route_libc(text):
    text = text.replace("free_unsafe(", "cnc_free(")
    text = text.replace("(*cpp2rust_errno_unsafe())", "cnc_errno()")
    if "cpp2rust_errno_unsafe" in text:
        raise SystemExit("patch_cdfile_output: an errno access survived")
    for name in ("fopen", "fclose", "fflush", "fseek", "ftell"):
        text = text.replace("libc::%s(" % name, "cnc_%s(" % name)
    text = text.replace("::libc::c_long", "i64")
    text = text.replace("::libc::FILE", "c_void")
    for name, value in CONSTANTS:
        text = text.replace("::libc::%s" % name, value)
        text = text.replace("libc::%s" % name, value)
    text = text.replace("strtok_9(", "crate::cnc_strtok(")
    text = text.replace("cnc_strcat(", "crate::cnc_strcat(")
    if re.search(r"\blibc::", text):
        raise SystemExit("patch_cdfile_output: a libc-qualified name survived")
    if "strtok_9" in text:
        raise SystemExit("patch_cdfile_output: an unresolved strtok survived")
    return text


def route_cd_probe(text):
    if "cnc_cdfile_get_cd_index_1" not in text:
        raise SystemExit(
            "patch_cdfile_output: the CD probe call shape changed")
    text = text.replace("cnc_cdfile_get_cd_index_1(", "crate::cnc_cdfile_get_cd_index(")
    if "cnc_cdfile_get_cd_index_1" in text:
        raise SystemExit("patch_cdfile_output: a suffixed CD probe survived")
    return text


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "pub struct %s {" % DERIVED not in text:
        raise SystemExit("patch_cdfile_output: the derived struct is missing")
    if "impl %s {" % BASE not in text:
        raise SystemExit("patch_cdfile_output: the base's impl is missing")
    for method in ("Set_Search_Drives", "Set_Name", "Set_CD_Drive",
                   "Add_Search_Drive", "Clear_Search_Drives",
                   "Refresh_Search_Drives", "Get_Search_Path", "Open_5",
                   "Open_6"):
        if "fn %s(" % method not in text:
            raise SystemExit("patch_cdfile_output: %s did not survive" % method)
    text = strip_hoist_blank_lines(text, {DERIVED: 1})

    text = cast_receiver(text)
    text = publish_state(text)
    text = route_libc(text)
    text = route_cd_probe(text)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_cdfile_output: braces unbalanced by %d" % depth)
    dest.write_text(text)
    print("patch_cdfile_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
