# Cap a key record's repeat count, or not

2026-11-28

A win32-input-mode record's repeat count (`Rc`) makes up to 65535 events from
about twenty bytes, by design (`ConsoleKeys::events`, which makes them lazily).
A program reading a hostile or broken stream of records is asked to handle the
same flood. Measured through the `decoder` fuzz target: 64 KiB of
`CSI 65;30;97;1;0;65535 _` (3120 records) is 2×10⁸ events, which took 134 s. The
targets therefore stop checking after `MAX_EVENTS` events from one input
(`fuzz/src/lib.rs`).

Windows Terminal sends 1; the console's `wRepeatCount` is what grows. Options:

- Cap the count in `ConsoleKeys::events`. It changes what 0.3.0 documents: a key
  down that counts N times is its press and N-1 repeats.
- Keep as is.

Recommendation (not an answer): cap it, because console records and
win32-input-mode both go through `ConsoleKeys::events`, so one cap there bounds
both.
