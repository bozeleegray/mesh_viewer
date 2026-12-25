"""Tatzelwurm, Medium, 25 mm base: the "clawed worm" of Alpine folklore rearing from its hole in a scree slope, a
thick, scaly serpent with only two stout clawed forelegs and a hissing cat's head, ears flat and jaws wide.

Detail pass:
- Head: a real cat's skull with a broad muzzle, wrinkled nose, brows drawn down over slit eyes, cheek ruffs, ears
  laid back, and jaws open on long fangs and a curled tongue (it was a smooth ball with a mouse's face).
- Neck and forelegs: shaggy lock fur that thins out into scales over the shoulders; the paws have separate toes and
  hooked claws, one braced on a rock, the other raised to swipe.
- Body: overlapping diamond scales that shrink with the body, belly scutes and a low spiny crest down the back (it
  had a few loose studs).
- Base (rocky): split, tilted slabs of scree that the coils push aside, edelweiss with woolly star petals, and the
  horned skull of a chamois it has eaten.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Sphere, rot_matrix
from detailed.bodyfur import LockFur
from detailed.canine import FlatCone, _n, fur_pass
from detailed.gray_ooze import _curve, _limb
from detailed.magma_mephit import crust_fn
from detailed.spinefur import spine_coords
from detailed.undead import Tube

META = {"name": "Tatzelwurm", "diam": 25.0, "size": "M", "height": 15.0, "color": (120, 110, 84)}
TAGS = {"category": "monster", "race": "tatzelwurm", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite", "claws"], "gear": [], "armor": "none",
        "features": ["serpent body", "cat head", "forelegs", "scales", "fangs"], "pose": "rearing, hissing, paw raised"}
HEAD_TOP = None


def _smooth(x):
    x = np.clip(x, 0, 1)
    return x * x * (3 - 2 * x)


def _snakeskin(f, Q, rs, around, amp, weight):
    """Diamond scales in the body's own frame: `around` scales in a ring whatever the girth, so they shrink with
    the body; scutes across the belly. weight: a factor per spine sample (0 where the fur takes over)."""
    tang = np.gradient(Q, axis=0)
    band, j, P, _arc, _al, ang, _r = spine_coords(f, Q, tang, 0.45)
    ds = np.linalg.norm(np.diff(Q, axis=0), axis=1)
    pitch = 2 * math.pi * np.asarray(rs) / around
    cum = np.concatenate([[0.0], np.cumsum(ds / ((pitch[1:] + pitch[:-1]) / 2))])
    tn = tang / np.linalg.norm(tang, axis=1, keepdims=True)
    v = (cum[j] + np.einsum("ij,ij->i", P - Q[j], tn[j]) / pitch[j]) / 1.25
    u = ang / (2 * math.pi) * around
    p, q = u + v, v - u  # diamond lattice
    fp, fq = p - np.floor(p), q - np.floor(q)
    edge = np.minimum(np.minimum(fp, 1 - fp), np.minimum(fq, 1 - fq))
    scale = _smooth(edge / 0.36) * (0.75 + 0.25 * (fp + fq) / 2)
    fs = v * 0.9 - np.floor(v * 0.9)
    scute = np.clip(fs / 0.7, 0, 1) * _smooth((1 - fs) / 0.28)
    belly = np.clip((np.abs(ang) - 2.05) / 0.2, 0, 1)
    size = np.clip(np.asarray(rs)[j] / 1.6, 0.35, 1.0)
    rel = amp * size * ((1 - belly) * (scale - 0.6) + belly * (scute - 0.6))
    f.d[band] = (f.d[band] - rel * np.asarray(weight)[j]).astype(np.float32)


def _paw(f, wr, d, up, spread, claw):
    """A broad cat's paw at wr pointing along d: pad, four toes with hooked claws."""
    pick, rf = config.fdm_pick, config.r_feature
    side = _n(np.cross(d, up))
    M = np.stack([side, d, up], 1)
    f.add(Ellipsoid(wr + d * 0.5, (1.15, 1.15, 0.8), M), k=0.35)
    for i, a in enumerate((-1.5, -0.5, 0.5, 1.5)):
        t = _n(d + side * a * spread)
        k0 = wr + d * 0.95 + side * a * 0.5 + t * 0.35
        f.add(Ellipsoid(k0, (0.46, 0.72, 0.52), np.stack([_n(np.cross(t, up)), t, _n(np.cross(_n(np.cross(t, up)), t))], 1)), k=0.1)
        c = k0 + t * 0.5 + up * 0.12
        r = rf(pick(0.33, 0.5))
        f.add(_limb([c, c + t * 0.55 + up * 0.08, c + t * (0.6 + claw) - up * 0.55], [r * 1.15, r, r * 0.92], 4), k=0.05)


def build(seed=1779):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    pick = config.fdm_pick
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.5), config.vox(0.097))
    # ---- serpent body: tail tip, one coil over the rocks, up into the rearing chest
    ctrl = [V(3.2, -8.4, 0.7), V(7.6, -5.0, 0.9), V(8.4, 1.0, 1.5), V(5.4, 6.4, 2.2), V(-0.6, 7.6, 2.5), V(-4.6, 4.0, 2.9),
            V(-2.8, 0.6, 5.0), V(-0.4, 0.2, 8.6), V(0.4, -1.4, 12.2), V(0.4, -2.6, 14.0)]
    rad = [0.45, 0.85, 1.35, 1.85, 2.2, 2.4, 2.5, 2.5, 1.95, 1.7]
    Q = _curve(ctrl, 14)
    rs = np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rad)), rad)
    rs = np.convolve(np.pad(rs, 6, mode="edge"), np.ones(13) / 13, mode="valid")
    rs = np.maximum(rs, pick(0.45, 0.55))
    for i in range(0, len(Q) - 1, 6):  # in short runs, each evaluated only near itself
        f.add(Tube(Q[i:i + 7], rs[i:i + 7], exact=True))
    wt = np.clip((H + 9.4 - Q[:, 2]) / 2.4, 0, 1)
    _snakeskin(f, Q, rs, pick(19, 13), pick(0.2, 0.12), wt)
    tg = np.gradient(Q, axis=0)
    last = int(np.argmax(Q[:, 2] > H + 8.6)) or len(Q) - 20
    s_run, nxt = 0.0, 0.8
    for i in range(1, last):  # low crest of back-raked spines
        s_run += float(np.linalg.norm(Q[i] - Q[i - 1]))
        if s_run < nxt:
            continue
        t = _n(tg[i])
        up = _n(np.array([0, 0.45 * np.clip(t[2] * 2, 0, 1) + 1e-3, 1.0]) - t * (t @ np.array([0, 0.45 * np.clip(t[2] * 2, 0, 1) + 1e-3, 1.0])))
        ht = 0.35 + 0.42 * rs[i]
        nxt = s_run + 0.55 + 0.42 * rs[i]
        b = Q[i] + up * (rs[i] - 0.25)
        f.add(FlatCone(b, b + up * (ht + 0.25) - t * ht * 0.7, 0.3 + 0.25 * rs[i], pick(0.28, 0.5), pick(0.62, 0.95), side=t, rr=0.15), k=0.12)
    # ---- shoulders and forelegs: right braced on a rock, left raised
    f.add(Ellipsoid(V(0.2, -1.0, 9.6), (2.7, 2.1, 2.9), rot_matrix(-14, 0, 0)), k=1.0)
    sR, eR, wR = V(-1.9, -1.0, 9.4), V(-4.4, -1.4, 6.6), V(-3.6, -4.6, 3.7)
    sL, eL, wL = V(2.4, -1.2, 9.8), V(5.0, -2.2, 8.4), V(5.4, -5.0, 11.0)
    for a, b, c in ((sR, eR, wR), (sL, eL, wL)):
        f.add(_limb([a, (a + b) / 2, b, (b + c) / 2, c], [1.7, 1.5, 1.1, 1.05, 0.8]), k=0.6)
        f.add(Ellipsoid(b + (0, 0.35, 0), (0.95, 0.95, 0.95)), k=0.3)
    # ---- head
    hc = V(0.5, -4.0, 15.6)
    M = rot_matrix(-2, 0, 12)
    P = lambda x, y, z: hc + M @ np.array([x, y, z], float)  # noqa: E731
    E = lambda c, r, rx=0, ry=0, rz=0: Ellipsoid(P(*c), r, M @ rot_matrix(rx, ry, rz))  # noqa: E731
    f.add(E((0, 0.3, 0.2), (2.15, 2.1, 1.85)), k=0.8)
    f.add(E((0, -1.75, -0.1), (1.15, 1.35, 0.85), 10), k=0.45)  # muzzle
    for sx in (-1, 1):
        f.add(E((sx * 1.65, -0.1, -0.7), (0.95, 1.25, 1.35), 0, 0, sx * 12), k=0.5)  # cheeks
        f.add(E((sx * 0.62, -2.55, -0.38), (0.72, 0.72, 0.58)), k=0.12)  # whisker pads, lifted in the snarl
    f.add(E((0, -1.35, -2.35), (1.1, 1.6, 0.55), -26), k=0.4)  # dropped jaw
    f.add(E((0, -0.2, -1.75), (1.45, 1.1, 0.95)), k=0.5)  # its hinge
    f.sub(E((0, -2.1, -1.42), (0.98, 1.6, 0.68), -12), k=0.15)  # the open mouth
    f.add(_limb([P(0, -0.7, -1.95), P(0, -1.7, -2.0), P(0, -2.45, -2.05), P(0, -2.75, -1.75)], [0.6, 0.52, 0.45, pick(0.32, 0.5)]), k=0.12)  # curled tongue
    for sx in (-1, 1):
        f.add(Cone(P(sx * 0.68, -2.55, -0.6), P(sx * 0.62, -2.65, -1.95), pick(0.4, 0.52), pick(0.25, 0.46)), k=0.05)  # upper fangs
        f.add(Cone(P(sx * 0.62, -2.5, -2.75), P(sx * 0.6, -2.7, -1.95), pick(0.36, 0.5), pick(0.24, 0.46)), k=0.05)  # lower fangs
        f.add(E((sx * 1.02, -1.35, 0.62), (0.56, 0.5, 0.5)), k=0.05)  # eye
        f.sub(Box(P(sx * 1.18, -1.86, 0.62), (0.11, 0.24, 0.36), 0.05, M @ rot_matrix(0, 0, sx * 18)), k=0.02) if not config.FDM else None
        f.add(_limb([P(sx * 0.32, -1.95, 0.72), P(sx * 1.0, -1.6, 1.12), P(sx * 1.75, -0.75, 1.3)], [pick(0.36, 0.45), pick(0.45, 0.55), pick(0.35, 0.5)]), k=0.2)  # brow
        for j in range(2):  # wrinkles of the snarl
            f.sub(_limb([P(sx * 0.12, -2.3 + 0.42 * j, 0.62 + 0.18 * j), P(sx * 0.62, -2.2 + 0.42 * j, 0.32 + 0.16 * j)], [0.12, 0.09]), k=0.05) if not config.FDM else None
        b0, tip = P(sx * 1.35, 0.35, 1.25), P(sx * 3.3, 2.0, 1.75)
        op = _n(M @ np.array([sx * 0.5, -0.75, 0.75]))
        f.add(FlatCone(b0, tip, 1.15, pick(0.32, 0.5), pick(0.85, 1.25), side=_n(np.cross(op, tip - b0)), rr=0.3), k=0.25)  # ears flat
        f.sub(_limb([b0 + op * 0.55 + (tip - b0) * 0.12, b0 + op * 0.6 + (tip - b0) * 0.62], [0.55, 0.22]), k=0.15)
    f.add(E((0, -3.0, 0.08), (0.5, 0.34, 0.32)), k=0.07)  # nose
    f.sub(E((0, -3.25, -0.4), (0.09, 0.3, 0.35)), k=0.08)
    # ---- fur over the head, neck and forelegs
    A = pick(0.68, 0.55)
    reg = [LockFur([(P(0, 1.4, 0.6), V(0.2, -0.6, 11.2), 2.7)], (0, 0.5, -1), 0.8, 2.1, 0.5 * A, seed + 1),  # mane down the neck
           LockFur([(P(-1.7, 0.2, -0.9), P(-1.9, 0.9, -1.4), 1.3)], M @ np.array([-0.7, 0.7, -0.8]), 0.6, 1.6, 0.42 * A, seed + 2),
           LockFur([(P(1.7, 0.2, -0.9), P(1.9, 0.9, -1.4), 1.3)], M @ np.array([0.7, 0.7, -0.8]), 0.6, 1.6, 0.42 * A, seed + 3),
           LockFur([(P(0, -0.6, 1.2), P(0, 0.8, 1.6), 1.6)], M @ np.array([0, 1.0, 0.1]), 0.45, 1.1, 0.14 * A, seed + 4)]
    for i, (a, b, c) in enumerate(((sR, eR, wR), (sL, eL, wL))):
        reg += [LockFur([(a, b, 1.9)], _n(b - a), 0.7, 1.8, 0.42 * A, seed + 5 + 2 * i), LockFur([(b, c, 1.3)], _n(c - b), 0.55, 1.4, 0.28 * A, seed + 6 + 2 * i)]
    none = LockFur([], (0, 0, -1), 1.0, 1.0, 0.0, seed)
    quiet = [(P(0, -2.2, -0.2), P(0, -3.2, -2.4), 1.5), (P(-1.05, -1.6, 0.7), P(1.05, -1.6, 0.7), 0.75),
             (P(-1.7, 0.7, 1.5), P(-3.3, 2.0, 1.75), 1.0), (P(1.7, 0.7, 1.5), P(3.3, 2.0, 1.75), 1.0)]
    fur_pass(f, reg, none, quiet=quiet, band=0.7)
    _paw(f, wR, _n(np.array([0.05, -1.0, -0.25])), _n(np.array([0, -0.25, 1.0])), 0.18, 0.25)
    _paw(f, wL, _n(np.array([-0.12, -0.85, 0.5])), _n(np.array([0, 0.5, 0.85])), 0.3, 0.45)
    HEAD_TOP = float(hc[2] + 1.9 - H)
    # ---- scree, skull, edelweiss
    g = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 6.0), config.vox(0.097))
    rock = crust_fn(seed, amp=0.16, crack=0.07, cell=1.5)
    for x, y, z, ex, ey, ez, ax, ay, az in ((-3.7, -5.4, 1.3, 2.6, 1.9, 1.4, 6, -5, 12), (1.6, 2.4, 1.0, 3.4, 2.6, 1.3, 12, 8, 30), (2.6, 3.4, 2.6, 2.4, 1.9, 0.9, -14, 12, 70),
                                            (-8.0, 1.0, 0.7, 1.9, 1.5, 0.8, 16, 14, 40), (-7.0, 7.0, 0.6, 1.8, 1.4, 0.7, -16, -10, 10), (3.6, 9.4, 0.5, 1.6, 1.2, 0.7, -18, 6, 60),
                                            (10.0, 4.6, 0.4, 1.1, 1.3, 0.6, 5, 18, 20), (-8.2, -3.4, 0.4, 1.2, 1.0, 0.6, 14, 0, 75), (0.6, -6.6, 0.3, 1.2, 0.9, 0.6, 8, -12, 35)):
        g.add(Displace(Box(V(x, y, z), (ex, ey, ez), 0.3, rot_matrix(ax, ay, az)), rock, 0.2), k=0.12)
    for _ in range(26):  # small rubble
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(3, 10.6)
        e = rng.uniform(0.35, 0.7)
        g.add(Box(V(r * math.cos(a), r * math.sin(a), 0.15), (e * 1.2, e, e * 0.8), 0.12, rot_matrix(*rng.uniform(-30, 30, 2), rng.uniform(0, 90))), k=0.06)
    sc = V(-0.6, -8.9, 1.15)  # chamois skull
    N = rot_matrix(12, 0, -62)
    S = lambda x, y, z: sc + N @ np.array([x, y, z], float)  # noqa: E731
    g.add(Ellipsoid(S(0, 0.9, 0.2), (1.0, 1.1, 0.95), N), k=0.1)
    g.add(_limb([S(0, 0.6, 0.1), S(0, -0.8, -0.2), S(0, -1.8, -0.45)], [0.85, 0.6, 0.48]), k=0.2)
    for sx in (-1, 1):
        g.sub(Sphere(S(sx * 0.85, 0.25, 0.4), 0.42), k=0.06)
        g.sub(Ellipsoid(S(sx * 0.24, -2.1, -0.2), (0.15, 0.45, 0.2), N), k=0.04)
        r = pick(0.42, 0.55)
        g.add(_limb([S(sx * 0.45, 0.9, 0.9), S(sx * 0.6, 0.9, 2.3), S(sx * 0.75, 1.5, 3.1), S(sx * 0.8, 2.3, 2.9)], [r, r * 0.95, r * 0.85, pick(0.3, 0.5)]), k=0.08)  # hooked horns
    for x, y, z, r in ((-6.6, -7.4, 1.7, 1.25), (7.2, 8.0, 1.6, 1.05), (-9.6, 4.2, 1.6, 1.15)):
        b = V(x, y, -0.1)
        g.add(_limb([b, b + (0.1, 0, z * 0.5), b + (0, 0, z)], [0.45, pick(0.36, 0.5), 0.45]), k=0.05)
        for i in range(7):
            a = 2 * math.pi * i / 7
            d = np.array([math.cos(a), math.sin(a), 0.12 if i % 2 else 0.4])
            g.add(FlatCone(b + (0, 0, z), b + (0, 0, z) + d * r, 0.42, pick(0.3, 0.5), pick(0.64, 1.2), side=np.array([-math.sin(a), math.cos(a), 0]), rr=0.2), k=0.06)
        for i in range(4):
            a = math.pi / 2 * i
            g.add(Sphere(b + (0.24 * math.cos(a), 0.24 * math.sin(a), z + 0.38), 0.28), k=0.05)
        g.add(Ellipsoid(b + (0, 0, z + 0.1), (0.6, 0.6, 0.35)), k=0.05)
    base, _ = textured_base(D, "rocky", seed=seed)
    m = base
    for q in (g, f):
        X, Y, Zg = q.grid()
        q.d = np.maximum(q.d, (H - 0.6) - np.broadcast_to(Zg, q.d.shape)).astype(np.float32)
        q.d = np.maximum(q.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
        m = m + q.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the head above the base top (ears excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tatzelwurm.py",
#  "items": [
#   {"id": "detail:tatzelwurm", "name": "Tatzelwurm", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/tatzelwurm.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["mountain"],
#     "features": ["cat head", "fangs", "forelegs", "scales", "serpent body"],
#     "origin": ["germanic"],
#     "pose": ["rearing, hissing, paw raised"],
#     "race": ["tatzelwurm"],
#     "region": ["alpine"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
