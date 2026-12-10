#!/usr/bin/env bash
# Re-translate cpp/extracted/dynavec (the Red Alert DynamicVectorClass).
#
# `DYNAVEC.CPP` is compiled out in the shipped build (`#if (0)` wraps the
# whole file; 0 own live lines). The pre-pass resurrects the body and
# de-templates `DynamicVectorClass<T>` to the concrete `unsigned char`
# element (cpp2rust has no template support), over a stub `VectorClass`
# carrying the shipped template bodies.
#
# Stages, verbatim:
#   prepare -> compile_commands.json -> rm raw -> cpp2rust -> normalize -> patch
#   -> copy both files -> cleanup
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_dynavec.py" cpp/extracted/dynavec

cd cpp/extracted/dynavec
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/dynavec", "file": "dynavec.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","dynavec.cpp","-o","dynavec.o"]}]
JSON2
rm -f dynavec.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o dynavec.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/dynavec/dynavec.raw.rs /tmp/cnc_dynavec.1.rs
python3 tools/patch_dynavec_output.py /tmp/cnc_dynavec.1.rs /tmp/cnc_dynavec.2.rs
mkdir -p rust/cnc_dynavec/generated
cp /tmp/cnc_dynavec.2.rs rust/cnc_dynavec/src/generated.rs
cp cpp/extracted/dynavec/dynavec.raw.rs rust/cnc_dynavec/generated/dynavec.raw.rs
rm -f cpp/extracted/dynavec/compile_commands.json cpp/extracted/dynavec/dynavec.raw.rs cpp/extracted/dynavec/dynavec.o
echo "done"
