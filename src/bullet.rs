use ratatui::{buffer::Buffer, layout::Rect, style::Style, widgets::WidgetRef};

use crate::config::TIMESTEP;

const BULLET_VELOCITY: f64 = -5.0;

pub struct Bullet {
    position: (f64, f64),
}

impl Bullet {
    pub fn new(position: (f64, f64)) -> Self {
        Bullet { position }
    }

    pub fn position(&self) -> (f64, f64) {
        self.position
    }

    pub fn update_position(&mut self) {
        let new_position = (
            self.position.0,
            self.position.1 + BULLET_VELOCITY * TIMESTEP,
        );

        self.position = new_position;
    }
}

impl WidgetRef for Bullet {
    fn render_ref(&self, area: Rect, buf: &mut Buffer) {
        let screen_x = self.position.0.round() as u16;
        let screen_y = self.position.1.round() as u16;

        let style = Style::new().yellow();

        buf.set_string(area.x + screen_x, area.y + screen_y, "█", style);
    }
}
