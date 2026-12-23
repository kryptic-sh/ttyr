# Scope PR CI runs to the jobs a change needs

2026-11-28

Asked for by the owner; not started. A pull request runs every check job of
`ci.yml`, whatever files it touches; no workflow filters by path. Run only the
jobs whose inputs changed, judged from the pull request's changed files.

- **How, without a new dependency:** a first job lists the changed files against
  the base (`git diff --name-only`) and maps them to the jobs that need them,
  and the other jobs read its outputs in their `if:`. Changes to `.github/` or
  `Cargo.toml` select everything. A path-filter action such as
  `dorny/paths-filter` would be a new dependency, which is the owner's call.
- **Keep:** pushes to `main`, tags and scheduled runs still run everything. A
  skipped job says why in the run summary rather than passing silently. A job
  skipped by `if:` reports as skipped, so `ci-result` (its `allow-skipped`) and
  any release job's `needs` must tolerate it.
