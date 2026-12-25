"""Each-uisge, Large, 50 mm base: the water horse of Scottish Highland folklore (Irish each uisce, "water
horse"), held to be deadlier than the kelpie. It lives in the sea and the sea lochs rather than in rivers.
A rider who mounts it is stuck fast to its hide; the horse plunges into the depths and devours them, and only
the liver washes ashore. Here it surges out of a breaking sea wave toward the shingle, forequarters reared,
forelegs striking, with a mane of bladderwrack and a torn plaid from its last rider still stuck to its flank.

Body on the Horse kit (`horse.horse_ops`, as for the Nightmare), pitched up 24 degrees about
the hips (`Pitched`, a rotation wrapper round every primitive) and sunk so that the hindquarters are in the
sea. The Kelpie stands on a loch shore with drips and wet weed; this figure is at sea, reared, with
bladderwrack (fronds with air bladders), barnacle and limpet clusters, and the plaid.

Built here:
- Mane and forelock: bladderwrack fronds streaming back from the crest, beaded with air bladders.
- Tail: kelp ribbons trailing back into the wave.
- The plaid: a cloth patch stuck to the left shoulder and flank (an offset shell of the hide), with a
  tartan sett cut as crossing grooves, a torn hem and a strip hanging free (fixed to the hide along its edge).
- Barnacle and limpet clusters on the flanks and chest.
- Base (rocky): the sea over the rear two thirds of the base, rising toward the back into a breaking wave
  that curls over the croup, with foam where the chest breaks the surface; shingle and two rocks on the
  shore in front.

FDM: the tartan grooves are cut wider and shallower, the bladderwrack is thicker.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Displace, Ellipsoid, Func, Noise3, Prim, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.horse import horse_ops
from detailed.undead import Tube

META = {"name": "Each-uisge", "diam": 50.0, "size": "L", "height": 34.0, "color": (40, 58, 62)}
TAGS = {"category": "monster", "race": "each-uisge", "creature_type": "fey", "role": "lure",
        "weapons": ["bite", "hooves"], "gear": [], "armor": "none",
        "features": ["water horse", "bladderwrack mane", "kelp tail", "barnacles", "torn plaid", "breaking wave"],
        "pose": "surging out of a breaking wave, reared, forelegs striking"}
HEAD_TOP = None
PITCH = -24.0  # degrees about X: negative lifts the forequarters


class Pitched(Prim):
    """prim rotated by M about the pivot P: world = P + M @ (local - P)."""

    def __init__(self, prim, P, M):
        self.p, self.P, self.M = prim, np.asarray(P, float), np.asarray(M, float)

    def bbox(self):
        lo, hi = self.p.bbox()
        cs = np.array([[x, y, z] for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])])
        w = self.P + (cs - self.P) @ self.M.T
        return w.min(0), w.max(0)

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.P[0], Y - self.P[1], Z - self.P[2]
        M = self.M
        lx = M[0, 0] * dx + M[1, 0] * dy + M[2, 0] * dz + self.P[0]
        ly = M[0, 1] * dx + M[1, 1] * dy + M[2, 1] * dz + self.P[1]
        lz = M[0, 2] * dx + M[1, 2] * dy + M[2, 2] * dz + self.P[2]
        return self.p(lx, ly, lz)


def _sea_top(X, Y, H):
    """Sea surface height: low at the shore line, rising to the back, with swell lines across."""
    t = np.clip((Y + 9.0) / 24.0, 0.0, 1.0)
    return H + 1.3 + 7.4 * t * t * (3 - 2 * t) + 0.35 * np.sin(X * 0.55 + Y * 0.9) + 0.25 * np.sin(X * 1.3 - Y * 0.4)


def build(seed=2611):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.118)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    s = 1.3
    y0 = 1.0
    g = H - 7.5  # the horse's own ground, below the sea
    ops0, info0 = horse_ops(g, raise_fore=-1, head_pitch=52.0, neck_up=1.2, s=s, y0=y0)
    P = np.array([0.0, y0 + 8.0 * s, g + 15.0 * s])  # hips
    M = rot_matrix(PITCH, 0, 0)
    W = lambda q: P + M @ (np.asarray(q, float) - P)  # noqa: E731
    ops = [(op, Pitched(p, P, M), k) for op, p, k in ops0]
    info = {}
    for k, v in info0.items():
        if k in ("crest", "eyes"):
            info[k] = [W(q) for q in v]
        elif k == "hooves":
            info[k] = {kk: W(q) for kk, q in v.items()}
        elif k in ("head_R",):
            info[k] = M @ v
        elif isinstance(v, np.ndarray) and v.shape == (3,):
            info[k] = W(v)
        else:
            info[k] = v
    # keep the hind half in the sea: nothing below the base top
    f = field_from_ops(ops, h, pad=5.0)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    n1 = Noise3(0.5, seed)
    f.d[band] = (f.d[band] + 0.03 * n1(Xb, Yb, Zb)).astype(np.float32)  # wet hide
    for e in info["eyes"]:
        f.add(Sphere(e + (e - info["poll"]) * 0.02, rf(0.46)), k=0.06)  # glinting eyes
    # ---- the plaid: an offset shell of the hide over the left shoulder and flank
    pc = W(np.array([4.3 * s, y0 - 3.0 * s, g + 15.0 * s]))
    pR = M @ rot_matrix(0, 0, 8)
    reg = Ellipsoid(pc, (3.6, 6.0 * s, 3.6 * s), pR)
    Xf, Yf, Zf = (np.broadcast_to(A, f.d.shape) for A in (X, Y, Zg))
    near = (np.abs(f.d) < 1.2) & (Xf > 1.0)
    Xn, Yn, Zn = Xf[near], Yf[near], Zf[near]
    tear = Noise3(1.1, seed + 4)
    rd = reg(Xn, Yn, Zn) + 0.35 * tear(Xn, Yn, Zn)  # torn outline
    thick = config.fdm_pick(0.55, 0.75)
    cloth = np.maximum(f.d[near] - thick, rd)
    dn = np.minimum(f.d[near], cloth)
    # tartan sett: crossing grooves in the cloth's own frame (local y along the body, local z up)
    L = (np.stack([Xn - pc[0], Yn - pc[1], Zn - pc[2]], 1)) @ pR
    gw, gd = config.fdm_pick(0.16, 0.28), config.fdm_pick(0.16, 0.12)
    for per, off, ax in ((1.9, 0.0, 1), (1.9, 0.0, 2), (1.9, 0.62, 1), (1.9, 0.62, 2)):
        u = np.abs(np.mod(L[:, ax] + off, per) - per / 2) - (per / 2 - gw)
        cut = (u > 0) & (rd < -0.4) & (cloth < 0.05)
        dn = np.where(cut, np.minimum(f.d[near], np.maximum(f.d[near] - (thick - gd), rd)), dn)
    f.d[near] = dn.astype(np.float32)
    fops = []
    # a torn strip hanging free from the lower edge, lying against the flank
    a = W(np.array([4.6 * s, y0 - 1.2 * s, g + 12.4 * s]))
    tp = f.surface_point(np.array([0.0, a[1], a[2]]), (1, 0, 0), t_max=12.0)
    if tp is not None:
        q = [tp + np.array([-0.2, 0, 0]), tp + np.array([0.15, 0.6, -2.2]), tp + np.array([0.35, 1.4, -4.4])]
        fops.append(("add", Tube(q, [rf(0.62), rf(0.55), rf(0.45)]), 0.25))
    # ---- bladderwrack mane: fronds streaming back off the crest, beaded with air bladders
    crest = info["crest"]
    rb = config.fdm_pick(0.42, 0.55)
    for i, c in enumerate(crest[1:], 1):
        t = i / (len(crest) - 1)
        for sx in (-1, 1):
            ln = rng.uniform(4.6, 6.6) * (1.05 - 0.25 * t)
            back = _n(np.array([sx * 0.55, 1.0, -0.15 - 0.3 * t]))
            p0 = c + np.array([sx * 0.4, 0.0, 0.2])
            p1 = p0 + back * ln * 0.5 + np.array([0, 0, 0.6])
            p2 = p0 + back * ln + np.array([sx * 0.8, 0, -1.4])
            fops.append(("add", Tube([p0, p1, p2], [0.62, 0.5, rf(0.38)]), 0.25))
            for u in (0.45, 0.8):  # air bladders in pairs along the frond
                b = p0 + (p1 - p0) * (u * 2) if u < 0.5 else p1 + (p2 - p1) * ((u - 0.5) * 2)
                fops.append(("add", Ellipsoid(b, (rb * 1.25, rb * 1.6, rb * 1.1)), 0.1))
    poll = info["poll"]
    fl = [poll + np.array([0, -0.2, 0.6]), poll + np.array([0.4, -1.6, 0.1]), poll + np.array([0.6, -2.0, -1.8])]
    fops.append(("add", Tube(fl, [0.62, 0.5, rf(0.38)]), 0.2))  # forelock
    fops.append(("add", Ellipsoid(fl[1], (rb * 1.2, rb * 1.5, rb * 1.1)), 0.1))
    # ---- kelp tail: ribbons trailing back into the wave
    tr = info["tail_root"]
    for j in range(4):
        sp = (j - 1.5) * 0.8
        q = [tr, tr + np.array([sp, 2.2, 0.4]), tr + np.array([sp * 1.5, 4.4, -0.4]), tr + np.array([sp * 2.0, 6.6, -2.6])]
        fops.append(("add", Tube(q, [0.9, 0.75, 0.6, 0.55]), 0.3))
    # ---- barnacle and limpet clusters
    for _ in range(16):
        sx = rng.choice([-1, 1])
        q = W(np.array([sx * 4.0 * s, y0 + rng.uniform(-7.5, 6.0) * s, g + rng.uniform(12.0, 18.0) * s]))
        if sx > 0 and np.linalg.norm(q - pc) < 7.0:
            continue  # not on the plaid
        tp = f.surface_point(np.array([0.0, q[1], q[2]]), (sx, 0, 0), t_max=12.0)
        if tp is None:
            continue
        nrm = np.array([sx, 0, 0.2])
        for k in range(rng.integers(2, 4)):
            o = tp + np.array([0, rng.uniform(-0.9, 0.9), rng.uniform(-0.9, 0.9)])
            r = rng.uniform(0.45, 0.7)
            fops.append(("add", Ellipsoid(o + nrm * 0.1, (r, r, r)), 0.12))  # barnacle cone
            fops.append(("sub", Sphere(o + _n(nrm) * (r + 0.05), r * 0.42), 0.05))  # its open top
    for op, p, k in fops:
        f.apply(p, op, k)
    Zb = np.broadcast_to(Zg, f.d.shape)
    f.d = np.maximum(f.d, (H - 0.6) - Zb).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.4)).astype(np.float32)
    HEAD_TOP = float(max(poll[2] + 1.2, crest[-1][2] + 1.0) - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- the sea, the breaking wave, foam, shingle
    wn = Noise3(0.9, seed + 9)

    def sea(Xs, Ys, Zs):
        top = _sea_top(Xs, Ys, H) + 0.2 * wn(Xs, Ys, Zs)
        shore = -(Ys + 9.0 + 1.6 * np.sin(Xs * 0.35))  # the sea ends at a wavy shore line
        return np.maximum((Zs - top) * 0.8, np.maximum(shore, (H - 1.0) - Zs))

    gops = [("add", Func(sea, (-R, -12.0, H - 1.0), (R, R, H + 8.0)), 0.0)]
    # breaking wave: an arc round behind the hindquarters, its lip curling in over the croup
    wc = np.array([0.0, P[1] - 1.0])
    for j in range(13):
        th = math.radians(18 + 144 * j / 12)
        rr = 11.5
        x, y = wc[0] + rr * math.cos(th), wc[1] + rr * math.sin(th)
        hgt = 3.4 + 2.6 * math.sin(th) ** 2  # highest straight behind
        zc = float(_sea_top(np.array(x), np.array(y), H)) + hgt - 1.6
        inward = _n(np.array([wc[0] - x, wc[1] - y, 0.0]))
        gops.append(("add", Displace(Ellipsoid((x, y, zc), (2.8, 2.8, hgt * 0.75), rot_matrix(0, 0, math.degrees(th))),
                                     lambda X_, Y_, Z_: 0.25 * wn(X_ * 1.7, Y_ * 1.7, Z_ * 1.7), 0.3), 1.4))
        top = np.array([x, y, zc + hgt * 0.6])
        lip = top + inward * 2.0 + np.array([0, 0, 0.7])
        gops.append(("add", Tube([top - inward * 0.6, lip, lip + inward * 1.0 + np.array([0, 0, -1.3])], [1.3, 0.95, rf(0.65)]), 0.6))
        if j % 2 == 0:  # foam curds on the crest
            gops.append(("add", Sphere(lip + np.array([0, 0, 0.5]), 0.9), 0.4))
    # foam where the barrel and chest break the surface
    for _ in range(26):
        sx = rng.choice([-1, 1])
        y = rng.uniform(-6.0, 9.0)
        x = sx * rng.uniform(4.6, 7.4)
        c = np.array([x, y, float(_sea_top(np.array(x), np.array(y), H)) + 0.2])
        r = rng.uniform(0.7, 1.3)
        gops.append(("add", Ellipsoid(c, (r * 1.3, r * 1.1, r * 0.7)), 0.5))
    # shingle and rocks on the shore
    for _ in range(30):
        x = rng.uniform(-20, 20)
        y = rng.uniform(-22, -10)
        if x * x + y * y > (R_top - 2.0) ** 2:
            continue
        r = rng.uniform(0.5, 1.1)
        gops.append(("add", Ellipsoid((x, y, H + 0.1), (r * 1.3, r, r * 0.6), rot_matrix(0, 0, rng.uniform(0, 180))), 0.2))
    crag = lambda n: (lambda X_, Y_, Z_: 0.5 * n(X_, Y_, Z_) - 0.2 * np.abs(n(X_ * 1.8, Y_ * 1.8, Z_ * 1.8)))  # noqa: E731
    for (x, y, ax, ay, az) in [(-15.5, -12.5, 3.0, 2.4, 2.4), (16.0, -11.0, 2.2, 1.9, 1.6)]:
        gops.append(("add", Displace(Ellipsoid((x, y, H + 0.3), (ax, ay, az)), crag(Noise3(1.5, int(abs(x * 7)) + 3)), 0.6), 0.4))
    ground = field_from_ops(gops, config.vox(0.14), pad=0.8)
    Xg, Yg, Zg2 = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg2, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base + ground.to_manifold() + m_fig
    parts = out.decompose()
    if len(parts) > 1:
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the poll above the base top (mane fronds included)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/each_uisge.py",
#  "items": [
#   {"id": "detail:each_uisge", "name": "Each-uisge", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/each_uisge.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["coast", "water"],
#     "features": ["barnacles", "bladderwrack mane", "breaking wave", "kelp tail", "torn plaid", "water horse"],
#     "origin": ["irish", "scottish"],
#     "pose": ["surging out of a breaking wave, reared, forelegs striking"],
#     "race": ["each-uisge"],
#     "role": ["lure"],
#     "weapons": ["bite", "hooves"]}}
#  ]}
# ///
