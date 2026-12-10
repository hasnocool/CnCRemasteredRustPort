#!/usr/bin/env python3
"""Apply the closure-specific fixes the ``debug_td`` translation needs.

``TIBERIANDAWN/DEBUG.CPP`` is live only because ``DEFINES.H:88`` defines
``CHEAT_KEYS`` unconditionally (the Red Alert copy is compiled out of the
shipped build). The translation itself is complete -- ``tools/prepare_debug_td.py``
supplies the recorder closure -- so this patch asserts rather than rewrites:
the constants the switch dispatches on are the shipped ones, because a
wrong key code or enum value changes which cheat fires.

1. **The key codes.** ``KN_DELETE`` is ``VK_DELETE|WWKEY_VK_BIT`` = 4142,
   ``KN_CTRL_BIT``/``KN_ALT_BIT`` carry ``WWKEY_VK_BIT``, ``KN_BUTTON`` is
   ``0x8000`` -- all from ``WIN32LIB/KEYBOARD.H``. ``Debug_Key`` switches on
   them, so they are asserted, not assumed.
2. **The enum values the live lines name.** ``HOUSE_GOOD`` is 0 in the
   Tiberian Dawn ``HousesType`` (not the Red Alert 8), ``ANIM_ART_EXP1``
   is 7, ``AIRCRAFT_ORCA`` is 4, ``WARHEAD_HE`` is 1, ``WEAPON_COUNT``
   bounds the ``Weapons`` array at 25, and ``RED``/``WHITE`` are 8/15 in
   ``ColorType`` order.
3. **``TIMER_SECOND`` is 60** -- ``Self_Regulate`` sets its countdown to
   ``UPDATE_INTERVAL`` which is ``TIMER_SECOND``.
4. **Both functions are present** under their stable cpp2rust names
   (``Debug_Key_65``, ``Self_Regulate_70``; the suffixes are pinned by the
   translation-unit order in ``regen_debug_td.sh``).

Usage: patch_debug_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def const_value(text, name):
    m = re.search(r"pub const %s: [^=]+ = (-?\d+);" % re.escape(name), text)
    return int(m.group(1)) if m else None


def check(text, name, want):
    got = const_value(text, name)
    if got is None:
        raise SystemExit("patch_debug_td: constant `%s` is missing" % name)
    if got != want:
        raise SystemExit(
            "patch_debug_td: `%s` is %d, but the shipped value is %d -- "
            "the module would dispatch on the wrong key/enum"
            % (name, got, want))


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for fn in ("Debug_Key_65", "Self_Regulate_70"):
        if "fn %s(" % fn not in text:
            raise SystemExit(
                "patch_debug_td: `%s` is missing -- the translation-unit "
                "order in regen_debug_td.sh changed the suffixes" % fn)

    check(text, "KeyNumType_KN_DELETE", 4142)
    check(text, "KeyNumType_KN_INSERT", 4141)
    check(text, "KeyNumType_KN_BUTTON", 0x8000)
    check(text, "KeyNumType_KN_CTRL_BIT", 0x1200)
    check(text, "KeyNumType_KN_ALT_BIT", 0x1400)
    check(text, "KeyNumType_KN_SHIFT_BIT", 0x100)
    check(text, "KeyNumType_KN_L", 108)
    check(text, "KeyNumType_KN_F7", 0x1076)
    check(text, "HousesType_HOUSE_GOOD", 0)
    check(text, "AnimType_ANIM_ART_EXP1", 7)
    check(text, "AircraftType_AIRCRAFT_ORCA", 4)
    check(text, "AircraftType_AIRCRAFT_TRANSPORT", 0)
    check(text, "WarheadType_WARHEAD_HE", 1)
    check(text, "WarheadType_WARHEAD_SA", 0)
    check(text, "DebugTdColor_DEBUGTD_RED", 8)
    check(text, "DebugTdColor_DEBUGTD_WHITE", 15)

    if "[WeaponTypeClass; 25]" not in text:
        raise SystemExit(
            "patch_debug_td: `Weapons` is not bound at WEAPON_COUNT=25")

    if "Set(" not in text or ", 60" not in text and "60_i64" not in text \
            and "(60" not in text:
        # Self_Regulate sets the countdown to UPDATE_INTERVAL == TIMER_SECOND.
        m = re.search(r"CountDownTimerClass::Set\([^)]*\)", text)
        if not m or "60" not in m.group(0):
            raise SystemExit(
                "patch_debug_td: Self_Regulate does not set the countdown "
                "to TIMER_SECOND (60)")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_debug_td: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_debug_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
