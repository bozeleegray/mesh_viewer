//! Chochin-obake, Medium, 25 mm base: the paper-lantern ghost of Japanese folklore, one of the tsukumogami
//! (household things that come alive after a hundred years). An old paper lantern hangs from a bent bamboo pole
//! on a night street; its paper has split along the ribs into a wide grinning mouth, one great eye has opened
//! above the split while a second, small one stays squeezed shut, and a long tongue lolls out of the tear and
//! down to lick the cobbles. The candle still burns inside the mouth.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, interp, linspace, rot, v};
use crate::kits::common::over;
use crate::kits::monster::imp::Cyl;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Side and normal vectors along q: the side is `hint` made square to the tangent and kept continuous in sign, the normal
/// is side x tangent.
fn frames(q: &[V3], hint: V3) -> (Vec<V3>, Vec<V3>) {
    let n = q.len();
    let (mut side, mut normal): (Vec<V3>, Vec<V3>) = (Vec::new(), Vec::new());
    for i in 0..n {
        let tg = (q[(i + 1).min(n - 1)] - q[i.saturating_sub(1)]).unit();
        let square = |h: V3| h - tg * h.dot(tg);
        let mut h = square(hint);
        if h.len() < 1e-3 {
            h = square(side[side.len() - 1]);
        }
        let mut sd = h.unit();
        if side.last().is_some_and(|last| sd.dot(*last) < 0.0) {
            sd = -sd;
        }
        side.push(sd);
        normal.push(sd.cross(tg).unit());
    }
    (side, normal)
}

/// Point of a `Sweep`: center, side, normal, half width, half thickness.
type Station = (V3, V3, V3, f64, f64);

/// Smooth flat sweep with rounded ends. Its section is an ellipse, or with `paper` a rounded rectangle whose half width
/// wobbles by the factor (amplitude, noise) for a torn edge.
struct Sweep<'a> {
    q: Vec<Station>,
    paper: Option<(f64, &'a Noise3)>,
}

impl Prim for Sweep<'_> {
    fn bbox(&self) -> (V3, V3) {
        let max = |g: fn(&Station) -> f64| self.q.iter().map(g).fold(0.0, f64::max);
        let m = V3::splat(max(|q| q.3) * (1.0 + self.paper.map_or(0.0, |p| p.0)) + max(|q| q.4) + 0.3);
        let (lo, hi) = self.q.iter().fold((self.q[0].0, self.q[0].0), |(lo, hi), q| (lo.min(q.0), hi.max(q.0)));
        (lo - m, hi + m)
    }
    fn at(&self, p: V3) -> f64 {
        let wob = self.paper.map_or(1.0, |(amp, noise)| 1.0 + amp * noise.at(p));
        let mut d = f64::MAX;
        for pair in self.q.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            let ba = b.0 - a.0;
            let l2 = ba.dot(ba) + 1e-12;
            let raw = (p - a.0).dot(ba) / l2;
            let s = raw.clamp(0.0, 1.0);
            let q = p - a.0 - ba * s;
            let w = (a.3 * (1.0 - s) + b.3 * s) * wob;
            let t = a.4 * (1.0 - s) + b.4 * s;
            let (u, h) = (q.dot(a.1 * (1.0 - s) + b.1 * s), q.dot(a.2 * (1.0 - s) + b.2 * s));
            let e = if self.paper.is_some() {
                let r = 0.85 * t;
                let (eu, eh) = (u.abs() - (w - r), h.abs() - (t - r));
                eu.max(0.0).hypot(eh.max(0.0)) + eu.max(eh).min(0.0) - r
            } else {
                ((u / w).hypot(h / t) - 1.0) * w.min(t)
            };
            let past = (raw - s).abs() * l2.sqrt(); // past the ends: a rounded cap as deep as the section
            d = d.min(e.max(0.0).hypot(past) + e.min(0.0));
        }
        d
    }
}

/// The sweep in overlapping pieces of six points, so that each is evaluated only near itself.
fn sweep<'a>(f: &mut Field, q: &[Station], paper: Option<(f64, &'a Noise3)>, k: f64) {
    for j in (0..q.len() - 1).step_by(5) {
        f.add(Sweep { q: q[j..(j + 6).min(q.len())].to_vec(), paper }, k);
    }
}

/// Strip of torn paper along q: half width from w0 to w1, half thickness t.
fn paper_strip(f: &mut Field, q: &[V3], hint: V3, (w0, w1): (f64, f64), t: f64, torn: (f64, &Noise3), k: f64) {
    let (side, normal) = frames(q, hint);
    let q: Vec<Station> = linspace(w0, w1, q.len()).enumerate().map(|(i, w)| (q[i], side[i], normal[i], w, t)).collect();
    sweep(f, &q, Some(torn), k);
}

/// Flat stadium slab (a sandal sole) in the frame r at c: straight half length l along y, half width w, half thickness h,
/// edge rounding e.
fn sole(c: V3, r: M3, l: f64, w: f64, h: f64, e: f64) -> impl Prim {
    let shape = move |p: V3| {
        let q = r.inv(p - c);
        let dr = q[0].hypot((q[1].abs() - l).max(0.0)) - (w - e);
        let dq = q[2].abs() - (h - e);
        dr.max(dq).min(0.0) + dr.max(0.0).hypot(dq.max(0.0)) - e
    };
    let m = V3::splat(l + w + h + 0.2);
    Func(shape, c - m, c + m)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 4417;
    let (_, hh, r_top) = base_dims(25.0);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 21.0), cfg.vox(0.07));
    let nz = Noise3::new(0.5, seed);
    let rag = Noise3::new(0.35, seed + 1);
    let tear = Noise3::new(0.18, seed + 2);
    let mut rng = Rng::new(seed + 3);
    let gg = hh + 0.2;
    // lantern body: a barrel of paper over bamboo ribs, sagging a little between them, with a fibrous grain
    let lc = v(0.0, -0.6, gg + 10.6);
    let (rx, rz) = (3.7, 4.5);
    let (z_r0, pitch) = (lc[2] - 3.9, 0.78); // the 11 ribs
    let paper = Noise3::new(0.2, seed + 7);
    let (sag_a, tex_a) = (cfg.pick(0.09, 0.06), cfg.pick(0.035, 0.0));
    let skin = |p: V3| {
        let s = sag_a * (0.5 - 0.5 * (2.0 * PI * (p[2] - z_r0) / pitch).cos());
        if tex_a != 0.0 { s + tex_a * paper.at(p) } else { s }
    };
    f.add(Displace(Ellipsoid(lc, v(rx, rx, rz), M3::ID), skin, sag_a + tex_a), 0.1);
    for dz in linspace(-3.9, 3.9, 11) {
        let r = rx * (1.0 - (dz / rz).powi(2)).max(0.0).sqrt();
        f.add(Ring(lc + v(0.0, 0.0, dz), UP, r - 0.02, cfg.pick(0.15, 0.2)), 0.05); // bamboo ribs
    }
    let surf = |az: f64, dz: f64, lift: f64| {
        let r = rx * (1.0 - (dz / rz).powi(2)).max(0.0).sqrt();
        let a = az.to_radians();
        let p = lc + v(r * a.sin(), -r * a.cos(), dz);
        let nrm = v((p[0] - lc[0]) / rx.powi(2), (p[1] - lc[1]) / rx.powi(2), (p[2] - lc[2]) / rz.powi(2)).unit();
        [p + nrm * lift, nrm]
    };
    let surf_y = |x: f64, z: f64| lc[1] - rx * (1.0 - (x / rx).powi(2) - ((z - lc[2]) / rz).powi(2)).max(0.0).sqrt();
    let tangent_frame = |nrm: V3, rho: f64| {
        let t1 = v(0.0, 0.0, 1.0).cross(nrm).unit();
        let t2 = nrm.cross(t1);
        let (c, s) = (rho.to_radians().cos(), rho.to_radians().sin());
        [t1 * c + t2 * s, t1 * -s + t2 * c]
    };
    let patch = |az: f64, dz: f64, hx: f64, hy: f64, rho: f64, lift: f64| {
        let [p, nrm] = surf(az, dz, 0.0);
        let [t1, t2] = tangent_frame(nrm, rho);
        let shell = Ellipsoid(lc, v(rx + lift, rx + lift, rz + lift), M3::ID);
        let prism = Cuboid(p, v(hx, hy, 1.2), 0.12, M3([t1, t2, nrm]));
        let (lo, hi) = prism.bbox();
        Func(move |p: V3| shell.at(p).max(prism.at(p)), lo, hi)
    };
    for [az, dz, hx, hy, rho] in [[160.0, 1.4, 0.95, 0.75, 8.0], [-150.0, -1.9, 0.7, 0.85, -12.0], [75.0, -2.2, 0.6, 0.5, 20.0]] {
        f.add(patch(az, dz, hx, hy, rho, cfg.pick(0.09, 0.12)), 0.03); // pasted repair patches
    }
    // a small tear on its right side: a jagged split in the paper
    if !cfg.fdm {
        let zz = [[-123.0, 1.2], [-116.0, 0.95], [-109.0, 1.22], [-102.0, 0.97], [-96.0, 1.15]]
            .into_iter()
            .map(|[az, dz]| surf(az, dz, 0.0)[0])
            .collect::<Vec<_>>();
        f.sub(Tube::new(&zz, &vec![0.1; zz.len()], false), 0.03);
    }
    // lacquered rims: flat hoop bands with a bead at each edge, a flat lid on top and a base board below
    for sz in [-1.0, 1.0] {
        let zc = lc[2] + sz * 4.25;
        f.add(Cyl::new(v(lc[0], lc[1], zc), UP, 2.15, 0.5, 0.08), 0.08);
        // edge beads (too fine for FDM)
        if !cfg.fdm {
            for e in [-1.0, 1.0] {
                f.add(Ring(v(lc[0], lc[1], zc + e * 0.3), UP, 2.13, 0.1), 0.05);
            }
        }
        f.add(Cyl::new(v(lc[0], lc[1], zc + sz * 0.62), UP, 1.8, 0.16, 0.05), 0.04);
    }
    let top = lc[2] + 5.03;
    f.add(Cyl::new(v(lc[0], lc[1], top + 0.08), UP, 0.55, 0.12, 0.04), 0.04); // boss in the middle of the lid
    for sx in [-1.0, 1.0] {
        f.add(Cuboid(v(lc[0] + sx * 0.75, lc[1], top + 0.12), v(0.3, 0.32, 0.22), 0.08, M3::ID), 0.04); // lugs
    }
    f.add(Ring(v(lc[0], lc[1], top + 0.62), v(1.0, 0.0, 0.0).unit(), 0.75, cfg.r_feature(0.2)), 0.05); // wire handle loop
    // the split mouth: a ragged tear across the front of the paper
    let mc = lc + v(0.0, -rx + 0.3, -1.3);
    f.sub(Displace(Ellipsoid(mc, v(2.9, 2.3, 1.05), rot(0.0, 4.0, 0.0)), |p: V3| 0.22 * rag.at(p), 0.25), 0.15);
    f.sub(Ellipsoid(mc + v(0.0, 0.9, 0.0), v(2.1, 2.0, 0.8), M3::ID), 0.1); // deep throat
    let tp = cfg.pick(0.33, 0.5); // paper half-thickness
    for sx in [-1.0, 1.0] {
        // torn paper peeling back from the corners of the grin and curling over
        let c0 = v(sx * 2.5, surf_y(sx * 2.5, mc[2] + 0.1) + 0.12, mc[2] + 0.1);
        let qq = spline(&[c0, c0 + v(sx * 0.3, -0.4, 0.15), c0 + v(sx * 0.65, -0.55, 0.05), c0 + v(sx * 0.85, -0.45, -0.25)], 3);
        paper_strip(&mut f, &qq, UP, (cfg.pick(0.5, 0.6), cfg.pick(0.36, 0.52)), tp, (0.22, &tear), cfg.pick(0.04, 0.12));
    }
    // ragged paper strips hanging from the torn upper lip, tapering to torn points
    for &x in cfg.choose(&[-1.85, -0.95, -0.1, 0.8, 1.65][..], &[-1.6, -0.1, 1.45]) {
        let x = x + rng.uniform(-0.15, 0.15);
        let zl = mc[2] + 1.04 * (1.0 - (x / 2.9).powi(2)).max(0.0).sqrt() + rng.uniform(0.05, 0.3);
        let ys = surf_y(x, zl);
        let nx = v(x - lc[0], ys - lc[1], 0.0).unit();
        let e1 = v(0.0, 0.0, 1.0).cross(nx).unit();
        let ll = rng.uniform(0.7, 1.6);
        let top_pt = v(x, ys, zl) - nx * (tp - 0.1);
        let dx = rng.uniform(-0.35, 0.35);
        let qq = spline(
            &[
                top_pt,
                top_pt + nx * 0.1 + e1 * dx * 0.3 - v(0.0, 0.0, ll * 0.5),
                top_pt + nx * rng.uniform(0.25, 0.6) + e1 * dx - v(0.0, 0.0, ll),
            ],
            3,
        );
        let w0 = if cfg.fdm { rng.uniform(0.6, 0.7) } else { rng.uniform(0.4, 0.55) };
        paper_strip(&mut f, &qq, e1, (w0, cfg.pick(0.38, 0.56)), tp, (0.25, &tear), 0.04);
    }
    // candle flame burning in the throat
    let fc = mc + v(0.0, 1.4, -0.75);
    f.add(Cone(fc + v(0.0, 0.0, -0.5), fc, cfg.pick(0.38, 0.5), cfg.pick(0.38, 0.5)), 0.05); // candle stub
    f.add(Sphere(fc + v(0.0, 0.0, 0.38), cfg.pick(0.42, 0.58)), 0.05);
    f.add(Cone(fc + v(0.0, 0.0, 0.38), fc + v(0.05, -0.1, 1.05), cfg.pick(0.42, 0.58), cfg.pick(0.28, 0.52)), 0.1);
    // one great eye above the tear, with a crease over its lid and veins in the white
    let ec = lc + v(0.0, -rx + 0.05, 1.75);
    f.sub(Ellipsoid(ec + v(0.0, -0.2, 0.0), v(1.95, 1.0, 1.4), M3::ID), 0.12); // socket torn in the paper
    let (eb, re) = (ec + v(0.0, 0.5, 0.0), 1.45);
    f.add(Sphere(eb, re), 0.05); // eyeball
    if !cfg.fdm {
        for th0 in [150.0_f64, 198.0, 240.0, 300.0, 338.0, 25.0] {
            // veins, round the white below and beside the lid
            let mut pts = Vec::new();
            for al in linspace(60.0, 35.0, 5) {
                let (th, a) = (th0.to_radians() + rng.uniform(-0.12, 0.12), al.to_radians());
                pts.push(eb + v(a.sin() * th.cos(), -a.cos(), a.sin() * th.sin()) * (re + 0.02));
            }
            f.add(Tube::new(&pts, &[0.1, 0.095, 0.09, 0.08, 0.075], false), 0.03);
        }
    }
    f.add(Sphere(ec + v(0.2, -0.75, -0.1), 0.6), 0.05); // pupil boss
    f.sub(Sphere(ec + v(0.22, cfg.pick(-1.32, -1.5), -0.1), 0.32), 0.04); // pupil pit
    // heavy paper lid
    f.add(
        Displace(
            Ellipsoid(ec + v(0.0, -0.15, 1.15), v(2.0, cfg.pick(0.6, 0.8), cfg.pick(0.38, 0.62)), rot(-15.0, 0.0, 0.0)),
            |p: V3| 0.08 * nz.at(p),
            0.1,
        ),
        0.1,
    );
    let cr = [[-1.95, 1.52], [-1.0, 1.83], [0.0, 1.94], [1.0, 1.83], [1.95, 1.52]]
        .into_iter()
        .map(|[x, dz]| v(x, 0.0, ec[2] + dz))
        .collect::<Vec<_>>();
    let cr = cr.iter().copied().map(|p| v(p[0], surf_y(p[0], p[2]) + 0.02, p[2])).collect::<Vec<_>>();
    f.sub(Tube::new(&spline(&cr, 3), &vec![cfg.pick(0.11, 0.17); 13], false), 0.04); // crease over the lid
    // a second, small eye squeezed shut on its right, with crow's feet
    let [p, nrm] = surf(-58.0, 2.5, 0.0);
    let [t1, t2] = tangent_frame(nrm, -10.0);
    let mq = M3([t1, t2, nrm]);
    // upper lid
    f.add(Ellipsoid(p + t2 * cfg.pick(0.2, 0.26) + nrm * 0.04, v(0.75, cfg.pick(0.26, 0.34), cfg.pick(0.22, 0.3)), mq), 0.1);
    // lower lid
    f.add(Ellipsoid(p - t2 * cfg.pick(0.2, 0.26) + nrm * 0.03, v(0.62, cfg.pick(0.22, 0.32), cfg.pick(0.19, 0.28)), mq), 0.1);
    // the shut slit
    f.sub(
        Tube::new(
            &[p - t1 * 0.68 + nrm * 0.13 + t2 * 0.03, p + nrm * 0.17, p + t1 * 0.68 + nrm * 0.13 + t2 * 0.03],
            &vec![cfg.pick(0.09, 0.14); 3],
            false,
        ),
        0.03,
    );
    // crow's feet from its outer corner
    if !cfg.fdm {
        for a in [-30.0_f64, 0.0, 28.0] {
            let d = t2 * a.to_radians().sin() - t1 * a.to_radians().cos();
            let o = p - t1 * 0.78 + nrm * 0.02;
            f.sub(Cone(o, o + d * 0.55, 0.09, 0.07), 0.02);
        }
    }
    // the tongue: out of the mouth, over the lower lip and down to lick the cobbles
    let tt = spline(
        &[
            mc + v(0.0, 1.0, -0.55),
            mc + v(0.1, -1.0, -0.75),
            mc + v(0.35, -2.3, -1.4),
            v(0.75, -6.5, gg + 6.0),
            v(1.25, -6.2, gg + 2.2),
            v(1.9, -6.9, gg + 0.4),
            v(2.6, -7.9, gg + 0.25),
        ],
        5,
    );
    let n_t = tt.len();
    let (ss, mut nn) = frames(&tt, v(-1.0, 0.0, 0.0)); // width kept across X: no twist where it hangs straight down
    if nn[0][2] < 0.0 {
        nn = nn.iter().copied().map(|vv| -vv).collect::<Vec<_>>();
    }
    // spreading as it licks
    let ww = (0..n_t)
        .map(|i| interp(i as f64 / (n_t as f64 - 1.0), &[0.0, 0.5, 0.85, 1.0], &[1.1, 0.8, 0.88, 0.8]))
        .collect::<Vec<_>>();
    let ttt = (0..n_t).map(|i| cfg.pick(0.43, 0.55) - cfg.pick(0.07, 0.03) * i as f64 / (n_t as f64 - 1.0)).collect::<Vec<_>>();
    let tongue: Vec<Station> = (0..n_t).map(|i| (tt[i], ss[i], nn[i], ww[i], ttt[i])).collect();
    sweep(&mut f, &tongue, None, 0.08);
    f.add(Ellipsoid(mc + v(0.05, -0.55, -0.98), v(1.25, 0.95, 0.4), M3::ID), 0.2); // root of the tongue over the lower lip
    let tg_e = (tt[tt.len() - 1] - tt[tt.len() - 2]).unit();
    // rounded tip
    f.add(
        Ellipsoid(
            tt[tt.len() - 1],
            v(ww[ww.len() - 1], ww[ww.len() - 1] * 0.85, ttt[ttt.len() - 1]),
            M3([ss[ss.len() - 1], tg_e, nn[nn.len() - 1]]),
        ),
        0.12,
    );
    if !cfg.fdm {
        // central groove
        f.sub(
            Tube::new(&(2..n_t - 3).map(|i| tt[i] + nn[i] * (ttt[i] + 0.04)).collect::<Vec<_>>(), &vec![0.13; n_t - 5], false),
            0.05,
        );
    }
    // bent bamboo pole planted behind, a hook down to the handle
    let pp = spline(
        &[v(4.6, 5.6, gg - 0.6), v(4.7, 5.5, gg + 9.0), v(4.3, 4.6, gg + 16.5), v(2.6, 2.2, gg + 19.4), v(0.6, 0.1, gg + 19.0)],
        6,
    );
    let n_p = pp.len();
    let prad = (0..n_p).map(|i| cfg.pick(0.75, 0.8) - 0.2 * i as f64 / (n_p as f64 - 1.0)).collect::<Vec<_>>();
    f.add(Displace(Tube::new(&pp, &prad, false), |p: V3| 0.04 * nz.at(p), 0.05), 0.1);
    let (mut us, mut vs): (Vec<V3>, Vec<V3>) = (Vec::new(), Vec::new()); // rotation-minimising frame along the pole
    for i in 0..n_p {
        let tg = (pp[(i + 1).min(n_p - 1)] - pp[i.saturating_sub(1)]).unit();
        let u = match us.last() {
            Some(&last) => (last - tg * last.dot(tg)).unit(),
            None => tg.cross(v(1.0, 0.0, 0.0)).unit(),
        };
        us.push(u);
        vs.push(tg.cross(u));
    }
    if !cfg.fdm {
        for j in 0..9 {
            // split-bamboo fibre grooves running down the culm
            let th = 2.0 * PI * j as f64 / 9.0 + rng.uniform(-0.15, 0.15);
            let qg = (1..n_p - 2).map(|i| pp[i] + (us[i] * th.cos() + vs[i] * th.sin()) * (prad[i] + 0.02)).collect::<Vec<_>>();
            f.sub(Tube::new(&qg, &vec![0.085; qg.len()], false), 0.02);
        }
    }
    for (n_i, i) in (3..n_p - 4).step_by(4).enumerate() {
        // nodes: a raised ring and a sheath scar; branch stubs on alternate sides
        let tg = (pp[i + 1] - pp[i - 1]).unit();
        f.add(Ring(pp[i], tg.unit(), prad[i] - 0.02, cfg.pick(0.2, 0.25)), 0.06);
        if !cfg.fdm {
            f.add(Ring(pp[i] - tg * 0.28, tg.unit(), prad[i] + 0.01, 0.09), 0.03);
        }
        if 1 <= n_i && n_i <= 3 {
            let ph = PI * (n_i % 2) as f64 + 0.6;
            let d = ((us[i] * ph.cos() + vs[i] * ph.sin()) * 0.8 + tg * 0.6).unit();
            f.add(
                Cone(
                    pp[i] + d * prad[i] * 0.5,
                    pp[i] + d * (prad[i] + cfg.pick(0.65, 0.75)),
                    cfg.pick(0.3, 0.56),
                    cfg.pick(0.27, 0.53),
                ),
                0.08,
            );
        }
    }
    let hk = pp[pp.len() - 1];
    // cord
    f.add(Tube::new(&[hk, hk + v(-0.2, -0.3, -0.9), v(lc[0], lc[1], top + 1.6)], &vec![cfg.r_feature(0.24); 3], false), 0.05);
    f.add(Ring(v(lc[0], lc[1], top + 1.45), v(0.0, 1.0, 0.0).unit(), 0.32, cfg.r_feature(0.16)), 0.03); // hook
    for sx in [-1.0, 1.0] {
        // a split-bamboo stake bracing the foot of the pole
        f.add(
            Cone(
                v(4.6 + sx * 0.7, 5.6, gg + 2.2),
                v(4.6 + sx * 2.0, 5.6 + 0.8, gg - 0.3),
                cfg.pick(0.3, 0.5),
                cfg.pick(0.32, 0.52),
            ),
            0.15,
        );
    }
    let head_top = pp.iter().copied().map(|p| p[2]).fold(f64::MIN, f64::max) + 0.6 - hh;
    // a dropped straw sandal (zori) on the street: plaited sole, thong post and padded straps
    let zc = v(-5.7, -2.9, gg + cfg.pick(-0.05, -0.12));
    let zr = rot(0.0, 0.0, 32.0);
    let hs = cfg.pick(0.3, 0.45);
    f.add(sole(zc, zr, 1.65, 1.35, hs, 0.12), 0.12);
    if cfg.fdm {
        for j in -3..4 {
            f.sub(Cuboid(zc + zr * v(0.0, j as f64 * 0.8, hs), v(1.5, 0.13, 0.13), 0.0, zr), 0.03);
        }
    } else {
        for j in -6..7 {
            // plaited straw
            f.sub(Cuboid(zc + zr * v(0.0, j as f64 * 0.45, hs), v(1.5, 0.065, 0.08), 0.0, zr), 0.02);
        }
        f.sub(Cuboid(zc + zr * v(0.0, 0.0, hs), v(0.06, 2.9, 0.06), 0.0, zr), 0.02);
    }
    let post = zc + zr * v(0.0, -2.25, hs);
    f.add(Cone(post, post + v(0.0, 0.0, 0.5), cfg.pick(0.24, 0.5), cfg.pick(0.24, 0.5)), 0.06); // thong post
    f.add(Sphere(post + v(0.0, 0.0, 0.55), cfg.pick(0.33, 0.55)), 0.06); // knot
    for sx in [-1.0, 1.0] {
        // strap
        f.add(
            Tube::new(
                &spline(
                    &[post + v(0.0, 0.0, 0.5), zc + zr * v(sx * 0.75, -1.05, hs + 0.75), zc + zr * v(sx * 1.18, 0.35, hs + 0.05)],
                    3,
                ),
                &vec![cfg.pick(0.3, 0.5); 7],
                false,
            ),
            0.06,
        );
    }
    // clip to the base
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = over(f.to_solid()?, 1.0);
    let base = textured_base(25.0, Style::Cobblestone, seed, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}
