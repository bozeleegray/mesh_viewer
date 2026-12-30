//! Lizardfolk, Medium, 25 mm base: a scaled reptilian warrior striding out of the reeds, a stone-headed
//! wooden war club cocked back over its right shoulder and a turtle-shell shield braced on its left forearm.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, V3, basis, interp, linspace, modulo, rot, v};
use crate::kits::common::arange;
use crate::kits::lizardfolk::{Stance, club_grip};
use crate::kits::limbs::FlatCone;
use crate::kits::undead::spline;
use crate::kits::prims::{Diff, Inter, Plane};
use crate::kits::{biped, claws};
use crate::rng::Rng;
use crate::sdf::Prim;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Sphere, add};
use std::f64::consts::PI;

use crate::{Built, Cfg, Result, figure};

/// Wooden war club from the pommel B along ax: a slightly crooked, swelling root-wood haft with
/// wavy grain, knots and knot holes, a rope-bound grip and a flared knob pommel; a knapped stone
/// lashed into the split crown with crossing cords and a binding, and croc teeth set in pitch in two
/// rows down the flanks of the head. Returns the grip centre and the tip.
fn toothed_club(cfg: &Cfg, f: &mut Field, bb: V3, ax: V3, side: V3, length: f64, seed: u64) -> (V3, V3) {
    let ax = ax.unit();
    let sd = (side - ax * side.dot(ax)).unit();
    let nn = ax.cross(sd);
    let mut rng = Rng::new(seed + 7);
    let rh = cfg.r_haft(0.62);
    let ts = linspace(0.0, 1.0, 12).collect::<Vec<_>>();
    let bend = |t: f64| sd * 0.28 * (PI * t * 1.2).sin() + nn * 0.18 * (2.3 * PI * t).sin();
    let ctr = |t: f64| bb + ax * length * t + bend(t);
    let prof =
        vec![1.0, 1.0, 1.0, 1.0, 1.08, 1.25, 1.5, 1.78, 2.0, 2.15, 2.15, 1.85].into_iter().map(|q| q * rh).collect::<Vec<_>>();
    let rad = |t: f64| interp(t, &ts, &prof);
    f.add(Ellipsoid(bb - ax * 0.05, v(rh * 1.3, rh * 1.3, rh * 0.8), basis(ax, sd)), 0.15); // flared knob pommel
    f.add(Ellipsoid(bb + ax * 0.5, v(rh * 1.25, rh * 1.25, 0.4), basis(ax, sd)), 0.15); // pommel collar
    biped::tube(f, &ts.iter().copied().map(|t| ctr(t)).collect::<Vec<_>>(), &prof, 0.25, false);
    let tt = ctr(1.0);
    f.add(Ellipsoid(tt - ax * 0.25, v(rh * 1.85, rh * 1.85, rh * 1.1), basis(ax, sd)), 0.4); // split crown seat
    // burls and knots, one with a knot hole
    let knots = [(0.42_f64, 3.6_f64, 0.38_f64), (0.62, 1.4, 0.45), (0.74, 4.0, 0.4), (0.55, 5.4, 0.32)];
    for (j, (t, a, s)) in knots.iter().copied().enumerate() {
        let d = sd * a.cos() + nn * a.sin();
        let Some(q) = f.surface_point(ctr(t), d, 4.0) else { continue };
        f.add(Ellipsoid(q - d * 0.15, v(rad(t) * s * 1.1, rad(t) * s * 1.6, rad(t) * s * 0.9), basis(d, ax)), 0.2);
        if [1, 3].contains(&j) && !cfg.fdm {
            f.sub(Sphere(q + d * (rad(t) * s * 0.75), 0.26), 0.08); // knot hole
        }
    }
    // wood grain: shallow wavy grooves running along the haft and swirling round the knots
    let n_g = cfg.choose(16, 9);
    let rg = cfg.pick(0.065, 0.11);
    for g in 0..n_g {
        let a0 = 2.0 * PI * g as f64 / n_g as f64 + rng.uniform(-0.1, 0.1);
        let mut pts = Vec::new();
        for t in linspace(0.33, 0.97, 22) {
            let mut a = a0 + 0.12 * (t * 9.0 + g as f64 * 1.7).sin();
            for (kt, ka, _) in knots.iter().copied() {
                // deflect around the knots
                let da = modulo(a - ka + PI, 2.0 * PI) - PI;
                let w = (-((t - kt) / 0.06).powi(2)).exp() * (-(da / 0.5).powi(2)).exp();
                a += 0.45 * w * (if da >= 0.0 { 1.0 } else { -1.0 });
            }
            if let Some(q) = f.surface_point(ctr(t), sd * a.cos() + nn * a.sin(), 4.0) {
                pts.push(q);
            }
        }
        for (p0, p1) in pts.windows(2).map(|w| (w[0], w[1])) {
            f.sub(Cone(p0, p1, rg, rg), 0.03);
        }
    }
    // rope-bound grip
    let grip = bb + ax * 2.3;
    f.apply_each(&biped::rope_ops(&[bb + ax * 0.8, bb + ax * 3.9], cfg.pick(0.33, 0.62), 2.6));
    // a river stone wedged into the split crown and lashed down with crossing cords
    let st_c = tt + ax * (rh * 1.35);
    let ms = basis(ax, sd) * rot(0.0, 0.0, 25.0);
    let mut stone: Box<dyn Prim> = Box::new(Ellipsoid(st_c, v(rh * 2.8, rh * 2.2, rh * 1.75), ms));
    for (da, dt, cut) in [
        (0.3_f64, 0.9_f64, 0.8_f64),
        (2.4, 0.5, 0.78),
        (4.3, 0.8, 0.8),
        (1.4, -0.3, 0.84),
        (3.4, -0.2, 0.82),
        (5.3, 0.3, 0.8),
        (0.9, 3.0, 0.72),
        (3.9, 2.0, 0.75),
    ] {
        // knapped facets
        let d = (sd * da.cos() + nn * da.sin() + ax * dt).unit();
        let e = ms.inv(d);
        // ellipsoid extent along d
        let reach = 1.0 / e.zip(v(2.8, 2.2, 1.75) * rh, |a, b| a / b).len();
        stone = Box::new(Inter(stone, Plane(st_c + d * reach * cut, d), 0.04));
    }
    f.add(stone, 0.1);
    for a0 in [0.0_f64, PI / 2.0] {
        // two cords over the top, crossing on the crown
        let d0 = sd * a0.cos() + nn * a0.sin();
        let mut arc = Vec::new();
        for t in linspace(-1.0, 1.0, 11) {
            let ang = t * PI * 0.62;
            if let Some(q) = f.surface_point(st_c - ax * 0.2, (d0 * ang.sin() + ax * ang.cos()).unit(), 4.5) {
                let q = q - (q - st_c).unit() * 0.05;
                if arc.is_empty() || (q - arc[arc.len() - 1]).len() > 0.05 {
                    arc.push(q);
                }
            }
        }
        if arc.len() > 3 {
            f.apply_each(&biped::rope_ops(&arc, cfg.pick(0.3, 0.5), 2.4));
        }
    }
    // binding round the head below the stone, holding the cords
    for t0 in [0.9, 0.95] {
        let ring = biped::rays_points(
            f,
            &linspace(0.0, 2.0 * PI, 18 + 1).take(18).map(|a| (ctr(t0), sd * a.cos() + nn * a.sin())).collect::<Vec<_>>(),
            0.0,
            4.0,
        );
        let ring = ring.iter().copied().map(|(p, _)| p).collect::<Vec<_>>();
        if ring.len() > 8 {
            f.apply_each(&biped::rope_ops(&[&ring[..], &ring[..1]].concat(), cfg.pick(0.3, 0.5), 2.0));
        }
    }
    // croc teeth set edge-out in two rows down the flanks of the head, in pitch, raking toward the tip
    let n_t = cfg.choose(5, 4);
    for side in [1.0, -1.0] {
        for j in 0..n_t {
            let t = 0.6 + 0.26 * j as f64 / (n_t as f64 - 1.0);
            let a = (if side > 0.0 { 0.0 } else { PI }) + 0.35 * (j as f64 * 1.9).sin();
            let d = sd * a.cos() + nn * a.sin();
            let Some(q) = f.surface_point(ctr(t), d, 4.0) else { continue };
            let ln = (0.95 + 0.25 * modulo(j as f64 * 3.0 + if side > 0.0 { 1.0 } else { 0.0 }, 3.0) / 2.0) * cfg.pick(1.0, 1.15);
            f.add(Ellipsoid(q, v(0.42, 0.3, 0.16), basis(d, ax)), 0.12); // pitch
            let mid = q + (d + ax * 0.15).unit() * ln * 0.55;
            let tip = mid + (d + ax * 0.6).unit() * ln * 0.5;
            f.add(Cone(q - d * 0.3, mid, cfg.r_feature(0.33), cfg.r_feature(0.22)), 0.05);
            f.add(Cone(mid, tip, cfg.r_feature(0.22), cfg.tip(0.08)), 0.02);
        }
    }
    (grip, tt)
}

/// Domed turtle-shell shield centred at c, facing nrm: shell of ~1 mm, scute grooves with growth
/// rings, marginal scutes round the rim, a lashing cord along the rim and a hanging charm.
fn turtle_shield(cfg: &Cfg, f: &mut Field, c: V3, nrm: V3, up: V3, [a, b]: [f64; 2], dome: f64) -> V3 {
    let nrm = nrm.unit();
    let upv = (up - nrm * up.dot(nrm)).unit();
    let sdv = upv.cross(nrm);
    let mm = M3([sdv, upv, nrm]); // local x: side, y: up, z: out
    let ll = |q: V3| c + mm * q;
    let th = cfg.pick(1.15, 1.3);
    let outer = Ellipsoid(ll(v(0.0, 0.0, 0.0)), v(a, b, dome), mm);
    let inner = Ellipsoid(ll(v(0.0, 0.0, -th)), v(a - th * 0.7, b - th * 0.7, dome), mm);
    let shell = Inter(Diff(outer, inner, 0.1), Plane(ll(v(0.0, 0.0, -0.35)), (-nrm).unit()), 0.15);
    f.add(shell, 0.1);
    // thick rim
    f.add(
        Inter(
            Ellipsoid(ll(v(0.0, 0.0, -0.2)), v(a + 0.25, b + 0.25, 0.75), mm),
            Plane(ll(v(0.0, 0.0, -0.55)), (-nrm).unit()),
            0.1,
        ),
        0.15,
    );
    // scute pattern: projected onto the dome along -nrm
    let on_dome = |f: &Field, x: f64, y: f64, lift: f64| {
        let p = f.surface_point(ll(v(x, y, -0.2)), nrm, dome + 1.5);
        p.map(|p| p + nrm * lift)
    };
    let gr = cfg.pick(0.12, 0.17);
    let ys = [-b * 0.62, -b * 0.22, b * 0.22, b * 0.62];
    let edges = [-0.9, -0.62, -0.22, 0.22, 0.62, 0.9].map(|y| b * y);
    let mut lines = Vec::new();
    // vertebral scutes: a central column of hexagons
    let hw = a * 0.28;
    for (y0, y1) in edges.windows(2).map(|w| (w[0], w[1])) {
        lines.push(vec![[-hw, y0 + 0.2], [-hw * 1.15, (y0 + y1) / 2.0], [-hw, y1 - 0.2]]);
        lines.push(vec![[hw, y0 + 0.2], [hw * 1.15, (y0 + y1) / 2.0], [hw, y1 - 0.2]]);
    }
    for y in ys.iter().copied() {
        lines.push(vec![[-hw, y - 0.2], [0.0, y + 0.25], [hw, y - 0.2]]);
    }
    // costal scutes: from the vertebral column out to the margin
    for sx in [-1.0, 1.0] {
        for y in [-b * 0.45, 0.0, b * 0.45] {
            lines.push(vec![[sx * hw * 1.1, y], [sx * a * 0.55, y + 0.15], [sx * a * 0.78, y + 0.1]]);
        }
    }
    // margin: an inner oval and radial ticks to the rim (marginal scutes)
    let oval = linspace(0.0, 2.0 * PI, 29).map(|t| [a * 0.8 * t.cos(), b * 0.84 * t.sin()]).collect::<Vec<_>>();
    lines.push(oval);
    for t in linspace(0.0, 2.0 * PI, 17).take(16) {
        lines.push(vec![[a * 0.8 * t.cos(), b * 0.84 * t.sin()], [a * 0.98 * t.cos(), b * 0.98 * t.sin()]]);
    }
    for ln in lines.iter() {
        let mut pp = Vec::new();
        for &[x, y] in ln {
            let p = on_dome(f, x, y, 0.0);
            if let Some(p) = p {
                pp.push(p);
            }
        }
        for (p0, p1) in pp.windows(2).map(|w| (w[0], w[1])) {
            f.sub(Cone(p0, p1, gr, gr), 0.04);
        }
    }
    if !cfg.fdm {
        // growth rings inside the vertebral and costal scutes
        let mut cen = edges.windows(2).map(|w| (w[0], w[1])).map(|(y0, y1)| [0.0, (y0 + y1) / 2.0]).collect::<Vec<_>>();
        cen.extend(
            [-1.0, 1.0]
                .into_iter()
                .flat_map(|sx| [-b * 0.22, b * 0.22].into_iter().map(move |y| [sx * a * 0.5, y]))
                .collect::<Vec<_>>(),
        );
        for [cx, cy] in cen {
            for rr in [0.45, 0.8] {
                let ring = linspace(0.0, 2.0 * PI, 13)
                    .map(|t| on_dome(f, cx + rr * 0.9 * t.cos(), cy + rr * 0.75 * t.sin(), 0.0))
                    .collect::<Vec<_>>();
                let ring = ring.into_iter().flatten().collect::<Vec<_>>();
                for (p0, p1) in ring.windows(2).map(|w| (w[0], w[1])) {
                    f.sub(Cone(p0, p1, 0.06, 0.06), 0.02);
                }
            }
        }
    }
    // lashing cord round the rim: short stitches over the edge
    for t in linspace(0.0, 2.0 * PI, 23).take(22) {
        let p0 = ll(v((a + 0.05) * t.cos(), (b + 0.05) * t.sin(), -0.15));
        let p1 = on_dome(f, (a - 0.45) * t.cos(), (b - 0.45) * t.sin(), -0.05);
        if let Some(p1) = p1 {
            f.add(Cone(p0, p1, cfg.r_feature(0.2), cfg.r_feature(0.2)), 0.06);
        }
    }
    // charm: cord from the lower rim, a bead and a feather
    let a0 = ll(v(a * 0.35, -b * 0.95, 0.3));
    let a1 = a0 - upv * 1.6 + nrm * 0.25;
    biped::tube_even(f, &[a0, a1], cfg.r_feature(0.18), 0.03, false);
    f.add(Sphere(a1, cfg.r_feature(0.38)), 0.04);
    let (q0, q1) = (a1 - upv * 0.2, a1 - upv * 2.4 + sdv * 0.35 + nrm * 0.25);
    f.add(FlatCone::new(q0, q1, 0.45, cfg.r_feature(0.2), cfg.pick(0.85, 1.05), sdv).rounded(0.15), 0.05);
    biped::tube_even(f, &[q0, q1 + upv * 0.2], cfg.r_feature(0.15), 0.03, false); // quill
    ll(v(0.0, 0.0, -th))
}

/// Strap leaf along pts: flat blade tapering from half width w0 to w1, broad side facing `face`.
fn blade_ops(pts: &[V3], w0: f64, w1: f64, t: f64, face: V3, k: f64) -> Vec<Op> {
    let pp = spline(pts, 4);
    let n = pp.len();
    let ws = (0..n).map(|i| w0 + (w1 - w0) * (i as f64 / (n as f64 - 1.0)).powf(1.3)).collect::<Vec<_>>();
    let mut ops = Vec::new();
    for i in 0..n - 1 {
        let tg = pp[i + 1] - pp[i];
        let mut side = tg.cross(face);
        if side.len() < 1e-06 {
            side = tg.cross(v(1.0, 0.0, 0.0));
        }
        ops.push(add(FlatCone::new(pp[i], pp[i + 1], ws[i], ws[i + 1], t, side).rounded((t * 0.3).min(0.15)), k));
    }
    ops
}

/// Reed bed: tapering, gently bowed stems, some topped by cattail heads with a spike, others
/// ending in fine points; strap leaves sheathing the stems and arching out, one bent over.
fn reed_clump_ops(cfg: &Cfg, c: [f64; 2], hh: f64, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed + 5);
    let c = v(c[0], c[1], hh);
    let mut ops = vec![add(Ellipsoid(c + v(0.0, 0.0, -0.35), v(2.6, 2.1, 0.75), rot(0.0, 0.0, 30.0)), 0.3)]; // mud hummock
    let t_leaf = cfg.pick(0.72, 1.1);
    let stems = vec![
        ([0.5, 1.0], 9.4, true),
        ([-0.6, -0.1], 8.0, true),
        ([1.2, -0.7], 6.6, false),
        ([-1.3, 1.3], 7.3, false),
        ([0.1, -1.4], 5.4, true),
        ([-1.7, -0.9], 4.8, false),
    ];
    for (j, ([dx, dy], ln, cattail)) in stems.iter().copied().enumerate() {
        let b0 = c + v(dx, dy, -0.3);
        let lean_r = v(dx * 0.07 + rng.uniform(-0.08, 0.08), dy * 0.05 + rng.uniform(-0.05, 0.1), 1.0).unit();
        let bow = (lean_r.cross(v(0.0, 0.0, 1.0)) + v(0.0, 0.0, 0.001)).unit() * rng.uniform(-0.5, 0.5);
        let pts = [0.0, 0.35, 0.7, 1.0].into_iter().map(|t| b0 + lean_r * ln * t + bow * (t * t)).collect::<Vec<_>>();
        let pp = spline(&pts, 4);
        let m = pp.len();
        let r_tip = cfg.r_feature(0.3);
        let rs =
            (0..m).map(|i| cfg.r_feature(0.58) + (r_tip - cfg.r_feature(0.58)) * i as f64 / (m as f64 - 1.0)).collect::<Vec<_>>();
        for i in 0..m - 1 {
            ops.push(add(Cone(pp[i], pp[i + 1], rs[i], rs[i + 1]), 0.05));
        }
        let ax = (pp[pp.len() - 1] - pp[pp.len() - 2]).unit();
        if cattail {
            // brown velvet head just below the tip, a bare spike above
            let h0 = pp[pp.len() - 1] - ax * (1.3 + 0.2 * (j % 2) as f64);
            let hl = 2.0 + 0.4 * rng.unit();
            ops.push(add(Cone(h0 - ax * hl, h0 - ax * 0.25, cfg.r_feature(0.72), cfg.r_feature(0.7)), 0.1));
            ops.push(add(Cone(h0 - ax * 0.3, h0, cfg.r_feature(0.6), cfg.r_feature(0.3)), 0.08)); // rounded shoulder
            ops.push(add(Cone(h0, h0 + ax * 1.3, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05));
        }
        // sheathing leaves from the stem foot
        for kk in 0..(if j < 4 { 2 } else { 1 }) {
            let a = if kk > 0 { rng.uniform(0.0, 2.0 * PI) } else { dy.atan2(dx) + 0.6 };
            let mut o = v(a.cos(), a.sin(), 0.0);
            let rad = v(c[0], c[1], 0.0) / c[0].hypot(c[1]);
            if o.dot(rad) > 0.0 {
                // keep the leaves over the base: swing outward ones round
                o = (o - rad * (o.dot(rad) + 0.2)).unit();
            }
            let ll = rng.uniform(5.5, 8.0);
            let droop = kk == 1 && [0, 3].contains(&j);
            let zz = v(0.0, 0.0, 1.0);
            let mut lp = vec![
                b0,
                b0 + zz * ll * 0.35 + o * 0.15,
                b0 + zz * ll * 0.68 + o * ll * 0.2,
                b0 + zz * ll * (if droop { 0.62 } else { 0.9 }) + o * ll * (if droop { 0.5 } else { 0.38 }),
            ];
            if droop {
                // bent over, tip hanging
                lp.push(lp[lp.len() - 1] + o * ll * 0.15 - zz * ll * 0.22);
            }
            for q in lp.iter_mut() {
                // stay over the base
                let rq = q[0].hypot(q[1]);
                if rq > 10.6 {
                    (q[0], q[1]) = (q[0] * 10.6 / rq, q[1] * 10.6 / rq);
                }
            }
            ops.extend(blade_ops(&lp, cfg.r_feature(0.75), cfg.r_feature(0.3), t_leaf, o, 0.06));
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 313;
    let diam = 25.0;
    let (_, hhh, _) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.11, 0.115)); // FDM: coarser scales need no finer grid
    let z_at = |x: f64, y: f64, z: f64| v(x, y, hhh + z);
    let (hc, h_r) = (z_at(0.2, -3.4, 27.4), rot(-6.0, 0.0, 8.0));
    // plantigrade, left foot leading; the tail sweeps back and curls round to its left on the base; the right hand cocks the club
    // back over the shoulder, the left forearm is braced behind the shield
    let mut fig = Stance {
        pelvis: (z_at(0.0, 0.9, 13.8), rot(14.0, 0.0, 0.0)),
        head: (hc, h_r),
        legs: Pair([[z_at(-2.9, 0.6, 7.6), z_at(-3.1, 2.4, 2.0)], [z_at(2.9, -2.4, 7.8), z_at(3.0, -1.4, 2.0)]]),
        toes: Pair([v(-0.18, -1.0, 0.0), v(0.12, -1.0, 0.0)]),
        ground: hhh + 0.05,
        tail: vec![z_at(0.3, 5.2, 9.6), z_at(1.4, 7.6, 4.6), z_at(3.4, 8.6, 1.45), z_at(6.2, 7.6, 1.0), z_at(8.3, 5.0, 0.95), z_at(8.9, 2.2, 0.9)],
        arms: Pair([[z_at(-6.8, 0.2, 16.4), z_at(-6.4, -2.6, 19.4)], [z_at(6.6, -1.2, 16.6), z_at(4.2, -4.1, 16.0)]]),
    }
    .figure(cfg);
    let arms = fig.arms;
    // club grip: the hand's body goes in before the skin pass so it is scaled too
    let (el_r, wr_r) = (arms[-1.0][1], arms[-1.0][2]);
    let ax_c = v(0.18, 0.62, 0.77).unit();
    let o_r = (v(-1.0, -0.3, 0.2) - ax_c * v(-1.0, -0.3, 0.2).dot(ax_c)).unit();
    let rh = cfg.r_haft(0.62);
    let grip_c = wr_r + (wr_r - el_r).unit() * 0.9 - o_r * (rh + 0.55);
    let [hops, hpost] = club_grip(cfg, grip_c, ax_c, o_r, rh, 1.0);
    fig.ops.extend(hops);
    fig.post.extend(hpost);
    let mut f = fig.skin(cfg, h, seed);
    // hands and the club
    let bb = grip_c - ax_c * 2.3;
    let (_, _tip) = toothed_club(cfg, &mut f, bb, ax_c, v(1.0, -0.2, 0.1), 12.0, seed);
    // hide wrap on the club forearm
    let (e0, e1) = (arms[-1.0][1], arms[-1.0][2]);
    let axw = (e1 - e0).unit();
    let uu = axw.cross(v(0.2, 0.3, 1.0)).unit();
    let vv = axw.cross(uu);
    for t in [0.55, 0.78] {
        let c0 = e0 + (e1 - e0) * t;
        let rg = biped::rays_points(
            &f,
            &arange(0.0, 360.0, 30.0).map(f64::to_radians).map(|a| (c0, uu * a.cos() + vv * a.sin())).collect::<Vec<_>>(),
            0.0,
            3.0,
        );
        if rg.len() > 6 {
            biped::strap(cfg, &mut f, &rg, 0.9, 0.35, 0.08, true, 0, 0.28);
        }
    }
    // shield on the left forearm; the clawed hand closes on the strap behind it
    let (el, wr) = (arms[1.0][1], arms[1.0][2]);
    let fa = (wr - el).unit();
    let mut hl = Vec::new();
    claws::hand(cfg, &mut hl, wr, fa, v(0.0, 1.0, 0.0), 1.25, 10.0, 38.0, 0.9, 30.0);
    f.apply_each(&hl);
    let sh_c = (el + (wr - el) * 0.55) + v(0.3, -2.4, 0.9);
    let back = turtle_shield(cfg, &mut f, sh_c, v(0.32, -1.0, 0.08), v(0.05, 0.1, 1.0), [4.3, 5.2], 1.9);
    // strap to the forearm
    biped::tube_even(&mut f, &[(el + (wr - el) * 0.3) - v(0.0, 0.5, 0.0), back + v(0.0, 0.2, 0.0)], 0.6, 0.25, false);
    fig.loincloth(cfg, &mut f, seed);
    fig.necklace(cfg, &mut f);
    f.floor(hhh - 0.6);
    let top = f.surface_point(hc + h_r * v(0.0, 0.5, 0.25), v(0.0, 0.0, 1.0), 40.0).ok_or("no skin where top belongs")?;
    let head_top = top[2] - hhh;
    let m_body = f.to_solid()?;
    // ground: a clump of reeds and cattails, a fish skeleton, pebbles
    let mut gops = reed_clump_ops(cfg, [-7.3, 5.6], hhh, seed);
    let _rng = Rng::new(seed);
    // fish skeleton: skull, spine, ribs, tail fin
    let (f0, f1) = (v(2.4, -8.6, hhh + 0.35), v(7.6, -6.2, hhh + 0.35));
    let fd = (f1 - f0).unit();
    let fs = v(0.0, 0.0, 1.0).cross(fd);
    // skull
    gops.push(add(Ellipsoid(f0 - fd * 0.4 + v(0.0, 0.0, 0.15), v(1.1, 0.75, 0.55), basis(fd, v(0.0, 0.0, 1.0))), 0.15));
    gops.push(add(Cone(f0, f1, cfg.r_feature(0.33), cfg.r_feature(0.33)), 0.1));
    for t in linspace(0.15, 0.7, 5) {
        let p = f0 + (f1 - f0) * t;
        for sg in [-1.0, 1.0] {
            gops.push(add(
                Cone(p, p + fs * sg * (1.2 - 0.6 * t) - fd * 0.35 + v(0.0, 0.0, -0.1), cfg.r_feature(0.3), cfg.r_feature(0.3)),
                0.05,
            ));
        }
    }
    for sg in [-1.0, 1.0] {
        gops.push(add(
            FlatCone::new(f1, f1 + fd * 1.3 + fs * sg * 0.75, 0.4, 0.35, cfg.pick(0.72, 1.0), v(0.0, 0.0, 1.0)).rounded(0.15),
            0.1,
        ));
    }
    for (x, y, r) in [(-9.0, -5.2, 0.9), (-8.0, -7.0, 0.6), (9.4, -3.4, 0.7), (1.0, 9.8, 0.75), (-3.8, -9.6, 0.6)] {
        gops.push(add(Ellipsoid(v(x, y, hhh - 0.1), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    gf.floor(hhh - 0.6);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&gf.to_solid()?).union(&m_body), &[("head_top", head_top)])
}
