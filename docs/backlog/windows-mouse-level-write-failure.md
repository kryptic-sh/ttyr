# A failed mouse level change leaves the mouse off on Windows

2026-12-23

`enable` (`src/terminal/guard.rs`) calls `set_console(false)` when writing the
mode's sequence fails. Where it was replacing one `Mode::Mouse` with another,
that puts the console's mouse bits back although the old mode is still recorded
as on. Enabling the old level again then returns early, so it does not recover.

Found by reading; not run.
`a_console_that_fails_leaves_an_enabled_mode_unwritten_and_unrecorded` fails the
console, not the write.
