# Verify the release through the shared actions

2026-12-14

`ci.yml`'s `preflight`, `github-release` and `publish-crates` jobs (the last
with its crates.io confirm step) release through kryptic-sh/actions. `v0.3.1` is
the first tag to go through them; on 2026-12-23 its run (51357357227) had not
reached the release jobs.

Closes when one release has gone out through them: the changelog section is the
release's notes, the release is not marked a prerelease, the version is on
crates.io, the confirm step passed and `tag-release-status` was green on the
tag.
