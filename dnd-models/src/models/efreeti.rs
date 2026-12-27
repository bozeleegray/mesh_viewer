//! Efreeti, Large, 50 mm base: a towering genie of elemental fire, its muscled torso rising from a
//! roaring column of flame that licks down to a floor of cracked obsidian, the right fist raising a great
//! scimitar, the left palm cupping a ball of fire.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::fiend::lick;
use crate::kits::parts::{scimitar, Band};
use crate::kits::pose::{arm, fist, head, open_hand, torso, Pose, Sides};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::TAU;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 2002;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let h1 = cfg.vox(0.15);
    let zs = |z: f64| h + z;
    let mut rng = Rng::new(SEED);
    let pose = Pose {
        scale: 1.65,
        pelvis: v(0.0, 1.0, zs(20.0)),
        pelvis_rot: v(0.0, 0.0, -8.0),
        chest_rot: v(-6.0, 0.0, -6.0),
        head_rot: v(2.0, 0.0, 14.0),
        span_mul: 1.1,
        head_scale: 1.0,
        ankle: Sides(v(-2.0, 1.0, zs(8.0)), v(2.0, 1.0, zs(8.0))),
        hand: Sides(v(-8.0, 0.0, zs(46.0)), v(14.0, -6.0, zs(32.0))),
        elbow_pole: Sides(v(-1.0, 0.3, -0.4), v(0.6, 0.4, -1.0)),
        ..Pose::default()
    };
    let js = Pose::solve(&pose);
    let s = js.s;
    let mut ops = torso(&js, -0.2, 1.18);
    let pp = |q: V3| js.pelvis + js.rp * (q * s);
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&js, sx, 1.12, false));
    }

    // the fire column: a billowing funnel of flame, a roaring mass of tongues swirling up it, smoke at the floor
    let top_c = pp(v(0.0, 0.0, -0.2));
    let bot = v(1.5, 2.0, zs(0.8));
    let nf = Noise3::new(1.6, SEED + 4);
    ops.push(add(
        Displace(Cone(top_c, bot + v(0.0, 0.0, 1.2), 3.0 * s, 1.8), move |p: V3| 0.55 * nf.at(v(p[0], p[1], p[2] * 0.6)), 0.55),
        1.0,
    ));
    // tongues all over the funnel, swirling up and round it
    for j in 0..46 {
        let t = if j > 5 { rng.uniform(0.0, 1.0) } else { j as f64 / 5.0 };
        let a = rng.uniform(0.0, TAU);
        let c = top_c + (bot - top_c) * t;
        let r = 3.0 * s * (1.0 - t) + 1.5 * t;
        let root = c + v(r * a.cos(), r * a.sin(), 0.0) * 0.85;
        let tang = v(-a.sin(), a.cos(), 0.0);
        let d = (v(a.cos() * 0.45, a.sin() * 0.45, 1.0) + tang * 0.35).unit();
        lick(
            cfg,
            &mut ops,
            root,
            d,
            rng.uniform(4.0, 7.5) * (1.0 - 0.45 * t),
            rf(1.45 - 0.5 * t),
            &mut rng,
            tang + v(0.0, 0.0, 0.8),
            j % 3 == 0,
            8,
        );
    }
    // tongues racing out over the floor
    for j in 0..10 {
        let a = TAU * j as f64 / 10.0 + rng.uniform(-0.2, 0.2);
        let root = bot + v(1.4 * a.cos(), 1.4 * a.sin(), -0.3);
        lick(cfg, &mut ops, root, v(a.cos(), a.sin(), 0.45), rng.uniform(2.8, 4.6), rf(0.9), &mut rng, UP, j % 2 == 0, 7);
    }
    let ns = Noise3::new(1.1, SEED + 6);
    // smoke billowing round the foot of the column
    for j in 0..8 {
        let a = TAU * j as f64 / 8.0 + 0.4;
        let c = bot + v(3.0 * a.cos(), 3.0 * a.sin(), 0.6 + 0.8 * (j % 3) as f64);
        for _ in 0..3 {
            let q = c + rng.normal3(0.0, 1.0).zip(v(0.7, 0.7, 0.5), |a, b| a * b);
            let rr = rng.uniform(1.0, 1.6);
            let ns = ns.clone();
            ops.push(add(
                Displace(Ellipsoid(q, v(rr * 1.15, rr, rr * 0.9), M3::ID), move |p: V3| 0.22 * rr * ns.at(p), 0.22 * rr),
                0.4,
            ));
        }
    }
    let (hb, hd) = head(cfg, &js, true, false, 1.12, false);
    let ps = |q: V3| js.on_head(q);
    ops.extend(hb);
    let mut det = hd;

    // right fist raising the scimitar overhead; left hand open, palm up
    let h_r = js.hand[-1.0];
    let sax = v(0.5, -0.35, 0.8).unit();
    let (fb, fd) = fist(cfg, h_r, -sax, (h_r - js.elbow[-1.0]).unit(), 1.65);
    ops.extend(fb);
    det.extend(fd);
    // the broad flat to the front
    let sc = scimitar(cfg, h_r, sax, v(0.15, -1.0, 0.1), 12.5, 1.95);
    let h_l = js.hand[1.0];
    ops.extend(open_hand(cfg, h_l, (h_l - js.elbow[1.0]).unit(), UP, 1.65, 1.4));
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, zs(62.0)), h1);
    f.apply_ops(&ops);
    f.apply_ops(&sc);
    f.apply_each(&det);
    let hs = js.hs;
    let rh = js.rh;
    let es = |q: V3, r: V3| Ellipsoid(ps(q), r * hs, rh);

    // face: a cruel scowl (brows driven down to the nose), glowing eyes, a sneer baring fangs; beard, moustache
    for sx in [-1.0, 1.0] {
        // scowling brow
        f.add(Ellipsoid(ps(v(sx * 0.55, -1.98, 0.45)), v(0.62, 0.3, 0.2) * hs, rh * rot(0.0, -sx * 24.0, 0.0)), 0.25);
        let ec = ps(v(sx * 0.6, -2.05, 0.08));
        // deep socket
        f.sub(Sphere(ec, 0.34 * hs), 0.1);
        // the glowing eye, a smooth orb
        f.add(Sphere(ec + rh * v(0.0, -0.06, 0.0) * hs, 0.26 * hs), 0.03);
        // sneer line
        f.add(Cone(ps(v(sx * 0.35, -2.25, -0.6)), ps(v(sx * 0.85, -1.95, -0.9)), rf(0.14 * hs), rf(0.1 * hs)), 0.08);
    }
    // furrow between the brows
    f.add(Cone(ps(v(0.0, -2.1, 0.65)), ps(v(0.0, -2.25, 0.25)), 0.22 * hs, 0.18 * hs), 0.2);
    // the sneering mouth
    f.sub(es(v(0.0, -2.3, -1.45), v(0.62, 0.3, 0.18)), 0.08);
    for sx in [-1.0, 1.0] {
        // upper fangs
        f.add(Cone(ps(v(sx * 0.32, -2.32, -1.32)), ps(v(sx * 0.3, -2.36, -1.62)), rf(0.13 * hs), cfg.tip(0.08)), 0.03);
    }
    // full beard
    f.add(es(v(0.0, -1.3, -2.1), v(1.3, 1.0, 1.0)), 0.5);
    // pointed beard
    f.add(Cone(ps(v(0.0, -1.6, -2.8)), ps(v(0.0, -1.5, -4.0)), rf(0.7 * hs), rf(0.4 * hs)), 0.3);
    // braid bands on the beard point
    for j in 0..5 {
        f.sub(
            Ring(ps(v(0.0, -1.58, -2.9 - 0.2 * j as f64)), (rh * v(0.0, 0.08, -1.0)).unit(), (0.62 - 0.05 * j as f64) * hs, 0.06),
            0.03,
        );
    }
    for sx in [-1.0, 1.0] {
        // moustache
        f.add(Cone(ps(v(sx * 0.1, -2.35, -1.2)), ps(v(sx * 1.05, -2.0, -1.75)), rf(0.28 * hs), rf(0.18 * hs)), 0.1);
    }
    // heavy horns: a thick ridged base sweeping out and back, the tips hooking up and forward
    for sx in [-1.0, 1.0] {
        let hbs = [ps(v(sx * 1.0, -1.2, 1.6)), ps(v(sx * 3.0, -0.2, 2.4)), ps(v(sx * 2.9, 1.9, 3.6)), ps(v(sx * 2.2, 0.9, 5.0))];
        let hp = linspace(0.0, 1.0, 14)
            .map(|t: f64| {
                hbs[0] * (1.0 - t).powi(3)
                    + hbs[1] * (3.0 * (1.0 - t).powi(2) * t)
                    + hbs[2] * (3.0 * (1.0 - t) * t * t)
                    + hbs[3] * t.powi(3)
            })
            .collect::<Vec<_>>();
        let hr = linspace(0.0, 1.0, 14).map(|t: f64| rf(0.3).max(0.95 * hs * (1.0 - t).powf(1.1) + 0.25 * t)).collect::<Vec<_>>();
        for i in 0..13 {
            f.add(Cone(hp[i], hp[i + 1], hr[i], hr[i + 1]), if i != 0 { 0.15 } else { 0.3 });
        }
        for i in 1..10 {
            // ridges
            f.sub(Ring(hp[i], (hp[i + 1] - hp[i - 1]).unit(), hr[i] + 0.02, 0.09), 0.04);
        }
        // lower fangs
        f.add(Cone(ps(v(sx * 0.55, -2.0, -1.6)), ps(v(sx * 0.7, -2.25, -0.95)), rf(0.24 * hs), cfg.tip(0.12)), 0.05);
    }
    let mut cops = Vec::new();
    // crest of flames over the bald crown
    for j in 0..7 {
        let a = (-60.0 + 120.0 * j as f64 / 6.0).to_radians();
        let q = ps(v(0.9 * a.sin(), -0.6 + 1.6 * a.cos() * 0.3 + 0.8 * j as f64 / 6.0, 2.1));
        lick(
            cfg,
            &mut cops,
            q,
            v(0.2 * a.sin(), 0.35, 1.0),
            rng.uniform(2.2, 3.4),
            rf(0.65),
            &mut rng,
            v(0.0, 1.0, 0.6),
            false,
            7,
        );
    }
    f.apply_ops(&cops);

    // chain belt, arm bands, wrist cuffs
    for j in 0..18 {
        let a = TAU * j as f64 / 18.0;
        f.add(Ring(pp(v(3.0 * a.cos(), 2.3 * a.sin(), 1.2)), (js.rp * v(-a.sin(), a.cos(), 0.0)).unit(), 0.6, rf(0.26)), 0.05);
    }
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (js.sh[sx], js.elbow[sx], js.wrist[sx]);
        let ac = sh + (el - sh) * 0.55;
        let ax = (el - sh).unit();
        // a broad brass armlet: three ridges
        for dz in [-0.45, 0.0, 0.45] {
            f.add(Ring(ac + ax * dz, ax.unit(), 1.12 * s, rf(0.34)), 0.06);
        }
        let os = f.surface_point(ac, (ax.cross(UP) * -sx + v(0.0, -0.6, 0.0)).unit(), 5.0);
        // a boss with a set stone
        if let Some(os) = os {
            let nrm = (os - ac).unit();
            f.add(Ellipsoid(os + nrm * 0.25, V3::splat(0.85), M3::ID), 0.1);
            f.add(Sphere(os + nrm * 0.75, 0.5), 0.05);
        }
        f.add(Cone(wr - (wr - el) * 0.2, wr - (wr - el) * 0.02, 0.9 * s, 0.85 * s), 0.1);
        for ts in [0.25, 0.75] {
            // cuff rims
            f.add(Ring(wr - (wr - el) * (0.2 - 0.18 * ts), (wr - el).unit(), 0.9 * s, rf(0.3)), 0.04);
        }
    }

    // a medallion on a heavy chain: a sun disc with a flame emblem
    let rc = js.rc;
    let mc = js.chest + rc * V3::splat(0.0) * s;
    let md = f.surface_point(mc, rc * v(0.0, -1.0, 0.25), 8.0);
    if let Some(md) = md {
        let nm = (md - mc).unit();
        let mut prev: Option<V3> = None;
        // the chain round the neck
        for t in linspace(-1.0, 1.0, 13) {
            let o = js.neck + rc * v(2.0 * t, -0.2, -0.9 + 1.4 * t * t) * s;
            let q = f.surface_point(js.neck - rc * UP * s * 0.5, o - (js.neck - rc * UP * s * 0.5), 8.0);
            if let Some(q) = q {
                if let Some(prev) = prev {
                    f.add(rod(prev, q, rf(0.35)), 0.06);
                }
                prev = Some(q);
            }
        }
        // the flat disc
        f.add(Band::new(md + nm * 0.2, nm, 1.85, 1.85, 0.32, None), 0.12);
        // its rim
        f.add(Ring(md + nm * 0.52, nm.unit(), 1.6, rf(0.3)), 0.04);
        for j in 0..8 {
            let a = TAU * j as f64 / 8.0;
            let e = nm.cross(UP).unit() * a.cos() + nm.cross(nm.cross(UP)).unit() * a.sin();
            // rays
            f.add(Cone(md + nm * 0.55 + e * 0.5, md + nm * 0.55 + e * 1.2, rf(0.3), rf(0.3)), 0.03);
        }
        // the central stone
        f.add(Ellipsoid(md + nm * 0.55, V3::splat(0.6), M3::ID), 0.05);
    }

    // the fireball on the open palm
    // a big ball of fire floating clear of the fingers
    let fc = h_l + v(0.0, 0.0, 4.0);
    let nfb = Noise3::new(0.9, SEED + 8);
    let swirl = |p: V3| 0.38 * (5.0 * (p[1] - fc[1]).atan2(p[0] - fc[0]) + 2.2 * (p[2] - fc[2]) + 1.6 * nfb.at(p)).sin();
    f.add(Displace(Sphere(fc, 2.7), &swirl, 0.4), 0.3);
    let mut fops = Vec::new();
    // flames streaming up off the ball
    for j in 0..7 {
        let a = TAU * j as f64 / 7.0;
        lick(
            cfg,
            &mut fops,
            fc + v(1.6 * a.cos(), 1.6 * a.sin(), 1.4),
            v(0.35 * a.cos(), 0.35 * a.sin(), 1.0),
            rng.uniform(2.4, 3.6),
            rf(0.9),
            &mut rng,
            v(-a.sin(), a.cos(), 1.0),
            false,
            7,
        );
    }
    // wisps of flame rising from the palm into the ball
    for j in 0..3 {
        let a = TAU * j as f64 / 3.0 + 0.5;
        lick(
            cfg,
            &mut fops,
            h_l + v(0.5 * a.cos(), 0.5 * a.sin(), 0.3),
            v(0.2 * a.cos(), 0.2 * a.sin(), 1.0),
            2.6,
            rf(0.55),
            &mut rng,
            v(-a.sin(), a.cos(), 1.0),
            false,
            6,
        );
    }
    f.apply_ops(&fops);
    f.floor(h - 0.6);
    f.within(r_top - 0.3);
    // the bald crown, under the flame crest
    let head_top = js.crown[2] - h;
    let m_fig = f.to_solid()?;

    // obsidian: glassy faceted shards in clusters, cracked slabs with lava welling in the seams between them,
    // a toppled brazier and spilled coins
    let mut gops = Vec::new();
    for (cx, cy, n1) in [(-14.0, 6.0, 6), (13.0, -10.0, 5), (12.0, 11.0, 4)] {
        for _ in 0..n1 {
            let rrs = rot(rng.uniform(-25.0, 25.0), rng.uniform(-25.0, 25.0), rng.uniform(0.0, 180.0));
            let hgt = rng.uniform(2.0, 5.0);
            let c = v(cx + rng.uniform(-1.8, 1.8), cy + rng.uniform(-1.8, 1.8), zs(hgt * 0.35));
            let prism = Cuboid(c, v(rng.uniform(0.5, 0.9), rng.uniform(0.6, 1.1), hgt * 0.5), 0.02, rrs);
            // a slanted cut makes the sharp top
            let nc = rrs * rot(rng.uniform(30.0, 50.0), 0.0, rng.uniform(0.0, 180.0)).0[2];
            let p0 = c + rrs * v(0.0, 0.0, hgt * 0.42);
            let (lo, hi) = prism.bbox();
            // a faceted shard
            gops.push(add(
                Func(
                    move |p: V3| prism.at(p).max((p[0] - p0[0]) * nc[0] + (p[1] - p0[1]) * nc[1] + (p[2] - p0[2]) * nc[2]),
                    lo,
                    hi,
                ),
                0.0,
            ));
        }
    }
    // obsidian slabs, their edges cracked open on lava
    for j in 0..7 {
        let a = TAU * j as f64 / 7.0 + 0.2;
        let c = v(1.5 + 9.5 * a.cos(), 2.0 + 9.5 * a.sin(), zs(0.15));
        let rrs = rot(0.0, 0.0, a.to_degrees() + rng.uniform(-20.0, 20.0));
        gops.push(add(Cuboid(c, v(rng.uniform(1.8, 2.8), rng.uniform(1.4, 2.2), 0.35), 0.05, rrs), 0.05));
    }
    // lava seams: molten beads welling up along the cracks
    for j in 0..9 {
        let mut a = TAU * j as f64 / 9.0 + 0.5;
        let p0 = v(1.5 + 4.5 * a.cos(), 2.0 + 4.5 * a.sin(), zs(0.05));
        let mut pts = vec![p0];
        for _ in 0..6 {
            a += rng.uniform(-0.4, 0.4);
            pts.push(pts[pts.len() - 1] + v(a.cos(), a.sin(), 0.0) * rng.uniform(1.2, 2.0));
        }
        for (q0, q1) in pts[..pts.len() - 1].to_vec().iter().copied().zip(pts[1..].to_vec().iter().copied()) {
            gops.push(add(Cone(q0, q1, 0.5, 0.45), 0.25));
        }
    }
    let bc = v(-12.0, -9.0, zs(1.4));
    let ba = v(1.0, -0.3, 0.0).unit();
    gops.extend([
        add(Cone(bc - ba * 1.4, bc + ba * 1.4, 1.5, 2.0), 0.1),
        sub(Cone(bc + ba * 0.4, bc + ba * 1.8, fp(1.0, 0.6), fp(1.6, 1.05)), 0.1),
    ]);
    for _ in 0..14 {
        let (a, r) = (rng.uniform(-0.8, 0.8), rng.uniform(2.0, 6.0));
        let c = bc + v(a.cos() * r, a.sin() * r * 0.8 - 1.0, -1.1);
        // coins
        gops.push(add(Cone(c, c + v(0.0, 0.0, 0.3), 0.55, 0.55), 0.03));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.1), 0.6);
    ground.floor(h - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(DIAM, Style::Earth, SEED, cfg)?;
    figure(Manifold::batch_union(&[base, ground.to_solid()?, m_fig]), &[("head_top", head_top)])
}
