#!/usr/bin/env bash
# Re-translate cpp/extracted/crew_td (Tiberian Dawn's crew unit).
#
# CREW.CPP is license/header comments plus a single `#include "function.h"`,
# so the measured live unit is 0 own live lines with an empty class set:
# no function, no global, no type of its own. The translation is only the
# init marker. CREW.H's inline CrewClass is generated inside the crates
# whose units include crew.h.
#
# tools/prepare_crew_td.py runs first and asserts the extraction is still
# prepared: routed at crewstub.h, empty closure, 0 compile errors.
#
# tools/patch_crew_td_output.py is the post-step, asserting that the
# translation is exactly the init marker and nothing beyond it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_crew_td.py" cpp/extracted/crew_td

cd cpp/extracted/crew_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/crew_td", "file": "crew.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","crew.cpp","-o","crew.o"]}]
JSON2
rm -f crew.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o crew.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/crew_td/crew.raw.rs /tmp/cnc_crew_td.1.rs
python3 tools/patch_crew_td_output.py /tmp/cnc_crew_td.1.rs /tmp/cnc_crew_td.2.rs
cp /tmp/cnc_crew_td.2.rs rust/cnc_crew_td/src/generated.rs
mkdir -p rust/cnc_crew_td/generated
cp cpp/extracted/crew_td/crew.raw.rs rust/cnc_crew_td/generated/crew.raw.rs
rm -f cpp/extracted/crew_td/compile_commands.json cpp/extracted/crew_td/crew.raw.rs cpp/extracted/crew_td/crew.o
echo "done"
