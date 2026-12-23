# A truncated UTF-8 lead byte delays the next key

2026-11-11

`parse_utf8` (`src/event/decoder.rs`) ignores `at_end`, so a lone 0xC3 (noise on
a serial line, a terminal that dropped a byte) stays pending through
`flush_event`. The next key then arrives as `Event::Unknown([0xC3])` followed by
the key, one keystroke late. Verified by running; `incomplete_utf8_waits`
asserts the hold. Options:

- Keep the hold, and record it in [decoding](../decoding.md).
- Give a lead byte up at a flush.

Recommendation (not an answer): keep the hold, because with no escape timeout,
the default, `Reader::wait` flushes as soon as no more input is waiting, so
giving the byte up would misread any character split across the terminal's
writes.
