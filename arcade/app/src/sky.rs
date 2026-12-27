//! What is to be seen above the picture, where the camera is: its uppermost row goes on, and fades into the dark.

/// How much light is left in one of the rows `above` a picture, of 255 parts. Row 0 is the first of the screen.
pub fn light(row: usize, above: usize) -> u32 {
    (255 * row * row / (above * above)) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_dark_at_the_edge_and_as_bright_as_the_picture_where_that_begins() {
        assert_eq!(light(0, 118), 0);
        assert!((249..255).contains(&light(117, 118)));
        assert!((1..118).all(|row| light(row, 118) >= light(row - 1, 118)));
    }
}
