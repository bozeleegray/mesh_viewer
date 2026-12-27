//! Bandit (crossbow) (#57), Medium, 25 mm base: a bandit crossbowman taking aim, left foot forward, the crossbow's
//! butt braced in the right shoulder, the right hand on the wrist of the stock with a finger by the trigger lever,
//! the left hand under the fore-stock, and the head tilted onto the stock to sight along the bolt.
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{basis, linspace, rot, v, Pair, M3, UP, V3};
use crate::kits::bandit;
use crate::kits::garb::cloth_noise;
use crate::kits::limbs::{chain, chain_even};
use crate::kits::pose::{add_ring, add_strap, sleeve_folds, solve_pose, surface_ring, torso_ops, Joints, Pose};
use crate::kits::prims::{Blade, Inter, Plane, Skirt};
use crate::sdf::{add, ops_bounds, rod, sub, Cone, Cuboid, Ellipsoid, Field, Op, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

const CROWN: f64 = 30.7;

fn aim() -> V3 {
    v(0.03, -1.0, 0.0).unit()
}

/// Joints, the ground under the boots and the butt of the crossbow, in the pocket of the right shoulder.
fn stance(top: f64) -> (Joints, f64, V3) {
    let s = 1.07;
    let g = top - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.0, 1.5, 0.0),
        pelvis_rot: v(2.0, 0.0, -16.0),
        chest_rot: v(6.0, 0.0, -14.0),
        head_rot: v(13.0, -15.0, 26.0),
        ankle: Pair([v(-2.6, 4.0, za), v(2.2, -1.6, za)]),
        toe: Pair([v(-0.75, -0.65, 0.0), v(0.1, -1.0, 0.0)]),
        knee_pole: Pair([v(-0.6, -0.8, 0.0), v(0.2, -1.0, 0.0)]),
        hand: Pair([v(-3.0, -5.0, top + 22.0), v(2.0, -7.0, top + 22.0)]),
        elbow_pole: Pair([v(-1.0, 0.2, -0.5), v(0.3, 0.0, -1.0)]),
        ..Pose::default()
    };
    let j0 = solve_pose(&p);
    p.pelvis = v(0.0, 1.5, top + CROWN - (j0.crown[2] - j0.pelvis[2]));
    let butt = solve_pose(&p).sh[-1.0] + v(1.05, -1.25, 0.55) * s;
    p.hand = Pair([butt + aim() * 2.3 * s - UP * 0.5 * s, butt + aim() * 5.5 * s - UP * 0.75 * s]);
    (solve_pose(&p), g, butt)
}

/// Crossbow from the butt along the aim: (body, details).
fn crossbow_ops(cfg: &Cfg, butt: V3, s: f64) -> (Vec<Op>, Vec<Op>) {
    let a = aim();
    let w = a.cross(UP); // toward the bandit's right
    let m = M3([w, UP, a]); // box frame: x side, y up, z along the aim
    let p = |along: f64, up: f64, side: f64| butt + a * along * s + UP * up * s + w * side * s;
    let block = |along: f64, up: f64, e: V3, round: f64| Cuboid(p(along, up, 0.0), e * s, round * s, m);
    let mut ops = vec![
        add(block(1.0, -0.15, v(0.5, 1.0, 1.0), 0.35), 0.0),       // flared butt
        add(block(3.4, 0.15, v(0.42, 0.55, 2.2), 0.25), 0.35 * s), // stock
        add(block(6.3, 0.2, v(0.5, 0.6, 1.0), 0.22), 0.25 * s),    // tiller head
        add(block(0.05, -0.15, v(0.58, 1.08, 0.12), 0.08), 0.05),  // butt plate
    ];
    let mut det = vec![sub(rod(p(3.6, 0.78, 0.0), p(7.4, 0.86, 0.0), 0.17 * s), 0.05)]; // bolt groove
                                                                                        // prod: steel bow across the front, curving back to the tips; a flat bar of two stacked tubes
    let prod = [-3.9, 3.9].map(|x| linspace(0.0, 1.0, 9).map(|t| p(6.9 + 1.1 * t * t, 0.35, x * t)).collect::<Vec<_>>());
    let rp: Vec<f64> = linspace(0.0, 1.0, 9).map(|t| (0.36 - 0.1 * t).max(0.26) * s).collect();
    for dz in [-0.22, 0.22] {
        for half in &prod {
            let line: Vec<V3> = half.iter().zip(linspace(1.0, 0.35, 9)).map(|(&q, t)| q + UP * dz * s * t).collect();
            ops.extend(chain(&line, &rp, 0.12));
        }
    }
    let tips = [prod[0][8], prod[1][8]];
    for q in tips {
        ops.push(add(Ellipsoid(q, v(0.3, 0.4, 0.3) * s, m), 0.06)); // tip nocks
    }
    ops.push(add(block(1.6, -0.75, v(0.46, 0.45, 0.9), 0.3), 0.4 * s)); // deeper butt (shoulder stock)
    ops.push(add(Ellipsoid(p(2.0, 0.65, 0.42), v(0.25, 0.45, 1.2) * s, m), 0.2 * s)); // cheek rest
    for k in 0..3 {
        det.push(add(block(6.6 + 0.28 * k as f64, 0.25, v(0.62, 0.72, 0.09), 0.08), 0.04));
        // lashing turns
    }
    // string drawn back to the nut
    let nut = p(4.0, 0.8, 0.0);
    for q in tips {
        det.push(add(rod(q, nut, cfg.r_feature(0.3) * s), 0.04));
    }
    det.push(add(rod(p(4.0, 0.72, -0.45), p(4.0, 0.72, 0.45), cfg.r_feature(0.33) * s), 0.06));
    // bolt in the groove: shaft, pointed head, two fletching vanes
    det.push(add(rod(p(4.25, 0.92, 0.0), p(8.2, 0.95, 0.0), cfg.r_feature(0.31) * s), 0.04));
    det.push(add(Cone(p(8.2, 0.95, 0.0), p(9.1, 0.97, 0.0), cfg.r_feature(0.45) * s, cfg.tip(0.1) * s), 0.04));
    let vane = cfg.pick(0.6, 1.0);
    det.push(add(Blade::new(&[p(4.35, 1.1, 0.0), p(5.5, 1.1, 0.0)], &[0.36 * s, 0.12 * s], vane, w), 0.04));
    det.push(add(Blade::new(&[p(4.35, 0.92, -0.18), p(5.5, 0.92, -0.18)], &[0.3 * s, 0.1 * s], vane, UP), 0.0));
    // trigger lever under the stock and the stirrup loop ahead of the prod
    det.push(add(Cone(p(2.4, -0.35, 0.0), p(1.3, -1.45, 0.0), cfg.r_haft(0.32) * s, cfg.r_haft(0.26) * s), 0.06));
    let stirrup: Vec<V3> = linspace(0.0, PI, 9).map(|t| p(7.25 + t.sin(), 0.1, 0.85 * t.cos())).collect();
    det.extend(chain_even(&stirrup, cfg.r_haft(0.42) * s, 0.06));
    // iron bands at the tiller head and the butt
    det.push(add(block(5.35, 0.1, v(0.6, 0.72, 0.12), 0.08), 0.04));
    det.push(add(block(0.75, -0.15, v(0.6, 1.1, 0.12), 0.08), 0.04));
    (ops, det)
}

/// Head scarf over the skull, edge across the forehead, knot at the back with two hanging tails: (body, folds).
fn bandana_ops(cfg: &Cfg, jt: &Joints) -> (Vec<Op>, Vec<Op>) {
    let (s, r) = (jt.hs, jt.rh);
    let p = |q: V3| jt.on_head(q);
    let (cc, cr) = (v(0.0, 0.45, 0.55), v(2.07, 2.38, 2.15));
    let skull = |radii: V3| Ellipsoid(p(cc), radii * s, r);
    let (up, fwd) = (r * UP, r * v(0.0, -1.0, 0.0));
    let n = -(up - fwd * 0.6).unit(); // keep the side above the forehead edge and behind it
    let p0 = p(v(0.0, -1.9, 0.62));
    let cap = Inter(skull(cr), Plane(p0, n), 0.05 * s); // cloth pulled close over the hair
    let hem = Inter(Inter(skull(v(2.17, 2.48, 2.25)), Plane(p0, n), 0.04 * s), Plane(p0 + n * 0.3 * s, -n), 0.04 * s);
    let mut ops = vec![add(cap, 0.1 * s), add(hem, 0.06 * s)];
    let knot = p(v(0.35, 2.45, -0.75));
    ops.push(add(Ellipsoid(knot, v(0.55, 0.45, 0.48) * s, r), 0.15 * s));
    // the knot's two loops, pulled flat
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(knot + r * (v(sx * 0.55, 0.15, 0.12) * s), v(0.5, 0.3, 0.34) * s, r * rot(0.0, sx * 25.0, 0.0)), 0.1 * s));
    }
    // tails lie along the back of the neck and the collar, not off the head as stiff paddles
    let t = cfg.pick(0.68, 1.05);
    let nape = jt.neck + jt.rc * (v(0.0, 1.05, 0.1) * jt.s);
    let back = jt.rc * v(0.0, 1.0, 0.0);
    for (dx, len, sw) in [(-0.3, 2.5, -0.35), (0.45, 2.0, 0.45)] {
        let a = knot + r * (v(dx, 0.2, -0.3) * s);
        let e = nape + v(sw, 0.0, 0.0) * s - back * 0.45 * s - UP * (len - 1.6) * s;
        let m = (a + e) * 0.5 - back * 0.55 * s; // sags in against the nape
        ops.push(add(Blade::new(&[a, m, e], &[0.52 * s, 0.62 * s, 0.55 * s], t, back + UP * 0.2), 0.12 * s));
    }
    // soft raised drape lines from the brow back to the knot
    let on_cap = |d: V3| {
        let d = d.unit();
        p(cc + d / d.zip(cr, |a, b| a / b).len()) + r * d * 0.02
    };
    let to_knot = (v(0.35, 2.0, -1.3) - cc).unit();
    let mut det = Vec::new();
    for (i, az) in [-70.0f64, -48.0, -26.0, -6.0, 14.0, 34.0, 56.0, 76.0].into_iter().enumerate() {
        let (sa, ca) = az.to_radians().sin_cos();
        let d0 = v(sa, -0.55 * ca, 0.75 - 0.35 * sa.abs()).unit();
        let pts: Vec<V3> = linspace(0.15, 0.95, 6).map(|u| on_cap(d0 * (1.0 - u) + to_knot * u + UP * 0.25 * (PI * u).sin())).collect();
        if i % 2 == 1 {
            let thin = cfg.r_feature(0.1 * s);
            det.extend(chain(&pts[1..], &[0.05 * s, 0.07 * s, 0.09 * s, thin, thin], 0.1 * s));
        } else {
            det.extend(chain(&pts[2..], &[0.06 * s, 0.1 * s, cfg.r_feature(0.14 * s), cfg.r_feature(0.15 * s)], 0.12 * s));
        }
    }
    (ops, det)
}

/// Quilting, cuffs, collar, toggles, belt, bolt quiver and pouch, laid on the finished jacket.
fn jacket_details(cfg: &Cfg, f: &mut Field, jt: &Joints) {
    let (s, rc, rp) = (jt.s, jt.rc, jt.rp);
    let (up_c, fwd_c) = (rc * UP, rc * v(0.0, -1.0, 0.0));
    // quilting: vertical channels round the body
    for i in 0..12 {
        let a = (-150.0 + 30.0 * i as f64).to_radians();
        let d = rc * v(a.sin(), -a.cos(), 0.0);
        let pts: Vec<V3> = linspace(-4.6, 1.8, 10).filter_map(|z| f.surface_point(jt.chest + up_c * z * s, d, 7.0)).collect();
        for q in pts.windows(2).filter(|q| (q[1] - q[0]).len() < 1.6 * s) {
            f.sub(rod(q[0], q[1], 0.09 * s), 0.06 * s);
        }
    }
    // quilted sleeves: rings
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        for (a, b) in [(sh, el), (el, wr)] {
            for t in linspace(0.25, 0.8, 3) {
                let ring = surface_ring(f, a.lerp(b, t), b - a, UP, 14, -0.02, 3.0, None);
                for i in 0..ring.len() {
                    let (p0, p1) = (ring[i], ring[(i + 1) % ring.len()]);
                    if (p1 - p0).len() < 1.0 * s {
                        f.sub(rod(p0, p1, 0.08 * s), 0.05 * s);
                    }
                }
            }
        }
        f.add(rod(wr.lerp(el, 0.02), wr.lerp(el, 0.12), 1.0 * s), 0.05); // cuff
        sleeve_folds(f, jt.knee[sx], jt.hip[sx], 1.2 * s, 2, s, jt.ankle[sx] - jt.knee[sx]);
    }
    // high collar and front closure toggles
    let collar = surface_ring(f, jt.neck - up_c * 0.3 * s, up_c, fwd_c, 28, 0.0, 4.0, None);
    add_ring(f, &collar, 0.36 * s, true, 0.15);
    let flat = |axis: V3, up: V3| {
        let m = basis(axis, up).0;
        M3([m[0], m[2], m[1]])
    };
    for z in [-2.6, -1.4, -0.2, 1.0] {
        if let Some(q) = f.surface_point(jt.chest + up_c * z * s, fwd_c, 6.0) {
            f.add(Ellipsoid(q, v(0.45, 0.2, 0.15) * s, flat(fwd_c, up_c)), 0.05);
        }
    }
    // belt with buckle
    let wc = jt.pelvis + rp * (v(0.0, 0.0, 1.25) * s);
    let (zp, fp) = (rp * UP, rp * v(0.0, -1.0, 0.0));
    let belt = surface_ring(f, wc, zp, fp, 40, 0.1, 12.0, None);
    add_strap(f, &belt, wc, 0.85 * s, 0.4 * s, true, 0.1, 2.5);
    if let Some(q) = f.surface_point(wc, fp, 6.0) {
        f.add(Cuboid(q + fp * 0.3 * s, v(0.6, 0.55, 0.2) * s, 0.12 * s, flat(fp, zp)), 0.06);
        f.sub(Cuboid(q + fp * 0.5 * s, v(0.34, 0.3, 0.2) * s, 0.06 * s, flat(fp, zp)), 0.04);
    }
    // quiver on the right hip: a leather case angled forward, bolt fletchings showing at its mouth
    let d = rp * v(-1.0, 0.25, 0.0).unit();
    if let Some(q) = f.surface_point(wc - zp * 1.2 * s, d, 8.0) {
        let ax = (zp + rp * v(0.0, 0.45, 0.0)).unit();
        let c = q + d * 0.85 * s;
        let m = basis(ax, d);
        f.add(Cone(c - ax * 2.4 * s, c + ax * 1.6 * s, 0.75 * s, 0.85 * s), 0.15);
        f.add(rod(c + ax * 1.5 * s, c + ax * 1.75 * s, 0.95 * s), 0.05); // rim
        for k in 0..4 {
            let a = 2.0 * PI * k as f64 / 4.0;
            let o = (m.0[0] * a.cos() + m.0[1] * a.sin()) * 0.42 * s;
            f.add(rod(c + ax * 1.6 * s + o, c + ax * 2.6 * s + o, cfg.r_feature(0.3) * s), 0.05);
            let vane = [c + ax * 1.9 * s + o * 1.6, c + ax * 2.6 * s + o * 1.6];
            f.add(Blade::new(&vane, &[0.25 * s, 0.12 * s], cfg.pick(0.6, 1.0), ax.cross(o)), 0.03);
        }
    }
    // pouch on the left
    let d = rp * v(1.0, 0.1, 0.0).unit();
    if let Some(q) = f.surface_point(wc - zp * 0.9 * s, d, 8.0) {
        let m = basis(d, zp);
        let c = q + d * 0.45 * s;
        f.add(Cuboid(c, v(0.75, 0.9, 0.5) * s, 0.32 * s, m), 0.15);
        f.add(Cuboid(c + m.0[1] * 0.5 * s + d * 0.12 * s, v(0.82, 0.4, 0.45) * s, 0.22 * s, m), 0.06);
        f.add(Sphere(c + m.0[1] * 0.22 * s + d * 0.58 * s, 0.17 * s), 0.04);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (seed, diam) = (57, 25.0);
    let (_, top, _) = base_dims(diam);
    let (jt, g, butt) = stance(top);
    let s = jt.s;
    let (mut ops, mut det) = (torso_ops(&jt, 0.0, 1.06), Vec::new());
    ops.extend(bandit::torso_extra_ops(&jt));
    ops.extend(bandit::garment_ops(&jt, 1.04));
    for sx in [-1.0, 1.0] {
        ops.extend(bandit::arm_ops(&jt, sx, 1.22, false));
        ops.extend(bandit::leg_ops(&jt, sx, 1.06));
        let (b, d) = bandit::boot_ops(cfg, &jt, sx, g, 0.5, true, 0.16);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &jt, true, true, 1.0, 0.0, true);
    ops.extend(hb);
    det.extend(hd);
    let (mask, mask_det) = bandit::mask_ops(cfg, &jt, -0.2);
    let (scarf, scarf_det) = bandana_ops(cfg, &jt);
    let pel = jt.pelvis;
    let skirt = || Skirt {
        flare: 0.2,
        open: (0.06, 0.2),
        folds: (0.16, 16.0),
        hem_amp: 0.12,
        vent: 0.1,
        yaw: -16.0,
        ..Skirt::new(v(pel[0], pel[1] - 0.1, 0.0), 3.3 * s, 2.45 * s, pel[2] + 1.1, pel[2] - 3.9 * s, cfg.pick(0.9, 1.15))
    };
    let (mut bow, bow_det) = crossbow_ops(cfg, butt, s);
    bow.extend(bow_det);
    let w = aim().cross(UP);
    bow.extend(bandit::grip_ops(cfg, jt.hand[-1.0] + UP * 0.1 * s, aim(), w + UP * 0.3, 0.5 * s, s, 1.0, 245.0, true));
    bow.extend(bandit::grip_ops(cfg, jt.hand[1.0] + UP * 0.05 * s, -aim(), -UP - w * 0.3, 0.55 * s, s, -1.0, 245.0, true));

    let skirt_box = [add(skirt(), 0.0)];
    let boxes = [&ops[..], &det, &mask, &scarf, &skirt_box, &bow].map(ops_bounds);
    let lo = boxes.iter().map(|b| b.0).fold(V3::splat(f64::MAX), V3::min) - V3::splat(1.2);
    let hi = boxes.iter().map(|b| b.1).fold(V3::splat(f64::MIN), V3::max) + V3::splat(1.2);
    let mut f = Field::new(v(lo[0], lo[1], lo[2].max(top - 1.0)), hi, cfg.vox(0.095));
    f.apply_each(&ops);
    f.add(skirt(), 0.3);
    cloth_noise(&mut f, seed, 0.05, 1.4, &[(jt.head, 2.9 * s)]);
    for part in [&det, &mask, &mask_det] {
        f.apply_each(part);
    }
    bandit::garment_details(cfg, &mut f, &jt, true, 0);
    jacket_details(cfg, &mut f, &jt);
    for part in [&scarf, &scarf_det, &bow] {
        f.apply_each(part);
    }
    f.floor(top - 0.6);
    figure(on_base(cfg, diam, Style::Rocky, seed, &[f.to_solid()?])?, &[("crown", jt.crown[2] - top)])
}
