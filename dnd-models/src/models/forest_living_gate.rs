//! Living Tree Gatehouse (3x1). Pieces: gate, perch.
use crate::geom::{interp, linspace, v, V3};
use crate::kits::forest::{gate_plate, hedge, PH};
use crate::kits::village::{arange, bx, chain, cone, cyl, rod, sphere, union};
use crate::kits::village_organic::{bark_trunk, buttress_roots, leaf, leaf_spray};
use crate::kits::village_props::{deck, pin, stilts_lashing};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const TX: f64 = 21.0;
const Z_A: f64 = 54.0;
const AX: [f64; 7] = [-21.0, -11.55, -5.25, 0.0, 5.25, 11.55, 21.0];
const AZ: [f64; 7] = [38.0, 48.5, 52.5, 54.0, 52.5, 48.5, 38.0];
const Z_P: f64 = 52.0;
const FX: f64 = 38.05;
const FY: f64 = 12.65;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(330);
    let mut parts: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        parts.push(bark_trunk(cfg, s * TX, 0.0, PH - 0.3, Z_A - 4.0, &(|z| tr(z)), &mut rng, 10, None));
        let angs = if s < 0.0 { vec![100.0, 140.0, 180.0, 220.0, 260.0] } else { vec![80.0, 40.0, 0.0, -40.0, -80.0] };
        parts.push(buttress_roots(cfg, s * TX, 0.0, 5.6, &angs, &mut rng, 6.0, 4.5, 2.0));
    }
    // keep the arch clear of the perch deck (0.3 mm gap) so the perch seats on its pins
    parts.push(&arch(cfg, &mut rng) - &bx(-TX - 12.8, -TX + 12.8, -12.8, 12.8, Z_P - 0.3, 300.0));
    parts.extend([gate_leaf(cfg, -1.0), gate_leaf(cfg, 1.0)]);
    // latch block bridging the leaves
    parts.push(bx(-1.3, 0.7, -1.2, 1.2, PH + 14.0, PH + 18.0));
    // left tree: fork into four limbs ending in pins
    let tips = {
        let mut list = Vec::new();
        for sy in [-1.0, 1.0] {
            for sx in [-1.0, 1.0] {
                list.push([-TX + sx * 6.0, sy * 6.0]);
            }
        }
        list
    };
    for [x, y] in tips.iter().copied() {
        let (sx, sy) = ((x + TX) / 6.0, y / 6.0);
        let p0 = [-TX + 0.25 * sx, 0.25 * sy, 39.0];
        let p1 = [-TX + 0.55 * 6.0 * sx, 0.55 * 6.0 * sy, 45.5];
        let p2 = [x, y, Z_P - 3.5];
        parts.push(chain(&[V3(p0), V3(p1), V3(p2)], &[3.4, 1.75, 1.6], cfg.seg(24)));
        parts.push(cyl(x, y, Z_P - 3.6, 1.6, 3.6, cfg.seg(24)));
        parts.push(pin(cfg, x, y, Z_P));
    }
    // right tree: crown knot and leaf sprays
    parts.push(sphere(3.0, cfg.seg(24)).scale(1.0, 1.0, 0.8).translate(TX, 0.0, Z_A - 2.8));
    parts.push(leaf_spray(cfg, v(TX - 1.5, 1.0, Z_A - 1.5), 150.0, &mut rng, 6, 1.9));
    parts.push(leaf_spray(cfg, v(TX + 1.5, -1.0, Z_A - 1.5), -30.0, &mut rng, 6, 1.9));
    parts.extend([hedge(cfg, -FX, -27.0, &mut rng, [true, false]), hedge(cfg, 27.0, FX, &mut rng, [false, true])]);
    let keep_out = [
        vec![[-TX, 0.0, 8.6], [TX, 0.0, 8.6]],
        arange(-16.0, 16.5, 3.0).into_iter().map(|x| [x, 0.0, 2.6]).collect::<Vec<_>>(),
        [-33.0, 33.0].into_iter().map(|x| [x, 0.0, 7.5]).collect::<Vec<_>>(),
    ]
    .concat();
    let plate = gate_plate(cfg, 38.0, 12.5, &mut rng, &keep_out, 24.0, 14.0);
    let gate = &union(&[vec![plate], parts].concat()) ^ &bx(-FX, FX, -FY, FY, -1.0, 300.0);
    Ok(Built { pieces: vec![("gate", gate), ("perch", perch(cfg, &mut rng, &tips))], info: Vec::new() })
}

fn tr(z: f64) -> f64 {
    4.6 + 2.6 * (-(z - PH) / 3.5).exp()
}

fn arch_pts(s: f64) -> Vec<V3> {
    vec![
        v(s * TX, 0.0, 38.0),
        v(s * TX * 0.85, 0.0, 40.0),
        v(s * TX * 0.55, 0.0, 48.5),
        v(s * TX * 0.25, 0.0, 52.5),
        v(0.0, 0.0, Z_A),
    ]
}

fn arch_z(x: f64) -> f64 {
    interp(x, &AX, &AZ)
}

fn arch(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        parts.push(chain(&arch_pts(s), &[2.4, 2.3, 2.1, 1.85, 1.6], cfg.seg(24)));
    }
    // braid: two strands twisting round the limbs over x in [-6, 6]
    let sr = cfg.r_haft(0.9);
    for ph in [0.0, PI] {
        let mut pts: Vec<V3> = Vec::new();
        for x in linspace(-6.0, 6.0, 26) {
            let th = 2.0 * PI * 1.5 * (x + 6.0) / 12.0 + ph;
            pts.push(v(x, 1.9 * th.cos(), arch_z(x) + 1.9 * th.sin()));
        }
        parts.push(chain(&pts, &[sr], cfg.seg(12)));
    }
    // leaf sprays on the upper side
    for x in [-17.5, -14.5, -4.0, 17.2, 11.0, 5.0] {
        let z = arch_z(x);
        parts.push({
            let d_a = rng.uniform(0.0, 360.0);
            leaf_spray(cfg, v(x, 0.0, z + 1.0), d_a, rng, 6, 1.9)
        });
    }
    // hanging vine tendrils under the arch
    let vr = cfg.r_haft(0.5);
    for [x, l] in [[-3.5, 8.0], [3.5, 9.0], [8.5, 6.5]] {
        let z0 = arch_z(x) - 1.0;
        let pts = vec![v(x, 0.0, z0), v(x + 0.5, 0.3, z0 - l * 0.4), v(x + 1.0, 0.1, z0 - l * 0.75), v(x + 0.6, -0.3, z0 - l)];
        parts.push(chain(&pts, &[vr], cfg.seg(12)));
        for (k, V3([px, py, pz])) in pts[2..].iter().copied().enumerate() {
            parts.push(leaf(
                cfg,
                v(px, py, pz),
                90.0 + 180.0 * k as f64 + rng.uniform(-30.0, 30.0),
                rng.uniform(25.0, 40.0),
                1.8,
            ));
        }
    }
    union(&parts)
}

fn wave(xs: &[f64], z: f64, x_edge: f64, sgn: f64, row: i64) -> Vec<V3> {
    let amp = 0.9 * (if row.rem_euclid(2) == 0 { 1.0 } else { -1.0 });
    xs.iter().copied().map(|x| v(sgn * x, amp * (PI * (x - x_edge) / 3.2).sin(), z)).collect::<Vec<_>>()
}

fn gate_leaf(cfg: &Cfg, s: f64) -> Manifold {
    let xo = |z: f64| TX - tr(z) + 0.4;
    let xi = 1.6;
    let top_o = xo(PH + 30.0);
    let mut parts: Vec<Manifold> = Vec::new();
    let zs = linspace(PH - 0.3, PH + 30.0, 8).collect::<Vec<_>>();
    parts.push(chain(&zs.iter().copied().map(|z| v(s * xo(z), 0.0, z)).collect::<Vec<_>>(), &[1.2], cfg.seg(16)));
    parts.push(rod(v(s * xi, 0.0, PH - 0.3), v(s * xi, 0.0, PH + 33.0), 1.2, cfg.seg(16)));
    let ztop = |x: f64| -> f64 {
        let t = (top_o - x) / (top_o - xi);
        PH + 30.0 + 3.0 * (t.min(1.0).max(0.0) * PI / 2.0).sin()
    };
    let arc = linspace(0.0, 1.0, 8)
        .map(|t| v(s * (top_o + (xi - top_o) * t), 0.0, PH + 30.0 + 3.0 * (t * PI / 2.0).sin()))
        .collect::<Vec<_>>();
    parts.push(chain(&arc, &[1.0], cfg.seg(16)));
    let sr = cfg.r_haft(0.8);
    let mut k = 1.0;
    while xi + 3.2 * k < xo(PH + 15.0) - 2.4 {
        let x = xi + 3.2 * k;
        parts.push(cyl(s * x, 0.0, PH - 0.3, sr, ztop(x) - 0.3 - (PH - 0.3), cfg.seg(16)));
        k += 1.0;
    }
    for (row, zw) in [PH + 6.0, PH + 13.0, PH + 20.0, PH + 27.0].into_iter().enumerate() {
        let xe = xo(zw);
        let xs = [arange(xi, xe, 0.8), vec![xe]].concat();
        parts.push(chain(&wave(&xs, zw, 0.0, s, row as i64), &[cfg.r_haft(0.7)], cfg.seg(12)));
    }
    parts.push(rod(v(s * xo(PH + 2.0), 0.0, PH + 2.0), v(s * xi, 0.0, PH + 32.0), 0.9, cfg.seg(16)));
    for z in [PH + 6.0, PH + 24.0] {
        parts.push(stilts_lashing(cfg, s * TX, 0.0, z, tr(z), 1));
    }
    union(&parts)
}

fn perch(cfg: &Cfg, rng: &mut Rng, tips: &[[f64; 2]]) -> Manifold {
    let big_a = 12.5;
    let (deck_, zt) = deck(cfg, &[(-TX - big_a, -TX + big_a, -big_a, big_a, "x", vec!["x0", "x1", "y0", "y1"])], rng, Z_P, tips);
    let c = 10.6;
    let cp = cfg.pick(0.95, 1.0);
    let hp = 11.0;
    let mut posts: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (px, py) = (-TX + sx * c, sy * c);
            posts.extend([
                cyl(px, py, zt - 0.3, cp, hp + 0.3, cfg.seg(20)),
                sphere(cp * 1.25, cfg.seg(16)).translate(px, py, zt + hp),
            ]);
        }
    }
    let sr = cfg.r_haft(0.75);
    let wr = cfg.r_haft(0.7);
    let mut wat: Vec<Manifold> = Vec::new();
    for [a, b] in [[[-TX - c, c], [-TX + c, c]], [[-TX - c, -c], [-TX - c, c]]] {
        let (a, b) = (v(a[0], a[1], 0.0), v(b[0], b[1], 0.0));
        let l = (b - a).len();
        let n = (l / 2.8).ceil() as i64;
        let u_ = (b - a) / l;
        let nv = v(-u_[1], u_[0], 0.0);
        for k in 1..n {
            let p = a + u_ * l * k as f64 / n as f64;
            wat.push(cyl(p[0], p[1], zt - 0.3, sr, 9.8 + 0.3, cfg.seg(16)));
            wat.push(sphere(sr * 1.15, cfg.seg(16)).translate(p[0], p[1], zt + 9.6));
        }
        for (row, zz) in [zt + 4.6, zt + 8.4].into_iter().enumerate() {
            let mut pts: Vec<V3> = Vec::new();
            for t in linspace(0.0, l, ((l / 0.8) as i64 + 1) as usize) {
                let q = a + u_ * t + nv * 0.8 * (PI * t * n as f64 / l + row as f64 * PI).cos();
                pts.push(v(q[0], q[1], zz));
            }
            wat.push(chain(&pts, &[wr], cfg.seg(12)));
        }
    }
    let lz = zt + hp - 1.0;
    let (lx, ly) = (-TX - c - 1.4, c + 0.8);
    let lr = 1.0;
    let lantern = union(&[
        rod(v(-TX - c, c, lz), v(lx, ly, lz), cfg.r_haft(0.5), cfg.seg(24)),
        rod(v(lx, ly, lz), v(lx, ly, lz - 2.0), cfg.r_haft(0.4), cfg.seg(24)),
        cyl(lx, ly, lz - 5.6, lr, 3.6, cfg.seg(16)),
        cone(lx, ly, lz - 2.1, lr, 0.45, 0.9, cfg.seg(16)),
        cone(lx, ly, lz - 6.2, 0.45, lr, 0.65, cfg.seg(16)),
    ]);
    &union(&[vec![deck_], posts, wat, vec![lantern]].concat()) ^ &bx(-FX, FX, -FY, FY, -1.0, 300.0)
}
