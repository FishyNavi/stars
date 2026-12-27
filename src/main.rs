use std::{io, thread::sleep, time::Duration};

use crossterm::{
    self, cursor, execute, queue,
    style::{self, Color},
    terminal::{self},
};
use glam::{EulerRot, IVec2, Quat, Vec2, Vec3, ivec2, vec2, vec3};
use rand::random_range;

const DOTS: [[u8; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];
const PALETTE: [(u8, u8, u8); 5] = [
    (155, 176, 255),
    (202, 215, 255),
    (248, 247, 255),
    (255, 232, 200),
    (255, 204, 150),
];
struct Frame {
    chars: Vec<Vec<char>>,
    colors: Vec<Vec<Color>>,
    size: (i32, i32),
}
impl Frame {
    fn new() -> Self {
        let term = terminal::size().unwrap_or((100, 50));
        let size = (
            ARGS.width.unwrap_or(term.0) as i32,
            ARGS.height.unwrap_or(term.1) as i32,
        );
        Frame {
            chars: vec![vec![' '; size.0 as usize]; size.1 as usize],
            colors: vec![vec![Color::White; size.0 as usize]; size.1 as usize],
            size,
        }
    }
    fn set(&mut self, coord: IVec2, ch: char, color: Color) {
        if (0..self.size.0).contains(&coord.x) && (0..self.size.1).contains(&coord.y) {
            self.chars[coord.y as usize][coord.x as usize] = ch;
            self.colors[coord.y as usize][coord.x as usize] = color;
        }
    }
    fn dot(&mut self, p: Vec2, color: Color) {
        let dot = (p * vec2(2.0, 4.0)).floor().as_ivec2();
        if (0..self.size.0 * 2).contains(&dot.x) && (0..self.size.1 * 4).contains(&dot.y) {
            let cell = ivec2(dot.x / 2, dot.y / 4);
            let old = match self.chars[cell.y as usize][cell.x as usize] as u32 {
                c @ 0x2800..=0x28FF => c - 0x2800,
                _ => 0,
            };
            let bits = old | DOTS[(dot.y % 4) as usize][(dot.x % 2) as usize] as u32;
            self.set(cell, char::from_u32(0x2800 + bits).unwrap(), color);
        }
    }
    fn ball(&mut self, p: Vec2, r: f32, color: Color) {
        const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
        let center = p * vec2(2.0, 4.0);
        let radius = r * 2.0;
        let min = (center - radius).floor().as_ivec2();
        let max = (center + radius).ceil().as_ivec2();

        for y in min.y..=max.y {
            for x in min.x..=max.x {
                let pos = ivec2(x, y).as_vec2() + 0.5;
                let density = (1.0 - pos.distance(center) / radius) * 2.0;
                let threshold =
                    (BAYER[y.rem_euclid(4) as usize][x.rem_euclid(4) as usize] as f32 + 0.5) / 16.0;
                if density > threshold {
                    self.dot(pos / vec2(2.0, 4.0), color);
                }
            }
        }
    }

    fn print<W: io::Write>(&self, w: &mut W) -> io::Result<()> {
        let mut current = None;
        queue!(w, cursor::Hide)?;
        for (y, (row, colors)) in self.chars.iter().zip(&self.colors).enumerate() {
            queue!(w, cursor::MoveTo(0, y as u16))?;
            for (&ch, &color) in row.iter().zip(colors) {
                if ch != ' ' && current != Some(color) {
                    queue!(w, style::SetForegroundColor(color))?;
                    current = Some(color);
                }
                queue!(w, style::Print(ch))?;
            }
        }
        w.flush()
    }
}
fn normalize_coord(frame: &Frame, pos: Vec2) -> Vec2 {
    Vec2 {
        x: (pos.x + 1.0) / 2.0 * frame.size.0 as f32,
        y: frame.size.1 as f32 / 2.0 - pos.y * frame.size.0 as f32 / 4.0,
    }
}
fn run<W: io::Write>(w: &mut W) -> io::Result<()> {
    let mut bodies = Vec::new();
    spawn_bodies(&mut bodies);
    remove_in_range(&mut bodies, Vec3::splat(0.0), 5.0);
    let mut camera = Camera {
        pos: Vec3::splat(0.0),
        vel: Vec3::splat(0.0),
        rot: ARGS.camera_start,
    };
    execute!(
        w,
        terminal::EnterAlternateScreen,
        style::SetBackgroundColor(Color::Rgb { r: 0, g: 0, b: 0 }),
        terminal::Clear(terminal::ClearType::All)
    )?;
    loop {
        queue!(
            w,
            cursor::Hide,
            style::SetBackgroundColor(Color::Rgb { r: 0, g: 0, b: 0 })
        )?;
        bodies.iter_mut().for_each(|b| b.tick());
        camera.rot += ARGS.camera_tick;

        let mut frame = Frame::new();
        let mut visible: Vec<_> = bodies
            .iter()
            .filter_map(|b| {
                let (p, depth) = perspective_project(b.pos(), &camera)?;
                Some((b, normalize_coord(&frame, p), depth))
            })
            .collect();
        visible.sort_by(|a, b| b.2.total_cmp(&a.2));
        for body in &bodies {
            let trail = body.trail();
            let len = trail.len() as f32;
            for (i, &point) in trail.iter().enumerate().rev() {
                if let Some((p, _)) = perspective_project(point, &camera) {
                    let strength = (1.0 - i as f32 / len) * body.fade();
                    if strength > 0.1 {
                        frame.dot(normalize_coord(&frame, p), dim((180, 225, 255), strength));
                    }
                }
            }
        }
        for (body, screen, depth) in visible {
            body.draw(&mut frame, screen, depth);
        }
        queue!(w, terminal::BeginSynchronizedUpdate)?; // VSync
        frame.print(w)?;
        execute!(w, terminal::EndSynchronizedUpdate)?;
        sleep(Duration::from_millis(ARGS.tick_length));
    }
}

fn perspective_project(pos: Vec3, camera: &Camera) -> Option<(Vec2, f32)> {
    let near = 0.1;
    let fov = 90f32.to_radians();
    let focal = 1.0 / (fov / 2.0).tan();

    let rot = Quat::from_euler(EulerRot::YXZ, camera.rot.y, camera.rot.x, camera.rot.z);
    let cam_pos = rot.inverse() * (pos - camera.pos);

    (cam_pos.z > near).then(|| (vec2(cam_pos.x, cam_pos.y) / cam_pos.z * focal, cam_pos.z))
}

fn random_pos(range: Vec3) -> Vec3 {
    let Vec3 { x, y, z } = range;
    Vec3 {
        x: random_range(-x..x),
        y: random_range(-y..y),
        z: random_range(-z..z),
    }
}

fn spawn_bodies(bodies: &mut Vec<Box<dyn Celestial>>) {
    let clusters: Vec<(Vec3, f32)> = (0..ARGS.clusters as usize)
        .map(|_| {
            (
                random_pos(Vec3::splat(ARGS.range * 0.8)),
                random_range(20.0..80.0),
            )
        })
        .collect();
    for _ in 0..ARGS.stars {
        let pos: Vec3 = if random_range(1..10) < 7 {
            let (center, spread) = clusters[random_range(0..clusters.len())];
            center
                + (random_pos(Vec3::splat(1.0))
                    + random_pos(Vec3::splat(1.0))
                    + random_pos(Vec3::splat(1.0)))
                    * spread
        } else {
            random_pos(Vec3::splat(ARGS.range))
        };
        let vel = ARGS.stars_tick;
        // vel.z = -1.;
        bodies.push(Box::new(Star {
            pos,
            vel: vel,
            size: random_range(40.0..200.0),
            color: PALETTE[random_range(0..PALETTE.len())],
            symbol: None,
        }));
    }
    for _ in 0..10 {
        bodies.push(Box::new(Comet::new()));
    }
}
fn remove_in_range(bodies: &mut Vec<Box<dyn Celestial>>, origin: Vec3, range: f32) {
    bodies.retain(|b| origin.distance(b.pos()) > range);
}

trait Celestial {
    fn pos(&self) -> Vec3;
    fn tick(&mut self);
    fn draw(&self, frame: &mut Frame, screen: Vec2, depth: f32);
    fn trail(&self) -> Vec<Vec3> {
        Vec::new()
    }
    fn fade(&self) -> f32 {
        1.0
    }
}

#[derive(Debug)]
struct Star {
    pos: Vec3,
    vel: Vec3,
    size: f32,
    color: (u8, u8, u8),
    symbol: Option<char>,
}

impl Celestial for Star {
    fn pos(&self) -> Vec3 {
        self.pos
    }
    fn tick(&mut self) {
        let range = Vec3::splat(ARGS.range);
        self.pos = (self.pos + self.vel + range).rem_euclid(range * 2.0) - range;
    }
    fn draw(&self, frame: &mut Frame, screen: Vec2, depth: f32) {
        // let color = Color::Rgb {
        //     r: self.color.0,
        //     g: self.color.1,
        //     b: self.color.2,
        // };
        let light = (1.0 - depth / ARGS.range).max(0.0).powf(0.8).max(0.2);
        let color = dim(self.color, light);
        let r = (self.size / depth).min(6.0);

        if r >= 1.0 {
            frame.ball(screen, r, color);
        } else if let Some(ch) = self.symbol {
            frame.set(screen.floor().as_ivec2(), ch, color);
        } else {
            frame.dot(screen, color);
        }
    }
}
#[derive(Debug)]
struct Comet {
    pos: Vec3,
    vel: Vec3,
    size: f32,
    color: (u8, u8, u8),
    symbol: Option<char>,
    age: u32,
    life: u32,
}
impl Comet {
    fn new() -> Self {
        Comet {
            pos: vec3(
                random_range(-ARGS.range / 1.5..ARGS.range / 1.5),
                random_range(-ARGS.range / 1.5..ARGS.range / 1.5),
                random_range(-ARGS.range / 1.5..ARGS.range / 1.5),
            ),
            vel: random_pos(Vec3::splat(1.0) * 1.0),
            size: 50.0,
            color: (180, 225, 255),
            symbol: Some('*'),
            age: 0,
            life: random_range(150..600),
        }
    }
}
impl Celestial for Comet {
    fn pos(&self) -> Vec3 {
        self.pos
    }
    fn tick(&mut self) {
        self.pos += self.vel;
        self.age += 1;
        if self.age >= self.life {
            *self = Comet::new();
        }
    }
    fn draw(&self, frame: &mut Frame, screen: Vec2, depth: f32) {
        if self.fade() < 0.1 {
            return;
        }
        let color = dim(
            self.color,
            (1.0 - depth / ARGS.range).max(0.15) * self.fade(),
        );
        let radius = (self.size / depth).min(6.0);

        if radius >= 1.0 {
            frame.ball(screen, radius, color);
        } else {
            frame.set(screen.floor().as_ivec2(), self.symbol.unwrap_or('*'), color);
        }
    }
    fn fade(&self) -> f32 {
        let fade_in = self.age as f32 / 40.0;
        let fade_out = (self.life - self.age) as f32 / 40.0;
        let near_camera = self.pos.length() / 50.0;
        fade_in.min(fade_out).min(near_camera).clamp(0.0, 1.0)
    }
    fn trail(&self) -> Vec<Vec3> {
        (1..120)
            .filter(|k| *k < 50 || k % 3 == 0)
            .map(|k| k as f32 * 0.25)
            .take_while(|&t| t <= self.age as f32)
            .map(|t| self.pos - self.vel * t)
            .collect()
    }
}
fn dim((r, g, b): (u8, u8, u8), factor: f32) -> Color {
    let f = |c: u8| (c as f32 * factor.clamp(0.0, 1.0)) as u8;
    Color::Rgb {
        r: f(r),
        g: f(g),
        b: f(b),
    }
}
struct Camera {
    pos: Vec3,
    vel: Vec3,
    rot: Vec3,
}

fn main() -> io::Result<()> {
    LazyLock::force(&ARGS);
    let mut stdout = io::BufWriter::with_capacity(1 << 20, io::stdout().lock());
    run(&mut stdout)
}
use std::sync::LazyLock;
static ARGS: LazyLock<Args> = LazyLock::new(Args::parse);

use clap::Parser;

/// Omg look a star!
#[derive(Debug, Parser)]
#[command(version,about,long_about = None)]
struct Args {
    /// Tick lenght in miliseconds
    #[arg(short, long, default_value_t = 10)]
    pub tick_length: u64,
    /// Amount of star clusters
    #[arg(short, long, default_value_t = 10, value_parser = clap::value_parser!(u32).range(1..))]
    clusters: u32,
    /// Amount of stars
    #[arg(short, long, default_value_t = 1500)]
    stars: usize,
    /// Radius of the world
    #[arg(short, long, default_value_t = 600.0)]
    range: f32,
    /// Amount of comets
    #[arg(long, default_value_t = 10)]
    comets: usize,
    /// Fixed width [default: terminal width]
    #[arg(long)]
    width: Option<u16>,
    /// Fixed height [default: terminal height]
    #[arg(long)]
    height: Option<u16>,
    /// Camera start rotation
    #[arg(long, default_value = "0,0,0", value_parser = parse_vec3, allow_hyphen_values = true)]
    camera_start: Vec3,
    /// Camera per-tick rotation
    #[arg(long, default_value = "0,0.0004,0", value_parser = parse_vec3, allow_hyphen_values = true)]
    camera_tick: Vec3,
    /// Stars per-tick movement
    #[arg(long, default_value = "0,0,0", value_parser = parse_vec3, allow_hyphen_values = true)]
    stars_tick: Vec3,
    //
}
fn parse_vec3(s: &str) -> Result<Vec3, String> {
    let v = s
        .split(',')
        .map(|n| n.trim().parse::<f32>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    match v[..] {
        [x, y, z] => Ok(vec3(x, y, z)),
        _ => Err("expected x,y,z".into()),
    }
}
