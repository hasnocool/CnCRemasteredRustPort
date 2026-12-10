#!/usr/bin/env python3
"""Apply the closure-specific fixes the `Select_Serial_Dialog` translation needs.

`REDALERT/NULLDLG.CPP` measured with `tools/measure_units.py` (both define
sets) is 1 own live line: `GameType Select_Serial_Dialog(void) { return
GAME_NORMAL; }`. The remaining ~7770 lines sit inside `#if (0)//PG` and are
never translated. `tools/prepare_nulldlg.py` supplies the one closure name,
`GameType` from `SESSION.H` verbatim, and the translation that comes out is
the whole module: the enum and the one return.

What the translation still needs is small, and most of it is assertions.

1. **`GAME_NORMAL` is 0, and the patch refuses anything else.** It is the
   first enumerator of `SESSION.H`'s `GameEnum`. The whole module is that
   return, so a wrong value makes the dialog report the wrong game type --
   and there is nothing else in it to get wrong, which makes this the one
   unit where the constant *is* the behaviour.
2. **The whole `GameEnum` is asserted** (0 through 8, shipped order), so a
   reordering in the stub would show up here rather than as a silently
   wrong game type.
3. **The dead bodies stay dead.** No dead entry point (`Init_Null_Modem`,
   `Phone_Dialog`, ...) may appear in the translation; they are inside
   `#if (0)` in the shipped file.
4. **Nothing to route.** There is no `libc` spelling in this closure and no
   buffer to free -- the module returns a constant.

Usage: patch_nulldlg_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# `SESSION.H`'s `GameEnum`, verbatim order and values.
GAME_VALUES = {
    "GAME_NORMAL": 0,
    "GAME_MODEM": 1,
    "GAME_NULL_MODEM": 2,
    "GAME_IPX": 3,
    "GAME_INTERNET": 4,
    "GAME_SKIRMISH": 5,
    "GAME_TEN": 6,
    "GAME_MPATH": 7,
    "GAME_GLYPHX_MULTIPLAYER": 8,
}

DEAD = ("Init_Null_Modem", "Phone_Dialog", "Com_Scenario_Dialog",
        "Destroy_Null_Connection", "Test_Null_Modem", "Shutdown_Modem",
        "Reconnect_Null_Modem", "Edit_Phone_Dialog")


def assert_game_values(text: str) -> None:
    """Every `GameEnum` value is the shipped one, `GAME_NORMAL` first."""
    for name, value in GAME_VALUES.items():
        match = re.search(r"pub const \w*%s: \w+ = (-?\d+);" % name, text)
        if match is None:
            raise SystemExit(
                "patch_nulldlg_output: `%s` is missing from the translation"
                % name)
        if int(match.group(1)) != value:
            raise SystemExit(
                "patch_nulldlg_output: `%s` is %s, but `SESSION.H` spells "
                "it %d" % (name, match.group(1), value))


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if not re.search(r"pub type GameType\b|pub type GameEnum\b", text):
        raise SystemExit("patch_nulldlg_output: the `GameType` alias is missing")
    if not re.search(r"pub unsafe fn Select_Serial_Dialog_\d+\(", text):
        raise SystemExit("patch_nulldlg_output: `Select_Serial_Dialog` is "
                         "missing from the translation")

    assert_game_values(text)

    for name in DEAD:
        if re.search(r"\b%s\b" % re.escape(name), text):
            raise SystemExit(
                "patch_nulldlg_output: dead entry point `%s` was translated; "
                "the `#if (0)` body must stay dead" % name)

    if re.search(r"\blibc::", text):
        raise SystemExit("patch_nulldlg_output: a libc-qualified name survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_nulldlg_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_nulldlg_output: %d bytes written to %s (GAME_NORMAL == 0, "
          "all nine GameType values, dead bodies absent)"
          % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
