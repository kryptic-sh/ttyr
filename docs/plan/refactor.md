# Refactor: file seams, long functions, names, idiom

## Status

**Planned** (2026-12-23), at the owner's request. Nothing is done. The rules are
in [AGENTS.md](../../AGENTS.md).

Slices 1 to 20 wait for the owner's go-ahead.

## Survey

Production and inline-test lines at 0.3.1. No file is past the limits (1,500
production, 3,000 test) and none has over 1,000 production lines. A file is
split where a second responsibility can be named; size only says where to look.

| File                           | Prod / tests | Verdict                                                                                                                                      |
| ------------------------------ | ------------ | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `fuzz/src/lib.rs`              | 707 / 0      | split: each target's invariant is its own (`decoder`, `chunking`, `reports`, `keys`); the shared harness stays                               |
| `src/event/console.rs`         | 634 / 0      | split: which key one record is (`console/keymap.rs`), apart from what spans records (`ConsoleKeys`' held and down keys)                      |
| `src/event/decoder/csi.rs`     | 630 / 0      | split: key forms (`csi/keys.rs`) and mouse forms (`csi/mouse.rs`), apart from CSI framing and dispatch                                       |
| `src/event/key.rs`             | 561 / 140    | split: what was meant (`key/chord.rs`), apart from what the terminal reported                                                                |
| `src/event/decoder.rs`         | 485 / 0      | split: reading one sequence (`decoder/parse.rs`) and bracketed paste (`decoder/paste.rs`), apart from what `Decoder` holds across reads      |
| `src/terminal/windows.rs`      | 359 / 0      | split: the input mode bits the guard's modes save, with their own state (`windows/input_modes.rs`); size and raw mode stay, as in `unix.rs`  |
| `src/terminal/guard.rs`        | 350 / 0      | split: what each mode writes (`guard/mode.rs`) and the panic hook and resume, with their own state (`guard/panic.rs`), apart from the record |
| `src/style.rs`                 | 318 / 0      | leave: one responsibility, SGR styling                                                                                                       |
| `src/reader.rs`                | 306 / 0      | leave: the `Reader` and what it returns                                                                                                      |
| `src/backend.rs`               | 270 / 0      | leave: ratatui to ttyr, one translation                                                                                                      |
| `src/reader/windows.rs`        | 268 / 0      | leave: `layout_char` is part of reading this console's keys; cut `read_records`                                                              |
| `src/event/decoder/strings.rs` | 178 / 0      | leave: the colour parser only reads these answers                                                                                            |
| `src/terminal/unix.rs`         | 155 / 0      | leave: size and raw mode are the one tty's settings, and stay together here and in `windows.rs`                                              |
| `src/event/decoder/tests.rs`   | 0 / 1,675    | leave: under the test limit, and every case drives the one public `Decoder`                                                                  |

Every production file was read in full, `fuzz/` included. Files not in the table
have one responsibility each and need nothing but what is listed below. Test
files were listed by test name, and only the tests to rename were read. The
workflows are the only non-Rust code; they are under the limits.

## Long functions

- **Cut `Source::read_records`** (`src/reader/windows.rs`) at its steps: read
  the records from the console; take a key record; take a mouse record. The loop
  keeps the dispatch and the text buffer.
- **Cut `dispatch`** (`src/event/decoder/csi.rs`): the arms that return a
  `Report` become `report(private, intermediates, last, params)`. One overlaps a
  key arm: the cursor position arm (`R` with two parameters) sits above the
  letter keys' `P`..=`S`, and only the order separates them. So `report` must
  tell "not a report" (the key arms go on) from "a malformed report" (the
  sequence is `Unknown`). Otherwise `CSI ;5R`, `Unknown` today, would read as
  Ctrl+F3. Before the cut, add a test that holds `CSI ;5R` as `Unknown`.
- **Leave:** `functional_key` and `kitty_functional` (lookup tables),
  `parse_ss3` (mostly its key table), `csi::parse` and `Decoder::next` (one
  state machine each, short).

## Names

No public name breaks a naming rule. crossterm's names stay, as the project
section says. So no consumer has to follow a rename:

- tmxr and hjkl use `ttyr` directly; nothing they import is renamed.
- hrdr's `hrdr-editor` uses `ttyr::event` directly; no rename touches it.
- hodl does not depend on `ttyr`. It reads crossterm and converts at its own
  boundary (`hodl-tui`'s `keys.rs`); `ttyr` reaches its lockfile through hjkl's
  `-tui` crates.

No name below is seen by a user of the library, and no config or data holds one.

| Old                           | New                     | Kind                                    |
| ----------------------------- | ----------------------- | --------------------------------------- |
| `MAX_CSI`                     | `CSI_MAX_BYTES`         | constant                                |
| `MAX_STRING`                  | `STRING_MAX_BYTES`      | constant                                |
| `MAX_PASTE`                   | `PASTE_MAX_BYTES`       | constant                                |
| `MAX_SS3_DIGITS`              | `SS3_MAX_DIGITS`        | constant                                |
| `MAX_OSC_DIGITS`              | `OSC_MAX_DIGITS`        | constant                                |
| `MAX_EVENTS` (fuzz)           | `EVENTS_MAX`            | constant                                |
| `READ_CHUNK`                  | `READ_CHUNK_BYTES`      | constant                                |
| `READ_RECORDS`                | `READ_RECORDS_CAPACITY` | constant                                |
| `LONGEST_HELD` (fuzz)         | `HELD_MAX_BYTES`        | constant                                |
| `RawTty`                      | `RawTerminal`           | type alias in both OS files, not public |
| `SMOKE_SECONDS` (`fuzz.yml`)  | `TTYR_FUZZ_SMOKE_SECS`  | environment variable                    |
| `LONG_SECONDS` (`fuzz.yml`)   | `TTYR_FUZZ_LONG_SECS`   | environment variable                    |
| `SECONDS_TO_RUN` (`fuzz.yml`) | `TTYR_FUZZ_RUN_SECS`    | environment variable                    |
| `TARGET` (`fuzz.yml`)         | `TTYR_FUZZ_TARGET`      | environment variable                    |
| `TAG` (`ci.yml`)              | `TTYR_TAG`              | environment variable                    |

Tests that are not a sentence stating a property:

| Old                                        | New                                                          |
| ------------------------------------------ | ------------------------------------------------------------ |
| `legacy_bytes`                             | `legacy_bytes_are_their_keys`                                |
| `legacy_cursor_and_function_keys`          | `legacy_sequences_are_cursor_and_function_keys`              |
| `fork_color_scheme`                        | `fork_color_scheme_reports_are_read`                         |
| `fork_osc_terminal_color`                  | `fork_osc_colour_answers_are_read`                           |
| `kitty_disambiguate_escape_codes`          | `kitty_disambiguation_tells_esc_from_ctrl_bracket`           |
| `kitty_modifiers_and_lock_keys`            | `kitty_modifier_bits_are_modifiers_and_lock_bits_are_state`  |
| `kitty_event_types`                        | `kitty_event_types_set_the_kind`                             |
| `kitty_alternate_keys`                     | `kitty_alternate_keys_fill_shifted_and_base_layout`          |
| `kitty_associated_text`                    | `kitty_associated_text_is_the_keys_text`                     |
| `chords_some_encodings_cannot_carry`       | `some_encodings_cannot_carry_every_chord`                    |
| `kitty_functional_key_table`               | `every_kitty_functional_code_is_its_key`                     |
| `xterm_tilde_key_table`                    | `every_tilde_number_is_its_key`                              |
| `letter_and_ss3_key_tables`                | `csi_and_ss3_finals_are_their_keys`                          |
| `decrpm_setting_table`                     | `each_decrpm_value_is_its_setting`                           |
| `kitty_functional_keys`                    | `kitty_functional_keys_decode_with_their_state`              |
| `kitty_flags_report`                       | `a_flags_answer_reports_the_flags`                           |
| `xterm_modify_other_keys`                  | `modify_other_keys_reads_as_xterm`                           |
| `mouse_sgr`                                | `sgr_mouse_reports_are_mouse_events`                         |
| `mouse_x10_and_rxvt`                       | `x10_and_rxvt_mouse_reports_are_mouse_events`                |
| `focus_and_paste`                          | `focus_and_bracketed_paste_are_events`                       |
| `reports`                                  | `each_report_carries_its_values`                             |
| `tmxr_attach_probe_answers`                | `tmxrs_attach_probe_answers_are_all_reports`                 |
| `win32_input_mode_records`                 | `win32_input_mode_records_are_windows_keys`                  |
| `colour_answers_in_every_x11_numeric_form` | `every_x11_numeric_colour_form_is_read`                      |
| `alt_and_alt_gr`                           | `alt_gr_is_not_a_modifier_of_what_it_typed`                  |
| `named_keys`                               | `virtual_key_codes_name_their_keys`                          |
| `named_key_table`                          | `every_named_virtual_key_reads_as_its_key`                   |
| `mouse_wheels_and_position`                | `wheel_records_scroll_and_rows_count_from_the_window`        |
| `plain_text_with_gaps_and_wide_characters` | `plain_text_with_gaps_and_wide_characters_matches_crossterm` |
| `every_colour_on_every_layer`              | `every_colour_on_every_layer_matches_crossterm`              |
| `every_change_between_modifiers`           | `every_change_between_modifiers_matches_crossterm`           |
| `a_frame_drawn_over_another`               | `a_frame_drawn_over_another_matches_crossterm`               |
| `the_fixed_commands`                       | `each_fixed_command_writes_its_sequence`                     |
| `styles_and_colour`                        | `cursor_styles_and_colour_write_their_sequences`             |
| `clears`                                   | `each_clear_type_writes_its_sequence`                        |
| `scrolling`                                | `scrolling_writes_its_sequences_and_nothing_for_zero`        |
| `line_wrap`                                | `line_wrap_is_mode_7`                                        |
| `title`                                    | `a_title_is_written_as_osc_0`                                |
| `the_controlling_terminal_entry_points`    | `the_entry_points_use_the_controlling_terminal`              |
| `raw_mode_and_size_on_a_given_terminal`    | `a_given_terminal_takes_raw_mode_and_gives_its_size`         |

## Rust idiom

The shared clippy lints are on in the crate. Every `unsafe` block has a
`// SAFETY:` comment, and no code in `src/` outside the tests calls `unwrap`,
`expect` or `panic!`. What breaks the rules:

- **Lints not adopted in `fuzz/`:** `fuzz/Cargo.toml` is its own workspace and
  has no `[lints.clippy]`. It takes the root's table.
- **No `# Errors` or `# Panics` anywhere** (`grep -rn '# Errors\|# Panics' src`
  finds nothing). Public fallible items:
  `Reader::{open, from_fd, size, poll, read, collect_answers}`, `Waker::wake`,
  the guard's `enable`, `disable`, `restore`, `suspend`, `suspend_with` and
  `resume_after_panic`, the terminal's `size`, `window_size`, `size_of`,
  `window_size_of`, `enable_raw_mode`, `enable_raw_mode_on` and
  `disable_raw_mode` (both OS copies), and `Command::write_ansi`,
  `QueueableCommand::queue` and `ExecutableCommand::execute`. `restore_on_panic`
  panics when called from a panicking thread (`std::panic::take_hook`).
- **`#[allow]` with no `reason`:** the two `allow(unused_imports)` in the
  `queue!` and `execute!` macros.
- **A `_` arm on our own enum:** `Mode::set_console` ends in `_ => Ok(())`, so a
  new mode that needs console bits is skipped in silence.
- **A tri-state as nested `Option` beside a `bool`:** `Saved::apply` builds
  `Option<Option<CONSOLE_MODE>>` from `on`. It becomes an enum: turn these bits
  on and off, or put the saved ones back.
- **A contract instead of a check:** `csi::parse` indexes `buf[2]` and relies on
  each caller for it. It uses `buf.get(2)` and returns `Parsed::Incomplete`;
  `paste_text` drops its length guard.
- **Duplicates:**
  - `guard`'s `push` repeats `command::write_command`'s error. The guard builds
    `Vec<u8>` with `QueueableCommand::queue`, and `push` goes.
  - `(size.columns, size.rows)` is written 5 times
    (`grep -rn 'size\.columns, size\.rows' src`, tests aside). One `pub(crate)`
    `WindowSize::cells` helper.
  - `parse_osc` and `parse_dcs` both build an unflushed `Input` for `parse_alt`.
  - Five commands in `terminal/queries.rs` are written by hand as
    `fixed_commands!` would generate them: `RequestKeyboardEnhancementFlags`,
    `RequestPrimaryDeviceAttributes`, `RequestSecondaryDeviceAttributes`,
    `RequestTerminalVersion` and `RequestTextAreaPixels`.
  - The fuzz crate's `keys` repeats `decode`'s two event loops, differing only
    in the kitty setting. `decode` takes it.
- **A wrapper with one caller:** `modified_char_key` in `csi.rs`; inline it.

## Slices, in build order

Moves, then cuts, renames and idiom changes. Each move is one commit; a slice
with two new modules is two commits. Every slice compares the test names before
and after.

### Moves

A move must not change behaviour, a public path or a test's name.

1. **`event/decoder.rs`** to `decoder/parse.rs` (`Input`, `Parsed`, `parse`,
   `parse_utf8`, `parse_esc`, `parse_alt`, `parse_ss3`, `MAX_SS3_DIGITS`,
   `legacy_key`, `char_key`) and `decoder/paste.rs` (`Paste`, `Decoder::paste`,
   `paste_text`, `push_units`, `PASTE_END`, `MAX_PASTE`). `ESC` stays in
   `decoder.rs`. Keep `super::` paths working for `csi` and `strings`. The tests
   point at `super::paste::MAX_PASTE`. Update the `src/event/decoder.rs` paths
   in the backlog items that name `Decoder::paste` and `parse_utf8`.
2. **`event/decoder/csi.rs`** to `csi/keys.rs` (the modifier, kitty, xterm,
   letter, tilde, rxvt and win32-input-mode key readers) and `csi/mouse.rs` (the
   mouse readers and `three`). `MAX_CSI`, `parse_params`, `flat`, `one_based`
   and `NONE` stay. Keep `csi::modifiers_value` for `parse_ss3`.
3. **`event/console.rs`** to `console/keymap.rs`: `Key`, the `ConsoleKeys`
   methods that pick a key (`code`, `typed_by`, `shifted`, `control_key`,
   `typed`, `unshifted`) and the free helpers on a record. The `VK_*` and
   state-bit constants stay in `console.rs`, which the child sees. `mouse.rs`
   still finds `super::modifiers`. Only CI runs the Windows side.
4. **`event/key.rs`** to `key/chord.rs`: `KeyChord`, `logical_char`,
   `logical_modifiers`, `chord`, `logical`, `key_char`, `single_char`, with
   their tests and test helpers in `key/chord/tests.rs`. `normalize_legacy`,
   `typed_char`, `typed_with_shift`, `single_lower` and `single_upper` stay. The
   test helper `ctrl` stays in `key.rs`'s tests, `pub(super)`, since both sets
   use it. `ttyr::event::KeyChord` stays.
5. **`terminal/guard.rs`** to `guard/mode.rs` (`Mode`, its `impl`, `push`) and
   `guard/panic.rs` (`TAKEN`, `Taken`, `taken`, `resume_after_panic`,
   `restore_on_panic`, `restore_after_panic`). `offs` and `take_back` stay in
   `guard.rs`. Keep the re-exports. `guard/tests/unix.rs` points at
   `super::super::panic::restore_after_panic`.
6. **`terminal/windows.rs`** to `windows/input_modes.rs` (`Saved`, `MOUSE`,
   `VT_INPUT`, `MOUSE_BITS`, `MODE_BITS`, `input_to_put_back`,
   `put_back_modes_after_panic`, `set_mouse_input`,
   `set_virtual_terminal_input`), re-exported for the guard and the tests.
   Proven by the Windows clippy cross-check and CI's Windows job.
7. **`fuzz/src/lib.rs`** to `decoder.rs`, `chunking.rs`, `reports.rs` and
   `keys.rs`; `lib.rs` keeps `TARGETS` and the shared helpers and re-exports the
   four functions. Proven by the `fuzz-replay` commands.

### Cuts

8. **`Source::read_records`.** Proven by the Windows reader tests in CI, which
   must keep the record order and the text flushes.
9. **`csi::dispatch`** and its `report`: first the `CSI ;5R` test, shown to fail
   on a cut that lets a malformed report fall through, then the cut. Proven by
   the decoder tests and the fuzz replay.

### Renames

10. **Constants and `RawTty`**, one commit each. Update the fuzz docs and the
    files in `docs/` that name them.
11. **The four `fuzz.yml` variables.** Proven by a run of `fuzz.yml`.
12. **`TAG` in `ci.yml`.** Its steps run only on a tag, so only the next release
    proves it. Check every `$TTYR_TAG` has its `env:` line.
13. **Test names**, a commit per test file.
    `the_controlling_terminal_entry_points` passes its own path to a child with
    `--exact`, and `CHILD_TTY`'s doc links to it: change both with the name, and
    the backlog items that name it
    ([real-terminal checks](../backlog/real-terminal-checks.md),
    [child-process tests](../backlog/child-process-tests.md)). Proven by the
    same count of tests before and after.

### Idiom

14. **`Mode::set_console`** lists every mode, and **`Saved`** takes an enum.
    Proven by the guard's Windows tests in CI.
15. **Decoder tidy:** the `csi::parse` check, the shared unflushed `parse_alt`,
    `modified_char_key` inlined. Same events for the same bytes.
16. **The guard's `push`** goes. The guard tests hold the bytes written.
17. **`WindowSize::cells`.**
18. **`fixed_commands!` for the five queries.** The query tests hold the bytes.
19. **The fuzz crate:** `[lints.clippy]` with what it finds, and `keys` using
    `decode`.
20. **Docs:** `# Errors`, `# Panics`, and the two `reason`s.

No slice changes behaviour or public API, so none needs a changelog entry.

## What breaks silently here

- A forgotten `mod` line drops that module's tests and the run stays green.
  Compare `cargo nextest list` on each OS the code is gated for.
- `cfg(windows)` code is not built by a Unix host run.
- `the_controlling_terminal_entry_points` filters on its own full path.
- Tests reach private items by path: `super::MAX_PASTE` and `Decoder`'s `buf`
  and `start` (decoder), `super::super::on` and `restore_after_panic` (guard).
  Slices 1 and 5 move two of these.
- `docs/` names files and private symbols: `Decoder::paste`, `flat` and
  `parse_utf8` in the backlog items, `layout_char` in
  [windows.md](../windows.md). `fuzz/src/lib.rs`'s module doc says each target
  is one function there, and [testing.md](../testing.md) says their invariants
  are documented there.
- `fuzz.yml` takes every file in `fuzz/fuzz_targets/` as a target, so the new
  fuzz modules go in `fuzz/src/`.
- There is no `include_str!`, `#[path]` or `module_path!`, and no script in CI
  checks docs or lists files.

## Checks

Per slice: `cargo fmtv --check`, clippy with warnings denied and the tests, as
`ci.yml` runs them; the Windows cross-check clippy for gated code; the `fuzz/`
commands where `fuzz/` or the decoder changes. Before it reaches `main`, the
full list in AGENTS.md's project section.

Only CI proves the macOS and Windows test runs, the fuzzing run, and the
tag-only steps.

## Order against other plans and branches

- **Pull request 1** (`windows-sys`) edits `Cargo.toml`, and may need changes in
  the Windows files: land or close it before slices 6 and 8.
- **Pull request 2** (`actions/cache`) edits `fuzz.yml`: land it before
  slice 11.
- **The [adoption plan](adoption.md)** changes other repositories; tmxr and hjkl
  already require `ttyr` 0.3.
- **The [release check](../backlog/release-verification.md)** is open until a
  release has gone out through `ci.yml`, and `v0.3.1` is the first tag to try
  it. A fix it needs there lands before slice 12.
- **[`Vec<u32>` for device attributes](../backlog/device-attributes-above-u16.md)**
  is a public type change that waits for the owner. If approved, land it after
  slice 9.

## Left alone

- The files marked "leave" in the survey.
- `io::Result` as the error type: it is a typed error that keeps its source.
- `backend`'s private `color` and `ClearType` mappings: `From` impls would add
  public API that nothing asks for.
- `KeyRecord`'s and `MouseRecord`'s zero values: the Windows API's own.
- Indexes guarded by a length check in the same function; the fuzz targets run
  them.

## Decisions for the owner

1. **`WindowSize`'s pixels are 0 when the terminal reports none.** The org rule
   asks for `Option` instead of a sentinel, so keeping 0 is an exception that
   only the owner can grant.
   - Grant it: crossterm documents the same 0, the Unix call returns it, and
     ratatui takes it as it is.
   - Or change to `pixels: Option<(u16, u16)>`: says what is known, and breaks
     the public struct. No in-house code was found reading `ttyr`'s
     `window_size`.
   - Recommended: grant it.
2. **`terminal::size_of` (Unix) reads like `std::mem::size_of`.**
   - Keep: it pairs with `window_size_of`, and no rule is broken.
   - Rename to `tty_size`: a breaking change, with no in-house caller found.
   - Recommended: keep.
