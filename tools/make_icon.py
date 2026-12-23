#!/usr/bin/env python3
"""Draw the program icon, a twenty-sided die shown as a shaded mesh, into assets/ (icon.png, icon.ico, icon.icns).

    python3 tools/make_icon.py      # needs numpy and Pillow; only run it to change the drawing
"""
import os

import numpy as np
from PIL import Image, ImageDraw

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets")
SS = 4  # supersampling


def icosahedron():
    g = (1 + 5 ** 0.5) / 2
    v = np.array([(s * a, t * b, 0) for a, b in [(1, g)] for s in (-1, 1) for t in (-1, 1)], float)
    v = np.vstack([v, v[:, [2, 0, 1]], v[:, [1, 2, 0]]]) / (1 + g * g) ** 0.5
    edge = min(np.linalg.norm(v[0] - w) for w in v[1:])
    near = lambda i, j: abs(np.linalg.norm(v[i] - v[j]) - edge) < 1e-6
    n = len(v)
    faces = [(i, j, k) for i in range(n) for j in range(i + 1, n) for k in range(j + 1, n)
             if near(i, j) and near(j, k) and near(i, k)]
    return v, faces


def view(v, faces):
    """Turn one face to the viewer with a corner of it pointing up, as a die is usually drawn."""
    c = v[list(faces[0])].mean(axis=0)
    z = c / np.linalg.norm(c)
    y = v[faces[0][0]] - c
    y /= np.linalg.norm(y)
    return v @ np.array([np.cross(y, z), y, z]).T


def draw(size):
    n = size * SS
    im = Image.new("RGBA", (n, n))
    d = ImageDraw.Draw(im)
    pad = n * (0.0 if size <= 32 else 0.04)
    d.rounded_rectangle([pad, pad, n - 1 - pad, n - 1 - pad], radius=n * 0.2, fill=(27, 32, 44, 255))
    v, faces = icosahedron()
    v = view(v, faces)
    r = n * (0.46 if size <= 32 else 0.40)
    pts = [(n / 2 + p[0] * r, n / 2 - p[1] * r) for p in v]
    light = np.array([-0.45, 0.65, 0.62])
    light /= np.linalg.norm(light)
    lo, hi = np.array([120, 24, 34]), np.array([255, 122, 84])
    line = max(1, round(n * (0.03 if size <= 32 else 0.014)))
    front = []
    for f in faces:
        a, b, c = v[list(f)]
        nrm = np.cross(b - a, c - a)
        nrm *= np.sign(nrm @ (a + b + c)) / np.linalg.norm(nrm)
        if nrm[2] > 1e-6:
            front.append((f, max(0.0, nrm @ light)))
    for f, s in front:
        d.polygon([pts[i] for i in f], fill=tuple(int(x) for x in lo + (hi - lo) * s) + (255,))
    edges = {tuple(sorted(e)) for f, _ in front for e in ((f[0], f[1]), (f[1], f[2]), (f[0], f[2]))}
    ink = (255, 236, 214, 255)
    for i, j in edges:
        d.line([pts[i], pts[j]], fill=ink, width=line)
    for i in {i for e in edges for i in e}:  # mesh corners, and round joints
        q = line * (0.5 if size <= 32 else 1.25)
        x, y = pts[i]
        d.ellipse([x - q, y - q, x + q, y + q], fill=ink)
    return im.resize((size, size), Image.LANCZOS)


if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    sizes = {s: draw(s) for s in (16, 24, 32, 48, 64, 128, 256, 512, 1024)}
    sizes[256].save(os.path.join(OUT, "icon.png"), optimize=True)
    ico = [16, 24, 32, 48, 64, 128, 256]
    sizes[256].save(os.path.join(OUT, "icon.ico"), sizes=[(s, s) for s in ico],
                    append_images=[sizes[s] for s in ico[:-1]])
    sizes[1024].save(os.path.join(OUT, "icon.icns"),
                     append_images=[sizes[s] for s in (32, 64, 128, 256, 512)])
