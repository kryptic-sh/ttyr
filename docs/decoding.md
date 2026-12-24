# Decoding

What the decoder does where a terminal's bytes are ambiguous. Each is a choice,
not a bug.

## Where the bytes are ambiguous

- **`CSI 28 ~` to `CSI 34 ~` are F15 to F20, as xterm's ctlseqs number them**
  (25 F13, 26 F14, 28 F15, 29 F16, 31 F17 to 34 F20). crossterm 0.29's
  `parse_csi_special_key_code` reads 28 and 29 as F13 and F14 and 31 to 34 as
  F14 to F17, so a port that bound those keys under crossterm sees different
  numbers here.
- **`CSI 1 ; mods R` is a cursor position report**, not xterm's modified F3
  (crossterm reads it the same way). kitty sends F3 as `CSI 13 ~` to avoid this.
- **Modifier bit 8 is Super only while the kitty protocol is on**
  (`Decoder::set_kitty_keyboard`, or the terminal's answer to a flags query);
  otherwise it is xterm's Meta, as tmux reads it. `CSI 1 ; 9 A` is the same
  bytes from both, so a program that pushes kitty flags without saying so gets
  Super as Meta. A kind (`mods:kind`) or a bit above 8 is kitty's either way.
  `CSI 27 ; mods ; key ~` is xterm's alone and always reads bit 8 as Meta.
- **An upper-case letter without Shift in xterm's forms is Caps Lock:**
  `CSI 27 ; 5 ; 72 ~` is Ctrl+h with `CAPS_LOCK` in the state, not Ctrl+Shift+h,
  so binds on Ctrl+h hold with Caps Lock on.
- **xterm's `formatOtherKeys` (`CSI key ; mods u`) is indistinguishable from
  kitty's**, so it decodes with `KeyEncoding::Kitty`.
- **Alt+\[ typed with a final byte in the same read** (`ESC [ a`) decodes as a
  CSI sequence (`CSI a`, rxvt's Shift+Up), as in crossterm. `ESC [` alone at a
  flush is Alt+\[.
- **`ESC ]` with digits, and `ESC P >`, wait for the rest of a string**, even at
  a flush, so a colour answer or XTVERSION split across reads is not misread. A
  byte that cannot continue the introducer (not a digit before `;` in OSC, or
  more than `MAX_OSC_DIGITS` of them) makes the `ESC` Alt+that key instead, and
  the typing after it is kept.
- **Title reports (`ESC ] l`, `ESC ] L`), other DCS (`ESC P`) and APC (`ESC _`)
  are not read, only kept from being typed:** each is held to BEL or ST and is
  `Event::Unknown`. Their introducers are also Alt+\], Alt+P and Alt+\_ typed by
  hand, so a byte that cannot be in a string, or a flush before the end, reads
  them as that key and what follows as typing. So Alt+P with text typed after it
  waits for a flush: at once from a `Reader` with no escape timeout, else when
  the timeout has passed since the last of the typing. PM and SOS are not held,
  as no terminal answers with them.
- **A reply split across reads can still be typed where a flush falls inside
  it**, as it does in a `Reader` with no escape timeout, the default, when a
  read ends and nothing more is waiting: after `ESC`, `ESC ]` or `ESC P` for any
  string (Escape, Alt+\] or Alt+P, then the rest as keys), and anywhere before
  the end of one that is not read, unless it is already longer than
  `MAX_STRING`. A program that asks the terminal for a string sets
  `Reader::set_escape_timeout`, or with a `Decoder` flushes only after a wait.
- **A string too long to read is dropped, not read as typed.** Past `MAX_STRING`
  its first bytes are `Event::Unknown`, and the rest goes unseen up to BEL or
  ST, for at most `MAX_DROPPED_STRING` more bytes. An `ESC` that begins another
  sequence, or any other control byte, ends it and is read. A terminal would
  swallow CAN and SUB with the string, but here they are keys, as in a short
  one, so that Ctrl+C, Enter or Ctrl+X gets out of a string whose end was lost.
  A lone `ESC` in it is held even at a flush, as it may be the ST's first byte.
- **On Windows a key does not end a dropped string where it arrives as a key
  record** apart from the terminal's text (from the console with VT input off,
  or in win32-input-mode beside text records): Ctrl+C or Enter is delivered, but
  the text stays swallowed up to its end, an `ESC` or control byte in it, or the
  bound.
- **A modifier key's own press does not add itself to `modifiers`** (crossterm
  adds it): the modifiers are as the terminal reported them.
- **A kitty event kind other than 1, 2 or 3 is `Event::Unknown`**, not a press.
- **An upper-case letter from a legacy terminal is its lower case with Shift**,
  the letter in `shifted`, as crossterm adds Shift; Caps Lock typing looks the
  same, as a legacy terminal cannot tell them apart.

## Not decoded yet

Each is added when a consumer asks. These are passed on as `Event::Unknown`:
DECXCPR (`CSI ? row ; col R`), in-band resize (mode 2048, `CSI 48 ; … t`), the
`CSI 6 t` and `CSI 8 t` size replies, OSC 52 clipboard replies, and mouse
buttons 10 and 11.

UTF-8 mouse (1005) is [misread](backlog/utf8-mouse-misread.md).
