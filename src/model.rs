//! Format-independent scene representation shared by the STL and 3MF loaders.

use std::collections::HashMap;

/// Colour used when a file does not specify one (light grey, opaque). RGBA, sRGB.
pub const DEFAULT_COLOR: [u8; 4] = [180, 180, 190, 255];

/// A group of triangles that share one name and one colour.
/// `positions` holds 3 vertices per triangle (non-indexed).
#[derive(Clone, Debug)]
pub struct Part {
    pub name: String,
    pub color: [u8; 4],
    pub positions: Vec<[f32; 3]>,
}

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub parts: Vec<Part>,
}

/// Collects triangles and groups them into parts by (name, colour).
#[derive(Default)]
pub struct SceneBuilder {
    index: HashMap<(String, [u8; 4]), usize>,
    parts: Vec<Part>,
}

impl SceneBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push_triangle(&mut self, name: &str, color: [u8; 4], tri: [[f32; 3]; 3]) {
        let key = (name.to_string(), color);
        let idx = match self.index.get(&key) {
            Some(&i) => i,
            None => {
                self.parts.push(Part {
                    name: name.to_string(),
                    color,
                    positions: Vec::new(),
                });
                let i = self.parts.len() - 1;
                self.index.insert(key, i);
                i
            }
        };
        self.parts[idx].positions.extend_from_slice(&tri);
    }

    pub fn finish(self) -> Scene {
        Scene { parts: self.parts }
    }
}

/// Affine transform in 3MF convention (row vectors):
/// p' = p * M, with M stored as 3 linear rows plus a translation row.
#[derive(Clone, Copy, Debug)]
pub struct Transform {
    pub m: [[f64; 3]; 4],
}

impl Transform {
    pub const IDENTITY: Transform = Transform {
        m: [
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.0, 0.0],
        ],
    };

    /// Parses the 3MF form "m00 m01 m02 m10 m11 m12 m20 m21 m22 m30 m31 m32".
    pub fn parse(s: &str) -> Option<Transform> {
        let vals: Vec<f64> = s
            .split_whitespace()
            .map(|v| v.parse::<f64>())
            .collect::<Result<_, _>>()
            .ok()?;
        if vals.len() != 12 {
            return None;
        }
        let mut m = [[0.0; 3]; 4];
        for i in 0..4 {
            for j in 0..3 {
                m[i][j] = vals[i * 3 + j];
            }
        }
        Some(Transform { m })
    }

    pub fn apply(&self, p: [f64; 3]) -> [f64; 3] {
        let m = &self.m;
        let mut out = [0.0; 3];
        for j in 0..3 {
            out[j] = p[0] * m[0][j] + p[1] * m[1][j] + p[2] * m[2][j] + m[3][j];
        }
        out
    }

    /// Returns the transform that applies `self` first and then `other`.
    pub fn then(&self, other: &Transform) -> Transform {
        let a = &self.m;
        let b = &other.m;
        let mut r = [[0.0; 3]; 4];
        for i in 0..3 {
            for j in 0..3 {
                r[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
            }
        }
        for j in 0..3 {
            r[3][j] = (0..3).map(|k| a[3][k] * b[k][j]).sum::<f64>() + b[3][j];
        }
        Transform { m: r }
    }
}
