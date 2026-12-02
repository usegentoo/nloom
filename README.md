# nloom

**nloom** is a fast, 60 FPS terminal application written in Rust that blooms any name into an animated 24-bit TrueColor flower.

## Features

- **Smooth 4-Second Bloom Animation**: Starts as a tight bud and gradually opens layer by layer with natural petal uncurling and gentle breeze physics.
- **Sequential Name Weaving**: Every row of the blossom and core spells the entered name cleanly left-to-right, while the stem and leaves spell it from root to tip.
- **8 Botanical Species + Name DNA**: Choose from **Rose**, **Sunflower**, **Sakura**, **Tulip**, **Lotus**, **Daisy**, **Dahlia**, or **Auto (Name DNA)**.
- **Zero-Allocation 60 FPS Renderer**: Pre-allocates the terminal cell grid and frame buffer for flicker-free 24-bit TrueColor output.
- **Live Interactive Controls**: Switch flower species, replay the bloom, or type a new name without leaving the terminal.

## Installation

```bash
make install
```

Or build with Cargo:

```bash
cargo build --release
./target/release/nloom
```

## Usage

```bash
nloom
nloom "Elena"
nloom --type sakura "Elena"
nloom --list
```

## Controls

- `T` / `Right` / `Left` / `1-8`: Switch flower species
- `N`: Enter a new name
- `R`: Replay bloom animation
- `Q` / `Esc`: Quit

## License

MIT
