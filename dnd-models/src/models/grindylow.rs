//! Grindylow, Small, 25 mm base: the water demon of English folklore, from Yorkshire and Lancashire, a
//! bogeyman that lurks in ponds, meres and marsh pools and seizes children who come too close to the edge,
//! dragging them under with its long arms. Like Jenny Greenteeth and Peg Powler it was a nursery bogey, told of
//! to keep children away from deep water. It is shown risen to the waist out of a weedy pond, one long arm
//! stretched out over the water toward the viewer with its clawed fingers trailing in the surface, the other
//! clawing at the water by a stone on the bank, its wide mouth open on rows of needle teeth.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::{crust, flat_ellipse, largest};
use crate::kits::parts::Slab;
use crate::kits::pose::{arm, torso, Pose, Sides};
use crate::kits::talons::hand;
use crate::kits::undead::{even, relief};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const BANK: V3 = v(5.6, 2.6, 0.0);
const BOAT: V3 = v(4.6, -6.4, 0.0);
const REACH: V3 = v(-2.4, -6.6, 0.0);
pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1731;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let h1 = cfg.vox(0.076);
    let mut rng = Rng::new(SEED);
    // water surface
    let w = h + 1.3;
    let ss = 0.66;
    let zs = |z: f64| w + z;
    let js = Pose {
        scale: ss,
        pelvis: v(0.2, 1.4, zs(-0.3)),
        pelvis_rot: v(14.0, 0.0, -6.0),
        chest_rot: v(26.0, 0.0, -6.0),
        head_rot: v(-38.0, 0.0, 10.0),
        span_mul: 0.95,
        head_scale: 1.38,
        arm_mul: 1.4,
        torso_mul: 0.95,
        ankle: Sides(v(-1.6, 1.6, h), v(1.6, 1.6, h)),
        hand: Sides(v(REACH[0], REACH[1], zs(1.6)), v(BANK[0] - 0.9, BANK[1] - 0.2, zs(2.9))),
        elbow_pole: Sides(v(-1.0, 0.2, 0.6), v(1.0, 0.4, 0.4)),
        ..Pose::default()
    }
    .solve();
    let s = js.s;
    let rc = js.rc;
    let mut ops = torso(&js, -0.3, 0.9);
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&js, sx, 0.7, true));
    }
    let mut hops = Vec::<Op>::new();
    // right hand reaching out, palm down, fingers curling down into the water
    hops.extend(hand(
        cfg,
        js.wrist[-1.0],
        (js.hand[-1.0] - js.elbow[-1.0] + v(0.0, 0.0, -0.5)).unit(),
        v(0.0, 0.0, -1.0),
        1.2,
        16.0,
        30.0,
        1.0,
    ));
    // left hand hooked over the bank stone
    hops.extend(hand(
        cfg,
        js.wrist[1.0],
        (js.hand[1.0] - js.elbow[1.0] + v(0.8, 0.6, -0.9)).unit(),
        v(0.0, 0.0, -1.0),
        1.1,
        14.0,
        40.0,
        0.9,
    ));
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, zs(17.0)), h1);
    f.apply_ops(&ops);
    f.apply_each(&hops);
    // skinny forearm tendons, kept printable
    for sx in [-1.0, 1.0] {
        if cfg.fdm {
            f.add(Cone(js.sh[sx], js.elbow[sx], 0.68, 0.62), 0.2);
        }
        f.add(Cone(js.elbow[sx], js.wrist[sx], fp(0.5, 0.62), fp(0.42, 0.56)), 0.2);
    }

    // gaunt ribcage, spine knobs, fin-crest
    let (chest, neck) = (js.chest, js.neck);
    let (up_c, fwd_c, sd_c) = (rc * UP, rc * v(0.0, -1.0, 0.0), rc * v(1.0, 0.0, 0.0));
    if !cfg.fdm {
        for i in 0..4 {
            for sx in [-1.0, 1.0] {
                let mut pts = Vec::new();
                for a in linspace(0.15, 1.15, 6) {
                    let q = chest
                        + up_c * (0.6 - 0.9 * i as f64) * s
                        + (sd_c * sx * a.sin() * 3.0 - fwd_c * (a.cos() * 2.2 - 0.05)) * s;
                    let tp = f.surface_point(q + (q - chest) * 0.6, (chest - q).unit(), 4.0);
                    if let Some(tp) = tp {
                        pts.push(tp);
                    }
                }
                if pts.len() >= 3 {
                    // rib grooves between the ribs
                    f.sub(even(&pts, 0.12), 0.08);
                }
            }
        }
    }
    let back = -fwd_c;
    // spine knobs down the hunched back
    for i in 0..6 {
        let q = neck + (chest - neck) * (0.25 + 0.3 * i as f64) - up_c * 0.3 * i as f64 * s;
        let tp = f.surface_point(q + back * 4.0, -back, 6.0);
        if let Some(tp) = tp {
            f.add(Sphere(tp, fp(0.36, 0.5)), 0.12);
        }
    }
    // fin-crest of spines down the nape, joined by a web
    for i in 0..5 {
        let q = neck + (chest - neck) * (0.05 + 0.18 * i as f64) - up_c * 0.15 * i as f64 * s;
        let tp = f.surface_point(q + back * 4.0, -back, 6.0);
        if let Some(tp) = tp {
            let ln = 1.5 - 0.2 * i as f64;
            f.add(Cone(tp - back * 0.2, tp + (back + up_c * 0.6).unit() * ln, fp(0.32, 0.5), fp(rf(0.12), 0.45)), 0.08);
        }
    }

    // head
    let (cs, rh, hs) = (js.head, js.rh, js.hs);
    let ps = |q: V3| cs + rh * (q * hs);
    let e = |q: V3, r: V3| Ellipsoid(ps(q), r * hs, rh);
    let (up_h, fwd_h, sd_h) = (rh * UP, rh * v(0.0, -1.0, 0.0), rh * v(1.0, 0.0, 0.0));
    // scrawny neck
    f.add(Cone(neck - up_c * 0.6 * s, ps(v(0.0, 0.4, -1.2)), 1.0 * s, 1.15 * s), 0.4);
    // round skull
    f.add(e(v(0.0, 0.3, 0.3), v(2.1, 2.2, 1.95)), 0.4);
    // wide upper jaw / snout
    f.add(e(v(0.0, -1.0, -0.9), v(2.0, 1.7, 1.1)), 0.5);
    // lower jaw, dropped open
    f.add(e(v(0.0, -0.7, -2.0), v(1.85, 1.6, 0.6)), 0.45);
    // heavy brow
    f.add(e(v(0.0, -1.9, 0.35), v(1.6, 0.45, 0.35)), 0.3);
    // gaping mouth: a wide wedge carved between the jaws, then needle teeth top and bottom
    f.sub(e(v(0.0, -1.75, -1.55), v(1.5, 1.2, 0.42)), 0.12);
    for sx in [-1.0, 1.0] {
        // corners of the mouth
        f.sub(Sphere(ps(v(sx * 1.45, -1.25, -1.5)), 0.32 * hs), 0.1);
    }
    let nt = cfg.choose(9, 5);
    for j in 0..nt {
        let a = (j as f64 / (nt as f64 - 1.0) - 0.5) * 2.2;
        let top = ps(v(a.sin() * 1.45, -1.05 - a.cos() * 1.15, -1.18));
        let bot = ps(v(a.sin() * 1.35, -0.95 - a.cos() * 1.05, -1.92));
        let ln = (0.62 - 0.12 * a.abs()) * hs;
        f.add(Cone(top + up_h * 0.15, top - up_h * ln, fp(0.26, 0.5), fp(rf(0.08), 0.44)), 0.03);
        if j % 2 == 0 || cfg.fdm {
            f.add(Cone(bot - up_h * 0.15, bot + up_h * ln * 0.85, fp(0.24, 0.5), fp(rf(0.08), 0.44)), 0.03);
        }
    }
    // flat slit-nosed snout
    for sx in [-1.0, 1.0] {
        f.sub(Ellipsoid(ps(v(sx * 0.35, -2.25, -0.55)), v(0.1, 0.3, 0.16) * hs, rh * rot(0.0, 0.0, sx * 25.0)), 0.05);
    }
    // bulging round eyes in lid rims
    for sx in [-1.0, 1.0] {
        let ec = ps(v(sx * 0.95, -1.75, 0.0));
        f.add(Sphere(ec, 0.6 * hs), 0.15);
        f.add(Ring(ec + fwd_h * 0.12 * hs, (fwd_h + sd_h * sx * 0.35).unit(), 0.55 * hs, rf(0.15)), 0.06);
        // pupil pit
        f.sub(Sphere(ec + (fwd_h + sd_h * sx * 0.3).unit() * 0.62 * hs, 0.16 * hs), 0.04);
    }
    // finned ears, swept back: three spines joined by a web
    for sx in [-1.0, 1.0] {
        let e0 = ps(v(sx * 1.9, 0.3, -0.2));
        let tips = [ps(v(sx * 2.6, 2.0, 0.9)), ps(v(sx * 2.9, 1.7, -0.1)), ps(v(sx * 2.6, 1.3, -1.1))];
        for tp in tips.iter().copied() {
            f.add(Cone(e0, tp, fp(0.3, 0.5), fp(rf(0.12), 0.42)), 0.06);
        }
        f.add(Slab([e0, tips[0], tips[1]], fp(0.66, 0.8)), 0.05);
        f.add(Slab([e0, tips[1], tips[2]], fp(0.66, 0.8)), 0.05);
    }
    // warts and lumps on the skull
    for _ in 0..7 {
        let a = rng.uniform(0.0, TAU);
        let q = ps(v(a.cos() * 1.6, 0.4 + a.sin() * 1.6, 1.2 + rng.uniform(-0.3, 0.4)));
        f.add(Sphere(q, fp(0.22, 0.4)), 0.06);
    }
    // long lank weed-hair from the crown, down the back and shoulders into the water
    let nh = cfg.choose(22, 10);
    for j in 0..nh {
        let a = PI * (-0.15 + 1.3 * j as f64 / (nh as f64 - 1.0));
        let root = ps(v(a.cos() * 1.7, 0.6 + a.sin() * 1.5, 1.5));
        let out = (root - cs).unit();
        let drop = rng.uniform(4.0, 7.0);
        let mid = root + out * 1.0 + back * 0.6 - v(0.0, 0.0, drop * 0.4);
        let mut end = mid + out * 0.6 + back * 0.4 - v(0.0, 0.0, drop * 0.6);
        end[2] = end[2].max(w - 0.3);
        f.add(Tube::new(&[root, mid, end], &[fp(0.34, 0.62), fp(0.32, 0.6), fp(rf(0.2), 0.56)], false), 0.1);
    }
    // pondweed draped over the right shoulder, with little leaves
    let sh_r = js.sh[-1.0];
    let wpts = [
        sh_r + back * 1.2 + up_c * 0.8,
        sh_r + up_c * 1.2,
        sh_r - fwd_c * 1.2 + up_c * 0.3,
        sh_r - fwd_c * 1.6 - v(0.0, 0.0, 2.5),
    ];
    f.add(even(&wpts, fp(0.34, 0.5)), 0.12);
    for j in 0..5 {
        let t = 0.15 + 0.17 * j as f64;
        let i0 = ((t * 3.0) as usize).min(2);
        let q = wpts[i0] + (wpts[i0 + 1] - wpts[i0]) * (t * 3.0 - i0 as f64);
        let d = rng.normal3(0.0, 1.0).unit();
        f.add(Ellipsoid(q + d * 0.4, v(0.6, fp(0.36, 0.5), fp(0.34, 0.5)), M3::ID), 0.06);
    }
    // clammy skin
    let skin = Noise3::new(0.9, SEED);
    f.ripple(0.3, |p| 0.04 * skin.at(p));
    f.floor(h - 0.6);
    f.within(r_top - 0.25);
    let head_top =
        [v(0.0, 0.3, 2.25), v(-2.6, 2.0, 0.9), v(2.6, 2.0, 0.9)].map(|q| ps(q)[2]).into_iter().fold(f64::MIN, f64::max) - h;
    let m = largest(f.to_solid()?);

    // the pond: water, ripples, bank, reeds, lily pads, toy boat
    let mut gops = Vec::new();
    let water = Arc::new(Noise3::new(0.7, SEED + 9));
    gops.push(add(
        Displace(
            Cuboid(v(0.0, 0.0, (h + w) / 2.0 - 0.3), v(r_top, r_top, (w - h) / 2.0 + 0.3), 0.2, M3::ID),
            relief(&water, 0.07, V3::splat(1.0)),
            0.1,
        ),
        0.0,
    ));
    let waist = js.pelvis + js.rp * v(0.0, 0.0, 2.6 * s);
    // rings spreading from the waist
    for (j, r) in [3.6, 4.8, 6.0].into_iter().enumerate() {
        gops.push(add(Ring(v(waist[0], waist[1], w - 0.15), UP, r, fp(0.34 + 0.03 * (2.0 - j as f64), 0.5)), 0.08));
    }
    // rings round the trailing fingers
    for r in [0.9, 1.7] {
        gops.push(add(Ring(v(REACH[0] - 0.4, REACH[1] - 1.6, w - 0.15), UP, r, fp(0.32, 0.48)), 0.08));
    }
    // stony bank behind, on his left
    let V3([bx, by, _]) = BANK;
    gops.push(add(Ellipsoid(v(bx + 0.4, by + 0.4, w + 0.7), v(2.3, 2.0, 1.9), rot(0.0, 10.0, 30.0)), 0.0));
    gops.push(add(Ellipsoid(v(bx + 2.6, by + 3.6, w + 0.3), v(2.6, 3.0, 1.4), rot(0.0, 0.0, 10.0)), 0.8));
    gops.push(add(Ellipsoid(v(bx - 1.4, by + 5.6, w + 0.1), v(2.8, 2.0, 0.9), M3::ID), 0.8));
    gops.push(add(Ellipsoid(v(-6.0, 6.0, w + 0.0), v(2.6, 2.2, 0.8), rot(0.0, 0.0, -20.0)), 0.8));
    // plants: kept out of the rock noise
    let mut pops = Vec::new();
    for c in [(bx + 2.4, by + 4.6), (bx + 3.4, by + 2.6), (bx - 0.6, by + 6.6), (-6.6, 6.6), (-7.4, 4.8)] {
        let b = v(c.0, c.1, w);
        for _ in 0..3 {
            let tip = b + v(rng.uniform(-1.0, 1.0), rng.uniform(-0.6, 0.8), rng.uniform(4.0, 7.0));
            // reeds
            pops.push(add(Cone(b, tip, fp(0.34, 0.62), fp(rf(0.16), 0.56)), 0.05));
        }
    }
    // a bulrush with its brown head
    let bul = v(bx + 3.0, by + 3.8, w);
    let bt = bul + v(-0.4, 0.2, 7.4);
    pops.push(add(Cone(bul, bt, fp(0.4, 0.62), fp(0.36, 0.58)), 0.05));
    pops.push(add(Cone(bt - v(0.0, 0.0, 2.4), bt - v(0.0, 0.0, 0.2), 0.62, 0.6), 0.15));
    pops.push(add(Cone(bt - v(0.0, 0.0, 0.2), bt + v(0.0, 0.0, 0.8), fp(0.3, 0.56), fp(rf(0.15), 0.52)), 0.05));
    // lily pads with a notch, and a flower
    for (c, r, a) in [((-6.4, -2.6), 1.7, 30), ((-4.0, 2.8), 1.3, 120), ((-7.2, 0.2), 1.1, 250), ((1.6, -8.4), 1.2, 200)] {
        let cc = v(c.0, c.1, w - 0.12);
        gops.push(add(flat_ellipse(cc, v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), UP, r, r * 0.92, fp(0.34, 0.5)), 0.05));
        let u = v((a as f64).to_radians().cos(), (a as f64).to_radians().sin(), 0.0);
        let cz = cc + v(0.0, 0.0, 0.3);
        let across = u.cross(UP) * 0.5 * r;
        gops.push(sub(Slab([cz, cz + u * 2.0 * r + across, cz + u * 2.0 * r - across], 0.4), 0.03));
    }
    let fl = v(-6.6, -2.4, w + 0.25);
    // water-lily flower petals
    for j in 0..6 {
        let a = TAU * j as f64 / 6.0;
        let d = v(a.cos(), a.sin(), 0.9);
        pops.push(add(
            Ellipsoid(
                fl + d * 0.45,
                v(fp(0.45, 0.55), fp(0.36, 0.45), 0.6),
                rot(0.0, 0.0, a.to_degrees()) * rot(0.0, -40.0, 0.0),
            ),
            0.05,
        ));
    }
    pops.push(add(Sphere(fl + v(0.0, 0.0, 0.4), 0.4), 0.05));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    let rock_fn = crust(SEED, 0.45, 0.06, 1.0);
    ground.ripple(0.5, |p| if p[2] > (w + 0.15) { rock_fn(p) * ((p[2] - w - 0.15) * 2.0).clamp(0.0, 1.0) } else { 0.0 });
    // the toy boat: a little wooden hull with a deck line, a mast and a triangular sail
    let mut bops = Vec::new();
    let mb = rot(0.0, 0.0, 35.0);
    let (ax_b, sd_b) = (mb * v(1.0, 0.0, 0.0), mb * v(0.0, 1.0, 0.0));
    let hc = v(BOAT[0], BOAT[1], w + 0.2);
    bops.push(add(Ellipsoid(hc, v(2.3, 0.95, 0.85), mb), 0.0));
    // prow
    bops.push(add(Cone(hc + ax_b * 1.8, hc + ax_b * 2.9 + v(0.0, 0.0, 0.5), 0.6, fp(0.3, 0.45)), 0.4));
    // flat deck
    bops.push(sub(Cuboid(hc + v(0.0, 0.0, 1.55), v(3.5, 1.5, 0.75), 0.05, mb), 0.1));
    if !cfg.fdm {
        // shallow well
        bops.push(sub(Ellipsoid(hc + v(0.0, 0.0, 0.8), v(1.6, 0.5, 0.3), mb), 0.08));
    }
    let mast_b = hc + ax_b * 0.2 + v(0.0, 0.0, 0.4);
    let mast_t = mast_b + v(0.0, 0.0, 3.4);
    bops.push(add(Cone(mast_b, mast_t, fp(0.34, 0.5), fp(0.3, 0.48)), 0.05));
    // sail
    let (head, foot) = (mast_t - v(0.0, 0.0, 0.3) + sd_b * 0.1, mast_b + v(0.0, 0.0, 0.6));
    bops.push(add(Slab([head, foot + sd_b * 0.1, foot - ax_b * 1.5 + sd_b * 0.3], fp(0.7, 0.85)), 0.05));
    // ripples round the boat
    for r in [2.6, 3.4] {
        bops.push(add(Ring(v(hc[0], hc[1], w - 0.15), UP, r, fp(0.32, 0.48)), 0.08));
    }
    bops.extend(pops);
    let boat = Field::from_ops(&bops, cfg.vox(0.07), 0.6);
    let mut out = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    for mut g in [ground, boat] {
        g.floor(h - 0.6);
        g.within(r_top - 0.3);
        out = out.union(&g.to_solid()?);
    }
    figure(out.union(&m), &[("head_top", head_top)])
}
