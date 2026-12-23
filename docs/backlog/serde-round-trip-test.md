# Test the `serde` feature

2026-11-11

Nothing serializes an `Event` and reads it back: `cargo test --all-features`
only compiles the derives. tmxr sends `Event`s between its client and server
with this feature.

A round trip needs a format crate as a dev-dependency, which is the owner's
call. Options:

- `postcard`.
- `serde_json`.
- Add neither: the derives stay untested.

Recommendation (not an answer): `postcard`, because `tmxr-proto` encodes its
messages with it, and `Event`'s docs name it as a format where the order of
variants and fields is the encoding.
