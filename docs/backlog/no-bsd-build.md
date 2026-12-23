# No CI job builds a BSD

2026-12-23

`ci.yml` runs on Linux, macOS and Windows, so nothing builds or tests ttyr on a
BSD. No record says that BSD support is intended. A clippy run for a BSD target
in the Linux job would cover the build; it has not been tried.
