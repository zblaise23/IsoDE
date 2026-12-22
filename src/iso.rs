use macroquad::prelude::*;

pub const TILE_W: f32 = 64.0;
pub const TILE_H: f32 = 32.0;

/// Isometric camera. `center` is in tile space (fractional).
pub struct Cam {
    pub center: Vec2,
    pub zoom: f32,
}

impl Cam {
    fn origin() -> Vec2 {
        vec2(screen_width() * 0.5, (screen_height() - crate::game::PANEL_H) * 0.5)
    }

    pub fn to_screen(&self, t: Vec2) -> Vec2 {
        let d = t - self.center;
        let o = Self::origin();
        vec2(
            o.x + (d.x - d.y) * TILE_W * 0.5 * self.zoom,
            o.y + (d.x + d.y) * TILE_H * 0.5 * self.zoom,
        )
    }

    pub fn to_tile(&self, s: Vec2) -> IVec2 {
        let o = Self::origin();
        let sx = (s.x - o.x) / (TILE_W * 0.5 * self.zoom);
        let sy = (s.y - o.y) / (TILE_H * 0.5 * self.zoom);
        let fx = (sy + sx) * 0.5 + self.center.x;
        let fy = (sy - sx) * 0.5 + self.center.y;
        ivec2(fx.round() as i32, fy.round() as i32)
    }
}
