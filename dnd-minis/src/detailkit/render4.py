"""Smooth-shaded (vertex-normal) software renderer: front, 3/4, side and back views.

Pure numpy, vectorized: triangles are rasterized in batches grouped by their
bounding-box size, with a per-pixel depth test.
"""
import math

import numpy as np
from PIL import Image, ImageDraw

from .fonts import label_font

VIEWS = (("front", 0.0), ("3/4", -40.0), ("side", -90.0), ("back", 180.0))


def _mesh(m):
    mesh = m.to_mesh()
    return np.asarray(mesh.vert_properties)[:, :3].astype(np.float64), np.asarray(mesh.tri_verts).astype(np.int64)


def vertex_normals(v, f):
    fn = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]])  # area weighted
    vn = np.zeros_like(v)
    for k in range(3):
        np.add.at(vn, f[:, k], fn)
    vn /= np.linalg.norm(vn, axis=1, keepdims=True) + 1e-12
    return vn, fn


def _camera(az, el):
    a, e = math.radians(az), math.radians(el)
    Rz = np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1]])
    right = np.array([1.0, 0, 0])
    up = np.array([0, math.sin(e), math.cos(e)])
    toward = np.array([0, -math.cos(e), math.sin(e)])  # camera sits on the -Y (front) side
    return np.stack([right, up, toward]) @ Rz


def _raster(P, f, cn, size):
    """P: projected verts (N,3) in pixels (x, y down, depth toward viewer)."""
    zbuf = np.full(size * size, -np.inf)
    nbuf = np.zeros((size * size, 3))
    A, B, C = P[f[:, 0]], P[f[:, 1]], P[f[:, 2]]
    area = (B[:, 0] - A[:, 0]) * (C[:, 1] - A[:, 1]) - (B[:, 1] - A[:, 1]) * (C[:, 0] - A[:, 0])
    keep = area < -1e-12  # front facing (y axis points down)
    xs = np.stack([A[:, 0], B[:, 0], C[:, 0]], 1)
    ys = np.stack([A[:, 1], B[:, 1], C[:, 1]], 1)
    x0, x1 = np.floor(xs.min(1)).astype(int), np.ceil(xs.max(1)).astype(int)
    y0, y1 = np.floor(ys.min(1)).astype(int), np.ceil(ys.max(1)).astype(int)
    keep &= (x1 >= 0) & (y1 >= 0) & (x0 < size) & (y0 < size)
    ext = np.maximum(x1 - x0, y1 - y0) + 1
    idx_all = np.nonzero(keep)[0]
    buckets = [2, 4, 8, 16, 32]
    lo = 0
    groups = []
    for K in buckets:
        sel = idx_all[(ext[idx_all] > lo) & (ext[idx_all] <= K)]
        groups.append((K, sel))
        lo = K
    big = idx_all[ext[idx_all] > lo]

    def commit(pix, dep, tri, w):
        o = np.lexsort((-dep, pix))
        pix, dep, tri, w = pix[o], dep[o], tri[o], w[o]
        first = np.ones(len(pix), bool)
        first[1:] = pix[1:] != pix[:-1]
        pix, dep, tri, w = pix[first], dep[first], tri[first], w[first]
        better = dep > zbuf[pix]
        pix, dep, tri, w = pix[better], dep[better], tri[better], w[better]
        zbuf[pix] = dep
        n = (w[:, :1] * cn[tri, 0] + w[:, 1:2] * cn[tri, 1] + w[:, 2:3] * cn[tri, 2])
        nbuf[pix] = n

    def bary(t, gx, gy):
        ax, ay = A[t, 0][:, None], A[t, 1][:, None]
        bx, by = B[t, 0][:, None], B[t, 1][:, None]
        cx, cy = C[t, 0][:, None], C[t, 1][:, None]
        den = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy)
        den = np.where(np.abs(den) < 1e-12, 1e-12, den)
        w0 = ((by - cy) * (gx - cx) + (cx - bx) * (gy - cy)) / den
        w1 = ((cy - ay) * (gx - cx) + (ax - cx) * (gy - cy)) / den
        return w0, w1, 1.0 - w0 - w1

    for K, sel in groups:
        if len(sel) == 0:
            continue
        oy, ox = np.divmod(np.arange(K * K), K)
        chunk = max(1, 4_000_000 // (K * K))
        for s in range(0, len(sel), chunk):
            t = sel[s:s + chunk]
            px = x0[t][:, None] + ox[None, :]
            py = y0[t][:, None] + oy[None, :]
            w0, w1, w2 = bary(t, px + 0.5, py + 0.5)
            ins = (w0 >= -1e-6) & (w1 >= -1e-6) & (w2 >= -1e-6) & (px >= 0) & (py >= 0) & (px < size) & (py < size)
            if not ins.any():
                continue
            ti, ki = np.nonzero(ins)
            dep = w0[ti, ki] * A[t[ti], 2] + w1[ti, ki] * B[t[ti], 2] + w2[ti, ki] * C[t[ti], 2]
            w = np.stack([w0[ti, ki], w1[ti, ki], w2[ti, ki]], 1)
            commit(py[ti, ki] * size + px[ti, ki], dep, t[ti], w)
    for t in big:
        xa, xb = max(0, x0[t]), min(size - 1, x1[t])
        ya, yb = max(0, y0[t]), min(size - 1, y1[t])
        gy, gx = np.mgrid[ya:yb + 1, xa:xb + 1]
        gx, gy = gx.ravel(), gy.ravel()
        w0, w1, w2 = bary(np.array([t]), gx[None, :] + 0.5, gy[None, :] + 0.5)
        ins = ((w0 >= -1e-6) & (w1 >= -1e-6) & (w2 >= -1e-6))[0]
        if not ins.any():
            continue
        w = np.stack([w0[0, ins], w1[0, ins], w2[0, ins]], 1)
        dep = w[:, 0] * A[t, 2] + w[:, 1] * B[t, 2] + w[:, 2] * C[t, 2]
        commit(gy[ins] * size + gx[ins], dep, np.full(ins.sum(), t), w)
    return zbuf.reshape(size, size), nbuf.reshape(size, size, 3)


def _shade(zbuf, nbuf, color, bg):
    n = nbuf / (np.linalg.norm(nbuf, axis=2, keepdims=True) + 1e-12)
    L1 = np.array([-0.45, 0.55, 0.70]); L1 /= np.linalg.norm(L1)
    L2 = np.array([0.6, 0.2, 0.35]); L2 /= np.linalg.norm(L2)
    H = L1 + np.array([0, 0, 1.0]); H /= np.linalg.norm(H)
    diff = np.clip(n @ L1, 0, 1)
    fill = np.clip(n @ L2, 0, 1)
    sky = 0.5 + 0.5 * n[..., 1]
    spec = np.clip(n @ H, 0, 1) ** 40
    col = np.asarray(color, float) / 255.0
    rgb = col * (0.16 + 0.14 * sky[..., None] + 0.62 * diff[..., None] + 0.16 * fill[..., None]) + 0.18 * spec[..., None]
    rgb = np.clip(rgb, 0, 1) * 255
    out = np.empty(zbuf.shape + (3,), np.uint8)
    out[:] = bg
    hit = np.isfinite(zbuf)
    out[hit] = rgb[hit].astype(np.uint8)
    return out


def render_views(m, size=1024, color=(176, 168, 156), bg=(246, 244, 240), el=18.0, views=VIEWS, ss=2, crease=35.0):
    """Returns a list of (label, PIL image). ss = supersampling factor."""
    v, f = _mesh(m)
    vn, fn = vertex_normals(v, f)
    fn = fn / (np.linalg.norm(fn, axis=1, keepdims=True) + 1e-12)
    cn = vn[f]  # per-corner normals; fall back to the face normal across creases (> crease degrees)
    hard = np.einsum("fkc,fc->fk", cn, fn) < math.cos(math.radians(crease))
    cn[hard] = np.repeat(fn[:, None, :], 3, 1)[hard]
    c = (v.max(0) + v.min(0)) / 2.0
    v = v - c
    S = size * ss
    cams = [_camera(az, el) for _, az in views]
    ext = 0.0
    for R in cams:
        p = v @ R.T
        ext = max(ext, np.abs(p[:, 0]).max(), np.abs(p[:, 1]).max())
    scale = (S * 0.46) / ext
    out = []
    for (label, _), R in zip(views, cams):
        p = v @ R.T
        P = np.stack([p[:, 0] * scale + S / 2, S / 2 - p[:, 1] * scale, p[:, 2]], 1)
        zb, nb = _raster(P, f, cn @ R.T, S)
        img = Image.fromarray(_shade(zb, nb, color, bg))
        if ss > 1:
            img = img.resize((size, size), Image.LANCZOS)
        out.append((label, img))
    return out


def _font(px):
    return label_font(px)


def four_view_sheet(m, title, path, size=1024, color=(176, 168, 156), note=None):
    return image_sheet(render_views(m, size=size, color=color), title, path, size=size, note=note)


def image_sheet(views, title, path, size=1024, note=None):
    """Sheet of (label, image) views of side `size`, two in a row; at least two rows."""
    top = 70
    sheet = Image.new("RGB", (2 * size, max(2, (len(views) + 1) // 2) * size + top), (255, 255, 255))
    d = ImageDraw.Draw(sheet)
    d.text((20, 16), title + (f"   ({note})" if note else ""), fill=(20, 20, 20), font=_font(34))
    for i, (label, img) in enumerate(views):
        x, y = (i % 2) * size, top + (i // 2) * size
        sheet.paste(img, (x, y))
        d.text((x + 16, y + 12), label, fill=(60, 60, 60), font=_font(28))
    if path.lower().endswith((".jpg", ".jpeg")):
        sheet.save(path, quality=88, optimize=True)
    else:
        sheet.save(path, optimize=True)
    return path
