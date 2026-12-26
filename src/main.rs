use std::{io, thread::sleep, time::Duration};

use crossterm::{
    self, cursor, execute, queue, style,
    terminal::{self, ClearType},
};
use glam::{EulerRot, IVec2, Quat, Vec2, Vec3, ivec2, vec2};
use rand::random_range;
const HEIGHT: i32 = 50;
const WIDTH: i32 = 100;
fn run<W>(w: &mut W) -> io::Result<()>
where
    W: io::Write,
{
    let mut bodies: Vec<Box<dyn Celestial>> = vec![];
    spawn_bodies(&mut bodies);
    let mut camera = Camera {
        pos: Vec3::splat(0.),
        vel: Vec3::splat(0.),
        rot: Vec3::splat(0.),
    };

    let range = 10.;
    remove_in_range(&mut bodies, camera.pos, range);

    println!(
        "{:?}",
        bodies.iter().map(|a| a.pos()).collect::<Vec<Vec3>>()
    );

    execute!(w, terminal::EnterAlternateScreen)?;
    loop {
        camera.rot.y += 0.02;

        let screen_pos: Vec<Vec2> = bodies
            .iter()
            .filter_map(|b| perspective_project(b.pos(), &camera))
            .map(normalize_coord)
            .collect();
        let mut grid = vec![vec![" "; 100]; 50];
        // for y in 0..50 {
        //     for x in 0..100 {
        //         let pos = ivec2(x as i32, y as i32);
        //         if screen_pos.contains(&pos) {
        //             grid[y][x] = "#";
        //         }
        //     }
        // }
        let mut positions: Vec<(IVec2, Vec2, f32)> = Vec::new();
        let r = 1.5;
        screen_pos.iter().for_each(|p| {
            let size = vec2(r, r / 2.0);
            let min = (*p - size).ceil().as_ivec2();
            let max = (*p + size).floor().as_ivec2();

            for y in min.y..=max.y {
                for x in min.x..=max.x {
                    let offset = (ivec2(x, y).as_vec2() - *p) * vec2(1.0, 2.0);
                    let distance = offset.length();
                    if distance <= r {
                        let intensity = 1.0 - distance / r;
                        positions.push((ivec2(x, y), offset.normalize_or_zero(), intensity));
                    }
                }
            }
        });

        let c = |p: IVec2| p.x >= 0 && p.x < WIDTH && p.y >= 0 && p.y < HEIGHT;
        positions.retain(|p| c(p.0));
        positions.sort_by(|a, b| a.2.total_cmp(&b.2));
        for (crd, _dir, int) in positions {
            grid[crd.y as usize][crd.x as usize] = match int {
                i if i > 0.75 => "@",
                i if i > 0.5 => "#",
                i if i > 0.25 => "+",
                _ => ".",
            };
        }

        queue!(
            w,
            style::ResetColor,
            terminal::Clear(ClearType::All),
            cursor::Hide,
            cursor::MoveTo(1, 1)
        )?;
        for row in grid {
            queue!(w, style::Print(row.concat()), cursor::MoveToNextLine(1))?;
        }
        w.flush()?;
        sleep(Duration::from_millis(100));
    }
}
fn normalize_coord(pos: Vec2) -> Vec2 {
    let (width, height) = (100., 50.);
    Vec2 {
        x: (pos.x + 1.) / 2. * width,
        y: (1. - (pos.y + 1.) / 2.) * height,
    }
}
fn perspective_project(pos: Vec3, camera: &Camera) -> Option<Vec2> {
    let near = 0.1;
    let fov = 90f32.to_radians();
    let focal = 1.0 / (fov / 2.0).tan();

    let rot = Quat::from_euler(EulerRot::YXZ, camera.rot.y, camera.rot.x, camera.rot.z);
    let cam_pos = rot.inverse() * (pos - camera.pos);

    (cam_pos.z > near).then(|| vec2(cam_pos.x, cam_pos.y) / cam_pos.z * focal)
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
    for _ in 0..100 {
        let pos: Vec3 = random_pos(Vec3::splat(20.));
        let mut vel = Vec3::splat(0.);
        vel.x = 0.1;
        bodies.push(Box::new(Star { pos, vel }));
    }
}
fn remove_in_range(bodies: &mut Vec<Box<dyn Celestial>>, origin: Vec3, range: f32) {
    bodies.retain(|b| origin.distance(b.pos()) > range);
}

trait Celestial: std::fmt::Debug {
    fn pos(&self) -> Vec3;
    fn tick(&mut self);
}

#[derive(Debug)]
struct Star {
    pos: Vec3,
    vel: Vec3,
}

impl Celestial for Star {
    fn pos(&self) -> Vec3 {
        self.pos
    }
    fn tick(&mut self) {
        self.pos += self.vel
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
