#!/usr/bin/env python3
"""Translate the pipe/straw family with the multi-TU closure and probe each one.

Each filter module (Base64Pipe, CRCStraw, ...) declares its base class in a
header and *defines* it in a separate `.cpp` (`pipe.cpp` / `straw.cpp`), so a
single translation unit cannot see the base's methods. This script builds the
two-TU closure for each module, translates, normalises, and reports whether the
result compiles standalone.

Usage: translate_pipe_family.py [names...]
"""
import argparse
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
TREE = Path("/tmp/opencode/cnc/ra")
SHIM = REPO / "cpp" / "win32shim"
DEFAULT = [
    "b64straw", "b64pipe", "crcstraw", "crcpipe", "lcwstraw", "lcwpipe",
    "blwstraw", "blowpipe", "lzostraw", "lzopipe", "lzwstraw", "lzwpipe",
    "pkstraw", "pkpipe", "rndstraw", "shastraw", "shapipe",
]
BASE_TU = {"straw": "straw.cpp", "pipe": "pipe.cpp"}

# Each filter module calls into its codec, which is a separate translation unit.
# The closure has to include every TU whose symbols appear in the output, or the
# generated Rust refers to functions that are never defined.
# Each module's closure. The list is transitive: `rndstraw` scrambles its seed
# through `RandomClass` *and* `SHAEngine`, so both codec TUs are needed, and
# `sha.cpp` needs nothing further.
EXTRA_TU = {
    "b64straw": ["base64.cpp"],
    "b64pipe": ["base64.cpp"],
    "crcstraw": ["crc.cpp"],
    "crcpipe": ["crc.cpp"],
    "lcwstraw": ["lcw.cpp"],
    "lcwpipe": ["lcw.cpp"],
    "blwstraw": ["blowfish.cpp"],
    "blowpipe": ["blowfish.cpp"],
    "lzostraw": ["lzo1x_c.cpp"],
    "lzopipe": ["lzo1x_c.cpp"],
    "lzwstraw": ["lzw.cpp", "buff.cpp"],
    "lzwpipe": ["lzw.cpp", "buff.cpp"],
    "pkstraw": ["mp.cpp"],
    "pkpipe": ["mp.cpp"],
    "rndstraw": ["random.cpp", "sha.cpp"],
    "shastraw": ["sha.cpp"],
    "shapipe": ["sha.cpp"],
}


def base_of(header_include: str) -> str:
    return "straw" if "straw.h" in header_include else "pipe"


# The prepared extractions under cpp/extracted hold the pre-passed sources for
# the codecs these modules call into. Copy them over the tree copies so the
# closure they form is the one the crates were built against.
PREPARED = {
    "crc.h": "cpp/extracted/crc/crc.h",
    "crc.cpp": "cpp/extracted/crc/crc.cpp",
    "base64.h": "cpp/extracted/base64/base64.h",
    "base64.cpp": "cpp/extracted/base64/base64.cpp",
    "sha.h": "cpp/extracted/sha/sha.h",
    "sha.cpp": "cpp/extracted/sha/sha.cpp",
    "lcw.h": "cpp/extracted/lcw/lcw.h",
    "lcw.cpp": "cpp/extracted/lcw/lcw.cpp",
    "blowfish.h": "cpp/extracted/blowfish/blowfish.h",
    "blowfish.cpp": "cpp/extracted/blowfish/blowfish.cpp",
    "random.h": "cpp/extracted/random/random.h",
    "random.cpp": "cpp/extracted/random/random.cpp",
    "lzw.h": "cpp/extracted/lzw/lzw.h",
}


def prepare(mod, name):
    """Overlay the prepared codec sources onto the copied tree."""
    for filename, source in PREPARED.items():
        src = Path(source)
        if src.exists():
            shutil.copy(src, mod / filename)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("names", nargs="*")
    args = ap.parse_args()
    names = args.names or DEFAULT

    env = dict(os.environ, PATH=str(Path.home() / ".cargo/bin") + ":" + os.environ["PATH"])
    ok, bad = [], []

    for name in names:
        mod = Path(f"/tmp/pipefam/{name}")
        shutil.rmtree(mod, ignore_errors=True)
        mod.mkdir(parents=True)
        shutil.copytree(TREE, mod, dirs_exist_ok=True)
        prepare(mod, name)

        # Determine which base TU the module needs.
        header = mod / f"{name}.h"
        base = "pipe"
        if header.exists():
            text = header.read_text(errors="replace")
            base = base_of(text)
        # The codec TU comes before the base: cpp2rust emits definitions in
        # the order the TUs are listed, and a later TU may call an earlier one.
        tu = [f"{name}.cpp"] + EXTRA_TU.get(name, []) + [BASE_TU[base]]

        def cflags(f: str) -> list[str]:
            return [
                "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
                "-DTRUE_FALSE_DEFINED", "-DWIN32", "-DNDEBUG", "-D_WINDOWS",
                "-D_USRDLL", "-DREDALERT_EXPORTS", "-I.", "-isystem", str(SHIM),
                "-c", f, "-o", f + ".o",
            ]

        (mod / "compile_commands.json").write_text(
            json.dumps(
                [{"directory": str(mod), "file": f, "arguments": cflags(f)} for f in tu],
                indent=1,
            )
        )
        r = subprocess.run(
            ["/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust", "--model=unsafe",
             "--dir=.", "-o", "out.rs"],
            cwd=mod, env=env, capture_output=True, text=True, timeout=600,
        )
        raw = mod / "out.rs"
        if not raw.exists() or raw.stat().st_size < 400:
            bad.append((name, "translate: " + (r.stderr.strip().splitlines() or [""])[-1][:50]))
            continue

        norm = Path(f"/tmp/pipefam/{name}.norm.rs")
        nr = subprocess.run(
            ["python3", str(REPO / "tools/normalize_cpp2rust.py"), str(raw), str(norm)],
            cwd=REPO, env=env, capture_output=True, text=True,
        )
        if not norm.exists():
            bad.append((name, "normalize failed"))
            continue

        pc = Path("/tmp/pipefam/probe")
        shutil.rmtree(pc, ignore_errors=True)
        (pc / "src").mkdir(parents=True)
        shutil.copy(norm, pc / "src" / "generated.rs")
        (pc / "src" / "lib.rs").write_text(
            "pub use cnc_support::postfix;\n"
            "pub use cnc_support::goto_block;\n"
            "pub use cnc_support::goto;\n"
            "mod generated { use crate::postfix::*; use cnc_support::libcshim::*;"
            " include!(\"generated.rs\"); }\n"
        )
        (pc / "Cargo.toml").write_text(
            '[package]\nname="probe"\nversion="0.1.0"\nedition="2021"\n'
            f'[lib]\npath="src/lib.rs"\n[dependencies]\ncnc_support={{path="{REPO / "rust/cnc_support"}"}}\n'
        )
        br = subprocess.run(["cargo", "build"], cwd=pc, env=env,
                            capture_output=True, text=True, timeout=600)
        errs = [l for l in br.stderr.splitlines() if l.startswith("error")]
        (ok if not errs else bad).append((name, errs[0][:70] if errs else f"{norm.stat().st_size}B"))

    print(f"=== COMPILES: {len(ok)}/{len(names)}")
    for n, i in ok:
        print(f"  {n:12} {i}")
    print(f"=== FAILS: {len(bad)}")
    for n, i in bad:
        print(f"  {n:12} {i}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())