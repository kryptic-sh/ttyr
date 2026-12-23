# `TtyrBackend` does not build with `scrolling-regions`

2026-11-10

ratatui-core puts `scroll_region_up` and `scroll_region_down` behind its
`scrolling-regions` feature, without default bodies, so a backend has to
implement them once any crate in the build turns it on. `TtyrBackend` does not.
None of the apps' manifests turns the feature on (2026-12-23).

It takes a `scrolling-regions` feature in ttyr that forwards to ratatui-core's,
as ratatui-crossterm has, and the two methods on `SetScrollRegion`.
