# Testing

What the tests and the fuzz targets cannot reach. Each target's invariant is
documented beside it in `fuzz/src/lib.rs`.

## Not tested

- **The Unix reader's interrupt paths:** `EINTR` from `select` and from `read`,
  and the `Interrupted` arm of `drain` (`src/reader/unix.rs`), need a signal to
  land inside that one system call. A test that raises a signal and hopes would
  pass whether or not the arm ran, so none was written.

## Not fuzzed

- The Windows console's own records (`ConsoleMouse`, the reader's
  `KEY_EVENT_RECORD` path) are not public, so the fuzz crate reaches the key
  half only through win32-input-mode in `Decoder`.
- The readers themselves, which do I/O. Output commands have nothing to parse.
