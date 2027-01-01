# Local device renders

## RustRa1n 0.4.1 artwork · Apache-2.0

Original transparent front elevations for the following filename prefixes, in every bundled finish.

- `iphone5s`, `iphone6`, `iphone6plus`, `iphone8`, `iphone8plus`, `iphonese2`, `iphonexs`, `iphonexsmax`, `iphone14pro`, `iphone14promax`
- `ipodtouch6`, `ipadair`, `ipadair2`, `ipadair3`, `ipadmini2`, `ipadmini3`, `ipadmini4`, `ipadmini5`

Source and model dimensions are in [device-renders.mjs](../../tools/device-renders.mjs).
The artwork is distributed under the [project license](../../../../LICENSE).
To reproduce these PNGs, run `node tools/device-renders.mjs` from the application crate with rsvg-convert installed.
The build uses checked-in images. Display apertures, highlights, button positions and finishes are illustrative.
No Apple photos or third-party artwork are incorporated in these new renders.

Dimensional references include Apple's [5s](https://support.apple.com/en-us/111973), [6 Plus](https://support.apple.com/en-lb/111940), [8 Plus](https://support.apple.com/en-us/111950), [XS](https://support.apple.com/en-us/111881), [XS Max](https://support.apple.com/en-gb/111880), [14 Pro](https://support.apple.com/en-by/111849), [14 Pro Max](https://support.apple.com/en-us/111846), [iPod touch](https://support.apple.com/en-my/112023), [Air 2](https://support.apple.com/en-gu/112017), [Air 3](https://support.apple.com/en-kw/111939), [mini 2](https://support.apple.com/en-mo/112019), [mini 3](https://support.apple.com/en-am/112018), [mini 4](https://support.apple.com/en-is/112002) and [mini 5](https://support.apple.com/en-in/111904) specifications.
The [14 Pro](https://everymac.com/ultimate-mac-lookup/?identify=iPhone15%2C2) and [14 Pro Max](https://everymac.com/ultimate-mac-lookup/?identify=iPhone15%2C3) identifiers are visual-only.

## Existing MIT artwork and historical credits

The iPhone X, XR, 11 family and iPad 8/9 retain existing renders. The unused classic iPad images remain in the source tree. Historical processing notes below refer to earlier releases.

- **Repository:** https://github.com/pixelsign/html5-device-mockups
- **License:** MIT License
- **Copyright:** Copyright (c) 2017, Angelos Arnis, Tomi Hiltunen

## Modifications Made for RustRa1n
- Rendered SVG mockups (`iPhone11ProMax`, `iPhone11Pro`, `iPhone11`, `iPhoneXR`, `iPhoneSE2`, `iPadGen8`, `iPadGen9`) to transparent HiDPI PNGs (`840px` / `760px` height) via `rsvg-convert`.
- Punched out solid screen interiors on legacy PNG mockups (`iPhone5`, `iPhone6`, `iPhone6Plus`, `iPhone7`, `iPhoneXS`, `iPhoneXSMax`, `iPad`, `iPadAir2`) so RustRa1n's dynamic Normal / Recovery / DFU screen state layer renders cleanly behind the hardware bezel without simulating a real phone screen.
- Resized legacy PNGs to consistent HiDPI dimensions and stripped metadata for compact embedding.

## Upstream Credits
Original mockup designers credited by `pixelsign/html5-device-mockups`:
- iPhone 5 / iPad classic / iPhone 6 / iPhone 6 Plus / iPhone 7 / iPad Air 2: Dribbble / Pixeden community freebies listed in upstream `CREDITS.txt`.
- iPhone XS / XS Max: Mockupworld freebie listed in upstream `CREDITS.txt`.
- iPhone XR, 11, 11 Pro, 11 Pro Max, SE (2nd gen), iPad (8th gen), iPad (9th gen): Original front-view vector illustrations authored under MIT in `pixelsign/html5-device-mockups` from published Apple dimension specifications.

## Icon Assets
UI icons in `assets/icons/` are from **Material Symbols Rounded** (`google/material-design-icons`), licensed under the **Apache License, Version 2.0**.

## Rendering in 0.2.0-alpha

Some of the supplied legacy files consist of the rectangular glass area with
transparent margins. RustRa1n adds the case and hardware controls in
`LegacyBezel.qml` and preserves the supplied PNGs. Models with a similar front
may share source artwork, including iPhone 5s and iPod touch 6, iPad Air and
mini families, and iPhone 8 and SE (2nd generation). Mode indicators are
outside the artwork. Colors are best-effort matches to available variants.

## MIT License

Copyright (c) 2017, Angelos Arnis, Tomi Hiltunen

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
