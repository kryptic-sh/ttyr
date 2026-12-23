# Windows

What the Windows console and its hosts do, where the code alone does not show
it, and why ttyr reads them as it does.

## What was measured

On Windows 11 26300 (2026-11-13), with a scratch reader: conhost started
directly, and the system ConPTY with tmxr 0.15 as the outer terminal (keys from
`tmxr send-keys`, pastes from `paste-buffer -p`).

- conhost answers DA1 itself (`CSI ? 61 ; 1 ; 6 ; … c`), and ConPTY passes a
  query out and writes the outer terminal's answer back, both as text records
  (no virtual-key or scan code). Both read as `Report`s with VT input off, on,
  and with win32-input-mode on. conhost ignores `?9001`; ConPTY honours it.
- Through ConPTY, VT input with bracketed paste gives one `Event::Paste`. With
  win32-input-mode on as well, the paste stays bracketed, but ConPTY sends its
  line breaks as Enter's records, which the decoder reads back as `\r`. With VT
  input off a paste is keystrokes.
- Through ConPTY with VT input on, kitty flags are pushed and queried, and keys
  arrive kitty-encoded where the outer terminal implements kitty, as tmxr does.

Then with keystrokes from `SendInput`, which go through the keyboard layout and
the terminal's own key handling as a keyboard's do (Windows Terminal from
`wt.exe -w new`, US layout):

- Windows Terminal: a two-line paste is one `Event::Paste("hi\rEND")` with VT
  input and bracketed paste, and the same with win32-input-mode on as well.
- Windows Terminal does not answer a kitty flags query, and its keys stay in the
  legacy encoding with kitty flag 1 pushed (Ctrl+I reads as Tab). Only
  win32-input-mode tells such keys apart there.
- conhost: real keystrokes arrive as console records, lone modifiers included,
  and its window losing and regaining focus gives `FocusLost` and `FocusGained`.
- On a German layout, AltGr+Q and AltGr+E read as `@` and `€` with no modifiers,
  in the console's records and in win32-input-mode. Windows Terminal releases
  AltGr's right Alt without `ENHANCED_KEY`.

IME input and a bracketed paste in conhost
[have not been driven](backlog/real-terminal-checks.md).

## Keys

- **Windows Terminal's Alt code is text with no release:** it keeps the keypad
  digits and Alt's release, and sends the character as text records, so `é` from
  Alt+0233 reads as a legacy key with no release, where conhost's Alt code is a
  Windows key pressed and released. Alt's press is released by the next key
  record, whose state has no Alt (`ConsoleKeys::stale_modifiers`); with no key
  after it, Alt stays down.
- **A record with no virtual-key and no scan code is text**
  (`KeyRecord::is_text`), whatever made it, so a character typed with no key
  behind it reads as a legacy key with no release either.
- **AltGr pressed alone is left Ctrl and right Alt:** the console sends a record
  for the left Ctrl it makes up for AltGr, so a lone AltGr is
  `Modifier(LeftControl)` and `Modifier(RightAlt)`, pressed and released, not
  kitty's `IsoLevel3Shift`. Telling AltGr's Ctrl from a real one needs the
  record's timing or the layout's AltGr flag (`KLLF_ALTGR`), neither of which is
  read.
- **Ctrl with a non-letter key that has a control code reads the control code**,
  not the layout: on a layout where `[` is not where `VK_OEM_4` sits, Ctrl+that
  key still reads as Ctrl+\[ when the console gives 0x1B. Kept on purpose:
  tmxr's client maps Ctrl+- and Ctrl+Shift+2/6/- by these events
  (`ConsoleBytes`), and hjkl binds `<C-]>` and the like by character. Where the
  console gives no control code (Ctrl+; and the other OEM keys) the key is read
  from the layout (`layout_char`).

## Focus

**Focus records are read only with VT input off**, as crossterm reads them,
although Microsoft documents `FOCUS_EVENT` as the console's internal. With VT
input on they are dropped, so focus is reported once, by the terminal under
mode 1004. conhost sends a gained record when the program starts, in both input
modes.

## Size in pixels

conhost reports its font, so `window_size` has pixels (8×16 Consolas measured,
960×480 for 120×30, matching its client area). Under ConPTY
`GetCurrentConsoleFontEx` gives a width of 0 and the console window is 0×0, so
Windows Terminal's pixels are 0. A program that needs them there asks the
terminal with `RequestTextAreaPixels`.
