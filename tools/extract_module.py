#!/usr/bin/env python3
"""Extract a module together with its project-header closure.

A slice's `.cpp` includes its own header, which includes others, and so on.
Copying only the `.cpp` and `.h` produces a translation that cannot find
`xstraw.h`; copying the *whole* game directory pulls in `function.h` and the
object model. This walks the include graph and copies exactly the headers the
module needs, stopping (and reporting) if it reaches `function.h`.

Usage: extract_module.py MODULE [DEST_DIR]
"""
import re
import shutil
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
TREES = {
    "REDALERT": Path("/tmp/opencode/cnc/ra"),
    "TIBERIANDAWN": Path("/tmp/opencode/cnc/td"),
}

INCLUDE_RE = re.compile(r'^\s*#\s*include\s*["<]([^">]+)[">]', re.M)
STOP = {"function.h"}


def find_header(name: str, roots: list[Path]) -> Path | None:
    for root in roots:
        candidate = root / name
        if candidate.is_file():
            return candidate
    return None


def closure(module: Path, roots: list[Path]) -> tuple[set[Path], list[str]]:
    seen: set[Path] = set()
    blocks: list[str] = []
    queue = [module]
    while queue:
        current = queue.pop()
        if current in seen:
            continue
        seen.add(current)
        text = current.read_text(errors="replace")
        for name in INCLUDE_RE.findall(text):
            lowered = name.lower()
            if lowered in STOP:
                blocks.append(f"{current.name} -> {lowered}")
                continue
            if not lowered.endswith(".h"):
                continue
            header = find_header(lowered, roots)
            if header is None:
                continue
            if header not in seen:
                queue.append(header)
    return seen, blocks


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    name = sys.argv[1]
    module = name if name.endswith(".cpp") else f"{name}.cpp"
    dest = Path(sys.argv[2]) if len(sys.argv) > 2 else REPO / "cpp" / "extracted" / module[:-4]
    dest.mkdir(parents=True, exist_ok=True)

    source = None
    for root in TREES.values():
        candidate = root / module
        if candidate.is_file():
            source = candidate
            break
    if source is None:
        print(f"extract_module: {module} not found in the prepared trees", file=sys.stderr)
        return 1

    files, blocks = closure(source, list(TREES.values()))
    for path in sorted(files):
        shutil.copy(path, dest / path.name)
    print(f"extracted {len(files)} files into {dest}")
    for path in sorted(files):
        print(f"  {path.name:<16} {path.stat().st_size:>7} bytes")
    if blocks:
        print(f"\nBLOCKED by the object model ({len(blocks)} paths):")
        for entry in sorted(set(blocks)):
            print(f"  {entry}")
        return 3
    return 0


if __name__ == "__main__":
    raise SystemExit(main())