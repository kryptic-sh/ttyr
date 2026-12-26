//! The fuzz targets' bodies, one function per target taking the fuzzer's
//! bytes. The `fuzz_targets/` binaries only call them, so they build on
//! stable too, where `tests/replay.rs` runs every seed and regression input
//! through them.
//!
//! Each target checks an invariant the decoder promises (the same events
//! however the input is split across reads, a report or key printed as a
//! terminal sends it reading back the same, a bound on what is held), not
//! only that nothing panics.

use ttyr::event::{
    ColorScheme,
    ColorSlot,
    Decoder,
    Event,
    KeyChord,
    KeyCode,
    KeyEncoding,
    KeyEvent,
    KeyEventKind,
    KeyEventState,
    KeyModifiers,
    KeyboardEnhancementFlags,
    MediaKeyCode,
    ModeSetting,
    ModifierKeyCode,
    Report,
    TerminalColor,
};

/// A target's body.
pub type Target = fn(&[u8]);

/// Every target, by name, as `fuzz_targets/` and the replay test know them.
pub const TARGETS: &[(&str, Target)] = &[
    ("decoder", decoder),
    ("chunking", chunking),
    ("reports", reports),
    ("keys", keys),
];

/// What bracketed paste ends with.
const PASTE_END: &[u8] = b"\x1B[201~";

/// More bytes than the decoder holds of any sequence before giving it up
/// (its `MAX_CSI` and `MAX_STRING`), outside a bracketed paste.
const LONGEST_HELD: usize = 1025;

/// The most events a target checks from one input. A win32-input-mode
/// record's repeat count (`Rc`, up to 65535) makes that many events from
/// about twenty bytes, by design (see docs/backlog/key-repeat-count-cap.md),
/// so a fuzzer's input of such records would take minutes; past this many
/// the rest of the input goes unchecked. Plain input makes at most one event
/// a byte, far below it.
const MAX_EVENTS: usize = 1 << 20;

/// `data` cut into chunks whose lengths follow `pattern` in turn (empty
/// chunks included), for the targets that check that splitting input across
/// reads changes nothing.
fn chunks<'a>(data: &'a [u8], pattern: &[u8]) -> Vec<&'a [u8]> {
    let mut out = Vec::new();
    let mut rest = data;
    let mut i = 0;
    while !rest.is_empty() {
        let len = pattern
            .get(i % pattern.len().max(1))
            .map_or(rest.len(), |&b| usize::from(b % 32));
        let (head, tail) = rest.split_at(len.min(rest.len()));
        out.push(head);
        rest = tail;
        i += 1;
        if out.len() > 4 * data.len() + 8 {
            out.push(rest);
            break;
        }
    }
    out
}

/// A decoder with the kitty keyboard protocol on or off.
fn new_decoder(kitty: bool) -> Decoder {
    let mut decoder = Decoder::new();
    decoder.set_kitty_keyboard(kitty);
    decoder
}

/// Every event `bytes` makes, fed at once and flushed, as `Reader` reads
/// a write that nothing follows.
fn decode(bytes: &[u8]) -> Vec<Event> {
    let mut decoder = Decoder::new();
    decoder.feed(bytes);
    let mut events = Vec::new();
    while let Some(event) = decoder.next_event() {
        events.push(event);
    }
    while let Some(event) = decoder.flush_event() {
        events.push(event);
    }
    events
}

/// What every event the decoder gives satisfies, whatever its input.
fn check_event(event: &Event) {
    match event {
        // The reader makes these; the decoder never does.
        Event::Resize(..) | Event::Wake => panic!("the decoder made {event:?}"),
        // Nothing is given up whole past a sequence's cap, and nothing
        // empty is given up at all.
        Event::Unknown(bytes) => {
            assert!(!bytes.is_empty(), "an empty Unknown");
            assert!(
                bytes.len() <= LONGEST_HELD,
                "an Unknown of {} bytes: {:?}",
                bytes.len(),
                &bytes[..bytes.len().min(64)]
            );
        }
        Event::Key(key) => {
            assert!(key.text.as_deref() != Some(""), "empty text: {key:?}");
        }
        Event::Report(Report::TerminalVersion(version)) => {
            assert!(
                !version.bytes().any(|b| b < 0x20),
                "a control byte in {version:?}"
            );
        }
        _ => {}
    }
}

/// Any bytes, with the kitty keyboard protocol on or off: every event is
/// well formed (`check_event`), and whatever the input leaves held is let
/// go by a fixed tail of bytes, so the decoder never holds without bound.
///
/// The tail is a paste end marker (ending a bracketed paste the input
/// began, or the dropping of a string too long to read), the same marker as
/// win32-input-mode text records (ending one that text records began, which
/// a nested decoder holds), and more than [`LONGEST_HELD`] plain bytes (which
/// end or cap any sequence), then a flush. After it nothing may be pending.
pub fn decoder(data: &[u8]) {
    let [flags, rest @ ..] = data else {
        return;
    };
    let mut decoder = new_decoder(flags & 1 == 1);
    decoder.feed(rest);
    let mut count = 0;
    while let Some(event) = decoder.next_event() {
        check_event(&event);
        count += 1;
        if count == MAX_EVENTS {
            return;
        }
    }

    let mut tail = PASTE_END.to_vec();
    for &b in PASTE_END {
        tail.extend_from_slice(format!("\x1B[0;0;{b};1;0;1_").as_bytes());
    }
    tail.resize(tail.len() + LONGEST_HELD + 1, b'a');
    decoder.feed(&tail);
    while let Some(event) = decoder.next_event() {
        check_event(&event);
    }
    while let Some(event) = decoder.flush_event() {
        check_event(&event);
    }
    assert!(!decoder.has_pending(), "bytes held past the tail");
}

/// A decoder's events as a reader takes them from a run of reads: every
/// whole event after each read, then, once the reads are done, the rest
/// flushed. Made one at a time, so a win32-input-mode record's repeat count
/// costs no memory.
struct Reads<'a> {
    decoder: Decoder,
    chunks: std::vec::IntoIter<&'a [u8]>,
    flushing: bool,
}

impl<'a> Reads<'a> {
    fn new(kitty: bool, chunks: Vec<&'a [u8]>) -> Self {
        Self {
            decoder: new_decoder(kitty),
            chunks: chunks.into_iter(),
            flushing: false,
        }
    }
}

impl Iterator for Reads<'_> {
    type Item = Event;

    fn next(&mut self) -> Option<Event> {
        loop {
            if self.flushing {
                return self.decoder.flush_event();
            }
            if let Some(event) = self.decoder.next_event() {
                return Some(event);
            }
            match self.chunks.next() {
                Some(chunk) => self.decoder.feed(chunk),
                None => self.flushing = true,
            }
        }
    }
}

/// Any bytes read at once and read in pieces cut where the fuzzer chooses
/// give the same events, with the kitty keyboard protocol on or off.
///
/// The rule this holds the decoder to is its own (`Decoder`'s docs: "A
/// sequence split across reads is held until the rest arrives, never
/// misread"): between reads only `Decoder::next_event` is called, which
/// never takes what it holds as complete. The one place a cut may change
/// the events is a flush (`Decoder::flush_event`, which takes the bytes so
/// far as all there is: a lone `ESC` is Escape, `ESC` and one byte
/// Alt+that key, `CSI n $` rxvt's Shift+key, an unfinished string that is not
/// read is typing), and the reader flushes only when nothing more arrives or
/// after its escape timeout (`Reader::wait`), so that is not a cut the
/// decoder can see. Both runs therefore flush once, at the end.
pub fn chunking(data: &[u8]) {
    let [flags, p0, p1, p2, rest @ ..] = data else {
        return;
    };
    let kitty = flags & 1 == 1;
    let whole = Reads::new(kitty, vec![rest]);
    let cut = Reads::new(kitty, chunks(rest, &[*p0, *p1, *p2]));
    let mut cut = cut.fuse();
    let mut count = 0;
    for expected in whole.take(MAX_EVENTS) {
        assert_eq!(cut.next().as_ref(), Some(&expected), "event {count}");
        count += 1;
    }
    if count < MAX_EVENTS {
        assert_eq!(cut.next(), None, "more events in pieces");
    }
}

/// Bytes read in turn as small numbers, for building values.
struct Draw<'a>(&'a [u8]);

impl Draw<'_> {
    fn byte(&mut self) -> u8 {
        let (&b, rest) = self.0.split_first().unwrap_or((&0, &[]));
        self.0 = rest;
        b
    }

    fn bool(&mut self) -> bool {
        self.byte() & 1 == 1
    }

    fn u16(&mut self) -> u16 {
        u16::from_le_bytes([self.byte(), self.byte()])
    }

    fn list(&mut self) -> Vec<u16> {
        let len = self.byte() % 8;
        (0..len).map(|_| self.u16()).collect()
    }

    fn slot(&mut self) -> ColorSlot {
        match self.byte() % 4 {
            0 => ColorSlot::Foreground,
            1 => ColorSlot::Background,
            2 => ColorSlot::Cursor,
            _ => ColorSlot::Palette(self.byte()),
        }
    }
}

/// `values` joined with `;`.
fn joined(values: &[u16]) -> String {
    values
        .iter()
        .map(u16::to_string)
        .collect::<Vec<_>>()
        .join(";")
}

/// `report` as a terminal sends it.
fn encode_report(report: &Report) -> Vec<u8> {
    let text = match report {
        Report::KeyboardEnhancementFlags(flags) => format!("\x1B[?{}u", flags.bits()),
        Report::PrimaryDeviceAttributes(values) => format!("\x1B[?{}c", joined(values)),
        Report::SecondaryDeviceAttributes(values) => format!("\x1B[>{}c", joined(values)),
        Report::TerminalVersion(version) => format!("\x1BP>|{version}\x1B\\"),
        Report::Mode {
            mode,
            private,
            setting,
        } => {
            let private = if *private { "?" } else { "" };
            let setting = match setting {
                ModeSetting::NotRecognized => 0,
                ModeSetting::Set => 1,
                ModeSetting::Reset => 2,
                ModeSetting::PermanentlySet => 3,
                ModeSetting::PermanentlyReset => 4,
                other => panic!("no encoding for {other:?}"),
            };
            format!("\x1B[{private}{mode};{setting}$y")
        }
        Report::ColorScheme(scheme) => {
            let n = match scheme {
                ColorScheme::Dark => 1,
                ColorScheme::Light => 2,
                other => panic!("no encoding for {other:?}"),
            };
            format!("\x1B[?997;{n}n")
        }
        Report::TerminalColor(TerminalColor {
            slot,
            rgb: (r, g, b),
        }) => {
            let ps = match slot {
                ColorSlot::Foreground => "10".to_owned(),
                ColorSlot::Background => "11".to_owned(),
                ColorSlot::Cursor => "12".to_owned(),
                ColorSlot::Palette(n) => format!("4;{n}"),
                other => panic!("no encoding for {other:?}"),
            };
            format!("\x1B]{ps};rgb:{r:04x}/{g:04x}/{b:04x}\x1B\\")
        }
        Report::CursorPosition { column, row } => {
            format!("\x1B[{};{}R", u32::from(*row) + 1, u32::from(*column) + 1)
        }
        Report::TextAreaPixels { width, height } => format!("\x1B[4;{height};{width}t"),
        other => panic!("no encoding for {other:?}"),
    };
    text.into_bytes()
}

/// A report built from the fuzzer's bytes.
fn draw_report(d: &mut Draw) -> Report {
    match d.byte() % 10 {
        0 => Report::KeyboardEnhancementFlags(KeyboardEnhancementFlags::from_bits_retain(d.byte())),
        1 => Report::PrimaryDeviceAttributes(d.list()),
        2 => Report::SecondaryDeviceAttributes(d.list()),
        3 => {
            // What a version can hold: no control bytes, and short enough
            // to end inside the string cap.
            let text = String::from_utf8_lossy(d.0).replace(|c: char| c < ' ', "");
            d.0 = &[];
            Report::TerminalVersion(text.chars().take(200).collect())
        }
        4 => Report::Mode {
            mode: d.u16(),
            private: d.bool(),
            setting: [
                ModeSetting::NotRecognized,
                ModeSetting::Set,
                ModeSetting::Reset,
                ModeSetting::PermanentlySet,
                ModeSetting::PermanentlyReset,
            ][usize::from(d.byte() % 5)],
        },
        5 => Report::ColorScheme(if d.bool() {
            ColorScheme::Dark
        } else {
            ColorScheme::Light
        }),
        6 => Report::TerminalColor(TerminalColor {
            slot: d.slot(),
            rgb: (d.u16(), d.u16(), d.u16()),
        }),
        7 => Report::CursorPosition {
            column: d.u16(),
            row: d.u16(),
        },
        _ => Report::TextAreaPixels {
            width: d.u16(),
            height: d.u16(),
        },
    }
}

/// The introducers the report parsers start from, so raw bytes reach them.
const REPORT_STARTS: &[&[u8]] = &[
    b"\x1B[?",
    b"\x1B[>",
    b"\x1B[",
    b"\x1B]10;",
    b"\x1B]11;rgb:",
    b"\x1B]4;",
    b"\x1BP>|",
];

/// The terminal's reports, two ways:
///
/// - a report built from the fuzzer's bytes, written as a terminal sends
///   it, reads back as exactly that report;
/// - any bytes after a report's introducer are refused cleanly (every event
///   well formed), and every report they do read as, written again as a
///   terminal sends it, reads back the same: parse, print, parse.
pub fn reports(data: &[u8]) {
    let [mode, rest @ ..] = data else {
        return;
    };
    if mode & 1 == 0 {
        let report = draw_report(&mut Draw(rest));
        let bytes = encode_report(&report);
        assert_eq!(
            decode(&bytes),
            [Event::Report(report)],
            "{:?}",
            String::from_utf8_lossy(&bytes)
        );
        return;
    }
    let mut bytes = REPORT_STARTS[usize::from(mode >> 1) % REPORT_STARTS.len()].to_vec();
    bytes.extend_from_slice(rest);
    for event in decode(&bytes) {
        check_event(&event);
        if let Event::Report(report) = event {
            let again = encode_report(&report);
            assert_eq!(
                decode(&again),
                [Event::Report(report)],
                "{:?}",
                String::from_utf8_lossy(&again)
            );
        }
    }
}

/// kitty's code for a key it reports with no character, where the key
/// has one (`functional_key`'s table, read backwards).
fn kitty_functional(key: KeyCode, keypad: bool) -> Option<u32> {
    use MediaKeyCode as M;
    use ModifierKeyCode as K;
    if keypad {
        return Some(match key {
            KeyCode::Char(c @ '0'..='9') => 57399 + c.to_digit(10)?,
            KeyCode::Char('.') => 57409,
            KeyCode::Char('/') => 57410,
            KeyCode::Char('*') => 57411,
            KeyCode::Char('-') => 57412,
            KeyCode::Char('+') => 57413,
            KeyCode::Enter => 57414,
            KeyCode::Char('=') => 57415,
            KeyCode::Char(',') => 57416,
            _ => return kitty_functional(key, false),
        });
    }
    Some(match key {
        KeyCode::Left => 57417,
        KeyCode::Right => 57418,
        KeyCode::Up => 57419,
        KeyCode::Down => 57420,
        KeyCode::PageUp => 57421,
        KeyCode::PageDown => 57422,
        KeyCode::Home => 57423,
        KeyCode::End => 57424,
        KeyCode::Insert => 57425,
        KeyCode::Delete => 57426,
        KeyCode::KeypadBegin => 57427,
        KeyCode::CapsLock => 57358,
        KeyCode::ScrollLock => 57359,
        KeyCode::NumLock => 57360,
        KeyCode::PrintScreen => 57361,
        KeyCode::Pause => 57362,
        KeyCode::Menu => 57363,
        KeyCode::F(n @ 13..=35) => 57376 + u32::from(n - 13),
        KeyCode::Media(m) => {
            let all = [
                M::Play,
                M::Pause,
                M::PlayPause,
                M::Reverse,
                M::Stop,
                M::FastForward,
                M::Rewind,
                M::TrackNext,
                M::TrackPrevious,
                M::Record,
                M::LowerVolume,
                M::RaiseVolume,
                M::MuteVolume,
            ];
            57428 + u32::try_from(all.iter().position(|&x| x == m)?).ok()?
        }
        KeyCode::Modifier(m) => {
            let all = [
                K::LeftShift,
                K::LeftControl,
                K::LeftAlt,
                K::LeftSuper,
                K::LeftHyper,
                K::LeftMeta,
                K::RightShift,
                K::RightControl,
                K::RightAlt,
                K::RightSuper,
                K::RightHyper,
                K::RightMeta,
                K::IsoLevel3Shift,
                K::IsoLevel5Shift,
            ];
            57441 + u32::try_from(all.iter().position(|&x| x == m)?).ok()?
        }
        KeyCode::Null => 0,
        KeyCode::Tab | KeyCode::BackTab => 9,
        KeyCode::Enter => 13,
        KeyCode::Esc => 27,
        KeyCode::Backspace => 127,
        KeyCode::Char(c) => u32::from(c),
        _ => return None,
    })
}

/// kitty's modifier value for `modifiers` and the lock keys in `state`.
fn kitty_modifiers(modifiers: KeyModifiers, state: KeyEventState) -> u32 {
    let mut bits = 0;
    for (modifier, bit) in [
        (KeyModifiers::SHIFT, 1),
        (KeyModifiers::ALT, 2),
        (KeyModifiers::CONTROL, 4),
        (KeyModifiers::SUPER, 8),
        (KeyModifiers::HYPER, 16),
        (KeyModifiers::META, 32),
    ] {
        if modifiers.contains(modifier) {
            bits |= bit;
        }
    }
    if state.contains(KeyEventState::CAPS_LOCK) {
        bits |= 64;
    }
    if state.contains(KeyEventState::NUM_LOCK) {
        bits |= 128;
    }
    1 + bits
}

/// A key event decoded from kitty's `CSI … u`, written again as kitty
/// sends it with every flag: `key:shifted:base ; mods:kind ; text`.
fn encode_kitty(key: &KeyEvent) -> Option<Vec<u8>> {
    let code = kitty_functional(key.key, key.state.contains(KeyEventState::KEYPAD))?;
    let mut out = format!("\x1B[{code}");
    if key.shifted.is_some() || key.base_layout.is_some() {
        out.push(':');
        if let Some(c) = key.shifted {
            out.push_str(&u32::from(c).to_string());
        }
    }
    if let Some(base) = key.base_layout {
        out.push(':');
        out.push_str(&kitty_functional(base, false)?.to_string());
    }
    let kind = match key.kind {
        KeyEventKind::Press => 1,
        KeyEventKind::Repeat => 2,
        KeyEventKind::Release => 3,
        other => panic!("no encoding for {other:?}"),
    };
    // The kind always, so the modifiers read as kitty's whatever the
    // decoder's protocol setting.
    out.push_str(&format!(
        ";{}:{kind}",
        kitty_modifiers(key.modifiers, key.state)
    ));
    if let Some(text) = &key.text {
        let codes: Vec<String> = text.chars().map(|c| u32::from(c).to_string()).collect();
        out.push(';');
        out.push_str(&codes.join(":"));
    }
    out.push('u');
    Some(out.into_bytes())
}

/// What every key event's chord satisfies: it is a binding
/// `KeyChord::new` leaves as it is, and the kind, encoding and base-layout
/// key, which `KeyEvent::chord`'s docs leave out, do not change it.
fn check_chord(key: &KeyEvent) {
    let chord = key.chord();
    assert_eq!(KeyChord::new(chord.key, chord.modifiers), chord, "{key:?}");
    for kind in [
        KeyEventKind::Press,
        KeyEventKind::Repeat,
        KeyEventKind::Release,
    ] {
        assert_eq!(key.clone().with_kind(kind).chord(), chord, "{key:?}");
    }
    for encoding in [
        KeyEncoding::Legacy,
        KeyEncoding::Xterm,
        KeyEncoding::Kitty,
        KeyEncoding::Windows,
    ] {
        assert_eq!(
            key.clone().with_encoding(encoding).chord(),
            chord,
            "{key:?}"
        );
    }
    assert_eq!(key.clone().with_base_layout(None).chord(), chord, "{key:?}");
}

/// The US layout's keys that type a character: each key's character, and
/// what Shift makes it.
const US_KEYS: &[(char, char)] = &[
    ('a', 'A'),
    ('m', 'M'),
    ('z', 'Z'),
    ('1', '!'),
    ('2', '@'),
    ('6', '^'),
    ('0', ')'),
    ('-', '_'),
    ('=', '+'),
    ('[', '{'),
    (';', ':'),
    ('\'', '"'),
    (',', '<'),
    ('/', '?'),
    ('`', '~'),
    ('\\', '|'),
];

/// One keypress on a US layout, sent in each encoding a terminal has for
/// it, gives one chord: kitty with flags 1 and 4 (the key and its shifted
/// character), xterm's modifyOtherKeys (the character typed), and the
/// legacy bytes where they carry the modifiers (Alt as `ESC`, Shift in the
/// character; Ctrl only alone with a letter, and not with `i` or `m`,
/// whose control codes are Tab and Enter, as `chord`'s docs say).
fn check_keypress(key: char, shifted: char, modifiers: KeyModifiers) {
    let shift = modifiers.contains(KeyModifiers::SHIFT);
    let typed = if shift { shifted } else { key };
    // Shift, Alt and Ctrl have the same bits in kitty's and xterm's values.
    let value = kitty_modifiers(modifiers, KeyEventState::NONE);
    let shifted_field = if shift {
        format!(":{}", u32::from(shifted))
    } else {
        String::new()
    };
    let kitty = format!("\x1B[{}{shifted_field};{value}u", u32::from(key));
    let xterm = format!("\x1B[27;{value};{}~", u32::from(typed));
    let mut forms = vec![kitty.into_bytes(), xterm.into_bytes()];
    let ctrl = modifiers.contains(KeyModifiers::CONTROL);
    let alt = modifiers.contains(KeyModifiers::ALT);
    let mut legacy = Vec::new();
    if alt {
        legacy.push(0x1B);
    }
    if !ctrl {
        legacy.extend_from_slice(typed.encode_utf8(&mut [0; 4]).as_bytes());
        forms.push(legacy);
    } else if !shift && key.is_ascii_lowercase() && !matches!(key, 'i' | 'm') {
        legacy.push(key as u8 - b'a' + 1);
        forms.push(legacy);
    }
    let chords: Vec<Vec<KeyChord>> = forms
        .iter()
        .map(|bytes| {
            decode(bytes)
                .iter()
                .map(|event| match event {
                    Event::Key(key) => key.chord(),
                    other => panic!("{:?} read as {other:?}", String::from_utf8_lossy(bytes)),
                })
                .collect()
        })
        .collect();
    for (bytes, got) in forms.iter().zip(&chords) {
        assert_eq!(
            got,
            &chords[0],
            "{key:?} with {modifiers:?}: {:?} against {:?}",
            String::from_utf8_lossy(bytes),
            String::from_utf8_lossy(&forms[0])
        );
    }
}

/// Keys, three ways:
///
/// - any bytes read under kitty's protocol: every key event's chord is a
///   fixed point of `KeyChord::new` and ignores what its docs say it
///   ignores (`check_chord`), and every key decoded from kitty's `CSI … u`,
///   written again with every kitty flag, reads back as the same event;
/// - one keypress drawn from the fuzzer's bytes gives the same chord in
///   kitty's, xterm's and the legacy encodings (`check_keypress`).
pub fn keys(data: &[u8]) {
    let [mode, a, b, rest @ ..] = data else {
        return;
    };
    let (key, shifted) = US_KEYS[usize::from(*a) % US_KEYS.len()];
    let modifiers = KeyModifiers::from_bits_truncate(*b)
        & (KeyModifiers::SHIFT | KeyModifiers::ALT | KeyModifiers::CONTROL);
    check_keypress(key, shifted, modifiers);

    let mut decoder = new_decoder(mode & 1 == 1);
    decoder.feed(rest);
    let mut events = Vec::new();
    while let Some(event) = decoder.next_event() {
        events.push(event);
    }
    while let Some(event) = decoder.flush_event() {
        events.push(event);
    }
    for event in events {
        let Event::Key(key) = event else {
            continue;
        };
        check_chord(&key);
        if key.encoding != KeyEncoding::Kitty {
            continue;
        }
        let Some(bytes) = encode_kitty(&key) else {
            panic!("no kitty encoding for {key:?}");
        };
        assert_eq!(
            decode(&bytes),
            [Event::Key(key)],
            "{:?}",
            String::from_utf8_lossy(&bytes)
        );
    }
}
