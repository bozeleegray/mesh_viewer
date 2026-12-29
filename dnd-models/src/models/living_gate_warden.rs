//! Living Gate Warden (#1768), wood elf, Medium NPC, 25 mm base: nobody passes, says the glaive she holds level across the path.
//! Beside her leg sits the gate's other warden, a fox, with the first traveler's sausages in its mouth: the toll is paid.
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::common::mushroom;
use crate::kits::faces::{pointed_ears, woman, Woman};
use crate::kits::folk::*;
use crate::kits::forest_folk::*;
use crate::kits::rustic::Hold;
use crate::kits::steppe_folk::{sleeve_on, turf, TURF};
use crate::sdf::{add, rod, sub, Cone, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Top of the path stone.
const STONE: f64 = 1.45;

fn body() -> Body {
    Body::new(at(-0.6, 0.7, STONE - 0.05), rot(0.0, 0.0, -6.0), rot(2.0, 0.0, 4.0), rot(5.0, 0.0, 10.0), 0.93)
}
/// Point on the shaft of the glaive: x from her right to her left, in the frame of her trunk.
fn shaft(x: f64) -> V3 {
    body().trunk.p(x, -4.0, 11.6 + 0.05 * x)
}

fn ground_(cfg: &Cfg) -> Vec<Op> {
    let mut o = turf(cfg, DIAM, 1768, &[(8.2, 4.8), (-4.2, -9.2), (9.0, -4.4), (-9.6, -1.0)]);
    o.push(add(boulder(at(-0.6, -0.1, STONE - 1.5), v(4.1, 3.7, 1.5), rot(0.0, 0.0, 12.0), 1768), 0.08));
    o.push(add(boulder(at(4.4, -6.6, -0.1), v(2.3, 1.7, 1.0), rot(0.0, 0.0, -20.0), 1769), 0.08));
    // a rune cut into the edge of the path stone
    let s = Local(at(-0.4, -2.7, STONE), M3::ID, 1.0);
    let w = cfg.pick(0.16, 0.24);
    for q in [[[-0.9, 0.0, 0.0], [0.9, 0.0, 0.0]], [[0.0, -0.6, 0.0], [0.0, 0.6, 0.0]], [[0.0, 0.0, 0.0], [0.75, 0.6, 0.0]]] {
        o.push(sub(s.tube(&q, &[w]), 0.04));
    }
    // roots of the living gate: a high arch behind her, a low one in front
    let arch = [at(-10.0, 1.9, -0.6), at(-9.3, 3.7, 6.2), at(-5.6, 6.6, 10.2), at(-0.8, 8.0, 7.0), at(2.8, 8.2, -0.6)];
    o.push(root(cfg, &arch, &[1.7, 1.15, 0.95, 1.0, 1.45], 1768));
    o.push(root(cfg, &[at(-9.7, -3.2, -0.3), at(-8.3, -5.4, 1.9), at(-5.4, -7.6, 2.1), at(-2.2, -9.0, -0.4)], &[1.0, 0.75, 0.7, 0.85], 1770));
    o.push(root(cfg, &[at(9.8, 2.2, -0.3), at(8.4, 5.0, 1.8), at(6.0, 7.6, -0.4)], &[0.9, 0.7, 0.8], 1771));
    // green shoots on the arch
    for (p, d) in [(arch[1], v(-0.35, -0.9, 0.5)), (mix(arch[1], arch[2], 0.45), v(-0.6, -0.8, 0.9)), (arch[2], v(0.3, -0.9, 1.0)), (mix(arch[2], arch[3], 0.5), v(0.6, 0.2, 1.0))] {
        let e = p + d.unit() * 2.4;
        o.push(add(curve(&[p, mix(p, e, 0.5) + UP * 0.2, e], &[0.5, 0.36, cfg.pick(0.29, 0.44)]), 0.15));
        let n = v(0.0, -1.0, 0.3);
        for side in [-1.0, 1.0] {
            o.extend(crate::kits::common::leaf(cfg, mix(p, e, 0.75), n, v(side, 0.0, 0.5), 0.75));
        }
        o.extend(crate::kits::common::leaf(cfg, e - d.unit() * 0.2, n, d, 0.75));
    }
    for (x, y, s) in [(-7.3, -2.6, 1.15), (-6.2, -3.5, 0.85), (-8.3, -1.6, 0.8)] {
        o.extend(mushroom(cfg, at(x, y, TURF - 0.2), v(0.1, -0.1, 1.0), s * cfg.pick(1.0, 1.2)));
    }
    o.extend(litter(cfg, &[(1.2, -8.6, 20.0), (7.6, -6.4, 110.0), (3.6, 5.6, 300.0), (-5.2, 3.0, 45.0)], 0.9));
    o
}

/// The fox and its sausages.
fn warden_fox(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(5.6, -0.4, TURF - 0.05), rot(0.0, 0.0, 14.0), 1.05);
    let mut o = fox(cfg, &l);
    let r = cfg.pick(0.36, 0.5);
    for (x, z, tilt) in [(-1.95, 3.15, -58.0), (-1.05, 3.9, -24.0), (0.05, 4.12, 0.0), (1.1, 3.85, 27.0), (1.95, 3.05, 60.0)] {
        o.push(add(l.ell_r([x, -2.05 + 0.12 * x * x, z], [0.68, r, r], rot(0.0, tilt, 0.0)), 0.06));
    }
    o
}

fn bark(a: f64, z: f64) -> f64 {
    0.1 * (11.0 * a + 1.5 * (1.1 * z).sin()).cos() * (1.0 - 0.8 * (0.9 * z + 2.0 * a.sin()).sin().powi(8))
}

fn mantle() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.2 * ((14.0 - z) / 9.0).clamp(0.0, 1.0) * (6.0 * a).cos()
    }
    let rows = vec![
        [1.6, 3.7, 3.2, 0.0, 1.35],
        [8.0, 3.2, 2.75, 0.0, 0.95],
        [13.0, 2.95, 2.25, 0.0, 0.5],
        [15.3, 2.75, 1.8, 0.0, 0.35],
        [16.4, 1.85, 1.45, 0.0, 0.3],
        [17.1, 1.25, 1.2, 0.0, 0.2],
    ];
    Gown { rows, folds, frame: body().trunk }
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let mut o = b.boot(cfg, -1.0, (-1.9, -0.5), 0.35);
    o.extend(b.boot(cfg, 1.0, (1.85, 0.2), 0.45));
    // skirt of bark: two layers of plates
    for (z0, z1, g) in [(5.6, 8.6, 0.0), (7.4, 10.0, 0.3)] {
        let rows = vec![[z0, 2.8 + g, 2.55 + g, 0.0, 0.0], [0.5 * (z0 + z1), 2.6 + g, 2.3 + g, 0.0, 0.0], [z1, 2.25 + g, 1.9 + g, 0.0, 0.05]];
        let k: Cloth = Gown { rows, folds: bark, frame: b.stand };
        o.push(add(k.band(-180.0, 180.0, z0 + 0.25, -0.05, cfg.pick(0.3, 0.44)), 0.05));
        o.push(add(k, 0.06));
    }
    let j: Cloth = Gown { folds: bark, ..b.jerkin(0.88, 0.05) };
    let mut late = vec![add(j.band(-180.0, 180.0, 9.8, 0.2, cfg.pick(0.42, 0.52)), 0.06), add(Sphere(j.on(0.0, 9.8, 0.55).0, 0.62), 0.08)];
    // short knife in its sheath at her left side
    let (p, n) = j.on(40.0, 9.6, 0.55);
    let d = (UP * -1.0 + n * 0.12 + b.stand.dir(0.25, 0.0, 0.0)).unit();
    late.push(add(rod(p, p + d * 3.0, cfg.pick(0.42, 0.52)), 0.08));
    late.push(add(rod(p - d * 0.2, p + d * 0.3, 0.6), 0.05));
    late.push(add(rod(p - d * 1.7, p, cfg.pick(0.36, 0.46)), 0.05));
    late.push(add(Sphere(p - d * 1.8, 0.5), 0.05));
    // horn at her right hip
    let q = |a: f64, z: f64, out: f64| j.on(a, z, out).0;
    late.extend(horn(cfg, &[q(-20.0, 8.0, 1.0), q(-34.0, 7.0, 1.25), q(-52.0, 6.9, 1.4), q(-68.0, 7.9, 1.6)], 0.85, q(-44.0, 9.8, 0.35)));
    o.push(add(j, 0.12));
    o.push(b.neck(0.88));
    o.extend(cloak(cfg, mantle, &[(1.6, 104.0), (9.0, 92.0), (14.0, 68.0), (16.0, 46.0), (17.1, 26.0)]));
    let m = mantle();
    for (i, z) in cfg.choose(vec![2.6, 4.4, 6.2, 8.0, 9.8, 11.6, 13.4], vec![2.8, 5.6, 8.4, 11.2, 13.6]).into_iter().enumerate() {
        let k = if i % 2 == 0 { 0.0 } else { 9.0 };
        let a = 106.0 - 2.4 * (z - 2.6);
        o.extend(leaves(cfg, &m, z, (a + k, 360.0 - a - 9.0 + k), cfg.choose(8, 6), cfg.pick(1.1, 1.4)));
    }
    // clasp: an acorn on a cord
    let (l, r) = (m.on(48.0, 15.7, 0.15).0, m.on(-48.0, 15.7, 0.15).0);
    let c = b.trunk.p(0.0, -2.15, 15.0);
    late.push(add(curve(&[l, mix(l, c, 0.6) + v(0.0, -0.3, 0.0), c, mix(r, c, 0.6) + v(0.0, -0.3, 0.0), r], &[cfg.pick(0.29, 0.44)]), 0.08));
    late.push(add(Cone(c + UP * 0.2, c - UP * 0.45, 0.52, cfg.pick(0.3, 0.42)), 0.08));
    o.extend(late);
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = body().head;
    let who = Woman { look: (0.0, -0.05), brows: [0.0, 0.0], nose: (0.46, 0.23), broad: 0.95, mouth: [[-0.5, -1.98, -1.42], [-0.2, -2.12, -1.33], [0.2, -2.12, -1.33], [0.5, -1.98, -1.42]] };
    let mut o = woman(cfg, &l, &who);
    o.extend(pointed_ears(cfg, &l, [1.55, 0.75, 1.3]));
    // face paint: three lines on each cheek, one down the chin
    let w = cfg.pick(0.1, 0.16);
    for s in [-1.0, 1.0] {
        for z in cfg.choose(vec![-0.55, -0.85, -1.15], vec![-0.75]) {
            o.push(sub(l.tube(&[[s * 0.72, -2.02, z], [s * 1.1, -1.86, z + 0.04], [s * 1.45, -1.45, z + 0.12]], &[w]), 0.02));
        }
    }
    o.push(sub(l.tube(&[[0.0, -1.98, -1.75], [0.0, -1.95, -2.15]], &[w]), 0.02));
    // hair tied high, the tail over the cloak
    o.push(add(hoop(l.p(0.0, 2.35, 1.2), l.dir(0.0, 1.0, 0.45), 0.62, cfg.pick(0.32, 0.45)), 0.06));
    o.push(add(l.cone([0.0, 1.3, 0.9], [0.0, 2.6, 1.35], 1.2, 0.6), 0.2));
    for x in [-0.45, 0.0, 0.45] {
        o.extend(lock(cfg, &l, &[[0.6 * x, 2.3, 1.2], [x, 3.4, 0.7], [1.3 * x, 3.35, -1.6], [1.5 * x, 2.75, -4.4]], [1.0, 0.0, 0.0], 0.3, 2, (0.42, 0.3), 0.12));
    }
    o
}

/// The glaive and both arms.
fn glaive(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let r = cfg.r_haft(0.46);
    let d = (shaft(1.0) - shaft(0.0)).unit();
    let mut o = vec![add(rod(shaft(-10.0), shaft(5.4), r), 0.04), add(Cone(shaft(-10.4), shaft(-9.4), cfg.pick(0.4, 0.5), 0.66), 0.05)];
    o.push(add(rod(shaft(4.3), shaft(5.3), r + 0.2), 0.05));
    o.push(add(hoop(shaft(4.3), d, r + 0.1, cfg.pick(0.27, 0.36)), 0.04));
    o.extend(blade(cfg, shaft(5.2), d, UP, 5.2, 0.95));
    // spike behind the blade, and a tassel
    let k = shaft(5.6);
    o.push(add(curve(&[k, k - UP * 1.1 + d * 0.3, k - UP * 1.8 + d * 1.0], &[0.45, 0.4, cfg.pick(0.27, 0.45)]), 0.08));
    let t = shaft(3.9);
    o.push(add(curve(&[t, t - UP * 1.2, t - UP * 2.4 + d * 0.3], &[0.34, 0.45, cfg.pick(0.4, 0.5)]), 0.08));
    for s in [-1.0, 1.0] {
        let c = shaft(3.0 * s);
        let hold = Hold { c, axis: d, rh: r, out: b.trunk.dir(0.0, 1.0, 0.45), thumb: -s };
        o.extend(holding(cfg, b.shoulder(s), hold, b.trunk.dir(0.9 * s, 0.3, -1.0), sleeve_on).0);
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = ground_(cfg);
    ops.extend(warden_fox(cfg));
    ops.extend(clothes(cfg));
    ops.extend(head(cfg));
    ops.extend(glaive(cfg));
    let crown = body().head.p(0.0, 0.05, 2.3)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
