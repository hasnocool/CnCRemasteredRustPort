#!/usr/bin/env bash
# Re-translate cpp/extracted/ccini (`CCINIClass` from CCINI.CPP).
#
# Closure: `ccini.cpp` and its header, the whole `cnc_ini` database (the
# `INIClass` base plus the straw/pipe/public-key families), and `ccinistub.h`
# (the de-virtualised type database and the digest helper). `ccini.cpp` is the
# **last** translation unit: the INI post-steps' numeric suffixes are
# deterministic for that order.
#
# Post-steps, in order, each asserted:
#   1. normalize_cpp2rust.py        -- generic cpp2rust fixes
#   2. patch_pipe_inherited.py       -- Straw (CacheStraw, Base64Straw) and
#                                       Pipe (Base64Pipe)
#   3. patch_pipe_dispatch.py        -- Get through the straw chain, Put
#                                       through the pipe chain
#   4. patch_ini_output.py           -- the INI assembly: `Int::Error`, the
#                                       base-impl braces, the source/sink
#                                       segments, and the publish pass
#   5. patch_ccini_output.py         -- the flattened `INIClass` prefix, the
#                                       constructor, the base receiver casts,
#                                       and the type/digest ABI
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_ccini.py" cpp/extracted/ccini
find "$root/cpp/extracted/ccini" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
python3 "$root/tools/fix_template_specialization.py" cpp/extracted/ccini/int.cpp

cd cpp/extracted/ccini
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DNDEBUG", "-I.", "-Icstraw",
        "-c", file, "-o", file + ".o",
    ]

# The INI closure first, `ccini.cpp` last (the suffix-stable order).
files = ["ini.cpp", "readline.cpp", "straw.cpp", "pipe.cpp", "xstraw.cpp",
         "xpipe.cpp", "b64straw.cpp", "b64pipe.cpp", "base64.cpp", "buff.cpp",
         "pk.cpp", "mp.cpp", "rndstraw.cpp", "random.cpp", "sha.cpp",
         "fixed.cpp", "crc.cpp", "int.cpp", "cstraw/cstraw.cpp", "ccini.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f ccini.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ccini.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ccini/ccini.raw.rs /tmp/cnc_ccini.1.rs
python3 tools/patch_pipe_inherited.py /tmp/cnc_ccini.1.rs /tmp/cnc_ccini.2.rs Straw:CacheStraw
python3 tools/patch_pipe_inherited.py /tmp/cnc_ccini.2.rs /tmp/cnc_ccini.3.rs Straw:Base64Straw
python3 tools/patch_pipe_inherited.py /tmp/cnc_ccini.3.rs /tmp/cnc_ccini.4.rs Pipe:Base64Pipe
python3 tools/patch_pipe_dispatch.py /tmp/cnc_ccini.4.rs /tmp/cnc_ccini.5.rs "Straw:CacheStraw,Base64Straw" --methods Get
python3 tools/patch_pipe_dispatch.py /tmp/cnc_ccini.5.rs /tmp/cnc_ccini.6.rs "Pipe:Base64Pipe" --methods Put
python3 tools/patch_ini_output.py /tmp/cnc_ccini.6.rs /tmp/cnc_ccini.7.rs
python3 tools/patch_ccini_output.py /tmp/cnc_ccini.7.rs /tmp/cnc_ccini.8.rs
cp /tmp/cnc_ccini.8.rs rust/cnc_ccini/src/generated.rs
cp cpp/extracted/ccini/ccini.raw.rs rust/cnc_ccini/generated/ccini.raw.rs
rm -f cpp/extracted/ccini/compile_commands.json cpp/extracted/ccini/ccini.raw.rs cpp/extracted/ccini/*.o cpp/extracted/ccini/cstraw/*.o
echo "done"
