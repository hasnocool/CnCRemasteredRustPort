#!/usr/bin/env python3
"""Prepare-side scan: C++ headers -> bitfield manifest (JSON list on stdout).

Ported from the /tmp/bitfield-proto prototype, extended with run-splitting
metadata for mixed structs (bitfields among plain members).

Manifest entry (all keys always present):
  source, union_name, union_field, sibling ([cpp_type, field] or null),
  struct_name, storage (entry-level: the single run's storage, else null),
  total_bits, padding [{cpp_type, width}],
  fields [{name, cpp_type, width, offset, signed, run}]  -- offset is
    run-relative (cumulative within the field's run; for a single run that
    is the plain cumulative offset),
  plain_members [str], runs [{storage, total_bits, cpp_type,
    fields [{name, cpp_type, width, offset, signed}]}],
  status: ok | unsupported-mixed | unsupported-mixed-types |
          unsupported-padding | unsupported-overflow

Shapes:
  typedef union { <scalar> <F>; struct { <type> <name>:<w>; ... } <Sub>; } <U>;
    -> one entry, storage = unsigned counterpart of the sibling scalar
       (CELL=signed short -> u16). Plain members inside the anon struct, or
       more than one run there, -> unsupported-mixed.
  struct/class whose members are all bitfields of one type -> ok, one run.
  Mixed struct/class: each contiguous run of same-type bitfields becomes a
    run (the normalize pass lowers each run to one in-place Bits word).
    A run is feasible only if its total width fits the unsigned counterpart
    of its type (one MSVC container); wider -> unsupported-overflow.
    Adjacent runs of differing types -> unsupported-mixed-types.
Unnamed bitfields (`unsigned :3;`) -> unsupported-padding (recorded).
"""
import argparse
import json
import re
import sys
from pathlib import Path

BF_CHUNK = re.compile(r"^([A-Za-z_][\w\s]*?)\s+([A-Za-z_]\w*)\s*:\s*(\d+)\s*$", re.S)
PAD_CHUNK = re.compile(r"^([A-Za-z_][\w\s]*?)\s*:\s*(\d+)\s*$", re.S)
PLAIN_CHUNK = re.compile(
    r"^([\w\s\*&]+?)\s*([A-Za-z_]\w*)\s*(?:\[[^\]]*\])?\s*(?:=.*)?$", re.S)
TYPEDEF = re.compile(r"typedef\s+([\w\s]+?)\s+([A-Za-z_]\w*)\s*;")
ANON_STRUCT = re.compile(r"struct\s*\{(.*?)\}\s*([A-Za-z_]\w*)\s*;", re.S)
STRUCT_HEAD = re.compile(r"(?:struct|class)\s+([A-Za-z_]\w*)\s*(?::[^{;]*)?\{")


def resolve(t, typedefs, seen=()):
    t = " ".join(str(t).split())
    while t in typedefs and t not in seen:
        seen += (t,)
        t = " ".join(typedefs[t].split())
    return t


def unsigned_counterpart(prim):
    words = [w for w in str(prim).split() if w not in ("signed", "unsigned")]
    p = " ".join(words)
    return {"": "u32", "char": "u8", "short": "u16", "short int": "u16",
            "int": "u32", "long": "u32", "long int": "u32",
            "long long": "u64", "bool": "u8"}.get(p)


def smallest_unsigned(total):
    for bits, t in [(8, "u8"), (16, "u16"), (32, "u32"), (64, "u64")]:
        if total <= bits:
            return t
    return None


def is_signed(cpp_type):
    words = cpp_type.split()
    return bool(words) and (re.search(r"\bsigned\b", cpp_type) is not None
                            or words[0] in ("int", "short", "long", "char"))


def _skip_block(text, open_idx):
    depth = 0
    for i in range(open_idx, len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                return i + 1
    return len(text)


def parse_members(body):
    """Ordered top-level members of a struct/class body.

    Returns [{kind: bitfield|padding|plain, ...}]. Method declarations and
    bodies, access specifiers and typedefs are transparent (skipped, they do
    not break a bitfield run and are not data members).
    """
    members = []
    start = 0
    i = 0
    n = len(body)
    while i < n:
        c = body[i]
        if c == "{":
            i = _skip_block(body, i)
            start = i
            continue
        if c == ";":
            chunk = body[start:i].strip()
            i += 1
            start = i
            _classify(chunk, members)
            continue
        i += 1
    return members


def _classify(chunk, members):
    while True:
        m = re.match(r"(?:public|private|protected)\s*:\s*", chunk)
        if not m:
            break
        chunk = chunk[m.end():].strip()
    if not chunk or chunk.startswith("typedef"):
        return
    if "(" in chunk:
        eq, par = chunk.find("="), chunk.find("(")
        if eq == -1 or par < eq:
            return  # method declaration: transparent
    m = BF_CHUNK.match(chunk)
    if m:
        members.append({"kind": "bitfield",
                        "cpp_type": " ".join(m.group(1).split()),
                        "name": m.group(2), "width": int(m.group(3))})
        return
    m = PAD_CHUNK.match(chunk)
    if m:
        members.append({"kind": "padding",
                        "cpp_type": " ".join(m.group(1).split()),
                        "width": int(m.group(2))})
        return
    m = PLAIN_CHUNK.match(chunk)
    if m:
        members.append({"kind": "plain",
                        "cpp_type": " ".join(m.group(1).split()),
                        "name": m.group(2), "text": chunk})
        return
    members.append({"kind": "plain", "cpp_type": "", "name": None, "text": chunk})


def build_runs(members, typedefs):
    """Group ordered members into bitfield runs.

    Returns (runs, plain_members, padding, mixed_types). Each run:
    {cpp_type, storage, total_bits, fields[{name,cpp_type,width,offset,signed}]}.
    Storage is the unsigned counterpart of the run type (resolved through
    typedefs), else the smallest unsigned covering the run; a run wider than
    its counterpart is left for the caller to flag unsupported-overflow.
    """
    runs, plain, pads = [], [], []
    mixed_types = False
    prev_bitfield = False
    for m in members:
        if m["kind"] == "bitfield":
            if runs and prev_bitfield and runs[-1]["cpp_type"] == m["cpp_type"]:
                runs[-1]["fields"].append(m)
            else:
                if runs and prev_bitfield:
                    mixed_types = True
                runs.append({"cpp_type": m["cpp_type"], "fields": [m]})
            prev_bitfield = True
        elif m["kind"] == "padding":
            pads.append({"cpp_type": m["cpp_type"], "width": m["width"]})
            prev_bitfield = False
        else:
            plain.append(m["name"] if m.get("name") else m["text"])
            prev_bitfield = False
    out = []
    for r in runs:
        total = sum(f["width"] for f in r["fields"])
        prim = resolve(r["cpp_type"], typedefs)
        storage = unsigned_counterpart(prim) or smallest_unsigned(total)
        off = 0
        fields = []
        for f in r["fields"]:
            fields.append({"name": f["name"], "cpp_type": f["cpp_type"],
                           "width": f["width"], "offset": off,
                           "signed": is_signed(f["cpp_type"])})
            off += f["width"]
        out.append({"storage": storage, "total_bits": total,
                    "cpp_type": r["cpp_type"], "fields": fields})
    return out, plain, pads, mixed_types


def _status(pads, mixed_types, overflow, mixed):
    if pads:
        return "unsupported-padding"
    if mixed_types:
        return "unsupported-mixed-types"
    if overflow:
        return "unsupported-overflow"
    if mixed:
        return "unsupported-mixed"
    return "ok"


def _entry(source, runs, plain, pads, status, union_name=None, union_field=None,
           sibling=None, struct_name=None, storage=None):
    fields = []
    for idx, r in enumerate(runs):
        for f in r["fields"]:
            fields.append({**f, "run": idx})
    total = sum(r["total_bits"] for r in runs) + sum(p["width"] for p in pads)
    if storage is None and len(runs) == 1:
        storage = runs[0]["storage"]
    return {"source": str(source), "union_name": union_name,
            "union_field": union_field, "sibling": sibling,
            "struct_name": struct_name, "storage": storage,
            "total_bits": total, "padding": pads, "fields": fields,
            "plain_members": plain, "runs": runs, "status": status}


def brace_block(text, open_idx):
    depth = 0
    for i in range(open_idx, len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                return text[open_idx + 1:i], i
    return None, -1


def union_blocks(text):
    """[(union_name, body, body_start)] for each union definition."""
    out = []
    for m in re.finditer(r"(?:typedef\s+)?union\s*(?:([A-Za-z_]\w*)\s*)?\{", text):
        body, end = brace_block(text, m.end() - 1)
        if body is None:
            continue
        tail = re.match(r"\s*([A-Za-z_]\w*)?\s*;", text[end + 1:end + 60])
        name = m.group(1) or (tail.group(1) if tail else None)
        out.append((name, body, m.end()))
    return out


def scan(path):
    text = Path(path).read_text(errors="ignore")
    text = re.sub(r"//[^\n]*", "", text)
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    typedefs = {m.group(2): m.group(1) for m in TYPEDEF.finditer(text)}
    out = []
    covered = []
    for uname, body, body_start in union_blocks(text):
        sm = ANON_STRUCT.search(body)
        if not sm:
            continue
        members = parse_members(sm.group(1))
        if not any(m["kind"] == "bitfield" for m in members):
            continue
        covered.append((body_start + sm.start(), body_start + sm.end()))
        sibling = None
        for line in body.splitlines():
            if "struct" in line:
                break
            mm = re.match(r"\s*([\w\s]+?)\s+([A-Za-z_]\w*)\s*;", line)
            if mm:
                sibling = [mm.group(1).strip(), mm.group(2)]
                break
        runs, plain, pads, mixed_types = build_runs(members, typedefs)
        storage = None
        overflow = False
        if sibling:
            storage = unsigned_counterpart(resolve(sibling[0], typedefs))
            if storage and sum(r["total_bits"] for r in runs) > int(storage[1:]):
                overflow = True
        if not storage and runs:
            storage = runs[0]["storage"]
        mixed = bool(plain) or len(runs) > 1
        status = _status(pads, mixed_types, overflow, mixed)
        out.append(_entry(path, runs, plain, pads, status, union_name=uname,
                          union_field=sm.group(2), sibling=sibling,
                          storage=storage))
    for m in STRUCT_HEAD.finditer(text):
        if any(s <= m.start() < e for s, e in covered):
            continue
        body, _end = brace_block(text, m.end() - 1)
        if body is None:
            continue
        members = parse_members(body)
        if not any(mm["kind"] == "bitfield" for mm in members):
            continue
        runs, plain, pads, mixed_types = build_runs(members, typedefs)
        overflow = False
        for r in runs:
            counterpart = unsigned_counterpart(resolve(r["cpp_type"], typedefs))
            if counterpart and r["total_bits"] > int(counterpart[1:]):
                overflow = True
            if not counterpart and r["total_bits"] > 64:
                overflow = True
        status = _status(pads, mixed_types, overflow, False)
        out.append(_entry(path, runs, plain, pads, status,
                          struct_name=m.group(1)))
    return out


SELFTEST_HEADER = """
typedef signed short CELL;
typedef union {
    CELL Cell;
    struct {
        unsigned X : 7;
        unsigned Y : 7;
    } Sub;
} CELL_COMPOSITE;
struct Flags { unsigned a : 3; unsigned b : 5; };
struct Mixed {
    int x;
    unsigned IsActive : 1;
    unsigned IsRecent : 1;
    int y;
};
struct Padded { unsigned : 3; unsigned a : 4; };
struct MixedTypes { unsigned a : 3; signed b : 4; };
struct TooWide { unsigned a : 33; };
"""


def selftest():
    import tempfile
    with tempfile.TemporaryDirectory() as d:
        p = Path(d) / "selftest.h"
        p.write_text(SELFTEST_HEADER)
        entries = scan(p)
    by = {e["union_name"] or e["struct_name"]: e for e in entries}
    def check(cond, msg):
        if not cond:
            raise SystemExit("scan_bitfields selftest FAIL: %s" % msg)
    c = by["CELL_COMPOSITE"]
    check(c["status"] == "ok" and c["storage"] == "u16", "coord union ok/u16")
    check([(f["name"], f["offset"], f["width"]) for f in c["fields"]]
          == [("X", 0, 7), ("Y", 7, 7)], "coord offsets")
    f = by["Flags"]
    check(f["status"] == "ok" and f["storage"] == "u32", "pure flags ok/u32")
    check([x["offset"] for x in f["fields"]] == [0, 3], "flags offsets")
    mx = by["Mixed"]
    check(mx["status"] == "ok" and mx["plain_members"] == ["x", "y"],
          "mixed ok with plain members")
    check(len(mx["runs"]) == 1 and mx["runs"][0]["storage"] == "u32"
          and mx["runs"][0]["total_bits"] == 2, "mixed single run")
    check(by["Padded"]["status"] == "unsupported-padding", "padding status")
    check(by["MixedTypes"]["status"] == "unsupported-mixed-types",
          "mixed-types status")
    check(by["TooWide"]["status"] == "unsupported-overflow", "overflow status")
    print("scan_bitfields selftest: PASS (%d entries)" % len(entries))
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("headers", nargs="*", metavar="HEADER")
    ap.add_argument("--selftest", action="store_true",
                    help="run the built-in coordstub-shape selftest")
    args = ap.parse_args()
    if args.selftest:
        return selftest()
    entries = []
    for p in args.headers:
        entries += scan(p)
    print(json.dumps(entries, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
