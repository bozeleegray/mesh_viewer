//! Oilliphéist, Large, 50 mm base: the great water serpent of Irish folklore (Irish), a dragon-like monster
//! of the loughs and rivers (Irish ollphéist, "great beast"). Saint Patrick is said to have driven the
//! oilliphéisteanna out of Ireland; one, fleeing, gouged out the bed of the River Shannon, and the Caoránach,
//! mother of demons, was slain in Lough Derg, whose water ran red with its blood. Here it rears out of a lough
//! in an arch, its humps and tail breaking the surface behind it, and bends its horned head down over a
//! fishermen's currach it has smashed, beside a rock islet with an old cross-slab.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::common::{arange, arclen, largest};
use crate::kits::dragon::{self, eyes, scale_pass};
use crate::kits::limbs::FlatCone;
use crate::kits::true_dragon::Spine;
use crate::kits::undead::{relief, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Ring};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

/// The water over the base top.
const WATER: f64 = 1.6;
/// Center of the neck's arch over the water.
const ARCH_C: V3 = v(0.0, 2.0, 9.0);
/// The swamped boat, under the head.
const CURRACH: V3 = v(-10.6, -11.4, 0.0);
/// The rock with the cross-slab.
const ISLET: V3 = v(13.2, -10.6, 0.0);
/// Relief of broken rock.
fn crag(cell: f64, seed: u64) -> impl Fn(V3) -> f64 + Send + Sync {
    let n = Noise3::new(cell, seed);
    move |p: V3| 0.5 * n.at(p) - 0.2 * n.at(p * 1.8).abs()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 2179;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut rng = Rng::new(SEED);
    let w = h + WATER;
    let hs = cfg.vox(fp(0.11, 0.12));

    // head: bent down over the currach, turned to its right, jaws gaping
    let (hc, h_r) = (v(-4.2, -10.4, w + 14.2), rot(34.0, 0.0, -24.0));
    let qs = |q: V3| hc + h_r * q;
    let head = dragon::head(cfg, hc, h_r, 36.0);
    let marks = head.marks;

    // the body tube, from the back of the head to the tail tip
    // the neck dives
    // first hump
    // second
    // the tail curling up out of the water
    let ctrl = [
        qs(v(0.0, 1.6, -0.4)),
        qs(v(0.0, 4.6, -0.2)),
        v(-2.0, -5.6, w + 18.4),
        v(-0.8, -1.2, w + 19.4),
        v(0.6, 2.8, w + 16.6),
        v(1.8, 5.4, w + 11.0),
        v(2.8, 6.8, w + 4.6),
        v(3.6, 7.8, w - 2.6),
        v(6.4, 9.6, w + 1.6),
        v(9.2, 12.0, w + 4.4),
        v(11.4, 14.8, w + 1.4),
        v(11.2, 17.6, w - 2.6),
        v(7.0, 19.4, w - 1.4),
        v(3.4, 19.2, w + 3.2),
        v(-0.6, 18.4, w + 3.0),
        v(-3.4, 17.6, w - 2.6),
        v(-7.2, 16.4, w - 1.0),
        v(-10.4, 14.0, w + 2.8),
        v(-12.6, 11.4, w + 6.0),
        v(-13.6, 8.6, w + 7.4),
        v(-12.6, 6.6, w + 6.6),
        v(-11.6, 7.4, w + 5.4),
    ];
    let ps = spline(&ctrl, 9);
    let s = arclen(&ps);
    let l = s[s.len() - 1];
    // roughly where the neck meets the water
    let neck = s[s.partition_point(|&a| a < 30.0)];
    let knots = [0.0, 3.0, 8.0, 26.0, l - 50.0, l - 18.0, l - 5.0, l];
    let radii = [1.9, 2.0, 2.2, 2.6, 2.2, 1.6, 1.0, 0.7];
    // the back faces out of the neck's arch, and up behind it
    let b =
        Spine::along(ps, &knots, &radii, 0.0, cfg.r_haft(0.55), |p, s| if s <= neck { (p - ARCH_C - UP * w).unit() } else { UP });
    let mut f = Field::new(v(-r_top, -r_top, h - 0.8), v(r_top, r_top, h + 28.0), hs);
    f.apply_ops(&head.body);
    f.apply_ops(&b.tubes(0.15));
    scale_pass(&mut f, &b.trunk(), &[(marks.mouth.0, marks.mouth.1, 1.0)], 0.6, SEED);
    f.apply_each(&head.det);
    eyes(&mut f, &marks);

    // mane: long swept-back bristles down the neck in three rows, a single row of short ones behind
    let (br0, br1) = (rf(fp(0.5, 0.58)), cfg.tip(fp(0.27, 0.3)));
    for sv in arange(3.2, l - 3.0, 1.1) {
        let i = b.s.partition_point(|&a| a < sv);
        let (p, t, d, rr) = (b.p[i], b.t[i], b.back[i], b.r[i]);
        if p[2] < w + rr * 0.4 + 0.6 {
            continue;
        }
        let sd = t.cross(d).unit();
        let jit = rng.uniform(-0.25, 0.25);
        // the mane on the neck
        let (ln, rows) = if sv < 28.0 {
            let ln = 2.6 - 1.0 * sv / 28.0 + jit;
            let rows = vec![(0.0, 1.0), (-0.42, 0.78), (0.42, 0.78)];
            (ln, rows)
        } else {
            if (sv / 1.1) as usize % 2 != 0 {
                continue;
            }
            let ln = 1.2 + 0.4 * (rr / 2.6) + jit * 0.5;
            let rows = vec![(0.0, 1.0)];
            (ln, rows)
        };
        for (off, sc) in rows.iter().copied() {
            let nb = (d + sd * off).unit();
            let a = p + nb * (rr - 0.3);
            let curl = (nb * 0.62 + t * 0.78 + sd * off * 0.3).unit();
            let mid = a + nb * ln * sc * 0.45;
            let tips = mid + curl * ln * sc * 0.65;
            f.add(Cone(a, mid, br0 * (if off == 0.0 { 1.3 } else { 1.1 }), br0), 0.12);
            f.add(Cone(mid, tips, br0, br1), 0.06);
        }
    }
    f.floor(h - 0.6);
    let top = f.surface_point(marks.top, UP, 4.0).ok_or("no crown")?;

    let m_body = f.to_solid()?;

    // the lough: calm water over the whole base, ripple rings where the coils break it
    let mut breaks = Vec::new();
    for i in 1..b.p.len() {
        let (p, q) = (b.p[i - 1], b.p[i]);
        if (p[2] - w) * (q[2] - w) < 0.0 {
            breaks.push((p + (q - p) * (w - p[2]) / (q[2] - p[2]), b.r[i]));
        }
    }
    // the swamped boat rocks the water too
    breaks.push((v(CURRACH[0], CURRACH[1], w), 4.4));
    let wn = Arc::new(Noise3::new(1.6, SEED + 7));
    let (breaks2, wn2) = (breaks.clone(), wn.clone());
    let water = move |p: V3| {
        let mut rip = 0.07 * wn2.at(v(p[0], p[1], 1.0));
        for (q, rq) in breaks2.iter().copied() {
            let dq = ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt() - rq;
            rip = rip + 0.16 * (dq.max(0.0) * 2.0 * PI / 1.7).cos() * (-dq.max(0.0) / 3.2).exp();
        }
        let rim = 0.4 * ((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 2.0)).max(0.0);
        (p[2] - (w - 0.1 + rip - rim)).max(h - 0.6 - p[2])
    };

    let mut gops = vec![add(Func(water, v(-r_top, -r_top, h - 0.7), v(r_top, r_top, w + 0.6)), 0.0)];
    // a low swell of water pushed up round each coil
    for (q, rq) in breaks[..breaks.len() - 1].iter().copied() {
        gops.push(add(Displace(Ring(q - v(0.0, 0.0, 0.15), UP, rq + 0.5, 0.5), relief(&wn, 0.25, V3::splat(1.0)), 0.25), 0.3));
    }

    // the islet: a low rock with a standing cross-slab
    let V3([ix, iy, _]) = ISLET;
    gops.push(add(Displace(Ellipsoid(v(ix, iy, h + 1.4), v(5.4, 4.4, 2.9), rot(0.0, 0.0, 20.0)), crag(2.0, SEED + 4), 0.6), 0.6));
    gops.push(add(Displace(Ellipsoid(v(ix + 2.6, iy + 2.4, h + 1.0), v(2.6, 2.2, 1.7), M3::ID), crag(1.6, SEED + 5), 0.4), 0.5));
    // the slab faces the front left, leaning a little
    let s_r = rot(-4.0, 5.0, 28.0);
    // half width, half thickness, half height
    let (sw, st, sh) = (2.0, 0.75, 4.6);
    let s0 = v(ix - 0.4, iy + 0.2, h + 3.2);
    let scs = s0 + s_r * v(0.0, 0.0, sh);
    gops.push(add(Displace(Cuboid(scs, v(sw, st, sh), 0.3, s_r), relief(&wn, 0.1, V3::splat(1.5)), 0.12), 0.25));

    // reeds and a bulrush at the back right, in the water
    let t_bl = fp(0.8, 1.15);
    for (rx, ry, ns) in [(15.4, 7.0, 8), (19.0, 2.4, 5)] {
        for k in 0..ns {
            let a = TAU * k as f64 / ns as f64 + rng.uniform(-0.3, 0.3);
            let g0 = v(rx + rng.uniform(-1.1, 1.1), ry + rng.uniform(-1.1, 1.1), w - 0.4);
            let lean = v(a.cos() * 0.1, a.sin() * 0.1, 1.0);
            let lr = rng.uniform(5.5, 9.5);
            let mid = g0 + lean * lr * 0.55;
            let tips = g0 + (lean + v(a.cos() * 0.14, a.sin() * 0.14, 0.0)).unit() * lr;
            let side = v(-a.sin(), a.cos(), 0.0);
            gops.push(add(FlatCone::new(g0, mid, fp(0.75, 0.9), fp(0.6, 0.8), t_bl, side).rounded(0.1), 0.06));
            gops.push(add(FlatCone::new(mid, tips, fp(0.6, 0.8), fp(0.4, 0.7), t_bl, side).rounded(0.1), 0.04));
        }
    }
    let c = v(15.6, 7.2, w + 7.6);
    gops.push(add(Cone(v(15.6, 7.2, w - 0.4), c, cfg.r_haft(0.5), cfg.r_haft(0.45)), 0.1));
    gops.push(add(Ellipsoid(c + v(0.0, 0.0, 1.4), v(0.75, 0.75, 1.7), M3::ID), 0.15));
    gops.push(add(Cone(c + v(0.0, 0.0, 2.9), c + v(0.0, 0.0, 4.0), cfg.r_haft(0.4), rf(0.2)), 0.05));

    // the oar, floating beside the boat
    let oa = v(-3.4, -17.4, w - 0.05);
    let od = v(-0.94, 0.34, 0.0).unit();
    // loom
    gops.push(add(Cone(oa, oa + od * 9.0, cfg.r_haft(0.45), cfg.r_haft(0.42)), 0.1));
    // blade
    gops.push(add(
        Cuboid(
            oa - od * 1.9 + v(0.0, 0.0, 0.05),
            v(0.85, 2.2, 0.32),
            0.25,
            rot(0.0, 0.0, od[1].atan2(od[0]).to_degrees() - 90.0),
        ),
        0.2,
    ));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    // the ring-headed cross incised on the slab's face
    let (gw, gd) = (fp(0.22, 0.38), fp(0.18, 0.14));
    let fns = s_r * v(0.0, -1.0, 0.0);
    let fs = |u: f64, vs: f64| s0 + s_r * v(u, -st, sh + vs) - fns * (gw - gd);
    for (a, b) in [(fs(0.0, -3.4), fs(0.0, 3.4)), (fs(-1.4, 1.5), fs(1.4, 1.5))] {
        ground.sub(rod(a, b, gw), 0.04);
    }
    ground.sub(Ring(fs(0.0, 1.5), fns.unit(), 0.85, gw), 0.04);
    ground.floor(h - 0.7);
    ground.within(r_top - 0.15);
    ground.map(|_, d| if d == 0.0 { 1e-4 } else { d });

    // the currach: a hide boat rolled on its side and swamped, its side stove in
    // long axis (local Y) turned across the front; rolled onto its left side
    let c_r = rot(0.0, -22.0, 62.0);
    let cc = v(CURRACH[0], CURRACH[1], w + 1.0);
    // half length, half beam, depth
    let (hl, hw, hd) = (5.6, 2.4, 1.9);
    // hull thickness
    let tw = fp(0.7, 1.1);
    let cs = |q: V3| cc + c_r * q;
    // stove in
    // open above the gunwale
    let mut cops = vec![
        add(Ellipsoid(cs(V3::splat(0.0)), v(hw, hl, hd), c_r), 0.0),
        sub(Ellipsoid(cs(V3::splat(0.0)), v(hw - tw, hl - tw, hd - tw), c_r), 0.15),
        sub(
            Displace(Ellipsoid(cs(v(hw * 0.8, -1.4, -0.7)), v(1.4, 1.9, 1.3), c_r), relief(&wn, 0.35, V3::splat(2.4)), 0.4),
            0.05,
        ),
        sub(Cuboid(cs(v(0.0, 0.0, 2.35)), v(4.0, 7.0, 2.2), 0.0, c_r), 0.1),
    ];
    // the gunwale rails
    for sx in [-1.0, 1.0] {
        cops.push(add(
            Cone(
                cs(v(sx * (hw - 0.3), -hl * 0.84, -0.15)),
                cs(v(sx * (hw - 0.3), hl * 0.84, -0.15)),
                cfg.r_haft(0.42),
                cfg.r_haft(0.42),
            ),
            0.2,
        ));
    }
    // two thwarts across the hull
    for yy in [-1.8_f64, 1.6] {
        let bw = hw * 0.0_f64.max(1.0 - (yy / hl).powi(2)).sqrt() - 0.3;
        cops.push(add(Cuboid(cs(v(0.0, yy, -0.4)), v(bw, 0.45, 0.28), 0.12, c_r), 0.15));
    }
    let mut boat = Field::from_ops(&cops, cfg.vox(0.1), 0.6);
    boat.floor(h - 0.5);
    boat.within(r_top - 0.3);
    boat.map(|_, d| if d == 0.0 { 1e-4 } else { d });
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    let all = Manifold::batch_union(&[base, ground.to_solid()?, boat.to_solid()?, m_body]);

    // drop any crumb that does not touch the figure or the base
    figure(largest(all), &[("head_top", top[2] - h)])
}
