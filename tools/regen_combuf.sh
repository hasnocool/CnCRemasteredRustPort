#!/usr/bin/env bash
# Re-translate cpp/extracted/combuf (CommBufferClass from REDALERT/COMBUF.CPP).
# Closure: combuf.cpp, combuf.h (de-virtualised dtor), combufstub.h --
# mono recorders and ConnectionClass::Command_Name. combufstub.cpp is
# the harness TU and is not translated.
# Stages: prepare -> compile_commands.json -> rm raw -> cpp2rust ->
# normalize -> patch -> copy both files -> cleanup
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_combuf.py" cpp/extracted/combuf
find "$root/cpp/extracted/combuf" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/combuf
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/combuf", "file": "combuf.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","combuf.cpp","-o","combuf.o"]}]
JSON2
rm -f combuf.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o combuf.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/combuf/combuf.raw.rs /tmp/cnc_combuf.1.rs
python3 tools/patch_combuf_output.py /tmp/cnc_combuf.1.rs /tmp/cnc_combuf.2.rs
mkdir -p rust/cnc_combuf/generated
cp /tmp/cnc_combuf.2.rs rust/cnc_combuf/src/generated.rs
cp cpp/extracted/combuf/combuf.raw.rs rust/cnc_combuf/generated/combuf.raw.rs
rm -f cpp/extracted/combuf/compile_commands.json cpp/extracted/combuf/combuf.raw.rs cpp/extracted/combuf/combuf.o
echo "done"
