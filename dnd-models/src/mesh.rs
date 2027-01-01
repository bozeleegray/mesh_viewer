//! Field to solid: marching cubes whose loops are traced over the cube faces. Both cubes at a face decide an ambiguous
//! one from the same four values, so the surface is always closed.
use crate::geom::V3;
use crate::sdf::{Field, FAR};
use crate::{Manifold, Result};
use std::collections::HashMap;
use std::path::Path;

/// Corner i of a cube is at (i & 1, i >> 1 & 1, i >> 2). Faces list their corners in order, seen from outside.
const FACES: [[usize; 4]; 6] = [[0, 4, 6, 2], [1, 3, 7, 5], [0, 1, 5, 4], [2, 6, 7, 3], [0, 2, 3, 1], [4, 5, 7, 6]];

/// Number of the cube edge between two corners: axis * 4 + position.
fn edge(a: usize, b: usize) -> usize {
    match a ^ b {
        1 => a.min(b) >> 1,
        2 => 4 + (a & 1 | a >> 1 & 2),
        _ => 8 + (a & 3),
    }
}

/// First corner and axis of an edge.
fn edge_start(e: usize) -> (usize, usize) {
    match e / 4 {
        0 => ((e & 3) << 1, 0),
        1 => (e & 1 | (e & 2) << 1, 1),
        _ => (e & 3, 2),
    }
}

/// Follow the surface over the six faces: next[e] is the edge after e in its loop.
fn links(d: &[f32; 8]) -> [Option<usize>; 12] {
    let mut next = [None; 12];
    for f in FACES {
        let inside = f.map(|c| d[c] < 0.0);
        let entries: Vec<usize> = (0..4).filter(|&i| !inside[i] && inside[(i + 1) % 4]).collect();
        let at = |i: usize| edge(f[i % 4], f[(i + 1) % 4]);
        for &i in &entries {
            let joined = entries.len() == 2 && {
                let q = f.map(|c| f64::from(d[c]));
                let (a, b) = (q[0] * q[2], q[1] * q[3]);
                if inside[0] { a > b } else { b > a }
            };
            let exit = if joined { i + 3 } else { (i + 1..i + 4).find(|j| !inside[(j + 1) % 4]).unwrap() };
            next[at(i)] = Some(at(exit));
        }
    }
    next
}

/// True if two cube edges lie on one face (a chord between them could double an edge of the next cube).
fn share_face(a: usize, b: usize) -> bool {
    let has = |f: &[usize; 4], e: usize| (0..4).any(|i| edge(f[i], f[(i + 1) % 4]) == e);
    FACES.iter().any(|f| has(f, a) && has(f, b))
}

impl Field {
    /// Closed triangle surface of the field; whatever reaches the edge of the grid is cut off flat there.
    pub fn triangles(&self) -> (Vec<f32>, Vec<u32>) {
        let n = self.n.map(|k| k + 2);
        let at = |x: usize, y: usize, z: usize| {
            let c = [x, y, z];
            if (0..3).any(|i| c[i] == 0 || c[i] > self.n[i]) { FAR } else { self.d[((x - 1) * self.n[1] + y - 1) * self.n[2] + z - 1] }
        };
        let (mut verts, mut tris) = (Vec::<f32>::new(), Vec::new());
        let mut ids = HashMap::<usize, u32>::new();
        let mut push = |p: [f64; 3]| {
            verts.extend((0..3).map(|i| (self.lo[i] + self.h * (p[i] - 1.0)) as f32));
            (verts.len() / 3 - 1) as u32
        };
        for x in 0..n[0] - 1 {
            for y in 0..n[1] - 1 {
                for z in 0..n[2] - 1 {
                    let d: [f32; 8] = std::array::from_fn(|i| at(x + (i & 1), y + (i >> 1 & 1), z + (i >> 2)));
                    let count = d.iter().filter(|v| **v < 0.0).count();
                    if count == 0 || count == 8 {
                        continue;
                    }
                    let point = |e: usize| {
                        let (c, axis) = edge_start(e);
                        let mut p = [x + (c & 1), y + (c >> 1 & 1), z + (c >> 2)].map(|i| i as f64);
                        let (a, b) = (f64::from(d[c]), f64::from(d[c | 1 << axis]));
                        p[axis] += a / (a - b);
                        p
                    };
                    let mut next = links(&d);
                    for first in 0..12 {
                        let mut ring = Vec::new();
                        let mut e = first;
                        while let Some(k) = next[e].take() {
                            ring.push(e);
                            e = k;
                        }
                        if ring.is_empty() {
                            continue;
                        }
                        let id: Vec<u32> = ring
                            .iter()
                            .map(|&e| {
                                let (c, axis) = edge_start(e);
                                let node = ((x + (c & 1)) * n[1] + y + (c >> 1 & 1)) * n[2] + z + (c >> 2);
                                *ids.entry(node * 3 + axis).or_insert_with(|| push(point(e)))
                            })
                            .collect();
                        let m = ring.len();
                        // Fan from a corner none of whose chords lies on a cube face; otherwise round a middle point.
                        match (0..m).find(|&s| (2..m - 1).all(|k| !share_face(ring[s], ring[(s + k) % m]))) {
                            Some(s) => (1..m - 1).for_each(|k| tris.extend([id[s], id[(s + k) % m], id[(s + k + 1) % m]])),
                            None => {
                                let pts: Vec<_> = ring.iter().map(|&e| point(e)).collect();
                                let c = push(std::array::from_fn(|i| pts.iter().map(|p| p[i]).sum::<f64>() / m as f64));
                                (0..m).for_each(|k| tris.extend([c, id[k], id[(k + 1) % m]]));
                            }
                        }
                    }
                }
            }
        }
        (verts, tris)
    }

    /// The solid, without the specks smaller than 20 voxels that fine relief leaves.
    pub fn to_solid(&self) -> Result<Manifold> {
        let (verts, tris) = self.triangles();
        if tris.is_empty() {
            return Ok(Manifold::empty());
        }
        let m = Manifold::from_mesh_f32(&verts, 3, &tris)?;
        let parts = m.decompose();
        if parts.len() < 2 {
            return Ok(m);
        }
        let big: Vec<Manifold> = parts.into_iter().filter(|p| p.volume() > 20.0 * self.h.powi(3)).collect();
        Ok(if big.is_empty() { m } else { Manifold::batch_union(&big) })
    }
}

/// The corners of a solid's mesh, in the order manifold3d gives them in Python too, save for neighbors a few hundredths of a
/// millimeter apart: those may come the other way round, as the cubes here are walked in another order than scikit-image's
/// (Domovoi: 490 pairs of 53,960 corners).
pub fn corners(m: &Manifold) -> Vec<V3> {
    let (props, np, _) = m.to_mesh_f32();
    props.chunks(np).map(|p| V3([0, 1, 2].map(|a| f64::from(p[a])))).collect()
}

/// The largest of the separate pieces of a solid.
pub fn largest(m: Manifold) -> Manifold {
    m.decompose().into_iter().max_by(|a, b| a.volume().total_cmp(&b.volume())).unwrap_or(m)
}

/// m without its sealed internal voids: the shells of its surface that enclose a negative volume are left out.
pub fn fill_voids(m: &Manifold) -> Result<Manifold> {
    shells(m, |_, volume| volume > 1e-3)
}

/// m without the closed shells of fewer than n triangles that the cut between two grids can leave (`no_specks` of `loft.py`).
pub fn no_specks(m: &Manifold, n: usize) -> Result<Manifold> {
    shells(m, |triangles, _| triangles >= n)
}

/// Volumes (mm3) of the sealed cavities in m. They count as part of the body around them, and resin inside one cannot drain.
pub fn voids(m: &Manifold) -> Vec<f64> {
    let s = Shells::of(m);
    let volumes = s.size.iter().map(|&(_, volume)| volume);
    volumes.filter(|v| *v < 0.0).map(|v| -v).collect()
}

/// The closed shells of the surface that `keep` wants, by their number of triangles and the volume they enclose.
fn shells(m: &Manifold, keep: impl Fn(usize, f64) -> bool) -> Result<Manifold> {
    let Shells { verts, tris, shell, size } = Shells::of(m);
    let (mut index, mut kept) = (vec![u32::MAX; verts.len() / 3], (Vec::new(), Vec::new()));
    for (t, _) in tris.chunks(3).zip(&shell).filter(|(_, &s)| keep(size[s].0, size[s].1)) {
        for &c in t {
            let i = c as usize;
            if index[i] == u32::MAX {
                index[i] = kept.0.len() as u32 / 3;
                kept.0.extend(&verts[3 * i..3 * i + 3]);
            }
            kept.1.push(index[i]);
        }
    }
    Ok(Manifold::from_mesh_f32(&kept.0, 3, &kept.1)?)
}

/// A mesh and the connected surfaces it consists of.
struct Shells {
    verts: Vec<f32>,
    tris: Vec<u32>,
    /// The surface of each triangle.
    shell: Vec<usize>,
    /// Triangles and enclosed volume of each surface; (0, 0) where a number stands for none.
    size: Vec<(usize, f64)>,
}

impl Shells {
    fn of(m: &Manifold) -> Shells {
        let (props, np, tris) = m.to_mesh_f32();
        let verts: Vec<f32> = props.chunks(np).flat_map(|v| v[..3].iter().copied()).collect();
        let mut parent: Vec<usize> = (0..verts.len() / 3).collect();
        fn root(parent: &mut [usize], mut i: usize) -> usize {
            while parent[i] != i {
                parent[i] = parent[parent[i]];
                i = parent[i];
            }
            i
        }
        for t in tris.chunks(3) {
            let a = root(&mut parent, t[0] as usize);
            for &c in &t[1..] {
                let b = root(&mut parent, c as usize);
                parent[b] = a;
            }
        }
        // volumes from the middle of the piece, so that a small cavity far from the origin keeps its digits
        let n = (verts.len() / 3).max(1) as f64;
        let mid = V3([0, 1, 2].map(|k| verts.iter().skip(k).step_by(3).map(|&x| f64::from(x)).sum::<f64>() / n));
        let p = |i: u32| V3([0, 1, 2].map(|k| f64::from(verts[3 * i as usize + k]))) - mid;
        let mut size = vec![(0, 0.0); parent.len()];
        let shell = tris.chunks(3).map(|t| {
            let r = root(&mut parent, t[0] as usize);
            size[r].0 += 1;
            size[r].1 += p(t[0]).dot(p(t[1]).cross(p(t[2]))) / 6.0;
            r
        });
        let shell = shell.collect();
        Shells { verts, tris, shell, size }
    }
}

/// Mesh file for `rustmodel.py`, little-endian. For each piece: length of its name (u32) and name, vertex and triangle
/// counts (u32), xyz (f32), corner indices (u32).
pub fn write(pieces: &[(&str, Manifold)], path: &Path) -> Result<()> {
    let mut out = Vec::new();
    for (name, m) in pieces {
        let (props, np, tris) = m.to_mesh_f32();
        out.extend((name.len() as u32).to_le_bytes());
        out.extend(name.as_bytes());
        out.extend(((props.len() / np) as u32).to_le_bytes());
        out.extend(((tris.len() / 3) as u32).to_le_bytes());
        props.chunks(np).flat_map(|v| &v[..3]).for_each(|x| out.extend(x.to_le_bytes()));
        tris.iter().for_each(|i| out.extend(i.to_le_bytes()));
    }
    std::fs::write(path, out)?;
    Ok(())
}
