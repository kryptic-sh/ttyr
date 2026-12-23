# 08 — Adoption

Move the rest of the kryptic-sh terminal apps off crossterm and retire the fork.
tmxr and hjkl read their input through ttyr already
([consumers](../design.md#consumers)). Left, in the order the work unblocks:

1. **gpur**. Besides crossterm it uses `hjkl-kitty`, the last hjkl crate on
   crossterm. ttyr's `KeyEvent::normalize_legacy` replaces that crate's
   normalising and the restore guard its flag push and pop, and `hjkl-kitty` is
   deleted once nothing uses it (settled with hjkl's session, 2026-11-09).
2. **The other apps**, each surveyed first: hodl, hrdr, inbx, sqeel and tikr
   depend on crossterm directly (their manifests, 2026-12-23).
   - hrdr has its own plan (`docs/plan/30-ttyr-migration.md` in hrdr).
   - inbx and hrdr read with crossterm's async `EventStream`, and ttyr has no
     async reader ([not provided](../design.md#not-provided-yet)). hrdr's plan
     runs a `Reader` on a thread of its own instead.
   - buffr is no terminal app, but `buffr-modal` takes crossterm's key types.
3. **The `kryptic-sh/crossterm` fork** is archived once nothing depends on it.
   tmxr, which patched it in, no longer does; the fork is not archived yet
   (2026-12-23).

Each port is its own change in its own repository, tested there; ttyr releases
the version it needs first.
