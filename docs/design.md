# Design

Why ttyr exists, who uses it, and what was decided. The owner decided to replace
crossterm entirely, output and a ratatui backend included, as `ttyr` in the
kryptic-sh organisation (2026-11-09).

## Why not crossterm

It was the bottleneck for the more advanced input of the kryptic-sh terminal
apps. Of crossterm 0.29:

- **It drops what the kitty keyboard protocol reports.** With alternate keys
  (flag 4) it swaps in the shifted character, clears Shift, and discards the
  unshifted key and the base-layout key; it has no flag 16 (associated text),
  its `REPORT_ASSOCIATED_TEXT` commented out (`parse_csi_u_encoded_key_code`).
- **It cannot read xterm's modifyOtherKeys form** (`CSI 27 ; mods ; key ~`).
- **Its kitty probe blocks** (`supports_keyboard_enhancement` sends a query and
  waits), which stalls PTY test harnesses.
- **Its reader needed fixing:** tmxr ran a fork, `kryptic-sh/crossterm`, for
  reader fixes alone.

## Consumers

- **tmxr** reads its client's input with a `Reader`, writes its own screen bytes
  (it does not use the backend) and sends `Event`s between its client and server
  with the `serde` feature. Its attach probe reads the terminal's answers with
  `Reader::collect_answers`, and its tests feed the `Decoder` bytes.
- **hjkl** reads with a `Reader` and draws through `TtyrBackend`. It ships on
  Windows and relies on each key-up arriving as a `Release`, apart from the
  press.
- **The other apps** are not moved yet: the [adoption plan](plan/adoption.md).

## Principles

- **Lossless input.** Every field a terminal reports reaches the caller: the
  kitty key, shifted key, base-layout key, every modifier and lock state, the
  event type, the associated text. Nothing folds Shift into a character or out
  of it on the caller's behalf. Where the bytes are ambiguous, see
  [decoding](decoding.md).
- **Never block on the terminal.** Capability queries are written, and their
  replies arrive as events like any other. A caller that wants to wait for one
  does so with its own timeout. No support probe sits on a startup path.
- **Restore always.** Every mode turned on through the guard, and raw mode, can
  be turned off from a panic hook, in reverse order, idempotently. ttyr installs
  no signal handler, so
  [a signal can still leave the terminal raw](backlog/signals-leave-terminal-raw.md).
- **The general form.** Unix and Windows are both implemented; a missing side
  fails loudly, never as a silent no-op.
- **Tested against real bytes.** Decoder tests use the kitty spec's own
  examples, the inputs of the crossterm fork's tests and tmxr's e2e sequences,
  written by hand. Captures from real terminals
  [are still to be taken](backlog/real-terminal-checks.md).

## API shape

**crossterm's names where the meaning is identical, new names where it moves**
(agreed with hjkl's session, 2026-11-09). A field that keeps its name but
changes meaning is the trap: crossterm's `KeyEvent.code` under kitty flag 4 is
the shifted character with Shift cleared, kitty's key is the unshifted one, so a
ttyr `code` would leave every ported `match code { Char('A') => … }` compiling
and silently not matching. `KeyEvent` therefore has no `code`: a port fails to
compile at each `.code` and chooses the raw `key` or `logical_char()` on
purpose.

- **Lock keys are in `KeyEventState`, never in `KeyModifiers`**, so a keymap's
  `modifiers == CONTROL` holds with Caps Lock on (agreed with hjkl's session).
- **The decoder is public and a flush is the caller's**, so "no escape timeout"
  works: tmxr's client passes a lone Escape on at once, and its server applies
  `escape-time`.
- **`serde` is a plain derive.** tmxr versions its own protocol and builds both
  ends from one tree, so ttyr promises no stable wire shape.
- **Every public enum in `ttyr::event` is `#[non_exhaustive]`** (the owner,
  2026-11-11): ttyr is young and still growing keys, buttons and reports, and
  each would otherwise be a breaking change. This was first declined so that a
  port's exhaustive matches kept compiling; a port adds a wildcard arm once.
  `ClearType`, `MouseTracking`, `SetCursorStyle`, `Color` and `Attribute` were
  left exhaustive.

## Reader and restore guard

- **On Unix the system calls go through `rustix`, and `SIGWINCH` through
  `signal-hook`** (the owner's choice over hand-written libc FFI; crossterm uses
  both). Windows uses `windows-sys`.
- **The guard is free functions over one record per process, not an RAII
  value:** the apps restore on several paths, and the panic hook has to reach
  the record. tmxr keeps a thin guard of its own whose `Drop` calls `restore`.
- **Mouse capture comes in levels** (`MouseTracking`), so tmxr can follow a
  pane's own mode.
- **The panic hook writes to the terminal, not to the program's writer**, so
  bytes queued in a buffered writer before a panic may arrive after the restore,
  or never.

## Not provided yet

Each is added when a consumer asks.

- **An async `Stream`.** tmxr and hjkl read on a blocking thread. Which
  runtime-neutral shape (a `Stream` over a non-blocking fd), and behind which
  feature, is undecided.
- **Hyperlink (OSC 8) and clipboard (OSC 52) commands.** OSC 52 needs base64, a
  new dependency or a hand-written encoder.
- **`ContentStyle`, `Stylize` and an `Attributes` set** (crossterm's styled
  text).
- **Convenience methods on `Event`** (crossterm's `is_key_press`, `as_key_event`
  and the like).
- **SGR-pixels mouse (1016)** in `SetMouseTracking` or `Mode::Mouse`.

What the decoder does not read is in [decoding](decoding.md#not-decoded-yet).

## Declined

- **Ctrl+H as Backspace in `KeyEvent::normalize_legacy`** (on hjkl's review,
  2026-11-09): hjkl runs the helper on every key, and its default keymap binds
  Normal-mode `<C-h>` to focus-left, so a legacy terminal's `^H` would stop
  navigating. A consumer that wants the alias gets a separate opt-in function.

## Non-goals

- Terminal emulation (that is vt1k) and widgets (that is ratatui).
- Terminfo-driven output: ttyr writes the ANSI/xterm sequences modern terminals
  take, as crossterm does.
