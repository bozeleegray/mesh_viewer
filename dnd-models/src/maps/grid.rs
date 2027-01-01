//! The sheet of a battle map, the names of its squares, and outlines of sets of squares, as in `dnd-maps/src/maplib/grid.py`.
//!
//! Columns A to AT run from west to east, rows 1 to 34 from north to south. A square is a `Cell` (column, row) counted from 0. Points
//! on the grid are in squares, y to the south, from the north-west corner of A1.
use super::pdf::Canvas;
use crate::Result;
use std::collections::BTreeSet;

pub type Cell = (i32, i32);
pub type Cells = BTreeSet<Cell>;
pub type Point = [f64; 2];

/// One square (1 in) in points.
pub const PITCH: f64 = 72.0;
pub const PT_PER_MM: f64 = 72.0 / 25.4;
pub const COLS: i32 = 46;
pub const ROWS: i32 = 34;

/// Sizes of paper.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paper {
    /// ARCH E, 48 x 36 in.
    ArchE,
    /// Roll, 60 x 42 in.
    Roll42,
}

/// Places the grid in the middle of the paper.
pub struct Sheet {
    pub paper: Paper,
    /// Width and height in points.
    pub size: Point,
    /// Border to the left and right of the grid, and above and below it, in points.
    pub border: Point,
}

impl Sheet {
    pub fn new(paper: Paper) -> Sheet {
        let size = match paper {
            Paper::ArchE => [48.0, 36.0],
            Paper::Roll42 => [60.0, 42.0],
        }
        .map(|inches| inches * 72.0);
        let border = [0.5 * (size[0] - f64::from(COLS) * PITCH), 0.5 * (size[1] - f64::from(ROWS) * PITCH)];
        Sheet { paper, size, border }
    }

    /// From a point on the grid to the page, whose y points up.
    pub fn p(&self, [x, y]: Point) -> Point {
        [self.border[0] + x * PITCH, self.size[1] - self.border[1] - y * PITCH]
    }

    /// Middle of a square on the page.
    pub fn middle(&self, (c, r): Cell) -> Point {
        self.p([f64::from(c) + 0.5, f64::from(r) + 0.5])
    }

    /// Path through points on the grid.
    pub fn path(&self, cv: &mut Canvas, points: &[Point], closed: bool) {
        cv.points(&points.iter().map(|p| self.p(*p)).collect::<Vec<_>>(), closed);
    }
}

// ---------------------------------------------------------------- names

pub fn col_letter(c: i32) -> String {
    let (mut s, mut c) = (Vec::new(), c + 1);
    while c > 0 {
        s.insert(0, b'A' + ((c - 1) % 26) as u8);
        c = (c - 1) / 26;
    }
    s.into_iter().map(char::from).collect()
}

pub fn cell_name((c, r): Cell) -> String {
    format!("{}{}", col_letter(c), r + 1)
}

/// "C4" is (2, 3).
pub fn cell(name: &str) -> Result<Cell> {
    let s = name.trim();
    let (letters, digits) = s.split_at(s.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(s.len()));
    let row = digits.trim_start();
    if letters.is_empty() || row.is_empty() || !row.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("bad cell {name:?}").into());
    }
    let c = letters.bytes().fold(0i32, |n, b| n.saturating_mul(26).saturating_add(i32::from(b.to_ascii_uppercase() - b'A') + 1)) - 1;
    match row.parse::<i32>() {
        Ok(r) if (1..=ROWS).contains(&r) && c < COLS => Ok((c, r - 1)),
        _ => Err(format!("cell {name:?} outside the 46 x 34 grid").into()),
    }
}

/// Block of squares between two corners, both included: west, north, east, south.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region(pub [i32; 4]);

impl Region {
    /// "C4-H9", any two opposite corners, or a single square.
    pub fn new(name: &str) -> Result<Region> {
        let (a, b) = name.split_once('-').unwrap_or((name, ""));
        let (c0, r0) = cell(a)?;
        let (c1, r1) = if b.is_empty() { (c0, r0) } else { cell(b)? };
        Ok(Region([c0.min(c1), r0.min(r1), c0.max(c1), r0.max(r1)]))
    }

    pub fn cells(&self) -> Cells {
        let [c0, r0, c1, r1] = self.0;
        (c0..=c1).flat_map(|c| (r0..=r1).map(move |r| (c, r))).collect()
    }

    /// The squares along its edge.
    pub fn ring(&self) -> Cells {
        let [c0, r0, c1, r1] = self.0;
        self.cells().into_iter().filter(|(c, r)| [c0, c1].contains(c) || [r0, r1].contains(r)).collect()
    }
}

/// Band of `width` squares along a line of anchors, each the north-west square of a block as wide as the band. Every stretch runs
/// along a row or a column.
pub fn path_cells(anchors: &[Cell], width: i32) -> Result<Cells> {
    let mut out = Cells::new();
    for w in anchors.windows(2) {
        let [(c0, r0), (c1, r1)] = [w[0], w[1]];
        if c0 != c1 && r0 != r1 {
            return Err(format!("path from {} to {} is neither level nor upright", cell_name(w[0]), cell_name(w[1])).into());
        }
        for c in c0.min(c1)..(c0.max(c1) + width).min(COLS) {
            out.extend((r0.min(r1)..(r0.max(r1) + width).min(ROWS)).map(|r| (c, r)));
        }
    }
    Ok(out)
}

/// The eight squares round a square, also those beyond the edge of the grid.
pub fn neighbors((c, r): Cell) -> impl Iterator<Item = Cell> {
    (-1..=1).flat_map(move |dc| (-1..=1).map(move |dr| (c + dc, r + dr))).filter(move |n| *n != (c, r))
}

// ---------------------------------------------------------------- outlines

/// Outlines of a set of squares as loops of their corners. They start at the north-west; the loop round an area runs east along its
/// northern edge, the loop round a hole the other way.
pub fn cell_loops(cells: &Cells) -> Vec<Vec<Cell>> {
    let mut edges: BTreeSet<(Cell, Cell)> = BTreeSet::new();
    for &(c, r) in cells {
        let corners = [(c, r), (c + 1, r), (c + 1, r + 1), (c, r + 1)];
        for (i, beyond) in [(c, r - 1), (c + 1, r), (c, r + 1), (c - 1, r)].iter().enumerate() {
            if !cells.contains(beyond) {
                edges.insert((corners[i], corners[(i + 1) % 4]));
            }
        }
    }
    let mut loops = Vec::new();
    while let Some(first) = edges.pop_first() {
        let (mut p, mut q) = first;
        let mut points = vec![p];
        loop {
            // where two squares touch at a corner, turn toward the set: so loops do not cross
            let inward = (q.0 - (q.1 - p.1), q.1 + (q.0 - p.0));
            let next = if edges.contains(&(q, inward)) { Some((q, inward)) } else { edges.range((q, (i32::MIN, i32::MIN))..).next().copied().filter(|e| e.0 == q) };
            let Some(e) = next else { break };
            edges.remove(&e);
            points.push(q);
            (p, q) = e;
        }
        let n = points.len();
        let bends = |i: usize| {
            let [a, b, c] = [points[(i + n - 1) % n], points[i], points[(i + 1) % n]];
            (b.0 - a.0) * (c.1 - b.1) != (b.1 - a.1) * (c.0 - b.0)
        };
        loops.push((0..n).filter(|i| bends(*i)).map(|i| points[i]).collect());
    }
    loops
}

/// A loop whose corners are rounded from `radius` squares before to `radius` after them.
pub fn round_corners(points: &[Point], radius: f64) -> Vec<Point> {
    let n = points.len();
    let toward = |p: Point, q: Point| {
        let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
        let l = dx.hypot(dy);
        let d = if l > 0.0 { radius.min(0.5 * l) / l } else { 0.0 };
        [p[0] + dx * d, p[1] + dy * d]
    };
    let mut out = Vec::with_capacity(5 * n);
    for i in 0..n {
        let p = points[i];
        let (a, b) = (toward(p, points[(i + n - 1) % n]), toward(p, points[(i + 1) % n]));
        out.extend([0.0, 0.25, 0.5, 0.75, 1.0].map(|t: f64| {
            let u = 1.0 - t;
            [0, 1].map(|k| u * u * a[k] + 2.0 * u * t * p[k] + t * t * b[k])
        }));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::random::Random;
    use super::*;

    #[test]
    fn names_of_squares() {
        for (name, at) in [("A1", (0, 0)), (" c4 ", (2, 3)), ("Z 34", (25, 33)), ("AA10", (26, 9)), ("AT34", (45, 33))] {
            assert_eq!(cell(name).unwrap(), at);
            assert_eq!(cell_name(at), name.replace(' ', "").to_uppercase());
        }
        for bad in ["", "4", "C", "C4x", "4C", "A0", "A35", "AU1", "ZZZZZZZZZZ1", "A99999999999", "C-4"] {
            assert!(cell(bad).is_err(), "{bad}");
        }
        assert_eq!(Region::new("H9-C4").unwrap(), Region([2, 3, 7, 8]));
        assert_eq!(Region::new("C4").unwrap(), Region([2, 3, 2, 3]));
    }

    #[test]
    fn sets_of_squares() {
        let r = Region::new("C4-F6").unwrap();
        assert_eq!((r.cells().len(), r.ring().len()), (12, 10));
        // an L of two squares' width, cut off at the eastern edge
        let p = path_cells(&[(42, 2), (42, 5), (45, 5)], 2).unwrap();
        assert_eq!(p.len(), 2 * 5 + 2 * 2);
        assert!(path_cells(&[(0, 0), (1, 1)], 1).is_err());
        assert_eq!(neighbors((0, 0)).count(), 8);
    }

    #[test]
    fn page_points() {
        for (paper, border) in [(Paper::ArchE, [72.0, 72.0]), (Paper::Roll42, [504.0, 288.0])] {
            let s = Sheet::new(paper);
            assert_eq!(s.border, border);
            assert_eq!(s.p([0.0, 0.0]), [border[0], s.size[1] - border[1]]);
            assert_eq!(s.p([46.0, 34.0]), [s.size[0] - border[0], border[1]]);
            assert_eq!(s.middle((0, 0)), s.p([0.5, 0.5]));
        }
    }

    /// The same loops, from the same corner and in the same order, as `cell_loops` in Python: a ring with a hole, two squares that
    /// touch at a corner, and random sets.
    #[test]
    fn loops_are_those_of_python() {
        assert_eq!(
            cell_loops(&Region([1, 1, 3, 3]).ring()),
            [[(1, 1), (4, 1), (4, 4), (1, 4)], [(2, 2), (2, 3), (3, 3), (3, 2)]]
        );
        assert_eq!(cell_loops(&Cells::from([(0, 0), (1, 1)])), [[(0, 0), (1, 0), (1, 1), (0, 1)], [(1, 1), (2, 1), (2, 2), (1, 2)]]);
        let mut r = Random::for_map("loops", "");
        let mut sum = 0u32;
        for k in 0..40 {
            let cells: Cells = (0..10 + 4 * k).map(|_| (r.below(12) as i32, r.below(12) as i32)).collect();
            for l in cell_loops(&cells) {
                let numbers = l.iter().flat_map(|p| [p.0, p.1]);
                sum = std::iter::once(l.len() as i32).chain(numbers).fold(sum, |h, x| h.wrapping_mul(31).wrapping_add(x as u32));
            }
        }
        assert_eq!(sum, 1237739010);
    }

    #[test]
    fn rounded_square() {
        let out = round_corners(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], 0.2);
        let want = [[0.0, 0.2], [0.0125, 0.1125], [0.05, 0.05], [0.1125, 0.0125], [0.2, 0.0]];
        assert_eq!(out.len(), 20);
        assert!(out.iter().zip(want).all(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-12), "{out:?}");
    }
}
