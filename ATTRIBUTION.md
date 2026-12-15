# Attribution

Every bundled non-code asset in this repository, with its author, source and license. The rule:
**each asset is covered by a row here in the same change that adds it.**
The original SBS library shares one recursive entry below; its separately sourced resources keep
their own entries and licenses. The code and
original assets are MIT OR Apache-2.0 (see [`LICENSE-MIT`](LICENSE-MIT),
[`LICENSE-APACHE`](LICENSE-APACHE) and [`NOTICE`](NOTICE)); third-party assets must be permissively
licensed and keep their license file next to them. No asset from any commercial product (icons,
images, materials, sample graphs, presets, environments) may ever be added.

| Path | Title | Author | Source | License |
|---|---|---|---|---|
| `assets/app-icon/**` (icons) | MaterialWaraq app icon | Waraq project owner | Waraq Design System | Waraq family artwork, not covered by the code licence ([`WARAQ-NOTICE.md`](WARAQ-NOTICE.md)) |
| `assets/fonts/Inter-*.ttf` | Inter | The Inter Project Authors | https://github.com/rsms/inter | OFL-1.1 (`assets/fonts/OFL-Inter.txt`) |
| `assets/fonts/IBMPlexSansArabic-*.ttf` | IBM Plex Sans Arabic | IBM Corp. | https://github.com/IBM/plex | OFL-1.1 (`assets/fonts/OFL-IBMPlexSansArabic.txt`) |
| `assets/hdr/spiaggia_di_mondello_1k.exr` | Spiaggia di Mondello (1K EXR HDRI) | Andreas Mischok | [Poly Haven](https://polyhaven.com/a/spiaggia_di_mondello) | CC0-1.0 ([license](assets/hdr/LICENSE.txt)) |
| `assets/hdr/monochrome_studio_02_1k.exr` | Monochrome Studio 02 (1K EXR HDRI) | Grzegorz Wronkowski | [Poly Haven](https://polyhaven.com/a/monochrome_studio_02) | CC0-1.0 ([license](assets/hdr/LICENSE.txt)) |
| `assets/hdr/metro_noord_1k.exr` | Metro: Noord (1K EXR HDRI) | Greg Zaal | [Poly Haven](https://polyhaven.com/a/metro_noord) | CC0-1.0 ([license](assets/hdr/LICENSE.txt)) |
| `assets/hdr/brown_photostudio_02_1k.exr` | Brown Photostudio 02 (1K EXR HDRI) | Sergej Majboroda | [Poly Haven](https://polyhaven.com/a/brown_photostudio_02) | CC0-1.0 ([license](assets/hdr/LICENSE.txt)) |
| `crates/nodes/src/atomic/text.rs` (`GLYPHS`) | Single-stroke vector font of the Text node (A–Z, a–z, 0–9, punctuation) | contributors | Original, designed as stroke data in code | MIT OR Apache-2.0 |
| `assets/sbs/` (every `.sbs` package, recursively) | Procedural node, function graph and material library | The contributors | Original work. The project maintainer confirmed authorship of the collection. | MIT OR Apache-2.0 |
| [examples/atomic_sample.sbs](examples/atomic_sample.sbs) | Atomic sample graph | The contributors | [Rust graph generator](crates/engine/src/atomic_sample.rs) and [SBS example writer](crates/engine/examples/atomic_sample.rs) | MIT OR Apache-2.0 |
| `assets/sbs/resources/bluenoise_256.png` | 256 × 256 grayscale blue noise, contributor-supplied PNG | Christoph Peters | [Moments in Graphics](https://momentsingraphics.de/BlueNoise.html); contributor-supplied provenance | CC0-1.0 ([license](assets/sbs/resources/LICENSE_BLUE_NOISE.txt)) |
| `assets/sbs/resources/bluenoise_256_c.exr` | 256 × 256 color blue noise, contributor-supplied EXR conversion | Christoph Peters | [Moments in Graphics](https://momentsingraphics.de/BlueNoise.html); contributor-supplied provenance | CC0-1.0 ([license](assets/sbs/resources/LICENSE_BLUE_NOISE.txt)) |
| `assets/sbs/resources/shuf4_64_32.exr` | 64 × 32 sampling lookup, contributor-supplied EXR | Lukas Hosek and Alexander Wilkie | [Skylight Modelling](https://cgg.mff.cuni.cz/projects/SkylightModelling/); contributor-supplied provenance | BSD-3-Clause ([license](assets/sbs/resources/LICENSE_HOSEK_WILKIE.txt)) |
| `assets/sbs/resources/sun.exr` | 512 × 16 solar coefficient lookup, contributor-supplied RGBA32F EXR | Lukas Hosek and Alexander Wilkie | [Skylight Modelling](https://cgg.mff.cuni.cz/projects/SkylightModelling/), source archive 1.4a identified in EXR metadata | BSD-3-Clause ([license](assets/sbs/resources/LICENSE_HOSEK_WILKIE.txt)) |
| `assets/sbs/resources/scratch_damage.png` | Scratch damage texture | Nick Rose | Original artwork supplied by the contributor; [artist website](https://www.artstation.com/nrose3d) | CC0-1.0 ([license](assets/sbs/resources/LICENSE_NICK_ROSE.txt)) |
| `assets/sbs/resources/leather.png` | Leather texture | Nick Rose | Original artwork supplied by the contributor; [artist website](https://www.artstation.com/nrose3d) | CC0-1.0 ([license](assets/sbs/resources/LICENSE_NICK_ROSE.txt)) |
| `assets/sbs/resources/scratched_metal.png` | Scratched metal texture | Nick Rose | Original artwork supplied by the contributor; [artist website](https://www.artstation.com/nrose3d) | CC0-1.0 ([license](assets/sbs/resources/LICENSE_NICK_ROSE.txt)) |
| `assets/sbs/resources/moss01_bmp.bmp` | Moss texture | Nick Rose | Original artwork supplied by the contributor; [artist website](https://www.artstation.com/nrose3d) | CC0-1.0 ([license](assets/sbs/resources/LICENSE_NICK_ROSE.txt)) |
| `assets/sbs/resources/perm.png` | Horizontal Bar Noise | Nick Rose | Original artwork supplied by the contributor; [artist website](https://www.artstation.com/nrose3d) | CC0-1.0 ([license](assets/sbs/resources/LICENSE_NICK_ROSE.txt)) |

## Third-party assets compiled into the binary

These come from Rust crate dependencies or the optional font build input (not font files
in this repository) and keep their licenses.

| Asset | Used for | Author | Source | License |
|---|---|---|---|---|
| `assets/app-icon/**` (icons) | MaterialWaraq app icon | Waraq project owner | Waraq Design System | Waraq family artwork, not covered by the code licence ([`WARAQ-NOTICE.md`](WARAQ-NOTICE.md)) |
| `assets/fonts/Inter-*.ttf` | Inter | The Inter Project Authors | https://github.com/rsms/inter | OFL-1.1 (`assets/fonts/OFL-Inter.txt`) |
| `assets/fonts/IBMPlexSansArabic-*.ttf` | IBM Plex Sans Arabic | IBM Corp. | https://github.com/IBM/plex | OFL-1.1 (`assets/fonts/OFL-IBMPlexSansArabic.txt`) |
| Phosphor Icons (regular), via the `egui-phosphor` crate (vendored in `vendor/egui-phosphor` for egui 0.37) | Every UI icon (toolbars, panels, node quick-insert buttons) | Phosphor Icons (Helena Zhang, Tobias Fried) | https://phosphoricons.com, https://github.com/amPerl/egui-phosphor | MIT (icons); crate MIT OR Apache-2.0 |
| `assets/icons/phosphor/` (39 regular-weight SVGs, compiled in by `crates/ui-egui/src/app_icons.rs`) | The app's own icons beside the framework catalog: library categories, Explorer rows, 3D view and graph toolbars | Phosphor Icons | https://github.com/phosphor-icons/core v2.1.1 (`@phosphor-icons/core`), copied unchanged | MIT ([`assets/icons/phosphor/LICENSE.txt`](assets/icons/phosphor/LICENSE.txt)) |
| egui default fonts (Ubuntu-Light, Hack, Noto Emoji, emoji-icon-font), via `epaint_default_fonts` | UI text | Canonical / Source Foundry / Google / Jessie Jung | https://github.com/emilk/egui | Ubuntu Font Licence 1.0, MIT + Bitstream Vera License, OFL 1.1, MIT |
| Liberation Mono Regular 2.1.5, from the optional Latin font catalog; exposed as `sbs://resources/LiberationMono-Regular.ttf` | Fallback for missing SBS fonts on native and web builds | Red Hat, Inc.; digitized data Google Corporation (Cousine) | the Liberation Fonts 2.1.5 release | OFL-1.1 (see `NOTICE`); embedded as `sbs://resources/OFL-LiberationMono.txt` and included in [`NOTICE`](NOTICE) for all packages and installers |
