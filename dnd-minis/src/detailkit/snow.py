"""Snow-cover pass (#139). snow_pass lays snow on every upward-facing surface of a Manifold whose slope is below a threshold: rounded drifts on roofs and caps on sills, ledges, posts and curbs. The top surface is found as a height map (area-weighted surface samples binned on an XY grid, highest sample per cell), the snow thickness is shaped by the distance to the edge of each snow patch (rounded edges) and value noise (drifts), and the snow layer is evaluated as a signed-distance field and meshed by marching cubes. Snow only rests on top surfaces, so it never grows into a door or window opening below a lintel; keep_out rectangles keep it off seats for removable pieces and door approaches. icicles hangs blunt icicles (at least 1.0 mm thick in FDM) under an eave line. Units mm, Z up."""
import math

import numpy as np
from manifold3d import Manifold, OpType
from scipy.ndimage import binary_closing, distance_transform_edt, gaussian_filter, grey_dilation, grey_erosion, label

from detailkit import config
from detailkit.config import fdm_pick
from detailkit.sdf import Field, Noise2
from detailkit.validate import to_trimesh


def top_map(m, h, density=0.15, seed=0):
    tm = to_trimesh(m)
    tri = np.asarray(tm.triangles)
    fn = np.asarray(tm.face_normals)
    area = np.asarray(tm.area_faces)
    k = np.maximum(1, np.ceil(area / (density * h * h)).astype(int))
    fi = np.repeat(np.arange(len(tri)), k)
    rng = np.random.default_rng(seed)
    u = rng.random(len(fi))
    v = rng.random(len(fi))
    flip = u + v > 1
    u[flip] = 1 - u[flip]
    v[flip] = 1 - v[flip]
    A, B, C = tri[fi, 0], tri[fi, 1], tri[fi, 2]
    P = A + u[:, None] * (B - A) + v[:, None] * (C - A)
    P = np.vstack([P, tri.reshape(-1, 3)])
    nzs = np.concatenate([fn[fi, 2], np.repeat(fn[:, 2], 3)])
    lo, hi = P.min(0), P.max(0)
    x0 = lo[0] - 2 * h
    y0 = lo[1] - 2 * h
    nx = int(math.ceil((hi[0] - x0) / h)) + 3
    ny = int(math.ceil((hi[1] - y0) / h)) + 3
    ix = np.floor((P[:, 0] - x0) / h + 0.5).astype(int)
    iy = np.floor((P[:, 1] - y0) / h + 0.5).astype(int)
    flat = ix * ny + iy
    zt = np.full(nx * ny, -np.inf)
    np.maximum.at(zt, flat, P[:, 2])
    top = P[:, 2] >= zt[flat] - 1e-6
    nz = np.zeros(nx * ny)
    nz[flat[top]] = nzs[top]
    zt[~np.isfinite(zt)] = np.nan
    return x0, y0, zt.reshape(nx, ny), nz.reshape(nx, ny)


def snow_pass(m, rng, depth=None, max_slope=50.0, h=None, keep_out=(), drift=0.35, min_patch=4.0, edge=None, smooth=1.2, bridge=4.5):
    depth = depth or fdm_pick(1.4, 1.6)
    h = h or config.vox(0.3)
    x0, y0, zt, nz = top_map(m, h)
    nx, ny = zt.shape
    ca = math.cos(math.radians(max_slope))
    fin = np.isfinite(zt)
    up = fin & (nz >= ca)
    z = np.where(fin, zt, -1e3)
    lim = 1.5 * h * math.tan(math.radians(max_slope)) + 1.0   # steps under ~1 mm (shingle butts) are buried
    dx = np.abs(np.diff(z, axis=0)) > lim
    dy = np.abs(np.diff(z, axis=1)) > lim
    bad = np.zeros_like(up)
    bad[:-1, :] |= dx
    bad[1:, :] |= dx
    bad[:, :-1] |= dy
    bad[:, 1:] |= dy
    up &= ~bad
    # Close gaps narrower than `bridge` mm (steep shingle butts, joint walls, the flanks of a ridge roll)
    # so the snow is not cut into strips with thin edges; cells without any surface (holes) stay open.
    kc = max(3, int(round(bridge / h)) | 1)
    up = binary_closing(up, structure=np.ones((kc, kc), bool), border_value=0) & fin
    X = x0 + h * np.arange(nx)
    Y = y0 + h * np.arange(ny)
    for xa, xb, ya, yb in keep_out:
        up[np.ix_((X >= xa) & (X <= xb), (Y >= ya) & (Y <= yb))] = False
    lab, n = label(up)
    counts = np.bincount(lab.ravel())
    small = counts < (min_patch / (h * h))
    small[0] = False
    up[small[lab]] = False
    if not up.any():
        return m
    q = np.clip(distance_transform_edt(up) * h / depth, 0, 1)
    # Blunt rounded edge: the layer starts at `edge` (>= the minimum feature) at a patch boundary and
    # rises on a quarter-circle to the full depth, so no feather edge thinner than the print minimum.
    e0 = edge if edge is not None else config.min_feature() * 0.9
    s = e0 + (depth - e0) * np.sqrt(1 - (1 - q) ** 2)
    noise = Noise2(6.0, int(rng.integers(1 << 30)))
    XX, YY = np.meshgrid(X, Y, indexing="ij")
    s = s * (1 + drift * noise(XX, YY))
    s[~up] = 0.0
    sink = max(0.4, 1.3 * h * math.tan(math.radians(max_slope)))
    # Snow top base: the height map dilated over `smooth` mm and blurred inside each patch, so the snow
    # surface rides smoothly over shingle rows and joints instead of copying their steps (which left
    # thin fins); the sunk bottom keeps the raw height map.
    zr = np.where(up, zt, -1e3)
    kk = max(3, int(round(smooth / h)) | 1)
    zd = np.where(up, grey_dilation(zr, size=(kk, kk)), 0.0)
    sg = 0.5 * smooth / h
    den = gaussian_filter(up.astype(float), sg)
    zsm = np.where(up, gaussian_filter(zd, sg) / np.maximum(den, 1e-6), np.nan)
    zsm = np.maximum(zsm, zt)
    # Sunk bottom: the height map eroded over the same window, so the layer reaches below every local
    # shingle step and overlaps the solid without leaving slivers between them.
    zbt = np.where(up, np.minimum(grey_erosion(np.where(up, zt, 1e3), size=(kk, kk)), zt), np.nan)
    zlo = np.nanmin(zbt[up]) - sink - 2 * h
    zhi = np.nanmax(zsm[up] + s[up]) + 2 * h
    F = Field((x0, y0, zlo), (x0 + h * (nx - 1), y0 + h * (ny - 1), zhi), h)
    fx, fy = int(F.n[0]), int(F.n[1])
    if (fx, fy) != (nx, ny):
        def fit(a, fill):
            out = np.full((fx, fy), fill, dtype=a.dtype)
            cx, cy = min(fx, nx), min(fy, ny)
            out[:cx, :cy] = a[:cx, :cy]
            return out
        zt, zbt, zsm, s, up = fit(zt, np.nan), fit(zbt, np.nan), fit(zsm, np.nan), fit(s, 0.0), fit(up, False)
    Z = F.lo[2] + h * np.arange(F.n[2])
    ZT = np.where(up, zbt, -1e3)[:, :, None]
    ZS = np.where(up, zsm, -1e3)[:, :, None]
    S = s[:, :, None]
    f = np.maximum(ZT - sink - Z[None, None, :], Z[None, None, :] - (ZS + S))
    f = np.maximum(f, 0.12 - S)
    F.d = f.astype(np.float32)
    snow = F.to_manifold()
    if snow.is_empty():
        return m
    r = Manifold.batch_boolean([m, snow], OpType.Add)
    parts = r.decompose()
    if len(parts) > 1:
        r = max(parts, key=lambda p: p.volume())
    return r


def icicles(p0, p1, rng, pitch=2.0, length=(1.0, 2.6), z_min=None, embed=0.4, keep=0.75):
    """Blunt icicles hanging under the straight line p0 -> p1 (3D points, normally level)."""
    r0, r1 = fdm_pick(0.75, 0.8), fdm_pick(0.35, 0.55)
    p0 = np.asarray(p0, float)
    p1 = np.asarray(p1, float)
    Ln = np.linalg.norm(p1 - p0)
    n = max(1, int(Ln // pitch))
    out = []
    for i in range(n):
        t = (i + 0.5) / n + rng.uniform(-0.25, 0.25) / n
        if rng.random() > keep:
            continue
        p = p0 + t * (p1 - p0)
        L = rng.uniform(*length)
        if z_min is not None:
            L = min(L, p[2] - z_min)
        if L < 2 * r1 + 0.3:
            continue
        tip = (p[0], p[1], p[2] - L)
        cone = Manifold.cylinder(L + embed, r1, r0, config.seg(12)).translate(tip)
        ball = Manifold.sphere(r1, config.seg(10)).translate(tip)
        out.append(Manifold.batch_boolean([cone, ball], OpType.Add))
    return Manifold.batch_boolean(out, OpType.Add) if out else Manifold()
