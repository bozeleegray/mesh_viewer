//! STL loader (binary and ASCII).

use crate::model::{Scene, SceneBuilder, DEFAULT_COLOR};
use anyhow::{bail, Context, Result};
use std::path::Path;

pub fn load(path: &Path) -> Result<Scene> {
    let data = std::fs::read(path).with_context(|| format!("cannot read {}", path.display()))?;
    let name = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "stl".to_string());

    let triangles = parse(&data)?;
    let mut builder = SceneBuilder::new();
    for tri in triangles {
        builder.push_triangle(&name, DEFAULT_COLOR, tri);
    }
    Ok(builder.finish())
}

pub fn parse(data: &[u8]) -> Result<Vec<[[f32; 3]; 3]>> {
    // A binary STL has an exact size: 80-byte header + u32 count + 50 bytes per triangle.
    // Check that first, because many binary files also begin with the word "solid".
    if let Some(n) = binary_count(data) {
        if n.checked_mul(50).and_then(|x| x.checked_add(84)) == Some(data.len()) {
            return Ok(parse_binary(data, n));
        }
    }

    let start = data.iter().position(|b| !b.is_ascii_whitespace()).unwrap_or(0);
    if data[start..].len() >= 5 && data[start..start + 5].eq_ignore_ascii_case(b"solid") {
        let tris = parse_ascii(data)?;
        if !tris.is_empty() {
            return Ok(tris);
        }
    }

    // Last resort: a binary file whose size does not match its header exactly.
    if let Some(n) = binary_count(data) {
        let available = (data.len() - 84) / 50;
        let n = n.min(available);
        if n > 0 {
            return Ok(parse_binary(data, n));
        }
    }
    bail!("file is not a recognisable STL (neither binary nor ASCII)")
}

fn binary_count(data: &[u8]) -> Option<usize> {
    if data.len() < 84 {
        return None;
    }
    Some(u32::from_le_bytes([data[80], data[81], data[82], data[83]]) as usize)
}

fn read_f32(data: &[u8], off: usize) -> f32 {
    f32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
}

fn parse_binary(data: &[u8], n: usize) -> Vec<[[f32; 3]; 3]> {
    let mut tris = Vec::with_capacity(n);
    for i in 0..n {
        let base = 84 + i * 50 + 12; // skip the stored normal; it is recomputed
        let mut tri = [[0.0f32; 3]; 3];
        for (v, vert) in tri.iter_mut().enumerate() {
            for (c, coord) in vert.iter_mut().enumerate() {
                *coord = read_f32(data, base + v * 12 + c * 4);
            }
        }
        tris.push(tri);
    }
    tris
}

fn parse_ascii(data: &[u8]) -> Result<Vec<[[f32; 3]; 3]>> {
    let text = String::from_utf8_lossy(data);
    let mut tokens = text.split_whitespace();
    let mut tris = Vec::new();
    let mut verts: Vec<[f32; 3]> = Vec::with_capacity(3);

    while let Some(tok) = tokens.next() {
        if tok.eq_ignore_ascii_case("vertex") {
            let mut v = [0.0f32; 3];
            for c in v.iter_mut() {
                let t = tokens.next().context("unexpected end of ASCII STL")?;
                *c = t
                    .parse::<f32>()
                    .with_context(|| format!("bad number '{t}' in ASCII STL"))?;
            }
            verts.push(v);
            if verts.len() == 3 {
                tris.push([verts[0], verts[1], verts[2]]);
                verts.clear();
            }
        } else if tok.eq_ignore_ascii_case("endloop") {
            verts.clear();
        }
    }
    Ok(tris)
}
