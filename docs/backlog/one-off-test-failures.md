# Find two one-off test failures

2026-11-10

Neither has come back; if one does, keep the failing test's name and output.

- **One `cargo test --all-features` run failed once and did not again in 43
  runs** (2026-11-10, load average around 12 from other builds). Which test was
  not kept. The likely cause, not proven, is `a_long_burst_arrives_whole`: with
  no escape timeout, a slow writer let `ESC [` end a read, which was read as
  Alt+\[ (seen on CI, run 51305478023). The test now sets a timeout.
- **`AllocConsole` failed once in `without_a_console`**
  (`src/terminal/guard/tests/windows.rs`), on the first native Windows run
  (2026-11-13, `x86_64-pc-windows-msvc`), in
  `a_console_that_fails_still_writes_the_off_sequences_on_restore`; 28 runs
  after it passed. The asserts now print the OS error.
