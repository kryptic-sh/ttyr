# Backlog

Open work only, one line per item: its title, linked to its file in this
directory, and its issue number if it has one. The commit that closes an item
deletes its file and its line.

## Waiting on the owner

- [Device attributes above 65535 are lost](device-attributes-above-u16.md)
- [Cap a key record's repeat count, or not](key-repeat-count-cap.md)
- [A paste with a lost end marker swallows typing](paste-lost-end-marker.md)
- [Answer the refactor plan's questions](refactor-plan-decisions.md)
- [Where `CARGO_REGISTRY_TOKEN` lives](registry-token-location.md)
- [Test the `serde` feature](serde-round-trip-test.md)
- [A truncated UTF-8 lead byte delays the next key](utf8-lead-byte-held.md)

## Reader and terminal

- [`poll` and `collect_answers` can outlast their timeout](reader-wait-outlasts-timeout.md)
- [`TtyrBackend` does not build with `scrolling-regions`](scrolling-regions.md)
- [A signal can leave the terminal raw](signals-leave-terminal-raw.md)
- [UTF-8 mouse reports are read as X10's](utf8-mouse-misread.md)
- [A failed mouse level change leaves the mouse off on Windows](windows-mouse-level-write-failure.md)

## Testing

- [Test `suspend` and the kernel's `SIGWINCH` in a child process](child-process-tests.md)
- [Find two one-off test failures](one-off-test-failures.md)
- [Run the checks that need a real terminal](real-terminal-checks.md)
- [Two tests that cannot fail properly](tests-that-cannot-fail.md)
- [The `unsafe` code has had no dynamic analysis](unsafe-dynamic-analysis.md)

## CI and release

- [No CI job builds a BSD](no-bsd-build.md)
- [Verify the release through the shared actions](release-verification.md)
- [Scope PR CI runs to the jobs a change needs](scope-pr-ci-jobs.md)
