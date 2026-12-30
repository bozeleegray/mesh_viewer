//! Vent Forge (#1571), 2x2. Pieces: forge, plume.
//!
//! The smith works at the mouth of a hot vent. Three chimneys with a crust of minerals stand behind the hearth; the plume of
//! bubbles and smoke lifts out of the tallest one. A rack with four tridents fills the right side.
use crate::geom::{v, UP, V3};
use crate::kits::fey::Round;
use crate::kits::reef_growth::*;
use crate::kits::underdark::{ball, crystals, filled, polar};
use crate::kits::village::{at, bx, chain, cyl, cyl_y, hull, sphere, union};
use crate::kits::village_props::anvil;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const LIM: f64 = 25.2;
/// Tall chimney: axis, top, and radius and depth of its mouth, in which the plume stands.
const TALL: [f64; 3] = [-3.5, 14.2, 42.0];
const MOUTH: [f64; 2] = [2.7, 5.0];
/// Hearth: axis, top, and radius and depth of its mouth.
const HEARTH: [f64; 3] = [-13.0, -3.4, 11.0];
const FIRE: [f64; 2] = [3.7, 2.6];
/// Block of the anvil: middle and top.
const BLOCK: [f64; 3] = [-0.6, -7.4, 7.6];
/// Rack: x of the bar and its height; posts and tridents along y.
const RACK: [f64; 2] = [22.6, 20.0];
const POSTS: [f64; 3] = [-12.0, 2.2, 16.4];
const TRIDENTS: [f64; 4] = [-8.2, -1.6, 6.0, 12.6];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1571);
    let rng = &mut rng;
    let g = GROUND;
    let mut out = vec![seabed(cfg, [LIM, LIM], &[[9.5, -10.0, 9.0], [-9.0, -12.0, 5.0]], 1571)];
    // chimneys
    let tall = Round { x: TALL[0], y: TALL[1], prof: vec![[1.0, 9.0], [6.0, 7.8], [14.0, 6.5], [28.0, 5.5], [38.0, 5.3], [TALL[2], 5.5]] };
    let left = Round { x: -16.8, y: 13.6, prof: vec![[1.0, 7.0], [6.0, 5.8], [16.0, 4.6], [27.0, 4.0]] };
    let right = Round { x: 9.6, y: 17.6, prof: vec![[1.0, 6.4], [5.0, 5.4], [12.0, 4.4], [19.0, 3.8]] };
    out.push(vent(cfg, &tall, TALL[2], MOUTH, 11, rng));
    out.push(vent(cfg, &left, 27.0, [1.8, 6.0], 21, rng));
    out.push(vent(cfg, &right, 19.0, [1.7, 5.0], 31, rng));
    out.push(bubbles(cfg, v(-16.8, 13.6, 21.6), 13.0, 1.75, rng));
    out.push(bubbles(cfg, v(9.6, 17.6, 14.6), 11.0, 1.65, rng));
    // small pipes and crystals at their feet
    for [x, y, h, r] in [[-9.6, 6.4, 11.0, 1.8], [3.8, 9.0, 9.0, 1.7], [6.6, 11.0, 6.4, 1.5], [-20.6, 6.8, 8.0, 1.7], [15.4, 13.8, 7.4, 1.6], [4.0, 21.6, 12.0, 1.8]] {
        out.push(sponge(cfg, x, y, g, r, h));
        out.push(ball(cfg, x, y, g, 1.7 * r, [1.0, 1.0, 0.7], 18));
    }
    out.push(crystals(cfg, 0.6, 5.6, g, 5, 6.0, rng, 1.1, 2.2, 28.0));
    out.push(crystals(cfg, -22.0, 20.8, g, 5, 7.0, rng, 1.2, 2.2, 28.0));
    out.push(hearth(cfg, rng));
    out.extend(smithy(cfg, rng));
    out.push(rack(cfg));
    out.push(bench(cfg));
    // life at the vent
    for [x, y, r] in [[-22.6, -11.4, 1.8], [16.6, 22.0, 2.1]] {
        out.push(anemone(cfg, x, y, g, r, rng));
    }
    for [x, y] in [[22.4, 21.8], [-23.0, 2.0], [22.6, -21.6], [-3.6, -23.0]] {
        out.push(sea_grass(cfg, x, y, g, rng.uniform(4.5, 6.5), 6, rng));
    }
    let on = |a: f64, z: f64| tall.on(a, z);
    let du = (1.0 / 6.5f64).to_degrees();
    out.push(barnacles(cfg, &on, 40.0, 15.0, du, 6, rng));
    out.push(barnacles(cfg, &on, -30.0, 24.0, du, 5, rng));
    let (p, n) = tall.on(12.0, 20.0);
    out.push(starfish(cfg, p + n * 0.3, n, 2.4, 10.0));
    let forge = &union(&out) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 80.0);
    filled(vec![("forge", forge), ("plume", plume(cfg, rng))])
}

/// The low vent at which the smith works: glowing lumps in its mouth, and a bar of metal that heats up in them.
fn hearth(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x, y, top] = HEARTH;
    let body = Round { x, y, prof: vec![[1.0, 7.6], [5.0, 6.8], [9.5, 6.0], [top, 6.2]] };
    let z = top - FIRE[1];
    let mut out = vec![vent(cfg, &body, top, FIRE, 41, rng)];
    for i in 0..9 {
        let (s, c) = (2.39996 * f64::from(i)).sin_cos();
        let q = 1.0 * f64::from(i).sqrt();
        out.push(ball(cfg, x + q * c, y + q * s, z + 0.3, rng.uniform(0.95, 1.3), [1.0, 1.0, 0.9], 10));
    }
    // the work piece leans on the rim
    let (a, b) = (v(x + 0.6, y - 0.4, z + 0.4), v(x + 7.6, y - 3.0, z + 7.4));
    out.push(chain(&[a, b], &[cfg.pick(0.85, 1.0)], cfg.seg(14)));
    // bubbles that rise along the rear rim
    out.push(bubbles(cfg, v(x - 1.4, y + 2.4, z + 0.8), 12.0, 1.3, rng));
    out.push(bubbles(cfg, v(x + 1.0, y + 2.7, z + 0.6), 8.0, 1.1, rng));
    union(&out)
}

/// Anvil on a head of coral, with the tongs leaning on it.
fn smithy(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let [x, y, top] = BLOCK;
    let g = GROUND;
    let block = Round { x, y, prof: vec![[1.0, 4.6], [4.0, 4.0], [top, 3.9]] };
    let mut out = vec![brain_column(cfg, &block, 1.0, top, 0.45, 51), anvil(cfg, 0.0, 0.0, 0.0).scale(1.35, 1.35, 1.35).translate(x - 0.6, y, top - 0.2)];
    // tongs: two arms crossed at the pivot
    let (a, b) = (v(x + 6.4, y - 3.6, g), v(x + 2.2, y - 1.1, top + 2.6));
    let d = (b - a).unit();
    let side = d.cross(UP).unit();
    let r = cfg.pick(0.6, 0.75);
    let pivot = a.lerp(b, 0.72);
    for k in [-1.0, 1.0] {
        let line: [V3; 4] = [a + side * (1.7 * k), pivot, b - d * 1.6 - side * (1.1 * k), b - side * (0.55 * k)];
        out.push(chain(&line, &[r], cfg.seg(14)));
    }
    out.push(at(&sphere(1.5 * r, cfg.seg(16)), pivot));
    // scraps round the block
    for [dx, dy, l] in [[-4.8, -4.6, 2.6], [1.6, -6.4, 2.2], [-6.8, -1.6, 2.0]] {
        out.push(bx(-0.5 * l, 0.5 * l, -0.7, 0.7, -0.5, cfg.pick(0.6, 0.8)).rotate(0.0, 0.0, rng.uniform(0.0, 180.0)).translate(x + dx, y + dy, g));
    }
    out
}

/// Rack along the right side: a sill, three posts, a bar, and four tridents that lean on the bar. A scallop shield hangs in the middle.
fn rack(cfg: &Cfg) -> Manifold {
    let [x, z] = RACK;
    let g = GROUND;
    let s = cfg.seg(18);
    let [y0, y1] = [POSTS[0] - 1.8, POSTS[2] + 1.8];
    let mut out = vec![hull(&[bx(19.2, 24.8, y0, y1, g - 0.5, g + 0.6), bx(19.6, 24.4, y0 + 0.4, y1 - 0.4, g + 0.6, g + 1.0)])];
    for y in POSTS {
        out.push(chain(&[v(x, y, g), v(x + 0.2, y, 0.5 * z), v(x, y, z + 4.0)], &[1.35, 1.2, 1.1], s));
        out.push(at(&sphere(1.55, s), v(x, y, z + 4.4)));
        // braces under the bar
        for d in [-1.0, 1.0] {
            let q = y + 3.4 * d;
            if q > y0 && q < y1 {
                out.push(chain(&[v(x, y, z - 4.2), v(x, q, z)], &[0.9], s));
            }
        }
    }
    let r = 1.1;
    out.push(cyl_y(x, z, r, POSTS[0], POSTS[2], s));
    let shaft = cfg.pick(0.8, 1.0);
    for (i, y) in TRIDENTS.into_iter().enumerate() {
        let foot = v(20.1, y, g + 1.4);
        // it touches the front of the bar
        let lean = (x - r - shaft + 0.3 - foot[0]) / (z - foot[2]);
        let l = [33.0, 35.0, 34.0, 32.0][i];
        out.push(trident(cfg, foot, foot + v(lean * l, 0.0, l), v(0.0, 1.0, 0.0)));
    }
    out.push(scallop(cfg, v(x - 1.0, POSTS[1], 12.0), v(-1.0, 0.0, 0.0), 2.3, 0.0));
    union(&out)
}

/// Slab with bars of metal, a blade and a helmet made of a shell.
fn bench(cfg: &Cfg) -> Manifold {
    let g = GROUND;
    let (x, y, z) = (-15.6, -19.4, g + 6.6);
    let mut out = Vec::new();
    for d in [-4.4, 4.4] {
        let low = bx(x + d - 1.6, x + d + 1.6, y - 2.2, y + 2.2, g - 0.5, g + 3.4);
        out.push(hull(&[low, bx(x + d - 2.6, x + d + 2.6, y - 3.0, y + 3.0, z - 1.6, z - 1.5)]));
    }
    out.push(hull(&[bx(x - 7.6, x + 7.6, y - 3.4, y + 3.4, z - 1.6, z - 0.4), bx(x - 7.2, x + 7.2, y - 3.0, y + 3.0, z - 0.4, z)]));
    let bar = |a: f64, b: f64, c: f64, turn: f64| {
        hull(&[bx(-1.7, 1.7, -0.8, 0.8, -0.1, 0.1), bx(-1.4, 1.4, -0.5, 0.5, 1.0, 1.1)]).rotate(0.0, 0.0, turn).translate(x + a, y + b, z + c)
    };
    out.extend([bar(-5.2, -1.3, 0.0, 4.0), bar(-5.2, 0.7, 0.0, -3.0), bar(-5.0, -0.3, 1.0, 88.0)]);
    // the blade lies flat
    let t = cfg.pick(0.7, 0.9);
    let blade = hull(&[bx(-2.6, 1.6, -0.75, 0.75, -0.1, 0.3), bx(-2.6, 1.6, -0.15, 0.15, 0.3, t), bx(2.9, 3.0, -0.1, 0.1, -0.1, 0.3)]);
    let grip = chain(&[v(-2.5, 0.0, 0.4), v(-4.4, 0.0, 0.4)], &[0.6], 12);
    let guard = bx(-2.9, -2.3, -1.4, 1.4, -0.1, 1.0);
    out.push(union(&[blade, grip, guard]).rotate(0.0, 0.0, 6.0).translate(x + 1.0, y - 1.9, z));
    // the helmet: a shell with a crest of knobs
    let c = v(x + 4.9, y + 0.6, z);
    out.push(&ball(cfg, c[0], c[1], z, 2.1, [0.9, 1.05, 1.25], 28) ^ &bx(c[0] - 3.0, c[0] + 3.0, c[1] - 3.0, c[1] + 3.0, z - 0.2, z + 4.0));
    out.push(cyl(c[0], c[1], z - 0.1, 2.25, 0.7, cfg.seg(28)));
    for k in 0..5 {
        let a = (30.0 + 30.0 * f64::from(k)).to_radians();
        out.push(at(&sphere(0.65, 14), v(c[0], c[1] - 2.2 * a.cos(), z + 2.55 * a.sin())));
    }
    union(&out)
}

/// Smoke that winds upward out of the tall chimney, with bubbles along it.
fn plume(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x, y, top] = TALL;
    let s = cfg.seg(24);
    let z0 = top - MOUTH[1];
    let r0 = MOUTH[0] - cfg.pick(0.3, 0.4);
    let clear = top + 2.2;
    let mut out = vec![cyl(x, y, z0, r0, clear - z0, s)];
    // two strands of smoke wound round each other, wider toward the top
    let path = |t: f64, k: f64| {
        let a = 200.0 * t + 180.0 * k;
        let [px, py] = polar(x, y, 0.4 + 2.5 * t, a);
        v(px, py, clear - 0.4 + 19.0 * t)
    };
    for k in [0.0, 1.0] {
        let n = 11 - 2 * k as usize;
        let pts: Vec<V3> = (0..n).map(|i| path(i as f64 / 10.0, k)).collect();
        let rs: Vec<f64> = (0..n).map(|i| [1.75, 1.95, 2.2, 2.1, 2.45, 2.5, 2.7, 2.5, 2.8, 2.5, 1.9][i]).collect();
        out.push(chain(&pts, &rs, s));
        // billows on the strand
        for i in 2..n {
            let q = pts[i];
            let away = v(q[0] - x, q[1] - y, 0.0).unit();
            let turn = v(-away[1], away[0], 0.0) * rng.uniform(-0.7, 0.7);
            out.push(at(&sphere(0.62 * rs[i], s), q + (away + turn).unit() * (0.72 * rs[i]) + UP * 0.6));
        }
    }
    // bubbles that keep to the smoke
    let end = path(1.0, 0.0);
    out.push(bubbles(cfg, end + v(0.0, 0.0, 1.4), 5.5, 1.3, rng));
    let end = path(0.8, 1.0);
    out.push(bubbles(cfg, end + v(0.0, 0.0, 2.0), 6.5, 1.2, rng));
    union(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each piece is one body, and none cuts into another.
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        for fdm in [false, true] {
            let built = build(&Cfg { draft: true, fdm, ..Cfg::default() }).unwrap();
            for (name, m) in &built.pieces {
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                assert_eq!(bodies, 1, "{name}, fdm {fdm}: loose parts");
            }
            let pieces: Vec<_> = built.pieces.iter().map(|(name, m)| (*name, m)).collect();
            let shared = crate::check::overlaps(&pieces);
            assert!(shared.is_empty(), "fdm {fdm}: {shared:?}");
        }
    }
}
