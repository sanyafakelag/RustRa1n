# Device Mockup Assets — Attribution & License

All realistic front-view device frames in this directory are derived from:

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
