#!/usr/bin/env bash
# Re-translate cpp/extracted/reinf (Red Alert reinforcements).
# Closure: reinf.cpp and reinfstub.h -- the flattened object/team/map closure
# plus recorder hooks. `reinfstub.cpp` is the harness's second TU.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_reinf.py" cpp/extracted/reinf
cd cpp/extracted/reinf
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/reinf", "file": "reinf.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","reinf.cpp","-o","reinf.o"]}]
JSON2
rm -f reinf.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o reinf.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/reinf/reinf.raw.rs /tmp/cnc_reinf.1.rs
python3 tools/patch_reinf_output.py /tmp/cnc_reinf.1.rs /tmp/cnc_reinf.2.rs
cp /tmp/cnc_reinf.2.rs rust/cnc_reinf/src/generated.rs
cp cpp/extracted/reinf/reinf.raw.rs rust/cnc_reinf/generated/reinf.raw.rs
rm -f cpp/extracted/reinf/compile_commands.json cpp/extracted/reinf/reinf.raw.rs cpp/extracted/reinf/reinf.o
echo "done"
