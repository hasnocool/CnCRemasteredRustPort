# Module Review — cheklist

Date: 2026-12-20 · Read-only
Scope: `cpp/extracted/cheklist/` vs `rust/cnc_cheklist/`

## Verdict: mostly sound

## Findings

| Sev | Finding | Evidence |
|---|---|---|
| low | `sprintf` recorder copies unbounded from `text` into 100-byte `buffer` (C++ uses `sprintf(&buffer[2], obj->Text)` with no bound either — same risk, but Rust could bound it) | `lib.rs:353`, `generated.rs:569` (`Draw_Entry`) |
| low | `CheckObject` leaked via `Box::leak` in `Add_Item_4` (`generated.rs:623`) — matches C++ `new CheckObject` + `delete` in destructor/`Remove_Item_7`, but the destructor path relies on `Box::from_raw` in `destroy`; OK but fragile | `generated.rs:623`, `:716` |
| low | `sprintf` recorder does not bound output to 100-byte buffer; C++ same | `lib.rs:353` |
| info | `Action` toggles via `Check_Item(SelectedIndex, !Is_Checked(SelectedIndex))` — matches C++ `CHEKLIST.CPP:295-301` | `generated.rs:693` |
| info | `Draw_Entry` reads `scheme->Shadow`, sets `TPF_BRIGHT_COLOR`/`TPF_MEDIUM_COLOR` — matches C++ `CHEKLIST.CPP:322-361` | `generated.rs:569` |
| info | `Check_Item` sets `IsChecked` and calls `Flag_To_Redraw` — matches `CHEKLIST.CPP:236-245` | `generated.rs:553` |
| info | `Add_Item(int)` forwards through `text_string` — matches `LIST.CPP:211-217` | `generated.rs:295` |
| info | 15 tests in `tests/parity.rs` | `tests/parity.rs` |

## Verified good

- `CheckObject` struct: `Text` + `IsChecked` matches `CHEKLIST.H:44-57`.
- `CHECK_CHAR` = '\3' (3), `UNCHECK_CHAR` = ' ' (32) match `CHEKLIST.H:69-70`.
- `LEFTPRESS` 0x0001, `LEFTRELEASE` 0x0004, `KEYBOARD` 0x0100 match `GADGET.H:100-110`.
- `KN_UP` 0x26, `KN_DOWN` 0x28, `KN_BUTTON` 0x8000 match Red Alert `WIN32LIB/KEYBOARD.H`.
- `TPF_MEDIUM_COLOR` 0x1000, `TPF_BRIGHT_COLOR` 0x2000, `TPF_USE_GRAD_PAL` 0x4000 match `DEFINES.H:2873-2875`.
- `Action` read-only early-return, parent `Action` call, LEFTPRESS toggle — matches `CHEKLIST.CPP:281-304`.
- `destroy` walks list deleting every `CheckObject` — matches `CHEKLIST.CPP:93-100`.
- `stricmp` case-insensitive compare matches `Remove_Item`/`Set_Selected_Index` use.
- C ABI exports `cnc_cheklist_*` with `# Safety` docs on unsafe ones.

## Not run

- `cargo test -p cnc_cheklist` — not run.
- Differential harness — not executed.
