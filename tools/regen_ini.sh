#!/usr/bin/env bash
# Re-translate cpp/extracted/ini (`INIClass`). Closure: ini.cpp, readline.cpp,
# and the stream families it actually drives (base64 straw/pipe, cache straw
# from ../cstraw, buffer straw/pipe) plus the public-key engine pk.cpp/mp.cpp/
# sha.cpp (for `Put_PKey`/`Get_PKey` and their randomiser and digest),
# fixed.cpp, crc.cpp and int.cpp.
#
# `tools/prepare_ini.py` runs first and trims the closure to its Straw/Pipe half:
# the file overloads (`Load(FileClass &)`, `Save(FileClass &)`,
# `Read_Line(FileClass &)`) are adapters that bind a `FileStraw(file)`
# temporary to a non-const reference -- the MSVC-ism modern clang rejects -- and
# they are the only reason the whole `wwfile.h` closure is in the header. The
# stream overloads they delegate to survive, and `function.h` is dropped from
# readline.cpp.
#
# Post-steps, in order, each asserted:
#   1. normalize_cpp2rust.py        -- generic cpp2rust fixes
#   2. patch_pipe_inherited.py       -- once per base family: Straw (CacheStraw,
#                                       Base64Straw) and Pipe (Base64Pipe)
#   3. patch_pipe_dispatch.py        -- once per base: Get through the straw
#                                       chain, Put through the pipe chain
#   4. patch_ini_output.py           -- the closure-specific assembly: the
#                                       `Int::Error` static int.h declares and
#                                       nothing defines, the base-impl braces
#                                       both dispatch splices drop, the
#                                       source/sink stub segments the harness
#                                       links behind the chain, and the
#                                       publish pass for INIClass
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/ini
python3 "$root/tools/prepare_ini.py" .
find "$root/cpp/extracted/ini" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
python3 "$root/tools/fix_template_specialization.py" int.cpp
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DNDEBUG", "-I.", "-I../cstraw",
        "-c", file, "-o", file + ".o",
    ]

# The INI reader drives three segment families: the straw chain it reads
# through (CacheStraw and Base64Straw), the pipe chain it writes through
# (Base64Pipe), and the public-key engine (`pk.cpp` needs `mp.cpp` for
# `XMP_Randomize`, `sha.cpp` for its digest, and `cstraw.cpp` for the
# `CacheStraw` the extracted `INIClass` names).
files = ["ini.cpp", "readline.cpp", "straw.cpp", "pipe.cpp", "xstraw.cpp",
         "xpipe.cpp", "b64straw.cpp", "b64pipe.cpp", "base64.cpp", "buff.cpp",
         "pk.cpp", "mp.cpp", "rndstraw.cpp", "random.cpp", "sha.cpp",
         "fixed.cpp", "crc.cpp", "int.cpp", "../cstraw/cstraw.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f ini.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ini.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ini/ini.raw.rs /tmp/cnc_ini.1.rs --hierarchy cpp/extracted/ini/hierarchy.json
# Two base families in one closure: the straw chain INI reads through (with
# both of its derived segments) and the pipe chain it writes through.
python3 tools/patch_pipe_inherited.py /tmp/cnc_ini.1.rs /tmp/cnc_ini.2.rs Straw:CacheStraw
python3 tools/patch_pipe_inherited.py /tmp/cnc_ini.2.rs /tmp/cnc_ini.3.rs Straw:Base64Straw
python3 tools/patch_pipe_inherited.py /tmp/cnc_ini.3.rs /tmp/cnc_ini.4.rs Pipe:Base64Pipe
python3 tools/patch_pipe_dispatch.py /tmp/cnc_ini.4.rs /tmp/cnc_ini.5.rs "Straw:CacheStraw,Base64Straw" --methods Get
python3 tools/patch_pipe_dispatch.py /tmp/cnc_ini.5.rs /tmp/cnc_ini.6.rs "Pipe:Base64Pipe" --methods Put
python3 tools/patch_ini_output.py /tmp/cnc_ini.6.rs /tmp/cnc_ini.7.rs
cp /tmp/cnc_ini.7.rs rust/cnc_ini/src/generated.rs
cp cpp/extracted/ini/ini.raw.rs rust/cnc_ini/generated/ini.raw.rs
rm -f cpp/extracted/ini/compile_commands.json cpp/extracted/ini/ini.raw.rs
echo "done"