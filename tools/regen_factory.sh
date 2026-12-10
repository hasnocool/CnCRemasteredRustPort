#!/usr/bin/env bash
# Re-translate cpp/extracted/factory (`FactoryClass`, Red Alert).
#
# `REDALERT/FACTORY.CPP` is the production head: pool-backed allocation, the
# per-tick money draw in AI, Set/Start/Suspend/Abandon/Completed and the
# completion queries. It includes `function.h`, the umbrella; measured, its
# live lines reach only StageClass (the private base), HouseClass's money
# surface, TechnoTypeClass's three virtuals, TechnoClass's reached members
# (BuildingClass's IsToRebuild flattened in), the Factories pool, GameActive,
# ScenarioInit, Frame, fixed, min and Bound. `tools/prepare_factory.py`
# routes the extraction at `factorystub.h`, which carries exactly those, and
# makes the StageClass base public (access only) so the translator carries
# its fields -- see the prepare docstring.
#
# `tools/patch_factory_output.py` is the post-step: it restores the Stage
# base prefix the translator drops, the default constructor and destructor
# the normalizer drops with their trait wrappers, the recorded
# `operator delete` behind Abandon's delete, and the observed fields.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_factory.py" cpp/extracted/factory

cd cpp/extracted/factory
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/factory", "file": "factory.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","factory.cpp","-o","factory.o"]},
{"directory": "$root/cpp/extracted/factory", "file": "factorystub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","factorystub.cpp","-o","factorystub.o"]}]
JSON2
rm -f factory.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o factory.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/factory/factory.raw.rs /tmp/cnc_factory.1.rs
python3 tools/patch_factory_output.py /tmp/cnc_factory.1.rs /tmp/cnc_factory.2.rs
cp /tmp/cnc_factory.2.rs rust/cnc_factory/src/generated.rs
cp cpp/extracted/factory/factory.raw.rs rust/cnc_factory/generated/factory.raw.rs
rm -f cpp/extracted/factory/compile_commands.json cpp/extracted/factory/factory.raw.rs factory.o
echo "done"
