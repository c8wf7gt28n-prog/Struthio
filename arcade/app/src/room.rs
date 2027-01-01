//! Where the game's picture goes on a screen: in the part of it that is free,
//! as large as fits, in the middle. All of it is in whatever the phone measures
//! its screen in.
use struthio::host::{FRAME_WIDTH, Signal};

/// The size of the app's window, and how far into it the camera reaches from
/// each side. The foot is left out: what a phone has there, such as the bar of
/// an iPhone, may lie over the game's scenery.
#[derive(Clone, Copy)]
pub struct Measures {
    pub width: f64,
    pub height: f64,
    pub left: f64,
    pub top: f64,
    pub right: f64,
}

impl Measures {
    /// Everything but where the camera is.
    pub fn room(&self) -> Room {
        Room {
            x: self.left,
            y: self.top,
            width: self.width - self.left - self.right,
            height: self.height - self.top,
        }
    }
}

/// The part of a window that the picture may use.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Room {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Room {
    /// What the game is told about it.
    pub fn signal(&self) -> Signal {
        Signal::Room { width: self.width as f32, height: self.height as f32 }
    }

    /// How a picture with so many rows hangs in it.
    pub fn hang(&self, rows: usize) -> Hanging {
        let (width, height) = (FRAME_WIDTH as f64, rows as f64);
        let scale = (self.width / width).min(self.height / height);
        Hanging {
            x: self.x + (self.width - width * scale) / 2.0,
            y: self.y + (self.height - height * scale) / 2.0,
            scale,
        }
    }
}

/// A picture in its room: its upper left corner, and the size of one of its
/// pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Hanging {
    pub x: f64,
    pub y: f64,
    pub scale: f64,
}

impl Hanging {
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
        let hanging = under_a_camera.hang(1600);
        assert_eq!(hanging, Hanging { x: 0.0, y: 60.0, scale: 0.5 });
        assert_eq!(hanging.rows_above(), 120);
        assert_eq!(hanging.on_picture(0.0, 60.0), (0.0, 0.0));
        assert_eq!(hanging.on_picture(384.0, 860.0), (768.0, 1600.0));
        assert_eq!(hanging.on_picture(10.0, 0.0), (20.0, -120.0));
    }

    #[test]
    fn in_any_other_it_is_whole_and_in_the_middle() {
        let wide = Room { x: 0.0, y: 0.0, width: 2000.0, height: 632.0 };
        assert_eq!(wide.hang(1264), Hanging { x: 808.0, y: 0.0, scale: 0.5 });
        let tall = Room { x: 0.0, y: 0.0, width: 768.0, height: 2000.0 };
        assert_eq!(tall.hang(1600), Hanging { x: 0.0, y: 200.0, scale: 1.0 });
    }

    #[test]
    fn a_room_leaves_out_what_the_camera_takes_and_goes_to_the_foot() {
        let on_its_side = Measures {
            width: 900.0,
            height: 400.0,
            left: 50.0,
            top: 10.0,
            right: 30.0,
        };
        assert_eq!(
            on_its_side.room(),
            Room { x: 50.0, y: 10.0, width: 820.0, height: 390.0 }
        );
    }
}
