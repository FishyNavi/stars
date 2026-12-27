use std::{io, thread::sleep, time::Duration};

use crossterm::{
    self, cursor, execute, queue,
    style::{self, Color},
    terminal::{self},
};
use glam::{EulerRot, IVec2, Quat, Vec2, Vec3, ivec2, vec2, vec3};
use rand::random_range;
const HEIGHT: i32 = 100;
const WIDTH: i32 = 200;
const AMOUNT: usize = 300;
const RANGE: f32 = 600.;
const DOTS: [[u8; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];

struct Frame {
    chars: Vec<Vec<char>>,
    colors: Vec<Vec<Color>>,
}
impl Frame {
    fn new() -> Self {
        Frame {
            chars: vec![vec![' '; WIDTH as usize]; HEIGHT as usize],
            colors: vec![vec![Color::White; WIDTH as usize]; HEIGHT as usize],
        }
    }
    fn set(&mut self, coord: IVec2, ch: char, color: Color) {
        if (0..WIDTH).contains(&coord.x) && (0..HEIGHT).contains(&coord.y) {
            self.chars[coord.y as usize][coord.x as usize] = ch;
            self.colors[coord.y as usize][coord.x as usize] = color;
        }
    }
    fn dot(&mut self, p: Vec2, color: Color) {
        let dot = (p * vec2(2.0, 4.0)).floor().as_ivec2();
        if (0..WIDTH * 2).contains(&dot.x) && (0..HEIGHT * 4).contains(&dot.y) {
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
        let half = vec2(r, r / 2.0);
        let min = (p - half).ceil().as_ivec2();
        let max = (p + half).floor().as_ivec2();

        for y in min.y..=max.y {
            for x in min.x..=max.x {
                let offset = (ivec2(x, y).as_vec2() - p) * vec2(1.0, 2.0);
                let distance = offset.length();
                if distance > r {
                    continue;
                }
                let ch = match 1.0 - distance / r {
                    d if d > 0.5 => '@',
                    d if d > 0.3 => '#',
                    d if d > 0.15 => '*',
                    _ if offset.y > 0.0 => '\'',
                    _ if offset.y < 0.0 => '.',
                    _ => ':',
                };
                self.set(ivec2(x, y), ch, color);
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
// fn run<W>(w: &mut W) -> io::Result<()>
// where
//     W: io::Write,
// {
//     let mut bodies: Vec<Box<dyn Celestial>> = vec![];
//     spawn_bodies(&mut bodies);
//     let mut camera = Camera {
//         pos: Vec3::splat(0.),
//         vel: Vec3::splat(0.),
//         rot: Vec3::splat(0.),
//     };

//     let range = 10.;
//     remove_in_range(&mut bodies, camera.pos, range);

//     println!(
//         "{:?}",
//         bodies.iter().map(|a| a.pos()).collect::<Vec<Vec3>>()
//     );

//     execute!(w, terminal::EnterAlternateScreen)?;
//     loop {
//         bodies.iter_mut().for_each(|b| {
//             b.tick();
//         });

//         let mut screen_pos: Vec<(Vec2, f32, Look)> = bodies
//             .iter()
//             .filter_map(|b| {
//                 let (p, depth) = perspective_project(b.pos(), &camera)?;
//                 Some((normalize_coord(p), depth, b.look()))
//             })
//             .collect();
//         screen_pos.sort_by(|a, b| b.1.total_cmp(&a.1));
//         screen_pos.sort_by(|a, b| b.1.total_cmp(&a.1));

//         let mut grid = vec![vec![0u8; WIDTH as usize]; HEIGHT as usize];
//         let mut symbols: Vec<(IVec2, char)> = Vec::new();
//         // for y in 0..50 {
//         //     for x in 0..100 {
//         //         let pos = ivec2(x as i32, y as i32);
//         //         if screen_pos.contains(&pos) {
//         //             grid[y][x] = "#";
//         //         }
//         //     }
//         // }
//         let mut positions: Vec<(IVec2, Vec2, f32)> = Vec::new();
//         for &(p, depth, look) in &screen_pos {
//             let r = (look.size / depth).min(6.0);

//             if r < 1.5 {
//                 if let Some(ch) = look.symbol {
//                     symbols.push((p.floor().as_ivec2(), ch));
//                 } else {
//                     let dot = (p * vec2(2.0, 4.0)).floor().as_ivec2();
//                     if (0..WIDTH * 2).contains(&dot.x) && (0..HEIGHT * 4).contains(&dot.y) {
//                         grid[(dot.y / 4) as usize][(dot.x / 2) as usize] |=
//                             DOTS[(dot.y % 4) as usize][(dot.x % 2) as usize];
//                     }
//                 }
//                 continue;
//             }

//             let half = vec2(r, r / 2.0);
//             let min = (p - half).ceil().as_ivec2();
//             let max = (p + half).floor().as_ivec2();

//             for y in min.y..=max.y {
//                 for x in min.x..=max.x {
//                     let offset = (ivec2(x, y).as_vec2() - p) * vec2(1.0, 2.0);
//                     let distance = offset.length();
//                     if distance <= r && (0..WIDTH).contains(&x) && (0..HEIGHT).contains(&y) {
//                         let intensity = 1.0 - distance / r;
//                         positions.push((ivec2(x, y), offset.normalize_or_zero(), intensity));
//                     }
//                 }
//             }
//         }

//         let c = |p: IVec2| p.x >= 0 && p.x < WIDTH && p.y >= 0 && p.y < HEIGHT;
//         positions.retain(|p| c(p.0));

//         queue!(
//             w,
//             style::ResetColor,
//             terminal::Clear(ClearType::All),
//             cursor::Hide,
//             cursor::MoveTo(0, 0)
//         )?;
//         let mut chars: Vec<Vec<char>> = grid
//             .iter()
//             .map(|row| {
//                 row.iter()
//                     .map(|&b| match b {
//                         0 => ' ',
//                         b => char::from_u32(0x2800 + b as u32).unwrap(),
//                     })
//                     .collect()
//             })
//             .collect();
//         for (cell, ch) in symbols {
//             if (0..WIDTH).contains(&cell.x) && (0..HEIGHT).contains(&cell.y) {
//                 chars[cell.y as usize][cell.x as usize] = ch;
//             }
//         }
//         for (crd, dir, int) in positions {
//             chars[crd.y as usize][crd.x as usize] = if int > 0.5 {
//                 '@'
//             } else if int > 0.3 {
//                 '#'
//             } else if int > 0.15 {
//                 '*'
//             } else if dir.y > 0.0 {
//                 '\''
//             } else if dir.y < 0.0 {
//                 '.'
//             } else {
//                 ':'
//             };
//         }
//         for row in chars {
//             let line: String = row.into_iter().collect();
//             queue!(w, style::Print(line), cursor::MoveToNextLine(1))?;
//         }
//         w.flush()?;
//         sleep(Duration::from_millis(1));
//     }
// }
fn run<W: io::Write>(w: &mut W) -> io::Result<()> {
    let mut bodies = Vec::new();
    spawn_bodies(&mut bodies);
    remove_in_range(&mut bodies, Vec3::splat(0.0), 5.0);
    let mut camera = Camera {
        pos: Vec3::splat(0.0),
        vel: Vec3::splat(0.0),
        rot: Vec3::splat(0.0),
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
        camera.rot.y += 0.001;
        let mut visible: Vec<_> = bodies
            .iter()
            .filter_map(|b| {
                let (p, depth) = perspective_project(b.pos(), &camera)?;
                Some((b, normalize_coord(p), depth))
            })
            .collect();
        visible.sort_by(|a, b| b.2.total_cmp(&a.2));

        let mut frame = Frame::new();
        for body in &bodies {
            let trail = body.trail();
            let len = trail.len() as f32;
            for (i, &point) in trail.iter().enumerate().rev() {
                if let Some((p, _)) = perspective_project(point, &camera) {
                    let strength = (1.0 - i as f32 / len) * body.fade();
                    if strength > 0.1 {
                        frame.dot(normalize_coord(p), dim((180, 225, 255), strength));
                    }
                }
            }
        }
        for (body, screen, depth) in visible {
            body.draw(&mut frame, screen, depth);
        }
        frame.print(w)?;
        sleep(Duration::from_millis(10));
    }
}
fn normalize_coord(pos: Vec2) -> Vec2 {
    Vec2 {
        x: (pos.x + 1.) / 2. * WIDTH as f32,
        y: (1. - (pos.y + 1.) / 2.) * HEIGHT as f32,
    }
}
fn perspective_project(pos: Vec3, camera: &Camera) -> Option<(Vec2, f32)> {
    let near = 0.1;
    let fov = 120f32.to_radians();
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
    for _ in 0..AMOUNT {
        let pos: Vec3 = random_pos(Vec3::splat(RANGE));
        let mut vel = Vec3::splat(0.);
        // vel.z = -0.1;
        let symbol = match random_range(0..15) {
            // 0 => Some('+'),
            // 1 => Some('✦'),
            _ => None,
        };

        bodies.push(Box::new(Star {
            pos,
            vel,
            size: 150.0,
            color: (
                random_range(50..255),
                random_range(50..255),
                random_range(50..255),
            ),
            symbol,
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
        self.pos += self.vel;
        if self.pos.z <= -RANGE {
            self.pos.z = RANGE
        }
    }
    fn draw(&self, frame: &mut Frame, screen: Vec2, depth: f32) {
        let color = Color::Rgb {
            r: self.color.0,
            g: self.color.1,
            b: self.color.2,
        };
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
                random_range(-RANGE / 1.5..RANGE / 1.5),
                random_range(-RANGE / 1.5..RANGE / 1.5),
                random_range(-RANGE / 1.5..RANGE / 1.5),
            ),
            vel: random_pos(Vec3::splat(1.0) * 1.0),
            size: 50.0,
            color: (180, 225, 255),
            symbol: Some('@'),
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
        let color = dim(self.color, (1.0 - depth / RANGE).max(0.15) * self.fade());
        let radius = (self.size / depth).min(6.0);

        if radius >= 1.0 {
            frame.ball(screen, radius, color);
        } else {
            frame.set(screen.floor().as_ivec2(), self.symbol.unwrap_or('@'), color);
        }
    }
    fn fade(&self) -> f32 {
        let fade_in = self.age as f32 / 40.0;
        let fade_out = (self.life - self.age) as f32 / 40.0;
        let near_camera = self.pos.z / 50.0;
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

fn main() -> std::io::Result<()> {
    let mut stdout = io::stdout();
    run(&mut stdout)
}
