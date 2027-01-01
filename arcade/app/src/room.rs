//! Where the game's picture goes on a screen: in the part of it that is free,
//! as large as fits, in the middle.
use struthio::host::{FRAME_WIDTH, Signal};

/// The part of a screen that the picture may use, in whatever the phone
/// measures it.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub struct Room {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// A picture in its room: its upper left corner, and the size of one of its
/// pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Place {
    pub x: f64,
    pub y: f64,
    pub scale: f64,
}

impl Room {
    /// What the game is told about it.
    pub fn signal(&self) -> Signal {
        Signal::Viewport {
            width: self.width as f32,
            height: self.height as f32,
        }
    }

    /// The place of a picture with so many rows.
    pub fn place(&self, rows: usize) -> Place {
        let (width, height) = (FRAME_WIDTH as f64, rows as f64);
        let scale = (self.width / width).min(self.height / height);
        let middle =
            |start: f64, room: f64, size: f64| start + (room - size) / 2.0;
        Place {
            x: middle(self.x, self.width, width * scale),
            y: middle(self.y, self.height, height * scale),
            scale,
        }
    }
}

impl Place {
    /// So many more rows reach from the picture to the upper edge of the
    /// screen.
    pub fn rows_above(&self) -> usize {
        (self.y / self.scale).ceil().max(0.0) as usize
    }

    /// A point of the screen as a point of the picture. It may lie outside.
    pub fn on_picture(&self, x: f64, y: f64) -> (f32, f32) {
        (((x - self.x) / self.scale) as f32, ((y - self.y) / self.scale) as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_fills_a_room_of_its_shape() {
        let under_a_camera =
            Room { x: 0.0, y: 60.0, width: 384.0, height: 800.0 };
        let place = under_a_camera.place(1600);
        assert_eq!(place, Place { x: 0.0, y: 60.0, scale: 0.5 });
        assert_eq!(place.rows_above(), 120);
        assert_eq!(place.on_picture(0.0, 60.0), (0.0, 0.0));
        assert_eq!(place.on_picture(384.0, 860.0), (768.0, 1600.0));
        assert_eq!(place.on_picture(10.0, 0.0), (20.0, -120.0));
    }

    #[test]
    fn in_any_other_it_is_whole_and_in_the_middle() {
        let wide = Room { x: 0.0, y: 0.0, width: 2000.0, height: 632.0 };
        assert_eq!(wide.place(1264), Place { x: 808.0, y: 0.0, scale: 0.5 });
        let tall = Room { x: 0.0, y: 0.0, width: 768.0, height: 2000.0 };
        assert_eq!(tall.place(1600), Place { x: 0.0, y: 200.0, scale: 1.0 });
    }
}
