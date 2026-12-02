use std::env;
use std::f32::consts::{PI, TAU};
use std::fmt::Write as FmtWrite;
use std::io::{self, BufRead, Write};
use std::time::{Duration, Instant};

use crossterm::{
    cursor::{Hide, Show},
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};

const BLOOM_DURATION: f32 = 4.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Species {
    Auto,
    Rose,
    Sunflower,
    Sakura,
    Tulip,
    Lotus,
    Daisy,
    Dahlia,
}

impl Species {
    const ALL: [Species; 8] = [
        Species::Auto,
        Species::Rose,
        Species::Sunflower,
        Species::Sakura,
        Species::Tulip,
        Species::Lotus,
        Species::Daisy,
        Species::Dahlia,
    ];

    fn label(self) -> &'static str {
        match self {
            Species::Auto => "Auto (Name DNA)",
            Species::Rose => "Rose",
            Species::Sunflower => "Sunflower",
            Species::Sakura => "Sakura",
            Species::Tulip => "Tulip",
            Species::Lotus => "Lotus",
            Species::Daisy => "Daisy",
            Species::Dahlia => "Dahlia",
        }
    }

    fn from_input(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "" | "1" | "auto" | "dna" => Some(Species::Auto),
            "2" | "rose" => Some(Species::Rose),
            "3" | "sunflower" | "sun" => Some(Species::Sunflower),
            "4" | "sakura" | "cherry" | "blossom" => Some(Species::Sakura),
            "5" | "tulip" => Some(Species::Tulip),
            "6" | "lotus" | "lily" => Some(Species::Lotus),
            "7" | "daisy" => Some(Species::Daisy),
            "8" | "dahlia" => Some(Species::Dahlia),
            _ => None,
        }
    }

    fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&x| x == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    fn prev(self) -> Self {
        let idx = Self::ALL.iter().position(|&x| x == self).unwrap_or(0);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Cell {
    ch: char,
    r: u8,
    g: u8,
    b: u8,
    bold: bool,
}

impl Cell {
    const EMPTY: Self = Self {
        ch: ' ',
        r: 0,
        g: 0,
        b: 0,
        bold: false,
    };
}

struct FlowerDna {
    name: String,
    species: Species,
    chars: Vec<char>,
    petals: usize,
    layers: usize,
    sharpness: f32,
    base_hue: f32,
    hue_shift: f32,
    saturation: f32,
    core_hue: f32,
    core_sat: f32,
    core_light: f32,
    core_ratio: f32,
    stem_curve: f32,
}

impl FlowerDna {
    fn build(raw_name: &str, species: Species) -> Self {
        let trimmed = raw_name.trim();
        let name = if trimmed.is_empty() {
            "Flora".to_string()
        } else {
            trimmed.to_string()
        };

        let chars: Vec<char> = name.chars().filter(|c| !c.is_whitespace()).collect();
        let chars = if chars.is_empty() {
            vec!['*']
        } else {
            chars
        };

        let h = fnv1a(&name.to_lowercase());
        let tint = (((h >> 24) & 0xFF) as f32 / 255.0 - 0.5) * 18.0;
        let stem_curve = (((h >> 44) & 0xFF) as f32 / 255.0 - 0.5) * 4.2;

        match species {
            Species::Auto => {
                let base_hue = ((h >> 24) % 360) as f32;
                Self {
                    name,
                    species,
                    chars,
                    petals: 5 + (h % 6) as usize,
                    layers: 2 + ((h >> 8) % 2) as usize,
                    sharpness: 0.38 + (((h >> 16) & 0xFF) as f32 / 255.0) * 0.42,
                    base_hue,
                    hue_shift: 18.0 + (((h >> 36) & 0xFF) as f32 / 255.0) * 32.0,
                    saturation: 0.86,
                    core_hue: (base_hue + 145.0) % 360.0,
                    core_sat: 0.92,
                    core_light: 0.56,
                    core_ratio: 0.24,
                    stem_curve,
                }
            }
            Species::Rose => Self {
                name,
                species,
                chars,
                petals: 5,
                layers: 5,
                sharpness: 0.30,
                base_hue: (346.0 + tint * 0.6).rem_euclid(360.0),
                hue_shift: 4.5,
                saturation: 0.90,
                core_hue: 340.0,
                core_sat: 0.95,
                core_light: 0.32,
                core_ratio: 0.14,
                stem_curve: stem_curve * 0.8,
            },
            Species::Sunflower => Self {
                name,
                species,
                chars,
                petals: 20,
                layers: 2,
                sharpness: 1.35,
                base_hue: (44.0 + tint * 0.4).rem_euclid(360.0),
                hue_shift: 6.0,
                saturation: 0.95,
                core_hue: 26.0,
                core_sat: 0.78,
                core_light: 0.24,
                core_ratio: 0.44,
                stem_curve: stem_curve * 0.5,
            },
            Species::Sakura => Self {
                name,
                species,
                chars,
                petals: 5,
                layers: 2,
                sharpness: 0.48,
                base_hue: (342.0 + tint * 0.4).rem_euclid(360.0),
                hue_shift: 8.0,
                saturation: 0.78,
                core_hue: 348.0,
                core_sat: 0.90,
                core_light: 0.48,
                core_ratio: 0.18,
                stem_curve,
            },
            Species::Tulip => Self {
                name,
                species,
                chars,
                petals: 3,
                layers: 1,
                sharpness: 0.50,
                base_hue: (352.0 + tint * 2.2).rem_euclid(360.0),
                hue_shift: 14.0,
                saturation: 0.90,
                core_hue: 48.0,
                core_sat: 0.95,
                core_light: 0.55,
                core_ratio: 0.12,
                stem_curve: stem_curve * 0.4,
            },
            Species::Lotus => Self {
                name,
                species,
                chars,
                petals: 8,
                layers: 4,
                sharpness: 1.15,
                base_hue: (318.0 + tint * 0.7).rem_euclid(360.0),
                hue_shift: 9.0,
                saturation: 0.80,
                core_hue: 48.0,
                core_sat: 0.92,
                core_light: 0.58,
                core_ratio: 0.22,
                stem_curve: stem_curve * 0.35,
            },
            Species::Daisy => Self {
                name,
                species,
                chars,
                petals: 14,
                layers: 1,
                sharpness: 0.95,
                base_hue: (48.0 + tint).rem_euclid(360.0),
                hue_shift: 0.0,
                saturation: 0.22,
                core_hue: 44.0,
                core_sat: 0.96,
                core_light: 0.54,
                core_ratio: 0.28,
                stem_curve,
            },
            Species::Dahlia => Self {
                name,
                species,
                chars,
                petals: 12,
                layers: 6,
                sharpness: 1.25,
                base_hue: (282.0 + tint * 1.8).rem_euclid(360.0),
                hue_shift: 11.0,
                saturation: 0.88,
                core_hue: 42.0,
                core_sat: 0.94,
                core_light: 0.56,
                core_ratio: 0.16,
                stem_curve: stem_curve * 0.6,
            },
        }
    }

    #[inline]
    fn char_at(&self, idx: usize) -> char {
        self.chars[idx % self.chars.len()]
    }
}

struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let mut out = io::stdout();
        let _ = execute!(out, Show, LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}

fn parse_args() -> (Option<String>, Option<Species>) {
    let mut args = env::args().skip(1);
    let mut name_parts = Vec::new();
    let mut species: Option<Species> = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-l" | "--list" => {
                println!("Available flower types:");
                for (i, sp) in Species::ALL.iter().enumerate() {
                    println!("  {}. {}", i + 1, sp.label());
                }
                std::process::exit(0);
            }
            "-h" | "--help" => {
                println!("Usage: nloom [OPTIONS] [NAME]");
                println!("Options:");
                println!("  -t, --type <FLOWER>  Choose flower type (auto, rose, sunflower, sakura, tulip, lotus, daisy, dahlia)");
                println!("  -l, --list           List available flower types");
                std::process::exit(0);
            }
            "-t" | "--type" => {
                if let Some(val) = args.next() {
                    species = Species::from_input(&val);
                }
            }
            _ if arg.starts_with("--type=") => {
                species = Species::from_input(&arg["--type=".len()..]);
            }
            _ => name_parts.push(arg),
        }
    }

    let name = if name_parts.is_empty() {
        None
    } else {
        Some(name_parts.join(" "))
    };
    (name, species)
}

fn main() -> io::Result<()> {
    let (arg_name, arg_species) = parse_args();

    let (initial_name, initial_species) = if let Some(n) = arg_name {
        (n, arg_species.unwrap_or(Species::Auto))
    } else {
        let mut stdin = io::stdin().lock();
        print!("Enter a name to bloom: ");
        io::stdout().flush()?;
        let mut name_line = String::new();
        stdin.read_line(&mut name_line)?;

        let chosen_species = if let Some(sp) = arg_species {
            sp
        } else {
            println!("Flower types: [1] Auto  [2] Rose  [3] Sunflower  [4] Sakura  [5] Tulip  [6] Lotus  [7] Daisy  [8] Dahlia");
            print!("Choose a flower (1-8 or name, Enter for Auto): ");
            io::stdout().flush()?;
            let mut sp_line = String::new();
            stdin.read_line(&mut sp_line)?;
            Species::from_input(&sp_line).unwrap_or(Species::Auto)
        };
        (name_line, chosen_species)
    };

    let mut dna = FlowerDna::build(&initial_name, initial_species);

    terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, Hide)?;
    let _guard = TerminalGuard;

    let mut grid: Vec<Cell> = Vec::new();
    let mut frame_buf = String::with_capacity(65_536);
    let mut start_time = Instant::now();
    let mut editing = false;
    let mut input_buf = String::new();

    loop {
        let frame_start = Instant::now();

        while event::poll(Duration::ZERO)? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                if editing {
                    match key.code {
                        KeyCode::Esc => {
                            editing = false;
                            input_buf.clear();
                        }
                        KeyCode::Enter => {
                            if !input_buf.trim().is_empty() {
                                dna = FlowerDna::build(&input_buf, dna.species);
                                start_time = Instant::now();
                            }
                            editing = false;
                            input_buf.clear();
                        }
                        KeyCode::Backspace => {
                            input_buf.pop();
                        }
                        KeyCode::Char(c) => {
                            if input_buf.chars().count() < 32 {
                                input_buf.push(c);
                            }
                        }
                        _ => {}
                    }
                } else {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => {
                            return Ok(());
                        }
                        KeyCode::Char('r') | KeyCode::Char('R') => {
                            start_time = Instant::now();
                        }
                        KeyCode::Char('n') | KeyCode::Char('N') => {
                            editing = true;
                            input_buf.clear();
                        }
                        KeyCode::Char('t') | KeyCode::Char('T') | KeyCode::Right => {
                            dna = FlowerDna::build(&dna.name, dna.species.next());
                            start_time = Instant::now();
                        }
                        KeyCode::Left => {
                            dna = FlowerDna::build(&dna.name, dna.species.prev());
                            start_time = Instant::now();
                        }
                        KeyCode::Char(c @ '1'..='8') => {
                            if let Some(sp) = Species::from_input(&c.to_string()) {
                                dna = FlowerDna::build(&dna.name, sp);
                                start_time = Instant::now();
                            }
                        }
                        _ => {}
                    }
                }
            }
        }

        let (cols_u16, rows_u16) = terminal::size()?;
        let width = cols_u16 as usize;
        let height = rows_u16 as usize;

        if width >= 20 && height >= 12 {
            grid.resize(width * height, Cell::EMPTY);
            grid.fill(Cell::EMPTY);

            let elapsed = start_time.elapsed().as_secs_f32();
            render_flower(&mut grid, width, height, &dna, elapsed);
            render_hud(&mut grid, width, height, &dna, editing, &input_buf);

            flush_grid(&grid, width, height, &mut frame_buf, &mut stdout)?;
        }

        let spent = frame_start.elapsed();
        let target = Duration::from_millis(16);
        if spent < target {
            std::thread::sleep(target - spent);
        }
    }
}

fn render_flower(grid: &mut [Cell], width: usize, height: usize, dna: &FlowerDna, elapsed: f32) {
    let w = width as f32;
    let h = height as f32;

    let cx = w * 0.5;
    let root_y = h - 4.0;
    let head_cy = (h * 0.40).min(root_y - 6.0).max(5.0);
    let max_radius = (w * 0.22).min((root_y - head_cy) * 0.72).max(5.0);

    let bloom_progress = (elapsed / BLOOM_DURATION).clamp(0.0, 1.0);
    let breeze = (elapsed * 1.45).sin() * (elapsed / 2.5).min(1.0);

    let y_start = head_cy.ceil().max(0.0) as usize;
    let y_end = (root_y.floor() as usize).min(height.saturating_sub(1));

    for y in y_start..=y_end {
        let yf = y as f32;
        let frac = ((root_y - yf) / (root_y - head_cy).max(1.0)).clamp(0.0, 1.0);
        let sway = breeze * frac * frac * 2.6;
        let sx = cx + (frac * PI).sin() * dna.stem_curve + sway;
        let ix = sx.round() as isize;

        let (r, g, b) = hsl_to_rgb(125.0 + frac * 14.0, 0.72, 0.34 + frac * 0.14);
        let ch = dna.char_at(y);
        put_cell(grid, width, height, ix, y as isize, Cell { ch, r, g, b, bold: false });
        if frac < 0.45 {
            put_cell(
                grid,
                width,
                height,
                ix + 1,
                y as isize,
                Cell {
                    ch: dna.char_at(y + 1),
                    r: (r as f32 * 0.8) as u8,
                    g: (g as f32 * 0.8) as u8,
                    b: (b as f32 * 0.8) as u8,
                    bold: false,
                },
            );
        }
    }

    let is_tulip = dna.species == Species::Tulip;
    let leaf_specs = if is_tulip {
        [(0.12_f32, -1.0_f32), (0.20_f32, 1.0_f32)]
    } else {
        [(0.34_f32, -1.0_f32), (0.58_f32, 1.0_f32)]
    };

    for (attach_frac, dir) in &leaf_specs {
        let sway = breeze * attach_frac * attach_frac * 2.6;
        let base_x = cx + (attach_frac * PI).sin() * dna.stem_curve + sway;
        let base_y = root_y - (root_y - head_cy) * attach_frac;
        let leaf_len = if is_tulip {
            max_radius * 1.15
        } else {
            max_radius * 0.78
        };
        let leaf_w = if is_tulip {
            leaf_len * 0.24
        } else {
            leaf_len * 0.34
        };
        let ang = if is_tulip { 0.92_f32 } else { 0.42_f32 };

        let min_x = (base_x - leaf_len * 2.2).floor() as isize;
        let max_x = (base_x + leaf_len * 2.2).ceil() as isize;
        let min_y = (base_y - leaf_len * 1.4).floor() as isize;
        let max_y = (base_y + leaf_len * 0.8).ceil() as isize;

        for py in min_y..=max_y {
            for px in min_x..=max_x {
                let dx = (px as f32 - base_x) * 0.5 * dir;
                let dy = py as f32 - base_y;
                let lx = dx * ang.cos() - dy * ang.sin();
                let ly = dx * ang.sin() + dy * ang.cos();

                if lx >= 0.0 && lx <= leaf_len {
                    let u = lx / leaf_len.max(0.01);
                    let half_w = (u * PI).sin() * leaf_w;
                    if ly.abs() <= half_w {
                        let shade = 0.36 + (1.0 - (ly.abs() / half_w.max(0.01))) * 0.18;
                        let (r, g, b) = hsl_to_rgb(132.0 - u * 12.0, 0.75, shade);
                        let ch_idx = (lx.abs() as usize) + (ly.abs() as usize);
                        put_cell(
                            grid,
                            width,
                            height,
                            px,
                            py,
                            Cell {
                                ch: dna.char_at(ch_idx),
                                r,
                                g,
                                b,
                                bold: ly.abs() < 0.45,
                            },
                        );
                    }
                }
            }
        }
    }

    let head_x = cx + breeze * 2.6;

    if dna.species == Species::Tulip {
        render_tulip_head(grid, width, height, dna, head_x, head_cy, max_radius, bloom_progress, breeze);
        return;
    }

    let bx0 = (head_x - max_radius * 2.3).floor().max(0.0) as usize;
    let bx1 = (head_x + max_radius * 2.3).ceil().min(w - 1.0) as usize;
    let by0 = (head_cy - max_radius * 1.2).floor().max(0.0) as usize;
    let by1 = (head_cy + max_radius * 1.2).ceil().min(h - 1.0) as usize;

    for layer in 0..dna.layers {
        let layer_f = layer as f32;
        let step = if dna.layers > 3 { 0.14 } else { 0.24 };
        let layer_scale = 1.0 - layer_f * step;

        let layer_norm = if dna.layers > 1 {
            layer_f / (dna.layers - 1) as f32
        } else {
            0.0
        };
        let start_t = layer_norm * 0.28;
        let end_t = 0.78 + layer_norm * 0.22;
        let local_t = ((bloom_progress - start_t) / (end_t - start_t)).clamp(0.0, 1.0);
        let open_t = smootherstep(local_t);

        let bud_scale = 0.16 + 0.84 * open_t;
        let unfurl_twist = (1.0 - open_t) * 0.75 * if layer % 2 == 0 { 1.0 } else { -1.0 };
        let petal_flare = 0.18 + 0.82 * open_t;

        let spiral_offset = if dna.species == Species::Rose {
            layer_f * 0.72
        } else {
            layer_f * (PI / dna.petals as f32)
        };
        let rot_offset = spiral_offset + unfurl_twist + breeze * 0.06 * (layer_f + 1.0);
        let layer_hue = (dna.base_hue + layer_f * dna.hue_shift) % 360.0;

        for y in by0..=by1 {
            for x in bx0..=bx1 {
                let dx = (x as f32 - head_x) * 0.5;
                let dy = y as f32 - head_cy;
                let dist = (dx * dx + dy * dy).sqrt();
                let angle = dy.atan2(dx) + rot_offset;

                let phase = angle * dna.petals as f32;
                let mut wave = (phase.cos() * 0.5 + 0.5).powf(dna.sharpness);

                if dna.species == Species::Sakura && wave > 0.86 {
                    let notch = ((wave - 0.86) / 0.14).powi(2) * 0.24 * open_t;
                    wave = (wave - notch).max(0.0);
                }

                let inner_floor = match dna.species {
                    Species::Sunflower => 0.42,
                    Species::Daisy => 0.28,
                    Species::Rose => 0.44,
                    _ => 0.34,
                };
                let effective_wave = 0.5 * (1.0 - petal_flare) + wave * petal_flare;
                let r_petal =
                    max_radius * layer_scale * bud_scale * (inner_floor + (1.0 - inner_floor) * effective_wave);

                if dist <= r_petal {
                    let u = dist / r_petal.max(0.001);
                    let is_tip = u > 0.86;
                    let is_ridge = wave > 0.88 && open_t > 0.35;

                    let base_l = if dna.species == Species::Daisy {
                        if is_tip { 0.94 } else { 0.76 + u * 0.16 }
                    } else if dna.species == Species::Sakura {
                        if is_tip { 0.88 } else { 0.62 + u * 0.22 }
                    } else if dna.species == Species::Rose {
                        if is_tip { 0.68 } else { 0.28 + u * 0.30 }
                    } else if is_tip {
                        0.72
                    } else if is_ridge {
                        0.46 + u * 0.22
                    } else {
                        0.36 + u * 0.24
                    };

                    let lightness = base_l * (0.78 + 0.22 * open_t);
                    let (r, g, b) = hsl_to_rgb(layer_hue + u * 12.0, dna.saturation, lightness);

                    let char_idx = if is_ridge {
                        dist.round() as usize
                    } else {
                        let sector = (((angle + PI) / TAU) * (dna.petals * 3) as f32) as usize;
                        sector + (dist.round() as usize)
                    };

                    grid[y * width + x] = Cell {
                        ch: dna.char_at(char_idx),
                        r,
                        g,
                        b,
                        bold: (is_tip || is_ridge) && open_t > 0.25,
                    };
                }
            }
        }
    }

    let core_open = smootherstep(((bloom_progress - 0.35) / 0.65).clamp(0.0, 1.0));
    let core_r = max_radius * dna.core_ratio * (0.10 + 0.90 * core_open);
    if core_r > 0.2 {
        for y in by0..=by1 {
            for x in bx0..=bx1 {
                let dx = (x as f32 - head_x) * 0.5;
                let dy = y as f32 - head_cy;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist <= core_r {
                    let u = dist / core_r.max(0.001);
                    let angle = dy.atan2(dx);
                    let spiral = ((angle * 3.0 + dist * 2.4).abs()) as usize;
                    let light = if dna.species == Species::Sunflower {
                        dna.core_light + ((angle * 8.0).sin() * (dist * 3.0).cos()).abs() * 0.16
                    } else {
                        dna.core_light + (1.0 - u) * 0.20
                    };
                    let (r, g, b) = hsl_to_rgb(dna.core_hue + u * 18.0, dna.core_sat, light);
                    grid[y * width + x] = Cell {
                        ch: dna.char_at(spiral),
                        r,
                        g,
                        b,
                        bold: true,
                    };
                }
            }
        }
    }

    if elapsed > 3.2 {
        let sparkle_alpha = ((elapsed - 3.2) / 1.0).min(1.0);
        let count = dna.chars.len().min(8);
        for i in 0..count {
            let fi = i as f32;
            let phase = elapsed * (0.9 + (i % 3) as f32 * 0.25) + fi * 1.7;
            let orbit_r = max_radius * (1.15 + (i % 3) as f32 * 0.18);
            let px = (head_x + phase.cos() * orbit_r * 2.0).round() as isize;
            let py = (head_cy + (phase * 0.7).sin() * orbit_r * 0.85 - (phase.sin().abs() * 1.5)).round() as isize;
            let twinkle = (phase * 2.3).sin() * 0.5 + 0.5;
            if twinkle > 0.35 {
                let (r, g, b) = hsl_to_rgb(
                    (dna.core_hue + fi * 25.0) % 360.0,
                    0.85,
                    0.45 + twinkle * 0.35 * sparkle_alpha,
                );
                put_cell(
                    grid,
                    width,
                    height,
                    px,
                    py,
                    Cell {
                        ch: dna.char_at(i),
                        r,
                        g,
                        b,
                        bold: twinkle > 0.75,
                    },
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_tulip_head(
    grid: &mut [Cell],
    width: usize,
    height: usize,
    dna: &FlowerDna,
    head_x: f32,
    head_cy: f32,
    max_radius: f32,
    bloom_progress: f32,
    breeze: f32,
) {
    let open_t = smootherstep(bloom_progress);
    let size_t = 0.18 + 0.82 * open_t;

    let cup_h = max_radius * 1.15 * size_t;
    let cup_w = max_radius * (0.42 + 0.32 * open_t) * size_t;
    let open_spread = 0.02 + 0.36 * open_t;

    let lobes = [
        (-cup_w * 0.42 * open_t, -open_spread + breeze * 0.04, 0.94_f32, -8.0_f32, 0.44_f32),
        (cup_w * 0.42 * open_t, open_spread + breeze * 0.04, 0.94_f32, 8.0_f32, 0.44_f32),
        (0.0, breeze * 0.03, 1.0_f32, 0.0_f32, 0.52_f32),
    ];

    let bx0 = (head_x - max_radius * 2.5).floor().max(0.0) as usize;
    let bx1 = (head_x + max_radius * 2.5).ceil().min((width - 1) as f32) as usize;
    let by0 = (head_cy - max_radius * 1.5).floor().max(0.0) as usize;
    let by1 = (head_cy + max_radius * 1.3).ceil().min((height - 1) as f32) as usize;

    for (lobe_idx, (ox, tilt, scale, hue_off, base_light)) in lobes.iter().enumerate() {
        let lh = cup_h * scale;
        let lw = cup_w * 0.62 * scale;
        let cx = head_x + ox * 2.0;
        let cy = head_cy + cup_h * 0.1;

        for y in by0..=by1 {
            for x in bx0..=bx1 {
                let dx = (x as f32 - cx) * 0.5;
                let dy = y as f32 - cy;
                let rx = dx * tilt.cos() - dy * tilt.sin();
                let ry = dx * tilt.sin() + dy * tilt.cos();

                let v = ry / lh.max(0.01);
                if (-1.0..=0.85).contains(&v) {
                    let profile = if v < 0.0 {
                        (1.0 + v).powf(0.62)
                    } else {
                        (1.0 - (v / 0.85).powi(2)).max(0.0).sqrt()
                    };
                    let half_w = lw * profile;
                    if rx.abs() <= half_w {
                        let edge = 1.0 - (rx.abs() / half_w.max(0.01));
                        let tip_glow = ((-v).max(0.0)).powi(2) * 0.18 * open_t;
                        let light = (base_light + edge * 0.14 + tip_glow) * (0.78 + 0.22 * open_t);
                        let (r, g, b) = hsl_to_rgb(dna.base_hue + hue_off - v * 10.0, dna.saturation, light);
                        let char_idx = x + y + lobe_idx;
                        put_cell(
                            grid,
                            width,
                            height,
                            x as isize,
                            y as isize,
                            Cell {
                                ch: dna.char_at(char_idx),
                                r,
                                g,
                                b,
                                bold: (v < -0.65 || rx.abs() > half_w * 0.82) && open_t > 0.25,
                            },
                        );
                    }
                }
            }
        }
    }
}

fn render_hud(
    grid: &mut [Cell],
    width: usize,
    height: usize,
    dna: &FlowerDna,
    editing: bool,
    input_buf: &str,
) {
    let label = format!("~ {} • {} ~", dna.name, dna.species.label());
    let label_len = label.chars().count();
    let root_y = height.saturating_sub(3);
    let start_x = width.saturating_sub(label_len) / 2;
    let (lr, lg, lb) = hsl_to_rgb(dna.base_hue, 0.80, 0.72);

    for (i, ch) in label.chars().enumerate() {
        put_cell(
            grid,
            width,
            height,
            (start_x + i) as isize,
            root_y as isize,
            Cell {
                ch,
                r: lr,
                g: lg,
                b: lb,
                bold: true,
            },
        );
    }

    let status = if editing {
        format!("New name: {}_   [Enter: Bloom | Esc: Cancel]", input_buf)
    } else {
        "[T / ←→ / 1-8] Flower   [N] Name   [R] Re-bloom   [Q] Quit".to_string()
    };

    let status_len = status.chars().count();
    let sx = width.saturating_sub(status_len) / 2;
    let sy = height.saturating_sub(1);
    for (i, ch) in status.chars().enumerate() {
        put_cell(
            grid,
            width,
            height,
            (sx + i) as isize,
            sy as isize,
            Cell {
                ch,
                r: 145,
                g: 155,
                b: 165,
                bold: editing,
            },
        );
    }
}

#[inline]
fn put_cell(grid: &mut [Cell], width: usize, height: usize, x: isize, y: isize, cell: Cell) {
    if x >= 0 && y >= 0 && (x as usize) < width && (y as usize) < height {
        grid[(y as usize) * width + (x as usize)] = cell;
    }
}

fn flush_grid(
    grid: &[Cell],
    width: usize,
    height: usize,
    buf: &mut String,
    stdout: &mut io::Stdout,
) -> io::Result<()> {
    buf.clear();
    buf.push_str("\x1b[H");

    let mut last_style: Option<(u8, u8, u8, bool)> = None;

    for y in 0..height {
        let row = &grid[y * width..(y + 1) * width];
        for cell in row {
            if cell.ch == ' ' {
                if last_style.is_some() {
                    buf.push_str("\x1b[0m");
                    last_style = None;
                }
                buf.push(' ');
            } else {
                let style = (cell.r, cell.g, cell.b, cell.bold);
                if last_style != Some(style) {
                    if cell.bold {
                        let _ = write!(buf, "\x1b[1;38;2;{};{};{}m", cell.r, cell.g, cell.b);
                    } else {
                        let _ = write!(buf, "\x1b[0;38;2;{};{};{}m", cell.r, cell.g, cell.b);
                    }
                    last_style = Some(style);
                }
                buf.push(cell.ch);
            }
        }
        if y + 1 < height {
            buf.push_str("\r\n");
        }
    }

    if last_style.is_some() {
        buf.push_str("\x1b[0m");
    }

    let mut lock = stdout.lock();
    lock.write_all(buf.as_bytes())?;
    lock.flush()
}

#[inline]
fn smootherstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn fnv1a(s: &str) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (u8, u8, u8) {
    let h = ((h % 360.0) + 360.0) % 360.0;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c * 0.5;
    let (r1, g1, b1) = match h as u32 {
        0..=59 => (c, x, 0.0),
        60..=119 => (x, c, 0.0),
        120..=179 => (0.0, c, x),
        180..=239 => (0.0, x, c),
        240..=299 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (
        ((r1 + m).clamp(0.0, 1.0) * 255.0) as u8,
        ((g1 + m).clamp(0.0, 1.0) * 255.0) as u8,
        ((b1 + m).clamp(0.0, 1.0) * 255.0) as u8,
    )
}
