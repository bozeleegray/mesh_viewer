//! Swarm of Larvae (#1063), Large, 50 mm base: they have found a ladder. Nobody has told them that it leads nowhere; the one at the top
//! has just found out.
use crate::bases::base_dims;
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::bones;
use crate::kits::folk::boulder;
use crate::kits::great_dragon::up;
use crate::kits::larva::{body, facing, head};
use crate::kits::sculpt;
use crate::noise::Noise3;
use crate::sdf::{add, Local, Op};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 50.0;
/// Thickness of a larva and size of its head.
const R: f64 = 2.05;
const S: f64 = 1.2;

/// Height of the heap over the base top: a mound of those who are under the others.
fn heap(x: f64, y: f64) -> f64 {
    0.5 + 8.0 * (-(x / 8.5).powi(2) - ((y - 2.0) / 7.5).powi(2)).exp()
}

/// The ladder: x along the rungs, -y to the front, z up it.
fn ladder() -> Local {
    let axis = v(0.05, 0.09, 1.0);
    Local { c: up(0.5, 3.4, 0.0), r: basis(axis, v(0.0, 1.0, 0.0)) * rot(0.0, 0.0, 6.0), s: 1.0 }
}

/// Larvae on the heap: places from the tail to the neck, and how high the last two are lifted off it.
const CROWD: [([[f64; 2]; 4], [f64; 2]); 9] = [
    // out to the front
    ([[-1.0, 0.0], [-1.6, -5.0], [-3.0, -9.6], [-2.4, -13.4]], [1.2, 5.6]),
    ([[6.0, 1.0], [7.6, -4.0], [10.4, -8.0], [12.6, -10.8]], [0.8, 4.6]),
    ([[-7.0, 3.0], [-9.6, -2.0], [-13.0, -6.0], [-14.6, -9.6]], [0.6, 3.8]),
    // round the foot of the heap
    ([[16.0, -3.6], [17.6, 3.0], [14.6, 8.4], [10.0, 10.0]], [0.3, 2.4]),
    ([[-19.0, -2.4], [-18.4, 3.6], [-15.0, 9.0], [-11.4, 12.6]], [0.6, 4.4]),
    ([[3.0, 9.6], [1.2, 13.0], [-0.8, 16.2], [-3.4, 18.4]], [0.5, 3.6]),
    ([[5.0, 9.4], [8.6, 13.0], [12.0, 15.4], [14.8, 16.0]], [0.6, 3.8]),
    ([[4.6, -19.2], [-1.6, -19.8], [-7.4, -18.4], [-11.4, -16.0]], [0.2, 2.6]),
    ([[19.4, -8.6], [16.4, -14.4], [11.0, -17.0], [6.6, -15.6]], [0.3, 3.2]),
];

/// Larvae on the ladder, in its frame, and the way each looks.
const CLIMBERS: [([V3; 5], V3); 3] = [
    ([v(3.6, -3.4, 5.4), v(1.0, -2.6, 9.4), v(-0.8, -2.0, 13.2), v(0.6, -1.4, 17.0), v(0.2, -2.6, 20.4)], v(0.35, -1.0, 0.45)),
    ([v(1.6, 2.2, 13.0), v(0.4, 2.3, 18.0), v(-0.2, 2.1, 23.6), v(0.0, 1.0, 28.6), v(0.2, -1.6, 31.4)], v(-0.15, -1.0, -0.12)),
    ([v(-6.2, 2.4, 5.6), v(-4.6, 0.8, 9.4), v(-3.4, 0.0, 13.6), v(-3.4, -0.6, 17.4), v(-4.6, -1.8, 20.6)], v(-0.75, -0.8, 0.3)),
];

/// Every larva: its line from the tail to the neck, the way it looks, and how desperate it is.
fn larvae() -> Vec<(Vec<V3>, V3, f64)> {
    let crowd = CROWD.iter().map(|(path, lift)| {
        let lift = [0.0, 0.0, lift[0], lift[1]];
        let p: Vec<V3> = path.iter().zip(lift).map(|(q, e)| up(q[0], q[1], heap(q[0], q[1]) + 0.72 * R + e)).collect();
        let d = v(path[3][0] - path[2][0], path[3][1] - path[2][1], 0.0).unit();
        (p, (d + UP * 0.18).unit(), 0.5)
    });
    let l = ladder();
    crowd.chain(CLIMBERS.iter().map(|(path, to)| (path.iter().map(|q| l.p(*q)).collect(), (l.r * *to).unit(), 1.0))).collect()
}

/// The head at the end of a line that looks along `to`.
fn head_at(line: &[V3], to: V3) -> Local {
    facing(line[line.len() - 1] + to + UP * 1.2, to, S)
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let (_, h, r_top) = base_dims(DIAM);
    let (n1, n2) = (Noise3::new(2.6, 1111), Noise3::new(0.9, 1112));
    let k = cfg.pick(0.1, 0.05);
    // the flesh of the heap lies in rings, like the bodies in it
    let mut o = vec![sculpt::ground(h, r_top, 10.0, move |x, y| {
        let g = heap(x, y);
        let q = 1.9 * (x + 3.0 * n1.at(v(x, y, 9.0))).hypot(y - 2.0);
        g + 0.3 * n1.at(v(x, y, 0.0)) + k * n2.at(v(x, y, 0.0)) + 0.32 * q.sin() * ((g - 0.8) / 2.0).clamp(0.0, 1.0)
    })];
    let l = ladder();
    let (rail, rung) = (cfg.r_haft(0.72), cfg.r_haft(0.56));
    for s in [-1.0, 1.0] {
        o.push(add(l.cone(v(s * 2.7, 0.0, 0.6), v(s * 2.3, 0.0, 33.2), rail, 0.92 * rail), 0.1));
    }
    for i in 0..6 {
        let z = 9.4 + 3.9 * f64::from(i);
        let tilt = 0.25 * (2.7 * f64::from(i)).sin();
        o.push(add(l.cone(v(-2.9, 0.0, z - tilt), v(2.9, 0.0, z + tilt), rung, rung), 0.08));
    }
    for (line, to, sorrow) in larvae() {
        o.extend(body(cfg, &line, R, -UP + to * 0.5));
        o.extend(head(cfg, &head_at(&line, to), line[line.len() - 1], sorrow));
    }
    // what is left of others, cinders
    for (a, b) in [((-20.6, -9.0), (-18.0, -12.6)), ((20.4, 9.0), (18.6, 13.0)), ((1.6, -9.0), (4.8, -11.6))] {
        o.extend(bones::bone(cfg, up(a.0, a.1, 0.9), up(b.0, b.1, 0.9), 0.5, 0.8));
    }
    for (i, (x, y, r)) in [(-21.0, 7.6, 1.3), (20.8, -3.6, 1.2), (-12.6, 18.0, 1.4), (15.6, -18.2, 1.1), (-17.6, -14.8, 1.2), (9.6, 21.0, 1.0)].into_iter().enumerate() {
        o.push(add(boulder(up(x, y, 0.5), v(r, 0.85 * r, 0.8 * r), rot(0.0, 0.0, 51.0 * i as f64), 1113 + i as u64), 0.1));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let l = ladder();
    let top = l.p(CLIMBERS[1].0[4])[2] + 1.2 + 1.85 * S - base_dims(DIAM).1;
    figure(sculpt::finish(cfg, DIAM, 0.14, 0.0, &parts(cfg))?, &[("top", top)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }

    /// Nothing lies on a face.
    #[test]
    fn faces_are_free() {
        let o = parts(&Cfg::default());
        for (i, (line, to, _)) in larvae().iter().enumerate() {
            let h = head_at(line, *to);
            for q in [v(0.0, -2.3, 0.2), v(0.0, -2.2, -1.2), v(0.0, -3.4, -0.3)] {
                let d = o.iter().filter(|o| !o.cut).map(|o| o.prim.at(h.p(q))).fold(f64::INFINITY, f64::min);
                assert!(d > 0.1, "larva {i}: {d:.2} at {q:?}");
            }
        }
    }
}
