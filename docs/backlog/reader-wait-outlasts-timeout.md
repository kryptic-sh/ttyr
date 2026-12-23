# `poll` and `collect_answers` can outlast their timeout

2026-12-23

`Reader::wait` (`src/reader.rs`) goes round again after the source returns
anything, before it checks the deadline, and returns `true` for queued events
without checking it. So while input is always waiting and completes no event (a
long paste), `poll` returns late, which also breaks "a zero `timeout` never
waits"; and under a steady stream of events `collect_answers` does not stop
until the input pauses or DA1 comes.

Found by reading; not run.
