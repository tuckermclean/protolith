# U02 — text-edit

| Track | Deps | Unlocks | Size |
|---|---|---|---|
| done | none | E05, E06, T01, U05 | M |

**Owns:** `src/ui/edit.rs`, `TextEdit`: a single-line edit buffer with a cursor, a selection and word motions, with no drawing and no input decoding.

## Purpose
`src/ui/edit.rs` (`ui::edit`, re-exported by U01 as `ui::{Motion, TextEdit}`) is the text model under U05's
`TextField`, usable with any front end. It uses only `std`.
- `TextEdit` holds a `String`, a cursor and a selection anchor (byte offsets kept on char boundaries); every
  position it reports or takes is counted in `char`s. Control characters (newline, tab, ...) are never stored, and
  `with_max_chars(max)` caps the length (truncating what is there); `max_chars()` reads the cap. `new()` and
  `Default` give an empty buffer with no cap.
- `text`, `set_text` (control characters dropped, cut to the cap, cursor at the end, nothing selected),
  `cursor`, `selection` (`Some(range)` of character positions, `None` when empty), `selected_text`,
  `set_cursor(position, extend)` (clamped to the end; `extend` keeps the anchor), `select_all` (cursor at the end).
- `Motion`: `Left`, `Right`, `WordLeft`, `WordRight`, `Home`, `End`. `move_cursor(motion, extend)` moves the
  cursor (a plain `Left`/`Right` from a selection lands on its near edge) and returns whether anything changed.
- `insert(s)` types at the cursor, replacing the selection, dropping control characters and cutting to the room
  the cap leaves; `delete(motion)` deletes the selection, or else from the cursor to where `motion` would take it
  (Backspace is `Left`, Delete `Right`, Ctrl+Backspace `WordLeft`). Both return whether the text changed.
- Word motions skip non-word characters, then word characters. A word character (`is_word`) is exactly Unicode's
  alphanumerics or `_` through Latin-1; past U+00FF every character counts except the General Punctuation
  (U+2000–U+206F) and CJK Symbols and Punctuation (U+3000–U+303F) blocks, which avoids carrying Unicode's letter
  tables.

## Tests
The unit tests in `src/ui/edit.rs` (`mod tests`, 12 tests: `PROTOLITH_REQUIRE_XVFB=1 cargo test --all-features
--lib -- ui::edit::`), among them `random_edits_match_the_model`, which runs 20,000 pseudo-random edits (fixed seed)
with no cap and 20,000 more with a 7-character cap, against a separately written model over a `Vec<char>`. U05's tests and
`tests/xvfb.rs` (X05) edit a `TextEdit` through `TextField`.

## Changes
none: imported

## Gate
- **U02-AC-1** — `insert` types at the start, the middle and the end of the text and leaves the cursor after what it typed (`"abc"` with `X`, `Y`, `Z` typed at 0, 2 and the end is `"XaYbcZ"`, cursor 6). *Verify:* `ui::edit::tests::insert_at_start_middle_and_end` in `src/ui/edit.rs`.
- **U02-AC-2** — `insert` of only control characters changes nothing and returns `false`, `insert("a\nb")` returns `true`, and `set_text` drops tabs, carriage returns and newlines. *Verify:* `ui::edit::tests::control_characters_are_never_stored` in `src/ui/edit.rs`.
- **U02-AC-3** — `delete(Left)` at the start and `delete(Right)` at the end (and `delete(Left)` on an empty buffer) change nothing and return `false`; otherwise they delete one character, leaving the cursor where the deleted text began. *Verify:* `ui::edit::tests::backspace_and_delete_at_the_edges` in `src/ui/edit.rs`.
- **U02-AC-4** — `Left` and `Home` at the start and `Right` at the end return `false` and leave the cursor; `set_cursor` past the end puts it at the end. *Verify:* `ui::edit::tests::moves_clamp` in `src/ui/edit.rs`.
- **U02-AC-5** — A move with `extend` grows or shrinks the selection from the anchor (crossing the anchor flips its side); a plain `Right` or `Left` from a selection puts the cursor on its right or left edge; `select_all` selects everything with the cursor at the end. *Verify:* `ui::edit::tests::shift_moves_extend_and_plain_moves_collapse` in `src/ui/edit.rs`.
- **U02-AC-6** — `insert` replaces the selection, leaving the cursor after what it typed and nothing selected; `delete` with a selection deletes the selection whatever the motion. *Verify:* `ui::edit::tests::typing_and_deleting_replace_the_selection` in `src/ui/edit.rs`.
- **U02-AC-7** — `WordRight` stops after each word and `WordLeft` before each word: in `"  foo_bar, baz--qux  "` from 0, `WordRight` stops at 9, 14, 19 and 21, and from there `WordLeft` at 16, 11, 2 and 0. *Verify:* `ui::edit::tests::word_motions` in `src/ui/edit.rs`.
- **U02-AC-8** — For every character up to U+00FF, `is_word` is `is_alphanumeric() || c == '_'`; `世`, `ж` and `€` are word characters and `—`, `…` and `、` are not. *Verify:* `ui::edit::tests::word_chars_match_unicode_through_latin1` in `src/ui/edit.rs`.
- **U02-AC-9** — `delete(WordLeft)` and `delete(WordRight)` delete from the cursor to the word motion's stop (`"open the pod bay"` at 12 becomes `"open the  bay"`, then `"open the "`). *Verify:* `ui::edit::tests::word_deletes` in `src/ui/edit.rs`.
- **U02-AC-10** — Under `with_max_chars(5)`, an insertion is cut to the room left, a full buffer refuses one (`false`), and the characters of a replaced selection count as room; a cap of 0 refuses everything; `with_max_chars` truncates the text already there. *Verify:* `ui::edit::tests::max_chars_cuts_insertions_but_lets_a_selection_be_replaced` in `src/ui/edit.rs`.
- **U02-AC-11** — With multi-byte text (`é`, `€`, `世界`), the cursor is counted in characters, a word motion treats `éllo€世界` as one word, and moves and deletes never split a character. *Verify:* `ui::edit::tests::multibyte_text_never_splits_a_char` in `src/ui/edit.rs`.
- **U02-AC-12** — Over 20,000 pseudo-random inserts, deletes, moves, `set_cursor`s and `select_all`s with no cap and 20,000 more with a 7-character cap, the text, cursor and selection equal a separately written model's after every step. *Verify:* `ui::edit::tests::random_edits_match_the_model` in `src/ui/edit.rs`.
- **U02-AC-13** — A move without `extend` leaves nothing selected (the anchor follows the cursor). *Verify:* `ui::edit::tests::random_edits_match_the_model` in `src/ui/edit.rs`.
- **U02-AC-14** — `with_max_chars` leaves nothing selected; `max_chars()` returns the cap; `TextEdit::default()` equals `TextEdit::new()`; `selected_text` is empty when nothing is selected. *Verify:* unpinned: `with_max_chars` is called only on an empty buffer or read for its text, and no test calls `max_chars()` or `default()`, or reads `selected_text` with nothing selected.
- **U02-AC-15** — `set_text` puts the cursor at the end with nothing selected: a field whose text is set to `"hello world"` loses only `world` to Ctrl+Backspace. *Verify:* `ui::field::tests::input::editing_keys` in `src/ui/field.rs`.

## Risks
- Every position is turned from characters to bytes, and back, by walking the string from its start, so each
  call is linear in the text's length; fine for a line, not for a long buffer.
- `is_word` is an approximation past Latin-1: symbols, scripts' own punctuation and emoji count as word
  characters.
- There is no undo, clipboard or input-method support.
