# A signal can leave the terminal raw

2026-11-10

ttyr catches no signal that ends or stops the process: it watches `SIGWINCH`,
and raises `SIGTSTP` in `suspend`. So:

- A `SIGTSTP` sent from outside while in raw mode (`kill -TSTP`) stops the
  process with the terminal still raw and its modes on. Ctrl+Z in raw mode is a
  key, not a signal, so a program calls `suspend` itself.
- `SIGTERM`, `SIGHUP` or `SIGINT` sent from outside ends it the same way (by
  reading).

The design (2026-11-09) had every mode turned off from a panic hook or a signal
path. Only the first is built: a program can call `restore` from a thread that
receives its signals, but not from a signal handler, as it takes a lock and
allocates. Closing this takes restoring before the process stops or ends, from a
thread that receives the signals or by a path that is safe in a handler, set up
when the program asks for it, as `restore_on_panic` is.
