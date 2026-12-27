//! Shambling Mound, Large, 50 mm base: a towering heap of rotting vegetation hauling itself out of a
//! swamp, hunched forward, the right arm (a twisted bundle of vines) raised high with its tendril fingers
//! splayed to strike, the left arm dragging through the muck, knuckles of root pressed into the mud.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, linspace, rot, v};
use crate::kits::common::grain;
use crate::kits::common::largest;
use crate::kits::{bones, parts};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

/// Point on a Bezier curve of any degree (de Casteljau).
fn bezier(ctrl: &[V3], t: f64) -> V3 {
    let mut pp = ctrl.to_vec();
    while pp.len() > 1 {
        pp = pp.windows(2).map(|w| w[0] + (w[1] - w[0]) * t).collect();
    }
    pp[0]
}

/// Bundle of n separate vines twisted round a Bezier centreline (thin core between them) from
/// r_total to r_end; strands listed in peel leave the bundle toward the end and curl away.
fn vine_bundle(
    cfg: &Cfg,
    f: &mut Field,
    ctrl: &[V3],
    r_total: f64,
    n: usize,
    twist: f64,
    r_end: f64,
    k: f64,
    peel: &[usize],
) -> Vec<V3> {
    let ts = linspace(0.0, 1.0, 30).collect::<Vec<_>>();
    let cc = ts.iter().copied().map(|t| bezier(ctrl, t)).collect::<Vec<_>>();
    for j in 0..n {
        let a0 = 2.0 * PI * j as f64 / n as f64;
        let mut pts = Vec::new();
        let mut rs = Vec::new();
        for (i, t) in ts.iter().copied().enumerate() {
            let tg = (cc[(i + 1).min(cc.len() - 1)] - cc[i.saturating_sub(1)]).unit();
            let (u, vv, _) = frame(tg, UP);
            let rr = r_total + (r_end - r_total) * t;
            let a = a0 + twist * 2.0 * PI * t;
            // peeling strands spring free
            let late = if peel.contains(&j) { (t - 0.6_f64).max(0.0) / 0.4 } else { 0.0 };
            let off = 0.72 + 1.2 * late;
            pts.push(cc[i] + (u * a.cos() + vv * a.sin()) * rr * off);
            rs.push(rr * 0.4 * (1.0 - 0.5 * late));
        }
        for (q, r) in pts.windows(2).zip(rs.windows(2)) {
            let (q0, q1, r0, r1): (V3, V3, f64, f64) = (q[0], q[1], r[0], r[1]);
            f.add(Cone(q0, q1, r0.max(cfg.r_feature(0.3)), r1.max(cfg.r_feature(0.3))), k * 0.6);
        }
    }
    for (q, t) in cc.windows(2).zip(ts.iter().copied()) {
        let (q0, q1) = (q[0], q[1]);
        // the thin core the strands wind round
        let rr = r_total + (r_end - r_total) * t;
        f.add(Cone(q0, q1, rr * 0.45, rr * 0.45), 0.3);
    }
    cc
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2718;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.18); // (40 MB at 0.15)
    let at_z = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let (n_a, n_b) = (Arc::new(Noise3::new(4.0, seed)), Arc::new(Noise3::new(1.3, seed + 1)));
    let lumpy = grain([(0.9, &n_a), (0.25, &n_b)]);
    // the heap
    // crown slung forward
    let mut core = vec![
        Ellipsoid(v(0.0, 1.5, at_z(7.5)), v(11.0, 9.5, 8.0), M3::ID),
        Ellipsoid(v(0.0, 0.2, at_z(17.0)), v(9.6, 8.0, 7.0), rot(-10.0, 0.0, 0.0)),
        Ellipsoid(v(0.0, -2.6, at_z(23.5)), v(6.8, 6.0, 5.2), rot(-22.0, 0.0, 0.0)),
        Ellipsoid(v(0.0, -5.6, at_z(26.0)), v(4.6, 4.0, 3.6), rot(-30.0, 0.0, 0.0)),
    ];
    for sx in [-1.0, 1.0] {
        core.push(Ellipsoid(v(sx * 7.6, -0.6, at_z(20.0)), v(4.0, 4.4, 3.8), M3::ID)); // shoulders
    }
    // break the pear: slumped lobes sagging off the flanks, the right shoulder hunched higher
    core.push(Ellipsoid(v(-8.4, 4.6, at_z(5.2)), v(5.0, 4.6, 4.2), rot(0.0, 15.0, 20.0)));
    core.push(Ellipsoid(v(9.6, 5.4, at_z(6.0)), v(4.4, 4.0, 3.6), rot(0.0, -20.0, -15.0)));
    core.push(Ellipsoid(v(5.0, 8.4, at_z(10.5)), v(3.6, 3.2, 3.4), M3::ID));
    core.push(Ellipsoid(v(-7.4, -2.0, at_z(24.0)), v(3.6, 3.4, 3.2), M3::ID));
    let ops = core.into_iter().map(|p| add(Displace(p, lumpy.clone(), 1.2), 2.2)).collect::<Vec<_>>();
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, at_z(36.0)), h);
    f.apply_ops(&ops);
    // dead branches sticking out of the mass, with a fork or two
    for (b0, b1, r0) in [
        (v(3.0, 6.0, at_z(22.0)), v(8.6, 11.2, at_z(30.0)), 0.75),
        (v(-4.0, 5.0, at_z(14.0)), v(-12.4, 9.0, at_z(19.5)), 0.7),
        (v(6.0, 1.0, at_z(17.0)), v(13.0, 3.0, at_z(23.5)), 0.6),
    ] {
        let (b0, b1) = (b0, b1);
        let mid = (b0 + b1) / 2.0 + v(0.0, 0.0, 0.8);
        f.apply_ops(&bones::bezier_tube(b0, mid, b1, r0, cfg.r_feature(0.32), 8, 0.3));
        let fk = b0 + (b1 - b0) * 0.65;
        f.apply_ops(&bones::bezier_tube(
            fk,
            fk + v(0.4, -0.6, 1.2),
            fk + v(0.3, -1.4, 2.4),
            r0 * 0.55,
            cfg.r_feature(0.3),
            5,
            0.12,
        ));
    }
    // the maw under the crown, fringed by root fangs
    let maw = v(0.0, -9.6, at_z(21.0));
    f.sub(Ellipsoid(maw, v(3.2, 2.6, 2.2), rot(-15.0, 0.0, 0.0)), 0.8);
    for i in 0..9 {
        let a = PI * (0.1 + 0.8 * i as f64 / 8.0);
        let top = i % 2 == 0;
        let p0 = maw + v(3.5 * a.cos(), 0.9, (if top { 2.5 } else { -2.5 }) * a.sin()); // rooted in the rim
        let tip = p0 + v(-a.cos() * 0.6, -1.6, (if top { -1.7 } else { 1.5 }) * a.sin() * 0.9);
        if f.sample(p0) > -0.3 {
            continue; // only fangs rooted in solid rim
        }
        f.add(Cone(p0, tip, cfg.r_feature(0.55), cfg.tip(0.12)), 0.15);
    }
    // arms
    let (s_r, s_l) = (v(-8.6, -1.4, at_z(21.0)), v(8.6, -1.0, at_z(19.0)));
    let arm_r = vec![s_r, v(-14.0, -4.0, at_z(24.0)), v(-14.4, -9.0, at_z(29.5)), v(-11.2, -12.4, at_z(31.0))];
    let arm_l = vec![s_l, v(14.2, -2.0, at_z(15.0)), v(15.4, -7.0, at_z(6.0)), v(14.4, -10.4, at_z(1.6))];
    let cr = vine_bundle(cfg, &mut f, &arm_r, 2.6, 5, 1.2, 1.7, 0.15, &[1]);
    let cl = vine_bundle(cfg, &mut f, &arm_l, 2.8, 5, 1.0, 2.0, 0.15, &[2, 4]);
    for (_, cc) in [(s_r, &cr), (s_l, &cl)] {
        // mossy cuff where the arm leaves the body
        f.add(Displace(Ellipsoid(cc[3], v(3.2, 3.2, 3.0), M3::ID), lumpy.clone(), 1.0), 1.2);
    }
    // raised hand: six hooked tendril fingers splaying forward and up
    let h_r = cr[cr.len() - 1];
    let d_r = (cr[cr.len() - 1] - cr[cr.len() - 4]).unit();
    let (u, vv, _) = frame(d_r, UP);
    for j in 0..6 {
        let a = 2.0 * PI * j as f64 / 6.0 + 0.3;
        let side = u * a.cos() + vv * a.sin();
        let p1 = h_r + d_r * 2.0 + side * 1.6;
        let p2 = p1 + d_r * 1.6 + side * 1.4 - v(0.0, 0.0, 0.6);
        f.apply_ops(&bones::bezier_tube(h_r, p1, p2, 0.75, cfg.tip(0.15), 10, 0.2));
    }
    // dragging hand: root knuckles pushed into the mud
    let h_l = cl[cl.len() - 1];
    for j in 0..5 {
        let a = PI * (0.9 + 1.2 * j as f64 / 4.0);
        let d = v(a.cos(), a.sin(), 0.0);
        let p2 = v(h_l[0], h_l[1], at_z(0.2)) + d * 2.8 + v(0.0, -1.0, 0.0);
        f.apply_ops(&bones::bezier_tube(h_l, h_l + d * 1.4 + v(0.0, -0.8, 0.4), p2, 0.8, cfg.r_feature(0.4), 9, 0.25));
    }
    // vines running over the body, with leaves
    for _ in 0..120 {
        let cen = v(0.0, 0.5, at_z(rng.uniform(4.0, 19.0))); // down over the lower heap too
        let a0 = rng.uniform(0.0, 2.0 * PI);
        let el0 = rng.uniform(-1.0, 1.35);
        let da = rng.uniform(-1.6, 1.6);
        let de = rng.uniform(-0.9, 0.6);
        let mut pts = Vec::new();
        for t in linspace(0.0, 1.0, 14) {
            let (a, el) = (a0 + da * t, el0 + de * t);
            let d = v(a.cos() * el.cos(), a.sin() * el.cos(), el.sin());
            let Some(p) = f.surface_point(cen, d, 24.0) else { break };
            pts.push(p + (p - cen) / (p - cen).len().max(1e-06) * 0.05);
        }
        if pts.len() < 4 {
            continue;
        }
        let r0 = rng.uniform(0.38, 0.62);
        for (q0, q1) in pts.windows(2).map(|w| (w[0], w[1])) {
            if (q1 - q0).len() > 4.0 {
                break;
            }
            f.add(Cone(q0, q1, cfg.r_feature(r0), cfg.r_feature(r0 * 0.92)), 0.15);
        }
        for q in pts[2..].iter().copied().step_by(4) {
            // a small leaf every few segments
            let nrm = (q - cen).unit();
            let tg = nrm.cross(rng.normal3(0.0, 1.0)).unit();
            f.add(Ellipsoid(q + nrm * 0.12 + tg * 0.55, v(0.55, 1.1, cfg.pick(0.34, 0.5)), M3([tg.cross(nrm), tg, nrm])), 0.1);
        }
    }
    // roots spreading from the foot of the heap into the mud
    for j in 0..11 {
        let a = 2.0 * PI * j as f64 / 11.0 + rng.uniform(-0.2, 0.2);
        let d = v(a.cos(), a.sin(), 0.0);
        let Some(p) = f.surface_point(v(0.0, 1.5, at_z(2.0)), d, 20.0) else { continue };
        let p0 = p - d * 0.6;
        let p2 = v(p[0], p[1], at_z(0.15)) + d * rng.uniform(2.5, 4.5) + d.cross(v(0.0, 0.0, 1.0)) * rng.uniform(-1.0, 1.0);
        f.apply_ops(&bones::bezier_tube(
            p0,
            (p0 + p2) / 2.0 + v(0.0, 0.0, 0.6),
            p2,
            cfg.r_feature(0.7),
            cfg.r_feature(0.35),
            7,
            0.25,
        ));
    }
    // moss and slime hanging from the overhangs
    let cen = v(0.0, 0.5, at_z(13.0));
    for _ in 0..70 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let el = rng.uniform(-0.55, 0.25);
        let d = v(a.cos() * el.cos(), a.sin() * el.cos(), el.sin());
        let o = cen + v(0.0, 0.0, rng.uniform(2.0, 10.0));
        let Some(p) = f.surface_point(o, d, 24.0) else { continue };
        if p[2] < at_z(4.0) {
            continue;
        }
        if (p - maw).len() < 6.0 {
            continue; // keep the maw clear of hanging moss
        }
        let ln = rng.uniform(2.0, 5.5);
        let p0 = p - d * 0.25;
        let mut p2 = p0 + v(rng.uniform(-0.4, 0.4), rng.uniform(-0.4, 0.4), -ln);
        if p2[2] < at_z(0.6) {
            p2[2] = at_z(0.6);
        }
        f.apply_ops(&bones::bezier_tube(
            p0,
            (p0 + p2) / 2.0 + d * 0.4,
            p2,
            cfg.r_feature(rng.uniform(0.5, 0.75)),
            cfg.tip(0.14),
            7,
            0.2,
        ));
    }
    for cc in [&cr, &cl] {
        // moss hanging off the arms
        for t in [0.3, 0.45, 0.6, 0.75] {
            let q = cc[(t * (cc.len() as f64 - 1.0)) as usize] - v(0.0, 0.0, 1.4);
            let mut p2 = q + v(rng.uniform(-0.3, 0.3), rng.uniform(-0.3, 0.3), -rng.uniform(2.0, 3.5));
            p2[2] = p2[2].max(at_z(0.6));
            f.apply_ops(&bones::bezier_tube(q + v(0.0, 0.0, 0.6), (q + p2) / 2.0, p2, cfg.r_feature(0.6), cfg.tip(0.14), 6, 0.2));
        }
    }
    // fungi: bracket shelves up the left flank, small caps on the crown
    for (i, [zz, a]) in [[9.0_f64, 0.35_f64], [11.5, 0.5], [13.8, 0.3], [16.0, 0.55]].into_iter().enumerate() {
        let d = v(a.cos(), -a.sin(), 0.0);
        let Some(p) = f.surface_point(v(0.0, 0.5, at_z(zz)), d, 20.0) else { continue };
        let w = 2.2 - 0.3 * i as f64;
        let rr = M3([v(0.0, 0.0, 1.0).cross(d), d, v(0.0, 0.0, 1.0)]);
        f.add(Ellipsoid(p + d * w * 0.35, v(w, w * 0.7, cfg.pick(0.55, 0.7)), rr), 0.25);
        f.sub(Cone(p + d * w * 0.4 + v(0.0, 0.0, 0.6), p + d * w * 0.4 + v(0.0, 0.0, 0.75), w * 0.5, w * 0.5), 0.1);
    }
    for q in [v(-1.8, -5.2, 30.0), v(1.6, -4.0, 30.2), v(0.2, -7.2, 29.0), v(2.8, -6.4, 28.6)] {
        let Some(p) = f.surface_point(v(q[0], q[1], at_z(20.0)), v(0.0, 0.0, 1.0), 20.0) else { continue };
        let hgt = rng.uniform(0.9, 1.6);
        f.add(Cone(p - v(0.0, 0.0, 0.3), p + v(0.0, 0.0, hgt), cfg.r_feature(0.6), cfg.r_feature(0.5)), 0.2); // stem
        f.add(Ellipsoid(p + v(0.0, 0.0, hgt + 0.35), v(1.35, 1.35, 0.8), M3::ID), 0.15); // domed cap
        f.sub(Ellipsoid(p + v(0.0, 0.0, hgt - 0.3), v(1.1, 1.1, 0.4), M3::ID), 0.1); // gills hollow under it
        // stem through it
        f.add(Cone(p - v(0.0, 0.0, 0.3), p + v(0.0, 0.0, hgt + 0.3), cfg.r_feature(0.6), cfg.r_feature(0.5)), 0.2);
    }
    // the engulfed victim: a sword hilt and a boot sticking out of the mass
    let st = v(7.6, -7.2, at_z(10.4));
    let sw_dir = v(0.45, -0.75, 0.45).unit();
    // half buried: a hand's breadth of blade, crossguard and hilt out
    let sword = bones::sword(cfg, st - sw_dir * 7.0, sw_dir, 11.0, 20.0);
    f.apply_each(&sword);
    let bt = v(-8.6, -7.6, at_z(4.8)); // thrust further out of the mass
    let bd = v(-0.5, -0.8, -0.2).unit();
    f.add(Cone(bt - bd * 2.5, bt + bd * 1.0, 1.2, 1.1), 0.3); // boot shaft
    f.add(Cone(bt - bd * 0.2, bt + bd * 0.3, 1.32, 1.32), 0.05); // the turned-down cuff
    f.add(
        Ellipsoid(bt + bd * 1.4 + v(0.0, 0.0, -0.9), v(0.95, 1.8, 0.75), M3([bd.cross(v(0.0, 0.0, 1.0)), bd, v(0.0, 0.0, 1.0)])),
        0.3,
    );
    f.add(Cone(bt + bd * 0.9 + v(0.0, 0.0, -1.4), bt + bd * 0.4 + v(0.0, 0.0, -1.4), 0.85, 0.8), 0.1); // heel
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let tp = f.surface_point(v(0.0, -3.0, at_z(20.0)), v(0.0, 0.0, 1.0), 20.0).ok_or("no skin where tp belongs")?;
    let head_top = tp[2] - hh;
    let m_fig = largest(f.to_solid()?); // safeguard: drop any leaf or moss tip the mesher leaves floating (none at print quality)
    // swamp floor
    let mut gops = Vec::new();
    let pc = [-12.0, -13.0];
    let p_r = rot(0.0, 0.0, 25.0);
    gops.push(add(Ellipsoid(v(pc[0], pc[1], at_z(0.25)), v(7.4, 5.0, 0.55), p_r), 0.6)); // a raised rim of mud round it
    gops.push(sub(Ellipsoid(v(pc[0], pc[1], at_z(0.62)), v(6.4, 4.1, 0.4), p_r), 0.3)); // the pool, sunk into it
    gops.push(add(Cuboid(v(pc[0], pc[1], at_z(0.12)), v(6.0, 3.7, 0.18), 0.6, p_r), 0.0)); // flat, still water
    for rrr in [1.2, 2.0] {
        // rings spreading from a drip
        gops.push(add(Ellipsoid(v(-10.4, -12.0, at_z(0.3)), v(rrr, rrr * 0.8, 0.1), M3::ID), 0.0));
        gops.push(sub(Ellipsoid(v(-10.4, -12.0, at_z(0.34)), v(rrr - 0.3, rrr * 0.8 - 0.3, 0.12), M3::ID), 0.0));
    }
    gops.push(add(Ellipsoid(v(-12.6, -13.4, at_z(0.42)), v(1.9, 1.7, 0.12), M3::ID), 0.0)); // lily pad
    gops.push(sub(Cuboid(v(-11.6, -13.4, at_z(0.45)), v(0.9, 0.08, 0.3), 0.0, rot(0.0, 0.0, 30.0)), 0.03)); // its notch
    for (cx, cy, n) in [(15.0, 9.0, 9), (-16.0, 6.0, 8), (3.0, 18.0, 7), (17.0, -9.0, 6)] {
        for j in 0..n {
            let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 1.4));
            let p0 = v(cx + r * a.cos(), cy + r * a.sin(), at_z(-0.2));
            let ln = rng.uniform(4.0, 8.0);
            let lean = v(rng.uniform(-0.25, 0.25), rng.uniform(-0.25, 0.25), 1.0);
            let p2 = p0 + lean.unit() * ln;
            gops.extend(bones::bezier_tube(
                p0,
                (p0 + p2) / 2.0 + v(0.2, 0.0, 0.0),
                p2,
                cfg.r_feature(0.42),
                cfg.r_feature(0.3),
                6,
                0.1,
            ));
            if j % 3 == 0 {
                // cattail head
                gops.push(add(Cone(p2 - lean.unit() * 0.4, p2 + lean.unit() * 1.6, 0.6, 0.55), 0.2));
                gops.push(add(
                    Cone(p2 + lean.unit() * 1.6, p2 + lean.unit() * 2.4, cfg.r_feature(0.22), cfg.r_feature(0.22)),
                    0.05,
                ));
            }
        }
    }
    gops.extend(parts::small_skull(cfg, v(10.0, -16.0, at_z(0.9)), 30.0, -20.0, 15.0, 1.0, false, None));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.1), 0.6);
    ground.within(r_top - 0.5);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
