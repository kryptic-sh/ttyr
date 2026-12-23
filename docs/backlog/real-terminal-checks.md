# Run the checks that need a real terminal

2026-11-09

The tests drive a pty or an allocated console. These need a person at a
terminal:

- **Byte captures** of one key set from Alacritty, kitty, foot, Ghostty,
  WezTerm, xterm, Windows Terminal and the Linux console, with kitty flags 1, 3
  and 31 pushed, as decoder fixtures (`cat -v`, or a small reader that prints
  bytes). Today's decoder tests are written by hand.
- **The Unix reader** on a real terminal's `/dev/tty`: tested over a pty
  (`the_controlling_terminal_entry_points`). tmxr and hjkl read through it now,
  but no result is recorded.
- **Windows:** IME input (the test machine has the Japanese IME), a bracketed
  paste in conhost, and whether Windows Terminal answers
  `RequestTextAreaPixels`, which a program there needs for pixels
  ([windows](../windows.md#size-in-pixels)).
