//! A colour by its hue: for art that is turned toward another colour and stays
//! as bright as it was.

/// A colour by where it stands on the wheel of colours.
pub struct Hue {
    /// How far round the wheel it is, in degrees: red is at 0, yellow at 60,
    /// green at 120, cyan at 180, blue at 240 and violet at 300, which is -60.
    pub degrees: f32,
    /// How much of it is colour: 0 for a grey and 1 for the purest.
    pub saturation: f32,
    /// Its brightest channel, 0 to 1.
    pub brightest: f32,
}

impl Hue {
    /// The hue of a colour; each channel is 0 to 1. A grey has none, and is
    /// taken for a red with no red in it.
    pub fn of([red, green, blue]: [f32; 3]) -> Hue {
        let brightest = red.max(green).max(blue);
        let spread = brightest - red.min(green).min(blue);
        if spread == 0.0 {
            return Hue { degrees: 0.0, saturation: 0.0, brightest };
        }
        // The brightest channel says which third of the wheel it is in, and the
        // other two how far to either side of the middle of that.
        let sixths = if brightest == red {
            (green - blue) / spread
        } else if brightest == green {
            (blue - red) / spread + 2.0
        } else {
            (red - green) / spread + 4.0
        };
        Hue {
            degrees: sixths * 60.0,
            saturation: spread / brightest,
            brightest,
        }
    }

    /// The colour again. Going round the wheel, a channel falls for a sixth of
    /// it, is at its darkest for two, rises for one and is full for two; and
    /// red begins to fall at yellow, green at cyan and blue at violet, which
    /// are 1, 3 and 5 sixths on, or 5, 3 and 1 short of the whole.
    pub fn colour(&self) -> [f32; 3] {
        let spread = self.brightest * self.saturation;
        [5.0, 3.0, 1.0].map(|short| {
            let sixths = short + self.degrees / 60.0;
            let sixths = if sixths < 6.0 { sixths } else { sixths - 6.0 };
            self.brightest - spread * sixths.min(4.0 - sixths).clamp(0.0, 1.0)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_six_colours_of_the_wheel_stand_sixty_degrees_apart() {
        for (colour, degrees) in [
            ([1.0, 0.0, 0.0], 0.0),
            ([1.0, 1.0, 0.0], 60.0),
            ([0.0, 1.0, 0.0], 120.0),
            ([0.0, 1.0, 1.0], 180.0),
            ([0.0, 0.0, 1.0], 240.0),
            ([1.0, 0.0, 1.0], -60.0),
        ] {
            let hue = Hue::of(colour);
            assert_eq!((hue.degrees, hue.saturation), (degrees, 1.0));
            assert_eq!(hue.colour(), colour);
        }
    }

    #[test]
    fn a_grey_has_no_hue_and_stays_as_it_is() {
        for grey in [0.0, 0.3, 1.0] {
            assert_eq!(Hue::of([grey; 3]).saturation, 0.0);
            assert_eq!(Hue::of([grey; 3]).colour(), [grey; 3]);
        }
    }
}
