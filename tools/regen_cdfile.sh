#!/usr/bin/env bash
# Re-translate cpp/extracted/cdfile (`CDFileClass` from REDALERT/CDFILE.CPP).
# Closure: cdfile.cpp, its cdfile.h, and cdfilestub.h -- the `BufferIOFileClass`
# base spelled over stdio, non-virtual and inline, plus the inline
# `Get_CD_Index` wrapper over the crate's stub ABI.
#
# `tools/prepare_cdfile.py` runs first and asserts the extraction is still
# prepared: the base header routed, the class de-virtualised, the dead
# non-WIN32 includes and the `Get_CD_Index` declaration gone, and the module
# compiling to 0 errors under the harness's flags (which include the shipped
# `WIN32`, the define that makes the measured 158 lines the live set).
#
# `tools/normalize_cpp2rust.py` hoists the base's three fields to the
# derived's offset zero via hierarchy.json (hoist_only).
# `tools/patch_cdfile_output.py` is the second post-step and asserts the
# shape: it spells the qualified base calls' receiver cast, publishes the
# fields, moves the `libc` spellings onto `cnc_support::libcshim`, routes
# `strcat`/`strtok` at the crate's own string routines, and rebinds the CD
# probe at the crate's `#[no_mangle]` symbol.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_cdfile.py" cpp/extracted/cdfile

cd cpp/extracted/cdfile
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/cdfile", "file": "cdfile.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-isystem","$root/cpp/win32shim","-c","cdfile.cpp","-o","cdfile.o"]}]
JSON2
rm -f cdfile.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o cdfile.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/cdfile/cdfile.raw.rs /tmp/cnc_cdfile.1.rs --hierarchy cpp/extracted/cdfile/hierarchy.json
python3 tools/patch_cdfile_output.py /tmp/cnc_cdfile.1.rs /tmp/cnc_cdfile.2.rs
cp /tmp/cnc_cdfile.2.rs rust/cnc_cdfile/src/generated.rs
cp cpp/extracted/cdfile/cdfile.raw.rs rust/cnc_cdfile/generated/cdfile.raw.rs
rm -f cpp/extracted/cdfile/compile_commands.json cpp/extracted/cdfile/cdfile.raw.rs cpp/extracted/cdfile/cdfile.o
echo "done"
