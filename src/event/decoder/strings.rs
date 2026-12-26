//! The string sequences terminals answer with: OSC colour answers and
//! XTVERSION's DCS, which are read, and those only kept from being typed.

use super::{
    ESC,
    Input,
    Parsed,
    parse_alt,
};
use crate::event::{
    ColorSlot,
    Event,
    Report,
    TerminalColor,
};

/// The longest string sequence read. One that is longer is given up, and
/// the rest of it dropped (see [`rest_of_string`]).
pub(super) const MAX_STRING: usize = 1024;

/// The most dropped of a string too long to read while its end is waited
/// for, so that one that never ends cannot swallow the input for ever. Far
/// above any answer a terminal sends, a clipboard's among them.
pub(super) const MAX_DROPPED_STRING: usize = 16 << 20;

/// The most digits an OSC number has before `;` (kitty's clipboard, 5522, and
/// iTerm2's 1337 among them); more, and `ESC ]` was Alt+] followed by typing.
const MAX_OSC_DIGITS: usize = 4;

/// Where a string sequence's body ends.
enum StringEnd {
    /// It ends with BEL or ST: the text is `body[..text]`, and the sequence,
    /// its two-byte introducer included, takes `len` bytes.
    End { text: usize, len: usize },
    /// Its end has not arrived.
    Incomplete,
    /// A byte that cannot be in it sits at `body[at]`.
    Broken { at: usize },
}

/// The end of a string sequence's body, after its two-byte introducer.
fn string_end(body: &[u8]) -> StringEnd {
    for (i, &b) in body.iter().enumerate() {
        match b {
            0x07 => {
                return StringEnd::End {
                    text: i,
                    len: 2 + i + 1,
                };
            }
            ESC => {
                return match body.get(i + 1) {
                    None => StringEnd::Incomplete,
                    Some(b'\\') => StringEnd::End {
                        text: i,
                        len: 2 + i + 2,
                    },
                    Some(_) => StringEnd::Broken { at: i },
                };
            }
            0x00..=0x1F => return StringEnd::Broken { at: i },
            _ => {}
        }
    }
    StringEnd::Incomplete
}

/// A string sequence in `buf` read to its end, `read` turning its text into
/// an event; `None` from `read` passes the sequence on as unknown.
fn parse_string(buf: &[u8], read: impl FnOnce(&[u8]) -> Option<Event>) -> Parsed {
    // Read no further than the longest sequence, so that where one is given
    // up does not depend on how much has arrived.
    let buf = &buf[..buf.len().min(MAX_STRING + 1)];
    match string_end(&buf[2..]) {
        StringEnd::End { text, len } => match read(&buf[2..2 + text]) {
            Some(event) => Parsed::Event(event, len),
            None => Parsed::unknown(&buf[..len]),
        },
        // An `ESC` last may be the first of the ST, so it is left with
        // the rest.
        StringEnd::Incomplete if buf.len() > MAX_STRING => {
            Parsed::LongString(buf.len() - usize::from(buf.ends_with(&[ESC])))
        }
        StringEnd::Incomplete => Parsed::Incomplete,
        StringEnd::Broken { at } => Parsed::unknown(&buf[..2 + at]),
    }
}

/// What to do with the bytes that follow a string given up as too long.
pub(super) enum Rest {
    /// Drop this many: the string is over, and what follows them is read.
    Over(usize),
    /// Drop this many: the string goes on.
    More(usize),
}

/// How much of `buf` is the rest of a string too long to read, of which
/// `room` more bytes of text are dropped at most. It is over at BEL or ST,
/// dropped with it, and at what cannot be in a string (see [`string_end`]),
/// which is left to be read: an `ESC` that begins another sequence, or any
/// other control byte, CAN and SUB among them.
pub(super) fn rest_of_string(buf: &[u8], room: usize) -> Rest {
    // Read no further than an ST after the most text, so that where the
    // rest ends does not depend on how much has arrived.
    let buf = &buf[..buf.len().min(room + 2)];
    match string_end(buf) {
        // The length counts an introducer, which the rest does not have.
        StringEnd::End { text, len } if text <= room => Rest::Over(len - 2),
        StringEnd::Broken { at } if at <= room => Rest::Over(at),
        StringEnd::End { .. } | StringEnd::Broken { .. } => Rest::Over(room),
        StringEnd::Incomplete => {
            // An `ESC` last waits for the byte after it.
            let text = buf.len() - usize::from(buf.ends_with(&[ESC]));
            if text > room {
                Rest::Over(room)
            } else {
                Rest::More(text)
            }
        }
    }
}

/// `ESC ]` and a digit: an OSC answer, or Alt+] and typing after it.
pub(super) fn parse_osc(buf: &[u8], input: Input) -> Parsed {
    let body = &buf[2..];
    let digits = body.iter().take_while(|b| b.is_ascii_digit()).count();
    match body.get(digits) {
        None if digits <= MAX_OSC_DIGITS => return Parsed::Incomplete,
        Some(b';') if digits <= MAX_OSC_DIGITS => {}
        _ => {
            return parse_alt(
                buf,
                Input {
                    at_end: false,
                    ..input
                },
            );
        }
    }
    parse_string(buf, |text| {
        let color = terminal_color(std::str::from_utf8(text).ok()?)?;
        Some(Event::Report(Report::TerminalColor(color)))
    })
}

/// A colour answer's text (`10;rgb:…`, `4;n;rgb:…`) as a [`TerminalColor`].
fn terminal_color(text: &str) -> Option<TerminalColor> {
    let (ps, rest) = text.split_once(';')?;
    let (slot, spec) = match ps {
        "10" => (ColorSlot::Foreground, rest),
        "11" => (ColorSlot::Background, rest),
        "12" => (ColorSlot::Cursor, rest),
        "4" => {
            let (n, spec) = rest.split_once(';')?;
            (ColorSlot::Palette(n.parse().ok()?), spec)
        }
        _ => return None,
    };
    let rgb = x11_color(spec)?;
    Some(TerminalColor { slot, rgb })
}

/// A colour in one of Xlib's numeric forms (`XParseColor`), each channel
/// in 16 bits: `rgb:r/g/b` with 1 to 4 hex digits a channel, scaled to 16
/// bits; `#rgb` with 1 to 4 hex digits a channel (3, 6, 9 or 12 in all), the
/// digits the high bits; and `rgbi:r/g/b`, each between 0 and 1. Named
/// colours are not read: terminals answer in numbers.
fn x11_color(spec: &str) -> Option<(u16, u16, u16)> {
    if let Some(channels) = spec.strip_prefix("rgb:") {
        return three(channels.split('/'), |digits| {
            if !(1..=4).contains(&digits.len()) {
                return None;
            }
            let value = u32::from_str_radix(digits, 16).ok()?;
            // X11 scales n digits to 16 bits: v * 0xffff / (16^n - 1).
            let max = (1u32 << (4 * digits.len())) - 1;
            u16::try_from(value * 0xffff / max).ok()
        });
    }
    if let Some(digits) = spec.strip_prefix('#') {
        let width = match digits.len() {
            n @ (3 | 6 | 9 | 12) => n / 3,
            _ => return None,
        };
        let fields = (0..3).map(|i| digits.get(i * width..(i + 1) * width));
        return three(fields.map(Option::unwrap_or_default), |field| {
            let value = u16::from_str_radix(field, 16).ok()?;
            // The digits are the high bits: `#3a7` is `#3000a0007000`.
            Some(value << (16 - 4 * field.len()))
        });
    }
    let channels = spec.strip_prefix("rgbi:")?;
    three(channels.split('/'), |field| {
        let value: f64 = field.parse().ok()?;
        if !(0.0..=1.0).contains(&value) {
            return None;
        }
        // In range, so the product fits: 0 to 65535.
        Some((value * f64::from(u16::MAX)).round() as u16)
    })
}

/// Exactly three fields, each read by `read`.
fn three<'a>(
    mut fields: impl Iterator<Item = &'a str>,
    read: impl Fn(&str) -> Option<u16>,
) -> Option<(u16, u16, u16)> {
    let mut next = || fields.next().filter(|f| !f.is_empty()).and_then(&read);
    let rgb = (next()?, next()?, next()?);
    fields.next().is_none().then_some(rgb)
}

/// `ESC P >`: XTVERSION's answer, `DCS > | text ST`, or another string.
pub(super) fn parse_dcs(buf: &[u8], input: Input) -> Parsed {
    match buf.get(3) {
        None => return Parsed::Incomplete,
        Some(b'|') => {}
        Some(_) => return parse_unread(buf, input),
    }
    parse_string(buf, |text| {
        let version = std::str::from_utf8(&text[2..]).ok()?;
        Some(Event::Report(Report::TerminalVersion(version.to_owned())))
    })
}

/// A string that is not read: a title report (`ESC ] l`, `ESC ] L`), a DCS
/// other than XTVERSION's, an APC. It is held to its end and given up as
/// unknown, or dropped where it is too long, so that none of it is typed.
///
/// Its introducer is also Alt and a key typed by hand: so a flush before its
/// end, or a byte that cannot be in a string, reads it as that key, and what
/// follows as typing.
pub(super) fn parse_unread(buf: &[u8], input: Input) -> Parsed {
    // As far as `parse_string` reads.
    let head = &buf[..buf.len().min(MAX_STRING + 1)];
    let end = string_end(&head[2..]);
    let unfinished = matches!(end, StringEnd::Incomplete) && head.len() <= MAX_STRING;
    if unfinished && !input.at_end {
        return Parsed::Incomplete;
    }
    if unfinished || matches!(end, StringEnd::Broken { .. }) {
        return parse_alt(
            buf,
            Input {
                at_end: false,
                ..input
            },
        );
    }
    parse_string(buf, |_| None)
}
