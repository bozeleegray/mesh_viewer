//! The buildings on the battle maps, drawn from the horizontal slices of their models (`plans`), so that walls, doors and furniture
//! lie where the printed pieces have them: `dnd-maps/src/modelplan.py` in Rust.
//!
//! One layer of a map shows the building without its roof, cut like a floor plan; another one shows it whole, from above. Scenery
//! without a loose roof looks the same on both. The tables of `Style` hold the colors, and what slices cannot tell: fires, water,
//! foliage, cloth. Lengths on the map are in squares, those in the tables in mm.
use super::flat::{Join, Region};
use super::grid::{Point, Sheet};
use super::palette::{hex, Color, INK};
use super::pdf::{Canvas, Paint};
use super::plans::{Plan, Ring};
use super::style::{edge_wash, fill, glow, soft_shadow, Shadow, SHADOW};
use super::{plans_capital, plans_japan, plans_jungle, planstyles};
use crate::Result;
use manifold_csg::CrossSection;
use std::collections::{BTreeMap, BTreeSet};

const MM: f64 = 25.4;
const WHITE: Color = [1.0; 3];
const FIRE: [Color; 3] = [hex(0xe4622a), hex(0xf9b23c), hex(0xffe58a)];

/// An area of a footprint in mm, from its back left corner: x along the front, y toward the front.
#[derive(Clone, Copy, Debug)]
pub enum Shape {
    Rect(f64, f64, f64, f64),
    /// Center and radius.
    Disc(f64, f64, f64),
    And(&'static Shape, &'static Shape),
    /// The first without the second.
    Minus(&'static Shape, &'static Shape),
    Or(&'static Shape, &'static Shape),
    /// Widened all round, or narrowed.
    Grown(&'static Shape, f64),
}

impl Shape {
    /// The area in squares.
    fn area(self) -> CrossSection {
        match self {
            Shape::Rect(x0, y0, x1, y1) => CrossSection::rect(x0 / MM, y0 / MM, x1 / MM, y1 / MM),
            Shape::Disc(x, y, r) => CrossSection::disc([x / MM, y / MM], r / MM, 12),
            Shape::And(a, b) => a.area().intersection(&b.area()),
            Shape::Minus(a, b) => a.area().difference(&b.area()),
            Shape::Or(a, b) => a.area().union(&b.area()),
            Shape::Grown(a, d) => a.area().grow(d / MM, Join::Round(16)),
        }
    }
}

type Painted = &'static [(Shape, Color)];

/// How a building is drawn. What it leaves open (`None`, an empty list) is taken from its set, the first word of its key.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    /// Base plate.
    pub ground: Option<Color>,
    pub wall: Option<Color>,
    /// Inside the walls. `Some(None)`: no floor is painted.
    pub floor: Option<Option<Color>>,
    pub roof: Option<Color>,
    /// The piece on the base plate, from above. If not given: as the walls.
    pub body: Option<Color>,
    /// Tones of loose pieces.
    pub furn: &'static [Color],
    /// Height of the cut above the floor.
    pub cut: Option<f64>,
    /// Height of the floor, when it is not the ground floor.
    pub level: Option<f64>,
    /// The area of the floor, when the walls are too open to enclose one.
    pub room: Option<Shape>,
    /// Cut scenery that has no loose roof.
    pub cut_open: bool,
    /// Pieces that are off when the plan is to show another storey than the ground floor.
    pub lifted: Option<&'static [&'static str]>,
    /// Pieces taken off for the open plan, if not those of the model's own open view.
    pub lift: Option<&'static [&'static str]>,
    /// Under the furniture, and over it.
    pub water: Painted,
    pub liquid: Painted,
    pub paint: Painted,
    /// What stands on the base plate under a raised floor.
    pub low_paint: Painted,
    /// From above; the number is the height it starts at.
    pub top_paint: &'static [(Shape, Color, f64)],
    /// Color of a piece from above.
    pub top: &'static [(&'static str, Color)],
    /// Boards of a deck that is too thin for the slices; `planks_over`: on top of it.
    pub planks: Painted,
    pub planks_over: bool,
    /// Center and radius.
    pub fire: &'static [[f64; 3]],
    pub lamp: &'static [[f64; 3]],
    /// Color of small loose things on the plate, and how large they are at most (squares of the map).
    pub scatter: Option<Color>,
    pub scatter_max: Option<f64>,
}

/// A style that leaves everything open.
pub const NONE: Style = Style {
    ground: None, wall: None, floor: None, roof: None, body: None, furn: &[], cut: None, level: None, room: None, cut_open: false, lifted: None,
    lift: None, water: &[], liquid: &[], paint: &[], low_paint: &[], top_paint: &[], top: &[], planks: &[], planks_over: false, fire: &[], lamp: &[],
    scatter: None, scatter_max: None,
};

type Table = &'static [(&'static str, Style)];
const TABLES: [(Table, Table); 4] = [
    (planstyles::SETS, planstyles::STYLES), (plans_capital::SETS, plans_capital::STYLES), (plans_japan::SETS, plans_japan::STYLES), (plans_jungle::SETS, plans_jungle::STYLES),
];

fn set_of(key: &str) -> Option<Style> {
    let first = key.split('_').next()?;
    TABLES.iter().flat_map(|t| t.0).find(|(k, _)| *k == first).map(|s| s.1)
}

/// Whether the building is drawn from its model. The mine map draws its entrance from below and does not use the plan.
pub fn has_plan(key: &str) -> bool {
    set_of(key).is_some()
}

/// The style of a building, completed from its set.
pub fn style(key: &str) -> Option<Style> {
    let set = set_of(key)?;
    let Some(&(_, s)) = TABLES.iter().flat_map(|t| t.1).find(|(k, _)| *k == key) else { return Some(set) };
    Some(Style {
        ground: s.ground.or(set.ground),
        wall: s.wall.or(set.wall),
        floor: s.floor.or(set.floor),
        roof: s.roof.or(set.roof),
        body: s.body.or(set.body),
        furn: if s.furn.is_empty() { set.furn } else { s.furn },
        cut: s.cut.or(set.cut),
        scatter: s.scatter.or(set.scatter),
        ..s
    })
}

/// The side of the map that the front of a building faces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Front {
    South,
    North,
    East,
    West,
}

/// Where a building stands on the map: its upper left corner, its size there in squares, and its front.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub at: Point,
    pub size: [f64; 2],
    pub front: Front,
}

impl Place {
    /// How far the plan is turned, and where its back left corner is then.
    fn turn(self) -> (f64, Point) {
        let ([x, y], [w, h]) = (self.at, self.size);
        match self.front {
            Front::South => (0.0, [x, y]),
            Front::North => (180.0, [x + w, y + h]),
            Front::East => (-90.0, [x, y + w]),
            Front::West => (90.0, [x + h, y]),
        }
    }
    /// An area of the plan, on the map.
    fn area(self, g: &CrossSection) -> CrossSection {
        let (deg, [x, y]) = self.turn();
        g.turn(deg, [0.0, 0.0]).translate(x, y)
    }
    /// A point of the plan (mm), on the map.
    fn point(self, x: f64, y: f64) -> Point {
        let (deg, c) = self.turn();
        let (sin, cos) = [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)][(deg / 90.0).rem_euclid(4.0) as usize];
        [c[0] + (x * cos - y * sin) / MM, c[1] + (x * sin + y * cos) / MM]
    }
}

type Levels = Vec<(f64, CrossSection)>;

/// The outlines of a slice as an area: holes lie inside larger outlines.
fn even_odd(rings: &[Ring]) -> CrossSection {
    let mut all: Vec<CrossSection> = rings.iter().map(|r| CrossSection::polygon(&r.iter().map(|q| q.map(|c| f64::from(c) / (10.0 * MM))).collect::<Vec<_>>())).collect();
    all.sort_by(|a, b| b.area().total_cmp(&a.area()));
    all.iter().fold(CrossSection::empty(), |g, q| g.either(q))
}

/// Slices of several pieces as one list, heights rounded to 0.5 mm.
fn merge<'a>(levels: impl Iterator<Item = &'a (f64, CrossSection)>) -> Levels {
    let mut by: BTreeMap<i64, Vec<CrossSection>> = BTreeMap::new();
    for (z, g) in levels {
        by.entry((z * 2.0).round_ties_even() as i64).or_default().push(g.clone());
    }
    by.into_iter().map(|(z, g)| (z as f64 / 2.0, CrossSection::batch_union(&g))).collect()
}

fn mix(a: Color, b: Color, t: f64) -> Color {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

fn areas<'a>(items: impl IntoIterator<Item = &'a (Shape, Color)>) -> Vec<(CrossSection, Color)> {
    items.into_iter().map(|(s, c)| (s.area(), *c)).collect()
}

/// An area painted in a color from a height on.
type Paints = Vec<(CrossSection, Color, f64)>;

/// How `relief` draws a stack of slices. It gets lighter from z0 to z1 by `lift`.
struct Look {
    z: [f64; 2],
    /// Opacity and width of the outlines.
    ink: f64,
    width: f64,
    lift: f64,
    bevel: f64,
    tint: f64,
}

impl Look {
    fn new(z0: f64, z1: f64) -> Look {
        Look { z: [z0, z1], ink: 0.34, width: 0.7, lift: 0.22, bevel: 0.035, tint: 0.12 }
    }
}

/// The page with a building on it.
struct View<'a, 'b> {
    cv: &'a mut Canvas<'b>,
    sheet: &'a Sheet,
    place: Place,
}

impl View<'_, '_> {
    fn fill(&mut self, g: &CrossSection, color: Color, alpha: f64) {
        fill(self.cv, self.sheet, g, color, alpha);
    }

    fn line(&mut self, g: &CrossSection, width: f64, alpha: f64) {
        if g.is_empty() {
            return;
        }
        let sheet = self.sheet;
        self.cv.scope(|cv| {
            cv.stroke_color(INK);
            cv.line_width(width);
            cv.round_joins(true);
            if alpha < 1.0 {
                cv.stroke_alpha(alpha);
            }
            g.to_polygons().iter().for_each(|ring| sheet.path(cv, ring, true));
            cv.draw(Paint::Stroke);
        });
    }

    /// Light on the edges toward the north-west, shade on those away from it.
    fn bevel(&mut self, g: &CrossSection, by: f64, light: f64, shade: f64) {
        self.fill(&g.difference(&g.translate(by, by)), WHITE, light);
        self.fill(&g.difference(&g.translate(-by, -by)), SHADOW, shade);
    }

    /// Stacked slices: lighter with height, lit from the north-west. The outlines of upright faces coincide and add up to a dark line,
    /// those of a slope stay faint.
    fn relief<'c>(&mut self, levels: impl IntoIterator<Item = &'c (f64, CrossSection)>, color: impl Fn(f64) -> Color, look: &Look, paint: &[(CrossSection, Color, f64)]) {
        for (z, g0) in levels {
            if g0.is_empty() {
                continue;
            }
            let t = look.lift * ((z - look.z[0]) / (look.z[1] - look.z[0]).max(1.0)).clamp(0.0, 1.0);
            let g = self.place.area(g0);
            self.fill(&g, mix(mix(color(*z), INK, look.tint), WHITE, t), 1.0);
            for (shape, c, _) in paint.iter().filter(|p| *z >= p.2) {
                let q = self.place.area(&g0.intersection(shape));
                self.fill(&q, mix(mix(*c, INK, 0.12), WHITE, t), 1.0);
            }
            self.bevel(&g, look.bevel, 0.24, 0.3);
            self.line(&g, look.width, look.ink);
        }
    }

    /// Cast shadow of a mass h mm tall, joined to its foot.
    fn shadow(&mut self, g: &CrossSection, h: f64) {
        if g.is_empty() {
            return;
        }
        let d = (h / MM * 0.18).min(0.4);
        let (dx, dy) = (d, d * 1.15);
        let foot = self.place.area(&g.grow(0.02, Join::Round(16)).simplify(0.02));
        let mut sweep = vec![foot.translate(dx, dy)];
        for p in foot.parts() {
            sweep.extend(p.outer.0.windows(2).map(|w| {
                let [a, b] = [w[0], w[1]];
                CrossSection::polygon(&[a, b, [b[0] + dx, b[1] + dy], [a[0] + dx, a[1] + dy]])
            }));
        }
        sweep.push(foot);
        self.soft_shadow(&CrossSection::batch_union(&sweep), [0.0, 0.0], 0.14, 0.42, 5);
    }

    fn soft_shadow(&mut self, g: &CrossSection, by: Point, spread: f64, alpha: f64, steps: u32) {
        soft_shadow(self.cv, self.sheet, g, Shadow { by, spread, alpha, steps, color: SHADOW });
    }

    /// Boards laid across a walkway.
    fn planks(&mut self, items: &[(CrossSection, Color)]) {
        for (q, c) in items {
            let ([x0, y0], [x1, y1]) = (q.bounds().min(), q.bounds().max());
            let (w, h) = (x1 - x0, y1 - y0);
            let n = (w.max(h) / 0.13).round_ties_even().max(1.0) as u32;
            for k in 0..n {
                let (a, e) = ((f64::from(k) + 0.06) / f64::from(n), (f64::from(k) + 0.94) / f64::from(n));
                let b = if h > w { CrossSection::rect(x0, y0 + h * a, x1, y0 + h * e) } else { CrossSection::rect(x0 + w * a, y0, x0 + w * e, y1) };
                let g = self.place.area(&b);
                self.fill(&g, mix(*c, INK, 0.05 + 0.13 * f64::from((k * 7) % 5) / 4.0), 1.0);
                self.fill(&g.difference(&g.translate(0.025, 0.025)), WHITE, 0.25);
                self.line(&g, 0.5, 0.7);
            }
        }
    }

    fn water(&mut self, items: &[(CrossSection, Color)]) {
        for (q, c) in items {
            let g = self.place.area(q);
            self.fill(&g, *c, 1.0);
            edge_wash(self.cv, self.sheet, &g, INK, 0.07, 0.35, 3);
            self.line(&g, 0.6, 0.7);
        }
    }

    fn lights(&mut self, st: &Style) {
        for &[x, y, r] in st.fire {
            let c = self.place.point(x, y);
            glow(self.cv, self.sheet, c, r / MM * 3.4, FIRE[1], 0.32, 5, 1.0);
            for (k, color) in [1.0, 0.68, 0.34].into_iter().zip(FIRE) {
                self.fill(&CrossSection::disc(c, r / MM * k, 8), color, 1.0);
            }
        }
        for &[x, y, r] in st.lamp {
            let c = self.place.point(x, y);
            glow(self.cv, self.sheet, c, r / MM * 4.0, FIRE[2], 0.35, 5, 1.0);
            self.fill(&CrossSection::disc(c, r / MM, 8), FIRE[2], 1.0);
        }
    }
}

/// What `open` and `top` need of a building. The colors that every set has are filled in.
struct Model {
    st: Style,
    floor: f64,
    /// Pieces that are off.
    lifted: BTreeSet<String>,
    parts: Vec<(String, Levels)>,
    scatter: Option<(CrossSection, Color)>,
    ground: Color,
    wall: Color,
    roof: Color,
    body: Color,
    cut: f64,
}

impl Model {
    fn new(key: &str, plan: &Plan) -> Result<Model> {
        let st = style(key).ok_or_else(|| format!("{key}: its set has no plan style"))?;
        let need = |c: Option<Color>, what: &str| c.ok_or_else(|| format!("{key}: no color for the {what}"));
        let parts: Vec<(String, Levels)> = plan.parts.iter().map(|p| (p.name.clone(), p.levels.iter().map(|(z, r)| (*z, even_odd(r))).collect())).collect();
        if let Some(p) = parts.iter().find(|p| p.1.is_empty()) {
            return Err(format!("{key}: no slices of {}", p.0).into());
        }
        let own = |l: &[&str]| l.iter().map(|s| s.to_string()).collect();
        let lifted: BTreeSet<String> = st.lift.or(st.lifted).map_or_else(|| plan.lifted.iter().cloned().collect(), own);
        let wall = need(st.wall, "walls")?;
        let mut m = Model {
            st, floor: plan.floor, lifted, parts, scatter: None, wall,
            ground: need(st.ground, "ground")?, roof: need(st.roof, "roof")?, body: st.body.unwrap_or(wall),
            cut: st.cut.ok_or_else(|| format!("{key}: no height to cut it at"))?,
        };
        if m.st.furn.is_empty() {
            return Err(format!("{key}: no color for the furniture").into());
        }
        m.scatter = st.scatter.and_then(|c| m.loose_things().map(|g| (g, c)));
        Ok(m)
    }

    fn opens(&self) -> bool {
        !self.lifted.is_empty() || self.st.cut_open
    }

    /// Small things on the base plate: lily pads and reeds, toadstools and leaves.
    fn loose_things(&self) -> Option<CrossSection> {
        let (low, most) = (self.floor + 0.3, self.st.scatter_max.unwrap_or(0.034));
        let standing: Vec<CrossSection> = self.parts.iter().filter(|p| !self.lifted.contains(&p.0)).flat_map(|p| &p.1).filter(|l| l.0 > low).map(|l| l.1.clone()).collect();
        let small: Vec<CrossSection> = CrossSection::batch_union(&standing).grow(0.004, Join::Round(16)).decompose().into_iter().filter(|p| p.area() < most).collect();
        (!small.is_empty()).then(|| CrossSection::batch_union(&small).grow(0.01, Join::Round(16)))
    }

    /// Paint of the base plate, from the height z on.
    fn low_paint(&self, z: f64) -> Paints {
        self.scatter.clone().into_iter().chain(areas(self.st.low_paint)).map(|(g, c)| (g, c, z)).collect()
    }
}

/// The building on the map: its ground floor or, with `top`, its roof.
pub fn draw_plan(cv: &mut Canvas, sheet: &Sheet, key: &str, plan: &Plan, place: Place, top: bool) -> Result<()> {
    let m = Model::new(key, plan)?;
    let mut f = View { cv, sheet, place };
    if top || !m.opens() {
        draw_top(&mut f, &m);
    } else {
        draw_open(&mut f, &m);
    }
    // a roof hides the fires
    if !(top && m.opens()) {
        f.lights(&m.st);
    }
    Ok(())
}

/// The area that the walls enclose, and the walls with their gaps for doors and windows closed.
fn inside(wall: &CrossSection, plate: &CrossSection) -> (CrossSection, CrossSection) {
    let hull = wall.hull().area();
    for r in [0.3, 0.42, 0.55, 0.7] {
        let g = wall.grow(r, Join::Miter).grow(-r, Join::Miter);
        let holes: Vec<CrossSection> = g.parts().iter().flat_map(|p| &p.holes).map(|h| CrossSection::polygon(&h.0[..h.0.len() - 1])).collect();
        let room = CrossSection::batch_union(&holes).intersection(plate);
        if room.area() > 0.3 * hull {
            return (room, g);
        }
    }
    (CrossSection::empty(), wall.clone())
}

fn draw_open(f: &mut View, m: &Model) {
    let st = &m.st;
    let fl = st.level.unwrap_or(m.floor);
    let cut = fl + m.cut;
    let lv = merge(m.parts.iter().filter(|p| !m.lifted.contains(&p.0)).flat_map(|p| &p.1));
    let Some(plate) = lv.first().map(|l| l.1.clone()) else { return };
    let low: Vec<_> = lv.iter().filter(|l| l.0 <= fl + 0.3).collect();
    let mid: Vec<_> = lv.iter().filter(|l| fl + 0.3 < l.0 && l.0 <= cut).collect();
    let wall = mid.last().map_or_else(CrossSection::empty, |l| l.1.clone());
    let thick = CrossSection::batch_union(&wall.decompose().into_iter().filter(|p| p.area() > 0.05).collect::<Vec<_>>());
    let (room, line) = inside(&thick, &plate);
    let room = st.room.map_or(room, Shape::area);
    f.shadow(&plate, 2.5);
    f.shadow(&thick, 34.0);
    let gz = m.floor + 0.3;
    let look = Look { ink: 0.4, width: 0.5, lift: 0.05, bevel: 0.02, tint: 0.03, ..Look::new(0.0, fl) };
    f.relief(low.iter().copied(), |z| if z <= gz { m.ground } else { m.body }, &look, &m.low_paint(gz));
    f.planks(&areas(st.planks));
    let water = areas(st.water);
    f.water(&water);
    if let (Some(Some(color)), false) = (st.floor, room.is_empty()) {
        let wet = CrossSection::batch_union(&water.iter().map(|w| w.0.clone()).collect::<Vec<_>>());
        let dry = f.place.area(&room.difference(&wet));
        f.fill(&dry, color, 1.0);
        for (_, g) in &low[low.len().saturating_sub(2)..] {
            let g = f.place.area(&g.intersection(&room));
            f.line(&g, 0.4, 0.5);
        }
        let g = f.place.area(&room);
        edge_wash(f.cv, f.sheet, &g, SHADOW, 0.25, 0.25, 4);
    }
    furniture(f, m, &mid, &thick, &line, [fl, cut]);
    f.water(&areas(st.liquid));
    // walls, solid where the plan cuts them
    let g = f.place.area(&thick);
    f.fill(&g, m.wall, 1.0);
    f.bevel(&g, 0.03, 0.3, 0.35);
    f.line(&g, 1.5, 1.0);
    let g = f.place.area(&plate);
    f.line(&g, 0.8, 0.7);
}

/// Color of a body on the floor; that of a sill is not painted over.
#[derive(Clone, Copy)]
struct Tone {
    color: Color,
    sill: bool,
}

/// Every body that stands on the floor by itself gets a tone of its own; sills and thresholds get that of the wall.
fn furniture(f: &mut View, m: &Model, mid: &[&(f64, CrossSection)], thick: &CrossSection, line: &CrossSection, z: [f64; 2]) {
    let furn = m.st.furn;
    let near = thick.grow(0.02, Join::Round(16));
    let seeds: Vec<CrossSection> = mid.iter().take(3).flat_map(|l| l.1.difference(&near).decompose()).filter(|p| p.area() > 0.002).collect();
    let mut bodies = CrossSection::batch_union(&seeds).grow(0.012, Join::Round(16)).decompose();
    let place = |p: &CrossSection| { let [x, y] = p.centroid(); ((y * 100.0).round_ties_even(), x) };
    bodies.sort_by(|a, b| { let (a, b) = (place(a), place(b)); a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)) });
    let sill = Tone { color: mix(m.wall, WHITE, 0.3), sill: true };
    let band = line.grow(0.03, Join::Round(16));
    let tones: Vec<Tone> = bodies.iter().enumerate()
        .map(|(k, p)| if p.intersection(&band).area() > 0.7 * p.area() { sill } else { Tone { color: furn[k % furn.len()], sill: false } }).collect();
    for p in &bodies {
        let g = f.place.area(p);
        f.soft_shadow(&g, [0.05, 0.06], 0.06, 0.35, 3);
    }
    let paint: Paints = areas(m.st.paint).into_iter().map(|(g, c)| (g, c, 0.0)).collect();
    let look = Look { ink: 0.4, width: 0.6, lift: 0.3, bevel: 0.018, ..Look::new(z[0], z[1]) };
    for (z, g) in mid {
        // pieces of one color are drawn together
        let mut groups: BTreeMap<[u8; 3], (Tone, Vec<CrossSection>)> = BTreeMap::new();
        for p in g.difference(&near).decompose() {
            let Some(q) = p.some_point() else { continue };
            let t = bodies.iter().zip(&tones).find(|(b, _)| b.distance(q) < 0.01).map_or(Tone { color: furn[0], sill: false }, |b| *b.1);
            groups.entry(t.color.map(|c| (c * 255.0) as u8)).or_insert_with(|| (t, Vec::new())).1.push(p);
        }
        for (t, ps) in groups.values() {
            f.relief(&[(*z, CrossSection::batch_union(ps))], |_| t.color, &look, if t.sill { &[] } else { &paint });
        }
    }
}

fn draw_top(f: &mut View, m: &Model) {
    let st = &m.st;
    let fl = m.floor;
    let ends = |lv: &Levels| (lv[0].0, lv[lv.len() - 1].0);
    let plates = merge(m.parts.iter().map(|p| &p.1[0]));
    let Some(plate) = plates.first().map(|l| &l.1) else { return };
    let high: Vec<CrossSection> = m.parts.iter().flat_map(|p| &p.1).filter(|l| l.0 > fl + 10.0).map(|l| l.1.clone()).collect();
    let mass = CrossSection::batch_union(&high);
    f.shadow(plate, 2.5);
    f.shadow(&mass, m.parts.iter().map(|p| ends(&p.1).1).fold(0.0, f64::max));
    let (planks, water, liquid) = (areas(st.planks), areas(st.water), areas(st.liquid));
    let top_paint: Paints = st.top_paint.iter().map(|(s, c, z)| (s.area(), *c, *z)).collect();
    let base_paint: Paints = m.low_paint(fl + 0.4).into_iter().chain(top_paint.iter().cloned()).collect();
    let mut parts: Vec<_> = m.parts.iter().collect();
    parts.sort_by(|a, b| { let (a, b) = (ends(&a.1), ends(&b.1)); a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)) });
    for (name, lv) in parts {
        let base = !m.lifted.contains(name);
        let own = st.top.iter().find(|t| t.0 == name.as_str()).map(|t| t.1);
        let (z0, z1) = ends(lv);
        if !base {
            f.relief(lv, |_| own.unwrap_or(m.roof), &Look::new(z0, z1), &top_paint);
            continue;
        }
        let (flat, rest): (Vec<_>, Vec<_>) = lv.iter().partition(|l| l.0 <= fl + 0.3);
        f.relief(flat, |_| m.ground, &Look { tint: 0.03, ..Look::new(0.0, z1) }, &[]);
        if !st.planks_over {
            f.planks(&planks);
        }
        if !rest.is_empty() {
            f.water(&water);
        }
        f.relief(rest, |_| own.unwrap_or(m.body), &Look::new(0.0, z1), &base_paint);
        f.water(&liquid);
        if st.planks_over {
            f.planks(&planks);
        }
    }
    let g = f.place.area(&mass);
    f.line(&g, 1.2, 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maps::grid::{Paper, PITCH};
    use crate::maps::plans::Part;

    fn close(a: Point, b: Point) {
        assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9, "{a:?} {b:?}");
    }

    /// Both tables exist until the last map is ported: the same keys in the same order, and the same numbers of colors and areas.
    #[test]
    fn tables_have_the_keys_of_python() {
        let sources = [
            include_str!("../../../dnd-maps/src/planstyles.py"), include_str!("../../../dnd-maps/src/plans_capital.py"),
            include_str!("../../../dnd-maps/src/plans_japan.py"), include_str!("../../../dnd-maps/src/plans_jungle.py"),
        ];
        for (source, (_, styles)) in sources.into_iter().zip(TABLES) {
            let table = source.split_once("\nSTYLES = {").unwrap().1;
            let python: Vec<&str> = table.lines().filter_map(|l| l.strip_prefix("    \"")?.split_once("\": dict(")).map(|l| l.0).collect();
            assert_eq!(python, styles.iter().map(|s| s.0).collect::<Vec<_>>());
            assert!(styles.iter().all(|s| has_plan(s.0)));
        }
        assert!(!has_plan("mine_cart"));
    }

    /// A style takes from its set what it does not say itself.
    #[test]
    fn styles_are_completed() {
        let s = style("swamp_sunken_shrine").unwrap();
        assert_eq!((s.ground, s.cut, s.scatter_max), (Some(planstyles::MURK), Some(14.0), Some(0.05)));
        assert_eq!((s.body, s.furn.len()), (Some(hex(0x97a08e)), 5));
        assert_eq!(style("arctic_ice_gate").unwrap().floor, Some(None));
        assert_eq!(style("swamp_pens").unwrap().lift, Some(&[][..]));
        assert!(style("coast_unheard_of").is_some() && style("unheard_of").is_none());
    }

    /// The corners of `Frame.pt` in `infernal.py`; a building of 3 x 2 squares at C5.
    #[test]
    fn plans_turn_with_the_front() {
        let corner = |front, x, y| Place { at: [2.0, 4.0], size: [3.0, 2.0], front }.point(x * MM, y * MM);
        for (front, want) in [(Front::South, [2.5, 4.25]), (Front::North, [4.5, 5.75]), (Front::East, [2.25, 6.5]), (Front::West, [3.75, 4.5])] {
            close(corner(front, 0.5, 0.25), want);
            let p = Place { at: [2.0, 4.0], size: [3.0, 2.0], front };
            close(p.area(&CrossSection::rect(0.4, 0.15, 0.6, 0.35)).centroid(), want);
        }
    }

    fn square(x0: i32, y0: i32, x1: i32, y1: i32) -> Ring {
        vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
    }

    /// A hut of two squares with walls, a door, a chest in it and a loose roof.
    fn hut() -> Plan {
        let walls = || vec![vec![[40, 40], [200, 40], [200, 30], [300, 30], [300, 40], [468, 40], [468, 468], [290, 468], [290, 440], [440, 440], [440, 68], [68, 68], [68, 440], [218, 440], [218, 468], [40, 468]]];
        let plate = || vec![square(0, 0, 508, 508)];
        let mut base = vec![(0.6, plate()), (1.8, plate())];
        for i in 0..18 {
            let mut g = walls();
            if i < 6 {
                g.push(square(200, 200, 260, 240));
            }
            base.push((3.3 + f64::from(i), g));
        }
        let roof = (0..8).map(|i| (21.5 + f64::from(i), vec![square(20 + 20 * i, 20, 488 - 20 * i, 488)])).collect();
        let part = |name: &str, levels| Part { name: name.into(), levels };
        Plan { size: [2, 2], floor: 2.0, lifted: vec!["roof".into()], parts: vec![part("base", base), part("roof", roof)] }
    }

    #[test]
    fn walls_enclose_the_room() {
        let m = Model::new("coast_chandlery", &hut()).unwrap();
        let lv = merge(m.parts[0].1.iter());
        assert_eq!(lv[0].0, 0.5);
        let (room, _) = inside(&lv[lv.len() - 1].1, &lv[0].1);
        let want = (37.2 / MM) * (37.2 / MM);
        assert!((room.area() - want).abs() < 0.05, "{} {want}", room.area());
        // holes stay open
        assert!((even_odd(&[square(0, 0, 254, 254), square(50, 50, 100, 100)]).area() - (1.0 - 2500.0 / 64516.0)).abs() < 1e-9);
    }

    fn page(key: &str, top: bool) -> Vec<(String, Vec<f64>)> {
        let (sheet, mut cv) = (Sheet::new(Paper::ArchE), Canvas::new());
        draw_plan(&mut cv, &sheet, key, &hut(), Place { at: [4.0, 4.0], size: [2.0, 2.0], front: Front::East }, top).unwrap();
        cv.commands()
    }

    /// The colors that areas are filled with, in order.
    fn colors(key: &str, top: bool) -> Vec<Color> {
        let c = page(key, top);
        assert_eq!(c.iter().filter(|c| c.0 == "q").count(), c.iter().filter(|c| c.0 == "Q").count());
        for (_, p) in c.iter().filter(|c| c.0 == "m") {
            let [x, y] = [(p[0] - 72.0) / PITCH, 34.0 - (p[1] - 72.0) / PITCH];
            assert!(x > 3.0 && x < 7.0 && y > 3.0 && y < 7.0, "{x} {y}");
        }
        c.into_iter().filter(|c| c.0 == "rg").map(|c| [c.1[0], c.1[1], c.1[2]]).collect()
    }

    #[test]
    fn fires_are_seen_without_the_roof() {
        let has = |list: &[Color], c: Color| list.iter().any(|d| (0..3).all(|i| (c[i] - d[i]).abs() < 2e-3));
        let (open, top) = (colors("coast_cottage", false), colors("coast_cottage", true));
        assert!(has(&open, FIRE[0]) && !has(&top, FIRE[0]));
        // the floor of the open plan, its walls, and the chest in the first tone
        assert!(has(&open, planstyles::STONE_LT) && has(&open, planstyles::PLASTER));
        let tone = mix(planstyles::WOODS[0], INK, 0.12);
        assert!(open.iter().any(|d| (0..3).all(|i| (mix(tone, WHITE, 0.3 * 1.5 / 14.0)[i] - d[i]).abs() < 0.02)), "{open:?}");
        // the roof
        let roof = mix(mix(planstyles::SLATE, INK, 0.12), WHITE, 0.22);
        assert!(has(&top, roof) && !has(&open, roof));
    }

    /// `modelplan.py` sets this many colors for the hut, open and from above; on 2027-01-01 they were the same colors in the same order.
    #[test]
    fn as_many_colors_as_python() {
        let python = [
            ("coast_cottage", 48, 115), ("swamp_boardwalk", 113, 184), ("desert_dye_pits", 80, 211), ("jp_lantern_garden", 50, 163),
            ("jungle_sun_altar", 44, 135), ("capital_library", 47, 118),
        ];
        for (key, open, top) in python {
            let count = |top| page(key, top).iter().filter(|c| c.0.eq_ignore_ascii_case("rg")).count();
            assert_eq!((count(false), count(true)), (open, top), "{key}");
        }
    }

    #[test]
    fn a_set_is_needed() {
        let (sheet, mut cv) = (Sheet::new(Paper::ArchE), Canvas::new());
        let place = Place { at: [0.0, 0.0], size: [2.0, 2.0], front: Front::South };
        assert!(draw_plan(&mut cv, &sheet, "unheard_of", &hut(), place, false).is_err());
    }
}
