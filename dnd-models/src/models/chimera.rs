//! Chimera, Large, 50 mm base: three beasts in one body stalking across a rocky ledge: the lion's maned
//! head lowered in a snarl at the front, a goat's head rising from the middle of the back on its own neck,
//! bleating, with heavy ram horns curling round its ears, and a dragon's head at the end of the tail,
//! which rears up over the back on a serpentine neck, jaws open to breathe fire; leathery bat wings
//! half spread between them. Scorched ground and a charred shield lie round it.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{frame, linspace, rot, v, M3, UP, V3};
use crate::kits::fur;
use crate::kits::monster::num::{largest, mean};
use crate::kits::monster::{bugbear, imp, lion, wolf, young_dragon};
use crate::kits::parts;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Op, Ring, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const SCALE: f64 = 1.9;
const TAIL: &[V3] = &[v(0.0, 7.2, 9.0), v(0.2, 8.8, 10.0), v(0.5, 9.9, 12.0), v(0.6, 9.9, 14.4), v(0.4, 8.7, 16.2), v(0.1, 7.0, 17.3)];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1140;
    let dd = 25.0;
    let (_, top_, _) = base_dims(dd);
    let h = cfg.vox(cfg.pick(0.08, 0.09));
    let g = top_ + 0.15;
    let s = lion::skeleton(g);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    // ---- torso: deep chest, heavy shoulders, straight back, slim loin, rounded haunches
    ops.push(add(Ellipsoid(v(0.0, -1.0, g + 8.5), v(2.25, 3.6, 2.4), rot(-3.0, 0.0, 0.0)), 0.0)); // ribcage
    ops.push(add(Ellipsoid(v(0.0, -3.6, g + 7.8), v(1.9, 1.7, 2.2), M3::ID), 0.9)); // deep chest
    ops.push(add(Ellipsoid(v(0.0, -4.5, g + 8.4), v(1.4, 1.1, 1.5), M3::ID), 0.6)); // point of the chest
    ops.push(add(Ellipsoid(v(0.0, 2.6, g + 8.9), v(1.75, 2.6, 1.75), M3::ID), 0.9)); // slim loin
    ops.push(add(Ellipsoid(v(0.0, 5.6, g + 9.0), v(2.0, 2.0, 1.9), rot(-8.0, 0.0, 0.0)), 0.9)); // rump
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 1.4, -3.0, g + 9.4), v(0.8, 1.5, 1.8), rot(-30.0, sx * 10.0, 0.0)), 1.0)); // shoulder blade
        ops.push(add(Ellipsoid(v(sx * 1.15, -2.9, g + 10.3), v(0.55, 1.1, 0.4), rot(-20.0, 0.0, 0.0)), 0.9)); // blade tip, standing up in the stalk
        ops.push(add(Ellipsoid(v(sx * 1.75, -3.3, g + 7.2), v(0.9, 1.3, 1.7), rot(20.0, 0.0, 0.0)), 0.6)); // deltoid / triceps mass
        ops.push(add(Ellipsoid(v(sx * 1.45, 5.2, g + 7.2), v(1.15, 2.4, 2.4), rot(22.0, 0.0, 0.0)), 0.8));
        // haunch
    }
    // ---- neck, carried low and forward
    ops.push(add(Cone(v(0.0, -3.8, g + 9.2), v(0.25, -6.3, g + 8.4), 1.75, 1.35), 0.8));
    ops.push(add(Ellipsoid(v(0.1, -5.0, g + 8.7), v(1.6, 1.6, 1.5), M3::ID), 0.7));
    // ---- legs
    for key in ["rf", "lf"] {
        let jj = s.leg(key);
        ops.extend(wolf::foreleg_ops(cfg, jj));
        let [_, el, wr, _] = *jj;
        let mut fwd = v(1.0, 0.0, 0.0).cross((wr - el).unit()).unit();
        if fwd[1] > 0.0 {
            fwd = -fwd;
        }
        ops.push(add(bugbear::seg_ell(el, wr, 0.3, v(1.0, 1.05, 1.5), fwd * 0.15, fwd), 0.4)); // big cat forearm
        ops.push(add(Cone(el, wr, 0.95, 0.72), 0.35)); // heavy wrist and lower forearm
    }
    for key in ["lh", "rh"] {
        ops.extend(wolf::hindleg_ops(cfg, s.leg(key)));
        let (hp, st) = (s.leg(key)[0], s.leg(key)[1]);
        ops.push(add(bugbear::seg_ell(hp, st, 0.55, v(1.15, 1.3, 1.8), v(0.0, 0.0, 0.0), v(0.0, -1.0, 0.0)), 0.6));
        // thick thigh
    }
    let paws = vec![
        ("rf", v(0.0, -1.0, 0.0), v(0.0, 0.0, 1.0), true, -1.0, false, 1.2),
        ("lh", v(0.0, -1.0, 0.0), v(0.0, 0.0, 1.0), false, 1.0, false, 1.1),
        ("rh", v(0.0, -1.0, 0.0), v(0.0, 0.0, 1.0), false, -1.0, false, 1.1),
        ("lf", v(0.0, 0.34, -0.94), v(0.0, -0.94, -0.34), true, 1.0, true, 1.15),
    ];
    for (key, f_, u_, front, side, pads, sc) in paws.iter().copied() {
        let foot = s.leg(key)[3];
        let c = if key == "lf" { foot + v(0.0, 0.45, -0.35) } else { v(foot[0], foot[1] - 0.2, g - 0.1) };
        let [b, d] = wolf::paw_ops(cfg, c, f_, u_, sc, front, side, pads);
        ops.extend(b);
        det.extend(d);
    }
    // ---- tail: long and thick, nearly even to a rounded tip
    let (tpts, tu) = fur::catmull(&TAIL.iter().copied().map(|V3([x, y, z])| v(x, y, g + z)).collect::<Vec<_>>(), 200);
    let tr = |q: f64| 0.95 - 0.35 * q; // a neck, not a tail: thick to the end
    for i in 0..tpts.len() - 1 {
        ops.push(add(Cone(tpts[i], tpts[i + 1], cfg.r_haft(tr(tu[i])), cfg.r_haft(tr(tu[i + 1]))), if i != 0 { 0.15 } else { 0.6 }));
    }
    ops.push(add(Sphere(tpts[tpts.len() - 1], cfg.r_haft(tr(1.0))), 0.1));
    // belly plates down the inside of the serpentine neck's curve, so it reads as a dragon's neck
    let tcen = mean(&tpts);
    for i in (8..tpts.len() - 6).step_by(5) {
        let tg = (tpts[(i + 1).min(tpts.len() - 1)] - tpts[i - 1]).unit();
        let nin = tcen - tpts[i];
        let nin = (nin - tg * nin.dot(tg)).unit();
        let rr_ = cfg.r_haft(tr(tu[i]));
        let mm = M3([tg.cross(nin).unit(), tg, nin]);
        ops.push(add(Ellipsoid(tpts[i] + nin * rr_ * 0.72, v(rr_ * 0.8, cfg.pick(0.42, 0.6), rr_ * cfg.pick(0.34, 0.45)), mm), 0.12));
    }
    // ---- head
    let (hc, h_r) = (s.head_c, s.head_r);
    let (hb, hd, he) = lion::head_ops(cfg, hc, h_r, 1.0, 30.0, V3::splat(1.0));
    ops.extend(hb);
    // ---- mane: layered masses round the head and over the shoulders, hanging under the chest
    let pt = |q: V3| hc + (h_r * q);
    ops.push(add(Ellipsoid(pt(v(0.0, 1.4, 0.1)), v(2.9, 2.6, 2.7), h_r), 0.8));
    ops.push(add(Ellipsoid(pt(v(0.0, 2.6, -0.5)), v(2.6, 2.4, 2.4), h_r), 0.8));
    ops.push(add(Ellipsoid(v(0.0, -4.0, g + 8.3), v(2.4, 2.4, 2.5), M3::ID), 0.8));
    ops.push(add(Ellipsoid(v(0.0, -3.2, g + 6.2), v(1.5, 2.6, 1.2), M3::ID), 0.7)); // chest fringe

    // ---- bat wings rooted over the shoulder blades, half spread and raised
    let mut wing_ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let sh = v(sx * 1.1, -2.6, g + 10.4);
        let (bones, mem) = imp::wing(cfg, sx, sh, v(sx * 1.6, 1.8, g + 9.0));
        wing_ops.extend(mem);
        wing_ops.extend(bones);
    }
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 1.2, -2.5, g + 10.2), v(0.8, 1.0, 0.7), M3::ID), 0.5));
        // wing roots
    } // wing roots
      // ---- the goat: a neck rising from the middle of the back, the head turned to its left, bleating
    let gn0 = v(0.0, 1.8, g + 9.6); // rooted behind the wing roots, so the neck shows
    let gs = 1.5; // goat head scale
    let gc = v(1.0, 0.4, g + 17.0); // cranium centre, held up clear of the wings
    let g_r = rot(-25.0, 0.0, 22.0); // muzzle raised, turned to its left
    let gp = |q: V3| gc + g_r * (q * gs);
    ops.extend(parts::bezier_tube_ops(gn0, gn0 + v(0.2, -0.2, 2.6), gp(v(0.0, 0.9, -0.4)), 1.35, 0.95, 10, 0.6));
    ops.push(add(Ellipsoid(gp(v(0.0, 0.2, 0.15)), v(0.85, 1.05, 0.85) * gs, g_r), 0.0)); // cranium
    ops.push(add(Ellipsoid(gp(v(0.0, -1.3, -0.25)), v(0.55, 1.25, 0.55) * gs, g_r), 0.35)); // long straight nose
    ops.push(add(Ellipsoid(gp(v(0.0, -2.3, -0.42)), v(0.42, 0.45, 0.42) * gs, g_r), 0.25)); // muzzle
    ops.push(add(Ellipsoid(gp(v(0.0, -1.7, -0.95)), v(0.36, 0.7, 0.24) * gs, g_r * rot(-20.0, 0.0, 0.0)), 0.15)); // open lower jaw
    let n_body = ops.len();
    ops.extend(wing_ops);
    let mut f = Field::from_ops(&ops, h, 1.4);
    let mc = hc;
    f.map(|p, d| {
        let near = d.abs() < 0.6 && p[1] < 1.0 && p[1] > -7.0 && p[2] > g + 5.0;
        let [xs, ys, zs] = p.0;
        let ang = (zs - (mc[2] + 0.3)).atan2(xs - mc[0]);
        let rad = (zs - (mc[2] + 0.3)).hypot(xs - mc[0]);
        let fade = ((0.8 - ys) / 2.6).clamp(0.0, 1.0).powf(1.5);
        let locks = 0.12 * (14.0 * ang + 0.8 * ys).sin() * (rad / 3.0).clamp(0.0, 1.0) * fade;
        if near {
            d + locks
        } else {
            d
        }
    });
    // ---- coat: short and sleek, fine streaks (resin) over a faint ripple
    let (n1, n2) = (Arc::new(Noise3::new(1.6, seed)), Arc::new(Noise3::new(0.45, seed + 1)));
    f.map(|p, d| {
        let band = d.abs() < 0.5;
        let [xb, yb, zb] = p.0;
        let disp = cfg.pick(0.035, 0.05) * n1.at(p)
            + if cfg.fdm { 0.0 } else { 0.008 * (26.0 * (xb * 0.55 + zb * 0.85) + 2.5 * n2.at(v(xb, yb * 0.3, zb))).sin() };
        if band {
            d + disp
        } else {
            d
        }
    });
    f.apply_each(&det);
    f.apply_each(&hd);
    f.apply_each(&he);
    f.apply_each(&ops[n_body..]);
    // ---- goat details: beard, eyes, drooping ears, spiral ram horns ringed along their length
    f.apply_ops(&parts::bezier_tube_ops(
        gp(v(0.0, -1.9, -0.9)),
        gp(v(0.0, -1.8, -1.5)),
        gp(v(0.05, -1.5, -2.1)),
        cfg.r_feature(0.5),
        cfg.tip(0.14),
        6,
        0.12,
    ));
    for sx in [-1.0, 1.0] {
        f.add(Sphere(gp(v(sx * 0.62, -0.55, 0.32)), cfg.r_feature(0.34)), 0.06); // eye
        f.sub(Ellipsoid(gp(v(sx * 0.8, -0.55, 0.32)), v(0.09, 0.26, 0.09), g_r), 0.02); // slot pupil
        f.apply_ops(&parts::bezier_tube_ops(
            gp(v(sx * 0.75, 0.35, 0.1)),
            gp(v(sx * 1.4, 0.5, -0.35)),
            gp(v(sx * 1.55, 0.2, -0.85)),
            cfg.r_feature(0.46),
            cfg.r_feature(0.28),
            6,
            0.1,
        )); // drooping ear

        // ram horns: up off the crown, curling back, down behind the ear and forward round it in a
        // tightening spiral that drifts outward, with a ridged front face (growth ridges)
        let hb0 = v(sx * 0.45, 0.35, 0.8);
        let r0 = 0.95;
        let c0 = hb0 - v(0.0, 0.0, r0);
        let mut horn = Vec::new();
        for a in linspace(0.0, 1.75 * PI, 26) {
            let rr_ = r0 * (1.0 - 0.42 * a / (1.75 * PI));
            horn.push(gp(c0 + v(sx * 0.38 * a / PI, rr_ * a.sin(), rr_ * a.cos())));
        }
        let rs = linspace(0.0, 1.0, 26).map(|u| cfg.r_feature((0.42 - 0.3 * u) * gs)).collect::<Vec<_>>();
        for i in 0..25 {
            f.add(Cone(horn[i], horn[i + 1], rs[i], rs[i + 1]), 0.08);
        }
        for i in (2..22).step_by(2) {
            // growth ridges across the front face
            f.add(Ring(horn[i], (horn[i + 1] - horn[i - 1]).unit(), rs[i] * 0.95, cfg.pick(0.08, 0.14)), 0.03);
        }
    }
    let neck_end = tpts[tpts.len() - 1];
    let neck_dir = (tpts[tpts.len() - 1] - tpts[tpts.len() - 6]).unit();
    // keep everything above the ground plane
    f.map(|p, d| d.max(top_ - 0.6 - p[2]));
    let top = f.surface_point(v(-1.25, -2.85, g + 9.0), v(0.0, 0.0, 1.0), 4.0);
    let top = top.map(|top| (top[2] - top_) * SCALE); // -> info
    let m_body = f.to_solid()?;
    // ---- the dragon head on the end of the neck: built at its own scale in its own field, scaled 0.42
    let (hb, hd, info) = young_dragon::head_ops(cfg, V3::splat(0.0), rot(10.0, 0.0, 0.0), 32.0); // the kit's own orientation

    // at this scale the kit's outer horn growth-ring grooves cut right through the thin horn: keep only the rings
    // on the thick inner half of each horn, so the tips stay on
    let near_tip = |c: V3| {
        info.horns
            .iter()
            .any(|&[b0, b1, b2]| (c - b0).len() > 0.4 * ((b1 - b0).len() + (b2 - b1).len()) && (c - b2).len() < (b2 - b0).len())
    };
    // each groove is a flat ellipsoid: its center is the middle of its box
    let hd: Vec<Op> = hd
        .into_iter()
        .filter(|o| {
            let (lo, hi) = o.prim.bbox();
            !(o.cut && near_tip((lo + hi) * 0.5))
        })
        .collect();
    let (lo, hi) = hb.iter().chain(&hd).filter(|o| !o.cut).map(|o| o.prim.bbox()).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap();
    let mut hf = Field::new(lo - V3::splat(0.8), hi + V3::splat(0.8), cfg.vox(0.11));
    hf.apply_ops(&hb);
    hf.apply_each(&hd);
    young_dragon::eye_details(&mut hf, &info.eyes);
    let hs = 0.42;
    // FDM: swell the whole head field a little so its teeth, horn tips and brow spines survive the nozzle
    let swell = cfg.pick(0.0, 0.45);
    hf.map(|_, d| d - swell);
    // the kit's horn growth-ring grooves sever the last few tenths of each horn tip in this head field;
    // keep the head's main body (each dropped tip is about 0.45 mm^3 at the final scale)
    let head_m = largest(hf.to_solid()?);
    let toff = neck_end + neck_dir * 0.4 + v(0.0, -0.9, 0.35);
    // pitched up as a mesh
    let dragon = head_m.rotate(-28.0, 0.0, 0.0).scale(hs, hs, hs).translate(toff[0], toff[1], toff[2]);
    let m_body = m_body.union(&dragon);
    // ---- a gout of flame from the dragon's open jaws, rolling forward and down toward the scorched rock
    let rx = rot(-28.0, 0.0, 0.0);
    let mouth = rx * ((info.mouth0 + info.mouth1) * 0.5) * hs + toff;
    let fdir = v(0.85, -0.25, -0.45).unit(); // out over its left flank and down, clear of the goat
    let nfl = Arc::new(Noise3::new(0.6, seed + 21));
    let mut fops = vec![add(Cone(mouth - fdir * 0.2, mouth + fdir * 3.8, cfg.r_haft(0.45), 1.3), 0.0)];
    for j in 0..7 {
        // tongues licking off the gout
        let a = 2.0 * PI * j as f64 / 7.0;
        let (uu, vv, _) = frame(fdir, UP);
        let side = uu * a.cos() + vv * a.sin();
        let q0 = mouth + fdir * (1.6 + 0.3 * j as f64) + side * 0.5;
        let ops_l = parts::bezier_tube_ops(
            q0,
            q0 + fdir * 1.6 + side * 0.9,
            q0 + fdir * 2.6 + side * 1.0 + v(0.0, 0.0, 0.8),
            0.55,
            cfg.tip(0.14),
            6,
            0.25,
        );
        fops.extend(ops_l);
    }
    fops.push(add(Ellipsoid(mouth + fdir * 4.3, v(1.5, 1.5, 1.3), M3::ID), 0.6)); // the billowing head of the gout
    let mut ff = Field::from_ops(&fops, cfg.vox(0.09), 0.6);
    ff.map(|p, d| d + 0.18 * nfl.at(p));
    let m_body = m_body.union(&ff.to_solid()?);
    // ---- rocky ledge: a slab, a gnawed bone, grass tufts, pebbles
    let t = top_ + 0.1;
    let mut gops = vec![
        add(Ellipsoid(v(-6.6, 6.2, top_ + 0.4), v(3.0, 2.2, 1.6), rot(0.0, 8.0, 30.0)), 0.2),
        add(Ellipsoid(v(-8.2, 3.6, top_ + 0.2), v(1.6, 1.3, 1.1), rot(0.0, -10.0, 60.0)), 0.4),
        add(Ellipsoid(v(-5.0, 8.8, top_ + 0.1), v(1.3, 1.1, 0.8), rot(0.0, 0.0, 10.0)), 0.35),
        sub(Ellipsoid(v(-4.6, 4.8, top_ + 2.4), v(2.0, 2.0, 0.9), rot(0.0, 30.0, 30.0)), 0.2),
        sub(Cone(v(-9.4, 5.0, top_ + 2.2), v(-5.0, 8.6, top_ + 1.6), 0.16, 0.16), 0.05),
    ]; // weathered boulder; fractured face; crack
    let bc = v(-6.2, -6.6, t + 0.45); // gnawed bone
    let ba = v(1.0, -0.5, 0.0).unit();
    gops.push(add(Cone(bc - ba * 1.8, bc + ba * 1.8, cfg.r_haft(0.36), cfg.r_haft(0.32)), 0.1));
    for e in [-1.0, 1.0] {
        for o in [-1.0, 1.0] {
            gops.push(add(Sphere(bc + ba * e * 1.9 + v(-ba[1], ba[0], 0.0) * o * 0.3, cfg.r_haft(0.42)), 0.15));
        }
    }
    let mut rng = Rng::new(seed);
    for (cx, cy) in [(7.5, -6.0), (-9.0, -1.5), (4.0, -9.4)] {
        for _ in 0..9 {
            let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 0.8));
            let p0 = v(cx + r * a.cos(), cy + r * a.sin(), top_ - 0.2);
            let lean = rng.uniform(20.0, 45.0);
            let ln = rng.uniform(1.1, 1.8);
            let d = v(a.cos() * lean.to_radians().sin(), a.sin() * lean.to_radians().sin(), lean.to_radians().cos());
            gops.extend(parts::bezier_tube_ops(
                p0,
                p0 + v(0.0, 0.0, ln * 0.55) + d * ln * 0.15,
                p0 + d * ln,
                cfg.r_feature(0.3),
                cfg.r_feature(0.2),
                4,
                0.05,
            ));
        }
    }
    for (x, y, r) in [(9.4, 1.0, 0.7), (-2.0, -10.2, 0.6), (2.6, 10.4, 0.55)] {
        gops.push(add(Ellipsoid(v(x, y, top_), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    for (x, y, r) in [(6.5, -6.5, 2.6), (-7.5, -5.0, 2.0)] {
        // scorch marks: rings of blistered rock
        for j in 0..14 {
            let a = 2.0 * PI * j as f64 / 14.0;
            gops.push(add(Sphere(v(x + r * a.cos(), y + r * a.sin(), top_ + 0.05), cfg.r_feature(0.3)), 0.15));
        }
    }
    let sc = v(5.0, 7.6, top_ + 0.35); // charred, broken shield
    gops.push(add(Ellipsoid(sc, v(2.1, 1.9, 0.38), rot(8.0, -6.0, 20.0)), 0.0));
    gops.push(sub(Cone(sc + v(2.4, -1.6, 0.0), sc + v(0.4, 0.6, 0.0), 0.5, 0.5), 0.1)); // broken edge
    let mut gf = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    gf.map(|p, d| d.max(top_ - 0.6 - p[2]));
    let h50 = base_dims(DIAM).1;
    let fig = gf.to_solid()?.union(&m_body).scale(SCALE, SCALE, SCALE).translate(0.0, 0.0, h50 - SCALE * top_);
    let base = textured_base(DIAM, Style::Rocky, seed, cfg)?;
    let solid = base.union(&fig);
    Ok(Built { pieces: vec![("", solid)], info: top.map(|t| ("top", t)).into_iter().collect() })
}
