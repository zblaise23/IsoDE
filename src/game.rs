use std::collections::{HashSet, VecDeque};

use macroquad::prelude::*;

use crate::dialogue::{self, Act, Node};
use crate::iso::Cam;
use crate::map::{Map, Tile};
use crate::rules::{self, Outcome, Skill, Stats, Weapon};

pub const PANEL_H: f32 = 170.0;
pub const PLAYER: usize = 0;

pub const LOG_SYS: Color = Color::new(0.80, 0.80, 0.78, 1.0);
pub const LOG_ROLL: Color = Color::new(0.55, 0.75, 0.95, 1.0);
pub const LOG_COMBAT: Color = Color::new(0.95, 0.45, 0.40, 1.0);
pub const LOG_STORY: Color = Color::new(0.95, 0.75, 0.35, 1.0);

// Legend: # wall  . floor  , street  + door  x crate  T terminal
//         @ player  N informant  G Halcyon guard
const MAP: &[&str] = &[
    "################################",
    "#,,,,,,,,,,x#.........#........#",
    "#,,,,,,,,,,,#..xx.....#...T....#",
    "#,,@,,,,,,,,#..xx.....#........#",
    "#,,,,,,,,,,,#.........+........#",
    "#,,,,,,,,,,,#.........#........#",
    "#,,,,,,,,,,,#.....G...##########",
    "#,,,,xx,,,,,#..................#",
    "#,,,,N,,,,,,#..................#",
    "#,,,,,,,,,,,+..........xx......#",
    "#,,,,,,,,,,,#..........xx...G..#",
    "#,,,,,,,,,,,#..................#",
    "#,,,,,,,,,,,#..xx..............#",
    "#,,,,,,,,,,,#..xx..............#",
    "#,,,,,,,,,,,#############+######",
    "#,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,#",
    "#,,,,,,,,,,,,,,,,,,,,,,,,,,,,,,#",
    "################################",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Faction {
    Player,
    Neutral,
    Hostile,
}

pub struct Actor {
    pub name: &'static str,
    pub pos: IVec2,
    pub vis: Vec2,
    pub path: VecDeque<IVec2>,
    pub stats: Stats,
    pub weapon: Weapon,
    pub dr: i32,
    pub hp: i32,
    pub ap: i32,
    pub faction: Faction,
    pub dialogue: Option<&'static [Node]>,
    pub coat: Color,
    pub sight: f32,
}

impl Actor {
    pub fn alive(&self) -> bool {
        self.hp > 0
    }
    pub fn moving(&self) -> bool {
        !self.path.is_empty() || self.vis.distance(self.pos.as_vec2()) > 0.001
    }
}

pub struct Combat {
    pub order: Vec<usize>,
    pub turn: usize,
    pub round: i32,
    pub ai_timer: f32,
    pub unseen_rounds: i32,
}

impl Combat {
    pub fn current(&self) -> usize {
        self.order[self.turn]
    }
}

pub enum Overlay {
    None,
    Dialogue { npc: usize, node: usize },
    Text { title: String, body: Vec<String> },
    GameOver,
}

pub enum FxKind {
    Tracer { from: Vec2, to: Vec2 },
    Float { at: Vec2, text: String, color: Color },
}

pub struct Fx {
    pub kind: FxKind,
    pub ttl: f32,
    pub max: f32,
}

#[derive(Clone, Copy)]
enum Pending {
    Talk(usize),
    Terminal(IVec2),
}

pub struct DialogueLayout {
    pub panel: Rect,
    pub speaker: &'static str,
    pub text: Vec<String>,
    pub options: Vec<(Rect, usize, Vec<String>)>,
}

pub struct Game {
    pub map: Map,
    pub actors: Vec<Actor>,
    pub cam: Cam,
    pub log: Vec<(String, Color)>,
    pub combat: Option<Combat>,
    pub overlay: Overlay,
    pub flags: HashSet<&'static str>,
    pub fx: Vec<Fx>,
    pending: Option<Pending>,
    pub hover: IVec2,
    pub hover_actor: Option<usize>,
    pub mouse_in_view: bool,
    pub time: f32,
}

pub fn dist(a: IVec2, b: IVec2) -> f32 {
    (a - b).as_vec2().length()
}

pub fn cheb(a: IVec2, b: IVec2) -> i32 {
    (a.x - b.x).abs().max((a.y - b.y).abs())
}

fn actor(name: &'static str, pos: IVec2, faction: Faction, stats: Stats, weapon: Weapon, dr: i32, coat: Color) -> Actor {
    Actor {
        name,
        pos,
        vis: pos.as_vec2(),
        path: VecDeque::new(),
        hp: stats.max_hp(),
        ap: 0,
        stats,
        weapon,
        dr,
        faction,
        dialogue: None,
        coat,
        sight: 8.0,
    }
}

const REVOLVER: Weapon = Weapon { name: ".38 revolver", dice: 2, add: -1, range: 20.0, ap_cost: 3 };
const SMG: Weapon = Weapon { name: "9mm SMG", dice: 2, add: 0, range: 15.0, ap_cost: 4 };

impl Game {
    pub fn new() -> Self {
        let (map, spawns) = Map::parse(MAP);
        let mut actors = Vec::new();
        for s in spawns.iter().filter(|s| s.ch == '@') {
            actors.push(actor(
                "Mercer",
                s.pos,
                Faction::Player,
                Stats { st: 10, dx: 12, iq: 12, ht: 10, hp_bonus: 2, guns: 13, fast_talk: 12, computers: 12 },
                REVOLVER,
                2,
                Color::new(0.16, 0.30, 0.32, 1.0),
            ));
        }
        assert!(actors.len() == 1, "map needs exactly one '@'");
        for s in &spawns {
            match s.ch {
                'N' => {
                    let mut a = actor(
                        "Vasquez",
                        s.pos,
                        Faction::Neutral,
                        Stats { st: 9, dx: 10, iq: 11, ht: 10, hp_bonus: 0, guns: 9, fast_talk: 13, computers: 9 },
                        REVOLVER,
                        0,
                        Color::new(0.38, 0.28, 0.20, 1.0),
                    );
                    a.dialogue = Some(dialogue::VASQUEZ);
                    actors.push(a);
                }
                'G' => actors.push(actor(
                    "Halcyon Security",
                    s.pos,
                    Faction::Hostile,
                    Stats { st: 10, dx: 11, iq: 10, ht: 11, hp_bonus: 0, guns: 11, fast_talk: 8, computers: 8 },
                    SMG,
                    1,
                    Color::new(0.22, 0.22, 0.25, 1.0),
                )),
                '@' => {}
                other => eprintln!("unknown spawn '{other}' at {}", s.pos),
            }
        }
        let cam = Cam { center: actors[PLAYER].vis, zoom: 1.2 };
        let mut g = Game {
            map,
            actors,
            cam,
            log: Vec::new(),
            combat: None,
            overlay: Overlay::None,
            flags: HashSet::new(),
            fx: Vec::new(),
            pending: None,
            hover: IVec2::ZERO,
            hover_actor: None,
            mouse_in_view: false,
            time: 0.0,
        };
        g.say("New Carthage, 2061. 02:40. It hasn't stopped raining in nine days.", LOG_STORY);
        g.say("Marlow's contact is supposed to be waiting in the alley behind the old Kessler cannery.", LOG_STORY);
        g.say("Click to move, talk or use things. C: combat mode. Space: end turn. Wheel: zoom.", LOG_SYS);
        g
    }

    pub fn say(&mut self, s: impl Into<String>, c: Color) {
        self.log.push((s.into(), c));
        if self.log.len() > 300 {
            self.log.remove(0);
        }
    }

    pub fn objective(&self) -> &'static str {
        if self.flags.contains("lantern") {
            "Objective complete: you know what LANTERN is. Now get out. (end of prototype)"
        } else if self.flags.contains("code") {
            "Objective: get to the terminal in the cannery's back office. Code: LANTERN-7"
        } else {
            "Objective: find out what Halcyon is hiding in the Kessler cannery."
        }
    }

    // ------------------------------------------------------------------ queries

    pub fn actor_at(&self, p: IVec2) -> Option<usize> {
        self.actors.iter().position(|a| a.alive() && a.pos == p)
    }

    fn occupied(&self, p: IVec2, except: usize) -> bool {
        self.actors.iter().enumerate().any(|(j, a)| j != except && a.alive() && a.pos == p)
    }

    pub fn can_see(&self, i: usize, j: usize, in_combat: bool) -> bool {
        let (a, b) = (&self.actors[i], &self.actors[j]);
        (in_combat || dist(a.pos, b.pos) <= a.sight) && self.map.los(a.pos, b.pos)
    }

    pub fn path_for(&self, who: usize, to: IVec2) -> Option<Vec<IVec2>> {
        let blocked = |p: IVec2| self.occupied(p, who);
        self.map.find_path(self.actors[who].pos, to, &blocked)
    }

    /// Shortest path to any free tile next to `target`.
    fn path_adjacent(&self, who: usize, target: IVec2) -> Option<Vec<IVec2>> {
        if cheb(self.actors[who].pos, target) <= 1 {
            return Some(vec![]);
        }
        let mut best: Option<Vec<IVec2>> = None;
        for dy in -1..=1 {
            for dx in -1..=1 {
                let n = target + ivec2(dx, dy);
                if n == target {
                    continue;
                }
                if let Some(p) = self.path_for(who, n) {
                    if best.as_ref().map_or(true, |b| p.len() < b.len()) {
                        best = Some(p);
                    }
                }
            }
        }
        best
    }

    pub fn player_can_act(&self) -> bool {
        let my_turn = self.combat.as_ref().map_or(true, |c| c.current() == PLAYER);
        my_turn && !self.actors[PLAYER].moving()
    }

    pub fn is_player_turn(&self) -> bool {
        self.combat.as_ref().is_some_and(|c| c.current() == PLAYER)
    }

    /// (effective skill, range penalty) for `a` shooting `t`.
    pub fn attack_target(&self, a: usize, t: usize) -> (i32, i32) {
        let rp = rules::range_penalty(dist(self.actors[a].pos, self.actors[t].pos));
        (self.actors[a].stats.skill(Skill::Guns) + rp, rp)
    }

    pub fn pick_actor(&self, m: Vec2) -> Option<usize> {
        let z = self.cam.zoom;
        let mut best: Option<(usize, f32)> = None;
        for (i, a) in self.actors.iter().enumerate() {
            if i == PLAYER || !a.alive() {
                continue;
            }
            let s = self.cam.to_screen(a.vis);
            if Rect::new(s.x - 9.0 * z, s.y - 42.0 * z, 18.0 * z, 44.0 * z).contains(m) {
                let depth = a.vis.x + a.vis.y;
                if best.map_or(true, |(_, d)| depth > d) {
                    best = Some((i, depth));
                }
            }
        }
        best.map(|(i, _)| i)
    }

    // ------------------------------------------------------------------ frame

    pub fn update(&mut self) {
        let dt = get_frame_time().min(0.05);
        self.time += dt;

        let (_, wheel) = mouse_wheel();
        if wheel != 0.0 {
            let f = if wheel > 0.0 { 1.1 } else { 1.0 / 1.1 };
            self.cam.zoom = (self.cam.zoom * f).clamp(0.5, 2.5);
        }

        match self.overlay {
            Overlay::None => self.handle_world_input(),
            Overlay::Dialogue { .. } => self.handle_dialogue_input(),
            Overlay::Text { .. } => {
                if is_mouse_button_pressed(MouseButton::Left)
                    || is_key_pressed(KeyCode::Escape)
                    || is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::Space)
                {
                    self.overlay = Overlay::None;
                }
            }
            Overlay::GameOver => {}
        }

        self.update_movement(dt);

        if !matches!(self.overlay, Overlay::GameOver) {
            if self.combat.is_some() {
                self.update_combat(dt);
            } else if matches!(self.overlay, Overlay::None) {
                self.check_detection();
                self.check_pending();
            }
        }

        for f in &mut self.fx {
            f.ttl -= dt;
        }
        self.fx.retain(|f| f.ttl > 0.0);

        let target = self.actors[PLAYER].vis;
        let k = 1.0 - (-6.0 * dt).exp();
        self.cam.center += (target - self.cam.center) * k;
    }

    fn update_movement(&mut self, dt: f32) {
        const SPEED: f32 = 4.5; // tiles per second
        let in_combat = self.combat.is_some();
        for i in 0..self.actors.len() {
            let target = self.actors[i].pos.as_vec2();
            let vis = self.actors[i].vis;
            let d = target - vis;
            let len = d.length();
            if len > 0.0001 {
                let step = SPEED * dt;
                self.actors[i].vis = if step >= len { target } else { vis + d / len * step };
                continue;
            }
            let Some(next) = self.actors[i].path.front().copied() else { continue };
            let occupied = self.occupied(next, i);
            let a = &mut self.actors[i];
            if occupied || !a.alive() || !self.map.get(next).walkable() || (in_combat && a.ap < 1) {
                a.path.clear();
                continue;
            }
            a.path.pop_front();
            a.pos = next;
            if in_combat {
                a.ap -= 1;
            }
        }
    }

    // ------------------------------------------------------------------ input

    fn handle_world_input(&mut self) {
        let (mx, my) = mouse_position();
        let m = vec2(mx, my);
        self.mouse_in_view = my < screen_height() - PANEL_H;
        self.hover = self.cam.to_tile(m);
        self.hover_actor = None;
        if self.mouse_in_view {
            self.hover_actor = self.pick_actor(m).or_else(|| self.actor_at(self.hover).filter(|&i| i != PLAYER));
        }

        if is_key_pressed(KeyCode::Space) && self.is_player_turn() && !self.actors[PLAYER].moving() {
            self.say("You end your turn.", LOG_SYS);
            self.end_turn();
            return;
        }
        if is_key_pressed(KeyCode::C) && self.combat.is_none() {
            let any = (1..self.actors.len())
                .any(|i| self.actors[i].faction == Faction::Hostile && self.actors[i].alive() && self.can_see(i, PLAYER, false));
            if any {
                self.say("You draw your weapon.", LOG_COMBAT);
                self.start_combat(&[], false);
            } else {
                self.say("Nobody here to fight.", LOG_SYS);
            }
        }

        if !self.mouse_in_view || !is_mouse_button_pressed(MouseButton::Left) {
            return;
        }
        if let Some(i) = self.hover_actor {
            match self.actors[i].faction {
                Faction::Hostile => self.player_attack(i),
                Faction::Neutral => self.talk_to(i),
                Faction::Player => {}
            }
            return;
        }
        let t = self.hover;
        match self.map.get(t) {
            Tile::Terminal => self.interact_terminal(t),
            tile if tile.walkable() => self.player_move(t),
            _ => {}
        }
    }

    fn player_move(&mut self, t: IVec2) {
        if self.combat.is_some() && !self.player_can_act() {
            return;
        }
        match self.path_for(PLAYER, t) {
            Some(mut p) => {
                if self.combat.is_some() {
                    p.truncate(self.actors[PLAYER].ap.max(0) as usize);
                }
                self.actors[PLAYER].path = p.into();
                self.pending = None;
            }
            None => self.say("You can't get there.", LOG_SYS),
        }
    }

    fn talk_to(&mut self, i: usize) {
        if self.combat.is_some() {
            self.say("This isn't the time for conversation.", LOG_SYS);
            return;
        }
        let target = self.actors[i].pos;
        match self.path_adjacent(PLAYER, target) {
            Some(p) if p.is_empty() => self.open_dialogue(i),
            Some(p) => {
                self.actors[PLAYER].path = p.into();
                self.pending = Some(Pending::Talk(i));
            }
            None => self.say("You can't reach them.", LOG_SYS),
        }
    }

    fn interact_terminal(&mut self, t: IVec2) {
        if self.combat.is_some() {
            self.say("No time for that now.", LOG_SYS);
            return;
        }
        match self.path_adjacent(PLAYER, t) {
            Some(p) if p.is_empty() => self.use_terminal(),
            Some(p) => {
                self.actors[PLAYER].path = p.into();
                self.pending = Some(Pending::Terminal(t));
            }
            None => self.say("You can't reach it.", LOG_SYS),
        }
    }

    fn check_pending(&mut self) {
        let Some(p) = self.pending else { return };
        if self.actors[PLAYER].moving() {
            return;
        }
        self.pending = None;
        let pp = self.actors[PLAYER].pos;
        match p {
            Pending::Talk(i) if cheb(pp, self.actors[i].pos) <= 1 => self.open_dialogue(i),
            Pending::Terminal(t) if cheb(pp, t) <= 1 => self.use_terminal(),
            _ => {}
        }
    }

    // ------------------------------------------------------------------ dialogue

    fn open_dialogue(&mut self, npc: usize) {
        self.overlay = Overlay::Dialogue { npc, node: 0 };
        self.enter_node(npc, 0);
    }

    fn enter_node(&mut self, npc: usize, node: usize) {
        let nodes = self.actors[npc].dialogue.expect("npc has no dialogue");
        for f in nodes[node].sets {
            self.flags.insert(f);
        }
        self.overlay = Overlay::Dialogue { npc, node };
    }

    pub fn dialogue_layout(&self, npc: usize, node: usize) -> DialogueLayout {
        let n = &self.actors[npc].dialogue.unwrap()[node];
        let stats = &self.actors[PLAYER].stats;
        let w = 780.0_f32.min(screen_width() - 40.0);
        let x = (screen_width() - w) * 0.5;
        let text = crate::render::wrap(n.text, 20, w - 40.0);
        let mut opts = Vec::new();
        for (oi, o) in n.options.iter().enumerate() {
            if o.hide_if.is_some_and(|f| self.flags.contains(f)) {
                continue;
            }
            let label = match o.act {
                Act::Check { skill, modifier, .. } => {
                    format!("{}. [{} {}] {}", opts.len() + 1, skill.name(), stats.skill(skill) + modifier, o.text)
                }
                _ => format!("{}. {}", opts.len() + 1, o.text),
            };
            opts.push((oi, crate::render::wrap(&label, 19, w - 60.0)));
        }
        let text_h = text.len() as f32 * 24.0;
        let opts_h: f32 = opts.iter().map(|(_, l)| l.len() as f32 * 22.0 + 8.0).sum();
        let h = 20.0 + 30.0 + text_h + 16.0 + opts_h + 14.0;
        let y = (screen_height() - PANEL_H - h - 20.0).max(10.0);
        let mut oy = y + 50.0 + text_h + 16.0;
        let options = opts
            .into_iter()
            .map(|(oi, lines)| {
                let oh = lines.len() as f32 * 22.0 + 4.0;
                let r = Rect::new(x + 20.0, oy, w - 40.0, oh);
                oy += oh + 4.0;
                (r, oi, lines)
            })
            .collect();
        DialogueLayout { panel: Rect::new(x, y, w, h), speaker: n.speaker, text, options }
    }

    fn handle_dialogue_input(&mut self) {
        let Overlay::Dialogue { npc, node } = self.overlay else { return };
        if is_key_pressed(KeyCode::Escape) {
            self.overlay = Overlay::None;
            return;
        }
        const KEYS: [KeyCode; 9] = [
            KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5,
            KeyCode::Key6, KeyCode::Key7, KeyCode::Key8, KeyCode::Key9,
        ];
        let layout = self.dialogue_layout(npc, node);
        let (mx, my) = mouse_position();
        let clicked = is_mouse_button_pressed(MouseButton::Left);
        let choice = layout.options.iter().enumerate().find_map(|(k, (r, oi, _))| {
            let key = k < KEYS.len() && is_key_pressed(KEYS[k]);
            (key || (clicked && r.contains(vec2(mx, my)))).then_some(*oi)
        });
        if let Some(oi) = choice {
            self.choose(npc, node, oi);
        }
    }

    fn choose(&mut self, npc: usize, node: usize, oi: usize) {
        let nodes = self.actors[npc].dialogue.unwrap();
        let o = &nodes[node].options[oi];
        self.say(format!("> \"{}\"", o.text), LOG_SYS);
        match o.act {
            Act::End => self.overlay = Overlay::None,
            Act::Goto(n) => self.enter_node(npc, n),
            Act::Check { skill, modifier, pass, fail } => {
                let eff = self.actors[PLAYER].stats.skill(skill) + modifier;
                let r = rules::check(eff);
                self.say(format!("{} roll: {}", skill.name(), r.describe()), LOG_ROLL);
                self.enter_node(npc, if r.ok() { pass } else { fail });
            }
        }
    }

    // ------------------------------------------------------------------ terminal

    fn use_terminal(&mut self) {
        if self.flags.contains("lantern") {
            self.show_lantern();
            return;
        }
        let bonus = if self.flags.contains("code") { 4 } else { 0 };
        let skill = self.actors[PLAYER].stats.skill(Skill::Computers);
        let r = rules::check(skill + bonus);
        let note = if bonus > 0 { " (+4, Vasquez's code)" } else { "" };
        self.say(format!("Computer Operation {}{}: {}", skill + bonus, note, r.describe()), LOG_ROLL);
        if r.ok() {
            self.flags.insert("lantern");
            self.say("The screen blinks green. You're in.", LOG_STORY);
            self.show_lantern();
        } else {
            self.say("ACCESS DENIED. Somewhere in the building, a silent alarm trips.", LOG_COMBAT);
            if self.actors.iter().any(|a| a.faction == Faction::Hostile && a.alive()) {
                self.start_combat(&[], true);
            }
        }
    }

    fn show_lantern(&mut self) {
        self.overlay = Overlay::Text {
            title: dialogue::LANTERN_TITLE.to_string(),
            body: dialogue::LANTERN_TEXT.iter().map(|s| s.to_string()).collect(),
        };
    }

    // ------------------------------------------------------------------ combat

    fn check_detection(&mut self) {
        let spotter = (1..self.actors.len())
            .find(|&i| self.actors[i].faction == Faction::Hostile && self.actors[i].alive() && self.can_see(i, PLAYER, false));
        if let Some(i) = spotter {
            self.say(format!("{} spots you! \"Hey! Hands where I can see them!\"", self.actors[i].name), LOG_COMBAT);
            self.start_combat(&[], false);
        }
    }

    fn start_combat(&mut self, extra: &[usize], alert_all: bool) {
        let mut order = vec![PLAYER];
        for i in 1..self.actors.len() {
            let a = &self.actors[i];
            if a.faction == Faction::Hostile
                && a.alive()
                && (alert_all || extra.contains(&i) || self.can_see(i, PLAYER, false))
            {
                order.push(i);
            }
        }
        // GURPS initiative: highest Basic Speed, then DX; the player wins ties.
        order.sort_by(|&a, &b| {
            let (sa, sb) = (&self.actors[a].stats, &self.actors[b].stats);
            sb.basic_speed()
                .partial_cmp(&sa.basic_speed())
                .unwrap()
                .then(sb.dx.cmp(&sa.dx))
                .then((a != PLAYER).cmp(&(b != PLAYER)))
        });
        for a in &mut self.actors {
            a.path.clear();
        }
        self.pending = None;
        let init: Vec<String> = order
            .iter()
            .map(|&i| format!("{} ({})", self.actors[i].name, self.actors[i].stats.basic_speed()))
            .collect();
        self.say("== COMBAT ==", LOG_COMBAT);
        self.say(format!("Initiative: {}", init.join(", ")), LOG_ROLL);
        let first = order[0];
        self.combat = Some(Combat { order, turn: 0, round: 1, ai_timer: 0.6, unseen_rounds: 0 });
        self.begin_turn(first);
    }

    fn begin_turn(&mut self, i: usize) {
        let ap = self.actors[i].stats.action_points();
        self.actors[i].ap = ap;
        if i == PLAYER {
            self.say(format!("Your turn. {ap} AP."), LOG_SYS);
        } else if let Some(c) = self.combat.as_mut() {
            c.ai_timer = 0.5;
        }
    }

    fn end_turn(&mut self) {
        loop {
            let Some(c) = self.combat.as_mut() else { return };
            c.turn += 1;
            if c.turn >= c.order.len() {
                c.turn = 0;
                c.round += 1;
                if !self.new_round() {
                    return;
                }
            }
            let c = self.combat.as_ref().unwrap();
            let cur = c.current();
            if self.actors[cur].alive() {
                self.begin_turn(cur);
                return;
            }
        }
    }

    /// Returns false if combat ended.
    fn new_round(&mut self) -> bool {
        let n = self.actors.len();
        let in_order: Vec<usize> = self.combat.as_ref().unwrap().order.clone();
        let newcomers: Vec<usize> = (1..n)
            .filter(|&i| {
                self.actors[i].faction == Faction::Hostile
                    && self.actors[i].alive()
                    && !in_order.contains(&i)
                    && self.can_see(i, PLAYER, false)
            })
            .collect();
        let anyone_sees = !newcomers.is_empty()
            || in_order.iter().any(|&i| i != PLAYER && self.actors[i].alive() && self.can_see(i, PLAYER, true));

        let actors = &self.actors;
        let c = self.combat.as_mut().unwrap();
        c.order.retain(|&i| actors[i].alive());
        c.order.extend(newcomers.iter().copied());
        c.unseen_rounds = if anyone_sees { 0 } else { c.unseen_rounds + 1 };
        let round = c.round;
        let unseen = c.unseen_rounds;

        for i in newcomers {
            self.say(format!("{} joins the fight.", self.actors[i].name), LOG_COMBAT);
        }
        if unseen >= 2 {
            self.end_combat("You've slipped out of sight. Combat ends.");
            return false;
        }
        self.say(format!("-- Round {round} --"), LOG_SYS);
        true
    }

    fn end_combat(&mut self, msg: &str) {
        self.combat = None;
        for a in &mut self.actors {
            a.path.clear();
            a.ap = 0;
        }
        self.say(msg.to_string(), LOG_COMBAT);
    }

    fn check_combat_over(&mut self) {
        let Some(c) = &self.combat else { return };
        let hostiles_left = c.order.iter().any(|&i| i != PLAYER && self.actors[i].alive());
        if !hostiles_left {
            self.end_combat("The last of them goes down. Just you and the rain.");
        }
    }

    fn update_combat(&mut self, dt: f32) {
        let Some(c) = self.combat.as_ref() else { return };
        let cur = c.current();
        if cur == PLAYER {
            let p = &self.actors[PLAYER];
            if !p.moving() && p.ap <= 0 {
                self.end_turn();
            }
            return;
        }
        if self.actors.iter().any(|a| a.moving()) {
            return;
        }
        let c = self.combat.as_mut().unwrap();
        c.ai_timer -= dt;
        if c.ai_timer > 0.0 {
            return;
        }
        c.ai_timer = 0.3;
        self.ai_act(cur);
    }

    fn ai_act(&mut self, i: usize) {
        let ppos = self.actors[PLAYER].pos;
        let me = &self.actors[i];
        let d = dist(me.pos, ppos);
        let sees = self.can_see(i, PLAYER, true);
        let (cost, range, ap) = (me.weapon.ap_cost, me.weapon.range, me.ap);
        let can_shoot = sees && d <= range && ap >= cost;
        let close_enough = sees && d <= 5.0;

        if can_shoot && (close_enough || ap <= cost) {
            self.resolve_attack(i, PLAYER);
            if let Some(c) = self.combat.as_mut() {
                c.ai_timer = 0.7;
            }
            return;
        }
        if ap >= 1 && !close_enough {
            if let Some(&step) = self.path_adjacent(i, ppos).as_ref().and_then(|p| p.first()) {
                self.actors[i].path.push_back(step);
                return;
            }
        }
        if can_shoot {
            self.resolve_attack(i, PLAYER);
            return;
        }
        self.end_turn();
    }

    fn player_attack(&mut self, t: usize) {
        if self.combat.is_none() {
            self.say(format!("You draw on the {}.", self.actors[t].name), LOG_COMBAT);
            self.start_combat(&[t], false);
            return;
        }
        if !self.player_can_act() {
            return;
        }
        let (a, b) = (self.actors[PLAYER].pos, self.actors[t].pos);
        let w = &self.actors[PLAYER].weapon;
        if !self.map.los(a, b) {
            self.say("No clear shot.", LOG_SYS);
        } else if dist(a, b) > w.range {
            self.say("Out of range.", LOG_SYS);
        } else if self.actors[PLAYER].ap < w.ap_cost {
            self.say(format!("Not enough AP (need {}).", w.ap_cost), LOG_SYS);
        } else {
            self.resolve_attack(PLAYER, t);
        }
    }

    fn float(&mut self, at: Vec2, text: impl Into<String>, color: Color) {
        self.fx.push(Fx { kind: FxKind::Float { at, text: text.into(), color }, ttl: 1.2, max: 1.2 });
    }

    fn resolve_attack(&mut self, a: usize, t: usize) {
        let (apos, tpos) = (self.actors[a].pos, self.actors[t].pos);
        let w = self.actors[a].weapon.clone();
        let skill = self.actors[a].stats.skill(Skill::Guns);
        let (eff, rp) = self.attack_target(a, t);
        self.actors[a].ap -= w.ap_cost;
        self.fx.push(Fx { kind: FxKind::Tracer { from: apos.as_vec2(), to: tpos.as_vec2() }, ttl: 0.25, max: 0.25 });

        let (an, tn) = (self.actors[a].name, self.actors[t].name);
        let r = rules::check(eff);
        self.say(format!("{an} fires the {} at {tn}. Guns {skill}{rp:+} range = {eff}; {}", w.name, r.describe()), LOG_ROLL);

        if !r.ok() {
            if r.outcome == Outcome::CritFailure {
                self.say(format!("{an}'s {} jams!", w.name), LOG_COMBAT);
                self.actors[a].ap = 0;
                self.float(tpos.as_vec2(), "JAM", LOG_ROLL);
            } else {
                self.float(tpos.as_vec2(), "MISS", LOG_SYS);
            }
            return;
        }

        if r.outcome == Outcome::CritSuccess {
            self.say("Critical hit: no defense possible.", LOG_COMBAT);
        } else {
            let dodge = self.actors[t].stats.dodge();
            let dr = rules::check(dodge);
            if dr.ok() {
                self.say(format!("{tn} dodges! Dodge {dodge}; {}", dr.describe()), LOG_ROLL);
                self.float(tpos.as_vec2(), "DODGE", LOG_ROLL);
                return;
            }
        }

        let raw = w.roll_damage();
        let armor = self.actors[t].dr;
        let dmg = (raw - armor).max(0);
        self.actors[t].hp -= dmg;
        let (hp, max) = (self.actors[t].hp, self.actors[t].stats.max_hp());
        self.say(format!("{tn} takes {dmg} ({} = {raw}, DR {armor}). HP {hp}/{max}", w.damage_str()), LOG_COMBAT);
        self.float(tpos.as_vec2(), format!("-{dmg}"), LOG_COMBAT);

        if !self.actors[t].alive() {
            self.actors[t].path.clear();
            if t == PLAYER {
                self.say("You fall face-first into a puddle. Halcyon's secret keeps.", LOG_COMBAT);
                self.overlay = Overlay::GameOver;
            } else {
                self.say(format!("{tn} goes down."), LOG_COMBAT);
                self.check_combat_over();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_spawns_and_paths() {
        let g = Game::new();
        assert_eq!(g.actors[PLAYER].faction, Faction::Player);
        assert_eq!(g.actors.iter().filter(|a| a.faction == Faction::Hostile).count(), 2);
        // alley -> office terminal is reachable (through two doors)
        let term = ivec2(26, 2);
        assert_eq!(g.map.get(term), Tile::Terminal);
        assert!(g.path_adjacent(PLAYER, term).is_some_and(|p| !p.is_empty()));
        // walls and closed doors block sight from the street into the warehouse
        let guard = g.actors.iter().position(|a| a.faction == Faction::Hostile).unwrap();
        assert!(!g.can_see(guard, PLAYER, true));
    }

    /// Headless fight: the AI must always either act or end its turn, and the
    /// fight must resolve. Catches AI stalls / infinite loops.
    #[test]
    fn combat_resolves() {
        for _ in 0..50 {
            let mut g = Game::new();
            g.actors[PLAYER].pos = ivec2(14, 9);
            g.actors[PLAYER].vis = ivec2(14, 9).as_vec2();
            g.start_combat(&[], true);
            let mut steps = 0;
            while g.combat.is_some() && !matches!(g.overlay, Overlay::GameOver) {
                steps += 1;
                assert!(steps < 20_000, "combat never resolved");
                let cur = g.combat.as_ref().unwrap().current();
                if g.actors.iter().any(|a| a.moving()) {
                    g.update_movement(0.05);
                } else if cur == PLAYER {
                    // player shoots the nearest visible hostile, else passes
                    let t = (1..g.actors.len()).find(|&i| {
                        g.actors[i].faction == Faction::Hostile && g.actors[i].alive() && g.map.los(g.actors[PLAYER].pos, g.actors[i].pos)
                    });
                    match t {
                        Some(t) if g.actors[PLAYER].ap >= 3 => g.resolve_attack(PLAYER, t),
                        _ => g.end_turn(),
                    }
                } else {
                    g.ai_act(cur);
                }
            }
        }
    }
}
