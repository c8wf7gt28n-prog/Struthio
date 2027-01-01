//! Spans: for each row of a plate, the stretches where there is something to
//! do. Most of a plate is still or empty, and a row's spans are how the
//! drawing skips straight past all of that.
use super::WIDTH;
use std::ops::Range;

/// A gap this narrow between two stretches is cheaper to work through than
/// to step over.
const WORTH_SKIPPING: usize = 16;

/// The busy stretches of every row of a plate.
pub(super) struct Spans {
    /// Where each row's spans start in `runs`, and one more for the end.
    starts: Vec<u32>,
    runs: Vec<Range<u16>>,
}

impl Spans {
    /// Finds the spans of a plate from a row-by-row answer to "is this point
    /// busy?".
    pub fn find<T>(points: &[T], busy: impl Fn(&T) -> bool) -> Spans {
        let mut spans = Spans { starts: vec![0], runs: Vec::new() };
        for row in points.as_chunks::<WIDTH>().0 {
            let first = spans.runs.len();
            for x in (0..WIDTH).filter(|&x| busy(&row[x])) {
                match spans.runs[first..].last_mut() {
                    Some(run) if x - (run.end as usize) < WORTH_SKIPPING => {
                        run.end = x as u16 + 1
                    }
                    _ => spans.runs.push(x as u16..x as u16 + 1),
                }
            }
            spans.starts.push(spans.runs.len() as u32);
        }
        spans
    }

    /// The busy stretches of one row, left to right.
    pub fn of(&self, row: usize) -> impl Iterator<Item = Range<usize>> + '_ {
        self.runs[self.starts[row] as usize..self.starts[row + 1] as usize]
            .iter()
            .map(|run| run.start as usize..run.end as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(busy: &[usize]) -> Vec<bool> {
        (0..WIDTH).map(|x| busy.contains(&x)).collect()
    }

    #[test]
    fn a_row_with_nothing_to_do_has_no_spans() {
        let spans = Spans::find(&row(&[]), |&busy| busy);
        assert_eq!(spans.of(0).count(), 0);
    }

    #[test]
    fn near_neighbours_share_a_span_and_far_ones_do_not() {
        let mut points = row(&[10, 11, 20, 400, 767]);
        points.extend(row(&[5]));
        let spans = Spans::find(&points, |&busy| busy);
        assert_eq!(
            spans.of(0).collect::<Vec<_>>(),
            [10..21, 400..401, 767..768]
        );
        assert_eq!(spans.of(1).next(), Some(5..6));
    }
}
