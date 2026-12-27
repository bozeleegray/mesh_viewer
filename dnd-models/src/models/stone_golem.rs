//! Stone Golem, Large, 50 mm base: a towering construct of carved, fitted stone blocks striding forward
//! through a ruined temple, the right fist raised high to smash down, the left arm swinging forward, its
//! blank mask-like face cut with glowing rune slots.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::pose::{Pose, Sides};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Prim, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

/// Rounded box whose local x and y half extents taper linearly along local z: scaled by 1 + t z / e.z (t > 0 widens the +z
/// end). An approximate distance, fine for tapers of a few tenths.
fn tapered(c: V3, e: V3, r: f64, turn: M3, t: (f64, f64)) -> impl Prim {
    let ext = turn.extent(v(e[0] * (1.0 + t.0.abs()), e[1] * (1.0 + t.1.abs()), e[2]));
    let block = move |p: V3| {
        let l = turn.inv(p - c);
        let g = (l[2] / e[2]).clamp(-1.0, 1.0);
        let half = v(e[0] * (1.0 + t.0 * g), e[1] * (1.0 + t.1 * g), e[2]);
        let q = V3(l.0.map(f64::abs)) - half + V3::splat(r);
        q.max(V3::splat(0.0)).len() + q[0].max(q[1]).max(q[2]).min(0.0) - r
    };
    Func(block, c - ext, c + ext)
}
/// Flat-ended frustum from a (radius ra) to b (radius rb).
fn frustum(a: V3, b: V3, ra: f64, rb: f64) -> impl Prim {
    let m = V3::splat(ra.max(rb));
    let l = (b - a).len() + 1e-12;
    let n = (b - a) / l;
    let drum = move |p: V3| {
        let q = p - a;
        let t = q.dot(n);
        let dr = (q.dot(q) - t * t).max(0.0).sqrt() - (ra + (rb - ra) * (t / l).clamp(0.0, 1.0));
        let dz = (t - 0.5 * l).abs() - 0.5 * l;
        dr.max(dz).min(0.0) + dr.max(0.0).hypot(dz.max(0.0))
    };
    Func(drum, a.min(b) - m, a.max(b) + m)
}

/// Axes of a block from a to b: along it, `up` made square to that, and across.
fn axes(a: V3, b: V3, up: V3) -> [V3; 3] {
    let ax = (b - a).unit();
    let mut u = up - ax * up.dot(ax);
    if u.len() < 1e-6 {
        u = v(0.0, 1.0, 0.0) - ax * ax[1];
    }
    let u = u.unit();
    [ax, u, u.cross(ax)]
}

/// Bevelled block from a to b, half-width w (across), half-depth d (front to back), tapering by
/// t towards b (t < 0 narrows it).
fn seg_box(a: V3, b: V3, w: f64, d: f64, r: f64, pad: f64, t: f64) -> impl Prim {
    let [ax, u, s] = axes(a, b, FRONT);
    tapered((a + b) * 0.5, v(w, d, 0.5 * (b - a).len() + pad), r, M3([s, u, ax]), (t, t))
}

const FRONT: V3 = V3([0.0, -1.0, 0.0]);

/// One stroke of a rune, from point to point.
type Stroke = ((f64, f64), (f64, f64));

const GLYPHS: [&[Stroke]; 7] = [
    &[((0.0, -0.6), (0.0, 0.6)), ((0.0, 0.6), (0.32, 0.28)), ((0.0, 0.15), (0.32, -0.15))],
    &[((-0.32, -0.6), (0.0, 0.6)), ((0.0, 0.6), (0.32, -0.6)), ((-0.16, -0.05), (0.16, -0.05))],
    &[((0.0, -0.6), (0.0, 0.6)), ((-0.32, 0.32), (0.32, -0.32)), ((-0.32, -0.32), (0.32, 0.32))],
    &[((-0.32, 0.6), (0.32, 0.6)), ((0.32, 0.6), (-0.32, -0.6)), ((-0.32, -0.6), (0.32, -0.6))],
    &[((-0.3, -0.6), (-0.3, 0.6)), ((-0.3, 0.6), (0.3, 0.0)), ((0.3, 0.0), (-0.3, -0.6))],
    &[((0.0, -0.6), (0.0, 0.6)), ((0.0, 0.6), (-0.32, 0.25)), ((0.0, 0.6), (0.32, 0.25))],
    &[((-0.3, 0.6), (-0.3, -0.6)), ((0.3, 0.6), (0.3, -0.6)), ((-0.3, 0.1), (0.3, -0.25))],
];

/// Half width and depth of a carved groove.
fn groove(cfg: &Cfg) -> (f64, f64) {
    (cfg.pick(0.17, 0.24), cfg.pick(0.45, 0.32))
}

/// Cut the n-th rune into the surface at tp, facing `out`, its top towards `up`, at a scale.
fn carve(cfg: &Cfg, f: &mut Field, tp: V3, out: V3, up: V3, n: usize, scale: f64) {
    let (hw, dep) = groove(cfg);
    let nw = out.unit();
    let vw = (up - nw * up.dot(nw)).unit();
    let uw = vw.cross(nw);
    for &(a, b) in GLYPHS[n % GLYPHS.len()] {
        let [p0, p1] = [a, b].map(|(x, y)| tp + (uw * x + vw * y) * scale);
        let ex = (p1 - p0).unit();
        let half = v(0.5 * (p1 - p0).len() + hw, dep, hw);
        f.sub(Cuboid((p0 + p1) * 0.5, half, 0.0, M3([ex, nw, ex.cross(nw)])), 0.02);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 1788;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let (_, h, r_top) = base_dims(DIAM);
    let hs = cfg.vox(0.15);
    let zs = |z: f64| h + z;
    let mut rng = Rng::new(SEED);
    let js = Pose {
        scale: 1.75,
        pelvis: v(0.0, 1.5, zs(20.8)),
        pelvis_rot: v(4.0, 0.0, 8.0),
        chest_rot: v(16.0, 0.0, 10.0),
        head_rot: v(-12.0, 0.0, -6.0),
        span_mul: 1.16,
        head_scale: 0.8,
        ankle: Sides(v(-5.6, 8.2, zs(2.3)), v(5.2, -6.0, zs(2.3))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.25, -1.0, 0.0)),
        knee_pole: Sides(v(-0.35, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        hand: Sides(v(-12.0, 2.0, zs(45.0)), v(10.5, -10.0, zs(21.0))),
        elbow_pole: Sides(v(-1.0, 0.4, -0.3), v(0.6, 0.6, -0.8)),
        ..Pose::default()
    }
    .solve();
    let s = js.s;
    let (rp, rc) = (js.rp, js.rc);
    let pp = |q: V3| js.pelvis + rp * (q * s);
    let pc = |q: V3| js.chest + rc * (q * s);
    let mut ops = vec![
        add(tapered(pc(v(0.0, 0.2, 0.5)), v(4.4, 2.7, 3.0) * s, 0.6, rc, (0.16, 0.12)), 0.0), // chest block, broad at the top
        add(Cuboid(pc(v(0.0, 1.7, 1.7)), v(3.4, 1.5, 1.6) * s, 0.6, rc * rot(-15.0, 0.0, 0.0)), 0.4), // the hunched upper back
        add(tapered(pc(v(0.0, 0.3, -2.7)), v(2.9, 2.0, 1.4) * s, 0.5, rc, (0.1, 0.05)), 0.3), // waist block
        add(tapered(pp(v(0.0, 0.0, 0.2)), v(3.3, 2.2, 1.5) * s, 0.5, rp, (-0.08, 0.0)), 0.3), // hip block
    ];
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (js.sh[sx], js.elbow[sx], js.wrist[sx]);
        // pauldron
        ops.extend([
            add(tapered(sh + rc * v(sx * 0.5, 0.0, 0.9) * s, v(2.0, 2.0, 1.25) * s, 0.5, rc, (0.1, 0.1)), 0.2),
            add(Sphere(sh, 1.45 * s), 0.3),
            add(seg_box(sh, el, 1.25 * s, 1.3 * s, 0.35, 0.0, -0.12), 0.15),
            add(Sphere(el, 1.05 * s), 0.2),
            add(seg_box(el, wr, 1.3 * s, 1.2 * s, 0.35, 0.3, 0.14), 0.15),
        ]);
        let (hp, kn, an) = (js.hip[sx], js.knee[sx], js.ankle[sx]);
        let tf = js.toe[sx];
        // slab foot
        let turn = rot(0.0, 0.0, tf[0].atan2(-tf[1]).to_degrees());
        ops.extend([
            add(seg_box(hp, kn, 2.05 * s, 2.0 * s, 0.4, 0.0, -0.12), 0.2),
            add(Sphere(kn, 1.5 * s), 0.2),
            add(seg_box(kn, an, 1.8 * s, 1.8 * s, 0.4, 0.3, 0.12), 0.15),
            add(tapered(v(an[0], an[1], zs(1.05)) + tf * 1.5, v(1.95, 3.25, 1.2), 0.45, turn, (-0.08, -0.04)), 0.3),
        ]);
    }
    // head: a small square block sunk low between the hunched shoulders
    let hc = js.head + rc * v(0.0, -0.1, -1.9);
    let rh = js.rh;
    ops.push(add(Cuboid(hc, v(1.8, 1.9, 2.0) * s * 0.8, 0.45, rh), 0.3));
    ops.push(add(Cone(pc(v(0.0, 0.3, 3.2)), hc - rh * UP, 1.6 * s, 1.4 * s), 0.4));
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, zs(56.0)), hs);
    f.apply_ops(&ops);
    let (hw, dep) = groove(cfg);

    // fists: finger grooves and a knuckle ledge on the face towards the viewer, a thumb across the side
    let view = v(0.0, -1.0, 0.35);
    for sx in [-1.0, 1.0] {
        let (wr, hd) = (js.wrist[sx], js.hand[sx]);
        let (a2, b) = (wr - (hd - wr) * 0.1, hd + (hd - wr) * 0.7);
        let [ax, u, sv] = axes(a2, b, FRONT);
        let (w, d2) = (1.2 * s, 1.0 * s);
        let half = 0.5 * (b - a2).len();
        let c = (a2 + b) * 0.5;
        // the fist block
        f.add(Cuboid(c, v(w, d2, half), 0.4, M3([sv, u, ax])), 0.2);
        let cand = [(u, d2, sv, w), (-u, d2, sv, w), (sv, w, u, d2), (-sv, w, u, d2)];
        // the side of the fist that faces the viewer most
        let (nf, ef, lf, els) = cand.into_iter().rev().max_by(|a, b| a.0.dot(view).total_cmp(&b.0.dot(view))).unwrap_or(cand[0]);
        let rf = M3([lf, nf, ax]);
        // knuckle ledge
        f.add(Cuboid(c + ax * (half - 0.3 * s) + nf * (ef - 0.1), v(els * 1.02, 0.3 * s, 0.32 * s), 0.15, rf), 0.06);
        // grooves part the curled fingers (FDM: three broad ones)
        let gaps: &[f64] = if cfg.fdm { &[-0.34, 0.34] } else { &[-0.5, 0.0, 0.5] };
        for o in gaps {
            let from = c + lf * (o * els);
            f.sub(Cuboid(from + nf * ef + ax * (half * 0.35), v(hw, dep, half * 0.65), 0.0, rf), 0.02);
            if !cfg.fdm {
                f.sub(Cuboid(from + ax * half, v(hw, ef * 1.05, dep), 0.0, rf), 0.02);
                // and run on round the end
            }
        }
        // the fingers' root line
        f.sub(Cuboid(c + nf * ef - ax * (half * 0.35), v(els * 1.05, dep, hw), 0.0, rf), 0.02);
        // the thumb, folded across
        f.add(
            Cuboid(
                c + lf * (els + 0.1) - ax * (half * 0.15) + nf * (ef * 0.35),
                v(0.35 * s, 0.4 * s, half * 0.5),
                0.2,
                M3([lf, nf, (ax + nf * 0.35).unit()]),
            ),
            0.1,
        );
    }
    let ph = |q: V3| hc + rh * (q * s * 0.8);
    // brow ledge
    f.add(Cuboid(ph(v(0.0, -1.95, 0.75)), v(1.9, 0.35, 0.3) * s * 0.8, 0.15, rh), 0.1);
    for sx in [-1.0, 1.0] {
        // eye slot
        f.sub(Cuboid(ph(v(sx * 0.75, -2.0, 0.15)), v(0.45, 0.6, 0.18) * s * 0.8, 0.05, rh), 0.04);
    }
    // nose ridge
    f.add(Cuboid(ph(v(0.0, -1.95, -0.35)), v(0.25, 0.3, 0.75) * s * 0.8, 0.12, rh), 0.12);

    // the helm: a rim round the head block and a carved crest ridge front to back
    f.add(Cuboid(ph(v(0.0, 0.0, 1.3)), v(2.0, 2.1, 0.24) * s * 0.8, 0.1, rh), 0.05);
    f.add(Cuboid(ph(v(0.0, 0.3, 2.2)), v(fp(0.34, 0.46), 1.8, 0.55) * s * 0.8, 0.14, rh), 0.12);
    for yy in [-0.9, 0.0, 0.9] {
        f.sub(Cuboid(ph(v(0.0, yy, 2.75)), v(0.5, 0.14, 0.24) * s * 0.8, 0.0, rh), 0.02);
    }
    for sx in [-1.0, 1.0] {
        // the crest's front volutes
        f.add(
            Cuboid(
                ph(v(sx * 0.55, -1.85, 1.9)),
                v(fp(0.2, 0.38), fp(0.2, 0.38), 0.42) * s * 0.8,
                0.1,
                rh * rot(0.0, sx * 30.0, 0.0),
            ),
            0.08,
        );
    }

    // block seams; deep legible runes across the chest, on a band round the belt block, down the forearms
    let fw = rc * v(0.0, -1.0, 0.0);
    for z in [1.0, -0.6] {
        let tp = f.surface_point(pc(v(0.0, 0.0, z)), fw, 12.0);
        if let Some(tp) = tp {
            f.sub(Cuboid(tp, v(4.4 * s, 0.25, 0.1), 0.0, rc), 0.03);
        }
    }
    let tp = f.surface_point(pc(v(0.0, 0.0, 0.2)), fw, 12.0);
    if let Some(tp) = tp {
        f.sub(Cuboid(tp, v(0.1, 0.25, 1.6 * s), 0.0, rc), 0.03);
    }
    let up_c = rc * UP;
    for j in 0..6 {
        let tp = f.surface_point(pc(v(-2.75 + 1.1 * j as f64, 0.0, 2.3)), fw, 12.0);
        if let Some(tp) = tp {
            carve(cfg, &mut f, tp, fw, up_c, j, 0.85 * s);
        }
    }
    // the rune band
    f.add(tapered(pc(v(0.0, 0.3, -2.7)), v(3.1, 2.2, 0.55) * s, 0.2, rc, (0.04, 0.02)), 0.05);
    let mut rune = 0;
    for (nrm, across, offs) in [
        (FRONT, v(1.0, 0.0, 0.0), &[-2.2, -1.1, 0.0, 1.1, 2.2][..]),
        (v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), &[-0.8, 0.8]),
        (v(-1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), &[-0.8, 0.8]),
    ] {
        for &o in offs {
            if let Some(tp) = f.surface_point(pc(v(0.0, 0.3, -2.7) + across * o), rc * nrm, 12.0) {
                carve(cfg, &mut f, tp, rc * nrm, up_c, rune, fp(0.42, 0.55) * s);
            }
            rune += 1;
        }
    }
    for sx in [-1.0, 1.0] {
        let (el, wr) = (js.elbow[sx], js.wrist[sx]);
        let ax = (wr - el).unit();
        let out = (ax.cross(UP) * sx).unit();
        for j in 0..3 {
            let q = el + (wr - el) * (0.3 + 0.22 * j as f64);
            let tp = f.surface_point(q, out, 5.0);
            if let Some(tp) = tp {
                carve(cfg, &mut f, tp, out, ax, if sx > 0.0 { j + 3 } else { j }, fp(0.5, 0.6) * s);
            }
        }
    }

    // cracks wandering over the chest, hip and thighs; chips knocked out of the block edges
    let cr = fp(0.14, 0.25);
    let sources = [&[js.chest; 3][..], &[js.pelvis], &[-1.0, 1.0].map(|sx: f64| (js.hip[sx] + js.knee[sx]) * 0.5)].concat();
    for o in sources.iter().copied() {
        let d0 = (rng.normal3(0.0, 1.0).zip(v(1.0, 0.4, 1.0), |a, b| a * b) + v(0.0, -1.2, 0.0)).unit();
        let d1 = rng.normal3(0.0, 1.0).unit() * 0.35;
        let mut prev: Option<V3> = None;
        for t in linspace(0.0, 1.0, 7) {
            let d = (d0 + d1 * t + rng.normal3(0.0, 1.0) * 0.05).unit();
            let tp = f.surface_point(o, d, 12.0);
            if let (Some(prev), Some(tp)) = (prev, tp) {
                if (tp - prev).len() < 2.5 {
                    f.sub(Cone(prev, tp, cr, cr * 0.6), 0.02);
                }
            }
            prev = tp;
        }
    }
    for _ in 0..12 {
        let o = rng.choice(&[js.chest, js.pelvis]);
        let d = rng.normal3(0.0, 1.0).unit();
        let tp = f.surface_point(o, d, 12.0);
        if let Some(tp) = tp {
            if tp[2] > zs(3.0) {
                f.sub(Sphere(tp + d * 0.35, rng.uniform(0.4, 0.6)), 0.08);
            }
        }
    }

    // moss in the crevices round the ball joints and the neck
    let nm = Noise3::new(0.35, SEED + 3);
    let limbs = [&js.sh, &js.elbow, &js.knee].map(|j| [j[-1.0], j[1.0]]).concat();
    for joint in limbs.into_iter().chain([hc - rh * v(0.0, 0.0, 1.6)]) {
        for _ in 0..4 {
            let d = rng.normal3(0.0, 1.0).unit();
            if let Some(tp) = f.surface_point(joint, d, 4.5).filter(|tp| tp[2] > zs(3.0)) {
                let r = rng.uniform(0.5, 0.75);
                f.add(Displace(Sphere(tp, r), |p: V3| 0.35 * r * nm.at(p), 0.35 * r), 0.15);
            }
        }
    }

    // surface: mason's chisel texture and strata lines running through the stone
    let n1 = Noise3::new(0.5, SEED);
    let n2 = Noise3::new(3.0, SEED + 1);
    // no texture where the feet meet the floor
    f.ripple(0.5, |p| {
        let line = (TAU * (p[2] + 0.6 * n2.at(p) + 0.08 * p[0]) / 2.3).cos();
        let strata = ((line - 0.88) / 0.12).clamp(0.0, 1.0);
        let fade = ((p[2] - zs(0.4)) / 0.6).clamp(0.0, 1.0);
        fade * (0.04 * n1.at(p) + fp(0.08, 0.11) * strata)
    });
    f.floor(h - 0.6);
    f.within(r_top - 0.3);
    let tp = f.surface_point(hc, UP, 6.0);
    let head_top = tp.ok_or("no head")?[2] - h;
    let m_fig = f.to_solid()?;

    // ruined temple floor: a large toppled column, a standing broken drum, a fallen capital, rubble
    let cc = v(-13.5, -9.5, zs(2.8));
    let ca = v(1.0, -0.35, 0.0).unit();
    let mut gops = vec![add(frustum(cc - ca * 4.5, cc + ca * 3.5, 3.0, 3.0), 0.0)];
    let u = ca.cross(UP).unit();
    let vs = ca.cross(u);
    let nfl = cfg.choose(14, 10);
    for j in 0..nfl {
        let a = TAU * j as f64 / nfl as f64;
        let o = (u * a.cos() + vs * a.sin()) * fp(3.05, 3.2);
        // flutes
        let r = fp(0.38, 0.42);
        gops.push(sub(Cone(cc - ca * 4.1 + o, cc + ca * 3.1 + o, r, r), 0.05));
    }
    // broken end
    gops.push(sub(Ellipsoid(cc + ca * 4.1, v(2.2, 3.4, 3.4), rot(0.0, 0.0, 20.0)), 0.3));
    for (a, b) in [(1.6, 1.2), (-1.2, -0.4), (0.4, -1.9)] {
        // jagged bites out of the break
        gops.push(sub(Sphere(cc + ca * 2.6 + u * a + vs * b, 1.1), 0.2));
    }
    // its base moulding
    gops.push(add(frustum(cc - ca * 4.9, cc - ca * 4.3, 3.3, 3.3), 0.1));
    let dc = v(14.0, 8.0, h);
    // a standing drum
    gops.push(add(frustum(dc - UP * 0.2, dc + UP * 3.4, 2.7, 2.6), 0.0));
    let nfl = cfg.choose(12, 9);
    for j in 0..nfl {
        let a = TAU * j as f64 / nfl as f64;
        let o = v(a.cos(), a.sin(), 0.0) * fp(2.72, 2.85);
        let r = fp(0.34, 0.4);
        gops.push(sub(Cone(dc + o + UP * 0.3, dc + o + UP * 3.6, r, r), 0.05));
    }
    // broken top
    gops.push(sub(Cuboid(dc + v(0.6, 0.0, 4.4), v(4.0, 4.0, 1.2), 0.0, rot(14.0, -18.0, 0.0)), 0.2));
    let kc = v(-6.5, -15.5, zs(0.9));
    // a fallen capital's abacus
    // its echinus
    gops.push(add(Cuboid(kc, v(2.2, 2.2, 0.85), 0.2, rot(0.0, 0.0, 15.0)), 0.0));
    gops.push(add(frustum(kc + UP * 0.7, kc + UP * 1.5, 1.9, 1.5), 0.1));
    let keep_out = [cc, cc - ca * 3.5, dc, kc, js.ankle[-1.0], js.ankle[1.0]];
    let mut ns = 0;
    while ns < 18 {
        let (a, r) = (rng.uniform(0.0, TAU), rng.uniform(10.0, 21.5));
        let q = v(r * a.cos(), r * a.sin(), 0.0);
        if keep_out.iter().any(|k| (q[0] - k[0]).hypot(q[1] - k[1]) < 4.0) {
            continue;
        }
        ns += 1;
        let sz = rng.uniform(0.6, 1.4);
        let turn = rot(rng.uniform(-20.0, 20.0), rng.uniform(-20.0, 20.0), rng.uniform(0.0, 90.0));
        gops.push(add(Cuboid(v(q[0], q[1], zs(0.45 * sz)), v(1.0, 0.8, 0.6) * sz, 0.25, turn), 0.1));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.6);
    ground.floor(h - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(DIAM, Style::Flagstone, SEED, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
