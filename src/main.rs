use std::env;
use std::f32::consts::PI;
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
const GOLDEN_ANGLE: f32 = 2.399_963_2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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
    tip_point: f32,
    notch: f32,
    width_ratio: f32,
    base_hue: f32,
    tip_hue_shift: f32,
    layer_hue_shift: f32,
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

        let chars: Vec<char> = name.chars().collect();
        let chars = if chars.is_empty() {
            vec!['*']
        } else {
            chars
        };

        let h = fnv1a(&name.to_lowercase());
        let tint = (((h >> 24) & 0xFF) as f32 / 255.0 - 0.5) * 16.0;
        let stem_curve = (((h >> 44) & 0xFF) as f32 / 255.0 - 0.5) * 4.0;

        match species {
            Species::Auto => {
                let base_hue = ((h >> 24) % 360) as f32;
                let petals = 5 + (h % 6) as usize;
                let tip_point = (((h >> 16) & 0xFF) as f32 / 255.0).powf(1.1);
                let notch = if tip_point < 0.35 && (h >> 12) & 1 == 1 {
                    0.75
                } else {
                    0.0
                };
                Self {
                    name,
                    species,
                    chars,
                    petals,
                    layers: 3 + ((h >> 8) % 2) as usize,
                    tip_point,
                    notch,
                    width_ratio: (2.8 / petals as f32).clamp(0.24, 0.58),
                    base_hue,
                    tip_hue_shift: 14.0 + (((h >> 36) & 0xFF) as f32 / 255.0) * 18.0,
                    layer_hue_shift: 10.0,
                    saturation: 0.86,
                    core_hue: (base_hue + 148.0) % 360.0,
                    core_sat: 0.92,
                    core_light: 0.56,
                    core_ratio: 0.22,
                    stem_curve,
                }
            }
            Species::Rose => Self {
                name,
                species,
                chars,
                petals: 5,
                layers: 5,
                tip_point: 0.08,
                notch: 0.0,
                width_ratio: 0.56,
                base_hue: (346.0 + tint * 0.5).rem_euclid(360.0),
                tip_hue_shift: 8.0,
                layer_hue_shift: -3.5,
                saturation: 0.90,
                core_hue: 342.0,
                core_sat: 0.95,
                core_light: 0.30,
                core_ratio: 0.13,
                stem_curve: stem_curve * 0.8,
            },
            Species::Sunflower => Self {
                name,
                species,
                chars,
                petals: 18,
                layers: 2,
                tip_point: 0.92,
                notch: 0.0,
                width_ratio: 0.19,
                base_hue: (44.0 + tint * 0.35).rem_euclid(360.0),
                tip_hue_shift: 7.0,
                layer_hue_shift: 4.0,
                saturation: 0.95,
                core_hue: 26.0,
                core_sat: 0.80,
                core_light: 0.24,
                core_ratio: 0.43,
                stem_curve: stem_curve * 0.5,
            },
            Species::Sakura => Self {
                name,
                species,
                chars,
                petals: 5,
                layers: 2,
                tip_point: 0.05,
                notch: 0.95,
                width_ratio: 0.54,
                base_hue: (342.0 + tint * 0.35).rem_euclid(360.0),
                tip_hue_shift: 6.0,
                layer_hue_shift: 4.0,
                saturation: 0.76,
                core_hue: 348.0,
                core_sat: 0.90,
                core_light: 0.46,
                core_ratio: 0.14,
                stem_curve,
            },
            Species::Tulip => Self {
                name,
                species,
                chars,
                petals: 6,
                layers: 2,
                tip_point: 0.36,
                notch: 0.0,
                width_ratio: 0.46,
                base_hue: (350.0 + tint * 2.0).rem_euclid(360.0),
                tip_hue_shift: 16.0,
                layer_hue_shift: 6.0,
                saturation: 0.90,
                core_hue: 48.0,
                core_sat: 0.95,
                core_light: 0.54,
                core_ratio: 0.12,
                stem_curve: stem_curve * 0.4,
            },
            Species::Lotus => Self {
                name,
                species,
                chars,
                petals: 8,
                layers: 4,
                tip_point: 0.88,
                notch: 0.0,
                width_ratio: 0.34,
                base_hue: (322.0 + tint * 0.6).rem_euclid(360.0),
                tip_hue_shift: -10.0,
                layer_hue_shift: 5.0,
                saturation: 0.78,
                core_hue: 48.0,
                core_sat: 0.92,
                core_light: 0.58,
                core_ratio: 0.21,
                stem_curve: stem_curve * 0.35,
            },
            Species::Daisy => Self {
                name,
                species,
                chars,
                petals: 16,
                layers: 2,
                tip_point: 0.32,
                notch: 0.0,
                width_ratio: 0.20,
                base_hue: (48.0 + tint * 0.8).rem_euclid(360.0),
                tip_hue_shift: 0.0,
                layer_hue_shift: 2.0,
                saturation: 0.18,
                core_hue: 44.0,
                core_sat: 0.96,
                core_light: 0.54,
                core_ratio: 0.26,
                stem_curve,
            },
            Species::Dahlia => Self {
                name,
                species,
                chars,
                petals: 12,
                layers: 6,
                tip_point: 0.74,
                notch: 0.0,
                width_ratio: 0.27,
                base_hue: (286.0 + tint * 1.6).rem_euclid(360.0),
                tip_hue_shift: 14.0,
                layer_hue_shift: 6.5,
                saturation: 0.88,
                core_hue: 42.0,
                core_sat: 0.94,
                core_light: 0.56,
                core_ratio: 0.14,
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

struct PetalSpec {
    angle: f32,
    length: f32,
    half_width: f32,
    base_offset: f32,
    hue: f32,
    tip_hue_shift: f32,
    sat: f32,
    base_light: f32,
    open_t: f32,
    tip_point: f32,
    notch: f32,
    is_daisy: bool,
    is_sakura: bool,
}

fn render_flower(grid: &mut [Cell], width: usize, height: usize, dna: &FlowerDna, elapsed: f32) {
    let w = width as f32;
    let h = height as f32;

    let cx = w * 0.5;
    let root_y = h - 4.0;
    let head_cy = (h * 0.40).min(root_y - 6.0).max(5.0);
    let max_radius = (w * 0.23).min((root_y - head_cy) * 0.74).max(5.0);

    let bloom_progress = (elapsed / BLOOM_DURATION).clamp(0.0, 1.0);
    let open_global = smootherstep(bloom_progress);
    let breeze = (elapsed * 1.4).sin() * (elapsed / 2.2).min(1.0);
    let head_x = cx + breeze * 2.4;

    let bud_drop = if dna.species == Species::Tulip {
        0.0
    } else {
        max_radius * 0.24 * (1.0 - open_global)
    };
    let aura_cy = head_cy + bud_drop;

    // 0. Soft Botanical Glow Halo & Surrounding Particles (background layer)
    render_flower_aura(
        grid,
        width,
        height,
        dna,
        head_x,
        aura_cy,
        max_radius,
        open_global,
        breeze,
        elapsed,
    );

    // 1. Stem: spells the name sequentially from top to bottom
    let y_start = head_cy.ceil().max(0.0) as usize;
    let y_end = (root_y.floor() as usize).min(height.saturating_sub(1));

    for y in y_start..=y_end {
        let yf = y as f32;
        let frac = ((root_y - yf) / (root_y - head_cy).max(1.0)).clamp(0.0, 1.0);
        let sway = breeze * frac * frac * 2.4;
        let sx = cx + (frac * PI).sin() * dna.stem_curve + sway;
        let ix = sx.round() as isize;

        let (r, g, b) = hsl_to_rgb(126.0 + frac * 14.0, 0.72, 0.32 + frac * 0.16);
        let ch = dna.char_at(y.saturating_sub(y_start));
        put_cell(grid, width, height, ix, y as isize, Cell { ch, r, g, b, bold: frac > 0.85 });

        if frac < 0.55 {
            put_cell(
                grid,
                width,
                height,
                ix + 1,
                y as isize,
                Cell {
                    ch,
                    r: (r as f32 * 0.76) as u8,
                    g: (g as f32 * 0.76) as u8,
                    b: (b as f32 * 0.76) as u8,
                    bold: false,
                },
            );
        }

        if dna.species == Species::Rose && y > y_start + 3 && y + 2 < y_end && y % 4 == 0 {
            let thorn_dir = if (y / 4) % 2 == 0 { -1 } else { 1 };
            let thorn_ch = if thorn_dir < 0 { '<' } else { '>' };
            put_cell(
                grid,
                width,
                height,
                ix + thorn_dir,
                y as isize,
                Cell {
                    ch: thorn_ch,
                    r: (r as f32 * 0.92).min(255.0) as u8,
                    g: (g as f32 * 0.70) as u8,
                    b: (b as f32 * 0.70) as u8,
                    bold: false,
                },
            );
        }
    }

    // 2. Sculpted, Gently Arching Leaves with Central Midrib
    let is_tulip = dna.species == Species::Tulip;
    let leaf_specs = if is_tulip {
        [(0.10_f32, -1.0_f32), (0.18_f32, 1.0_f32)]
    } else {
        [(0.34_f32, -1.0_f32), (0.58_f32, 1.0_f32)]
    };

    for (attach_frac, dir) in &leaf_specs {
        let sway = breeze * attach_frac * attach_frac * 2.4;
        let base_x = cx + (attach_frac * PI).sin() * dna.stem_curve + sway;
        let base_y = root_y - (root_y - head_cy) * attach_frac;
        let leaf_len = if is_tulip {
            max_radius * 1.25
        } else {
            max_radius * 0.84
        };
        let leaf_w = if is_tulip {
            leaf_len * 0.23
        } else {
            leaf_len * 0.34
        };
        let ang = if is_tulip { 0.96_f32 } else { 0.44_f32 };

        let min_x = (base_x - leaf_len * 2.3).floor() as isize;
        let max_x = (base_x + leaf_len * 2.3).ceil() as isize;
        let min_y = (base_y - leaf_len * 1.5).floor() as isize;
        let max_y = (base_y + leaf_len * 0.9).ceil() as isize;

        for py in min_y..=max_y {
            for px in min_x..=max_x {
                let dx = (px as f32 - base_x) * 0.5 * dir;
                let dy = py as f32 - base_y;
                let lx = dx * ang.cos() - dy * ang.sin();
                let raw_ly = dx * ang.sin() + dy * ang.cos();

                if (0.0..=leaf_len).contains(&lx) {
                    let u = lx / leaf_len.max(0.01);
                    let arch_bend = u * u * leaf_w * 0.55;
                    let ly = raw_ly - arch_bend;
                    let half_w = (u * PI).sin().powf(0.75) * leaf_w;

                    if ly.abs() <= half_w {
                        let is_vein = ly.abs() < 0.40;
                        let side_shade = if ly < 0.0 { 0.06 } else { -0.04 };
                        let shade = if is_vein {
                            0.54
                        } else {
                            0.33 + (1.0 - (ly.abs() / half_w.max(0.01))) * 0.16 + side_shade
                        };
                        let (r, g, b) = hsl_to_rgb(132.0 - u * 14.0, 0.76, shade);
                        let ch_idx = lx.round().max(0.0) as usize;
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
                                bold: is_vein,
                            },
                        );
                    }
                }
            }
        }
    }

    // 3. Green Calyx Sepals cradling the bud & peeling back as the flower opens
    let sepal_open = smootherstep((bloom_progress / 0.55).clamp(0.0, 1.0));
    let sepal_len = max_radius * (0.48 + 0.10 * sepal_open);
    let sepal_hw = max_radius * 0.14;
    let sepal_angles = [
        PI * 0.5 + 0.22 + sepal_open * 0.55,
        PI * 0.5 - 0.22 - sepal_open * 0.55,
        PI * 0.5 + 0.05 + sepal_open * 0.25,
    ];
    for &s_ang in &sepal_angles {
        let sepal = PetalSpec {
            angle: s_ang + breeze * 0.05,
            length: sepal_len,
            half_width: sepal_hw,
            base_offset: max_radius * 0.14,
            hue: 126.0,
            tip_hue_shift: 10.0,
            sat: 0.74,
            base_light: 0.36,
            open_t: 1.0,
            tip_point: 0.92,
            notch: 0.0,
            is_daisy: false,
            is_sakura: false,
        };
        rasterize_petal(grid, width, height, dna, head_x, head_cy + max_radius * 0.16, &sepal, 0);
    }

    // 4. Individual 3D-Sculpted Petals (Back-to-Front Painter's Order)
    let text_origin_x = (cx - max_radius * 2.1).floor().max(0.0) as usize;

    if dna.species == Species::Tulip {
        render_tulip_petals(
            grid,
            width,
            height,
            dna,
            head_x,
            head_cy,
            max_radius,
            bloom_progress,
            breeze,
            text_origin_x,
        );
        render_foreground_particles(grid, width, height, dna, head_x, aura_cy, max_radius, open_global, elapsed);
        return;
    }

    let pivot_y = head_cy + bud_drop;

    for layer in 0..dna.layers {
        let layer_f = layer as f32;
        let layer_norm = if dna.layers > 1 {
            layer_f / (dna.layers - 1) as f32
        } else {
            0.0
        };

        let start_t = layer_norm * 0.26;
        let end_t = 0.74 + layer_norm * 0.26;
        let local_t = ((bloom_progress - start_t) / (end_t - start_t)).clamp(0.0, 1.0);
        let open_t = smootherstep(local_t);

        let scale_step = if dna.layers > 4 {
            0.115
        } else if dna.layers > 3 {
            0.145
        } else {
            0.22
        };
        let layer_scale = 1.0 - layer_f * scale_step;

        let spiral_offset = if dna.species == Species::Rose {
            layer_f * GOLDEN_ANGLE
        } else {
            layer_f * (PI / dna.petals as f32)
        };

        let layer_hue = (dna.base_hue + layer_f * dna.layer_hue_shift).rem_euclid(360.0);
        let tier_light_boost = if dna.species == Species::Rose {
            0.34 + layer_norm * 0.16
        } else {
            0.44 + layer_norm * 0.08
        };

        for p in 0..dna.petals {
            let p_frac = p as f32 / dna.petals as f32;
            let target_angle = -PI * 0.5 + p_frac * 2.0 * PI + spiral_offset + breeze * 0.06 * (layer_f + 1.0);

            let bud_angle = -PI * 0.5 + target_angle.cos() * (0.26 - layer_norm * 0.10);
            let mut diff = target_angle - bud_angle;
            while diff > PI {
                diff -= 2.0 * PI;
            }
            while diff < -PI {
                diff += 2.0 * PI;
            }
            let current_angle = bud_angle + diff * open_t;

            let length = max_radius * layer_scale * (0.44 + 0.56 * open_t);
            let half_width = max_radius * dna.width_ratio * layer_scale * (0.46 + 0.54 * open_t);
            let base_offset = max_radius * (0.04 + layer_norm * 0.04) * open_t;

            let petal = PetalSpec {
                angle: current_angle,
                length,
                half_width,
                base_offset,
                hue: layer_hue,
                tip_hue_shift: dna.tip_hue_shift,
                sat: dna.saturation,
                base_light: tier_light_boost,
                open_t,
                tip_point: dna.tip_point,
                notch: dna.notch,
                is_daisy: dna.species == Species::Daisy,
                is_sakura: dna.species == Species::Sakura,
            };

            rasterize_petal(
                grid,
                width,
                height,
                dna,
                head_x,
                pivot_y,
                &petal,
                text_origin_x,
            );
        }
    }

    // 5. Radiating Botanical Stamen Filaments (Sakura, Lotus, Daisy, Auto)
    let core_open = smootherstep(((bloom_progress - 0.36) / 0.64).clamp(0.0, 1.0));
    let core_r = max_radius * dna.core_ratio * (0.12 + 0.88 * core_open);

    if matches!(
        dna.species,
        Species::Sakura | Species::Lotus | Species::Daisy | Species::Auto
    ) && core_open > 0.30
    {
        let stamen_r = core_r * 1.55;
        let filaments = 14;
        for i in 0..filaments {
            let ang = (i as f32 / filaments as f32) * 2.0 * PI + breeze * 0.08;
            let sx = (head_x + ang.cos() * stamen_r * 2.0).round() as isize;
            let sy = (pivot_y + ang.sin() * stamen_r).round() as isize;
            let (r, g, b) = hsl_to_rgb(46.0, 0.95, 0.68);
            put_cell(
                grid,
                width,
                height,
                sx,
                sy,
                Cell {
                    ch: if i % 2 == 0 { '*' } else { '·' },
                    r,
                    g,
                    b,
                    bold: true,
                },
            );
        }
    }

    // 6. Textured Botanical Center Core (keeps left-to-right name alignment)
    if core_r > 0.25 {
        let bx0 = (head_x - core_r * 2.2).floor().max(0.0) as usize;
        let bx1 = (head_x + core_r * 2.2).ceil().min(w - 1.0) as usize;
        let by0 = (pivot_y - core_r * 1.2).floor().max(0.0) as usize;
        let by1 = (pivot_y + core_r * 1.2).ceil().min(h - 1.0) as usize;

        for y in by0..=by1 {
            for x in bx0..=bx1 {
                let dx = (x as f32 - head_x) * 0.5;
                let dy = y as f32 - pivot_y;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist <= core_r {
                    let u = dist / core_r.max(0.001);
                    let angle = dy.atan2(dx);

                    let (ch_h, ch_s, ch_l) = if dna.species == Species::Sunflower {
                        let spiral = ((dist * 3.5 - angle * 5.0).sin() * (dist * 3.5 + angle * 8.0).cos()).abs();
                        if u > 0.78 {
                            (38.0, 0.94, 0.44 + spiral * 0.16)
                        } else {
                            (24.0, 0.82, 0.18 + spiral * 0.18 + (1.0 - u) * 0.06)
                        }
                    } else if dna.species == Species::Rose {
                        let swirl = ((angle * 2.0 + dist * 2.4).sin() * 0.5 + 0.5).powi(2);
                        (dna.core_hue, 0.96, 0.22 + swirl * 0.22)
                    } else {
                        let dome = (1.0 - u * u).max(0.0).sqrt();
                        (dna.core_hue + u * 14.0, dna.core_sat, dna.core_light * 0.78 + dome * 0.24)
                    };

                    let (r, g, b) = hsl_to_rgb(ch_h, ch_s, ch_l);
                    let text_idx = x.saturating_sub(text_origin_x);
                    grid[y * width + x] = Cell {
                        ch: dna.char_at(text_idx),
                        r,
                        g,
                        b,
                        bold: true,
                    };
                }
            }
        }
    }

    // 7. Subtle foreground pollen motes drifting across outer petals for 3D depth
    render_foreground_particles(grid, width, height, dna, head_x, aura_cy, max_radius, open_global, elapsed);
}

#[allow(clippy::too_many_arguments)]
fn render_flower_aura(
    grid: &mut [Cell],
    width: usize,
    height: usize,
    dna: &FlowerDna,
    center_x: f32,
    center_y: f32,
    max_radius: f32,
    open_global: f32,
    breeze: f32,
    elapsed: f32,
) {
    let w = width as f32;
    let h = height as f32;

    let pulse = 1.0 + 0.05 * (elapsed * 2.1).sin();
    let r_inner = max_radius * (0.45 + 0.35 * open_global);
    let r_outer = max_radius * (0.85 + 0.55 * open_global) * pulse;

    let ax0 = (center_x - r_outer * 2.2).floor().max(0.0) as usize;
    let ax1 = (center_x + r_outer * 2.2).ceil().min(w - 1.0) as usize;
    let ay0 = (center_y - r_outer * 1.2).floor().max(0.0) as usize;
    let ay1 = (center_y + r_outer * 1.2).ceil().min(h - 1.0) as usize;

    // 1. Soft breathing radiance field hugging the blossom silhouette
    for y in ay0..=ay1 {
        for x in ax0..=ax1 {
            let dx = (x as f32 - center_x) * 0.5;
            let dy = y as f32 - center_y;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist >= r_inner && dist <= r_outer {
                let u = (dist - r_inner) / (r_outer - r_inner).max(0.01);
                let angle = dy.atan2(dx);
                let wave = (angle * 5.0 - elapsed * 1.6 + u * 4.5).sin() * 0.5 + 0.5;
                let ripple = (u * PI * 2.5 - elapsed * 2.4).cos() * 0.5 + 0.5;
                let intensity = (1.0 - u).powf(1.5) * (0.35 + 0.65 * wave * ripple);

                if intensity > 0.26 {
                    let hue = (dna.base_hue + u * dna.tip_hue_shift * 1.4) % 360.0;
                    let light = (0.14 + intensity * 0.22) * (0.45 + 0.55 * open_global);
                    let (r, g, b) = hsl_to_rgb(hue, dna.saturation * 0.85, light);
                    let ch = if intensity > 0.58 {
                        '∙'
                    } else if (x + y) % 2 == 0 {
                        '·'
                    } else {
                        '∘'
                    };
                    put_cell(grid, width, height, x as isize, y as isize, Cell { ch, r, g, b, bold: false });
                }
            }
        }
    }

    let bloom_scale = 0.50 + 0.50 * open_global;
    let visibility = 0.22 + 0.78 * open_global;

    // 2. Fine floating pollen dust motes meandering in harmonic loops around the flower
    let dust_glyphs = ['·', '∙', '∘', '.'];
    for i in 0..24_usize {
        let fi = i as f32;
        let h1 = ((fi + 1.0) * 0.618_034).fract();
        let h2 = ((fi + 1.0) * 0.381_966).fract();
        let h3 = ((fi + 1.0) * 0.754_877).fract();

        let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
        let base_ang = h1 * 2.0 * PI;
        let ang = base_ang
            + elapsed * (0.14 + h3 * 0.16) * dir
            + (elapsed * 0.85 + h2 * 6.28).sin() * 0.16;
        let r_band = 0.96 + h2 * 0.58 + (elapsed * 1.25 + h1 * 6.28).sin() * 0.08;
        let orbit_r = max_radius * bloom_scale * r_band;

        let px = (center_x + ang.cos() * orbit_r * 2.0 + breeze * 0.6).round() as isize;
        let py = (center_y + ang.sin() * orbit_r - (elapsed * 0.6 + h3 * 5.0).sin().abs() * 0.7)
            .round() as isize;

        let twinkle = ((elapsed * (1.7 + h3 * 2.1) + h2 * 6.28).sin() * 0.5 + 0.5).powf(1.5);
        if twinkle > 0.20 {
            let hue = if i % 3 == 0 {
                dna.core_hue
            } else {
                (dna.base_hue + h1 * 28.0) % 360.0
            };
            let light = (0.28 + twinkle * 0.42) * visibility;
            let (r, g, b) = hsl_to_rgb(hue, 0.88, light);
            put_cell(
                grid,
                width,
                height,
                px,
                py,
                Cell {
                    ch: dust_glyphs[i % dust_glyphs.len()],
                    r,
                    g,
                    b,
                    bold: twinkle > 0.78,
                },
            );
        }
    }

    // 3. Twinkling starlight & dew glints orbiting the outer blossom contour
    let spark_count = 16;
    for i in 0..spark_count {
        let fi = i as f32;
        let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
        let speed = 0.24 + (i % 3) as f32 * 0.06;
        let angle = (fi / spark_count as f32) * 2.0 * PI + elapsed * speed * dir;
        let ring_offset = 1.06 + (i % 3) as f32 * 0.11;
        let bob = (elapsed * 1.7 + fi * 1.3).sin() * 0.06;
        let orbit_r = max_radius * bloom_scale * (ring_offset + bob);

        let sx = (center_x + angle.cos() * orbit_r * 2.0).round() as isize;
        let sy = (center_y + angle.sin() * orbit_r).round() as isize;

        let twinkle = ((elapsed * 2.5 + fi * 1.8).sin() * 0.5 + 0.5).powi(2);
        if twinkle > 0.22 {
            let hue = if i % 3 == 0 {
                dna.core_hue
            } else {
                (dna.base_hue + fi * 9.0) % 360.0
            };
            let light = (0.34 + twinkle * 0.46) * visibility;
            let (r, g, b) = hsl_to_rgb(hue, 0.90, light);
            let ch = if twinkle > 0.74 {
                '✦'
            } else if i % 2 == 0 {
                '✧'
            } else {
                '·'
            };
            put_cell(
                grid,
                width,
                height,
                sx,
                sy,
                Cell {
                    ch,
                    r,
                    g,
                    b,
                    bold: twinkle > 0.70,
                },
            );
        }
    }

    // 4. Rising name-letter embers & species micro-petals drifting gently off the flower
    if open_global > 0.25 {
        let drift_vis = ((open_global - 0.25) / 0.75).min(1.0);
        for i in 0..10_usize {
            let fi = i as f32;
            let life = (elapsed * (0.20 + (i % 4) as f32 * 0.035) + fi * 0.31).fract();
            let fade_in = smootherstep((life / 0.20).min(1.0));
            let fade_out = 1.0 - smootherstep(((life - 0.62) / 0.38).clamp(0.0, 1.0));
            let alpha = fade_in * fade_out * drift_vis;

            if alpha > 0.08 {
                let base_ang = (fi / 10.0) * 2.0 * PI + 0.4;
                let radial = max_radius * (0.88 + life * 0.78);
                let sway_x = (life * 5.5 + fi * 1.7).sin() * 2.2 + breeze * life * 2.6;
                let rise_y = -life * max_radius * 0.45;

                let px = (center_x + base_ang.cos() * radial * 2.0 + sway_x).round() as isize;
                let py = (center_y + base_ang.sin() * radial * 0.85 + rise_y).round() as isize;

                let hue = if i % 2 == 0 {
                    dna.base_hue
                } else {
                    dna.core_hue
                };
                let (r, g, b) = hsl_to_rgb(hue, 0.88, 0.24 + alpha * 0.48);
                let ch = if i % 2 == 0 {
                    dna.char_at(i / 2)
                } else {
                    match dna.species {
                        Species::Sakura => '❀',
                        Species::Rose => '❦',
                        Species::Lotus => '✦',
                        _ => '⋆',
                    }
                };
                put_cell(
                    grid,
                    width,
                    height,
                    px,
                    py,
                    Cell {
                        ch,
                        r,
                        g,
                        b,
                        bold: alpha > 0.65,
                    },
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_foreground_particles(
    grid: &mut [Cell],
    width: usize,
    height: usize,
    dna: &FlowerDna,
    center_x: f32,
    center_y: f32,
    max_radius: f32,
    open_global: f32,
    elapsed: f32,
) {
    if open_global < 0.35 {
        return;
    }
    let vis = ((open_global - 0.35) / 0.65).min(1.0);
    for i in 0..8_usize {
        let fi = i as f32;
        let phase = elapsed * (0.48 + (i % 3) as f32 * 0.12) + fi * 1.45;
        let orbit_r = max_radius * (0.78 + (i % 3) as f32 * 0.14);
        let px = (center_x + phase.cos() * orbit_r * 1.95).round() as isize;
        let py = (center_y + (phase * 0.72).sin() * orbit_r * 0.75 - 0.5).round() as isize;
        let twinkle = ((phase * 2.1).sin() * 0.5 + 0.5).powi(2);

        if twinkle > 0.38 {
            let (r, g, b) = hsl_to_rgb(dna.core_hue, 0.94, 0.42 + twinkle * 0.40 * vis);
            let ch = if i % 3 == 0 {
                dna.char_at(i)
            } else if twinkle > 0.78 {
                '✦'
            } else {
                '·'
            };
            put_cell(
                grid,
                width,
                height,
                px,
                py,
                Cell {
                    ch,
                    r,
                    g,
                    b,
                    bold: twinkle > 0.72,
                },
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_tulip_petals(
    grid: &mut [Cell],
    width: usize,
    height: usize,
    dna: &FlowerDna,
    head_x: f32,
    head_cy: f32,
    max_radius: f32,
    bloom_progress: f32,
    breeze: f32,
    text_origin_x: usize,
) {
    let open_t = smootherstep(bloom_progress);
    let len = max_radius * (0.55 + 0.55 * open_t);
    let hw = max_radius * (0.28 + 0.18 * open_t);
    let spread = 0.06 + 0.34 * open_t;

    let tepals = [
        (-PI * 0.5 - spread * 1.15 + breeze * 0.04, 0.96_f32, -6.0_f32, 0.44_f32, -0.14_f32),
        (-PI * 0.5 + spread * 1.15 + breeze * 0.04, 0.96_f32, 6.0_f32, 0.44_f32, 0.14_f32),
        (-PI * 0.5 + breeze * 0.03, 1.02_f32, 2.0_f32, 0.46_f32, 0.0_f32),
        (-PI * 0.5 - spread * 0.58 + breeze * 0.04, 0.98_f32, -3.0_f32, 0.50_f32, -0.07_f32),
        (-PI * 0.5 + spread * 0.58 + breeze * 0.04, 0.98_f32, 3.0_f32, 0.50_f32, 0.07_f32),
        (-PI * 0.5 + breeze * 0.03, 0.94_f32, 0.0_f32, 0.54_f32, 0.0_f32),
    ];

    let base_y = head_cy + max_radius * 0.52;
    for (ang, scale, hue_off, light, x_off) in &tepals {
        let tepal = PetalSpec {
            angle: *ang,
            length: len * scale,
            half_width: hw * scale,
            base_offset: 0.0,
            hue: (dna.base_hue + hue_off).rem_euclid(360.0),
            tip_hue_shift: dna.tip_hue_shift,
            sat: dna.saturation,
            base_light: *light,
            open_t,
            tip_point: 0.34,
            notch: 0.0,
            is_daisy: false,
            is_sakura: false,
        };
        rasterize_petal(
            grid,
            width,
            height,
            dna,
            head_x + x_off * max_radius * 2.0,
            base_y,
            &tepal,
            text_origin_x,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn rasterize_petal(
    grid: &mut [Cell],
    width: usize,
    height: usize,
    dna: &FlowerDna,
    origin_x: f32,
    origin_y: f32,
    p: &PetalSpec,
    text_origin_x: usize,
) {
    let cos_a = p.angle.cos();
    let sin_a = p.angle.sin();

    let px0 = origin_x + cos_a * p.base_offset * 2.0;
    let py0 = origin_y + sin_a * p.base_offset;
    let px1 = px0 + cos_a * p.length * 2.0;
    let py1 = py0 + sin_a * p.length;

    let pad_x = p.half_width * 2.2 + 2.0;
    let pad_y = p.half_width * 1.2 + 2.0;

    let x_min = px0.min(px1) - pad_x;
    let x_max = px0.max(px1) + pad_x;
    let y_min = py0.min(py1) - pad_y;
    let y_max = py0.max(py1) + pad_y;

    let bx0 = x_min.floor().max(0.0) as usize;
    let bx1 = x_max.ceil().min((width - 1) as f32) as usize;
    let by0 = y_min.floor().max(0.0) as usize;
    let by1 = y_max.ceil().min((height - 1) as f32) as usize;

    let lx = -0.55_f32;
    let ly = -0.83_f32;
    let side_dot = -sin_a * lx + cos_a * ly;
    let along_dot = cos_a * lx + sin_a * ly;

    for y in by0..=by1 {
        for x in bx0..=bx1 {
            let dx = (x as f32 - px0) * 0.5;
            let dy = y as f32 - py0;

            let along = dx * cos_a + dy * sin_a;
            if along < 0.0 || along > p.length {
                continue;
            }
            let across = -dx * sin_a + dy * cos_a;

            let u = along / p.length.max(0.001);

            let u_round = u.powf(0.82);
            let round_prof = (u_round * PI).sin().powf(0.52);
            let point_prof = (u * PI).sin().powf(0.78) * (1.0 - 0.26 * u * u);
            let prof = round_prof * (1.0 - p.tip_point) + point_prof * p.tip_point;

            let local_hw = p.half_width * prof;
            if local_hw <= 0.04 || across.abs() > local_hw {
                continue;
            }

            let v = across / local_hw;

            if p.notch > 0.0 && u > 0.78 {
                let center_proximity = (1.0 - (v.abs() / 0.28).min(1.0)).powi(2);
                let max_u = 1.0 - p.notch * center_proximity * 0.21 * p.open_t;
                if u > max_u {
                    continue;
                }
            }

            let throat = smootherstep((u / 0.34).clamp(0.0, 1.0));
            let pillow = (1.0 - v * v).max(0.0).sqrt();
            let ndotl = side_dot * v * 0.20 + along_dot * (u - 0.45) * 0.14;

            let edge_dist = 1.0 - v.abs();
            let tip_dist = 1.0 - u;
            let is_tip = tip_dist < 0.11;
            let is_edge = edge_dist < 0.17;

            let rim_delta = if is_tip {
                0.13 * p.open_t
            } else if is_edge {
                if side_dot * v >= -0.02 {
                    0.10
                } else {
                    -0.11
                }
            } else {
                0.0
            };

            let vein = ((v * PI * 3.0).cos().abs()).powi(5) * 0.032 * throat;

            let (hue, sat, raw_light) = if p.is_daisy {
                let l = (0.64 + 0.28 * throat + pillow * 0.05 + ndotl * 0.5 + rim_delta * 0.7)
                    * (0.85 + 0.15 * p.open_t);
                (p.hue, p.sat * (1.0 - u * 0.55), l)
            } else if p.is_sakura {
                let blush = (1.0 - (u / 0.42).min(1.0)).powi(2);
                let l = ((0.52 + u * 0.34 - blush * 0.14) + pillow * 0.06 + ndotl * 0.6 + rim_delta)
                    * (0.84 + 0.16 * p.open_t);
                (p.hue + u * p.tip_hue_shift, p.sat * (0.62 + blush * 0.38), l)
            } else {
                let l = (p.base_light * (0.56 + 0.44 * throat) + pillow * 0.08 + ndotl + vein + rim_delta)
                    * (0.82 + 0.18 * p.open_t);
                (p.hue + (u - 0.35) * p.tip_hue_shift + pillow * 3.0, p.sat, l)
            };

            let (r, g, b) = hsl_to_rgb(hue, sat, raw_light);
            let text_idx = x.saturating_sub(text_origin_x);

            grid[y * width + x] = Cell {
                ch: dna.char_at(text_idx),
                r,
                g,
                b,
                bold: (is_tip || (is_edge && side_dot * v >= 0.0)) && p.open_t > 0.25,
            };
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
    let (lr, lg, lb) = hsl_to_rgb(dna.base_hue, 0.82, 0.72);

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_species_parsing() {
        assert_eq!(Species::from_input("sakura"), Some(Species::Sakura));
        assert_eq!(Species::from_input("2"), Some(Species::Rose));
        assert_eq!(Species::from_input(""), Some(Species::Auto));
    }

    #[test]
    fn test_sequential_name_chars() {
        let dna = FlowerDna::build("Elena", Species::Rose);
        let spelled: String = (0..5).map(|i| dna.char_at(i)).collect();
        assert_eq!(spelled, "Elena");
    }

    #[test]
    fn test_deterministic_dna() {
        let a = FlowerDna::build("Elena", Species::Auto);
        let b = FlowerDna::build("elena", Species::Auto);
        assert_eq!(a.petals, b.petals);
        assert_eq!(a.base_hue, b.base_hue);
    }
}
