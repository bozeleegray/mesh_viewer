//! Flat geometry of the battle maps: what the Python maps do with Shapely.
//!
//! Areas are `CrossSection`s: union, difference, intersection, `hull`, `simplify`, `bounds`, `decompose` and `translate` come with
//! them; `Region` adds the rest. Lines are `Line`. Coordinates are grid units, as in `maplib/organic.py`.
//!
//! | Shapely | here |
//! |---|---|
//! | `Polygon(pts)`, `box`, `Point(p).buffer(r, n)` | `Region::polygon`, `rect`, `disc` |
//! | `area.buffer(d, n, join_style=...)` | `Region::grow` |
//! | `line.buffer(r, cap_style=..., join_style=...)` | `Line::band` |
//! | `polygons(geom)`, `.exterior`, `.interiors` | `Region::parts`, `Part` |
//! | `unary_union`, `symmetric_difference` | `CrossSection::batch_union`, `Region::either` |
//! | `prep(area).contains(Point(p))` | `Inside::new(&area).has(p)` |
//! | `line.intersection(area)`, `line.difference(area)` | `Line::within`, `Line::outside` |
//! | `interpolate`, `project`, `substring`, `nearest_points` | `Line::at`, `along`, `piece`, `nearest` |
//! | `affinity.rotate`, `affinity.scale` | `Region::turn`, `Region::stretch` |
//! | `voronoi_diagram` | `voronoi` |
//!
//! `buffer(0)`, which the Python maps use to repair outlines that cross themselves, is not needed: `polygon` takes them as they are.
use manifold_csg::{CrossSection, FillRule, JoinType};

pub type Point = [f64; 2];

/// A point closer than this to an edge lies on it.
const ON: f64 = 1e-9;
/// Sharper corners than this many times the width are cut off, as in Shapely.
const MITER: f64 = 5.0;

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}
/// a + d * t
fn on(a: Point, d: Point, t: f64) -> Point {
    [a[0] + d[0] * t, a[1] + d[1] * t]
}
fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn cross(a: Point, b: Point) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn dist(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
/// Place of the point of the segment a-b that is nearest to p, from 0 to 1.
fn foot(p: Point, a: Point, b: Point) -> f64 {
    let d = sub(b, a);
    let l = dot(d, d);
    if l > 0.0 { (dot(sub(p, a), d) / l).clamp(0.0, 1.0) } else { 0.0 }
}

/// Corners of a widened outline. `Round(n)`: n edges to a quarter circle (Shapely: `resolution`, 16 if not given).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Join {
    Round(usize),
    Miter,
}

/// Ends of a widened line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cap {
    Round,
    Flat,
}

/// A line through points. It is a ring if it ends where it starts.
#[derive(Clone, Debug, PartialEq)]
pub struct Line(pub Vec<Point>);

impl Line {
    /// The ring through points that do not repeat the first one.
    pub fn ring(mut pts: Vec<Point>) -> Line {
        pts.extend(pts.first().copied());
        Line(pts)
    }

    pub fn is_ring(&self) -> bool {
        self.0.len() > 3 && self.0.first() == self.0.last()
    }

    fn segments(&self) -> impl Iterator<Item = (Point, Point)> + '_ {
        self.0.windows(2).map(|w| (w[0], w[1]))
    }

    pub fn length(&self) -> f64 {
        self.segments().map(|(a, b)| dist(a, b)).sum()
    }

    /// The point at the distance d along the line; a negative one counts from the end.
    pub fn at(&self, d: f64) -> Point {
        let mut left = if d < 0.0 { self.length() + d } else { d }.max(0.0);
        for (a, b) in self.segments() {
            let l = dist(a, b);
            if left <= l && l > 0.0 {
                return on(a, sub(b, a), left / l);
            }
            left -= l;
        }
        self.0[self.0.len() - 1]
    }

    /// How far along the line its point nearest to p is, and how far that is from p.
    fn nearest_at(&self, p: Point) -> (f64, f64) {
        let (mut best, mut s) = ((0.0, f64::INFINITY), 0.0);
        for (a, b) in self.segments() {
            let (t, l) = (foot(p, a, b), dist(a, b));
            let d = dist(p, on(a, sub(b, a), t));
            if d < best.1 {
                best = (s + t * l, d);
            }
            s += l;
        }
        best
    }

    pub fn along(&self, p: Point) -> f64 {
        self.nearest_at(p).0
    }
    pub fn distance(&self, p: Point) -> f64 {
        self.nearest_at(p).1
    }
    pub fn nearest(&self, p: Point) -> Point {
        self.at(self.along(p))
    }

    /// The part between the distances d0 < d1.
    pub fn piece(&self, d0: f64, d1: f64) -> Line {
        let (mut out, mut s) = (vec![self.at(d0.max(0.0))], 0.0);
        for (a, b) in self.segments() {
            s += dist(a, b);
            if s > d0 + ON && s < d1 - ON {
                out.push(b);
            }
        }
        out.push(self.at(d1.max(0.0)));
        Line(out)
    }

    /// The area within r of the line. A ring has no ends.
    pub fn band(&self, r: f64, cap: Cap, join: Join) -> CrossSection {
        let mut p = self.0.clone();
        p.dedup_by(|a, b| dist(*a, *b) < ON);
        let quarter = if let Join::Round(n) = join { n } else { 16 };
        if p.len() < 2 {
            return if cap == Cap::Round && !p.is_empty() { CrossSection::disc(p[0], r, quarter) } else { CrossSection::empty() };
        }
        let d: Vec<Point> = p.windows(2).map(|w| on([0.0; 2], sub(w[1], w[0]), 1.0 / dist(w[0], w[1]))).collect();
        let left = |d: Point| [-d[1] * r, d[0] * r];
        let mut out: Vec<CrossSection> = d
            .iter()
            .enumerate()
            .map(|(i, &d)| CrossSection::polygon(&[on(p[i], left(d), -1.0), on(p[i + 1], left(d), -1.0), on(p[i + 1], left(d), 1.0), on(p[i], left(d), 1.0)]))
            .collect();
        let mut corner = |c: Point, d0: Point, d1: Point| {
            let turn = cross(d0, d1).atan2(dot(d0, d1));
            if turn.abs() < 1e-7 {
                return;
            }
            // the gap is on the outer side
            let s = -turn.signum();
            let (a, b) = (on(c, left(d0), s), on(c, left(d1), s));
            out.push(CrossSection::polygon(&match join {
                Join::Round(n) => fan(c, a, turn, n),
                Join::Miter => {
                    let (sin, cos) = (turn.abs() / 2.0).sin_cos();
                    let reach = if MITER * cos >= 1.0 { r * sin / cos } else { r * (MITER - cos) / sin };
                    vec![c, a, on(a, d0, reach), on(b, d1, -reach), b]
                }
            }));
        };
        (1..d.len()).for_each(|i| corner(p[i], d[i - 1], d[i]));
        let (first, last) = (d[0], d[d.len() - 1]);
        if self.is_ring() {
            corner(p[0], last, first);
        } else if cap == Cap::Round {
            for (c, d) in [(p[0], [-first[0], -first[1]]), (p[p.len() - 1], last)] {
                out.push(CrossSection::polygon(&fan(c, on(c, left(d), -1.0), std::f64::consts::PI, quarter)));
            }
        }
        CrossSection::batch_union(&out)
    }

    /// The parts of the line in the area, its edge included.
    pub fn within(&self, area: &Inside) -> Vec<Line> {
        self.cut(area, |s| s != Side::Out)
    }
    /// The parts of the line outside the area.
    pub fn outside(&self, area: &Inside) -> Vec<Line> {
        self.cut(area, |s| s == Side::Out)
    }

    fn cut(&self, area: &Inside, keep: impl Fn(Side) -> bool) -> Vec<Line> {
        let mut out: Vec<Line> = Vec::new();
        let mut open = false;
        for (a, b) in self.segments() {
            let (d, l) = (sub(b, a), dist(a, b));
            if l < ON {
                continue;
            }
            let mut ts = vec![0.0, 1.0];
            for &[p, q] in area.near(a[1].min(b[1]), a[1].max(b[1])) {
                let (e, c) = (sub(q, p), cross(d, sub(q, p)));
                if c.abs() > 1e-12 * l * dist(p, q) {
                    let (t, u) = (cross(sub(p, a), e) / c, cross(sub(p, a), d) / c);
                    if (-ON..=1.0 + ON).contains(&u) {
                        ts.push(t);
                    }
                } else {
                    // the edge may lie on the line
                    ts.extend([p, q].map(|v| dot(sub(v, a), d) / (l * l)));
                }
            }
            ts.retain(|t| (0.0..=1.0).contains(t));
            ts.sort_by(f64::total_cmp);
            ts.dedup_by(|t, s| (*t - *s) * l < ON);
            for w in ts.windows(2) {
                let inside = keep(area.side(on(a, d, (w[0] + w[1]) / 2.0)));
                if inside && !open {
                    out.push(Line(vec![on(a, d, w[0])]));
                }
                if inside {
                    let pts = &mut out.last_mut().expect("a part is open").0;
                    // one straight part, however often the area's edge touches it
                    if pts.len() > 1 && w[0] > 0.0 && open {
                        pts.pop();
                    }
                    pts.push(if w[1] == 1.0 { b } else { on(a, d, w[1]) });
                }
                open = inside;
            }
        }
        out
    }
}

/// Corner c of a round outline: from the point a round c by `turn`, with n edges to a quarter circle.
fn fan(c: Point, a: Point, turn: f64, n: usize) -> Vec<Point> {
    let steps = (turn.abs() / (std::f64::consts::FRAC_PI_2 / n as f64) + 0.5).floor().max(1.0);
    let v = sub(a, c);
    let mut out = vec![c];
    out.extend((0..=steps as usize).map(|k| {
        let (s, co) = (turn * k as f64 / steps).sin_cos();
        [c[0] + v[0] * co - v[1] * s, c[1] + v[0] * s + v[1] * co]
    }));
    out
}

/// One piece of an area: its outline and its holes, all of them rings.
#[derive(Clone, Debug)]
pub struct Part {
    pub outer: Line,
    pub holes: Vec<Line>,
}

/// What the maps need of an area beyond the methods of `CrossSection`.
pub trait Region: Sized {
    /// The area inside an outline, whichever way it runs.
    fn polygon(pts: &[Point]) -> Self;
    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Self;
    /// A disc whose edge has 4n corners.
    fn disc(c: Point, r: f64, n: usize) -> Self;
    /// Widened by d, or narrowed if d is negative.
    fn grow(&self, d: f64, join: Join) -> Self;
    /// What is in one of two areas, but not in both.
    fn either(&self, other: &Self) -> Self;
    /// Turned by degrees about a point, from +X toward +Y.
    fn turn(&self, deg: f64, about: Point) -> Self;
    fn stretch(&self, by: Point, about: Point) -> Self;
    /// All outlines, those of holes too.
    fn rings(&self) -> Vec<Line>;
    fn parts(&self) -> Vec<Part>;
    fn centroid(&self) -> Point;
    /// A point inside, away from the edge. `None` if the area is empty.
    fn some_point(&self) -> Option<Point>;
    /// Whether the two overlap. Areas that only touch do not (in Shapely they intersect).
    fn meets(&self, other: &Self) -> bool;
    /// How far p is from the area: 0 inside.
    fn distance(&self, p: Point) -> f64;
}

impl Region for CrossSection {
    fn polygon(pts: &[Point]) -> Self {
        CrossSection::from_simple_polygon_with_fill_rule(pts, FillRule::NonZero)
    }
    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Self {
        CrossSection::polygon(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
    }
    fn disc(c: Point, r: f64, n: usize) -> Self {
        CrossSection::circle(r, 4 * n as i32).translate(c[0], c[1])
    }
    fn grow(&self, d: f64, join: Join) -> Self {
        match join {
            // within 0.01 % of the area that Shapely gets
            Join::Round(n) => self.offset(d, JoinType::Round, MITER, 4 * n as i32),
            // `offset` cuts off sharp corners elsewhere than Shapely
            Join::Miter => {
                let edge: Vec<Self> = self.rings().iter().map(|r| r.band(d.abs(), Cap::Flat, join)).collect();
                let edge = CrossSection::batch_union(&edge);
                if d > 0.0 { self.union(&edge) } else { self.difference(&edge) }
            }
        }
    }
    fn either(&self, other: &Self) -> Self {
        self.union(other).difference(&self.intersection(other))
    }
    fn turn(&self, deg: f64, [x, y]: Point) -> Self {
        self.translate(-x, -y).rotate(deg).translate(x, y)
    }
    fn stretch(&self, by: Point, [x, y]: Point) -> Self {
        self.translate(-x, -y).scale(by[0], by[1]).translate(x, y)
    }
    fn rings(&self) -> Vec<Line> {
        self.to_polygons().into_iter().map(Line::ring).collect()
    }
    fn parts(&self) -> Vec<Part> {
        self.decompose()
            .iter()
            .map(|p| {
                // the outline runs the other way round than the holes
                let (outer, holes): (Vec<Line>, _) = p.rings().into_iter().partition(|r| twice_area(r) > 0.0);
                Part { outer: outer.into_iter().next().expect("a part has an outline"), holes }
            })
            .collect()
    }
    fn centroid(&self) -> Point {
        let rings = self.rings();
        let Some(&o) = rings.first().and_then(|r| r.0.first()) else { return [0.0; 2] };
        let (mut sum, mut all) = ([0.0; 2], 0.0);
        for (a, b) in rings.iter().flat_map(Line::segments) {
            let (a, b) = (sub(a, o), sub(b, o));
            let w = cross(a, b);
            sum = on(sum, [a[0] + b[0], a[1] + b[1]], w);
            all += w;
        }
        on(o, sum, 1.0 / (3.0 * all))
    }
    fn some_point(&self) -> Option<Point> {
        let rings = self.rings();
        let b = self.bounds();
        let mid = (b.min()[1] + b.max()[1]) / 2.0;
        // a line halfway between two corners, so that it runs through none; the middle of its widest stretch inside
        let ys = || rings.iter().flat_map(|r| r.0.iter().map(|p| p[1]));
        let (low, high) = (ys().filter(|&y| y <= mid).reduce(f64::max)?, ys().filter(|&y| y > mid).reduce(f64::min)?);
        let y = (low + high) / 2.0;
        let scan = Line(vec![[b.min()[0] - 1.0, y], [b.max()[0] + 1.0, y]]).within(&Inside::new(self));
        let wide = scan.iter().max_by(|a, b| a.length().total_cmp(&b.length()))?;
        Some(wide.at(wide.length() / 2.0))
    }
    fn meets(&self, other: &Self) -> bool {
        !self.intersection(other).is_empty()
    }
    fn distance(&self, p: Point) -> f64 {
        if Inside::new(self).side(p) != Side::Out {
            return 0.0;
        }
        self.rings().iter().map(|r| r.distance(p)).fold(f64::INFINITY, f64::min)
    }
}

fn twice_area(ring: &Line) -> f64 {
    ring.segments().map(|(a, b)| cross(a, b)).sum()
}

/// Where a point is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    In,
    Edge,
    Out,
}

/// An area prepared for many questions about points. Its edges are sorted into strips by y.
pub struct Inside {
    strips: Vec<Vec<[Point; 2]>>,
    y0: f64,
    /// Strips per unit.
    per: f64,
}

impl Inside {
    pub fn new(area: &CrossSection) -> Inside {
        let edges: Vec<[Point; 2]> = area.rings().iter().flat_map(|r| r.segments().map(|(a, b)| [a, b]).collect::<Vec<_>>()).collect();
        let b = area.bounds();
        let (y0, high) = if edges.is_empty() { (0.0, 1.0) } else { (b.min()[1], b.max()[1] - b.min()[1]) };
        let n = (edges.len() / 4).clamp(1, 1000);
        let mut inside = Inside { strips: vec![Vec::new(); n], y0, per: n as f64 / high };
        for e in edges {
            let (i, j) = inside.strip(e[0][1].min(e[1][1]), e[0][1].max(e[1][1]));
            inside.strips[i..=j].iter_mut().for_each(|s| s.push(e));
        }
        inside
    }

    /// First and last strip between two y.
    fn strip(&self, low: f64, high: f64) -> (usize, usize) {
        let i = |y: f64| (((y - self.y0) * self.per).max(0.0) as usize).min(self.strips.len() - 1);
        (i(low - ON), i(high + ON))
    }

    /// The edges between two y; some of them more than once.
    fn near(&self, low: f64, high: f64) -> impl Iterator<Item = &[Point; 2]> {
        let (i, j) = self.strip(low, high);
        self.strips[i..=j].iter().flatten()
    }

    pub fn side(&self, p: Point) -> Side {
        let mut inside = false;
        // a point on the border of two strips finds its edges in either of them
        let (i, _) = self.strip(p[1], p[1]);
        for &[a, b] in &self.strips[i] {
            if dist(p, on(a, sub(b, a), foot(p, a, b))) < ON {
                return Side::Edge;
            }
            if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                inside = !inside;
            }
        }
        if inside { Side::In } else { Side::Out }
    }

    /// Whether p is inside; a point on the edge is not.
    pub fn has(&self, p: Point) -> bool {
        self.side(p) == Side::In
    }
}

/// For each of the seeds, the part of the frame (x0, y0, x1, y1) that is nearer to it than to the others. In the order of the
/// seeds, which is not that of Shapely.
pub fn voronoi(seeds: &[Point], [x0, y0, x1, y1]: [f64; 4]) -> Vec<CrossSection> {
    let cell = |s: Point| {
        let mut others: Vec<Point> = seeds.iter().copied().filter(|&o| o != s).collect();
        others.sort_by(|&a, &b| dist(s, a).total_cmp(&dist(s, b)));
        let mut c = vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
        for o in others {
            // farther seeds cannot reach the cell
            if dist(s, o) > 2.0 * c.iter().map(|&p| dist(s, p)).fold(0.0, f64::max) {
                break;
            }
            let (m, n) = (on(s, sub(o, s), 0.5), sub(o, s));
            let h = |p: Point| dot(sub(p, m), n);
            let mut kept = Vec::new();
            for (i, &p) in c.iter().enumerate() {
                let q = c[(i + 1) % c.len()];
                let (a, b) = (h(p), h(q));
                if a <= 0.0 {
                    kept.push(p);
                }
                if (a < 0.0 && b > 0.0) || (a > 0.0 && b < 0.0) {
                    kept.push(on(p, sub(q, p), a / (a - b)));
                }
            }
            c = kept;
            if c.is_empty() {
                break;
            }
        }
        CrossSection::polygon(&c)
    };
    seeds.iter().map(|&s| cell(s)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // The expected numbers are those of Shapely 2.2.0 (GEOS 3.14.1) for the same shapes.
    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-8, "{a} is not {b}");
    }
    fn same(a: &[Point], b: &[Point]) {
        assert!(a.len() == b.len() && a.iter().zip(b).all(|(&p, &q)| dist(p, q) < 1e-8), "{a:?} is not {b:?}");
    }
    fn lines(a: &[Line], b: &[&[Point]]) {
        assert_eq!(a.len(), b.len(), "{a:?}");
        a.iter().zip(b).for_each(|(a, b)| same(&a.0, b));
    }
    /// 6 x 5 with a three-cornered hole.
    fn plate() -> CrossSection {
        CrossSection::rect(0.0, 0.0, 6.0, 5.0).difference(&CrossSection::polygon(&[[2.0, 1.0], [5.0, 1.0], [3.0, 3.0]]))
    }
    fn zigzag() -> Line {
        Line(vec![[-1.0, 2.0], [3.0, 2.0], [3.0, 7.0], [5.0, 4.0], [5.0, -1.0]])
    }

    #[test]
    fn bands_are_those_of_shapely() {
        let (round, flat) = (Join::Round(16), Join::Miter);
        let l = Line(vec![[0.0, 0.0], [4.0, 0.0], [4.0, 3.0]]);
        for (cap, join, area) in [(Cap::Round, round, 7.730171403), (Cap::Round, flat, 7.784137123), (Cap::Flat, round, 6.946034281), (Cap::Flat, flat, 7.0)] {
            close(l.band(0.5, cap, join).area(), area);
        }
        // the corner is cut off at five times the width
        let sharp = Line(vec![[0.0, 0.0], [4.0, 0.0], [0.5, 0.6]]);
        close(sharp.band(0.3, Cap::Flat, flat).area(), 4.177108715631553);
        // a ring has corners only
        let ring = Line::ring(vec![[0.0, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]]);
        close(ring.band(0.5, Cap::Flat, flat).area(), 14.0);
        close(ring.band(0.5, Cap::Flat, round).area(), 13.78413712263649);
        // a line of one point
        close(Line(vec![[1.0, 1.0]; 2]).band(2.0, Cap::Round, Join::Round(3)).area(), 12.0);
    }

    #[test]
    fn areas_grow_as_in_shapely() {
        let t = CrossSection::polygon(&[[0.0, 0.0], [0.5, 0.6], [4.0, 0.0]]);
        for (a, d, join, area) in [
            (&t, 0.3, Join::Miter, 4.647791406608292),
            (&t, 0.3, Join::Round(16), 3.981913420722318),
            (&t, 0.3, Join::Round(4), 3.9759603092284332),
            (&plate(), -0.4, Join::Miter, 14.813917124056431),
            (&plate(), -0.4, Join::Round(16), 15.112354492105167),
        ] {
            let got = a.grow(d, join).area();
            assert!((got / area - 1.0).abs() < 1e-4, "{d} {join:?}: {got} is not {area}");
        }
    }

    #[test]
    fn lines_are_cut_at_the_edge() {
        let area = Inside::new(&plate());
        let t = 13.0 / 3.0;
        lines(&zigzag().within(&area), &[&[[0.0, 2.0], [2.5, 2.0]], &[[3.0, 3.0], [3.0, 5.0]], &[[t, 5.0], [5.0, 4.0], [5.0, 0.0]]]);
        lines(
            &zigzag().outside(&area),
            &[&[[-1.0, 2.0], [0.0, 2.0]], &[[2.5, 2.0], [3.0, 2.0], [3.0, 3.0]], &[[3.0, 5.0], [3.0, 7.0], [t, 5.0]], &[[5.0, 0.0], [5.0, -1.0]]],
        );
        // along the edge
        let edge = Line(vec![[1.0, 0.0], [4.0, 0.0], [4.0, -2.0]]);
        lines(&edge.within(&area), &[&[[1.0, 0.0], [4.0, 0.0]]]);
        lines(&edge.outside(&area), &[&[[4.0, 0.0], [4.0, -2.0]]]);
        assert!(zigzag().within(&Inside::new(&CrossSection::empty())).is_empty());
    }

    #[test]
    fn places_along_a_line() {
        let l = zigzag();
        close(l.length(), 17.605551275463988);
        same(&[l.at(6.5), l.at(-1.5), l.at(99.0), l.nearest([4.0, 3.0])], &[[3.0, 4.5], [5.0, 0.5], [5.0, -1.0], [3.0, 3.0]]);
        close(l.along([4.0, 3.0]), 5.0);
        close(l.distance([4.0, 3.0]), 1.0);
        same(&l.piece(3.0, 10.5).0, &[[2.0, 2.0], [3.0, 2.0], [3.0, 7.0], [3.832050294, 5.751924558]]);
    }

    #[test]
    fn points_and_an_area() {
        let (a, area) = (plate(), Inside::new(&plate()));
        assert_eq!([[1.0, 1.0], [3.0, 2.0], [0.0, 2.0], [3.5, 1.0], [7.0, 1.0]].map(|p| area.side(p)), [Side::In, Side::Out, Side::Edge, Side::Edge, Side::Out]);
        for (p, d) in [([8.0, 7.0], 2.8284271247461903), ([3.0, 2.0], 0.447213595499958), ([1.0, 1.0], 0.0)] {
            close(a.distance(p), d);
        }
        same(&[a.centroid(), a.some_point().unwrap()], &[[80.0 / 27.0, 70.0 / 27.0], [1.25, 2.0]]);
        // the strips change nothing
        let wavy: Vec<Point> = (0..400).map(|i| (f64::from(i) * std::f64::consts::TAU / 400.0).sin_cos()).map(|(s, c)| [(5.0 + 30.0 * s * c * c) * c, 5.0 * s]).collect();
        let (wavy, mut n) = (CrossSection::polygon(&wavy), 0);
        let area = Inside::new(&wavy);
        for i in 0..2500 {
            let p = [f64::from(i % 50) * 0.5 - 12.1, f64::from(i / 50) * 0.25 - 6.1];
            assert_eq!(area.has(p), wavy.winding_number(p[0], p[1]) != 0, "{p:?}");
            n += usize::from(area.has(p));
        }
        assert!(n > 300 && n < 2200, "{n}");
    }

    #[test]
    fn parts_turns_and_differences() {
        let two = plate().union(&CrossSection::disc([9.0, 2.0], 1.0, 3));
        let mut parts = two.parts();
        parts.sort_by(|a, b| b.outer.length().total_cmp(&a.outer.length()));
        assert_eq!(parts.iter().map(|p| (p.outer.0.len(), p.holes.len())).collect::<Vec<_>>(), [(5, 1), (13, 0)]);
        assert!(parts.iter().all(|p| p.outer.is_ring()));
        let q = CrossSection::polygon(&[[0.0, 0.0], [4.0, 0.0], [0.0, 2.0]]);
        let corners = |a: &CrossSection| [a.bounds().min(), a.bounds().max()];
        same(&corners(&q.turn(30.0, [1.0, 1.0])), &[[-0.3660254037844387, -0.3660254037844387], [4.098076211353316, 1.6339745962155612]]);
        same(&corners(&q.stretch([-0.5, 2.0], [1.0, 1.0])), &[[-0.5, -1.0], [1.5, 3.0]]);
        close(q.stretch([-0.5, 2.0], [1.0, 1.0]).area(), 4.0);
        close(q.either(&CrossSection::rect(1.0, 0.0, 5.0, 1.0)).area(), 4.0);
        assert!(q.meets(&plate()) && !CrossSection::rect(-1.0, 0.0, 0.0, 2.0).meets(&q));
    }

    #[test]
    fn cells_of_seeds() {
        let seeds = [[1.0, 1.0], [4.0, 1.0], [2.0, 4.0], [5.0, 5.0]];
        let cells = voronoi(&seeds, [0.0, 0.0, 6.0, 6.0]);
        assert!(cells.iter().zip(seeds).all(|(c, s)| Inside::new(c).has(s)));
        let mut areas: Vec<f64> = cells.iter().map(|c| c.area()).collect();
        areas.sort_by(f64::total_cmp);
        areas.iter().zip([6.458333333, 7.747159091, 9.74905303, 12.045454545]).for_each(|(&a, b)| close(a, b));
    }
}
