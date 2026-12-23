# Test `suspend` and the kernel's `SIGWINCH` in a child process

2026-11-10

Neither has a test, and neither needs a person:
`the_controlling_terminal_entry_points` (`src/terminal/unix/tests.rs`) already
runs itself as a child with a controlling pty.

- **`suspend`** has none because raising `SIGTSTP` would stop the test process;
  `suspend_with`, which it is built on, is tested. A child can be stopped,
  waited for and continued. It needs a process group of its own in the parent's
  session: the child that test starts calls `setsid`, and the kernel discards
  `SIGTSTP` for such an orphaned group.
- **The `SIGWINCH` of a real resize:** the tests raise it themselves. Resizing
  the child's controlling pty should send it.

Both by reading; not run.
