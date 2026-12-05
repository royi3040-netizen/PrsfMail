# PrsfMail app icon

A **sky-blue outline envelope on a dark navy rounded tile** (`#0F172A`, `#38BDF8`): design 6 of the
20 drawn for PrsfMail, chosen by its owner. It was drawn by hand as SVG vectors for PrsfMail (not
traced, nothing copied from another product's icon), under the project's licence (MIT OR Apache-2.0).
MailCraft's original icon (an envelope that is also a calendar page, design: Martin Ball) stays in
`alternates/` and `alternates/gen.py`.

## Mail file icon

`prsfmail-document.svg` → `prsfmail-document.ico`: the icon of mail files (`.eml`, `.mbox`,
`.mailcraft`), a page with a folded corner and the app icon's envelope. `apps/mailcraft/build.rs`
embeds it in the exe as icon resource 2, and `packaging/windows/mailcraft.wxs` points those file
types at it (`IconIndex="-2"`). Calendar and contact files keep the app icon.

## Files

| Path | What |
|---|---|
| `source/mailcraft.svg` | The source: everything else here is written from it |
| `alternates/calmail-{teal,violet,sunset,green,graphite}.svg` | MailCraft's original icon in other colour schemes, not used |
| `alternates/gen.py` | Writes every scheme, blue included, from one template and a palette per scheme |
| `hicolor/` | Linux: PNGs from 16 to 512 px, and the SVG as the scalable icon |
| `mailcraft.ico` | Windows: 16 to 256 px |
| `mailcraft.icns`, `mailcraft-macos-512.png` | macOS, on Apple's 824/1024 grid |
| `mailcraft-1024.png` | The icon at 1024 px |
| `apps/mailcraft-android/app/src/main/res/` (`mipmap-anydpi/ic_launcher.xml`, `drawable/ic_launcher_*.xml`, `drawable/ic_notification.xml`) | Android: the adaptive launcher icon (the tile behind, the sheets and the page in front within the 66 dp safe circle, the page alone in one colour for themed icons) and the status-bar icon (the page in white), the source's shapes written by hand as Android vectors |

## Geometry

The tile is fitted to the canvas, whatever margin the SVG keeps round it (the bounding box of
what it draws, made square about its centre); the scalable icon's `viewBox` is set to the same
square. The macOS files keep Apple's margin (an 824 px body on a 1024 px canvas). The 16, 24, 32
and 48 px files show the drawing a little closer inside the same rounded tile (1.14, 1.08, 1.08
and 1.04 times), so the page and its envelope still read.

## Changing it

Edit `source/mailcraft.svg` (or the template in `alternates/gen.py`, then copy its blue output
there), then:

```sh
cargo xtask icon
```

It renders the SVG with `resvg`, a pure-Rust renderer that only xtask depends on, and writes every
file above. Commit what changed; each file has its row in `ATTRIBUTION.md`. The Android vectors are
not written by it: a change to the drawing is copied into them by hand (their path data is the
source's own, in its coordinates, placed by a group's scale and offset).
