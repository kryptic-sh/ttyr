use super::Decoder;
use crate::event::{
    ColorScheme,
    ColorSlot,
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
    MouseButton,
    MouseEvent,
    MouseEventKind,
    Report,
    TerminalColor,
};

const NONE: KeyModifiers = KeyModifiers::NONE;
const SHIFT: KeyModifiers = KeyModifiers::SHIFT;
const CTRL: KeyModifiers = KeyModifiers::CONTROL;
const ALT: KeyModifiers = KeyModifiers::ALT;

/// Every event in `bytes`, fed at once, taking them as all there is.
fn decode(bytes: &[u8]) -> Vec<Event> {
    let mut decoder = Decoder::new();
    decoder.feed(bytes);
    drain(&mut decoder)
}

/// Every event the decoder has, then everything it holds, flushed.
fn drain(decoder: &mut Decoder) -> Vec<Event> {
    let mut events = Vec::new();
    while let Some(event) = decoder.next_event() {
        events.push(event);
    }
    while let Some(event) = decoder.flush_event() {
        events.push(event);
    }
    events
}

/// Every event in `pieces`, fed in turn as reads, then flushed.
fn decode_pieces<'a>(pieces: impl IntoIterator<Item = &'a [u8]>) -> Vec<Event> {
    let mut decoder = Decoder::new();
    let mut events = Vec::new();
    for piece in pieces {
        decoder.feed(piece);
        while let Some(event) = decoder.next_event() {
            events.push(event);
        }
    }
    events.extend(drain(&mut decoder));
    events
}

/// The one event in `bytes`.
fn one(bytes: &[u8]) -> Event {
    match decode(bytes).as_slice() {
        [event] => event.clone(),
        events => panic!("{bytes:?}: {events:?}"),
    }
}

/// The one key event in `bytes`.
fn key(bytes: &[u8]) -> KeyEvent {
    match one(bytes) {
        Event::Key(key) => key,
        event => panic!("{bytes:?}: {event:?}"),
    }
}

/// The one key event in `bytes`, decoded with the kitty protocol on.
fn kitty_on(bytes: &[u8]) -> KeyEvent {
    let mut decoder = Decoder::new();
    decoder.set_kitty_keyboard(true);
    decoder.feed(bytes);
    match drain(&mut decoder).as_slice() {
        [Event::Key(key)] => key.clone(),
        events => panic!("{bytes:?}: {events:?}"),
    }
}

fn legacy(key: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent::new(key, modifiers).with_encoding(KeyEncoding::Legacy)
}

fn kitty(key: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent::new(key, modifiers)
}

fn report(bytes: &[u8]) -> Report {
    match one(bytes) {
        Event::Report(report) => report,
        event => panic!("{bytes:?}: {event:?}"),
    }
}

// ── Legacy ──────────────────────────────────────────────────────────────────

#[test]
fn legacy_bytes() {
    let c = KeyCode::Char;
    for (bytes, expected) in [
        (&b"a"[..], legacy(c('a'), NONE)),
        (b"1", legacy(c('1'), NONE)),
        (b"!", legacy(c('!'), NONE)),
        (b"A", legacy(c('a'), SHIFT).with_shifted(Some('A'))),
        ("é".as_bytes(), legacy(c('é'), NONE)),
        (
            "É".as_bytes(),
            legacy(c('é'), SHIFT).with_shifted(Some('É')),
        ),
        ("😀".as_bytes(), legacy(c('😀'), NONE)),
        (b"\r", legacy(KeyCode::Enter, NONE)),
        (b"\t", legacy(KeyCode::Tab, NONE)),
        (b"\x7F", legacy(KeyCode::Backspace, NONE)),
        (b"\x00", legacy(c(' '), CTRL)),
        (b"\x01", legacy(c('a'), CTRL)),
        (b"\x08", legacy(c('h'), CTRL)),
        (b"\n", legacy(c('j'), CTRL)),
        (b"\x1A", legacy(c('z'), CTRL)),
        (b"\x1C", legacy(c('4'), CTRL)),
        (b"\x1F", legacy(c('7'), CTRL)),
        (b"\x1B", legacy(KeyCode::Esc, NONE)),
        (b"\x1Ba", legacy(c('a'), ALT)),
        (
            b"\x1BA",
            legacy(c('a'), ALT | SHIFT).with_shifted(Some('A')),
        ),
        (b"\x1B\x01", legacy(c('a'), ALT | CTRL)),
        (b"\x1B\x7F", legacy(KeyCode::Backspace, ALT)),
        (b"\x1B[", legacy(c('['), ALT)),
        (
            b"\x1BO",
            legacy(c('o'), ALT | SHIFT).with_shifted(Some('O')),
        ),
        (b"\x1B]", legacy(c(']'), ALT)),
        (
            b"\x1BP",
            legacy(c('p'), ALT | SHIFT).with_shifted(Some('P')),
        ),
    ] {
        assert_eq!(key(bytes), expected, "{bytes:?}");
    }
}

#[test]
fn keypad_begin_is_on_the_keypad_in_every_form() {
    // kitty sends it as `CSI E` (its key_encoding.c), the spec's table as
    // `CSI 57427 u`, and xterm and rxvt as SS3 or CSI `E`.
    for bytes in [
        &b"\x1B[E"[..],
        b"\x1B[1;5E",
        b"\x1B[1;1:3E",
        b"\x1BOE",
        b"\x1B[57427u",
    ] {
        let event = key(bytes);
        assert_eq!(event.key, KeyCode::KeypadBegin, "{bytes:?}");
        assert!(event.state.contains(KeyEventState::KEYPAD), "{bytes:?}");
    }
}

#[test]
fn legacy_cursor_and_function_keys() {
    let ctrl_shift = CTRL | SHIFT;
    for (bytes, expected) in [
        (&b"\x1B[A"[..], legacy(KeyCode::Up, NONE)),
        (b"\x1B[D", legacy(KeyCode::Left, NONE)),
        (b"\x1B[H", legacy(KeyCode::Home, NONE)),
        (b"\x1B[F", legacy(KeyCode::End, NONE)),
        (
            b"\x1B[E",
            legacy(KeyCode::KeypadBegin, NONE).with_state(KeyEventState::KEYPAD),
        ),
        (b"\x1B[1;5A", legacy(KeyCode::Up, CTRL)),
        (b"\x1B[1;2P", legacy(KeyCode::F(1), SHIFT)),
        (b"\x1B[Z", legacy(KeyCode::BackTab, SHIFT)),
        (b"\x1B[2~", legacy(KeyCode::Insert, NONE)),
        (b"\x1B[3;5~", legacy(KeyCode::Delete, CTRL)),
        (b"\x1B[5~", legacy(KeyCode::PageUp, NONE)),
        (b"\x1B[6~", legacy(KeyCode::PageDown, NONE)),
        (b"\x1B[1~", legacy(KeyCode::Home, NONE)),
        (b"\x1B[4~", legacy(KeyCode::End, NONE)),
        (b"\x1B[15;2~", legacy(KeyCode::F(5), SHIFT)),
        (b"\x1B[24~", legacy(KeyCode::F(12), NONE)),
        (b"\x1B[34~", legacy(KeyCode::F(20), NONE)),
        (b"\x1BOA", legacy(KeyCode::Up, NONE)),
        (b"\x1BOP", legacy(KeyCode::F(1), NONE)),
        (b"\x1BOS", legacy(KeyCode::F(4), NONE)),
        (b"\x1BO5P", legacy(KeyCode::F(1), CTRL)),
        // The keypad in application mode.
        (
            b"\x1BOp",
            legacy(KeyCode::Char('0'), NONE).with_state(KeyEventState::KEYPAD),
        ),
        (
            b"\x1BOy",
            legacy(KeyCode::Char('9'), NONE).with_state(KeyEventState::KEYPAD),
        ),
        (
            b"\x1BOM",
            legacy(KeyCode::Enter, NONE).with_state(KeyEventState::KEYPAD),
        ),
        (
            b"\x1BOk",
            legacy(KeyCode::Char('+'), NONE).with_state(KeyEventState::KEYPAD),
        ),
        // The Linux console's F1 to F5.
        (b"\x1B[[A", legacy(KeyCode::F(1), NONE)),
        (b"\x1B[[E", legacy(KeyCode::F(5), NONE)),
        // rxvt: Ctrl+arrows, Shift+arrows, Ctrl and Ctrl+Shift editing keys.
        (b"\x1BOa", legacy(KeyCode::Up, CTRL)),
        (b"\x1B[d", legacy(KeyCode::Left, SHIFT)),
        (b"\x1B[2^", legacy(KeyCode::Insert, CTRL)),
        (b"\x1B[3@", legacy(KeyCode::Delete, ctrl_shift)),
        (b"\x1B[2$", legacy(KeyCode::Insert, SHIFT)),
        // Alt with any of them.
        (b"\x1B\x1B[A", legacy(KeyCode::Up, ALT)),
        (b"\x1B\x1BOP", legacy(KeyCode::F(1), ALT)),
    ] {
        assert_eq!(key(bytes), expected, "{bytes:?}");
    }
}

/// `ESC O` with more digits than a modifier value has is Alt+O and typing,
/// in one read or in pieces: where it is given up does not depend on how
/// much has arrived. (Found by the `chunking` fuzz target: the digits so
/// far were given up whole, `ESC O 1 0 9` then `2` apart from
/// `ESC O 1 0 9 2`.)
#[test]
fn ss3_with_too_many_digits_is_alt_o_in_any_pieces() {
    let alt_o = Event::Key(legacy(KeyCode::Char('o'), SHIFT | ALT).with_shifted(Some('O')));
    let digit = |c| Event::Key(legacy(KeyCode::Char(c), NONE));
    let expected = [
        alt_o,
        digit('1'),
        digit('0'),
        digit('9'),
        digit('2'),
        Event::Key(legacy(KeyCode::Char('a'), SHIFT).with_shifted(Some('A'))),
    ];
    assert_eq!(decode(b"\x1BO1092A"), expected);
    for cut in 1..7 {
        let pieces = [&b"\x1BO1092A"[..cut], &b"\x1BO1092A"[cut..]];
        assert_eq!(decode_pieces(pieces), expected, "cut at {cut}");
    }
    // Three digits are still a modifier value: kitty's reach 256.
    assert_eq!(
        key(b"\x1BO129A"),
        legacy(KeyCode::Up, NONE).with_state(KeyEventState::NUM_LOCK)
    );
}

#[test]
fn modifier_bit_8_is_meta_as_xterm_sends_it() {
    let meta = KeyModifiers::META;
    assert_eq!(key(b"\x1B[1;9A"), legacy(KeyCode::Up, meta));
    assert_eq!(key(b"\x1B[3;13~"), legacy(KeyCode::Delete, meta | CTRL));
    assert_eq!(key(b"\x1BO9P"), legacy(KeyCode::F(1), meta));
    // formatOtherKeys: xterm's CSI u.
    assert_eq!(key(b"\x1B[97;9u").modifiers, meta);
}

#[test]
fn modifier_bit_8_is_super_under_the_kitty_protocol() {
    let sup = KeyModifiers::SUPER;
    assert_eq!(kitty_on(b"\x1B[1;9A"), legacy(KeyCode::Up, sup));
    assert_eq!(kitty_on(b"\x1B[3;13~"), legacy(KeyCode::Delete, sup | CTRL));
    assert_eq!(kitty_on(b"\x1BO9P"), legacy(KeyCode::F(1), sup));
    assert_eq!(kitty_on(b"\x1B[97;9u").modifiers, sup);
    // Only kitty sends a kind, or a bit above xterm's, so those are kitty's
    // even with the protocol not known to be on.
    assert_eq!(
        key(b"\x1B[1;9:1A"),
        legacy(KeyCode::Up, sup).with_kind(KeyEventKind::Press)
    );
    assert_eq!(key(b"\x1B[1;25A").modifiers, sup | KeyModifiers::HYPER);
}

#[test]
fn keyboard_flags_answer_says_whether_the_kitty_protocol_is_on() {
    let mut decoder = Decoder::new();
    decoder.feed(b"\x1B[?1u\x1B[1;9A\x1B[?0u\x1B[1;9A");
    let mods: Vec<_> = drain(&mut decoder)
        .into_iter()
        .filter_map(|event| match event {
            Event::Key(key) => Some(key.modifiers),
            _ => None,
        })
        .collect();
    assert_eq!(mods, [KeyModifiers::SUPER, KeyModifiers::META]);
}

// ── tmxr's crossterm fork, each fix ─────────────────────────────────────────

#[test]
fn fork_esc_esc_is_alt_esc() {
    // 05e475c: ESC ESC at the end of the input is Alt+Esc.
    let mut decoder = Decoder::new();
    decoder.feed(b"\x1B\x1B");
    assert_eq!(decoder.next_event(), None);
    assert_eq!(drain(&mut decoder), [Event::Key(legacy(KeyCode::Esc, ALT))]);
    assert!(!decoder.has_pending());
}

#[test]
fn fork_unknown_private_csi_does_not_swallow_input() {
    // 1e98694 (crossterm#1106): a finished report ttyr does not know is
    // passed on, and what follows it is read.
    assert_eq!(
        decode(b"\x1B[?1;2;3zab"),
        [
            Event::Unknown(b"\x1B[?1;2;3z".to_vec()),
            Event::Key(legacy(KeyCode::Char('a'), NONE)),
            Event::Key(legacy(KeyCode::Char('b'), NONE)),
        ]
    );
}

#[test]
fn fork_color_scheme() {
    // ef87b58.
    assert_eq!(
        report(b"\x1B[?997;1n"),
        Report::ColorScheme(ColorScheme::Dark)
    );
    assert_eq!(
        report(b"\x1B[?997;2n"),
        Report::ColorScheme(ColorScheme::Light)
    );
    assert_eq!(
        one(b"\x1B[?997;3n"),
        Event::Unknown(b"\x1B[?997;3n".to_vec())
    );
}

#[test]
fn fork_osc_terminal_color() {
    // 6957a38, its cases.
    let color = |slot, rgb| Report::TerminalColor(TerminalColor { slot, rgb });
    assert_eq!(
        report(b"\x1B]11;rgb:1e1e/1e1e/2e2e\x1B\\"),
        color(ColorSlot::Background, (0x1e1e, 0x1e1e, 0x2e2e))
    );
    assert_eq!(
        report(b"\x1B]10;rgb:ff/80/00\x07"),
        color(ColorSlot::Foreground, (0xffff, 0x8080, 0))
    );
    assert_eq!(
        report(b"\x1B]12;rgb:f/0/0\x07"),
        color(ColorSlot::Cursor, (0xffff, 0, 0))
    );
    assert_eq!(
        report(b"\x1B]4;1;rgb:cdcd/0000/0000\x1B\\"),
        color(ColorSlot::Palette(1), (0xcdcd, 0, 0))
    );
    // Every part of an answer waits for the rest, flushed or not.
    let answer = b"\x1B]4;255;rgb:cdcd/0000/0000\x1B\\";
    for end in 3..answer.len() {
        let mut decoder = Decoder::new();
        decoder.feed(&answer[..end]);
        assert_eq!(decoder.flush_event(), None, "{end}");
        decoder.feed(&answer[end..]);
        assert_eq!(
            decoder.next_event(),
            Some(Event::Report(color(
                ColorSlot::Palette(255),
                (0xcdcd, 0, 0)
            ))),
            "{end}"
        );
    }
    // Not colour answers: passed on whole.
    for bytes in [
        &b"\x1B]52;c;aGk=\x07"[..],
        b"\x1B]11;black\x07",
        b"\x1B]11;rgb:1/2/3/4\x07",
        b"\x1B]4;256;rgb:0/0/0\x07",
    ] {
        assert_eq!(one(bytes), Event::Unknown(bytes.to_vec()), "{bytes:?}");
    }
}

#[test]
fn fork_esc_bracket_is_alt_bracket() {
    let alt_bracket = Event::Key(legacy(KeyCode::Char(']'), ALT));
    assert_eq!(decode(b"\x1B]"), std::slice::from_ref(&alt_bracket));
    let mut decoder = Decoder::new();
    decoder.feed(b"\x1B]");
    assert_eq!(decoder.next_event(), None);
    // Unlike the fork, keys after it are kept.
    assert_eq!(
        decode(b"\x1B]a"),
        [
            alt_bracket.clone(),
            Event::Key(legacy(KeyCode::Char('a'), NONE))
        ]
    );
    assert_eq!(
        decode(b"\x1B]1x"),
        [
            alt_bracket,
            Event::Key(legacy(KeyCode::Char('1'), NONE)),
            Event::Key(legacy(KeyCode::Char('x'), NONE)),
        ]
    );
}

#[test]
fn fork_burst_longer_than_a_read_arrives_whole() {
    // 08697c0, 03b39a0: at the decoder, a burst in any number of reads is
    // every event once, handed back as each read arrives.
    let burst = b"\x1B[1;5A".repeat(2000);
    let mut decoder = Decoder::new();
    let mut events = 0;
    for chunk in burst.chunks(1024) {
        decoder.feed(chunk);
        while let Some(event) = decoder.next_event() {
            assert_eq!(event, Event::Key(legacy(KeyCode::Up, CTRL)));
            events += 1;
        }
    }
    assert_eq!(events, 2000);
    assert!(!decoder.has_pending());
}

// ── kitty keyboard protocol ─────────────────────────────────────────────────
// Sequences from the spec (sw.kovidgoyal.net/kitty/keyboard-protocol), by
// section.

#[test]
fn kitty_disambiguate_escape_codes() {
    // "Disambiguate escape codes": Esc, and Ctrl+[ apart from it.
    assert_eq!(key(b"\x1B[27u"), kitty(KeyCode::Esc, NONE));
    assert_eq!(key(b"\x1B[91;5u"), kitty(KeyCode::Char('['), CTRL));
    assert_eq!(key(b"\x1B[105;5u"), kitty(KeyCode::Char('i'), CTRL));
    assert_eq!(key(b"\x1B[97;3u"), kitty(KeyCode::Char('a'), ALT));
    assert_eq!(key(b"\x1B[97;4u"), kitty(KeyCode::Char('a'), ALT | SHIFT));
}

#[test]
fn kitty_modifiers_and_lock_keys() {
    // "Modifiers": the lock keys go to the state, never the modifiers, so a
    // keymap's `modifiers == CONTROL` holds with Caps Lock on.
    let event = key(b"\x1B[97;69u");
    assert_eq!(event.modifiers, CTRL);
    assert_eq!(event.state, KeyEventState::CAPS_LOCK);
    let event = key(b"\x1B[97;133u");
    assert_eq!(event.modifiers, CTRL);
    assert_eq!(event.state, KeyEventState::NUM_LOCK);
    let all = KeyModifiers::all() - KeyModifiers::NONE;
    let event = key(b"\x1B[97;256u");
    assert_eq!(event.modifiers, all);
    assert_eq!(
        event.state,
        KeyEventState::CAPS_LOCK | KeyEventState::NUM_LOCK
    );
    let event = kitty_on(b"\x1B[97;9u");
    assert_eq!(event.modifiers, KeyModifiers::SUPER);
    let event = key(b"\x1B[97;17u");
    assert_eq!(event.modifiers, KeyModifiers::HYPER);
    let event = key(b"\x1B[97;33u");
    assert_eq!(event.modifiers, KeyModifiers::META);
}

#[test]
fn kitty_event_types() {
    // "Event types": `mods:kind`, the modifiers' default 1 when only the
    // kind is wanted.
    assert_eq!(key(b"\x1B[97;1:1u").kind, KeyEventKind::Press);
    assert_eq!(key(b"\x1B[97;1:2u").kind, KeyEventKind::Repeat);
    assert_eq!(key(b"\x1B[97;1:3u").kind, KeyEventKind::Release);
    assert_eq!(
        key(b"\x1B[97;:3u"),
        kitty(KeyCode::Char('a'), NONE).with_kind(KeyEventKind::Release)
    );
    // Legacy-form keys carry the kind too.
    assert_eq!(
        key(b"\x1B[1;1:3A"),
        legacy(KeyCode::Up, NONE).with_kind(KeyEventKind::Release)
    );
    assert_eq!(
        key(b"\x1B[3;5:2~"),
        legacy(KeyCode::Delete, CTRL).with_kind(KeyEventKind::Repeat)
    );
    // A kind the protocol does not define is not guessed at.
    assert_eq!(
        one(b"\x1B[97;1:4u"),
        Event::Unknown(b"\x1B[97;1:4u".to_vec())
    );
}

#[test]
fn kitty_alternate_keys() {
    // "Report alternate keys": `key:shifted:base`, either part empty.
    let shift_a = key(b"\x1B[97:65;2u");
    assert_eq!(
        shift_a,
        kitty(KeyCode::Char('a'), SHIFT).with_shifted(Some('A'))
    );
    // Ctrl+С on a Cyrillic layout, the base layout's key c.
    let cyrillic = key(b"\x1B[1089::99;5u");
    assert_eq!(
        cyrillic,
        kitty(KeyCode::Char('с'), CTRL).with_base_layout(Some(KeyCode::Char('c')))
    );
    // The tmxr e2e harness's Ctrl+Shift+h.
    let event = key(b"\x1B[104:72;6u");
    assert_eq!(
        event,
        kitty(KeyCode::Char('h'), CTRL | SHIFT).with_shifted(Some('H'))
    );
    assert_eq!(event.logical_char(), Some('H'));
    assert_eq!(event.logical_modifiers(), CTRL);
    // Ctrl+Shift+é: the shifted key reported, not folded.
    let event = key("\x1B[233:201;6u".as_bytes());
    assert_eq!(event.key, KeyCode::Char('é'));
    assert_eq!(event.logical_char(), Some('É'));
}

#[test]
fn kitty_associated_text() {
    // "Report associated text": the text's code points, `:`-separated.
    let event = key(b"\x1B[97;2;65u");
    assert_eq!(
        event,
        kitty(KeyCode::Char('a'), SHIFT).with_text(Some("A".into()))
    );
    let event = key(b"\x1B[97;;97u");
    assert_eq!(event.text.as_deref(), Some("a"));
    let event = key(b"\x1B[0;;104:105u");
    assert_eq!(
        event,
        kitty(KeyCode::Null, NONE).with_text(Some("hi".into()))
    );
    // An empty text parameter, or an empty value in it, is no text.
    for bytes in [&b"\x1B[97;1;u"[..], b"\x1B[97;;u", b"\x1B[97;;:u"] {
        assert_eq!(key(bytes), kitty(KeyCode::Char('a'), NONE), "{bytes:?}");
    }
    assert_eq!(key(b"\x1B[97;;97:u").text.as_deref(), Some("a"));
}

#[test]
fn the_same_keypress_is_one_chord_from_every_encoding() {
    use std::collections::HashMap;
    let chord = |key, modifiers| KeyChord::new(key, modifiers);
    let shift_a = chord(KeyCode::Char('A'), NONE);
    let caps_a = shift_a;
    let ctrl_shift_h = chord(KeyCode::Char('H'), CTRL);
    let ctrl_up = chord(KeyCode::Up, CTRL);
    let bang = chord(KeyCode::Char('!'), NONE);
    let ctrl_bang = chord(KeyCode::Char('!'), CTRL);
    let keymap = HashMap::from([
        (shift_a, "shift a"),
        (ctrl_shift_h, "ctrl shift h"),
        (ctrl_up, "ctrl up"),
        (bang, "bang"),
        (ctrl_bang, "ctrl bang"),
    ]);
    for (expected, forms) in [
        (
            shift_a,
            &[
                &b"A"[..],
                b"\x1B[27;2;65~",
                b"\x1B[97;2u",
                // Flags 4 and 16, with Num Lock in the state.
                b"\x1B[97:65;130;65u",
                b"\x1B[65;30;65;1;48;1_",
            ][..],
        ),
        (
            caps_a,
            &[
                b"\x1B[97;65u",
                b"\x1B[97:65;65;65u",
                b"\x1B[65;30;65;1;128;1_",
            ],
        ),
        (
            ctrl_shift_h,
            &[
                b"\x1B[27;6;72~",
                b"\x1B[104;6u",
                b"\x1B[104:72;6u",
                b"\x1B[72;35;8;1;24;1_",
            ],
        ),
        (
            ctrl_up,
            &[
                b"\x1B[1;5A",
                b"\x1B[1;5:1A",
                b"\x1B[1;69A",
                b"\x1B[38;72;0;1;8;1_",
            ],
        ),
        (
            bang,
            &[
                b"!",
                b"\x1B[27;2;33~",
                // Flag 4, and flags 4 and 8 with the text.
                b"\x1B[49:33;2u",
                b"\x1B[49:33;2;33u",
                b"\x1B[49;2;33;1;16;1_",
            ],
        ),
        (ctrl_bang, &[b"\x1B[27;6;33~", b"\x1B[49:33;6u"]),
        // Shift with Caps Lock on types `a`.
        (
            chord(KeyCode::Char('a'), NONE),
            &[
                b"a",
                b"\x1B[97;66u",
                b"\x1B[97;66;97u",
                b"\x1B[65;30;97;1;144;1_",
            ],
        ),
    ] {
        for &bytes in forms {
            let event = key(bytes);
            assert_eq!(event.chord(), expected, "{bytes:?}: {event:?}");
            assert_eq!(
                keymap.get(&event.chord()),
                keymap.get(&expected),
                "{bytes:?}"
            );
        }
    }
    // Ctrl+Shift+h as the decoder reads it, with the shifted key reported.
    let event = KeyEvent::new(KeyCode::Char('h'), CTRL | SHIFT).with_shifted(Some('H'));
    assert_eq!(event.chord(), ctrl_shift_h);
    assert_eq!(event.chord().key, KeyCode::Char('H'));
    assert_eq!(event.chord().modifiers, CTRL);
}

#[test]
fn a_binding_and_the_event_it_means_are_one_chord() {
    // KeyChord::new on a binding as a keymap writes it, and chord() on the
    // event a terminal sends for it.
    for (written, bytes) in [
        (KeyChord::new(KeyCode::Char('Q'), NONE), &b"\x1B[113;2u"[..]),
        (KeyChord::new(KeyCode::Char('Q'), SHIFT), b"\x1B[113;2u"),
        (KeyChord::new(KeyCode::Char('q'), SHIFT), b"Q"),
        (
            KeyChord::new(KeyCode::Char('h'), CTRL | SHIFT),
            b"\x1B[104;6u",
        ),
        (KeyChord::new(KeyCode::Char('H'), CTRL), b"\x1B[104:72;6u"),
        (KeyChord::new(KeyCode::Char('1'), SHIFT), b"\x1B[49;2u"),
        (KeyChord::new(KeyCode::Char('!'), NONE), b"\x1B[49:33;2u"),
        (KeyChord::new(KeyCode::Char('A'), NONE), b"\x1B[97;65u"),
        (KeyChord::new(KeyCode::Char('a'), NONE), b"\x1B[97;66;97u"),
        (KeyChord::new(KeyCode::Char('a'), CTRL), b"\x1B[97;69u"),
        (KeyChord::new(KeyCode::Up, CTRL), b"\x1B[1;5A"),
        // Shift+ß typing ẞ, whose lower case upper-cases to "SS".
        (
            KeyChord::new(KeyCode::Char('ẞ'), NONE),
            "\x1B[223:7838;2u".as_bytes(),
        ),
        (KeyChord::new(KeyCode::Char('ẞ'), NONE), "ẞ".as_bytes()),
    ] {
        assert_eq!(key(bytes).chord(), written, "{bytes:?}");
    }
}

#[test]
fn chords_some_encodings_cannot_carry() {
    // The forms `KeyEvent::chord`'s doc lists, so that it stays true.
    let chord = |bytes: &[u8]| {
        let chord = key(bytes).chord();
        (chord.key, chord.modifiers)
    };
    // Ctrl+Shift+1: the shifted key only where it is reported.
    assert_eq!(chord(b"\x1B[49;6u"), (KeyCode::Char('1'), CTRL | SHIFT));
    assert_eq!(
        chord(b"\x1B[49;2;0;1;24;1_"),
        (KeyCode::Char('1'), CTRL | SHIFT)
    );
    assert_eq!(chord(b"\x1B[49:33;6u"), (KeyCode::Char('!'), CTRL));
    // Ctrl+Shift+a: a legacy control code has no Shift.
    assert_eq!(chord(b"\x01"), (KeyCode::Char('a'), CTRL));
    assert_eq!(chord(b"\x1B[97;6u"), (KeyCode::Char('A'), CTRL));
    // Alt+a with Caps Lock: legacy `ESC A` reads as Shift.
    assert_eq!(chord(b"\x1BA"), (KeyCode::Char('A'), ALT));
    assert_eq!(chord(b"\x1B[97;67u"), (KeyCode::Char('a'), ALT));
}

#[test]
fn a_press_repeat_and_release_are_one_chord() {
    let chords: Vec<_> = [&b"\x1B[97;3:1u"[..], b"\x1B[97;3:2u", b"\x1B[97;3:3u"]
        .iter()
        .map(|bytes| key(bytes).chord())
        .collect();
    assert_eq!(chords, [KeyChord::new(KeyCode::Char('a'), ALT); 3]);
}

#[test]
fn a_chord_is_written_either_way() {
    for (key, modifiers) in [
        (KeyCode::Char('Q'), NONE),
        (KeyCode::Char('Q'), SHIFT),
        (KeyCode::Char('q'), SHIFT),
    ] {
        let chord = KeyChord::new(key, modifiers);
        assert_eq!((chord.key, chord.modifiers), (KeyCode::Char('Q'), NONE));
    }
    assert_eq!(
        KeyChord::new(KeyCode::Char('h'), CTRL | SHIFT),
        KeyChord::new(KeyCode::Char('H'), CTRL)
    );
    // Shift with a key whose shifted character is not known stays.
    let shift_1 = KeyChord::new(KeyCode::Char('1'), SHIFT);
    assert_eq!(
        (shift_1.key, shift_1.modifiers),
        (KeyCode::Char('1'), SHIFT)
    );
    // Caps Lock with Ctrl does not change the letter.
    let event = key(b"\x1B[97;69u");
    assert_eq!(event.chord(), KeyChord::new(KeyCode::Char('a'), CTRL));
}

#[test]
fn kitty_functional_key_table() {
    // The kitty spec's "Functional key definitions", every row given as a
    // code point (`CSI code u`), as crossterm's table also spells them.
    for (code, expected, keypad) in [
        (57358, KeyCode::CapsLock, false),
        (57359, KeyCode::ScrollLock, false),
        (57360, KeyCode::NumLock, false),
        (57361, KeyCode::PrintScreen, false),
        (57362, KeyCode::Pause, false),
        (57363, KeyCode::Menu, false),
        (57376, KeyCode::F(13), false),
        (57377, KeyCode::F(14), false),
        (57378, KeyCode::F(15), false),
        (57379, KeyCode::F(16), false),
        (57380, KeyCode::F(17), false),
        (57381, KeyCode::F(18), false),
        (57382, KeyCode::F(19), false),
        (57383, KeyCode::F(20), false),
        (57384, KeyCode::F(21), false),
        (57385, KeyCode::F(22), false),
        (57386, KeyCode::F(23), false),
        (57387, KeyCode::F(24), false),
        (57388, KeyCode::F(25), false),
        (57389, KeyCode::F(26), false),
        (57390, KeyCode::F(27), false),
        (57391, KeyCode::F(28), false),
        (57392, KeyCode::F(29), false),
        (57393, KeyCode::F(30), false),
        (57394, KeyCode::F(31), false),
        (57395, KeyCode::F(32), false),
        (57396, KeyCode::F(33), false),
        (57397, KeyCode::F(34), false),
        (57398, KeyCode::F(35), false),
        (57399, KeyCode::Char('0'), true),
        (57400, KeyCode::Char('1'), true),
        (57401, KeyCode::Char('2'), true),
        (57402, KeyCode::Char('3'), true),
        (57403, KeyCode::Char('4'), true),
        (57404, KeyCode::Char('5'), true),
        (57405, KeyCode::Char('6'), true),
        (57406, KeyCode::Char('7'), true),
        (57407, KeyCode::Char('8'), true),
        (57408, KeyCode::Char('9'), true),
        (57409, KeyCode::Char('.'), true),
        (57410, KeyCode::Char('/'), true),
        (57411, KeyCode::Char('*'), true),
        (57412, KeyCode::Char('-'), true),
        (57413, KeyCode::Char('+'), true),
        (57414, KeyCode::Enter, true),
        (57415, KeyCode::Char('='), true),
        (57416, KeyCode::Char(','), true),
        (57417, KeyCode::Left, true),
        (57418, KeyCode::Right, true),
        (57419, KeyCode::Up, true),
        (57420, KeyCode::Down, true),
        (57421, KeyCode::PageUp, true),
        (57422, KeyCode::PageDown, true),
        (57423, KeyCode::Home, true),
        (57424, KeyCode::End, true),
        (57425, KeyCode::Insert, true),
        (57426, KeyCode::Delete, true),
        (57427, KeyCode::KeypadBegin, true),
        (57428, KeyCode::Media(MediaKeyCode::Play), false),
        (57429, KeyCode::Media(MediaKeyCode::Pause), false),
        (57430, KeyCode::Media(MediaKeyCode::PlayPause), false),
        (57431, KeyCode::Media(MediaKeyCode::Reverse), false),
        (57432, KeyCode::Media(MediaKeyCode::Stop), false),
        (57433, KeyCode::Media(MediaKeyCode::FastForward), false),
        (57434, KeyCode::Media(MediaKeyCode::Rewind), false),
        (57435, KeyCode::Media(MediaKeyCode::TrackNext), false),
        (57436, KeyCode::Media(MediaKeyCode::TrackPrevious), false),
        (57437, KeyCode::Media(MediaKeyCode::Record), false),
        (57438, KeyCode::Media(MediaKeyCode::LowerVolume), false),
        (57439, KeyCode::Media(MediaKeyCode::RaiseVolume), false),
        (57440, KeyCode::Media(MediaKeyCode::MuteVolume), false),
        (57441, KeyCode::Modifier(ModifierKeyCode::LeftShift), false),
        (
            57442,
            KeyCode::Modifier(ModifierKeyCode::LeftControl),
            false,
        ),
        (57443, KeyCode::Modifier(ModifierKeyCode::LeftAlt), false),
        (57444, KeyCode::Modifier(ModifierKeyCode::LeftSuper), false),
        (57445, KeyCode::Modifier(ModifierKeyCode::LeftHyper), false),
        (57446, KeyCode::Modifier(ModifierKeyCode::LeftMeta), false),
        (57447, KeyCode::Modifier(ModifierKeyCode::RightShift), false),
        (
            57448,
            KeyCode::Modifier(ModifierKeyCode::RightControl),
            false,
        ),
        (57449, KeyCode::Modifier(ModifierKeyCode::RightAlt), false),
        (57450, KeyCode::Modifier(ModifierKeyCode::RightSuper), false),
        (57451, KeyCode::Modifier(ModifierKeyCode::RightHyper), false),
        (57452, KeyCode::Modifier(ModifierKeyCode::RightMeta), false),
        (
            57453,
            KeyCode::Modifier(ModifierKeyCode::IsoLevel3Shift),
            false,
        ),
        (
            57454,
            KeyCode::Modifier(ModifierKeyCode::IsoLevel5Shift),
            false,
        ),
    ] {
        let bytes = format!("\x1B[{code}u");
        let event = key(bytes.as_bytes());
        let state = if keypad {
            KeyEventState::KEYPAD
        } else {
            KeyEventState::NONE
        };
        assert_eq!(event, kitty(expected, NONE).with_state(state), "{code}");
    }
    // Below the table and above it: characters.
    assert_eq!(key(b"\x1B[57357u").key, KeyCode::Char('\u{E00D}'));
    assert_eq!(key(b"\x1B[57455u").key, KeyCode::Char('\u{E06F}'));
}

#[test]
fn xterm_tilde_key_table() {
    // xterm's ctlseqs, "PC-Style Function Keys" and VT220's editing keys,
    // with rxvt's Home and End (7 and 8).
    for (n, expected) in [
        (1, KeyCode::Home),
        (2, KeyCode::Insert),
        (3, KeyCode::Delete),
        (4, KeyCode::End),
        (5, KeyCode::PageUp),
        (6, KeyCode::PageDown),
        (7, KeyCode::Home),
        (8, KeyCode::End),
        (11, KeyCode::F(1)),
        (12, KeyCode::F(2)),
        (13, KeyCode::F(3)),
        (14, KeyCode::F(4)),
        (15, KeyCode::F(5)),
        (17, KeyCode::F(6)),
        (18, KeyCode::F(7)),
        (19, KeyCode::F(8)),
        (20, KeyCode::F(9)),
        (21, KeyCode::F(10)),
        (23, KeyCode::F(11)),
        (24, KeyCode::F(12)),
        (25, KeyCode::F(13)),
        (26, KeyCode::F(14)),
        (28, KeyCode::F(15)),
        (29, KeyCode::F(16)),
        (31, KeyCode::F(17)),
        (32, KeyCode::F(18)),
        (33, KeyCode::F(19)),
        (34, KeyCode::F(20)),
    ] {
        let bytes = format!("\x1B[{n}~");
        assert_eq!(key(bytes.as_bytes()), legacy(expected, NONE), "{n}");
    }
    // The gaps are not keys.
    for n in [0, 9, 10, 16, 22, 27, 30, 35] {
        let bytes = format!("\x1B[{n}~");
        assert!(matches!(one(bytes.as_bytes()), Event::Unknown(_)), "{n}");
    }
}

#[test]
fn letter_and_ss3_key_tables() {
    // xterm's ctlseqs: the cursor keys, Home, End, Begin and F1 to F4, in
    // CSI and SS3 form; and SS3's application keypad.
    let keypad = KeyEventState::KEYPAD;
    for (last, expected, state) in [
        (b'A', KeyCode::Up, KeyEventState::NONE),
        (b'B', KeyCode::Down, KeyEventState::NONE),
        (b'C', KeyCode::Right, KeyEventState::NONE),
        (b'D', KeyCode::Left, KeyEventState::NONE),
        (b'E', KeyCode::KeypadBegin, keypad),
        (b'F', KeyCode::End, KeyEventState::NONE),
        (b'H', KeyCode::Home, KeyEventState::NONE),
        (b'P', KeyCode::F(1), KeyEventState::NONE),
        (b'Q', KeyCode::F(2), KeyEventState::NONE),
        (b'R', KeyCode::F(3), KeyEventState::NONE),
        (b'S', KeyCode::F(4), KeyEventState::NONE),
    ] {
        let expected = legacy(expected, NONE).with_state(state);
        // `CSI R` alone is a key; with a row and column it is a report.
        assert_eq!(
            key(&[0x1B, b'[', last]),
            expected,
            "CSI {}",
            char::from(last)
        );
        assert_eq!(
            key(&[0x1B, b'O', last]),
            expected,
            "SS3 {}",
            char::from(last)
        );
    }
    for (last, expected) in [
        (b'M', KeyCode::Enter),
        (b'X', KeyCode::Char('=')),
        (b'j', KeyCode::Char('*')),
        (b'k', KeyCode::Char('+')),
        (b'l', KeyCode::Char(',')),
        (b'm', KeyCode::Char('-')),
        (b'n', KeyCode::Char('.')),
        (b'o', KeyCode::Char('/')),
        (b'p', KeyCode::Char('0')),
        (b'q', KeyCode::Char('1')),
        (b'r', KeyCode::Char('2')),
        (b's', KeyCode::Char('3')),
        (b't', KeyCode::Char('4')),
        (b'u', KeyCode::Char('5')),
        (b'v', KeyCode::Char('6')),
        (b'w', KeyCode::Char('7')),
        (b'x', KeyCode::Char('8')),
        (b'y', KeyCode::Char('9')),
    ] {
        assert_eq!(
            key(&[0x1B, b'O', last]),
            legacy(expected, NONE).with_state(keypad),
            "SS3 {}",
            char::from(last)
        );
    }
}

#[test]
fn decrpm_setting_table() {
    // DECRPM's Ps values, as xterm's ctlseqs list them.
    for (value, setting) in [
        (0, ModeSetting::NotRecognized),
        (1, ModeSetting::Set),
        (2, ModeSetting::Reset),
        (3, ModeSetting::PermanentlySet),
        (4, ModeSetting::PermanentlyReset),
    ] {
        let bytes = format!("\x1B[?2026;{value}$y");
        assert_eq!(
            report(bytes.as_bytes()),
            Report::Mode {
                mode: 2026,
                private: true,
                setting
            },
            "{value}"
        );
    }
    assert!(matches!(one(b"\x1B[?2026;5$y"), Event::Unknown(_)));
}

#[test]
fn kitty_functional_keys() {
    // "Functional key definitions".
    let keypad = KeyEventState::KEYPAD;
    for (bytes, expected) in [
        (&b"\x1B[13u"[..], kitty(KeyCode::Enter, NONE)),
        (b"\x1B[9u", kitty(KeyCode::Tab, NONE)),
        (b"\x1B[9;2u", kitty(KeyCode::BackTab, SHIFT)),
        (b"\x1B[127u", kitty(KeyCode::Backspace, NONE)),
        (b"\x1B[57358u", kitty(KeyCode::CapsLock, NONE)),
        (b"\x1B[57363u", kitty(KeyCode::Menu, NONE)),
        (b"\x1B[57376u", kitty(KeyCode::F(13), NONE)),
        (b"\x1B[57398u", kitty(KeyCode::F(35), NONE)),
        (
            b"\x1B[57399u",
            kitty(KeyCode::Char('0'), NONE).with_state(keypad),
        ),
        (
            b"\x1B[57414u",
            kitty(KeyCode::Enter, NONE).with_state(keypad),
        ),
        (
            b"\x1B[57427u",
            kitty(KeyCode::KeypadBegin, NONE).with_state(keypad),
        ),
        (
            b"\x1B[57428u",
            kitty(KeyCode::Media(MediaKeyCode::Play), NONE),
        ),
        (
            b"\x1B[57440u",
            kitty(KeyCode::Media(MediaKeyCode::MuteVolume), NONE),
        ),
        // A modifier key's own press, modifiers as reported.
        (
            b"\x1B[57441;2u",
            kitty(KeyCode::Modifier(ModifierKeyCode::LeftShift), SHIFT),
        ),
        (
            b"\x1B[57454u",
            kitty(KeyCode::Modifier(ModifierKeyCode::IsoLevel5Shift), NONE),
        ),
        // F3 and the editing keys keep their legacy forms.
        (b"\x1B[13~", legacy(KeyCode::F(3), NONE)),
    ] {
        assert_eq!(key(bytes), expected, "{bytes:?}");
    }
}

#[test]
fn kitty_flags_report() {
    assert_eq!(
        report(b"\x1B[?15u"),
        Report::KeyboardEnhancementFlags(
            KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
                | KeyboardEnhancementFlags::REPORT_EVENT_TYPES
                | KeyboardEnhancementFlags::REPORT_ALTERNATE_KEYS
                | KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES
        )
    );
    assert_eq!(
        report(b"\x1B[?0u"),
        Report::KeyboardEnhancementFlags(KeyboardEnhancementFlags::empty())
    );
}

// ── xterm modifyOtherKeys ───────────────────────────────────────────────────

#[test]
fn xterm_modify_other_keys() {
    let xterm = |key, mods| KeyEvent::new(key, mods).with_encoding(KeyEncoding::Xterm);
    assert_eq!(key(b"\x1B[27;5;97~"), xterm(KeyCode::Char('a'), CTRL));
    assert_eq!(
        key(b"\x1B[27;6;65~"),
        xterm(KeyCode::Char('a'), CTRL | SHIFT).with_shifted(Some('A'))
    );
    assert_eq!(key(b"\x1B[27;5;13~"), xterm(KeyCode::Enter, CTRL));
    assert_eq!(key(b"\x1B[27;5;9~"), xterm(KeyCode::Tab, CTRL));
    assert_eq!(key(b"\x1B[27;2;9~"), xterm(KeyCode::BackTab, SHIFT));
    // xterm's bit 8 is Meta.
    assert_eq!(
        key(b"\x1B[27;9;97~"),
        xterm(KeyCode::Char('a'), KeyModifiers::META)
    );
    let event = key(b"\x1B[27;4;65~");
    assert_eq!(
        (event.logical_char(), event.logical_modifiers()),
        (Some('A'), ALT)
    );
}

#[test]
fn xterm_caps_lock_letter_is_not_shift() {
    // Caps Lock on: xterm sends Ctrl+h with the upper-case code and no
    // Shift, in both of its forms.
    let caps = KeyEventState::CAPS_LOCK;
    for (bytes, encoding) in [
        (&b"\x1B[27;5;72~"[..], KeyEncoding::Xterm),
        (b"\x1B[72;5u", KeyEncoding::Kitty),
    ] {
        let event = key(bytes);
        assert_eq!(
            event,
            KeyEvent::new(KeyCode::Char('h'), CTRL)
                .with_state(caps)
                .with_encoding(encoding),
            "{bytes:?}"
        );
        assert_eq!(event.logical_char(), Some('h'));
        assert_eq!(event.logical_modifiers(), CTRL);
    }
    // With Shift it is still the shifted letter.
    assert_eq!(
        key(b"\x1B[27;6;72~"),
        KeyEvent::new(KeyCode::Char('h'), CTRL | SHIFT)
            .with_shifted(Some('H'))
            .with_encoding(KeyEncoding::Xterm)
    );
}

// ── Mouse, focus, paste ─────────────────────────────────────────────────────

fn mouse(kind: MouseEventKind, column: u16, row: u16, modifiers: KeyModifiers) -> Event {
    Event::Mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers,
    })
}

#[test]
fn mouse_sgr() {
    use MouseButton::{
        Back,
        Forward,
        Left,
        Middle,
        Right,
    };
    use MouseEventKind::{
        Down,
        Drag,
        Moved,
        ScrollDown,
        ScrollLeft,
        ScrollRight,
        ScrollUp,
        Up,
    };
    for (bytes, expected) in [
        (&b"\x1B[<0;20;10M"[..], mouse(Down(Left), 19, 9, NONE)),
        (b"\x1B[<0;20;10m", mouse(Up(Left), 19, 9, NONE)),
        (b"\x1B[<1;1;1M", mouse(Down(Middle), 0, 0, NONE)),
        (b"\x1B[<2;1;1M", mouse(Down(Right), 0, 0, NONE)),
        (b"\x1B[<32;5;5M", mouse(Drag(Left), 4, 4, NONE)),
        (b"\x1B[<35;5;5M", mouse(Moved, 4, 4, NONE)),
        (b"\x1B[<64;1;1M", mouse(ScrollUp, 0, 0, NONE)),
        (b"\x1B[<65;1;1M", mouse(ScrollDown, 0, 0, NONE)),
        (b"\x1B[<66;1;1M", mouse(ScrollLeft, 0, 0, NONE)),
        (b"\x1B[<67;1;1M", mouse(ScrollRight, 0, 0, NONE)),
        (b"\x1B[<128;1;1M", mouse(Down(Back), 0, 0, NONE)),
        (b"\x1B[<129;1;1m", mouse(Up(Forward), 0, 0, NONE)),
        (b"\x1B[<4;1;1M", mouse(Down(Left), 0, 0, SHIFT)),
        (b"\x1B[<8;1;1M", mouse(Down(Left), 0, 0, ALT)),
        (b"\x1B[<16;1;1M", mouse(Down(Left), 0, 0, CTRL)),
        // SGR-pixels (1016): the same form, in pixels.
        (b"\x1B[<0;1200;800M", mouse(Down(Left), 1199, 799, NONE)),
    ] {
        assert_eq!(one(bytes), expected, "{bytes:?}");
    }
}

#[test]
fn mouse_x10_and_rxvt() {
    use MouseButton::Left;
    use MouseEventKind::{
        Down,
        Up,
    };
    assert_eq!(one(b"\x1B[M\x20\x21\x21"), mouse(Down(Left), 0, 0, NONE));
    assert_eq!(one(b"\x1B[M\x23\x30\x40"), mouse(Up(Left), 15, 31, NONE));
    assert_eq!(one(b"\x1B[32;30;40M"), mouse(Down(Left), 29, 39, NONE));
}

#[test]
fn focus_and_paste() {
    assert_eq!(one(b"\x1B[I"), Event::FocusGained);
    assert_eq!(one(b"\x1B[O"), Event::FocusLost);
    assert_eq!(
        one(b"\x1B[200~hi \x1B[A\r\n\x1B[201~"),
        Event::Paste("hi \x1B[A\r\n".into())
    );
    assert_eq!(one(b"\x1B[200~\x1B[201~"), Event::Paste(String::new()));
}

#[test]
fn win32_input_modes_records_in_a_paste_are_their_characters() {
    // As ConPTY sends a paste of "hi\nEND" with win32-input-mode on: the
    // line break as Enter's press and release.
    assert_eq!(
        one(b"\x1B[200~hi\x1B[13;28;13;1;0;1_\x1B[13;28;13;0;0;1_END\x1B[201~"),
        Event::Paste("hi\rEND".into())
    );
    // A surrogate pair over two records, and a record with no character.
    assert_eq!(
        one(b"\x1B[200~\x1B[0;0;55357;1;0;1_\x1B[0;0;56832;1;0;1_\x1B[16;42;0;1;16;1_\x1B[201~"),
        Event::Paste("\u{1F600}".into())
    );
    // Other sequences in a paste are left as they are.
    assert_eq!(
        one(b"\x1B[200~a\x1B[Ab\x1B[201~"),
        Event::Paste("a\x1B[Ab".into())
    );
}

#[test]
fn paste_across_reads_waits_for_its_end() {
    // Flushed anywhere after its start marker, the paste is held whole.
    let paste = b"\x1B[200~one\x1B[20two\x1B[201~x";
    for split in b"\x1B[200~".len()..paste.len() {
        let mut decoder = Decoder::new();
        decoder.feed(&paste[..split]);
        let mut events = Vec::new();
        while let Some(event) = decoder.flush_event() {
            events.push(event);
        }
        decoder.feed(&paste[split..]);
        events.extend(drain(&mut decoder));
        assert_eq!(
            events,
            [
                Event::Paste("one\x1B[20two".into()),
                Event::Key(legacy(KeyCode::Char('x'), NONE))
            ],
            "{split}"
        );
    }
}

#[test]
fn a_paste_with_no_end_is_given_up_at_its_cap() {
    // Its end marker lost, a paste would hold every key typed after it.
    let start = b"\x1B[200~";
    let mut held = start.to_vec();
    held.resize(start.len() + super::MAX_PASTE, b'p');
    for chunk in [usize::MAX, super::MAX_PASTE / 3] {
        let mut decoder = Decoder::new();
        for part in held.chunks(chunk.min(held.len())) {
            decoder.feed(part);
            assert_eq!(decoder.flush_event(), None);
        }
        // Not given up until it is longer than any paste with its end.
        decoder.feed(b"\x1B[201");
        assert_eq!(decoder.flush_event(), None);
        decoder.feed(b"x");
        let Some(Event::Unknown(given_up)) = decoder.next_event() else {
            panic!("the paste was not given up");
        };
        assert!(given_up == held, "{} bytes given up", given_up.len());
        // What follows is decoded afresh: the broken end marker, then keys.
        decoder.feed(b"a");
        assert_eq!(
            drain(&mut decoder),
            [
                Event::Unknown(b"\x1B[201x".to_vec()),
                Event::Key(legacy(KeyCode::Char('a'), NONE)),
            ]
        );
    }
    // A paste the size of the cap still ends.
    let mut decoder = Decoder::new();
    decoder.feed(&held);
    decoder.feed(b"\x1B[201~a");
    let Some(Event::Paste(text)) = decoder.next_event() else {
        panic!("not a paste");
    };
    assert_eq!(text.len(), super::MAX_PASTE);
    assert_eq!(
        drain(&mut decoder),
        [Event::Key(legacy(KeyCode::Char('a'), NONE))]
    );
}

// ── Strings too long to read ────────────────────────────────────────────────

/// How each kind of string starts: the clipboard's OSC and kitty's,
/// XTVERSION's DCS, title reports, another DCS and an APC.
const STRING_STARTS: [&[u8]; 7] = [
    b"\x1B]52;c;",
    b"\x1B]5522;",
    b"\x1BP>|",
    b"\x1B]l",
    b"\x1B]L",
    b"\x1BP1+r",
    b"\x1B_G",
];

/// `start` and text with no end, `len` bytes in all.
fn string_of(start: &[u8], len: usize) -> Vec<u8> {
    let mut bytes = start.to_vec();
    bytes.resize(len, b'a');
    bytes
}

/// Asserts that `input` reads as `expected` whole, split at every point from
/// `from` on, and a byte at a time.
fn assert_in_any_pieces(input: &[u8], from: usize, expected: &[Event]) {
    assert_eq!(decode(input), expected, "whole");
    for cut in from..input.len() {
        let pieces = [&input[..cut], &input[cut..]];
        assert_eq!(decode_pieces(pieces), expected, "cut at {cut}");
    }
    assert_eq!(decode_pieces(input.chunks(1)), expected, "a byte at a time");
}

#[test]
fn a_string_is_held_to_its_end_and_none_of_it_is_typed() {
    let after = Event::Key(legacy(KeyCode::Char('b'), NONE));
    for start in STRING_STARTS {
        for end in [&b"\x07"[..], b"\x1B\\"] {
            let string = [start, b"abc", end].concat();
            let input = [&string[..], b"b"].concat();
            // XTVERSION's is the one of these read into a report.
            let event = if start == b"\x1BP>|" {
                Event::Report(Report::TerminalVersion("abc".into()))
            } else {
                Event::Unknown(string)
            };
            assert_in_any_pieces(&input, 1, &[event, after.clone()]);
        }
    }
}

/// Alt+], Alt+P and Alt+_ are how strings start: typed by hand, a flush reads
/// them, and what was typed after them, and a byte that cannot be in a string
/// does so without one.
#[test]
fn alt_and_a_strings_introducer_typed_by_hand_is_read_as_typed() {
    let alt_bracket = legacy(KeyCode::Char(']'), ALT);
    let alt_p = legacy(KeyCode::Char('p'), ALT | SHIFT).with_shifted(Some('P'));
    let alt_underscore = legacy(KeyCode::Char('_'), ALT);
    let text = |c| legacy(KeyCode::Char(c), NONE);
    let shift_l = legacy(KeyCode::Char('l'), SHIFT).with_shifted(Some('L'));
    for (input, keys) in [
        (&b"\x1B]"[..], vec![alt_bracket.clone()]),
        (b"\x1BP", vec![alt_p.clone()]),
        (b"\x1B_", vec![alt_underscore.clone()]),
        (b"\x1B]ls", vec![alt_bracket.clone(), text('l'), text('s')]),
        (b"\x1B]L", vec![alt_bracket, shift_l]),
        (b"\x1BPab", vec![alt_p.clone(), text('a'), text('b')]),
        (b"\x1BP>a", vec![alt_p.clone(), text('>'), text('a')]),
        (
            b"\x1B_ab",
            vec![alt_underscore.clone(), text('a'), text('b')],
        ),
    ] {
        let keys: Vec<_> = keys.into_iter().map(Event::Key).collect();
        let mut decoder = Decoder::new();
        decoder.feed(input);
        assert_eq!(decoder.next_event(), None, "{input:?}");
        assert_eq!(drain(&mut decoder), keys, "{input:?}");
    }
    let enter = Event::Key(legacy(KeyCode::Enter, NONE));
    for (input, key) in [(&b"\x1BPa\r"[..], alt_p), (b"\x1B_a\r", alt_underscore)] {
        let mut decoder = Decoder::new();
        decoder.feed(input);
        let events: Vec<_> = std::iter::from_fn(|| decoder.next_event()).collect();
        assert_eq!(
            events,
            [Event::Key(key), Event::Key(text('a')), enter.clone()],
            "{input:?}"
        );
    }
}

#[test]
fn a_string_too_long_to_read_is_dropped_up_to_its_end() {
    let after = Event::Key(legacy(KeyCode::Char('b'), NONE));
    for start in STRING_STARTS {
        for end in [&b"\x07"[..], b"\x1B\\"] {
            let mut input = string_of(start, 3 * super::strings::MAX_STRING);
            let given_up = input[..super::strings::MAX_STRING + 1].to_vec();
            input.extend_from_slice(end);
            input.push(b'b');
            let expected = [Event::Unknown(given_up), after.clone()];
            assert_in_any_pieces(&input, 1, &expected);
        }
    }
}

/// An end inside the longest string is read with it; one across or past that
/// is dropped with the rest, none of it read as typed.
#[test]
fn a_strings_end_at_the_longest_one_read_is_never_typed() {
    let longest = super::strings::MAX_STRING + 1;
    for start in STRING_STARTS {
        for end in [&b"\x07"[..], b"\x1B\\"] {
            for len in longest - 3..longest + 3 {
                let mut input = string_of(start, len);
                input.extend_from_slice(end);
                let whole = input.len() <= longest;
                input.push(b'b');
                let events = decode(&input);
                let [string, after] = events.as_slice() else {
                    panic!("{start:?} {end:?} {len}: {events:?}");
                };
                assert_eq!(after, &Event::Key(legacy(KeyCode::Char('b'), NONE)));
                match string {
                    Event::Report(Report::TerminalVersion(_)) => assert!(whole, "{len}"),
                    Event::Unknown(bytes) if whole => assert_eq!(bytes, &input[..len + end.len()]),
                    // An `ESC` last of what is read is left with the rest.
                    Event::Unknown(bytes) => assert_eq!(bytes, &input[..len.min(longest)]),
                    other => panic!("{start:?} {end:?} {len}: {other:?}"),
                }
                assert_in_any_pieces(&input, len - 4, &events);
            }
        }
    }
}

/// What cannot be in a string ends a dropped one, as it ends a short one,
/// and is read: so a key gets out of a string whose end was lost.
#[test]
fn what_cannot_be_in_a_string_ends_a_dropped_one() {
    let key = |key, modifiers| Event::Key(legacy(key, modifiers));
    let ctrl = |c| key(KeyCode::Char(c), CTRL);
    let cases: [(&[u8], Event); 8] = [
        (b"\r", key(KeyCode::Enter, NONE)),
        (b"\x03", ctrl('c')),
        // CAN and SUB.
        (b"\x18", ctrl('x')),
        (b"\x1A", ctrl('z')),
        (b"\x1B[A", key(KeyCode::Up, NONE)),
        (b"\x1Bx", key(KeyCode::Char('x'), ALT)),
        (b"\x1B\x1B", key(KeyCode::Esc, ALT)),
        (b"\x1B[200~hi\x1B[201~", Event::Paste("hi".into())),
    ];
    let start = string_of(STRING_STARTS[0], 2 * super::strings::MAX_STRING);
    let given_up = Event::Unknown(start[..super::strings::MAX_STRING + 1].to_vec());
    for (tail, event) in cases {
        let input = [&start[..], tail].concat();
        assert_in_any_pieces(&input, start.len() - 1, &[given_up.clone(), event]);
    }
}

/// An `ESC` may be the first byte of the ST, so it waits for the second, at
/// a flush too.
#[test]
fn an_esc_in_a_dropped_string_waits_past_a_flush() {
    let mut decoder = Decoder::new();
    decoder.feed(&string_of(STRING_STARTS[0], 2 * super::strings::MAX_STRING));
    decoder.feed(b"\x1B");
    assert!(matches!(decoder.next_event(), Some(Event::Unknown(_))));
    assert_eq!(decoder.flush_event(), None);
    decoder.feed(b"\\b");
    assert_eq!(
        drain(&mut decoder),
        [Event::Key(legacy(KeyCode::Char('b'), NONE))]
    );
}

#[test]
fn a_string_with_no_end_is_dropped_up_to_its_bound() {
    use super::strings::{
        MAX_DROPPED_STRING,
        MAX_STRING,
    };
    let start = STRING_STARTS[0];
    let longest = string_of(start, MAX_STRING + 1 + MAX_DROPPED_STRING);
    let given_up = Event::Unknown(longest[..MAX_STRING + 1].to_vec());
    let key = |key, modifiers| Event::Key(legacy(key, modifiers));
    let b = key(KeyCode::Char('b'), NONE);
    // What follows the bound is read; an end at the bound is still the
    // string's.
    let cases: [(&[u8], Vec<Event>); 3] = [
        (b"b", vec![b.clone()]),
        (b"\x1B\\b", vec![b.clone()]),
        (
            b"a\x07",
            vec![key(KeyCode::Char('a'), NONE), key(KeyCode::Char('g'), CTRL)],
        ),
    ];
    for (tail, after) in cases {
        let input = [&longest[..], tail].concat();
        let expected = [vec![given_up.clone()], after].concat();
        for chunk in [usize::MAX, MAX_DROPPED_STRING / 3] {
            let pieces = input.chunks(chunk.min(input.len()));
            assert_eq!(decode_pieces(pieces), expected, "{tail:?} by {chunk}");
        }
        // Cut inside the end.
        for cut in longest.len() - 1..input.len() {
            let pieces = [&input[..cut], &input[cut..]];
            assert_eq!(decode_pieces(pieces), expected, "{tail:?} cut at {cut}");
        }
    }
}

/// The console's answers reach win32-input-mode as text records, read by a
/// decoder of their own: a long one is dropped there too, and a key typed
/// meanwhile is still read.
#[test]
fn a_long_string_in_text_records_is_dropped_too() {
    let string = string_of(STRING_STARTS[0], 2 * super::strings::MAX_STRING);
    let given_up = Event::Unknown(string[..super::strings::MAX_STRING + 1].to_vec());
    let mut input = text_records(std::str::from_utf8(&string).unwrap());
    input.extend_from_slice(b"\x1B[65;30;97;1;0;1_");
    input.extend(text_records("aaa\x1B\\b"));
    let a =
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE).with_encoding(KeyEncoding::Windows);
    assert_eq!(
        decode(&input),
        [
            given_up,
            Event::Key(a),
            Event::Key(legacy(KeyCode::Char('b'), NONE)),
        ]
    );
}

// ── Reports ─────────────────────────────────────────────────────────────────

#[test]
fn reports() {
    assert_eq!(
        report(b"\x1B[?62;22;52c"),
        Report::PrimaryDeviceAttributes(vec![62, 22, 52])
    );
    assert_eq!(
        report(b"\x1B[>1;10;0c"),
        Report::SecondaryDeviceAttributes(vec![1, 10, 0])
    );
    assert_eq!(
        report(b"\x1BP>|kitty(0.36.4)\x1B\\"),
        Report::TerminalVersion("kitty(0.36.4)".into())
    );
    assert_eq!(
        report(b"\x1B[?2026;2$y"),
        Report::Mode {
            mode: 2026,
            private: true,
            setting: ModeSetting::Reset
        }
    );
    assert_eq!(
        report(b"\x1B[4;0$y"),
        Report::Mode {
            mode: 4,
            private: false,
            setting: ModeSetting::NotRecognized
        }
    );
    assert_eq!(
        report(b"\x1B[5;10R"),
        Report::CursorPosition { row: 4, column: 9 }
    );
    assert_eq!(
        report(b"\x1B[4;600;800t"),
        Report::TextAreaPixels {
            height: 600,
            width: 800
        }
    );
}

#[test]
fn tmxr_attach_probe_answers() {
    // tmxr writes `CSI ? 2026 $ p`, `OSC 10 ; ?`, `OSC 11 ; ?` and `CSI c`
    // at attach; the answers arrive together, DA1 last.
    let answers =
        b"\x1B[?2026;2$y\x1B]10;rgb:cccc/cccc/cccc\x1B\\\x1B]11;rgb:0000/0000/0000\x07\x1B[?62;22c";
    let reports: Vec<_> = decode(answers)
        .into_iter()
        .map(|event| match event {
            Event::Report(report) => report,
            event => panic!("{event:?}"),
        })
        .collect();
    assert_eq!(
        reports,
        [
            Report::Mode {
                mode: 2026,
                private: true,
                setting: ModeSetting::Reset
            },
            Report::TerminalColor(TerminalColor {
                slot: ColorSlot::Foreground,
                rgb: (0xcccc, 0xcccc, 0xcccc)
            }),
            Report::TerminalColor(TerminalColor {
                slot: ColorSlot::Background,
                rgb: (0, 0, 0)
            }),
            Report::PrimaryDeviceAttributes(vec![62, 22]),
        ]
    );
}

// ── Malformed input ─────────────────────────────────────────────────────────

#[test]
fn invalid_bytes_are_passed_on_and_input_goes_on() {
    let a = Event::Key(legacy(KeyCode::Char('a'), NONE));
    assert_eq!(decode(b"\xFFa"), [Event::Unknown(vec![0xFF]), a.clone()]);
    assert_eq!(
        decode(b"\xC3(a"),
        [
            Event::Unknown(vec![0xC3]),
            Event::Key(legacy(KeyCode::Char('('), NONE)),
            a.clone()
        ]
    );
    // A control byte breaks a CSI sequence off; it is read on its own.
    assert_eq!(
        decode(b"\x1B[1\x01a"),
        [
            Event::Unknown(b"\x1B[1".to_vec()),
            Event::Key(legacy(KeyCode::Char('a'), CTRL)),
            a.clone()
        ]
    );
    // A CSI sequence that never ends is given up.
    let mut endless = b"\x1B[".to_vec();
    endless.resize(300, b'1');
    let events = decode(&endless);
    assert_eq!(
        events.first(),
        Some(&Event::Unknown(endless[..257].to_vec()))
    );
}

#[test]
fn incomplete_utf8_waits() {
    let mut decoder = Decoder::new();
    decoder.feed(&"é".as_bytes()[..1]);
    assert_eq!(decoder.flush_event(), None);
    decoder.feed(&"é".as_bytes()[1..]);
    assert_eq!(
        decoder.next_event(),
        Some(Event::Key(legacy(KeyCode::Char('é'), NONE)))
    );
}

#[test]
fn a_lone_esc_waits_until_flushed() {
    let mut decoder = Decoder::new();
    decoder.feed(b"\x1B");
    assert_eq!(decoder.next_event(), None);
    assert!(decoder.has_pending());
    decoder.feed(b"[A");
    assert_eq!(
        decoder.next_event(),
        Some(Event::Key(legacy(KeyCode::Up, NONE)))
    );
}

// ── Split reads ─────────────────────────────────────────────────────────────

/// One of each kind of sequence the decoder reads.
const CORPUS: &[&[u8]] = &[
    b"a",
    b"\x1B[65;30;65;1;16;1_",
    b"\x1B[0;0;55357;1;0;1_\x1B[0;0;56832;1;0;1_",
    // DA1's answer, `CSI ? 6 c`, as conhost's text records.
    b"\x1B[0;0;27;1;0;1_\x1B[0;0;91;1;0;1_\x1B[0;0;63;1;0;1_\x1B[0;0;54;1;0;1_\x1B[0;0;99;1;0;1_",
    // Alt+0233 ends in é with Alt's release: a press and its release.
    b"\x1B[18;56;233;0;0;1_",
    "é😀".as_bytes(),
    b"\x1B[1;5A",
    b"\x1BOP",
    b"\x1B[15;2~",
    b"\x1B[97;1:3u",
    b"\x1B[1089::99;5u",
    b"\x1B[0;;104:105u",
    b"\x1B[27;6;65~",
    b"\x1B[<0;20;10M",
    b"\x1B[M\x20\x21\x21",
    b"\x1B[200~pasted\x1B[201~",
    b"\x1B[?2026;2$y",
    b"\x1B]11;rgb:1e1e/1e1e/2e2e\x1B\\",
    b"\x1BP>|kitty(0.36.4)\x1B\\",
    b"\x1B[?62;22c",
    b"\x1B\x1B[A",
    b"\x1B[?1;2;3z",
    b"\xFF",
];

#[test]
fn a_sequence_split_anywhere_reads_the_same() {
    let whole: Vec<u8> = CORPUS.concat();
    let expected = decode(&whole);
    // "é😀" is two keys, and the Alt code a press and its release (no
    // record pressed Alt, so there is no Alt release).
    assert_eq!(expected.len(), CORPUS.len() + 2, "{expected:?}");
    for split in 1..whole.len() {
        let pieces = [&whole[..split], &whole[split..]];
        assert_eq!(decode_pieces(pieces), expected, "split at {split}");
    }
}

#[test]
fn byte_at_a_time_reads_the_same() {
    let whole: Vec<u8> = CORPUS.concat();
    assert_eq!(decode_pieces(whole.chunks(1)), decode(&whole));
}

// ── Runs of ESC ─────────────────────────────────────────────────────────────

#[test]
fn a_run_of_esc_is_escape_keys_before_the_last_two() {
    let escape = Event::Key(legacy(KeyCode::Esc, NONE));
    assert_eq!(
        decode(b"\x1B\x1B\x1B[A"),
        [escape.clone(), Event::Key(legacy(KeyCode::Up, ALT))]
    );
    // Alone, and before each kind of sequence, whole or split.
    for &tail in CORPUS.iter().chain(&[&b""[..]]) {
        let last_two = decode(&[&b"\x1B\x1B"[..], tail].concat());
        for run in 3..6 {
            let mut input = vec![0x1B; run];
            input.extend_from_slice(tail);
            let mut expected = vec![escape.clone(); run - 2];
            expected.extend_from_slice(&last_two);
            assert_eq!(decode(&input), expected, "{input:?}");
            for split in 1..input.len() {
                let pieces = [&input[..split], &input[split..]];
                assert_eq!(
                    decode_pieces(pieces),
                    expected,
                    "{input:?} split at {split}"
                );
            }
            assert_eq!(decode_pieces(input.chunks(1)), expected, "{input:?}");
        }
    }
}

/// Every call walks what is held, so a run read in pieces takes linear time
/// only if what is held of it does not grow with it.
#[test]
fn no_more_than_two_bytes_of_a_run_of_esc_are_held() {
    let mut decoder = Decoder::new();
    for fed in 1..=100 {
        decoder.feed(b"\x1B");
        assert_eq!(decoder.next_event().is_some(), fed > 2, "after {fed}");
        assert!(decoder.buf.len() - decoder.start <= 2, "after {fed}");
    }
}

#[test]
fn a_long_run_of_esc_does_not_overflow_the_stack() {
    // As long as the fuzzers' longest input: at a level of recursion per
    // `ESC`, far more than a test thread's stack holds.
    let run = 1 << 16;
    for (tail, key) in [(&b""[..], KeyCode::Esc), (b"[A", KeyCode::Up)] {
        let mut input = vec![0x1B; run];
        input.extend_from_slice(tail);
        let events = decode(&input);
        assert_eq!(events.len(), run - 1, "{tail:?}");
        assert_eq!(events.last(), Some(&Event::Key(legacy(key, ALT))));
    }
}

/// xorshift64, for repeatable noise without a dependency.
fn noise(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

#[test]
fn noise_never_panics_and_reads_the_same_in_any_chunks() {
    // Bytes weighted towards what sequences are made of.
    const ALPHABET: &[u8] = b"\x1B\x1B\x1B[[]O<?>;;:0123456789$~uMmARZy\x07\\P|a\xC3\xA9\xFF\x01";
    let mut seed = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..2000 {
        let len = usize::try_from(noise(&mut seed) % 64).unwrap();
        let input: Vec<u8> = (0..len)
            .map(|_| ALPHABET[usize::try_from(noise(&mut seed)).unwrap() % ALPHABET.len()])
            .collect();
        let expected = decode(&input);
        let mut decoder = Decoder::new();
        let mut events = Vec::new();
        let mut rest = &input[..];
        while !rest.is_empty() {
            let take = 1 + usize::try_from(noise(&mut seed)).unwrap() % rest.len();
            decoder.feed(&rest[..take]);
            rest = &rest[take..];
            while let Some(event) = decoder.next_event() {
                events.push(event);
            }
        }
        events.extend(drain(&mut decoder));
        assert_eq!(events, expected, "{input:?}");
    }
}

/// Windows Terminal's win32-input-mode: `a` pressed and released, Ctrl+Enter,
/// then a malformed record (key down 2).
#[test]
fn win32_input_mode_records() {
    let a =
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE).with_encoding(KeyEncoding::Windows);
    let ctrl_enter =
        KeyEvent::new(KeyCode::Enter, KeyModifiers::CONTROL).with_encoding(KeyEncoding::Windows);
    assert_eq!(
        decode(b"\x1B[65;30;97;1;0;1_\x1B[65;30;97;0;0;1_\x1B[13;28;10;1;8;1_\x1B[65;30;97;2;0;1_"),
        [
            Event::Key(a.clone()),
            Event::Key(a.with_kind(KeyEventKind::Release)),
            Event::Key(ctrl_enter),
            Event::Unknown(b"\x1B[65;30;97;2;0;1_".to_vec()),
        ]
    );
    // A modifier key's own record is that key, as kitty's flag 8 has it.
    assert_eq!(
        decode(b"\x1B[16;42;0;1;16;1_"),
        [Event::Key(
            KeyEvent::new(
                KeyCode::Modifier(ModifierKeyCode::LeftShift),
                KeyModifiers::SHIFT
            )
            .with_encoding(KeyEncoding::Windows)
        )]
    );
}

#[test]
fn win32_input_modes_repeat_count_is_that_many_keys() {
    use KeyEventKind::{
        Release,
        Repeat,
    };
    let a =
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE).with_encoding(KeyEncoding::Windows);
    // `a` down three times in one record, then up (a release's count is
    // one release), then `b`.
    let mut decoder = Decoder::new();
    decoder.feed(b"\x1B[65;30;97;1;0;3_\x1B[65;30;97;0;0;3_b");
    assert_eq!(
        drain(&mut decoder),
        [
            Event::Key(a.clone()),
            Event::Key(a.clone().with_kind(Repeat)),
            Event::Key(a.clone().with_kind(Repeat)),
            Event::Key(a.clone().with_kind(Release)),
            Event::Key(legacy(KeyCode::Char('b'), NONE)),
        ]
    );
    // A count of 0, or left out, is one.
    assert_eq!(
        decode(b"\x1B[65;30;97;1;0;0_\x1B[65;30;97;1;0_"),
        [Event::Key(a.clone()), Event::Key(a.with_kind(Repeat))]
    );
}

/// win32-input-mode records for `text`, as conhost writes its answers to
/// queries: no virtual-key or scan code, each unit down then up.
fn text_records(text: &str) -> Vec<u8> {
    text.encode_utf16()
        .flat_map(|unit| {
            [
                format!("\x1B[0;0;{unit};1;0;1_"),
                format!("\x1B[0;0;{unit};0;0;1_"),
            ]
        })
        .collect::<String>()
        .into_bytes()
}

#[test]
fn win32_input_mode_text_records_are_the_terminals_bytes() {
    // DA1's answer arrives as a report, not as Escape and typing.
    assert_eq!(
        decode(&text_records("\x1B[?62;22c")),
        [Event::Report(Report::PrimaryDeviceAttributes(vec![62, 22]))]
    );
    // A key record in the middle of an answer comes first; the answer is
    // whole once its last record does.
    let mut bytes = text_records("\x1B[?6");
    bytes.extend_from_slice(b"\x1B[65;30;97;1;0;1_");
    bytes.extend(text_records("2c"));
    let a =
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE).with_encoding(KeyEncoding::Windows);
    assert_eq!(
        decode(&bytes),
        [
            Event::Key(a),
            Event::Report(Report::PrimaryDeviceAttributes(vec![62])),
        ]
    );
    // A lone Escape in text records is held, then flushed as Escape.
    let mut decoder = Decoder::new();
    decoder.feed(&text_records("\x1B"));
    assert_eq!(decoder.next_event(), None);
    assert!(decoder.has_pending());
    assert_eq!(
        decoder.flush_event(),
        Some(Event::Key(legacy(KeyCode::Esc, NONE)))
    );
    assert!(!decoder.has_pending());
}

#[test]
fn win32_input_mode_alt_code_is_pressed_and_released() {
    // Alt down, keypad 2 3 3, Alt up with é: Alt's press, é's press and
    // its release, and Alt's release.
    let records = b"\x1B[18;56;0;1;2;1_\x1B[98;80;0;1;2;1_\x1B[98;80;0;0;2;1_\x1B[99;81;0;1;2;1_\x1B[99;81;0;0;2;1_\x1B[99;81;0;1;2;1_\x1B[99;81;0;0;2;1_\x1B[18;56;233;0;0;1_";
    let windows =
        |key, modifiers| KeyEvent::new(key, modifiers).with_encoding(KeyEncoding::Windows);
    let alt = KeyCode::Modifier(ModifierKeyCode::LeftAlt);
    let e = windows(KeyCode::Char('é'), KeyModifiers::NONE);
    assert_eq!(
        decode(records),
        [
            Event::Key(windows(alt, KeyModifiers::ALT)),
            Event::Key(e.clone()),
            Event::Key(e.with_kind(KeyEventKind::Release)),
            Event::Key(windows(alt, KeyModifiers::NONE).with_kind(KeyEventKind::Release)),
        ]
    );
}

/// A background colour answer's channels, for `spec`; `None` when the
/// answer is not read as a colour.
fn background(spec: &str) -> Option<(u16, u16, u16)> {
    match one(format!("\x1B]11;{spec}\x1B\\").as_bytes()) {
        Event::Report(Report::TerminalColor(TerminalColor {
            slot: ColorSlot::Background,
            rgb,
        })) => Some(rgb),
        _ => None,
    }
}

/// Every numeric form Xlib's `XParseColor` reads, with the values its
/// documentation gives: `rgb:` scales, `#` puts the digits in the high bits
/// (`#3a7` is `#3000a0007000`), `rgbi:` is 0 to 1.
#[test]
fn colour_answers_in_every_x11_numeric_form() {
    assert_eq!(background("rgb:f/80/abc"), Some((0xffff, 0x8080, 0xabca)));
    assert_eq!(background("#3a7"), Some((0x3000, 0xa000, 0x7000)));
    assert_eq!(background("#ff8000"), Some((0xff00, 0x8000, 0x0000)));
    assert_eq!(background("#fff000a5a"), Some((0xfff0, 0x0000, 0xa5a0)));
    assert_eq!(background("#1e1e1e1e2e2e"), Some((0x1e1e, 0x1e1e, 0x2e2e)));
    assert_eq!(background("rgbi:1/0.5/0"), Some((0xffff, 0x8000, 0)));
    assert_eq!(background("rgbi:0.0/1.0/0.25"), Some((0, 0xffff, 0x4000)));
    // Not colours: wrong lengths, out of range, too many or too few
    // channels, and names.
    for spec in [
        "#12345",
        "#",
        "#ggg",
        "rgbi:1.5/0/0",
        "rgbi:-0.1/0/0",
        "rgbi:a/b/c",
        "rgb:12345/0/0",
        "rgb:1/2",
        "rgb:1/2/3/4",
        "rgbi:0/0/0/0",
        "red",
    ] {
        assert_eq!(background(spec), None, "{spec}");
    }
}
