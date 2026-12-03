# nloom

A 60 FPS TrueColor terminal application written in Rust that blooms any name into an animated, 3D-shaded botanical flower crafted from the letters of that name.

## Features

- **Bud-to-Bloom Time-Lapse:** Flowers start as an upright closed bud cradled by green calyx sepals that peel back over 4 seconds as outer and inner petal tiers unfurl in a natural wave.
- **3D-Sculpted Petals:** Every petal is rasterized back-to-front with cross-petal pillow curvature, basal throat shadows, directional lighting, subtle veining, and bright edge highlights.
- **Deterministic Name DNA:** In **Auto** mode, an FNV-1a hash of the name deterministically shapes petal count, layers, hue shifts, tip geometry, complementary core colors, and stem curvature.
- **Living Aura & Floating Particles:** Framed by a soft breathing glow halo, harmonic pollen dust motes, twinkling starlight glints (`✦`, `✧`, `·`), and rising name-letter embers drifting in a gentle breeze.
- **Zero-Flicker 60 FPS Rendering:** Uses run-length style batching over 24-bit ANSI TrueColor escape sequences on the alternate screen buffer.

## Flower Types

| # | Type | CLI Flag | Botanical Details |
| :- | :--- | :--- | :--- |
| `1` | **Auto (Name DNA)** | `auto` | Procedural species uniquely derived from the input name |
| `2` | **Rose** | `rose` | Golden-angle (`137.5°`) spiraled velvet petals, stem thorns, and furled bud heart |
| `3` | **Sunflower** | `sunflower` | Vogel Fibonacci spiral seed disk with two staggered rings of golden ray florets |
| `4` | **Sakura** | `sakura` | Five heart-notched blush petals fading to white tips around golden stamens |
| `5` | **Tulip** | `tulip` | Six overlapping outer and inner tepals forming a backlit cup with S-curved leaves |
| `6` | **Lotus** | `lotus` | Four tiers of pointed petals opening around a golden seed receptacle |
| `7` | **Daisy** | `daisy` | Layered ivory rays with soft basal shading around a domed golden button core |
| `8` | **Dahlia** | `dahlia` | Six geometric tiers of cupped, pointed petals |

## Installation

### Prerequisites

- **Rust toolchain** (`cargo` and `rustc` 2021 edition or newer)
- A **TrueColor (24-bit) terminal** (Kitty, Alacritty, WezTerm, Ghostty, iTerm2, Windows Terminal, or GNOME Terminal) with UTF-8 support

### Build & Install

```bash
git clone https://github.com/YOUR_USERNAME/nloom.git
cd nloom
cargo build --release
mkdir -p ~/.local/bin
cp target/release/nloom ~/.local/bin/nloom
```

Ensure `~/.local/bin` is in your `PATH`, or install directly with `cargo install --path .`.

## Usage

Run interactively with prompts:

```bash
nloom
```

Or pass a name and flower type directly:

```bash
nloom "Elena"
nloom -t sakura "Hana"
nloom --type=rose "Julian"
```

### CLI Options

```text
Usage: nloom [OPTIONS] [NAME]

Options:
  -t, --type <FLOWER>  Choose flower type (auto, rose, sunflower, sakura, tulip, lotus, daisy, dahlia)
  -l, --list           List available flower types
  -h, --help           Print help information
```

## Interactive Controls

| Key | Action |
| :--- | :--- |
| `T` / `→` | Next flower type |
| `←` | Previous flower type |
| `1` – `8` | Switch directly to flower type 1–8 |
| `N` | Type a new name (`Enter` to bloom, `Esc` to cancel) |
| `R` | Replay the bud-to-bloom animation |
| `Q` / `Esc` | Quit and restore terminal |

## License

MIT
