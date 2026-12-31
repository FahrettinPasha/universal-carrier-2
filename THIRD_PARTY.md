# Third-party notices

## Code
- Parts of the surface lighting and shadow code are adapted from **three.js** (MIT). Full text below.
- Rust crates: `ash` (MIT OR Apache-2.0), `libloading` (ISC), `anyhow`, `bytemuck`, `memmap2`, `rayon`, `serde_json` (MIT and/or Apache-2.0 family). Exact versions are in `Cargo.lock`.

```
The MIT License

Copyright © 2010-2026 three.js authors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
```

## Assets visible in `docs/crowd.jpg`
Apart from the heads, rocks and shrubs listed below, no 3D models or textures are included in this repository. The picture was rendered with:
- Rocketbox avatars, © 2020 Microsoft (MIT)
- 100STYLE motion capture (CC BY 4.0)
- "Vest Armor Holster" by 00amza, "Old Soviet Backpack" by TwilightFox (CC BY)
- Terrain: Copernicus DEM GLO-30 (© DLR, Airbus, EU/ESA) and Sentinel-2 cloudless 2016 by EOX (CC BY 4.0)

## Scanned rocks and shrubs in `kopru/tarama/`
`kaya.bin` and `cali.bin` are simplified copies of models from **Poly Haven** (CC0), prepared with `arac/tarama.py` and `arac/cali.py`.

## Human heads in `kopru/bas/`
`b1.glb` to `b7.glb` are the head, neck and facial bones of seven avatars (Military_Male_02, Military_Male_05, Male_Adult_01 to 04 and 06) from the **Microsoft Rocketbox Avatar Library**, extracted and subdivided with `arac/bas/bas_yap.py`; the hair of `b4` to `b7` is shortened with `arac/bas/tiras.py`. The run cycles in `kopru/kosu_veri.js` come from the same library (`m_run_*` clips). Copyright (c) 2020 Microsoft Corporation, MIT License (same text as above).
