# 09 — CI on the shared actions

`.github/workflows/ci.yml` runs its checks and its release through
kryptic-sh/actions, pinned by commit with a `# vX.Y.Z` comment that Dependabot's
`github-actions` ecosystem bumps (`.github/dependabot.yml`). The org's migration
plan is `docs/plan/06-migration.md` in that repo.

- **Checks:** `rust-checks` in one job per OS (clippy and the tests on each;
  fmt, cargo-deny, cargo-audit and cargo-machete on Linux), with a plain
  `cargo test` after it for the tests that share one process's state;
  `rust-setup` for the fuzz replay and `cargo package`. `fuzz.yml` is not part
  of it.
- **Release, on a `v*` tag only:** `preflight` (tag against `Cargo.toml`,
  `github-release` dry run), `github-release`, then `crates-publish` in the
  `release` environment, then a crates.io check. `rehearse-release` runs the
  `github-release` and `crates-publish` dry runs on main. `ci-result` and
  `tag-release-status` are the verdict jobs.

Status: written, unverified until a tag goes out (see `docs/backlog.md`). Done
when one release has gone out through it: the crates.io confirm step passed and
`tag-release-status` was green on the tag.
