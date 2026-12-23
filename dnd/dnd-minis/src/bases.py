"""Textured, name-engraved miniature bases (SDF built, meshed with sdf.mesh)."""
import numpy as np

import quality
import sdf
from minilib import BASES

TEXTURES = (None, "plain", "cobble", "flagstone", "rocky", "grass", "cave")


def _rng_spots(name, D, n, rt, lo, hi, rng):
    out = []
    for _ in range(n):
        a = rng.uniform(0, 2 * np.pi)
        r = rng.uniform(lo, hi) * rt
        out.append((r * np.cos(a), r * np.sin(a)))
    return out


def _text_mask(name, D):
    """Engraving bitmap, mirrored so it reads correctly viewed from below.

    Stroke width of DejaVu Sans Bold (Arial Bold where DejaVu is missing; see detailkit/fonts.py) at these heights (2.2-3.0 mm text) is ~0.4-0.55 mm, so strokes
    are widened by 0.08 mm per side so the grooves reach the 0.6 mm resin minimum. The ridges left
    between letters are 0.45 mm-tall relief on the solid base underside, not free-standing walls.
    """
    from PIL import Image, ImageDraw
    from detailkit.fonts import truetype
    font = truetype(64, bold=True)
    probe = ImageDraw.Draw(Image.new("L", (8, 8)))
    x0, y0, x1, y1 = probe.textbbox((0, 0), name, font=font)
    tw, th_px = x1 - x0, y1 - y0
    pad = 16
    img = Image.new("L", (tw + 2 * pad, th_px + 2 * pad), 0)
    ImageDraw.Draw(img).text((pad - x0, pad - y0), name, fill=255, font=font)
    mask = np.asarray(img) > 127
    th = 2.2 if D <= 25 else 3.0
    px_mm = th / th_px
    if tw * px_mm > 0.78 * D:
        px_mm = 0.78 * D / tw
    from scipy import ndimage

    def disk(r_mm):
        r = max(1, int(round(r_mm / px_mm)))
        y, x = np.ogrid[-r:r + 1, -r:r + 1]
        return x * x + y * y <= r * r

    mask = np.pad(mask, 24)
    mask = ndimage.binary_dilation(mask, disk(0.08))
    return np.fliplr(mask), px_mm


def make_base(size="M", texture=None, name=None):
    D = BASES[size] if isinstance(size, str) else float(size)
    h = 3.0 if D <= 25 else 3.5
    rt = D / 2 - 1.3
    body = sdf.revolve([(0, 0), (D / 2, 0), (D / 2, 0.45), (D / 2 - 0.9, h), (0, h)])

    def fade(P):
        r = np.sqrt(P[:, 0] ** 2 + P[:, 1] ** 2)
        return np.clip((rt - r) / 0.8, 0, 1)

    def top(P):  # texture only on the top face (spec gate, applied to every texture)
        return P[:, 2] > h - 0.6

    rng = np.random.default_rng(len(str(name)) + int(D))
    extras = []
    fn, amp = None, 0.5
    if texture == "cobble":
        amp = 0.4

        def fn(P):
            F1, F2, _ = sdf.cells(P * np.array([0.5, 0.5, 0.0]) + np.array([0, 0, 0.5]))
            return fade(P) * 0.35 * np.clip((F2 - F1) * 2.0, 0, 1) * top(P)
    elif texture == "flagstone":
        amp = 0.4

        def fn(P):
            F1, F2, _ = sdf.cells(P * np.array([1 / 4.5, 1 / 4.5, 0.0]) + np.array([0, 0, 0.5]))
            stones = (np.clip((F2 - F1) * 4.0, 0, 1) > 0.25) * 0.3
            return fade(P) * (stones + 0.05 * sdf.fbm(P * 1.5)) * top(P)
    elif texture == "rocky":
        def fn(P):
            return fade(P) * (0.35 * sdf.fbm(P * 0.9, 4) - 0.05) * top(P)
        for (x, y) in _rng_spots(name, D, 3, rt, 0.45, 0.8, rng):
            radii = (rng.uniform(1.2, 2.0), rng.uniform(1.0, 1.6), rng.uniform(0.6, 0.9))
            e = sdf.ellipsoid((x, y, h), radii)
            extras.append(sdf.displace(e, lambda P: 0.15 * sdf.fbm(P * 2.5), 0.15))
    elif texture == "grass":
        def fn(P):
            return fade(P) * 0.2 * sdf.fbm(P * 1.2) * top(P)
        r0, r1 = (0.5, 0.3) if quality.Q["fdm"] else (0.32, 0.12)
        for (cx, cy) in _rng_spots(name, D, 9, rt, 0.0, 0.85, rng):
            blades = []
            for _ in range(5):
                dx, dy = rng.uniform(-0.3, 0.3, 2)
                lx, ly = rng.uniform(-0.7, 0.7, 2)
                tz = h + 1.6 + 0.6 * rng.random()
                blades.append(sdf.round_cone((cx + dx, cy + dy, h - 0.1),
                                             (cx + dx + lx, cy + dy + ly, tz), r0, r1))
            extras.append(sdf.union(*blades))
    elif texture == "cave":
        def fn(P):
            return fade(P) * (0.4 * (1 - np.abs(2 * sdf.fbm(P * 0.8, 4) - 1)) - 0.1) * top(P)
        for (x, y) in _rng_spots(name, D, 4, rt, 0.2, 0.8, rng):
            extras.append(sdf.round_cone((x, y, h - 0.2), (x, y, h + 1.2), 0.7, 0.25))

    node = body
    if fn is not None:
        node = sdf.displace(node, fn, amp)
    if extras:
        node = sdf.union(node, *extras, k=0.3)
    if name:
        mask, px_mm = _text_mask(name, D)
        node = sdf.subtract(node, sdf.bitmap_relief(mask, px_mm, 0.45, (0, 0, -0.05)))
    v0 = quality.voxel(size if isinstance(size, str) else None)
    for k in (1.0, 1.013, 0.987, 1.029, 0.971, 1.047):  # marching cubes is occasionally non-manifold
        m = sdf.mesh(node, v0 * k)
        if not m.is_empty() and m.status().name == "NoError":
            break
    return m, h
