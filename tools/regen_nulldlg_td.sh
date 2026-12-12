#!/usr/bin/env bash
# Re-translate cpp/extracted/nulldlg_td (`Smart_Printf`, `Hex_Dump_Data`,
# `itoh` from TIBERIANDAWN/NULLDLG.CPP).
#
# Closure: nulldlg_td.cpp plus nulldlgtdstub.h -- the two EXTERNS.H
# debug bools, Special.IsMonoEnabled, Mono_Printf, and the libc
# surface (printf/vsprintf/memcpy) the three live bodies reach.
# Everything else in the shipped file is inside `#if (0)` (lines 54
# to 8169) and is excluded by the preprocessor before cpp2rust ever
# sees it; the extraction keeps those bytes verbatim and they are
# never translated.
#
# `tools/prepare_nulldlg_td.py` runs first and asserts the extraction
# is still prepared: the four umbrella includes routed at the stub,
# the extraction byte-identical to the shipped file modulo that
# routing, the `#if (0)` block and the three live functions verbatim,
# the closure names reached and no dead entry point reached in the
# preprocessed output, and both TUs compiling clean.
#
# `tools/patch_nulldlg_td_output.py` is the second post-step: it
# binds the three extern globals to their plain C++ symbol names,
# routes `printf` through a crate helper on the C heap's stdio,
# defines the variadic `Mono_Printf` over the crate recorder, and
# asserts the three live bodies are present and no dead body was
# translated.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_nulldlg_td.py" cpp/extracted/nulldlg_td
find "$root/cpp/extracted/nulldlg_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/nulldlg_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/nulldlg_td", "file": "nulldlg_td.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","nulldlg_td.cpp","-o","nulldlg_td.o"]}]
JSON2
rm -f nulldlg_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o nulldlg_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/nulldlg_td/nulldlg_td.raw.rs /tmp/cnc_nulldlg_td.1.rs
python3 tools/patch_nulldlg_td_output.py /tmp/cnc_nulldlg_td.1.rs /tmp/cnc_nulldlg_td.2.rs
mkdir -p rust/cnc_nulldlg_td/generated rust/cnc_nulldlg_td/src
cp /tmp/cnc_nulldlg_td.2.rs rust/cnc_nulldlg_td/src/generated.rs
cp cpp/extracted/nulldlg_td/nulldlg_td.raw.rs rust/cnc_nulldlg_td/generated/nulldlg_td.raw.rs
rm -f cpp/extracted/nulldlg_td/compile_commands.json cpp/extracted/nulldlg_td/nulldlg_td.raw.rs
echo "done"
