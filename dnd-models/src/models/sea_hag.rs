//! Sea Hag, Medium, 25 mm base: a withered, fish-like crone of the drowned shallows, hunched on a
//! barnacled tide-rock with one webbed claw raised to cast her dreadful gaze and the other gripping a
//! gnarled driftwood staff hung with shells, her hair a mass of dripping kelp, her rags of netting and
//! weed trailing into a tide pool.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, v, M3, UP, V3};
use crate::kits::common::largest;
use crate::kits::fiend::frame_z;
use crate::kits::membrane::{membrane_ops, polyline};
use crate::kits::parts::bezier_tube_ops;
use crate::kits::pose::{arm, fist, head, leg, torso, Pose, Sides};
use crate::kits::talons::hand;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::collections::BTreeMap;
use std::f64::consts::TAU;

/// A flat, wavy kelp frond along a quadratic Bezier: a ribbon of thin rounded plates of even thickness,
/// rippling side to side, narrowing to a ragged tip, with gas bladders along it. Nearly hard joints along
/// its length (a smooth union of overlapping segments beads a ribbon).
fn kelp_ops(cfg: &Cfg, p0: V3, p1: V3, p2: V3, width: f64, rng: &mut Rng, ns: usize, bladders: bool, hint: V3) -> Vec<Op> {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let t = fp(0.34, 0.62);
    let ts = linspace(0.0, 1.0, ns + 1).collect::<Vec<_>>();
    let pts =
        ts.iter().copied().map(|u: f64| p0 * (1.0 - u).powi(2) + p1 * (2.0 * (1.0 - u) * u) + p2 * (u * u)).collect::<Vec<_>>();
    let ph = rng.uniform(0.0, TAU);
    let mut ops = Vec::new();
    for i in 0..ns {
        let (a, b) = (pts[i], pts[i + 1]);
        let zz = (b - a).unit();
        let xx = if zz.cross(hint).len() > 0.001 { zz.cross(hint).unit() } else { zz.cross(v(1.0, 0.0, 0.0)).unit() };
        // the frond twists gently as it hangs
        let tw = 0.3 * (ph + 1.6 * ts[i]).sin();
        let xr = xx * tw.cos() + zz.cross(xx) * tw.sin();
        let w = (width * (1.0 - fp(0.55, 0.3) * ts[i])).max(t * 1.4) * (0.85 + 0.15 * (ph + 7.0 * ts[i]).sin());
        let c = (a + b) / 2.0 + xr * 0.12 * (ph + 4.0 * ts[i]).sin();
        ops.push(add(
            Cuboid(c, v(w, t, (b - a).len() * 0.5 + 0.4), t * 0.95, M3([xr, zz.cross(xr), zz])),
            if i == 0 { 0.15 } else { 0.1 },
        ));
        if bladders && [ns / 3, 2 * ns / 3].contains(&i) {
            // a gas bladder
            ops.push(add(Sphere(c + zz.cross(xr) * t * 0.6, fp(0.38, 0.5)), 0.05));
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1052;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let h1 = cfg.vox(fp(0.082, 0.088));
    let zs = |z: f64| h + z;
    let mut rng = Rng::new(SEED);
    let rock_c = v(1.0, 2.0, zs(1.0));
    let js = Pose {
        scale: 0.9,
        pelvis: v(0.4, 1.6, zs(11.8)),
        pelvis_rot: v(16.0, 0.0, 6.0),
        chest_rot: v(36.0, 0.0, -6.0),
        head_rot: v(-38.0, 0.0, 10.0),
        span_mul: 0.86,
        head_scale: 1.0,
        leg_mul: 0.9,
        ankle: Sides(v(-2.4, -2.4, zs(3.2)), v(2.8, 2.0, zs(4.0))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.5, -1.0, 0.2), v(0.6, -1.0, 0.2)),
        hand: Sides(v(-5.8, -6.0, zs(13.4)), v(4.4, -5.6, zs(18.6))),
        elbow_pole: Sides(v(-0.8, 0.4, -0.6), v(1.0, 0.4, -0.6)),
        ..Pose::default()
    }
    .solve();
    let s = js.s;
    let rc = js.rc;
    let pc = |q: V3| js.chest + rc * (q * s);
    let mut ops = torso(&js, -0.6, 0.82);
    // hump
    ops.push(add(Ellipsoid(pc(v(0.0, 1.6, 1.6)), v(2.4, 1.8, 2.0) * s, rc), 0.8));
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&js, sx, 0.76, true));
        ops.extend(leg(&js, sx, 0.78));
        let (an, tf) = (js.ankle[sx], js.toe[sx]);
        let sd = tf.cross(UP);
        let fc = an + tf * 0.8 + v(0.0, 0.0, -0.6);
        // webbed foot
        ops.push(add(Ellipsoid(fc, v(1.0, 1.3, fp(0.45, 0.6)), M3([sd, tf, UP])), 0.3));
        for a in [-1.0, 0.0, 1.0] {
            let d = (tf + sd * a * 0.5).unit();
            ops.push(add(Cone(fc + d * 0.8, fc + d * 2.0 + v(0.0, 0.0, -0.2), fp(0.36, 0.5), rf(0.28)), 0.08));
        }
    }
    let (hb, hd) = head(cfg, &js, false, false, 0.9, false);
    ops.extend(hb);
    det.extend(hd);

    // staff in the right fist: twisted driftwood with a crook
    let gh = js.hand[-1.0];
    let sax = v(-0.1, 0.05, 1.0).unit();
    let (fb, fd) = fist(cfg, gh, sax, v(-1.0, 0.0, 0.2).unit(), 0.9);
    ops.extend(fb);
    det.extend(fd);
    let foot = v(gh[0] - 0.5, gh[1] + 0.3, zs(0.2));
    let topst = gh + sax * 7.0;
    let rhh = cfg.r_haft(0.42);
    let pts = linspace(0.0, 1.0, 16)
        .map(|t: f64| foot + (topst - foot) * t + v(0.25 * (t * 14.0).sin(), 0.25 * (t * 11.0).cos(), 0.0))
        .collect::<Vec<_>>();
    for i in 0..(pts.len() - 1) {
        ops.push(add(Cone(pts[i], pts[i + 1], rhh * 1.05, rhh), 0.1));
    }
    // crook
    ops.extend(bezier_tube_ops(topst, topst + v(0.0, -1.8, 1.6), topst + v(0.2, -2.6, 0.0), rhh, rhh * 0.9, 8, 0.1));

    // raised left claw, webbed
    let mut hops = Vec::<Op>::new();
    let wl = js.wrist[1.0];
    let fwd = (js.hand[1.0] - js.elbow[1.0]).unit();
    hops.extend(hand(cfg, wl, fwd, v(0.0, -1.0, 0.3), 1.05, 60.0, 12.0, 1.0));
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, zs(28.0)), h1);
    f.apply_ops(&ops);

    // scaly, barnacle-pocked hide
    let n1 = Noise3::new(0.45, SEED);
    f.ripple(0.4, |p| 0.05 * n1.at(p).abs());
    f.apply_each(&det);
    f.apply_each(&hops);
    // web between the claw fingers: a membrane fan from the wrist
    let sd = fwd.cross(v(0.0, -1.0, 0.3)).unit();
    // spread wide so the webbing reads
    let tips = [-1.0, -0.33, 0.33, 1.0].map(|a: f64| wl + (fwd + sd * a * 0.95).unit() * 3.1);
    for a in 0..3 {
        f.apply_ops(&membrane_ops(
            polyline(&[wl + fwd * 0.6, tips[a]]),
            polyline(&[wl + fwd * 0.6, tips[a + 1]]),
            fp(0.75, 1.0),
            (4, 2),
            0.35,
            0.1,
            v(0.0, -1.0, 0.3),
            0.04,
        ));
    }
    let (hs, rh) = (js.hs, js.rh);
    let e = |q: V3, r: V3| Ellipsoid(js.on_head(q), r * hs, rh);

    // fish-like face: bulging round eyes, wide lipless mouth with needle teeth, gills, fin crest
    // long, wide jaw
    f.add(e(v(0.0, -1.2, -1.6), v(1.5, 1.6, 1.05)), 0.4);
    // a thick upper lip, fish-like
    f.add(e(v(0.0, -2.15, -1.3), v(1.35, 0.38, 0.22)), 0.12);
    // and lower
    f.add(e(v(0.0, -2.1, -1.85), v(1.25, 0.4, 0.22)), 0.12);
    // a wide, gaping fish mouth
    f.sub(e(v(0.0, -2.4, -1.57), v(1.3, 0.55, 0.24)), 0.08);
    for j in 0..6 {
        let x = -0.85 + 0.34 * j as f64;
        f.add(Cone(js.on_head(v(x, -2.2, -1.38)), js.on_head(v(x, -2.3, -1.66)), rf(0.33), rf(0.3)), 0.03);
    }
    for sx in [-1.0, 1.0] {
        // great bulging eyes
        f.add(Sphere(js.on_head(v(sx * 0.95, -1.95, 0.15)), 0.78 * hs), 0.12);
        // a fleshy rim round each
        f.add(Ring(js.on_head(v(sx * 0.98, -2.0, 0.15)), (rh * v(sx * 0.45, -1.0, 0.1).unit()).unit(), 0.72 * hs, rf(0.3)), 0.08);
        // pupil
        f.sub(Sphere(js.on_head(v(sx * 1.08, -2.72, 0.17)), 0.28), 0.04);
        // gill slits
        for j in 0..3 {
            let q = js.neck + rc * v(sx * 1.1, -0.4 + 0.4 * j as f64, -0.2) * s;
            f.sub(Ellipsoid(q, v(0.25, 0.25, 0.8), rc), 0.08);
        }
    }
    // ragged fin crest
    for j in 0..6 {
        let q = js.on_head(v(0.0, -0.8 + 0.7 * j as f64, 2.2 - 0.12 * j as f64 * j as f64 * 0.6));
        let tc = fp(0.3, 0.56);
        // an even-thickness fin plate
        f.add(Cuboid(q + rh * v(0.0, 0.2, 0.4), v(tc, 0.55 * hs, 0.6 * hs), tc * 0.95, rh), 0.12);
    }

    // warts and barnacles crusting the face and shoulders
    for _ in 0..14 {
        let o = rng.choice(&[js.head, js.sh[-1.0], js.sh[1.0], pc(v(0.0, 1.6, 1.6))]);
        let d = (rng.normal3(0.0, 1.0) + v(0.0, -0.3, 0.6)).unit();
        let tp = f.surface_point(o, d, 5.0);
        let Some(tp) = tp else { continue };
        if rng.unit() < 0.5 {
            // a wart
            f.add(Sphere(tp, rng.uniform(0.3, 0.4)), 0.1);
        } else {
            // a barnacle
            f.add(Cone(tp - d * 0.1, tp + d * 0.45, 0.42, fp(0.32, 0.45)), 0.08);
            f.sub(Sphere(tp + d * fp(0.55, 0.75), 0.17), 0.03);
        }
    }

    // kelp hair: flat, wavy fronds with bladders, hanging wet
    for j in 0..10 {
        let a = -1.4 + 2.8 * j as f64 / 9.0;
        let root = js.on_head(v(1.7 * a.sin(), 1.2 * a.cos() * 0.6 + 0.6, 0.9));
        let out = (root - js.head).unit();
        let end = root + out * 1.2 + v(rng.uniform(-0.3, 0.3), rng.uniform(0.0, 0.6), -6.0 - rng.uniform(0.0, 2.0));
        f.apply_ops(&kelp_ops(cfg, root, root + out * 1.4 - UP, end, 0.62, &mut rng, 10, true, out));
    }

    // fishing-net shawl over the hump and kelp rags at the hips
    let mut nodes = BTreeMap::new();
    // a draped mesh of netting over the shoulders and hump: diamond meshes, knotted at the nodes
    for i in 0..9_i32 {
        for j in 0..7_i32 {
            let x = -3.2 + 0.8 * i as f64 + (if j % 2 != 0 { 0.4 } else { 0.0 });
            let zq = 3.0 - 0.75 * j as f64;
            let d = (rc * v(x * 0.28, 1.0, 0.55 - 0.1 * j as f64)).unit();
            let tp = f.surface_point(pc(v(x * 0.85, 0.0, zq)), d, 8.0);
            if let Some(tp) = tp {
                nodes.insert((i, j), tp + d * 0.18);
            }
        }
    }
    let cr = fp(0.27, 0.54);
    for (&(i, j), &q) in &nodes {
        f.add(Sphere(q, rf(0.33)), 0.04); // knot
                                          // cords to the two nodes below, making diamonds
        for next in [(i, j + 1), (if j % 2 != 0 { i + 1 } else { i - 1 }, j + 1)] {
            let Some(&q2) = nodes.get(&next).filter(|q2| (**q2 - q).len() < 2.2) else { continue };
            let sag = (q + q2) / 2.0 - v(0.0, 0.0, 0.12);
            f.add(Cone(q, sag, cr, cr), 0.03);
            f.add(Cone(sag, q2, cr, cr), 0.03);
        }
    }
    // loose ends of net hanging below its edge
    for i in [0, 3, 6, 8] {
        if let Some(&q) = nodes.get(&(i, 6)) {
            f.add(Cone(q, q + v(0.0, 0.2, -1.4), cr, rf(0.3)), 0.03);
        }
    }
    let pel = js.pelvis;
    for j in 0..11 {
        let a = TAU * j as f64 / 11.0;
        let d = js.rp * v(a.sin(), -a.cos(), 0.0);
        let top = pel + d * 2.2 * s;
        let ln = rng.uniform(3.0, 5.0);
        // rags of weed and kelp
        let (mid, end) = (top + d * 0.8 - UP * (ln * 0.5), top + d + v(rng.uniform(-0.5, 0.5), 0.3, -ln));
        f.apply_ops(&kelp_ops(cfg, top, mid, end, 0.75, &mut rng, 8, j % 2 == 0, d));
    }
    // shells and a fish skull hung from the staff
    for t in [0.72, 0.82] {
        let q = foot + (topst - foot) * t + v(0.5, -0.3, 0.0);
        f.add(Cone(q + v(-0.5, 0.3, 0.3), q, rf(0.28), rf(0.28)), 0.05);
        f.add(Ellipsoid(q + v(0.0, 0.0, -0.5), v(0.55, 0.3, 0.55), M3::ID), 0.1);
    }
    f.floor(h - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(js.head, UP, 4.0);
    let head_top = tp.unwrap_or(js.crown)[2] - h;
    let m_fig = largest(f.to_solid()?);

    // tide-rock (textured, with mussel clusters and draped seaweed), a tide pool with flat water, crab, starfish
    let pool = |z: f64| v(-6.0, -6.0, zs(z));
    let lump = |c: V3, r: V3, k: f64| add(Ellipsoid(c, r, M3::ID), k);
    let mut gops = vec![
        lump(rock_c + v(-1.0, -1.0, 0.6), v(4.2, 3.6, 2.8), 0.4),
        lump(rock_c + v(2.2, 1.0, 1.2), v(3.0, 2.8, 3.0), 0.4),
        lump(rock_c + v(0.6, -2.6, 0.0), v(2.0, 1.6, 1.4), 0.3),
        lump(pool(-0.1), v(4.2, 3.4, 0.7), 0.4),                    // the pool's rocky lip
        sub(Ellipsoid(pool(0.55), v(3.5, 2.7, 0.6), M3::ID), 0.25), // its hollow
        lump(pool(-0.45), v(3.4, 2.6, 0.75), 0.2),                  // flat water filling it
    ];
    for r in [1.2, 2.1] {
        // ripples on it
        gops.push(add(Ring(pool(0.3), UP, r, fp(0.32, 0.52)), 0.08));
    }
    // barnacles on the rock
    for _ in 0..14 {
        let d = v(rng.normal(0.0, 1.0), rng.normal(0.0, 1.0), rng.normal(0.0, 1.0).abs() + 0.3).unit();
        let q = rock_c + v(-0.4, -0.2, 0.8) + d.zip(v(4.0, 3.4, 2.8), |a, b| a * b);
        gops.push(add(Cone(q, q + d * 0.5, 0.45, fp(0.3, 0.45)), 0.08));
        gops.push(sub(Sphere(q + d * fp(0.55, 0.75), 0.18), 0.03));
    }
    // mussel clusters clinging low on the rock: blue-black shells in a fan
    for _ in 0..4 {
        let a = rng.uniform(0.0, TAU);
        let bases = rock_c + v(3.6 * a.cos() - 0.5, 3.0 * a.sin(), -0.2);
        for ks in 0..5 {
            let dv = v((a + 0.5 * (ks as f64 - 2.0)).cos(), (a + 0.5 * (ks as f64 - 2.0)).sin(), 0.6).unit();
            gops.push(add(Ellipsoid(bases + dv * 0.7, v(fp(0.32, 0.5), fp(0.32, 0.5), 0.75), frame_z(dv)), 0.06));
        }
    }
    let mut srng = Rng::new(SEED + 4);
    // seaweed goes on after the stone texture, so the noise does not erode it
    let mut wops = Vec::new();
    // seaweed draped over the rock, trailing to the floor
    for _ in 0..4 {
        let a = srng.uniform(0.0, TAU);
        let top = rock_c + v(-0.6 + 2.4 * a.cos(), -0.5 + 2.0 * a.sin(), 3.0);
        let out = v(a.cos(), a.sin(), 0.0).unit();
        wops.extend(kelp_ops(cfg, top, top + out * 2.6 - UP * 0.8, top + out * 4.6 - UP * 3.6, 0.7, &mut srng, 8, true, UP));
    }
    let sc = v(7.0, -6.5, zs(0.3));
    for j in 0..5 {
        let a = TAU * j as f64 / 5.0;
        // starfish
        gops.push(add(Cone(sc, sc + v(1.4 * a.cos(), 1.4 * a.sin(), 0.0), 0.42, fp(0.28, 0.5)), 0.15));
    }
    let cc = v(-8.0, 3.0, zs(0.5));
    // crab
    gops.push(lump(cc, v(1.2, 0.9, 0.5), 0.1));
    for sx in [-1.0, 1.0] {
        gops.push(add(Cone(cc + v(sx * 0.9, -0.6, 0.0), cc + v(sx * 1.4, -1.4, 0.2), rf(0.3), rf(0.3)), 0.08));
        gops.push(lump(cc + v(sx * 1.4, -1.6, 0.25), v(0.45, 0.35, 0.3), 0.06));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(fp(0.082, 0.088)), 0.6);
    // rock texture: pitted, eroded stone
    let nr = Noise3::new(0.9, SEED + 11);
    ground.ripple(0.5, |p| {
        let near = (p[0] - rock_c[0] - 0.5).hypot(p[1] - rock_c[1]) < 5.5;
        if near && p[2] > zs(0.4) {
            0.14 * nr.at(p).abs() - 0.05
        } else {
            0.0
        }
    });
    ground.apply_ops(&wops);
    ground.floor(h - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
