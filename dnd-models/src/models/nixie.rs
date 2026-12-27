//! Nixie, Medium, 25 mm base: the water spirit of Norse and Germanic folklore (Nix, Nøkken, Näcken), who sits by
//! brooks and waterfalls and plays the fiddle so sweetly that his listeners walk into the water and drown. He sits
//! on a boulder in midstream, bare to the waist, head bent over the fiddle, the bow drawn across the strings and
//! his feet in the current.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, v, M3, UP, V3};
use crate::kits::common::{flat_ellipse, largest};
use crate::kits::pose::{arm, fist, head, leg, torso, Pose, Sides};
use crate::kits::undead::even;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 2062;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut rng = Rng::new(SEED);
    // water surface
    let ws = h + 1.0;
    let zs = |z: f64| h + z;
    // fiddle axis: from the left collarbone out over the left hand
    let chin = v(1.5, -2.6, zs(14.6));
    let ax = v(0.72, -0.68, -0.04).unit();
    let pose = Pose {
        scale: 0.92,
        pelvis: v(0.0, 2.4, zs(6.4)),
        pelvis_rot: v(-4.0, 0.0, 0.0),
        chest_rot: v(8.0, 0.0, 6.0),
        head_rot: v(16.0, 12.0, 22.0),
        span_mul: 0.9,
        head_scale: 1.0,
        arm_mul: 1.0,
        ankle: Sides(v(-2.4, -4.2, zs(1.2)), v(2.6, -3.2, zs(1.2))),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.5, -1.0, 0.8), v(0.5, -1.0, 0.8)),
        hand: Sides(v(-1.6, -6.4, zs(13.4)), chin + ax * 5.6 + v(0.0, 0.0, -0.5)),
        elbow_pole: Sides(v(-1.0, 0.1, -0.6), v(0.7, 0.0, -1.0)),
        ..Pose::default()
    };
    let js = Pose::solve(&pose);
    let (s, hs, rh) = (js.s, js.hs, js.rh);
    let mut ops = torso(&js, -0.3, 1.0);
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&js, sx, 0.92, true));
        ops.extend(leg(&js, sx, 1.1));
    }
    let (hb, hd) = head(cfg, &js, false, false, 0.95, false);
    let p = |q: V3| js.on_head(q);
    ops.extend(hb);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, zs(24.0)), cfg.vox(0.086));
    f.apply_ops(&ops);
    f.apply_each(&hd);
    // rolled trouser cuffs and a rope belt
    for sx in [-1.0, 1.0] {
        let (kn, an) = (js.knee[sx], js.ankle[sx]);
        f.add(Ring(kn + (an - kn) * 0.45, (an - kn).unit(), 0.95, rf(0.34)), 0.1);
    }
    let up_p = js.rp * UP;
    let pel = js.pelvis;
    // loose trouser seat
    f.add(Ellipsoid(pel + v(0.0, 0.5, -0.1), v(3.0, 2.5, 2.1) * s, js.rp), 0.4);
    let waist =
        linspace(0.0, TAU, 25).map(|t: f64| pel + up_p * 1.9 + v(t.cos() * 2.45, 0.15 + t.sin() * 2.0, 0.0)).collect::<Vec<_>>();
    f.add(even(&waist, rf(0.36)), 0.08);
    // the knot's loose ends
    for dx in [-0.35, 0.35] {
        let q = pel + up_p * 1.9 + v(dx * 0.6, -1.9, 0.0);
        f.add(Cone(q, q + v(dx, -0.5, -1.7), rf(0.3), rf(0.26)), 0.08);
    }
    // hair: cap, centre parting, long wet ropes; beard
    f.add(Ellipsoid(p(v(0.0, 0.4, 0.65)), v(2.15, 2.3, 2.0) * hs, rh), 0.2);
    f.sub(rod(p(v(0.0, -1.8, 2.45)), p(v(0.0, 1.6, 2.65)), rf(0.14)), 0.05);
    for j in 0..15 {
        let a = PI * (-0.06 + 1.12 * j as f64 / 14.0);
        let d = rh * v(a.cos(), a.sin(), 0.0);
        let root = p(v(a.cos() * 1.7, 0.4 + a.sin() * 1.6, 1.0));
        let q1 = root + d * 0.7 - v(0.0, 0.0, 2.6);
        let q2 = q1 + d * 0.6 - v(0.0, -0.5, 2.4 + rng.uniform(0.0, 0.6));
        let q3 = q2 + d * 0.1 - v(rng.uniform(-0.4, 0.4), -0.1, 2.2 + rng.uniform(0.0, 1.2));
        f.add(Tube::new(&[root, q1, q2, q3], &[0.6, 0.55, 0.46, rf(0.26)], false), 0.12);
    }
    for j in 0..5 {
        let x = (j as f64 - 2.0) * 0.42;
        f.add(
            Tube::new(
                &[p(v(x, -1.6, -1.9)), p(v(x * 0.9, -2.1, -2.9)), p(v(x * 0.5, -1.9, -4.0 + x.abs()))],
                &[0.42, 0.36, rf(0.24)],
                false,
            ),
            0.12,
        );
    }
    let lily = p(v(-1.6, -0.7, 1.9));
    let ln = rh * v(-0.75, -0.4, 0.55).unit();
    let e1 = ln.cross(UP).unit();
    let e2 = ln.cross(e1);
    for j in 0..7 {
        let d = e1 * (j as f64 * 2.0 * PI / 7.0).cos() + e2 * (j as f64 * 2.0 * PI / 7.0).sin();
        f.add(Cone(lily, lily + d * 0.95 + ln * 0.5, 0.4, rf(0.2)), 0.05);
    }
    f.add(Sphere(lily + ln * 0.4, 0.4), 0.05);

    // fiddle: n is its face, w across it
    let ns = (v(-0.25, -0.3, 1.0) - ax * v(-0.25, -0.3, 1.0).dot(ax)).unit();
    let w = ns.cross(ax);
    let tb = fp(0.5, 0.6);
    // lower and upper bouts
    for (t, rw, rl) in [(0.9, 1.35, 1.25), (3.0, 1.1, 1.05)] {
        f.add(flat_ellipse(chin + ax * t, ax, w, ns, rl, rw, tb), if t > 2.0 { 0.25 } else { 0.0 });
    }
    for sg in [-1.0, 1.0] {
        // waist
        f.sub(Sphere(chin + ax * 2.05 + w * sg * 1.6, 0.72), 0.05);
    }
    let (nk0, nk1) = (chin + ax * 3.6 + ns * 0.25, chin + ax * 7.0 + ns * 0.25);
    f.add(rod(nk0, nk1, rf(0.36)), 0.08);
    // scroll
    f.add(Sphere(nk1 + ax * 0.2 - ns * 0.3, 0.55), 0.08);
    for (t, sg) in [(6.3, 1.0), (6.3, -1.0), (6.8, 1.0), (6.8, -1.0)] {
        // pegs
        f.add(rod(chin + ax * t, chin + ax * t + w * sg * 0.85, rf(0.22)), 0.03);
    }
    let bridge = chin + ax * 1.8 + ns * tb;
    f.add(Cuboid(bridge, v(0.2, 0.6, 0.4), 0.06, M3([ax, w, ns])), 0.04);
    // tailpiece
    f.add(rod(chin + ax * 0.1 + ns * 0.45, bridge + ns * 0.25, rf(0.24)), 0.03);
    // strings, as one rib
    f.add(rod(bridge + ns * 0.25, nk0 + ax * 0.4 + ns * 0.3, rf(0.24)), 0.03);

    // bow across the strings, in the right fist
    let hr = js.hand[-1.0];
    let cross = bridge + ax * 0.7 + ns * 0.75;
    let bd = (cross - hr).unit();
    let (body, det) = fist(cfg, hr, bd, v(-0.6, -0.4, 0.6), 0.85);
    f.apply_each(&body);
    f.apply_each(&det);
    let tip = cross + bd * 3.4;
    let b0 = hr - bd * 1.0;
    // stick
    f.add(Tube::new(&[b0, (b0 + tip) / 2.0 + ns * 0.55, tip], &[rf(0.28), rf(0.26), rf(0.26)], false), 0.04);
    // hair of the bow
    f.add(rod(b0, tip, rf(0.22)), 0.04);
    // left hand round the neck of the fiddle
    let (body, det) = fist(cfg, chin + ax * 5.6 + ns * 0.1, ax, -ns + w * 0.4, 0.85);
    f.apply_each(&body);
    f.apply_each(&det);
    f.floor(h - 0.6);
    f.within(r_top - 0.25);
    let head_top = js.crown[2] - h;
    let m = largest(f.to_solid()?);

    // the brook
    let (wn, cn) = (Noise3::new(0.7, SEED + 7), Noise3::new(1.1, SEED + 9));
    let rock = move |p: V3| 0.32 * cn.at(p);
    let flow = move |p: V3| 0.1 * (1.9 * p[1] + 0.8 * (0.7 * p[0]).sin()).sin() + 0.06 * wn.at(p);
    // the seat
    let mut g = vec![
        add(
            Displace(
                Cuboid(v(0.0, 0.0, (h - 0.6 + ws) / 2.0), v(r_top, r_top, (ws - h + 0.6) / 2.0), 0.2, M3::ID),
                flow.clone(),
                0.2,
            ),
            0.0,
        ),
        add(Displace(Ellipsoid(v(0.0, 3.6, zs(1.4)), v(4.6, 3.9, 4.1), M3::ID), rock.clone(), 0.4), 0.3),
    ];
    for (c, rr) in
        [(v(-6.8, 3.8, ws), v(2.3, 1.9, 1.7)), (v(6.6, 4.8, ws), v(2.0, 1.7, 1.3)), (v(7.6, -3.4, ws), v(1.4, 1.2, 0.9))]
    {
        g.push(add(Displace(Ellipsoid(c, rr, M3::ID), rock.clone(), 0.4), 0.25));
    }
    for sx in [-1.0, 1.0] {
        let an = js.ankle[sx];
        for rr in [1.5, 2.3] {
            g.push(add(Ring(v(an[0], an[1] + 0.3, ws + 0.05), UP, rr, rf(0.2)), 0.08));
        }
    }
    // lily pads with a notch
    for (x, y, rr, a) in [(-5.6, -7.0, 1.6, 30), (-8.4, -4.2, 1.2, 150), (3.6, -8.6, 1.3, 250)] {
        let c = v(x, y, ws + 0.2);
        let d = v((a as f64).to_radians().cos(), (a as f64).to_radians().sin(), 0.0);
        g.extend([
            add(flat_ellipse(c, v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), UP, rr, rr, 0.3), 0.05),
            sub(Cone(c + d * rr * 0.5 + v(0.0, 0.0, 0.3), c + d * rr * 1.2 + v(0.0, 0.0, 0.3), 0.15, 0.4), 0.04),
        ]);
    }
    for (x, y, hh, lean) in
        [(8.6, 1.0, 7.4, 0.5), (9.2, 0.0, 5.6, 0.9), (8.0, 0.0, 6.2, -0.4), (-9.2, 0.6, 6.0, -0.8), (-8.6, -0.6, 4.6, 0.2)]
    {
        let (p0, p1) = (v(x, y, ws - 0.3), v(x + lean, y + 0.3, ws + hh));
        g.push(add(Cone(p0, p1, cfg.r_haft(0.36), cfg.r_haft(0.3)), 0.15));
        if hh > 5.8 {
            let dd = (p1 - p0).unit();
            // bulrush head
            g.push(add(Cone(p1 - dd * 1.9, p1 - dd * 0.4, 0.52, 0.48), 0.05));
        }
    }
    let mut ground = Field::from_ops(&g, cfg.vox(0.095), 0.6);
    ground.floor(h - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(DIAM, Style::Earth, SEED, cfg)?;
    figure(Manifold::batch_union(&[base, ground.to_solid()?, m]), &[("head_top", head_top)])
}
