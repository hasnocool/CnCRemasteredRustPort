#!/usr/bin/env bash
# Re-translate GETCPU.CPP. CPUID.ASM's three-symbol closure is bound by lib.rs.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_getcpu.py" cpp/extracted/getcpu
cd cpp/extracted/getcpu
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/getcpu", "file": "getcpu.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","getcpu.cpp","-o","getcpu.o"]}]
JSON2
rm -f getcpu.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o getcpu.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/getcpu/getcpu.raw.rs /tmp/cnc_getcpu.1.rs
python3 tools/patch_getcpu_output.py /tmp/cnc_getcpu.1.rs /tmp/cnc_getcpu.2.rs
cp /tmp/cnc_getcpu.2.rs rust/cnc_getcpu/src/generated.rs
cp cpp/extracted/getcpu/getcpu.raw.rs rust/cnc_getcpu/generated/getcpu.raw.rs
rm -f cpp/extracted/getcpu/compile_commands.json cpp/extracted/getcpu/getcpu.raw.rs cpp/extracted/getcpu/getcpu.o
echo "done"
