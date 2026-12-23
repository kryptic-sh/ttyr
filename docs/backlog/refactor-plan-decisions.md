# Answer the refactor plan's questions

2026-12-23

The [refactor plan](../plan/10-refactor.md) waits on three answers.

**Go ahead with slices 1 to 20?** All, some, or not yet (today's state).

Recommendation (not an answer): all, because no slice changes behaviour or
public API.

**Keep `WindowSize`'s pixels as 0 where the terminal reports none**, an
exception to the rule asking for `Option`, or change to
`pixels: Option<(u16, u16)>`, which breaks the public struct?

Recommendation (not an answer): keep 0, because `window_size_of` passes on what
the Unix call returns and `TtyrBackend` hands it to ratatui as it is.

**Keep `terminal::size_of`**, or rename it `tty_size`, a breaking change, since
it reads like `std::mem::size_of`?

Recommendation (not an answer): keep it, because it pairs with `window_size_of`
and breaks no naming rule.
