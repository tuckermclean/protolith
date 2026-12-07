# X02 — keyboard

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | P01, P02 | E01, E02, E04, E05, E06, E07, R03, T01, U03, U04, U05, U06, X05 | S |

**Owns:** `src/x11/keyboard.rs`, the keyboard map: keycode to keysym to `Key`, and the modifier bits.

## Purpose
`src/x11/keyboard.rs` (`x11::keyboard`, re-exported as `x11::{Key, Modifiers}`) decodes key events by the core
protocol's rules for Shift, Lock and Num Lock (*X Window System Protocol*, §5), with P02's modifier bits
(`event::state`) and P01's `Keysym`. Only keysym group 1 is read (no `Mode_switch`).
- `Key` (`#[non_exhaustive]`): `Character(char)` with Shift and Caps Lock applied, the editing and navigation
  keys, `F(1..=35)`, the modifier keys, the lock keys, Pause, Print Screen, Menu, the media keys, and
  `Unknown(keysym)` for anything else. `keysym` names the keysyms used (`keysymdef.h`, `XF86keysym.h`).
- `keysym_to_char` gives the character of a Latin-1 keysym, an explicit Unicode keysym (`0x0100_0000 +` code
  point) and the keypad's digits and operators; `keysym_to_key` maps a keysym to a `Key`; `is_keypad` says
  whether Num Lock applies to it.
- `Keymap::new` takes the `GetKeyboardMapping` and `GetModifierMapping` replies (P04's decoders) and finds the
  modifier bits Num Lock, Alt (`Alt`/`Meta`) and Super are bound to (Alt falling back to Mod1, Super to Mod4), and
  what Lock means: Caps Lock when `Caps_Lock` is bound to it, Shift Lock when `Shift_Lock` is, else nothing.
  `keysym` applies the protocol's rules (a lone keysym stands for its lower and upper case; Num Lock picks the
  keypad's second column, Shift inverting it; Caps Lock uppercases letters only); `lookup` gives the `Key` and
  keysym; `modifiers` decodes a state into `Modifiers` (shift, ctrl, alt, logo, caps_lock, num_lock);
  `keycode_for` finds a keycode (and whether Shift is needed) that types a keysym; `num_lock_mask` gives Num
  Lock's bit.

## Tests
The unit tests in `src/x11/keyboard.rs` (`mod tests`, 11 tests: `PROTOLITH_REQUIRE_XVFB=1 cargo test
--all-features --lib -- x11::keyboard::`) build a small two-column keymap starting at keycode 8. `tests/xvfb.rs`
(X05) types on a real Xvfb with XTEST, through Xvfb's own keymap and `Connection`.

## Changes
none: imported

## Gate
- **X02-AC-1** — Shift selects a key's second keysym: `a`/`A`, `1`/`!`. *Verify:* `x11::keyboard::tests::shift_selects_the_second_column` in `src/x11/keyboard.rs`.
- **X02-AC-2** — Lock means what is bound to it: with `Shift_Lock` it shifts digits too (`!`) and letters (`A`) and is not reported as Caps Lock; bound to nothing it is ignored (`a`) and not reported; with `Caps_Lock` it is reported as `caps_lock`. *Verify:* `x11::keyboard::tests::lock_meaning_follows_its_binding` in `src/x11/keyboard.rs`.
- **X02-AC-3** — Caps Lock uppercases letters (`A`) but not digits (`1`), and Shift with Caps Lock on a letter still gives the capital (`A`). *Verify:* `x11::keyboard::tests::caps_lock_uppercases_letters_only` in `src/x11/keyboard.rs`.
- **X02-AC-4** — A key with one keysym that is a letter gives its lower case without Shift (`b`) and its upper case with Shift (`B`, `É`, the Unicode keysym's `Ж`); a caseless one (Return) gives itself with Shift. *Verify:* `x11::keyboard::tests::lone_letters_get_both_cases` in `src/x11/keyboard.rs`.
- **X02-AC-5** — `num_lock_mask` is the modifier bit `Num_Lock` is bound to (Mod2); with that bit set a keypad key gives its second keysym (`KP_7`, so `7`), Shift inverts that (`KP_Home`, so `Key::Home`), and `modifiers` reports `num_lock`. *Verify:* `x11::keyboard::tests::num_lock_selects_keypad_digits` in `src/x11/keyboard.rs`.
- **X02-AC-6** — `modifiers` reports Shift, Control, Alt (the bit `Alt_L`/`Meta_L` is bound to), Super (the bit `Super_L` is bound to) and Caps Lock; with Alt bound to Mod3, Mod3 is Alt and Mod1 is not; with no key bound to Num Lock, `num_lock_mask` is 0 and Mod2 is not Num Lock. *Verify:* `x11::keyboard::tests::modifiers_follow_the_modifier_map` in `src/x11/keyboard.rs`.
- **X02-AC-7** — A keycode below the map's first keycode or past its last, and any key of an empty `Keymap`, gives `NoSymbol` (0), so `Key::Unknown(0)`. *Verify:* `x11::keyboard::tests::out_of_range_keycodes_are_no_symbol` in `src/x11/keyboard.rs`.
- **X02-AC-8** — `keycode_for` gives the keycode that types a keysym and whether Shift is needed (`a`: 8 without, `!`: 9 with, a lone `B`: 14 with), and `None` for a keysym on no key. *Verify:* `x11::keyboard::tests::keycode_for_inverts_lookup` in `src/x11/keyboard.rs`.
- **X02-AC-9** — `keysym_to_key` maps Return and KP_Enter to `Enter`, ISO_Left_Tab to `Tab`, F1, F5 and F35 to `F(1)`, `F(5)` and `F(35)`, the XF86 audio keys to `MediaPlay`, `MediaNext`, `MediaPrevious`, `MediaStop`, `MediaPause`, `Mute`, `VolumeUp` and `VolumeDown`, and an unknown keysym to `Unknown` with it. *Verify:* `x11::keyboard::tests::named_and_media_keys` in `src/x11/keyboard.rs`.
- **X02-AC-10** — `keysym_to_char` gives Latin-1's printable characters (space to `~`, `©`), none for 0x7f, the code point of a Unicode keysym (`€`) but none for a surrogate, and the keypad's `0`, `9`, `+`, `/` and `=`. *Verify:* `x11::keyboard::tests::characters_from_keysyms` in `src/x11/keyboard.rs`.
- **X02-AC-11** — Case pairs skip `×` and `÷`, leave `ÿ` (whose capital is outside Latin-1) alone, pair `À` with `à`, name a Unicode keysym's case partner by its Latin-1 keysym when it is in Latin-1 (the Kelvin sign lowercases to `k`), and leave a Unicode keysym below U+0100 as it is. *Verify:* `x11::keyboard::tests::latin1_case_pairs_skip_multiply_and_divide` in `src/x11/keyboard.rs`.
- **X02-AC-12** — On a real server, `Shift_L` decodes to `Key::Shift`. *Verify:* `keyboard_input_with_shift` in `tests/xvfb.rs`.
- **X02-AC-13** — On a real server, the Left arrow decodes to `Key::Left` (a text field's cursor moves left with it). *Verify:* `text_field_takes_real_keys_and_clicks` in `tests/xvfb.rs`.
- **X02-AC-14** — On a real server (Xvfb binds `Caps_Lock` to Lock), with Caps Lock on, `a` types `A` and `modifiers` reports `caps_lock`. *Verify:* `caps_lock_and_server_autorepeat` in `tests/xvfb.rs`.
- **X02-AC-15** — `keysym_to_char` gives the keypad's `*`, `,`, `-` and `.`. *Verify:* unpinned: only `+` and `/` of the keypad's operators are tested, so reordering the others fails no test.
- **X02-AC-16** — `keysym_to_key` maps BackSpace, Tab, Escape, Delete, Insert, Home, End, Page Up and Page Down, Right, Up and Down (and their keypad twins other than `KP_Home`), Control, Alt and Meta, Super, Caps Lock, Num Lock, Scroll Lock, Pause, Print and Menu to their `Key`. *Verify:* unpinned: no test maps them (the text field's Backspace use passes with `Key::Delete` too).
- **X02-AC-17** — With no key bound to Alt or Super, Alt falls back to Mod1 and Super to Mod4. *Verify:* unpinned: no test reads Alt or Super from a map that binds neither.
- **X02-AC-18** — A lone `é` (0xe9) or Unicode `ж` gives its lower case without Shift. *Verify:* unpinned: the test looks both up only with Shift, so a Latin-1 case pair for 0xe0 to 0xfe that gives the capital for both cases fails no test.

## Risks
- Only group 1 is read: layouts that need `Mode_switch`, ISO level 3 or input methods arrive as `Key::Unknown` or
  the wrong character (SPEC.md leaves XKB groups and input methods out).
- `keycode_for` serves tests that synthesize input; it returns the first keycode that matches.
- X02-AC-12 to X02-AC-14 rest on `tests/xvfb.rs` (X05), which needs Xvfb; X02-AC-13's test needs the `ui`
  feature, which the gate's `--all-features` turns on.
- Parts of the mapping are unpinned (X02-AC-15 to X02-AC-18).
