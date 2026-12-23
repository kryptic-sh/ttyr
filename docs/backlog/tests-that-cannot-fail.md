# Two tests that cannot fail properly

2026-11-10

- **One assertion of `a_panic_in_suspend_with_leaves_the_terminal_given_back`**
  (`src/terminal/guard/tests/unix.rs`) cannot fail when the test runs alone. It
  installs no panic hook, and only the guard's hook records what
  `resume_after_panic` would resume, so the assertion that it resumes nothing
  holds whatever `suspend_with` does. Calling `restore_on_panic()` first should
  fix it (by reading, not run); then update the one-process step's comment in
  `ci.yml`, which names this test.
- **A spinning wait shows only as a hang.** If the `flushed` guard in
  `Reader::wait` were lost, a held paste or long sequence would be flushed again
  and again, never reaching the deadline:
  `a_paste_waits_past_a_flush_for_its_end` then hangs rather than fails (checked
  by removing the guard).
