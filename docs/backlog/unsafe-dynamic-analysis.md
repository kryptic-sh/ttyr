# The `unsafe` code has had no dynamic analysis

2026-11-10

No Miri or sanitizer runs over the `unsafe` system calls, and the fuzz targets
do not reach them. Miri cannot run system calls; the safety argument for the
reader's `select` is that every fd in the set is borrowed from the `Reader` for
the call (`wait_ready`, `src/reader/unix.rs`). Running the tests under a
sanitizer on nightly has not been tried.
