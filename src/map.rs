use macroquad::prelude::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    Void,
    Street,
    Floor,
    Wall,
    Door,
    Crate,
    Terminal,
}

impl Tile {
    pub fn walkable(self) -> bool {
        matches!(self, Tile::Street | Tile::Floor | Tile::Door)
    }
    pub fn opaque(self) -> bool {
        matches!(self, Tile::Wall | Tile::Door | Tile::Void)
    }
}

pub struct Spawn {
    pub ch: char,
    pub pos: IVec2,
}

pub struct Map {
    pub w: i32,
    pub h: i32,
    tiles: Vec<Tile>,
}

impl Map {
    /// Parse an ASCII map. Letters/symbols that aren't terrain become spawns
    /// standing on whatever terrain is to their left.
    pub fn parse(rows: &[&str]) -> (Map, Vec<Spawn>) {
        let h = rows.len() as i32;
        let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0) as i32;
        let mut tiles = vec![Tile::Void; (w * h) as usize];
        let mut spawns = Vec::new();
        for (y, row) in rows.iter().enumerate() {
            let mut left = Tile::Floor;
            for (x, ch) in row.chars().enumerate() {
                let t = match ch {
                    '#' => Tile::Wall,
                    '.' => Tile::Floor,
                    ',' => Tile::Street,
                    '+' => Tile::Door,
                    'x' => Tile::Crate,
                    'T' => Tile::Terminal,
                    ' ' => Tile::Void,
                    other => {
                        spawns.push(Spawn { ch: other, pos: ivec2(x as i32, y as i32) });
                        left
                    }
                };
                tiles[y * w as usize + x] = t;
                left = t;
            }
        }
        (Map { w, h, tiles }, spawns)
    }

    pub fn in_bounds(&self, p: IVec2) -> bool {
        p.x >= 0 && p.y >= 0 && p.x < self.w && p.y < self.h
    }

    pub fn get(&self, p: IVec2) -> Tile {
        if self.in_bounds(p) {
            self.tiles[(p.y * self.w + p.x) as usize]
        } else {
            Tile::Void
        }
    }

    /// Line of sight: nothing opaque strictly between a and b.
    pub fn los(&self, a: IVec2, b: IVec2) -> bool {
        let pts = line(a, b);
        pts.iter().skip(1).take(pts.len().saturating_sub(2)).all(|&p| !self.get(p).opaque())
    }

    /// A* over 8-connected tiles, no corner cutting. Returned path excludes
    /// `from` and includes `to`. Each step costs 1 AP regardless of direction;
    /// diagonals are weighted slightly so paths look natural.
    pub fn find_path(&self, from: IVec2, to: IVec2, blocked: &dyn Fn(IVec2) -> bool) -> Option<Vec<IVec2>> {
        if from == to {
            return Some(vec![]);
        }
        if !self.get(to).walkable() || blocked(to) {
            return None;
        }
        let n = (self.w * self.h) as usize;
        let idx = |p: IVec2| (p.y * self.w + p.x) as usize;
        let mut g = vec![i32::MAX; n];
        let mut came: Vec<Option<IVec2>> = vec![None; n];
        let mut open = BinaryHeap::new();
        let hcost = |p: IVec2| (p.x - to.x).abs().max((p.y - to.y).abs()) * 10;
        g[idx(from)] = 0;
        open.push(Reverse((hcost(from), 0, from.x, from.y)));
        while let Some(Reverse((_, cost, x, y))) = open.pop() {
            let p = ivec2(x, y);
            if p == to {
                let mut out = vec![p];
                let mut cur = p;
                while let Some(prev) = came[idx(cur)] {
                    if prev == from {
                        break;
                    }
                    out.push(prev);
                    cur = prev;
                }
                out.reverse();
                return Some(out);
            }
            if cost > g[idx(p)] {
                continue;
            }
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let np = p + ivec2(dx, dy);
                    if !self.get(np).walkable() || blocked(np) {
                        continue;
                    }
                    let diag = dx != 0 && dy != 0;
                    if diag && (!self.get(p + ivec2(dx, 0)).walkable() || !self.get(p + ivec2(0, dy)).walkable()) {
                        continue;
                    }
                    let nc = cost + if diag { 11 } else { 10 };
                    if nc < g[idx(np)] {
                        g[idx(np)] = nc;
                        came[idx(np)] = Some(p);
                        open.push(Reverse((nc + hcost(np), nc, np.x, np.y)));
                    }
                }
            }
        }
        None
    }
}

/// Bresenham line, inclusive of both ends.
pub fn line(a: IVec2, b: IVec2) -> Vec<IVec2> {
    let (mut x, mut y) = (a.x, a.y);
    let dx = (b.x - a.x).abs();
    let dy = -(b.y - a.y).abs();
    let sx = if a.x < b.x { 1 } else { -1 };
    let sy = if a.y < b.y { 1 } else { -1 };
    let mut err = dx + dy;
    let mut out = Vec::new();
    loop {
        out.push(ivec2(x, y));
        if x == b.x && y == b.y {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
    out
}
