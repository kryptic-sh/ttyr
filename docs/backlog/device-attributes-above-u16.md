# Device attributes above 65535 are lost

2026-11-11

A DA1 or DA2 answer with a value above 65535 decodes as `Event::Unknown`: `flat`
(`src/event/decoder/csi.rs`) narrows each parameter to `u16`, so the whole
report is lost. A terminal whose DA2 version field is large would hit it (foot
packs major, minor and patch into one number; whether any shipped terminal's
value exceeds `u16` was not checked). Verified by running with a 5-digit
version.

Options:

- `Vec<u32>` in `Report::SecondaryDeviceAttributes` and
  `PrimaryDeviceAttributes`: a change to public types, so a breaking release.
  tmxr's attach probe keeps the first DA2 value, so it changes with it.
- Cap each value at `u16::MAX` in `flat`: no type change, and the value is
  wrong.
- Keep as is: the report is lost.

Recommendation (not an answer): `Vec<u32>`, because it is the only option that
delivers the correct value: `parse_params` already reads each one as `u32`.
