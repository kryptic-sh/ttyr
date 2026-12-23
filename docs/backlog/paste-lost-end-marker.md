# A paste with a lost end marker swallows typing

2026-11-11

A bracketed paste whose end marker is lost swallows the keys typed after it, up
to the paste cap. `Decoder::paste` (`src/event/decoder.rs`) gives a paste up as
`Event::Unknown` only once it passes `MAX_PASTE` with no `CSI 201 ~`, which
bounds memory, but a person typing after a lost marker (the program wrote
`DisableBracketedPaste` mid-paste, a terminal or ConPTY dropped the marker)
never types that much, so their keys vanish until the `Reader` is dropped.
crossterm 0.29 waits for the marker too (`parse_csi_bracketed_paste`).

Options:

- New API, `Decoder::reset` and `Reader::reset`, which a caller uses after its
  own timeout. Additive.
- A policy in `Reader::wait` that gives a paste up when nothing has arrived for
  some time. No new API, but a paste a slow ConPTY delivers in pieces would then
  be cut in two.
- Keep as is: the paste is held up to `MAX_PASTE`.

Recommendation (not an answer): the `reset` API, because it leaves a paste
waiting for its end however late it comes
(`a_paste_waits_past_a_flush_for_its_end`) unless the caller says otherwise.
