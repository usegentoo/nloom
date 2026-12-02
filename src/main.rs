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
    chars: Vec<char>,
    petals: usize,
    layers: usize,
    sharpness: f32,
    base_hue: f32,
    hue_shift: f32,
    core_hue: f32,
    stem_curve: f32,
}

impl FlowerDna {
    fn from_name(raw: &str) -> Self {
        let trimmed = raw.trim();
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

        let petals = 5 + (h % 6) as usize;
        let layers = 2 + ((h >> 8) % 2) as usize;
        let sharpness = 0.38 + (((h >> 16) & 0xFF) as f32 / 255.0) * 0.42;
        let base_hue = ((h >> 24) % 360) as f32;
        let hue_shift = 18.0 + (((h >> 36) & 0xFF) as f32 / 255.0) * 32.0;
        let core_hue = (base_hue + 145.0) % 360.0;
        let stem_curve = (((h >> 44) & 0xFF) as f32 / 255.0 - 0.5) * 4.5;

        Self {
            name,
            chars,
            petals,
            layers,
            sharpness,
            base_hue,
            hue_shift,
            core_hue,
            stem_curve,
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

fn main() -> io::Result<()> {
    let arg_name = env::args().skip(1).collect::<Vec<_>>().join(" ");
    let initial_name = if !arg_name.trim().is_empty() {
        arg_name
    } else {
        print!("Enter a name to bloom: ");
        io::stdout().flush()?;
        let mut line = String::new();
        io::stdin().lock().read_line(&mut line)?;
        line
    };

    let mut dna = FlowerDna::from_name(&initial_name);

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
                                dna = FlowerDna::from_name(&input_buf);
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

    let stem_t = ease_out_cubic(elapsed / 0.85);
    let leaf_t = ease_out_cubic((elapsed - 0.35) / 0.75);
    let bloom_t = (elapsed - 0.55).max(0.0);
    let breeze = if elapsed > 1.2 {
        ((elapsed - 1.2) * 1.6).sin() * ((elapsed - 1.2) / 1.5).min(1.0)
    } else {
        0.0
    };

    let current_top_y = root_y - (root_y - head_cy) * stem_t;
    let y_start = current_top_y.ceil().max(0.0) as usize;
    let y_end = (root_y.floor() as usize).min(height.saturating_sub(1));

    for y in y_start..=y_end {
        let yf = y as f32;
        let frac = ((root_y - yf) / (root_y - head_cy).max(1.0)).clamp(0.0, 1.0);
        let sway = breeze * frac * frac * 3.2;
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

    if leaf_t > 0.01 {
        let leaf_specs = [(0.34_f32, -1.0_f32), (0.58_f32, 1.0_f32)];
        for (idx, (attach_frac, dir)) in leaf_specs.iter().enumerate() {
            let local_t = ease_out_cubic((leaf_t - idx as f32 * 0.18) / 0.82);
            if local_t <= 0.01 {
                continue;
            }
            let sway = breeze * attach_frac * attach_frac * 3.2;
            let base_x = cx + (attach_frac * PI).sin() * dna.stem_curve + sway;
            let base_y = root_y - (root_y - head_cy) * attach_frac;
            let leaf_len = max_radius * 0.78 * local_t;
            let leaf_w = leaf_len * 0.34;

            let min_x = (base_x - leaf_len * 2.2).floor() as isize;
            let max_x = (base_x + leaf_len * 2.2).ceil() as isize;
            let min_y = (base_y - leaf_len * 1.2).floor() as isize;
            let max_y = (base_y + leaf_len * 0.8).ceil() as isize;

            for py in min_y..=max_y {
                for px in min_x..=max_x {
                    let dx = (px as f32 - base_x) * 0.5 * dir;
                    let dy = py as f32 - base_y;
                    let ang = 0.42_f32;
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
    }

    let head_x = cx + breeze * 3.2;
    let bx0 = (head_x - max_radius * 2.3).floor().max(0.0) as usize;
    let bx1 = (head_x + max_radius * 2.3).ceil().min(w - 1.0) as usize;
    let by0 = (head_cy - max_radius * 1.2).floor().max(0.0) as usize;
    let by1 = (head_cy + max_radius * 1.2).ceil().min(h - 1.0) as usize;

    for layer in 0..dna.layers {
        let layer_f = layer as f32;
        let layer_scale = 1.0 - layer_f * 0.24;
        let layer_bloom = ease_out_cubic((bloom_t - layer_f * 0.16) / 1.15);
        if layer_bloom <= 0.01 {
            continue;
        }

        let rot_offset = layer_f * (PI / dna.petals as f32) + breeze * 0.08 * (layer_f + 1.0);
        let layer_hue = (dna.base_hue + layer_f * dna.hue_shift) % 360.0;

        for y in by0..=by1 {
            for x in bx0..=bx1 {
                let dx = (x as f32 - head_x) * 0.5;
                let dy = y as f32 - head_cy;
                let dist = (dx * dx + dy * dy).sqrt();
                let angle = dy.atan2(dx) + rot_offset;

                let wave = ((angle * dna.petals as f32).cos() * 0.5 + 0.5).powf(dna.sharpness);
                let r_petal = max_radius * layer_scale * layer_bloom * (0.34 + 0.66 * wave);

                if dist <= r_petal {
                    let u = dist / r_petal.max(0.001);
                    let is_tip = u > 0.86;
                    let is_ridge = wave > 0.88;

                    let lightness = if is_tip {
                        0.72
                    } else if is_ridge {
                        0.46 + u * 0.22
                    } else {
                        0.36 + u * 0.24
                    };

                    let (r, g, b) = hsl_to_rgb(layer_hue + u * 14.0, 0.86, lightness);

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
                        bold: is_tip || is_ridge,
                    };
                }
            }
        }
    }

    let core_bloom = ease_out_cubic((bloom_t - 0.28) / 0.85);
    if core_bloom > 0.01 {
        let core_r = max_radius * 0.24 * core_bloom;
        for y in by0..=by1 {
            for x in bx0..=bx1 {
                let dx = (x as f32 - head_x) * 0.5;
                let dy = y as f32 - head_cy;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist <= core_r {
                    let u = dist / core_r.max(0.001);
                    let angle = dy.atan2(dx);
                    let spiral = ((angle * 3.0 + dist * 2.4).abs()) as usize;
                    let (r, g, b) = hsl_to_rgb(dna.core_hue + u * 22.0, 0.92, 0.52 + (1.0 - u) * 0.22);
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

    if bloom_t > 0.9 {
        let sparkle_alpha = ((bloom_t - 0.9) / 0.8).min(1.0);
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

fn render_hud(
    grid: &mut [Cell],
    width: usize,
    height: usize,
    dna: &FlowerDna,
    editing: bool,
    input_buf: &str,
) {
    let label = format!("~ {} ~", dna.name);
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
        "[R] Re-bloom   [N] New name   [Q] Quit".to_string()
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
fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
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
