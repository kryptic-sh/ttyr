# Where `CARGO_REGISTRY_TOKEN` lives

2026-12-14

`publish-crates` (`ci.yml`) runs in the `release` environment and reads the
organisation's `CARGO_REGISTRY_TOKEN` secret. The environment has a `v*` tag
deployment policy and holds no secret, and the repository has none of its own
(`gh api`, 2026-12-23).

The owner is asked once for all kryptic-sh repositories, as two recorded
decisions contradict each other. It is neither decided nor done, and there is no
recommendation here, since the question is one for all of them.

- **Move it into the `release` environment** (2026-12-13, the actions
  repository's backlog, "Publish secrets move into each repo's `release`
  environment"): org secrets reach every job. The owner, who holds the value,
  runs `gh secret set CARGO_REGISTRY_TOKEN --env release -R kryptic-sh/ttyr`.
- **Keep it on the organisation** (2026-12-18, hudr's `a71864d`): the key is
  rotated in one place, and the tag policy still gates the job.
