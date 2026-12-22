//! GURPS-flavoured rules core. Deliberately small: 3d6 roll-under, the
//! attribute/derived-stat relationships, and the speed/range table.
//! Fallout-style Action Points are bolted on top (AP = Basic Move + 3)
//! so the turn structure feels like Fallout while the dice feel like GURPS.

use macroquad::rand::gen_range;

pub fn d6() -> i32 {
    gen_range(1, 7)
}

pub fn dice(n: i32) -> i32 {
    (0..n).map(|_| d6()).sum()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    CritSuccess,
    Success,
    Failure,
    CritFailure,
}

impl Outcome {
    pub fn ok(self) -> bool {
        matches!(self, Outcome::CritSuccess | Outcome::Success)
    }
    pub fn label(self) -> &'static str {
        match self {
            Outcome::CritSuccess => "CRITICAL SUCCESS",
            Outcome::Success => "success",
            Outcome::Failure => "failure",
            Outcome::CritFailure => "CRITICAL FAILURE",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Check {
    pub roll: i32,
    pub target: i32,
    pub outcome: Outcome,
}

impl Check {
    pub fn ok(&self) -> bool {
        self.outcome.ok()
    }
    pub fn describe(&self) -> String {
        format!("3d6={} vs {}: {}", self.roll, self.target, self.outcome.label())
    }
}

/// Standard GURPS success roll (B347-348 crit rules).
pub fn check(target: i32) -> Check {
    let roll = dice(3);
    let outcome = if roll <= 4 || (roll == 5 && target >= 15) || (roll == 6 && target >= 16) {
        Outcome::CritSuccess
    } else if roll == 18 || (roll == 17 && target <= 15) || roll - target >= 10 {
        Outcome::CritFailure
    } else if roll <= target && roll <= 16 {
        Outcome::Success
    } else {
        Outcome::Failure
    };
    Check { roll, target, outcome }
}

/// Probability of success on 3d6 against `target` (for UI hit chances).
pub fn success_chance(target: i32) -> f32 {
    const CUM: [i32; 19] = [0, 0, 0, 1, 4, 10, 20, 35, 56, 81, 108, 135, 160, 181, 196, 206, 212, 215, 216];
    CUM[target.clamp(4, 16) as usize] as f32 / 216.0
}

/// GURPS Size and Speed/Range table, one tile = one yard.
pub fn range_penalty(dist: f32) -> i32 {
    const TABLE: [(f32, i32); 10] = [
        (2.0, 0), (3.0, -1), (5.0, -2), (7.0, -3), (10.0, -4),
        (15.0, -5), (20.0, -6), (30.0, -7), (50.0, -8), (70.0, -9),
    ];
    for (d, p) in TABLE {
        if dist <= d {
            return p;
        }
    }
    -10
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Skill {
    Guns,
    FastTalk,
    Computers,
}

impl Skill {
    pub fn name(self) -> &'static str {
        match self {
            Skill::Guns => "Guns",
            Skill::FastTalk => "Fast-Talk",
            Skill::Computers => "Computer Op",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Stats {
    pub st: i32,
    pub dx: i32,
    pub iq: i32,
    pub ht: i32,
    pub hp_bonus: i32,
    pub guns: i32,
    pub fast_talk: i32,
    pub computers: i32,
}

impl Stats {
    pub fn max_hp(&self) -> i32 {
        self.st + self.hp_bonus
    }
    pub fn basic_speed(&self) -> f32 {
        (self.dx + self.ht) as f32 / 4.0
    }
    pub fn basic_move(&self) -> i32 {
        self.basic_speed().floor() as i32
    }
    pub fn dodge(&self) -> i32 {
        self.basic_speed().floor() as i32 + 3
    }
    /// The Fallout bridge: how many tiles/actions you get per turn.
    pub fn action_points(&self) -> i32 {
        self.basic_move() + 3
    }
    pub fn skill(&self, s: Skill) -> i32 {
        match s {
            Skill::Guns => self.guns,
            Skill::FastTalk => self.fast_talk,
            Skill::Computers => self.computers,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Weapon {
    pub name: &'static str,
    pub dice: i32,
    pub add: i32,
    pub range: f32,
    pub ap_cost: i32,
}

impl Weapon {
    pub fn damage_str(&self) -> String {
        match self.add {
            0 => format!("{}d", self.dice),
            a => format!("{}d{:+}", self.dice, a),
        }
    }
    pub fn roll_damage(&self) -> i32 {
        (dice(self.dice) + self.add).max(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_d6_bounds_and_crits() {
        for _ in 0..5000 {
            let c = check(10);
            assert!((3..=18).contains(&c.roll));
            if c.roll <= 4 {
                assert_eq!(c.outcome, Outcome::CritSuccess);
            }
            if c.roll >= 17 {
                assert!(!c.ok());
            }
        }
        assert!((success_chance(10) - 0.5).abs() < 0.001);
        assert_eq!(range_penalty(5.0), -2);
    }
}
