//! Japan-Inspired Village (#230): Arched Bridge (#244, `jp_arched_bridge`, 3x1).
//!
//! A high arched timber footbridge over a stream: the plank deck rises 9 mm over a 58 mm span with raised cleats
//! across it for footing, carried on two curved stringers and two timber pile bents standing in the water.
//! Railings on both sides, dressed-stone abutments at both ends. One piece. Original design; not a copy of a
//! specific bridge.
//! Detail pass (#23): stone steps climb between cheek walls at both ends (the deck used to end in a blank 5 mm
//! wall); three-rail balustrades with onion-bulb caps on ringed sleeves, iron post shoes and handrail sleeves;
//! joist ends, strapped stringers and battered, cross-braced piles with wedged ties under lidded cap beams; the
//! stream is one flowing surface that heaps up against the piles, with a heron on a boulder, koi, lily pads,
//! water iris and rocks.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::human::Pchip;
use crate::kits::japan::pits;
use crate::kits::village::{
    arange, at, bx, cone, cyl, diff, hull, hull_points, minmax, prism_on, relief_slab, revolve, rod, section, sphere, union,
};
use crate::kits::village_masonry::ashlar_texture;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// plate half extents
const HX: f64 = 37.8;
/// plate half extents
const HY: f64 = 12.4;
/// abutment inner faces / water edge
const XW: f64 = 26.0;
/// deck end |x|: the stone steps climb from the plate edge to here
const XD: f64 = 33.4;
/// half width of the steps between the cheek walls
const YS: f64 = 7.4;
/// deck thickness
const TD: f64 = 1.6;
/// deck half width
const DW: f64 = 8.4;
/// deck springing |x|
const XE: f64 = 29.0;
/// deck rise (#553: 10 mm on a circular arc gave 38-degree ends)
const H: f64 = 9.0;
/// (a, b, e) -> (a, -e, b): XZ profile extruded along Y
const XZ: M3 = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]);
/// pile bents |x|
const XB: f64 = 12.5;
/// end posts |x|, on the cheek walls beside the steps
const XP: f64 = 35.6;
/// railing line |y|
const RY: f64 = 9.4;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(244);
    Ok(Built {
        pieces: vec![(
            "bridge",
            union(&[
                base(cfg, &mut rng),
                abutments(cfg, &mut rng),
                under(cfg),
                deck(cfg),
                railings(cfg),
                stream_life(cfg, &mut rng),
            ]),
        )],
        info: Vec::new(),
    })
}

fn za(cfg: &Cfg) -> f64 {
    cfg.pick(1.8, 2.2)
}

fn zw(cfg: &Cfg) -> f64 {
    za(cfg) - 1.0
}

/// The stream's surface: one height field of long swells running with the current (+Y), a bow wave heaped against the
/// upstream side of each pile and a pair of wake crests spreading downstream (the old water was loose strokes).
fn current(cfg: &Cfg) -> Manifold {
    let zw = zw(cfg);
    let (nx, ny) = if cfg.draft { (53, 25) } else { (105, 50) };
    let xs: Vec<f64> = linspace(-XW - 2.5, XW + 2.5, nx).collect();
    let ys: Vec<f64> = linspace(-HY, HY, ny).collect();
    let amp = cfg.pick(0.24, 0.3);
    let k = cfg.pick(1.0, 0.72);
    relief_slab(&xs, &ys, zw - 0.3, |x, y| {
        let mut f = amp * (k * (1.55 * x + 1.1 * (0.42 * y + 0.13 * x).sin() + 0.5 * (0.9 * y - 0.31 * x).sin())).sin();
        f *= 0.65 + 0.35 * (0.33 * y + 0.21 * x + 1.0).sin();
        for xb in [-XB, XB] {
            for yb in [-DW - 0.5, DW + 0.5] {
                let (dx, dy) = (x - xb, y - yb);
                let q = dx.hypot(dy);
                let calm = ((q - 2.0) / 3.0).clamp(0.0, 1.0);
                let crest = |a: f64| (-a * a).exp();
                let wake = if dy > 0.0 { crest((dx.abs() - 1.9 - 0.42 * dy) / 0.6) * (-dy / 7.0).exp() } else { 0.0 };
                let bow = crest((q - 2.7) / 0.55) * (-dy / 2.2 + 0.35).clamp(0.0, 1.0);
                f = f * calm + 0.5 * wake + 0.6 * bow;
            }
        }
        zw + 0.3 + f
    })
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (za_, zw_) = (za(cfg), zw(cfg));
    let plate = bx(-HX, HX, -HY, HY, 0.0, za_);
    let plate = &plate - &pits(cfg, -HX, HX, -HY, HY, za_, rng, 0.18);
    // stream bed: wavy banks, recessed water with flow ripples
    let n = 40;
    let ys = linspace(-HY - 1.0, HY + 1.0, n).collect::<Vec<_>>();
    let bank = ys
        .iter()
        .copied()
        .map(|y| [XW - 0.6 + 1.2 * (1.7 * y / HY + 0.5).sin() + 0.8 * (3.1 * y / HY).sin(), y])
        .collect::<Vec<_>>();
    let poly = [
        bank.iter().copied().map(|[x, y]| [x, y]).collect::<Vec<_>>(),
        ys.iter()
            .rev()
            .cloned()
            .map(|y| [-(XW - 0.6 + 1.0 * (1.3 * y / HY + 2.0).sin() + 0.7 * (2.6 * y / HY + 1.0).sin()), y])
            .collect::<Vec<_>>(),
    ]
    .concat();
    let water_cut = Manifold::extrude(&section(&poly), 5.0).translate(0.0, 0.0, zw_);
    let plate = &plate - &water_cut;
    let clip = &Manifold::extrude(&section(&poly), 12.0).translate(0.0, 0.0, zw_ - 0.5) ^ &bx(-HX, HX, -HY, HY, 0.0, 20.0);
    union(&[plate, &current(cfg) ^ &clip])
}

fn za_top(cfg: &Cfg) -> f64 {
    // abutment top
    za(cfg) + 3.6
}

/// Face-local chips knocked off block arrises: small spheres centerd just outside the face.
fn spalls(l: f64, z0: f64, z1: f64, rng: &mut Rng, n: i64) -> Vec<Manifold> {
    let mut out: Vec<Manifold> = Vec::new();
    for _ in 0..n {
        let u = rng.uniform(-l / 2.0 + 1.0, l / 2.0 - 1.0);
        let z = rng.uniform(z0 + 0.6, z1 - 0.4);
        let r = rng.uniform(0.35, 0.55);
        out.push(sphere(r, 10).translate(u, -0.55 - r * 0.35, z));
    }
    out
}

/// Face-local damp lichen: clusters of flattened domes along the lowest course above the water.
fn lichen(cfg: &Cfg, l: f64, z0: f64, rng: &mut Rng, n: i64) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    let dr = cfg.pick(0.45, 0.7);
    for _ in 0..n {
        let u0 = rng.uniform(-l / 2.0 + 1.5, l / 2.0 - 1.5);
        let zc = z0 + rng.uniform(0.5, 1.6);
        for _ in 0..rng.integers(3, 6) {
            let r = dr * rng.uniform(0.8, 1.3);
            out.push(sphere(r, 10).scale(1.2, 0.6, 1.0).translate(
                u0 + rng.uniform(-1.2, 1.2),
                -0.15,
                zc + rng.uniform(-0.5, 0.5),
            ));
        }
    }
    union(&out)
}

fn ball(cfg: &Cfg, x: f64, y: f64, z: f64, a: f64, b: Option<f64>, c: Option<f64>, seg: usize) -> Manifold {
    sphere(1.0, cfg.seg(seg)).scale(a, b.unwrap_or(a), c.unwrap_or(a)).translate(x, y, z)
}

fn abutments(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let za_ = za(cfg);
    let zt = za_top(cfg);
    let mut parts: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let [x0, x1] = minmax(s * XW, s * (HX - 0.4));
        let ab = bx(x0, x1, -HY + 0.6, HY - 0.6, za_ - 0.6, zt);
        let l = HX - 0.4 - XW;
        // #553: quoins at both ends of the stream face; chipped arrises and lichen below
        let tex_in = ashlar_texture(
            cfg,
            2.0 * (HY - 0.6),
            za_ - 0.6,
            zt,
            rng,
            0,
            true,
            false,
            Some(cfg.choose([1.75, 1.8], [2.1, 2.2])),
            [3.5, 5.5],
        );
        let mut tex_in = if !cfg.fdm { diff(&tex_in, &spalls(2.0 * (HY - 0.6), za_ - 0.6, zt, rng, 9)) } else { tex_in };
        // FDM: lichen is sub-line relief
        if !cfg.fdm {
            tex_in = union(&[tex_in, lichen(cfg, 2.0 * (HY - 0.6), za_ - 0.4, rng, 7)]);
        }
        // inner face (toward the stream): the face-local front faces -Y, rotate so it faces -s*X
        let tex_in = tex_in.rotate(0.0, 0.0, if s < 0.0 { 90.0 } else { -90.0 }).translate(s * XW, 0.0, 0.0);
        let mut tex_side: Vec<Manifold> = Vec::new();
        for sy in [-1.0, 1.0] {
            let t = ashlar_texture(
                cfg,
                l,
                za_ - 0.6,
                zt,
                rng,
                0,
                false,
                false,
                Some(cfg.choose([1.75, 1.8], [2.1, 2.2])),
                [6.0, 8.5],
            );
            let t = if sy < 0.0 {
                t.translate(s * (XW + l / 2.0), -HY + 0.6, 0.0)
            } else {
                t.rotate(0.0, 0.0, 180.0).translate(s * (XW + l / 2.0), HY - 0.6, 0.0)
            };
            tex_side.push(t);
        }
        let coping = bx(
            x0 - (if s > 0.0 { 0.5 } else { 0.0 }),
            x1 + (if s < 0.0 { 0.5 } else { 0.0 }),
            -HY + 0.3,
            HY - 0.3,
            zt - 0.6,
            zt + 0.4,
        );
        // the end toward the road: coursed like the sides, with a flight of stone steps up between two cheek walls
        let t = ashlar_texture(
            cfg,
            2.0 * (HY - 0.6),
            za_ - 0.6,
            zt,
            rng,
            0,
            true,
            false,
            Some(cfg.choose([1.75, 1.8], [2.1, 2.2])),
            [6.0, 8.5],
        );
        tex_side.push(t.rotate(0.0, 0.0, if s > 0.0 { 90.0 } else { -90.0 }).translate(s * (HX - 0.4), 0.0, 0.0));
        let well = bx(minmax(s * XD, s * (HX + 2.0))[0], minmax(s * XD, s * (HX + 2.0))[1], -YS, YS, za_, zt + 9.0);
        let body = diff(&union(&[vec![ab, tex_in, coping], tex_side].concat()), &[well]);
        let rise = (zt + TD - za_) / 3.0;
        let tr = (HX - 0.4 - XD) / 2.0;
        let mut steps: Vec<Manifold> = Vec::new();
        for k in [1.0, 2.0] {
            let xo = XD + tr * (3.0 - k);
            let [a, b] = minmax(s * (XD - 0.2), s * xo);
            steps.push(bx(a, b, -YS - 0.2, YS + 0.2, za_ - 0.3, za_ + k * rise));
            // worn hollow in the middle of each tread
            let last = steps.len() - 1;
            steps[last] = &steps[last]
                - &ball(cfg, s * (xo - 0.2), rng.uniform(-1.0, 1.0), za_ + k * rise + 1.0, 1.6, Some(4.6), Some(1.3), 32);
        }
        // deck sill: a stone beam under the last plank
        let [a, b] = minmax(s * (XD - 1.8), s * (XD + 0.02));
        steps.push(bx(a, b, -DW, DW, zt - 0.2, zt + TD - 0.3));
        parts.push(body);
        parts.extend(steps);
    }
    union(&parts)
}

/// Deck-top height along X. Detail pass #553: a half-cosine profile, z = za + H cos(pi x / 2 XE),
/// instead of a circular arc. Its steepest pitch (at the ends) is atan(pi H / 2 XE) = 26 degrees for
/// the 9 mm rise over the 58 mm span; the circular arc with a 10 mm rise reached 38 degrees.
fn arc(cfg: &Cfg) -> impl Fn(f64) -> f64 {
    // deck top at the springing
    let za = za_top(cfg) + TD;
    move |x: f64| if x.abs() <= XE { za + H * (PI * x / (2.0 * XE)).cos() } else { za }
}

fn xz(poly: &[[f64; 2]], y0: f64, y1: f64) -> Manifold {
    prism_on(poly, -y1, -y0, XZ, V3::splat(0.0))
}

/// Slope of the deck at x, degrees (positive uphill along +X).
fn pitch(cfg: &Cfg, x: f64) -> f64 {
    let z = arc(cfg);
    (z(x + 0.01) - z(x - 0.01)).atan2(0.02).to_degrees()
}

/// Box in deck-local coordinates (origin on the deck top at x, Z square to the deck).
fn tilted(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64, x: f64) -> Manifold {
    let z = arc(cfg);
    bx(x0, x1, y0, y1, z0, z1).rotate(0.0, -pitch(cfg, x), 0.0).translate(x, 0.0, z(x))
}

fn under(cfg: &Cfg) -> Manifold {
    let z = arc(cfg);
    let zw_ = zw(cfg);
    let mut parts: Vec<Manifold> = Vec::new();
    let sd = 2.4;
    let xs = linspace(-XE, XE, 61).collect::<Vec<_>>();
    for y in [-DW + 1.0, DW - 1.0] {
        let top = xs.iter().copied().map(|x| [x, z(x) - TD + 0.05]).collect::<Vec<_>>();
        let bot = xs.iter().rev().cloned().map(|x| [x, z(x) - TD - sd]).collect::<Vec<_>>();
        parts.push(xz(&[top, bot].concat(), y - 0.8, y + 0.8));
    }
    // joists under the planks: a row of squared beam ends along both edges of the deck
    let [jw, jh] = cfg.choose([0.55, 1.3], [0.65, 1.4]);
    for x in arange(-25.2, 25.3, cfg.pick(3.6, 7.2)) {
        parts.push(tilted(cfg, -jw, jw, -DW - 0.75, DW + 0.75, -TD - jh, -TD + 0.2, x));
    }
    // iron straps round the stringers, each with a bolt head
    let sp = cfg.pick(0.3, 0.45);
    for x in [-19.8, -5.4, 5.4, 19.8] {
        for s in [-1.0, 1.0] {
            let [y0, y1] = minmax(s * (DW - 0.5), s * (DW - 0.2 + sp));
            parts.push(tilted(cfg, -0.75, 0.75, y0, y1, -TD - sd - 0.05, -TD + 0.1, x));
            if !cfg.fdm {
                parts.push(
                    ball(cfg, 0.0, s * (DW - 0.2 + sp), -TD - sd * 0.5, 0.42, Some(0.3), Some(0.42), 16)
                        .rotate(0.0, -pitch(cfg, x), 0.0)
                        .translate(x, 0.0, z(x)),
                );
            }
        }
    }
    // two pile bents in the water: battered posts, a capped cap beam, wedged tie and crossed braces
    let pr = cfg.pick(1.05, 1.15);
    let (yt, yb) = (DW - 1.0, DW + 0.5);
    for xb in [-XB, XB] {
        let zt = z(xb) - TD - sd + 0.3;
        let zc = zt - 1.9;
        let at_ = |q: f64| yb + (yt - yb) * (q - zw_) / (zt - zw_);
        for s in [-1.0, 1.0] {
            parts.push(rod(v(xb, s * yb, zw_ - 0.3), v(xb, s * yt, zt), pr, 20));
            // stone pad
            parts.push(cone(xb, s * yb, zw_ - 0.2, pr + 1.0, pr + 0.8, 0.8, 20));
            // iron shoe
            parts.push(cyl(xb, s * at_(zw_ + 1.6), zw_ + 0.55, pr + sp, 1.5, 20));
            let zq = zw_ + 4.3;
            // wedge
            parts.push(bx(xb - pr - 0.55, xb + pr + 0.55, s * at_(zq) - 0.5, s * at_(zq) + 0.5, zq - 0.5, zq + 0.5));
            // weather board on the cap beam's end, under a little sloping lid
            let ye = s * (DW + 1.3);
            let [y0, y1] = minmax(ye - s * 0.9, ye);
            parts.push(bx(xb - 1.5, xb + 1.5, y0, y1, zc - 0.3, zt + 0.3));
            let [o, v_] = cfg.choose([0.4, 0.25], [0.15, 0.1]);
            parts.push(hull(&[
                bx(xb - 1.5, xb + 1.5, y0, y1, zt + 0.2, zt + 0.3),
                bx(xb - 1.5 - o, xb + 1.5 + o, y0 - v_, y1 + v_, zt + 0.6, zt + 1.1),
                bx(xb - 0.5, xb + 0.5, y0 - v_, y1 + v_, zt + 1.5, zt + 1.9),
            ]));
        }
        // cap beam
        parts.push(bx(xb - 1.1, xb + 1.1, -DW - 0.8, DW + 0.8, zc, zt + 0.1));
        let rb = cfg.r_haft(0.55);
        for s in [-1.0, 1.0] {
            parts.push(rod(v(xb, -s * at_(zw_ + 2.0), zw_ + 2.0), v(xb, s * at_(zc), zc + 0.2), rb, 12));
        }
        let yq = at_(zw_ + 4.3) + pr + 0.7;
        // tie, through the piles
        parts.push(bx(xb - 0.7, xb + 0.7, -yq, yq, zw_ + 3.7, zw_ + 3.7 + cfg.fdm_min(1.2, 1.3)));
    }
    union(&parts)
}

fn deck(cfg: &Cfg) -> Manifold {
    let z = arc(cfg);
    let xs = linspace(-XD, XD, 81).collect::<Vec<_>>();
    let xs = {
        let mut xs = [xs, linspace(-XE, XE, 61).collect()].concat();
        xs.sort_by(f64::total_cmp);
        xs.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        xs
    };
    let top = xs.iter().copied().map(|x| [x, z(x)]).collect::<Vec<_>>();
    let bot = xs.iter().rev().cloned().map(|x| [x, z(x) - TD]).collect::<Vec<_>>();
    let deck = xz(&[top, bot].concat(), -DW, DW);
    // plank joints across the deck and raised cleats on the slopes
    let g = cfg.pick(0.3, 0.5);
    let (mut cuts, mut cleats) = (Vec::new(), Vec::new());
    // #553: 0.5 mm resin cleats were shallow
    let [cw, ch] = cfg.choose([0.9, 0.8], [1.2, 1.0]);
    for x in arange(-XD + 2.0, XD - 1.0, 2.4) {
        let a = (z(x + 0.01) - z(x - 0.01)).atan2(0.02);
        let nz = z(x);
        let j = bx(-g / 2.0, g / 2.0, -DW - 1.0, DW + 1.0, -0.4, 0.4).rotate(0.0, -a.to_degrees(), 0.0).translate(x, 0.0, nz);
        cuts.push(j);
    }
    let deck = diff(&deck, &cuts);
    for x in arange(-XE + 1.0, XE - 1.0, cfg.pick(2.4, 4.8)) {
        // crown (under 10 degrees) left smooth
        if (x + 1.2).abs() < 5.0 {
            continue;
        }
        let a = (z(x + 0.01) - z(x - 0.01)).atan2(0.02);
        let c = bx(-cw / 2.0, cw / 2.0, -DW + 0.8, DW - 0.8, -0.2, ch).rotate(0.0, -a.to_degrees(), 0.0).translate(
            x + 1.2,
            0.0,
            z(x + 1.2),
        );
        cleats.push(c);
    }
    union(&[vec![deck], cleats].concat())
}

/// Bronze giboshi post cap: a sleeve over the post head with two rings, a waist and an onion bulb drawn to a blunt tip.
fn cap(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    let s = cfg.seg(28);
    let q = r * 0.92;
    let tip = cfg.pick(0.22, 0.42);
    let prof = vec![
        [0.0, -r * 1.7],
        [q, -r * 1.7],
        [q, -r * 1.25],
        [q * 0.93, -r * 1.2],
        [q * 0.93, -r * 0.4],
        [q * 1.12, -r * 0.2],
        [q * 1.12, 0.05],
        [q * 0.72, r * 0.3],
        [q * 0.72, r * 0.42],
        [r * 0.98, r * 0.8],
        [r * 1.08, r * 1.15],
        [r * 1.0, r * 1.5],
        [r * 0.72, r * 1.9],
        [tip + r * 0.12, r * 2.3],
        [tip, r * 2.75],
        [0.0, r * 2.85],
    ];
    revolve(&section(&prof.iter().copied().map(|[a, b]| [a, b]).collect::<Vec<_>>()), s).translate(x, y, z)
}

fn railings(cfg: &Cfg) -> Manifold {
    let z = arc(cfg);
    let pw = cfg.pick(1.4, 1.6);
    let ph = 5.6;
    let rr = cfg.pick(0.62, 0.75);
    let xs = linspace(-XE + 1.0, XE - 1.0, 9).collect::<Vec<_>>();
    let allx = [vec![-XP], xs, vec![XP]].concat();
    let zr = |x: f64| z(x.max(-XD).min(XD));
    let mut parts: Vec<Manifold> = Vec::new();
    let sp = cfg.pick(0.28, 0.4);
    for y in [-RY, RY] {
        for (i, x) in allx.iter().copied().enumerate() {
            let w = pw / 2.0 + (if i == 0 || i == allx.len() - 1 { 0.35 } else { 0.0 });
            let (zb, top) = (zr(x) - TD - 0.4, zr(x) + ph);
            parts.push(bx(x - w, x + w, y - w, y + w, zb, top));
            parts.push(cap(
                cfg,
                x,
                y,
                top + (if i == 0 || i == allx.len() - 1 { 0.6 } else { 0.3 }),
                if i == 0 || i == allx.len() - 1 { 1.45 } else { 1.05 },
            ));
            // iron shoe at the post's foot
            parts.push(bx(
                x - w - sp,
                x + w + sp,
                y - w - sp,
                y + w + sp,
                zb,
                zr(x) + (if i == 0 || i == allx.len() - 1 { 1.0 } else { -0.1 }),
            ));
        }
        // rails: a square ground beam on the deck edge, a flat middle rail and a round handrail
        let n = 49;
        let px = linspace(-XP, XP, n).collect::<Vec<_>>();
        let up = px.iter().copied().map(|x| [x, zr(x) + 2.2 + cfg.pick(0.9, 1.1)]).collect::<Vec<_>>();
        let dn = px.iter().rev().cloned().map(|x| [x, zr(x) + 2.2]).collect::<Vec<_>>();
        parts.push(xz(&[up, dn].concat(), y - cfg.pick(0.45, 0.6), y + cfg.pick(0.45, 0.6)));
        let up = px.iter().copied().map(|x| [x, zr(x) + 0.55]).collect::<Vec<_>>();
        let dn = px.iter().rev().cloned().map(|x| [x, zr(x) - 0.6]).collect::<Vec<_>>();
        parts.push(xz(&[up, dn].concat(), y - 0.6, y + 0.6));
        let pts = px.iter().copied().map(|x| v(x, y, zr(x) + ph - 1.0)).collect::<Vec<_>>();
        for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
            parts.push(rod(a, b, rr, 14));
        }
        for p in pts[1..pts.len() - 1].iter().copied() {
            parts.push(at(&sphere(rr, 14), p));
        }
        // bronze sleeves where two lengths of handrail meet, half way between posts
        for (a, b) in allx[2..allx.len() - 3].iter().step_by(2).copied().zip(allx[3..allx.len() - 2].iter().step_by(2).copied()) {
            let x = (a + b) / 2.0;
            let d = v(1.0, 0.0, pitch(cfg, x).to_radians().tan()) * 0.8;
            let c = v(x, y, zr(x) + ph - 1.0);
            parts.push(rod(c - d, c + d, rr + sp, 16));
        }
        // short struts from the ground beam to the middle rail, one to each bay
        for (a, b) in allx.windows(2).map(|w| (w[0], w[1])) {
            let x = (a + b) / 2.0;
            let sy = cfg.fdm_min(0.45, 0.5);
            parts.push(bx(x - cfg.pick(0.4, 0.55), x + cfg.pick(0.4, 0.55), y - sy, y + sy, zr(x) + 0.2, zr(x) + 2.6));
        }
    }
    // outriggers joining each post foot to the deck edge
    for x in allx[1..allx.len() - 1].iter().copied() {
        for [y0, y1] in [[-RY, -DW + 0.1], [DW - 0.1, RY]] {
            parts.push(bx(x - pw / 2.0, x + pw / 2.0, y0, y1, z(x) - TD - 0.4, z(x) - 0.2));
        }
    }
    // the ground beam sits on the deck edge: close the slot between it and the planks
    let top = linspace(-XD, XD, 61).map(|x| [x, z(x) - 0.25]).collect::<Vec<_>>();
    let bot = top.iter().rev().cloned().map(|[x, q]| [x, q - TD + 0.45]).collect::<Vec<_>>();
    parts.extend([xz(&[top.clone(), bot.clone()].concat(), -RY - 0.2, -DW + 0.1), xz(&[top, bot].concat(), DW - 0.1, RY + 0.2)]);
    union(&parts)
}

/// Water-worn boulder: a hull of jittered points, flat enough to print without support.
fn rock(cfg: &Cfg, x: f64, y: f64, r: f64, rng: &mut Rng, h: f64) -> Manifold {
    let p = (0..26).map(|_| v(rng.normal(0.0, 1.0), rng.normal(0.0, 1.0), rng.normal(0.0, 1.0))).collect::<Vec<_>>();
    let p = p.iter().copied().map(|q| q / q.len() * rng.uniform(0.88, 1.08)).collect::<Vec<_>>();
    hull_points(&p).scale(r, r * rng.uniform(0.75, 1.0), r * h).rotate(0.0, 0.0, rng.uniform(0.0, 180.0)).translate(
        x,
        y,
        zw(cfg) + 0.1,
    )
}

/// Clump of water iris: sword leaves fanning out of a tussock, two of the stems in flower.
fn iris(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng, n: i64) -> Manifold {
    let zw_ = zw(cfg);
    let mut out = vec![ball(cfg, x, y, zw_ + 0.1, 1.5, Some(1.4), Some(0.9), 16)];
    let t = cfg.pick(0.34, 0.5);
    for k in 0..n {
        let a = 2.0 * PI * k as f64 / n as f64 + rng.uniform(-0.3, 0.3);
        let (h, sp) = (rng.uniform(3.6, 5.4), rng.uniform(0.8, 1.5));
        let (c, q) = (a.cos(), a.sin());
        let leaf = vec![
            bx(-0.65, 0.65, -t, t, -0.1, 0.1).rotate(0.0, 0.0, a.to_degrees() + 90.0).translate(
                x + 0.5 * c,
                y + 0.5 * q,
                zw_ + 0.3,
            ),
            bx(-0.6, 0.6, -t, t, -0.1, 0.1).rotate(0.0, 0.0, a.to_degrees() + 90.0).translate(
                x + (0.5 + 0.45 * sp) * c,
                y + (0.5 + 0.45 * sp) * q,
                zw_ + 0.6 * h,
            ),
            ball(cfg, x + (0.5 + sp) * c, y + (0.5 + sp) * q, zw_ + h, t, Some(t), Some(t), 10),
        ];
        out.extend([hull(&leaf[..2]), hull(&leaf[1..])]);
    }
    for k in 0..2 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let p = [x + 0.5 * a.cos() * (if k != 0 { 1.0 } else { -1.0 }), y + 0.5 * a.sin(), zw_ + 5.4 + 1.1 * k as f64];
        out.push(rod(v(x, y, zw_), V3(p), cfg.r_haft(0.45), 10));
        out.push(ball(cfg, p[0], p[1], p[2], 0.75, Some(0.75), Some(0.95), 12));
        for b in [a, a + 2.1, a + 4.2] {
            out.push(ball(cfg, p[0] + 0.7 * b.cos(), p[1] + 0.7 * b.sin(), p[2] - 0.15, 0.6, Some(0.6), Some(0.5), 10));
        }
    }
    union(&out)
}

/// Gray heron fishing from a boulder: S-curved neck drawn back, dagger bill, folded wings and a crest plume.
fn heron(cfg: &Cfg, x: f64, y: f64, yaw: f64) -> Manifold {
    let z = zw(cfg) + 1.5;
    let lg = cfg.r_haft(0.45);
    let body = hull(&[
        ball(cfg, 0.0, -1.0, z + 4.6, 1.05, Some(1.1), Some(1.15), 16),
        ball(cfg, 0.0, 0.9, z + 4.2, 0.95, Some(1.2), Some(0.95), 16),
        ball(cfg, 0.0, 2.9, z + 3.3, 0.45, Some(0.6), Some(0.4), 16),
    ]);
    let e = cfg.pick(0.42, 0.52);
    let mut parts = vec![body];
    for k in [-1.0, 1.0] {
        parts.push(rod(v(k * 0.55, 0.3, z - 0.6), v(k * 0.5, 0.2, z + 4.0), lg, 12));
        parts.push(ball(cfg, k * 0.55, 0.0, z - 0.1, 0.6, Some(0.95), Some(0.4), 16));
        // wing
        parts.push(hull(&[
            ball(cfg, k * 0.75, -0.8, z + 4.8, 0.5, Some(0.8), Some(0.8), 16),
            ball(cfg, k * 0.8, 1.0, z + 4.2, 0.5, Some(0.9), Some(0.75), 16),
            ball(cfg, k * 0.35, 3.1, z + 3.2, e, None, None, 16),
        ]));
    }
    // neck: an S through these points, resampled so that it bends smoothly
    let nk = vec![[-1.3, 4.9, 0.9], [-2.35, 5.6, 0.68], [-2.55, 6.6, 0.56], [-1.75, 7.5, 0.52], [-1.75, 8.5, 0.55]];
    let nk = {
        let q: Vec<f64> = linspace(0.0, 1.0, nk.len()).collect();
        let f = [0, 1, 2].map(|k| Pchip::new(q.clone(), nk.iter().map(|p| p[k]).collect()));
        linspace(0.0, 1.0, 15).map(|t| [f[0].at(t), f[1].at(t), f[2].at(t)]).collect::<Vec<_>>()
    };
    let b = nk.iter().copied().map(|[u_, h, r]| ball(cfg, 0.0, u_, z + h, r, None, None, 16)).collect::<Vec<_>>();
    for (p, q) in b.windows(2).map(|w| (&w[0], &w[1])) {
        parts.push(hull(&[p.clone(), q.clone()]));
    }
    // head and dagger bill in one taper, angled down at the water; the crest lies back and down
    parts.extend([
        ball(cfg, 0.0, -2.15, z + 8.75, 0.66, Some(0.95), Some(0.64), 16),
        hull(&[
            ball(cfg, 0.0, -2.6, z + 8.65, 0.5, None, None, 16),
            ball(cfg, 0.0, -5.0, z + 7.6, cfg.pick(0.3, 0.5), None, None, 16),
        ]),
        hull(&[
            ball(cfg, 0.0, -1.9, z + 9.0, 0.42, None, None, 16),
            ball(cfg, 0.0, -0.75, z + 8.55, cfg.pick(0.32, 0.5), None, None, 16),
        ]),
    ]);
    union(&parts).rotate(0.0, 0.0, yaw).translate(x, y, 0.0)
}

/// Koi at the surface: a fat curved back with a dorsal fin, pectoral fins and a forked tail.
fn koi(cfg: &Cfg, x: f64, y: f64, yaw: f64, s: f64, bend: f64) -> Manifold {
    let zw_ = zw(cfg) + 0.35;
    let st = vec![[-2.6, 0.5, 0.75], [-1.5, 0.1, 1.05], [0.0, 0.0, 1.15], [1.5, 0.25, 0.8], [2.8, 0.8, cfg.pick(0.42, 0.55)]];
    let b = st.iter().copied().map(|[u_, q, r]| ball(cfg, bend * q, u_, 0.0, r, Some(r), Some(r * 0.75), 14)).collect::<Vec<_>>();
    let mut parts = b.windows(2).map(|w| (&w[0], &w[1])).map(|(p, q)| hull(&[p.clone(), q.clone()])).collect::<Vec<_>>();
    let e = cfg.pick(0.35, 0.5);
    let tail = ball(cfg, bend * 0.8, 2.8, 0.0, e, Some(e), Some(e), 10);
    for q in [0.3, 2.1] {
        parts.push(hull(&[tail.clone(), ball(cfg, bend * q, 4.5, 0.05, e, Some(e), Some(e), 10)]));
    }
    for k in [-1.0, 1.0] {
        parts.push(hull(&[
            ball(cfg, k * 0.8, -1.2, 0.0, e, Some(e), Some(e), 10),
            ball(cfg, k * 1.9, -0.4, 0.0, e, Some(e), Some(e), 10),
        ]));
    }
    parts.push(hull(&[
        ball(cfg, 0.0, -0.8, 0.7, e, Some(e), Some(e), 10),
        ball(cfg, bend * 0.1, 0.0, 1.05, e, Some(e), Some(e), 10),
        ball(cfg, bend * 0.2, 1.3, 0.55, e, Some(e), Some(e), 10),
    ]));
    union(&parts).scale(s, s, s).rotate(0.0, 0.0, yaw).translate(x, y, zw_)
}

/// What lives in the stream: boulders and iris along the banks, a heron, koi and lily pads.
fn stream_life(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zw_ = zw(cfg);
    let mut parts: Vec<Manifold> = Vec::new();
    for [x, y, r] in [
        [-XW + 1.4, -10.2, 1.9],
        [-XW + 3.7, -11.0, 1.2],
        [-XW + 1.2, 3.0, 1.5],
        [-XW + 2.0, 10.6, 1.6],
        [XW - 1.4, -4.5, 1.7],
        [XW - 1.6, 10.3, 2.0],
        [XW - 4.1, 11.0, 1.1],
        [XW - 3.4, -10.9, 1.2],
    ] {
        parts.push(rock(cfg, x, y, r, rng, 0.8));
    }
    parts.extend([iris(cfg, -XW + 1.9, -6.6, rng, 7), iris(cfg, XW - 1.9, -8.2, rng, 7), iris(cfg, -XW + 5.4, 10.4, rng, 6)]);
    // the heron's boulder stands out in front of the arch
    parts.extend([
        rock(cfg, 3.6, -10.0, 2.2, rng, 0.75),
        cone(3.6, -10.0, zw_ - 0.1, 1.5, 1.3, 1.7, 14),
        heron(cfg, 3.6, -10.0, 62.0),
    ]);
    parts.extend([
        koi(cfg, -5.6, -6.8, 205.0, 0.95, 1.0),
        koi(cfg, -2.0, -2.6, 160.0, 0.9, -1.0),
        koi(cfg, 4.0, 7.2, 20.0, 1.0, 1.0),
        koi(cfg, 19.0, 3.0, 340.0, 0.85, -1.0),
    ]);
    // lily pads, each with its notch, and one bud
    let t = cfg.pick(0.6, 0.9);
    for [x, y, r, a] in [
        [-5.0, 9.6, 1.7, 30.0],
        [-2.0, 10.6, 1.2, 200.0],
        [-7.8, 10.9, 1.1, 110.0],
        [18.6, -9.8, 1.6, 300.0],
        [-17.6, 1.0, 1.4, 80.0],
    ] {
        let pad = cyl(x, y, zw_ + 0.1, r, 0.3 + t, 24);
        let notch =
            prism_on(&[[0.0, 0.0], [r * 1.3, -0.45 * r], [r * 1.3, 0.45 * r]], zw_ + 0.45, zw_ + 3.0, M3::ID, V3::splat(0.0))
                .rotate(0.0, 0.0, a)
                .translate(x, y, 0.0);
        parts.push(&pad - &notch);
    }
    parts.push(ball(cfg, -5.4, 9.3, zw_ + 1.35, 0.7, Some(0.7), Some(1.0), 12));
    for b in arange(0.0, 5.0, 1.0).into_iter().map(|x| x * 2.0).map(|x| x * PI).map(|x| x / 5.0) {
        parts.push(ball(cfg, -5.4 + 0.65 * b.cos(), 9.3 + 0.65 * b.sin(), zw_ + 1.1, 0.5, Some(0.5), Some(0.65), 10));
    }
    &union(&parts) ^ &bx(-HX, HX, -HY, HY, 0.0, 60.0)
}
