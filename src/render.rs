use macroquad::prelude::*;

use crate::game::*;
use crate::map::Tile;
use crate::rules;

const AMBER: Color = Color::new(0.95, 0.70, 0.25, 1.0);
const TERM_GREEN: Color = Color::new(0.35, 0.95, 0.50, 1.0);

/// (x, y, radius) street lamps / work lights.
const LAMPS: &[(f32, f32, f32)] = &[(5.0, 3.0, 6.5), (9.0, 12.0, 6.0), (17.0, 9.0, 7.0), (26.0, 3.0, 5.0), (22.0, 15.5, 6.0)];

pub fn wrap(text: &str, size: u16, max_w: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for para in text.split('\n') {
        let mut cur = String::new();
        for word in para.split_whitespace() {
            let trial = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
            if !cur.is_empty() && measure_text(&trial, None, size, 1.0).width > max_w {
                lines.push(std::mem::replace(&mut cur, word.to_string()));
            } else {
                cur = trial;
            }
        }
        lines.push(cur);
    }
    lines
}

fn shade(c: Color, b: f32) -> Color {
    Color::new(c.r * b + 0.02 * (1.0 - b), c.g * b + 0.03 * (1.0 - b), c.b * b + 0.06 * (1.0 - b), c.a)
}

fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::new(r, g, b, 1.0)
}

fn hash(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    (h & 0xffff) as f32 / 65535.0
}

fn diamond(c: Vec2, hw: f32, hh: f32, col: Color) {
    let (t, r, b, l) = (c - vec2(0.0, hh), c + vec2(hw, 0.0), c + vec2(0.0, hh), c - vec2(hw, 0.0));
    draw_triangle(t, r, b, col);
    draw_triangle(t, b, l, col);
}

fn diamond_lines(c: Vec2, hw: f32, hh: f32, thick: f32, col: Color) {
    let p = [c - vec2(0.0, hh), c + vec2(hw, 0.0), c + vec2(0.0, hh), c - vec2(hw, 0.0)];
    for i in 0..4 {
        let (a, b) = (p[i], p[(i + 1) % 4]);
        draw_line(a.x, a.y, b.x, b.y, thick, col);
    }
}

fn block(c: Vec2, hw: f32, hh: f32, h: f32, top: Color, left: Color, right: Color) {
    let up = vec2(0.0, h);
    let (r, b, l) = (c + vec2(hw, 0.0), c + vec2(0.0, hh), c - vec2(hw, 0.0));
    draw_triangle(l, b, b - up, left);
    draw_triangle(l, b - up, l - up, left);
    draw_triangle(b, r, r - up, right);
    draw_triangle(b, r - up, b - up, right);
    diamond(c - up, hw, hh, top);
}

impl Game {
    fn light(&self, p: Vec2) -> f32 {
        let mut b = 1.0 - self.actors[PLAYER].vis.distance(p) / 8.0;
        for (k, &(x, y, r)) in LAMPS.iter().enumerate() {
            // one lamp on the fritz
            let r = if k == 2 && (self.time * 7.3).sin() + (self.time * 13.1).sin() > 1.6 { r * 0.4 } else { r };
            b = b.max(1.0 - vec2(x, y).distance(p) / r);
        }
        b.clamp(0.16, 1.0)
    }

    pub fn draw(&self) {
        clear_background(rgb(0.02, 0.02, 0.035));
        let z = self.cam.zoom;
        let (hw, hh) = (32.0 * z, 16.0 * z);
        let (sw, vh) = (screen_width(), screen_height() - PANEL_H);
        let visible = |c: Vec2| c.x > -hw * 2.0 && c.x < sw + hw * 2.0 && c.y > -hh * 4.0 && c.y < vh + 80.0 * z;

        // floors
        for y in 0..self.map.h {
            for x in 0..self.map.w {
                let t = self.map.get(ivec2(x, y));
                if t == Tile::Void {
                    continue;
                }
                let p = vec2(x as f32, y as f32);
                let c = self.cam.to_screen(p);
                if !visible(c) {
                    continue;
                }
                let v = hash(x, y) * 0.05 - 0.025;
                let base = match t {
                    Tile::Street => rgb(0.15 + v, 0.16 + v, 0.19 + v),
                    Tile::Wall => rgb(0.12, 0.12, 0.12),
                    _ => rgb(0.29 + v, 0.26 + v, 0.22 + v),
                };
                let l = self.light(p);
                diamond(c, hw, hh, shade(base, l));
                if t == Tile::Street && hash(y * 7, x * 3) > 0.82 {
                    // rain puddle, shimmering
                    let s = 0.5 + 0.2 * (self.time * 2.0 + x as f32).sin();
                    diamond(c, hw * s, hh * s, shade(Color::new(0.25, 0.32, 0.42, 0.5), l));
                }
            }
        }

        self.draw_hover();

        // objects and actors, back to front
        let pp = self.actors[PLAYER].pos;
        let actor_depth = |a: &Actor| (a.pos.x + a.pos.y).max((a.vis.x + a.vis.y - 0.01).ceil() as i32);
        for d in 0..(self.map.w + self.map.h) {
            for x in 0..self.map.w {
                let y = d - x;
                if y < 0 || y >= self.map.h {
                    continue;
                }
                let p = ivec2(x, y);
                let c = self.cam.to_screen(p.as_vec2());
                if visible(c) {
                    self.draw_object(p, c, pp);
                }
            }
            for pass_alive in [false, true] {
                for (i, a) in self.actors.iter().enumerate() {
                    if a.alive() == pass_alive && actor_depth(a) == d {
                        self.draw_actor(i, a);
                    }
                }
            }
        }

        self.draw_fx();
        self.draw_hud();
        self.draw_panel();
        self.draw_overlay();
    }

    fn draw_object(&self, p: IVec2, c: Vec2, pp: IVec2) {
        let z = self.cam.zoom;
        let (hw, hh) = (32.0 * z, 16.0 * z);
        let t = self.map.get(p);
        let l = self.light(p.as_vec2());
        // Cut walls away when they'd hide the player (Fallout's roof trick, sort of).
        let rel = (p.x + p.y) - (pp.x + pp.y);
        let lat = ((p.x - p.y) - (pp.x - pp.y)).abs();
        let edge = p.y == self.map.h - 1 || p.x == self.map.w - 1;
        let cut = (rel >= 1 && rel <= 4 && lat <= 3) || edge;
        match t {
            Tile::Wall => {
                let v = hash(p.x, p.y) * 0.04;
                let h = if cut { 8.0 } else { 46.0 } * z;
                block(
                    c, hw, hh, h,
                    shade(rgb(0.40 + v, 0.38 + v, 0.36 + v), l),
                    shade(rgb(0.24 + v, 0.23 + v, 0.23 + v), l),
                    shade(rgb(0.31 + v, 0.29 + v, 0.28 + v), l),
                );
            }
            Tile::Door => {
                let open = self.actor_at(p).is_some();
                let h = if open || cut { 4.0 } else { 40.0 } * z;
                block(
                    c, hw * 0.9, hh * 0.9, h,
                    shade(rgb(0.45, 0.30, 0.16), l),
                    shade(rgb(0.30, 0.19, 0.10), l),
                    shade(rgb(0.37, 0.24, 0.12), l),
                );
            }
            Tile::Crate => {
                block(
                    c, hw * 0.72, hh * 0.72, 22.0 * z,
                    shade(rgb(0.47, 0.36, 0.20), l),
                    shade(rgb(0.30, 0.22, 0.12), l),
                    shade(rgb(0.38, 0.28, 0.15), l),
                );
            }
            Tile::Terminal => {
                block(
                    c, hw * 0.55, hh * 0.55, 18.0 * z,
                    shade(rgb(0.20, 0.21, 0.23), l),
                    shade(rgb(0.10, 0.11, 0.12), l),
                    shade(rgb(0.15, 0.16, 0.17), l),
                );
                let pulse = 0.7 + 0.3 * (self.time * 3.0).sin();
                let g = Color::new(TERM_GREEN.r * pulse, TERM_GREEN.g * pulse, TERM_GREEN.b * pulse, 1.0);
                diamond(c - vec2(0.0, 18.0 * z), hw * 0.35, hh * 0.35, g);
                draw_circle(c.x, c.y - 18.0 * z, 18.0 * z, Color::new(0.3, 1.0, 0.5, 0.06 * pulse));
            }
            _ => {}
        }
    }

    fn draw_actor(&self, i: usize, a: &Actor) {
        let z = self.cam.zoom;
        let s = self.cam.to_screen(a.vis);
        let b = self.light(a.vis).max(0.4);
        let skin = shade(rgb(0.80, 0.62, 0.50), b);
        let coat = shade(a.coat, b);
        draw_ellipse(s.x, s.y, 11.0 * z, 4.5 * z, 0.0, Color::new(0.0, 0.0, 0.0, 0.5));

        if !a.alive() {
            draw_ellipse(s.x - 2.0 * z, s.y + 2.0 * z, 13.0 * z, 4.0 * z, 0.0, Color::new(0.35, 0.02, 0.02, 0.9));
            draw_rectangle(s.x - 13.0 * z, s.y - 4.0 * z, 24.0 * z, 7.0 * z, coat);
            draw_circle(s.x + 14.0 * z, s.y - 1.0 * z, 4.5 * z, skin);
            return;
        }

        let active = self.combat.as_ref().is_some_and(|c| c.current() == i);
        if active {
            let pulse = 0.6 + 0.4 * (self.time * 6.0).sin();
            draw_ellipse_lines(s.x, s.y, 15.0 * z, 6.5 * z, 0.0, 2.0, Color::new(AMBER.r, AMBER.g, AMBER.b, pulse));
        }

        let dark = shade(rgb(0.08, 0.08, 0.09), b);
        draw_rectangle(s.x - 5.0 * z, s.y - 12.0 * z, 4.0 * z, 12.0 * z, dark);
        draw_rectangle(s.x + 1.0 * z, s.y - 12.0 * z, 4.0 * z, 12.0 * z, dark);
        // long coat, flared at the bottom
        draw_rectangle(s.x - 7.0 * z, s.y - 31.0 * z, 14.0 * z, 19.0 * z, coat);
        draw_triangle(
            vec2(s.x - 7.0 * z, s.y - 14.0 * z),
            vec2(s.x + 7.0 * z, s.y - 14.0 * z),
            vec2(s.x - 9.0 * z, s.y - 7.0 * z),
            coat,
        );
        draw_triangle(
            vec2(s.x + 7.0 * z, s.y - 14.0 * z),
            vec2(s.x + 9.0 * z, s.y - 7.0 * z),
            vec2(s.x - 9.0 * z, s.y - 7.0 * z),
            coat,
        );
        draw_circle(s.x, s.y - 36.0 * z, 5.0 * z, skin);
        match a.faction {
            Faction::Player => {
                // shades
                draw_line(s.x - 4.0 * z, s.y - 37.0 * z, s.x + 4.0 * z, s.y - 37.0 * z, 2.0 * z, rgb(0.02, 0.02, 0.02));
            }
            Faction::Hostile => {
                // red visor
                draw_line(s.x - 4.5 * z, s.y - 37.0 * z, s.x + 4.5 * z, s.y - 37.0 * z, 2.2 * z, rgb(0.95, 0.15, 0.12));
            }
            Faction::Neutral => {
                // flat cap
                draw_rectangle(s.x - 6.0 * z, s.y - 42.0 * z, 12.0 * z, 3.0 * z, shade(rgb(0.25, 0.20, 0.16), b));
            }
        }

        if self.hover_actor == Some(i) {
            let col = match a.faction {
                Faction::Hostile => LOG_COMBAT,
                _ => AMBER,
            };
            draw_rectangle_lines(s.x - 10.0 * z, s.y - 44.0 * z, 20.0 * z, 46.0 * z, 1.5, col);
        }

        if self.combat.is_some() && (a.faction == Faction::Hostile || a.hp < a.stats.max_hp()) {
            let w = 24.0 * z;
            let frac = (a.hp as f32 / a.stats.max_hp() as f32).clamp(0.0, 1.0);
            draw_rectangle(s.x - w / 2.0, s.y - 50.0 * z, w, 3.0 * z, rgb(0.15, 0.0, 0.0));
            draw_rectangle(s.x - w / 2.0, s.y - 50.0 * z, w * frac, 3.0 * z, rgb(0.85, 0.15, 0.1));
        }
    }

    fn draw_hover(&self) {
        if !matches!(self.overlay, Overlay::None) || !self.mouse_in_view || self.hover_actor.is_some() {
            return;
        }
        let z = self.cam.zoom;
        let (hw, hh) = (32.0 * z, 16.0 * z);
        let t = self.map.get(self.hover);
        if !(t.walkable() || t == Tile::Terminal) {
            return;
        }
        if self.is_player_turn() && t.walkable() && !self.actors[PLAYER].moving() {
            if let Some(path) = self.path_for(PLAYER, self.hover) {
                let ap = self.actors[PLAYER].ap.max(0) as usize;
                for (k, p) in path.iter().enumerate() {
                    let col = if k < ap { Color::new(0.3, 0.9, 0.4, 0.35) } else { Color::new(0.9, 0.2, 0.2, 0.35) };
                    diamond(self.cam.to_screen(p.as_vec2()), hw * 0.35, hh * 0.35, col);
                }
                let c = self.cam.to_screen(self.hover.as_vec2());
                let txt = format!("{} AP", path.len());
                let col = if path.len() <= ap { TERM_GREEN } else { LOG_COMBAT };
                draw_text(&txt, c.x + hw * 0.6, c.y - hh, 18.0, col);
            }
        }
        let col = if t == Tile::Terminal { TERM_GREEN } else { Color::new(0.95, 0.85, 0.5, 0.8) };
        diamond_lines(self.cam.to_screen(self.hover.as_vec2()), hw, hh, 1.5, col);
    }

    fn draw_fx(&self) {
        let z = self.cam.zoom;
        for f in &self.fx {
            let k = f.ttl / f.max;
            match &f.kind {
                FxKind::Tracer { from, to } => {
                    let a = self.cam.to_screen(*from) - vec2(0.0, 24.0 * z);
                    let b = self.cam.to_screen(*to) - vec2(0.0, 22.0 * z);
                    draw_line(a.x, a.y, b.x, b.y, 2.0, Color::new(1.0, 0.9, 0.5, k));
                    draw_circle(a.x, a.y, 5.0 * z * k, Color::new(1.0, 0.8, 0.3, k));
                }
                FxKind::Float { at, text, color } => {
                    let s = self.cam.to_screen(*at) - vec2(0.0, 52.0 * z + (1.0 - k) * 30.0);
                    let dim = measure_text(text, None, 22, 1.0);
                    draw_text(text, s.x - dim.width / 2.0, s.y, 22.0, Color::new(color.r, color.g, color.b, k.min(1.0)));
                }
            }
        }
    }

    fn draw_hud(&self) {
        draw_text("NEW CARTHAGE  /  KESSLER CANNERY  /  02:40", 14.0, 24.0, 20.0, AMBER);
        draw_text(self.objective(), 14.0, 46.0, 18.0, LOG_SYS);

        if let Some(c) = &self.combat {
            let cur = c.current();
            let who = if cur == PLAYER { "YOUR TURN  [Space] end turn".to_string() } else { format!("{}'s turn", self.actors[cur].name) };
            let txt = format!("COMBAT  /  ROUND {}  /  {}", c.round, who);
            let dim = measure_text(&txt, None, 24, 1.0);
            let x = (screen_width() - dim.width) / 2.0;
            draw_rectangle(x - 12.0, 60.0, dim.width + 24.0, 34.0, Color::new(0.25, 0.03, 0.03, 0.85));
            draw_text(&txt, x, 84.0, 24.0, rgb(1.0, 0.85, 0.8));
        }

        // hit-chance tooltip
        if let (Some(i), Overlay::None) = (self.hover_actor, &self.overlay) {
            let a = &self.actors[i];
            let (mx, my) = mouse_position();
            let lines: Vec<String> = match a.faction {
                Faction::Hostile => {
                    let mut l = vec![format!("{}  HP {}/{}", a.name, a.hp.max(0), a.stats.max_hp())];
                    if !self.map.los(self.actors[PLAYER].pos, a.pos) {
                        l.push("No line of sight".into());
                    } else {
                        let (eff, rp) = self.attack_target(PLAYER, i);
                        let g = self.actors[PLAYER].stats.guns;
                        l.push(format!("Guns {g}{rp:+} range = {eff}  ({:.0}%)", rules::success_chance(eff) * 100.0));
                        l.push(format!("then vs Dodge {}", a.stats.dodge()));
                    }
                    l
                }
                Faction::Neutral => vec![format!("{}  [click to talk]", a.name)],
                Faction::Player => vec![],
            };
            let w = lines.iter().map(|l| measure_text(l, None, 17, 1.0).width).fold(0.0, f32::max) + 16.0;
            draw_rectangle(mx + 16.0, my + 8.0, w, lines.len() as f32 * 19.0 + 8.0, Color::new(0.03, 0.03, 0.05, 0.9));
            for (k, l) in lines.iter().enumerate() {
                draw_text(l, mx + 24.0, my + 24.0 + k as f32 * 19.0, 17.0, LOG_SYS);
            }
        }
    }

    fn draw_panel(&self) {
        let (sw, sh) = (screen_width(), screen_height());
        let y0 = sh - PANEL_H;
        draw_rectangle(0.0, y0, sw, PANEL_H, rgb(0.05, 0.05, 0.07));
        draw_line(0.0, y0, sw, y0, 2.0, Color::new(AMBER.r, AMBER.g, AMBER.b, 0.6));

        // character block
        let p = &self.actors[PLAYER];
        let s = &p.stats;
        let x = 16.0;
        draw_text("MERCER", x, y0 + 26.0, 24.0, AMBER);
        let frac = (p.hp as f32 / s.max_hp() as f32).clamp(0.0, 1.0);
        draw_rectangle(x, y0 + 36.0, 200.0, 12.0, rgb(0.15, 0.02, 0.02));
        draw_rectangle(x, y0 + 36.0, 200.0 * frac, 12.0, rgb(0.75, 0.12, 0.10));
        draw_text(&format!("HP {}/{}   DR {}", p.hp.max(0), s.max_hp(), p.dr), x + 206.0, y0 + 47.0, 16.0, LOG_SYS);
        if self.combat.is_some() {
            let max = s.action_points();
            for k in 0..max {
                let filled = k < p.ap;
                let col = if filled { TERM_GREEN } else { rgb(0.12, 0.2, 0.14) };
                draw_rectangle(x + k as f32 * 16.0, y0 + 54.0, 12.0, 10.0, col);
            }
            draw_text("AP", x + max as f32 * 16.0 + 4.0, y0 + 64.0, 16.0, TERM_GREEN);
        }
        let rows = [
            format!("ST {}  DX {}  IQ {}  HT {}", s.st, s.dx, s.iq, s.ht),
            format!("Speed {}  Move {}  Dodge {}", s.basic_speed(), s.basic_move(), s.dodge()),
            format!("Guns {}  Fast-Talk {}  Computer Op {}", s.guns, s.fast_talk, s.computers),
            format!("{}  {}  {} AP/shot", p.weapon.name, p.weapon.damage_str(), p.weapon.ap_cost),
        ];
        for (k, r) in rows.iter().enumerate() {
            draw_text(r, x, y0 + 88.0 + k as f32 * 19.0, 17.0, LOG_SYS);
        }

        // message log
        let lx = 330.0;
        let lw = (sw - lx - 250.0).max(200.0);
        let max_lines = ((PANEL_H - 16.0) / 19.0) as usize;
        let mut lines: Vec<(String, Color)> = Vec::new();
        for (msg, col) in self.log.iter().rev() {
            let wrapped = wrap(msg, 17, lw);
            for l in wrapped.into_iter().rev() {
                lines.push((l, *col));
            }
            if lines.len() >= max_lines {
                break;
            }
        }
        lines.truncate(max_lines);
        for (k, (l, col)) in lines.iter().rev().enumerate() {
            draw_text(l, lx, y0 + 22.0 + k as f32 * 19.0, 17.0, *col);
        }

        // controls
        let cx = sw - 230.0;
        let help = [
            "LMB   move / talk / use / shoot",
            "C     enter combat",
            "Space end turn",
            "Wheel zoom",
            "1-9   dialogue choice",
        ];
        for (k, h) in help.iter().enumerate() {
            draw_text(h, cx, y0 + 26.0 + k as f32 * 20.0, 16.0, rgb(0.5, 0.5, 0.5));
        }
    }

    fn draw_overlay(&self) {
        match &self.overlay {
            Overlay::None => {}
            Overlay::Dialogue { npc, node } => {
                let l = self.dialogue_layout(*npc, *node);
                let r = l.panel;
                draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.04, 0.04, 0.06, 0.95));
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, AMBER);
                draw_text(l.speaker, r.x + 20.0, r.y + 34.0, 24.0, AMBER);
                for (k, t) in l.text.iter().enumerate() {
                    draw_text(t, r.x + 20.0, r.y + 66.0 + k as f32 * 24.0, 20.0, LOG_SYS);
                }
                let (mx, my) = mouse_position();
                for (or, _, lines) in &l.options {
                    let hot = or.contains(vec2(mx, my));
                    if hot {
                        draw_rectangle(or.x - 6.0, or.y, or.w + 12.0, or.h, Color::new(0.95, 0.7, 0.25, 0.12));
                    }
                    let col = if hot { AMBER } else { rgb(0.85, 0.80, 0.65) };
                    for (k, t) in lines.iter().enumerate() {
                        draw_text(t, or.x, or.y + 18.0 + k as f32 * 22.0, 19.0, col);
                    }
                }
            }
            Overlay::Text { title, body } => {
                let w = 640.0;
                let h = 80.0 + body.len() as f32 * 22.0;
                let x = (screen_width() - w) / 2.0;
                let y = ((screen_height() - PANEL_H - h) / 2.0).max(10.0);
                draw_rectangle(x, y, w, h, Color::new(0.01, 0.04, 0.02, 0.96));
                draw_rectangle_lines(x, y, w, h, 2.0, TERM_GREEN);
                draw_text(title, x + 20.0, y + 32.0, 22.0, TERM_GREEN);
                for (k, line) in body.iter().enumerate() {
                    draw_text(line, x + 20.0, y + 62.0 + k as f32 * 22.0, 19.0, rgb(0.6, 0.95, 0.65));
                }
                draw_text("[click to close]", x + w - 150.0, y + h - 10.0, 16.0, rgb(0.3, 0.6, 0.35));
            }
            Overlay::GameOver => {
                draw_rectangle(0.0, 0.0, screen_width(), screen_height() - PANEL_H, Color::new(0.0, 0.0, 0.0, 0.65));
                let cy = (screen_height() - PANEL_H) / 2.0;
                for (txt, size, col, dy) in [
                    ("YOU ARE DEAD", 64u16, rgb(0.85, 0.1, 0.1), 0.0),
                    ("The conspiracy continues without you.", 24, LOG_SYS, 44.0),
                    ("Press R to try again", 20, AMBER, 80.0),
                ] {
                    let d = measure_text(txt, None, size, 1.0);
                    draw_text(txt, (screen_width() - d.width) / 2.0, cy + dy, size as f32, col);
                }
            }
        }
    }
}
