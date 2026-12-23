"""Small software renderer for preview PNGs (z-buffered, smooth shaded, numpy only)."""
import math
import os
import sys

import numpy as np
from PIL import Image, ImageDraw

from detailkit.fonts import label_font


def vertex_normals(verts, faces):
    v0, v1, v2 = verts[faces[:, 0]], verts[faces[:, 1]], verts[faces[:, 2]]
    fn = np.cross(v1 - v0, v2 - v0)
    out = np.zeros((len(verts), 3), np.float64)
    for k in range(3):
        np.add.at(out, faces[:, k], fn)
    return out / (np.linalg.norm(out, axis=1, keepdims=True) + 1e-12)


VIEWS = {"front": (0.0, 15.0), "3/4": (-45.0, 20.0), "side": (90.0, 15.0), "back": (180.0, 15.0)}


def _norm(x):
    return x / np.linalg.norm(x)


def camera_basis(az, el):
    a, e = math.radians(az), math.radians(el)
    d = np.array([math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e)])
    f = -d
    r = _norm(np.cross(f, np.array([0.0, 0.0, 1.0])))
    u = np.cross(r, f)
    return r, u, d


def _update(zbuf, tid, bw0, bw1, pix, z, t, w0, w1):
    order = np.lexsort((-z, pix))
    ps = pix[order]
    uniq, first = np.unique(ps, return_index=True)
    idx = order[first]
    zz = z[idx]
    better = zz > zbuf[uniq]
    uniq, idx, zz = uniq[better], idx[better], zz[better]
    zbuf[uniq] = zz
    tid[uniq] = t[idx]
    bw0[uniq] = w0[idx]
    bw1[uniq] = w1[idx]


def render(verts, faces, size=1000, az=0.0, el=15.0, color=(178, 170, 160),
           bg=(245, 243, 238), ss=2, normals=None, center=None, radius=None):
    verts = np.asarray(verts, np.float64)
    faces = np.asarray(faces, np.int64)
    if center is None:
        center = (verts.max(0) + verts.min(0)) / 2.0
    if radius is None:
        radius = np.linalg.norm(verts - center, axis=1).max()
    N = size * ss
    s = N / (2 * radius * 1.04)
    r, u, d = camera_basis(az, el)
    p = verts - center
    xs, ys, depth = p @ r, p @ u, p @ d
    px = xs * s + N / 2
    py = N / 2 - ys * s
    Nv = vertex_normals(verts, faces) if normals is None else normals

    v0, v1, v2 = verts[faces[:, 0]], verts[faces[:, 1]], verts[faces[:, 2]]
    fn = np.cross(v1 - v0, v2 - v0)
    keep = (fn @ d) > 0
    F = faces[keep]
    ids = np.nonzero(keep)[0]
    AX, AY, AZ = px[F[:, 0]], py[F[:, 0]], depth[F[:, 0]]
    BX, BY, BZ = px[F[:, 1]], py[F[:, 1]], depth[F[:, 1]]
    CX, CY, CZ = px[F[:, 2]], py[F[:, 2]], depth[F[:, 2]]
    den = (BY - CY) * (AX - CX) + (CX - BX) * (AY - CY)
    ok = np.abs(den) >= 1e-12
    minx = np.floor(np.minimum(np.minimum(AX, BX), CX))
    maxx = np.floor(np.maximum(np.maximum(AX, BX), CX))
    miny = np.floor(np.minimum(np.minimum(AY, BY), CY))
    maxy = np.floor(np.maximum(np.maximum(AY, BY), CY))
    # cull fully off-screen
    ok &= (maxx >= 0) & (minx < N) & (maxy >= 0) & (miny < N)
    small = ok & ((maxx - minx) <= 7) & ((maxy - miny) <= 7)
    large = ok & ~small

    zbuf = np.full(N * N, -np.inf, np.float64)
    tid = np.full(N * N, -1, np.int64)
    bw0 = np.zeros(N * N, np.float32)
    bw1 = np.zeros(N * N, np.float32)

    oy_, ox_ = np.meshgrid(np.arange(8), np.arange(8), indexing="ij")
    ox_ = ox_.ravel()[None, :]
    oy_ = oy_.ravel()[None, :]

    sidx = np.nonzero(small)[0]
    for c0 in range(0, len(sidx), 40000):
        si = sidx[c0:c0 + 40000]
        ax, ay, bx, by, cx, cy = AX[si, None], AY[si, None], BX[si, None], BY[si, None], CX[si, None], CY[si, None]
        dn = den[si, None]
        x0 = minx[si, None]
        y0 = miny[si, None]
        gx = x0 + ox_ + 0.5
        gy = y0 + oy_ + 0.5
        w0 = ((by - cy) * (gx - cx) + (cx - bx) * (gy - cy)) / dn
        w1 = ((cy - ay) * (gx - cx) + (ax - cx) * (gy - cy)) / dn
        w2 = 1 - w0 - w1
        xi = (x0 + ox_).astype(np.int64)
        yi = (y0 + oy_).astype(np.int64)
        mask = (w0 >= -1e-7) & (w1 >= -1e-7) & (w2 >= -1e-7) & (xi >= 0) & (xi < N) & (yi >= 0) & (yi < N)
        if not mask.any():
            continue
        z = w0 * AZ[si, None] + w1 * BZ[si, None] + w2 * CZ[si, None]
        tt = np.broadcast_to(ids[si, None], mask.shape)
        pix = (yi * N + xi)[mask]
        _update(zbuf, tid, bw0, bw1, pix, z[mask], tt[mask], w0[mask], w1[mask])

    for i in np.nonzero(large)[0]:
        x0 = int(max(0, minx[i])); x1 = int(min(N - 1, maxx[i]))
        y0 = int(max(0, miny[i])); y1 = int(min(N - 1, maxy[i]))
        if x1 < x0 or y1 < y0:
            continue
        gx, gy = np.meshgrid(np.arange(x0, x1 + 1) + 0.5, np.arange(y0, y1 + 1) + 0.5)
        ax, ay, bx, by, cx, cy = AX[i], AY[i], BX[i], BY[i], CX[i], CY[i]
        w0 = ((by - cy) * (gx - cx) + (cx - bx) * (gy - cy)) / den[i]
        w1 = ((cy - ay) * (gx - cx) + (ax - cx) * (gy - cy)) / den[i]
        w2 = 1 - w0 - w1
        m = (w0 >= -1e-7) & (w1 >= -1e-7) & (w2 >= -1e-7)
        if not m.any():
            continue
        z = w0 * AZ[i] + w1 * BZ[i] + w2 * CZ[i]
        pix = (np.arange(y0, y1 + 1)[:, None] * N + np.arange(x0, x1 + 1)[None, :])[m]
        zm = z[m]
        better = zm > zbuf[pix]
        pix = pix[better]
        zbuf[pix] = zm[better]
        tid[pix] = ids[i]
        bw0[pix] = w0[m][better]
        bw1[pix] = w1[m][better]

    img = np.empty((N * N, 3), np.uint8)
    img[:] = bg
    hit = np.nonzero(tid >= 0)[0]
    if len(hit):
        corners = faces[tid[hit]]
        w0 = bw0[hit].astype(np.float64)[:, None]
        w1 = bw1[hit].astype(np.float64)[:, None]
        n = w0 * Nv[corners[:, 0]] + w1 * Nv[corners[:, 1]] + (1 - w0 - w1) * Nv[corners[:, 2]]
        n = n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-12)
        flip = (n @ d) < 0
        n[flip] = -n[flip]
        L1 = _norm(-0.5 * r + 0.6 * u + 0.65 * d)
        L2 = _norm(0.7 * r + 0.1 * u + 0.5 * d)
        diffuse = 0.72 * np.maximum(n @ L1, 0) + 0.25 * np.maximum(n @ L2, 0)
        h = _norm(L1 + d)
        spec = 0.16 * np.maximum(n @ h, 0) ** 24
        rgb = np.asarray(color, np.float64)[None, :] * (0.18 + diffuse)[:, None] + 255.0 * spec[:, None]
        img[hit] = np.clip(rgb, 0, 255).astype(np.uint8)
    return Image.fromarray(img.reshape(N, N, 3)).resize((size, size), Image.LANCZOS)


def _extract(m):
    mesh = m.to_mesh()
    v = np.asarray(mesh.vert_properties)[:, :3].astype(np.float64)
    f = np.asarray(mesh.tri_verts).astype(np.int64)
    return v, f


def render_manifold(m, size=360, az=-30.0, el=20.0, **kw):
    v, f = _extract(m)
    return render(v, f, size=size, az=az, el=el, **kw)


def four_view(obj, size=1000, title=None, color=(178, 170, 160)):
    if isinstance(obj, tuple):
        v, f = np.asarray(obj[0], np.float64), np.asarray(obj[1], np.int64)
    else:
        v, f = _extract(obj)
    nrm = vertex_normals(v, f)
    center = (v.max(0) + v.min(0)) / 2.0
    radius = np.linalg.norm(v - center, axis=1).max()
    top = 48 if title else 0
    W, H = 4 * size, size + 44 + top
    sheet = Image.new("RGB", (W, H), (255, 255, 255))
    d = ImageDraw.Draw(sheet)
    font, tfont = label_font(24), label_font(30, bold=True)
    if title:
        d.text((14, 8), title, fill=(30, 30, 30), font=tfont)
    for k, (label, (az, el)) in enumerate(VIEWS.items()):
        im = render(v, f, size=size, az=az, el=el, color=color, normals=nrm, center=center, radius=radius)
        sheet.paste(im, (k * size, top))
        d.text((k * size + 14, top + size + 8), label, fill=(20, 20, 20), font=font)
    return sheet


def contact_sheet(items, cols=5, cell=300, title=None):
    """items: list of (label, PIL image)."""
    rows = math.ceil(len(items) / cols)
    top = 50 if title else 0
    sheet = Image.new("RGB", (cols * cell, rows * (cell + 34) + top), (255, 255, 255))
    d = ImageDraw.Draw(sheet)
    font, tfont = label_font(17), label_font(26, bold=True)
    if title:
        d.text((14, 10), title, fill=(30, 30, 30), font=tfont)
    for k, (label, im) in enumerate(items):
        r, c = divmod(k, cols)
        x, y = c * cell, top + r * (cell + 34)
        sheet.paste(im.resize((cell, cell)), (x, y))
        d.text((x + 8, y + cell + 6), label, fill=(20, 20, 20), font=font)
    return sheet


if __name__ == "__main__":
    import argparse

    import trimesh

    ap = argparse.ArgumentParser()
    ap.add_argument("stl")
    ap.add_argument("out")
    ap.add_argument("--size", type=int, default=1000)
    a = ap.parse_args()
    tm = trimesh.load(a.stl, force="mesh")
    four_view((np.asarray(tm.vertices, float), np.asarray(tm.faces, np.int64)), a.size,
              title=os.path.basename(a.stl)).save(a.out)
