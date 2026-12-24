# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.3.2] - 2026-12-24

### Changed

- `Decoder::next_event` now holds `ESC _`, and what follows `ESC P`, `ESC _`,
  `ESC ] l` or `ESC ] L`, until the string ends, a byte that cannot be in one
  comes, or the decoder is flushed. In the last two cases they read as Alt+that
  key and typing, as before. A `Reader` flushes by itself once its escape
  timeout, if set, has passed.

### Fixed

- `Decoder`, and so `Reader`: string answers from the terminal are no longer
  read as typed keys. One too long to read (an OSC, such as the clipboard's OSC
  52, or XTVERSION's DCS) is dropped up to its BEL or ST, its first bytes still
  `Event::Unknown`; an `ESC` that begins another sequence, or any other control
  byte, ends it too and is read, and one that never ends is dropped for many
  megabytes only. OSC numbers of four digits (kitty's clipboard OSC 5522,
  iTerm2's OSC 1337), title reports (`ESC ] l`, `ESC ] L`), DCS other than
  XTVERSION's (XTGETTCAP and DECRQSS answers) and APC (kitty graphics answers)
  were typed at any length, and are now `Event::Unknown`. Versions 0.1.0 to
  0.3.1 are affected, on every OS: update if your program's terminal can be
  asked for any of these, and give such a program's `Reader` an escape timeout,
  so that a reply split across reads stays whole (see `docs/decoding.md`).
- `Reader`: a key record's repeats (`Rc`, or `wRepeatCount` on Windows) are made
  as they are read, not queued all at once when the record arrives, which took
  memory for up to 65535 events a record. Versions 0.3.0 and 0.3.1 are affected.

## [0.3.1] - 2026-12-23

### Changed

- The GitHub Release's notes are this changelog's section for the version, where
  GitHub generated them.

### Fixed

- `Decoder`: `ESC O` followed by more than three digits (more than any SS3 key's
  modifier value) reads as Alt+O and the digits typed after it, the same in one
  read or split across reads. It was given up as `Event::Unknown` of every byte
  that had arrived, so where it ended depended on how the input was split
  (`ESC O 1 0 9` then `2` apart from `ESC O 1 0 9 2`), and with a final byte in
  the same read it was a key with a modifier value of any size.
- `Decoder`, and so `Reader`: a long run of `ESC` bytes no longer overflows the
  stack, which crashed the program, or takes time quadratic in its length when
  it arrives in pieces. Every earlier version is affected, on every OS: update
  if your program reads terminal input with `Reader` or `Decoder`. Of three or
  more `ESC` in a row, each but the last two is now an Escape key of its own,
  where the whole run, with any key after it, was one key with Alt:
  `ESC ESC ESC` in one read is Escape and Alt+Esc, and was Alt+Esc;
  `ESC ESC ESC [ A` is Escape and Alt+Up, and was Alt+Up. `ESC ESC` (Alt+Esc)
  and `ESC ESC [ A` (Alt+Up) read as before.

## [0.3.0] - 2026-11-13

### Changed

- Windows: a character Shift typed is reported on the key it was typed with,
  read from the keyboard layout, as kitty's flags 1 and 4 report it: Shift+1 is
  `Char('1')` with `!` in `shifted` and Shift in the modifiers, where it was
  `Char('!')`. Alt+Shift+1 is `1` with Alt and Shift, so a program re-encoding
  it for kitty has the key kitty itself sends (`CSI 49;4u`). `chord()` and
  `logical_char` are unchanged (`!`). This covers the console's records and
  win32-input-mode read by `Reader`; `Decoder` on its own has no layout and
  keeps the character typed, as do letters, Space and AltGr's characters.
- Windows: Ctrl with an OEM key the console gives no character for (Ctrl+; and
  the rest) is that key's character on the keyboard layout (`ü` on a German
  layout), where it was always the US layout's. A dead key, or a reader with no
  layout, keeps the US character; Ctrl with a key that has a control code
  (Ctrl+\[, Ctrl+-) is unchanged.

### Added

- Windows: `terminal::window_size` (and `TtyrBackend::window_size`) reports
  pixels in conhost, as the cells times the console's font size
  (`GetCurrentConsoleFontEx`). Behind ConPTY (Windows Terminal and other hosts)
  the console has no font to report, and the pixels stay 0.
- Windows: the modifier and lock keys pressed alone are their own key events, as
  kitty reports them with flag 8, where they were dropped: Shift, Ctrl, Alt and
  the Windows keys as `KeyCode::Modifier` (left and right from the scan code,
  `ENHANCED_KEY` or the sided virtual-key code; the Windows keys as Super), Caps
  Lock, Num Lock and Scroll Lock as `KeyCode::CapsLock`, `NumLock` and
  `ScrollLock`, each pressed, repeated while held and released, with the
  modifiers as the console reported them. Every press is released: a modifier's
  release takes the side that is down (Windows Terminal releases AltGr's right
  Alt without `ENHANCED_KEY`), a modifier the next record's state shows up is
  released before that record's key (Windows Terminal keeps an Alt code's Alt
  release), and the record that ends a conhost Alt code is the character's press
  and release, then Alt's release where Alt was pressed. AltGr arrives as left
  Ctrl and right Alt, as the console reports it.
- Windows: a key record's repeat count is read, from the console
  (`wRepeatCount`) and from win32-input-mode (`Rc`): a key down that counts N
  times is its press (or repeat) and N-1 `KeyEventKind::Repeat` events, made as
  they are read. A release is one release whatever its count, and an Alt code's
  character is typed once.

### Fixed

- Windows: a key release with no press before it is dropped, where it was
  reported as a release. Windows Terminal keeps the press of a paste shortcut
  (Ctrl+Shift+V) and sends its release, so a program pairing presses with
  releases saw a `v` released that was never pressed; a key held when the
  `Reader` opened is the same.
- A bracketed paste with win32-input-mode on (`Mode::Win32Input`) no longer
  carries raw key records in its text: ConPTY sends a pasted line break as
  Enter's records (`CSI 13 ; 28 ; 13 ; 1 ; 0 ; 1 _` and its release), which
  `Event::Paste` now holds as the character they typed (`\r`), a release as
  nothing.

## [0.2.0] - 2026-11-11

### Breaking

- `KeyCode`, `MediaKeyCode`, `ModifierKeyCode`, `KeyEventKind`, `KeyEncoding`,
  `MouseEventKind`, `ModeSetting`, `ColorScheme` and `ColorSlot` are now
  `#[non_exhaustive]`, as `Event`, `Report` and `MouseButton` already were, so a
  later key, button or report is not a breaking change. A downstream exhaustive
  `match` on one of them needs a wildcard arm.

### Added

- `terminal::resume_after_panic(out)`: takes the terminal back after a panic the
  program caught. The `restore_on_panic` hook now keeps what it turned off (the
  modes and the terminal raw mode was on), and this puts raw mode and every mode
  back in their order, returning whether there was anything to resume. `restore`
  drops what was kept. `restore_on_panic`'s docs now say that it restores on
  every panic, caught and worker-thread ones included.
- `KeyChord` and `KeyEvent::chord()`, for keymaps and comparisons: the key and
  modifiers that were meant, the same for the same keypress from every encoding
  (legacy, xterm, kitty with any flags, the Windows console) where the encoding
  carries enough to tell; `chord()`'s doc lists the forms that cannot match, so
  a keymap binds both. A character key is its `logical_char` with
  `logical_modifiers`; kind, lock state, encoding, `shifted`, `base_layout` and
  `text` are left out. `KeyChord::new` reads a binding the same way, so
  `new(Char('Q'), NONE)`, `new(Char('Q'), SHIFT)` and `new(Char('q'), SHIFT)`
  are one chord. `KeyEvent`'s `==` and `Hash` stay exact, encoding included, and
  its docs now say so.

### Changed

- A character that is not a letter, typed with Shift, from the Windows console
  or xterm's modifyOtherKeys (`CSI 27 ; 2 ; 33 ~`) now has itself in `shifted`:
  those encodings send the character Shift made (Shift+1 as `!`), so
  `logical_modifiers` and `chord()` no longer keep a Shift already used up, and
  Shift+1 is the chord `!` there as from a legacy terminal or kitty's flag 4.
  Space keeps Shift as a modifier.

### Fixed

- `KeyEvent::logical_modifiers` drops Shift for a kitty key whose text (flag 16)
  is the letter itself, typed with Shift and Caps Lock (`CSI 97 ; 66 ; 97 u`):
  Caps Lock undid Shift, so the key is plain `a`, as without flag 16.
- Windows: a title-case letter from the console (`ǅ`) is the key as typed, as
  the decoder reads it from a terminal, instead of its lower case.
- `KeyCode::KeypadBegin` always carries `KeyEventState::KEYPAD`. kitty's own
  encoding of the key (`CSI E`, `CSI 1 ; mods E`) and SS3 `ESC O E` came without
  it, where `CSI 57427 u` and the Windows console's had it.
- Windows: a mouse mode or `Mode::VirtualTerminalInput` turned on before raw
  mode is off after `restore`, the panic hook and `suspend_with`. Raw mode's
  snapshot of the input mode held their bits on and put them back over the
  modes' own restore; it now leaves those bits as the modes put them.
- Windows: a console that fails to take a mode's input bits (the console gone,
  `CONIN$` not openable) no longer stops `restore`: the off sequences are still
  written, raw mode still put back and the record cleared, and the first error
  is returned at the end. `enable` sets the console before writing, so a failure
  there leaves nothing written and nothing recorded instead of a mode on the
  terminal that `restore` never turns off.
- Unix: `terminal::size` and `window_size`, and so `TtyrBackend::size` and
  `window_size` (ratatui's autoresize), measure stdout when there is no
  controlling terminal to open, as crossterm does, instead of failing every
  `Terminal::draw` in a `setsid` launcher or under a service manager. With
  stdout not a terminal either, the error from measuring it comes back.
- Windows: Ctrl with an OEM key the console gives no character for (Ctrl+;,
  Ctrl+, Ctrl+. and the rest) is now that key, its character on a US layout,
  where before the key was dropped. In the console's records and in
  win32-input-mode alike.
- `Reader` over a non-blocking fd (`Reader::from_fd` with `O_NONBLOCK` set, as
  some async runtimes leave stdin) no longer fails `poll` and `read` with
  `WouldBlock` when the tty has nothing to read after all; the wait goes on.
- A kitty `CSI u` key with an empty text parameter, or an empty value in it
  (`CSI 97 ; 1 ; u`, `CSI 97 ; ; u`), is the key with no text instead of
  `Event::Unknown`.
- A bracketed paste whose end marker never comes is no longer held for ever:
  past 16 MiB without one, the decoder gives it up as `Event::Unknown` (its
  start marker and the bytes held) and reads what follows afresh, so memory
  stays bounded and the input recovers.
- `Reader::poll`, `read` and `collect_answers` no longer panic when bytes are
  held under an escape timeout too long to add to the time
  (`set_escape_timeout(Some(Duration::MAX))`): such a timeout never reads a lone
  `ESC` as typed.

## [0.1.0] - 2026-11-11

### Added

- `ttyr::event`: the event types (`Event`, `KeyEvent`, `KeyCode`,
  `KeyModifiers`, `KeyEventState`, `KeyEventKind`, `MouseEvent`, `Report`) with
  crossterm's names where the meaning is the same. `KeyEvent` has no `code`: it
  has `key` (the unshifted key), `shifted`, `base_layout`, `text` and
  `encoding`, so a port from crossterm fails to compile at each `.code` instead
  of silently not matching.
- `ttyr::event::Decoder`, a pure decoder from terminal bytes to events: the
  kitty keyboard protocol with every flag, xterm's modifyOtherKeys, legacy keys
  (with rxvt's and the Linux console's), SGR, X10 and urxvt mouse, bracketed
  paste, focus, and the reports (kitty flags, DA1, DA2, XTVERSION, DECRPM, the
  colour scheme, OSC 4/10/11/12 colours, cursor position, text-area pixels).
  Modifier bit 8 is Super while the kitty protocol is on and xterm's Meta
  otherwise (`Decoder::set_kitty_keyboard`, `Reader::set_kitty_keyboard`, also
  set by the terminal's answer to a flags query). In xterm's forms an upper-case
  letter without Shift is Caps Lock, so Ctrl+h stays Ctrl+h. Unknown sequences
  and invalid bytes arrive as `Event::Unknown` rather than swallowing what
  follows them. When a lone `ESC` counts as Escape is the caller's choice
  (`Decoder::flush_event`).
- `KeyEvent::logical_char` and `KeyEvent::logical_modifiers`, the character a
  key was meant to type across encodings, and `KeyEvent::normalize_legacy`,
  hjkl-kitty's Ctrl+\[/I/M aliases.
- `ttyr::reader::Reader` (Unix): reads events from `/dev/tty` or a given fd with
  crossterm's `poll(timeout)` and `read()`. It delivers `Event::Resize` on
  `SIGWINCH`, watched from before `open` returns, and `Event::Wake` when its
  `Waker` is woken from another thread. Signals never end a wait early or
  surface as errors. An optional escape timeout holds a lone `ESC` for the rest
  of a sequence. Only one reader can be open per process at a time, and it reads
  only when asked to.
- `ttyr::terminal` (Unix): `size` and `window_size` (cells and pixels) of the
  controlling terminal, and `enable_raw_mode`, `disable_raw_mode` and
  `is_raw_mode_enabled`, crossterm's names. Raw mode keeps the attributes from
  before and puts exactly those back; turning it on or off twice does nothing
  the second time.
- `ttyr::command`: crossterm's `Command` trait, `QueueableCommand`,
  `ExecutableCommand` and the `queue!` and `execute!` macros, writing commands
  into any `io::Write`.
- The terminal modes as commands in `ttyr::terminal`, under crossterm's names:
  `EnterAlternateScreen`, `EnableMouseCapture`, `EnableBracketedPaste`,
  `EnableFocusChange`, `PushKeyboardEnhancementFlags`,
  `PopKeyboardEnhancementFlags`, `BeginSynchronizedUpdate` and their offs. New
  ones as well: `SetKeyboardEnhancementFlags` (kitty's set,
  `CSI = flags ; 1 u`), `SetMouseTracking` (one level of mouse reports: 1000,
  1002 or 1003, with or without 1006), `Enable`/`DisableModifyOtherKeys`,
  `Enable`/ `DisableColorSchemeReports` (2031) and `RequestColorScheme`.
  `EnableMouseCapture` turns on 1000, 1002, 1003 and 1006, but not crossterm's
  urxvt 1015: a terminal without SGR reports falls back to X10's form, which the
  decoder reads.
- The restore guard in `ttyr::terminal` (Unix):
  - `enable` and `disable` turn a `Mode` on and off and record it. `Mode` covers
    the alternate screen, mouse at one level, bracketed paste, focus, colour
    scheme reports, modifyOtherKeys and kitty flags. Enabling a mode that is on
    with another value replaces it.
  - `restore` turns every recorded mode off in reverse order, shows the cursor
    and leaves raw mode. A second call does nothing.
  - `restore_on_panic` installs a panic hook, once, that restores and then runs
    the hook that was there before.
  - `suspend_with(out, f)` gives the terminal back while `f` runs, then takes it
    again; `suspend` stops the process with `SIGTSTP` in between.
- Capability queries as commands in `ttyr::terminal`: they write the question
  and never wait for the answer, which arrives through the reader as
  `Event::Report`. `RequestKeyboardEnhancementFlags` (`CSI ? u`),
  `RequestPrimaryDeviceAttributes` (DA1), `RequestSecondaryDeviceAttributes`
  (DA2), `RequestTerminalVersion` (XTVERSION), `RequestMode` (DECRQM),
  `RequestTerminalColor` (OSC 10/11/12/4) and `RequestTextAreaPixels`
  (`CSI 14 t`).
- `Reader::collect_answers(timeout)` reads the answers to queries, until DA1's
  answer or the timeout. It returns them as `Answers`: every event read
  meanwhile in the order it came (keys typed, a resize and a wake among the
  reports), with `reports()` and `others()` to take either apart, and whether
  DA1's answer came.
- `ttyr::cursor`: crossterm's cursor commands (`MoveTo`, `MoveToColumn`,
  `MoveToRow`, `MoveUp`/`Down`/`Left`/`Right`, `MoveToNextLine`,
  `MoveToPreviousLine`, `SavePosition`, `RestorePosition`, `Hide`, `Show`,
  `EnableBlinking`, `DisableBlinking`, `SetCursorStyle`), plus `SetCursorColor`
  and `ResetCursorColor` (OSC 12/112) and `RequestCursorPosition`, whose answer
  arrives as an event rather than being waited for.
- `ttyr::style`: crossterm's `Color`, `Colors`, `Attribute` (with the curly,
  dotted and dashed underlines and overline), `SetForegroundColor`,
  `SetBackgroundColor`, `SetUnderlineColor`, `SetColors`, `SetAttribute`,
  `ResetColor` and `Print`, writing crossterm's bytes. `NO_COLOR` is the
  program's to honour.
- Screen commands in `ttyr::terminal`: `Clear` (crossterm's `ClearType`s, plus
  `FromLineStart`), `ScrollUp`, `ScrollDown`, `SetScrollRegion`,
  `ResetScrollRegion`, `DisableLineWrap`, `EnableLineWrap` and `SetTitle`.
- The decoder reads Windows Terminal's win32-input-mode key records
  (`CSI Vk ; Sc ; Uc ; Kd ; Cs ; Rc _`) as key events with the new
  `KeyEncoding::Windows`. Releases and repeats are reported, and Ctrl+Enter and
  Ctrl+Backspace keep their Ctrl. An AltGr character has no Ctrl+Alt, and Caps
  Lock, Num Lock and the keypad are in the state. The same mapping will read the
  console API's records on Windows. An Alt code's character is a press followed
  by its release. A record with no virtual-key or scan code (conhost's answers
  to queries) is read as the bytes it carries, so a DA1 answer arrives as a
  report, not as typing.
- Windows (`windows-sys`):
  - `Reader::open` reads the console. It waits on its input and the `Waker`'s
    event together, so a wake ends a wait as on Unix.
  - Key and mouse records read as events, the mouse's back and forward buttons
    included. A resize reads as `Event::Resize` with the window's size.
  - With VT input on, the bytes the terminal sends are decoded as on Unix.
  - With VT input off, focus records read as `Event::FocusGained` and
    `Event::FocusLost`, as in crossterm. With it on they are dropped: the
    terminal reports focus itself under `EnableFocusChange`.
  - `terminal::size`, `window_size`, `enable_raw_mode` and `disable_raw_mode`
    work through the console API. Raw mode also turns on VT output processing.
  - The guard sets the console's input modes a mode needs, and turning the mode
    off puts back the bits the console had before, as `restore` and the panic
    hook do. There are new modes: `Mode::Win32Input` (`CSI ? 9001 h`, with the
    commands `EnableWin32InputMode`/`DisableWin32InputMode`), and
    `Mode::VirtualTerminalInput`, Windows only.
  - `terminal::suspend` stays Unix only; `suspend_with` works on both.
- A `ratatui` feature with `ttyr::backend::TtyrBackend`, a drop-in for
  ratatui-crossterm's `CrosstermBackend`. It writes the same bytes for the same
  buffers, tested side by side, and it is an `io::Write`, so commands go through
  it in order with the frames. `get_cursor_position` returns where the backend
  last put the cursor instead of asking the terminal and waiting.
- `execute!` calls `io::Write::flush` explicitly, so it works on a writer that
  is also a ratatui backend (which has a `flush` of its own).
- Colour answers (OSC 4/10/11/12) are read in each of Xlib's numeric forms:
  `rgb:` with 1 to 4 hex digits a channel, `#` with 3, 6, 9 or 12 digits, and
  `rgbi:`. Before, only `rgb:` was read, and a terminal answering otherwise lost
  its colours.
- `terminal::enable_raw_mode_on(fd)`, `size_of(fd)` and `window_size_of(fd)`
  (Unix): raw mode and the size on a given terminal, such as stdin, for a
  program with no controlling terminal (a `setsid` launcher, some service
  managers). `disable_raw_mode`, the guard's `restore` and its panic hook act on
  that terminal.
- A `serde` feature deriving `Serialize` and `Deserialize` on every event type.

[Unreleased]: https://github.com/kryptic-sh/ttyr/compare/v0.3.2...HEAD
[0.3.2]: https://github.com/kryptic-sh/ttyr/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/kryptic-sh/ttyr/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/kryptic-sh/ttyr/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/kryptic-sh/ttyr/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/kryptic-sh/ttyr/releases/tag/v0.1.0
