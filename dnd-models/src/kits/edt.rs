//! Exact Euclidean distance transform on a grid (`scipy.ndimage.distance_transform_edt`), and the passes built on it.
use crate::geom::smoothstep;
use crate::sdf::Field;
use rayon::prelude::*;

/// Lower envelope of the parabolas q -> f[q] + (p - q)^2, written back to `f`.
fn envelope(f: &mut [f64], sites: &mut Vec<(f64, f64, f64)>) {
    sites.clear(); // (place, height, where it starts to be the lowest)
    for (q, &h) in f.iter().enumerate().filter(|(_, h)| h.is_finite()) {
        let q = q as f64;
        let mut from = f64::NEG_INFINITY;
        while let Some(&(p, g, start)) = sites.last() {
            from = ((h + q * q) - (g + p * p)) / (2.0 * (q - p));
            if from > start {
                break;
            }
            sites.pop();
            from = f64::NEG_INFINITY;
        }
        sites.push((q, h, from));
    }
    if sites.is_empty() {
        return;
    }
    let mut k = 0;
    for (p, d) in f.iter_mut().enumerate() {
        let p = p as f64;
        while k + 1 < sites.len() && sites[k + 1].2 <= p {
            k += 1;
        }
        *d = sites[k].1 + (p - sites[k].0).powi(2);
    }
}

/// Distance in voxels from every node to the nearest node where `solid` is false (0 there). The last index runs fastest.
pub fn edt(solid: &[bool], [nx, ny, nz]: [usize; 3]) -> Vec<f64> {
    let mut d: Vec<f64> = solid.iter().map(|&s| if s { f64::INFINITY } else { 0.0 }).collect();
    d.par_chunks_mut(ny * nz).for_each(|slab| {
        let mut sites = Vec::new();
        slab.chunks_mut(nz).for_each(|line| envelope(line, &mut sites));
        let mut line = vec![0.0; ny];
        for z in 0..nz {
            (0..ny).for_each(|y| line[y] = slab[y * nz + z]);
            envelope(&mut line, &mut sites);
            (0..ny).for_each(|y| slab[y * nz + z] = line[y]);
        }
    });
    let m = ny * nz;
    let across: Vec<Vec<f64>> = (0..m)
        .into_par_iter()
        .map(|i| {
            let mut line: Vec<f64> = (0..nx).map(|x| d[x * m + i]).collect();
            envelope(&mut line, &mut Vec::new());
            line
        })
        .collect();
    d.par_chunks_mut(m).enumerate().for_each(|(x, slab)| slab.iter_mut().zip(&across).for_each(|(d, l)| *d = l[x].sqrt()));
    d
}

/// Grow the field by up to `grow` only where the solid is too thin to hold a ball of radius r (`inugami._thicken`).
pub fn thicken(f: &mut Field, r: f64, grow: f64) {
    let h = f.h;
    let solid: Vec<bool> = f.d.iter().map(|&d| d < 0.0).collect();
    let hollow: Vec<bool> = edt(&solid, f.n).iter().map(|d| d * h < r).collect();
    let thick: Vec<bool> = edt(&hollow, f.n).iter().zip(&solid).map(|(d, s)| !(*s && d * h > r + 0.1)).collect();
    if thick.iter().all(|t| *t) {
        return;
    }
    let near = edt(&thick, f.n);
    f.d.iter_mut().zip(near).for_each(|(d, n)| *d = (f64::from(*d) - grow * smoothstep(0.7, 0.3, n * h)) as f32);
}

/// Mark every empty node that is sealed off from the outside of the grid (`scipy.ndimage.binary_fill_holes`).
fn fill_holes(solid: &mut [bool], [nx, ny, nz]: [usize; 3]) {
    let at = |i: usize| [i / (ny * nz), i / nz % ny, i % nz];
    let border = |i: usize| at(i).into_iter().zip([nx, ny, nz]).any(|(c, n)| c == 0 || c == n - 1);
    let mut todo: Vec<usize> = (0..solid.len()).filter(|&i| !solid[i] && border(i)).collect();
    let mut open = vec![false; solid.len()];
    todo.iter().for_each(|&i| open[i] = true);
    while let Some(i) = todo.pop() {
        for ((c, n), step) in at(i).into_iter().zip([nx, ny, nz]).zip([ny * nz, nz, 1]) {
            for j in [(c > 0).then(|| i - step), (c + 1 < n).then(|| i + step)].into_iter().flatten() {
                if !solid[j] && !std::mem::replace(&mut open[j], true) {
                    todo.push(j);
                }
            }
        }
    }
    solid.iter_mut().zip(open).for_each(|(s, o)| *s = !o);
}

/// Fill sealed pockets, close the crevices narrower than 2 `close` and trim the slivers thinner than 2 `open`
/// (`nuckelavee._tidy`). Only what these change by more than about half a voxel is touched.
pub fn close_open(f: &mut Field, close: f64, open: f64) {
    let (h, n) = (f.h, f.n);
    let fill = |f: &mut Field| {
        let mut s: Vec<bool> = f.d.iter().map(|&d| d < 0.0).collect();
        fill_holes(&mut s, n);
        f.d.iter_mut().zip(&s).filter(|(d, s)| **s && **d >= 0.0).for_each(|(d, _)| *d = (-0.5 * h) as f32);
        s
    };
    let empty: Vec<bool> = fill(f).iter().map(|s| !s).collect();
    let near: Vec<bool> = edt(&empty, n).iter().map(|d| d * h < close).collect();
    f.d.iter_mut().zip(edt(&near, n)).for_each(|(f, d)| *f = f.min((close - d * h + 0.6 * h) as f32));
    let solid = fill(f);
    let shell: Vec<bool> = edt(&solid, n).iter().map(|d| d * h <= open).collect();
    f.d.iter_mut().zip(edt(&shell, n)).for_each(|(f, d)| *f = f.max((d * h - open - 0.6 * h) as f32));
}

/// Pare off fins and slivers that a ball of radius r does not fit into; everything thicker keeps its surface. What is left
/// is smoothed over `sigma` voxels, and only what stands out more than `slack` goes (`_open` of `konaki_jiji.py`).
pub fn open(f: &mut Field, r: f64, sigma: f64, slack: f64) {
    let depth = edt(&f.d.iter().map(|&d| d < 0.0).collect::<Vec<_>>(), f.n);
    let mut away = f.like();
    away.d =
        edt(&depth.iter().map(|&d| d * f.h < r).collect::<Vec<_>>(), f.n).into_iter().map(|d| (d * f.h - r) as f32).collect();
    away.blur(sigma);
    f.d.iter_mut().zip(&away.d).for_each(|(d, a)| *d = d.max(a - slack as f32));
}

#[cfg(test)]
mod tests {
    use super::edt;

    #[test]
    fn distances_match_a_search() {
        let n = [7, 9, 11];
        let solid: Vec<bool> = (0..7 * 9 * 11).map(|i| (i * i + 3 * i) % 29 != 0).collect();
        let at = |i: usize| [i / 99, i / 11 % 9, i % 11].map(|c| c as f64);
        let far = |i: usize, j: usize| at(i).iter().zip(at(j)).map(|(a, b)| (a - b).powi(2)).sum::<f64>().sqrt();
        for (i, d) in edt(&solid, n).into_iter().enumerate() {
            let best = (0..solid.len()).filter(|&j| !solid[j]).map(|j| far(i, j)).fold(f64::INFINITY, f64::min);
            assert!((d - best).abs() < 1e-12);
        }
    }
}
