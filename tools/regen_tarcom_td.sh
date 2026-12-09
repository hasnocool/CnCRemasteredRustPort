#!/usr/bin/env bash
# Re-translate cpp/extracted/tarcom_td (`TarComClass`, Tiberian Dawn).
# Closure: tarcom.cpp, its tarcom.h, and tarcomstub.h -- the de-virtualised
# DriveClass/TurretClass bases, the UnitClass identity up-cast, the scenario
# config/record and the recorder declarations. `tarcomstub.cpp` is the harness's
# second TU and is not translated.
#
# `tools/prepare_tarcom_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, `turret.h`/`bullet.h` gone, the
# extraction compiles to 0 errors under the compile_commands flags, every
# closure name is reached, the shipped destructor/AI branches survive, and the
# stub pins the shipped enumerators and the two direction helpers.
#
# `tools/patch_tarcom_td_output.py` is the second post-step and asserts the
# shape and every shipped value before it flattens the DriveClass prefix into
# the derived structs, restores both base constructors, rebinds the base-call
# casts and routes the recorder/globals onto the crate.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_tarcom_td.py" cpp/extracted/tarcom_td

cd cpp/extracted/tarcom_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/tarcom_td", "file": "tarcom.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","tarcom.cpp","-o","tarcom.o"]}]
JSON2
rm -f tarcom.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o tarcom.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/tarcom_td/tarcom.raw.rs /tmp/cnc_tarcom_td.1.rs
python3 tools/patch_tarcom_td_output.py /tmp/cnc_tarcom_td.1.rs /tmp/cnc_tarcom_td.2.rs
cp /tmp/cnc_tarcom_td.2.rs rust/cnc_tarcom_td/src/generated.rs
cp cpp/extracted/tarcom_td/tarcom.raw.rs rust/cnc_tarcom_td/generated/tarcom_td.raw.rs
rm -f cpp/extracted/tarcom_td/compile_commands.json cpp/extracted/tarcom_td/tarcom.raw.rs cpp/extracted/tarcom_td/tarcom.o
echo "done"
