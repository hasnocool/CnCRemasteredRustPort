#!/usr/bin/env bash
# Re-translate cpp/extracted/factory_td (`FactoryClass`, Tiberian Dawn).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_factory_td.py" cpp/extracted/factory_td

cd cpp/extracted/factory_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/factory_td", "file": "factory.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","factory.cpp","-o","factory.o"]},
{"directory": "$root/cpp/extracted/factory_td", "file": "factorystub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","factorystub.cpp","-o","factorystub.o"]}]
JSON2
rm -f factory.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o factory.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/factory_td/factory.raw.rs /tmp/cnc_factory_td.1.rs
python3 tools/patch_factory_td_output.py /tmp/cnc_factory_td.1.rs /tmp/cnc_factory_td.2.rs
mkdir -p rust/cnc_factory_td/src rust/cnc_factory_td/generated
cp /tmp/cnc_factory_td.2.rs rust/cnc_factory_td/src/generated.rs
cp cpp/extracted/factory_td/factory.raw.rs rust/cnc_factory_td/generated/factory.raw.rs
rm -f cpp/extracted/factory_td/compile_commands.json cpp/extracted/factory_td/factory.raw.rs factory.o
echo "done"
