"""Tarrasque (#1168), Gargantuan in the SRD, on the 50 mm Large base like the other giants of this set: the beast
wading through a walled town. The town is modelled far below the 28 mm figure scale, so the monster reads at its
true size beside houses that reach only to its shins.

- Body: a hunched biped on two pillar legs, the spine running in one curve from the tail over the hips and chest to
  the neck. Broad belly plates cross the throat, chest and belly; a mosaic of scales covers the rest.
- Carapace: a high domed shell from the nape to the hips, divided into keeled scutes. Three rows of long spikes and
  two of shorter ones stand on it, and a row of outward spines edges its thick rim.
- Head: a broad, blunt skull with two horns that sweep out and forward, heavy brows, cheek spines, and gaping jaws
  with two rows of tusk-like teeth and a tongue.
- Arms and legs: the left hand is closed over the top of a wall tower, the right one is raised with its claws
  spread; the right foot comes down on a house. The spiked tail sweeps round through the streets.
- Ground: cobbled streets, a battlemented town wall with a breach, gabled houses (whole, tilted and crushed), rubble.

Statistics: name, size and hit points (HP 697) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, Sphere, frame, rot_matrix, smax
from detailed import young_dragon as yd
from detailed.canine import _n
from detailed.purple_worm import Sweep
from detailed.undead import tube_chunks

META = {"name": "Tarrasque", "diam": 50.0, "size": "L", "height": 30.0, "color": (134, 112, 92)}
TAGS = {"category": "monster", "race": "tarrasque", "creature_type": "monstrosity", "role": "titanic destroyer",
        "weapons": ["bite", "claws", "horns", "tail"], "gear": [], "armor": "none",
        "features": ["spiked carapace", "forward-curving horns", "gaping jaws", "tusk-like teeth", "belly plates",
                     "scaly hide", "spiked tail", "ruined town", "town wall", "tower", "crushed houses", "rubble"],
        "pose": "striding through a walled town, jaws agape, one hand on a tower, the other raised to strike"}
HEAD_TOP = None

# carapace frame: S along the spine (toward the head), N out of the back
SH_C = np.array([0.0, 4.4, 19.9])
SH_N = _n((0, 0.70, 0.71))
SH_S = _n(np.cross((1.0, 0, 0), SH_N))
SH_S = SH_S if SH_S[2] > 0 else -SH_S
SH_R = np.array([9.6, 12.4, 8.8])  # half width, half length, height


def scutes():
    """Scute centres (x, s) in the shell frame: staggered rows along the spine; row 0 is the midline."""
    out = []
    for row, (x, n) in enumerate(((0.0, 6), (3.6, 5), (7.0, 4))):
        for sg in ((1,) if row == 0 else (-1, 1)):
            for i in range(n):
                out.append((sg * x, (i - (n - 1) / 2) * 3.7, row))
    return out


def shell_point(x, s, H):
    """Point and outward normal on the dome above (x, s)."""
    q = max(1 - (x / SH_R[0]) ** 2 - (s / SH_R[1]) ** 2, 0.02)
    n = SH_R[2] * math.sqrt(q)
    ex = np.array([1.0, 0, 0])
    p = SH_C + (0, 0, H) + ex * x + SH_S * s + SH_N * n
    d = _n(ex * x / SH_R[0] ** 2 + SH_S * s / SH_R[1] ** 2 + SH_N * n / SH_R[2] ** 2)
    return p, d


def carapace(H, seed):
    C = SH_C + (0, 0, H)
    E = Ellipsoid(C, SH_R, np.column_stack([(1.0, 0, 0), SH_S, SH_N]))
    P = [(x, s) for x, s, _ in scutes()]
    tree = cKDTree(np.array(P))
    nz = Noise3(1.7, seed)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = X - C[0], Y - C[1], Z - C[2]
        s = y * SH_S[1] + z * SH_S[2]
        n = y * SH_N[1] + z * SH_N[2]
        d = E(X, Y, Z)
        w = 0.35 * nz(X, Y, Z)
        dd, _ = tree.query(np.stack([(x + w).ravel(), (s + w).ravel()], 1), k=2, workers=-1)
        gap = (dd[:, 1] - dd[:, 0]).reshape(x.shape)
        c = dd[:, 0].reshape(x.shape)
        edge = np.clip(gap / 0.9, 0, 1)
        lift = 0.62 * edge * (2 - edge) + 0.5 * np.clip(1 - c / 2.0, 0, 1)  # plates rise to a boss
        ring = 0.09 * np.sin(c * config.fdm_pick(7.5, 5.0)) * edge  # growth rings
        rim = 0.55 * np.exp(-((n - 0.9) / 0.75) ** 2)  # thick rolled edge
        q = np.clip((n - 1.4) / 1.0, 0, 1)
        return smax((d - (lift + ring) * q - rim + 0.25) * 0.85, 0.2 - n, 0.5)

    ops = [("add", Func(fn, C - 14.0, C + 14.0), 0.35)]
    tip = config.fdm_pick(0.36, 0.54)
    for x, s, row in scutes():
        p, d = shell_point(x, s, H)
        L = {0: 4.7, 1: 3.9, 2: 2.8}[row] * (1 - 0.35 * (abs(s) / 10.0) ** 2)
        r = {0: 1.35, 1: 1.2, 2: 1.0}[row]
        ops += horn(p - d * 0.5, d, L + 0.6, r, tip, -SH_S * 0.35)
    for sg in (-1, 1):  # spines round the rim
        for t in np.radians(np.arange(-64, 75, 17)):
            o = np.array([sg * math.cos(t) * SH_R[0], 0, 0]) + SH_S * math.sin(t) * SH_R[1]
            p = C + o * 1.0 + SH_N * 0.9
            ops += horn(p - _n(o) * 0.6, _n(_n(o) + SH_N * 0.15 - SH_S * 0.2), 2.9, 0.95, tip, -SH_S * 0.3)
    return ops


def horn(p, d, L, r0, r1, bend):
    """Tapered, slightly curved spike as one blended tube."""
    t = np.linspace(0, 1, 7)
    W = [p + d * L * u + np.asarray(bend) * L * u * u for u in t]
    return [("add", q, 0.3) for q in tube_chunks(W, list(r0 * (1 - t) ** 0.85 + r1), 8, exact=True)]


def head(L):
    """(skin parts, hard parts added after the skin texture); L: x side, y up, z forward."""
    M, H = [], []
    m = lambda p, k: M.append(("add", p, k))  # noqa: E731
    a = lambda p, k: H.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: H.append(("sub", p, k))  # noqa: E731
    JR = rot_matrix(41, 0, 0)
    hinge = np.array([0, -1.5, 0.2])
    J = lambda *q: hinge + JR @ np.array(q, float)  # noqa: E731
    m(L.ell((0, 0.5, 0.2), (3.3, 2.7, 3.4)), 1.2)
    m(L.ell((0, 0.35, 4.0), (2.5, 1.75, 3.8)), 0.9)
    m(L.ell((0, 0.15, 6.9), (2.15, 1.5, 1.9)), 0.7)
    m(L.ell(J(0, -0.75, 3.2), (2.35, 1.1, 4.4), JR), 0.6)  # lower jaw
    m(L.ell(J(0, -0.6, 6.2), (1.75, 1.05, 1.6), JR), 0.6)
    for sg in (-1, 1):
        m(L.ell((sg * 2.2, -1.4, 0.4), (1.4, 2.1, 2.0), rot_matrix(18, 0, 0)), 0.9)  # jaw muscle
        m(L.cone((sg * 1.1, 1.75, 5.6), (sg * 2.1, 2.1, 2.0), 0.55, 0.9), 0.6)  # brow running down to the snout
        m(L.ell((sg * 1.1, 1.2, 7.6), (0.75, 0.65, 0.8)), 0.4)  # nostril mound
    # mouth: hollow between the jaws
    cut(L.ell((0, -1.55, 5.0), (1.75, 0.75, 4.4), rot_matrix(4, 0, 0)), 0.2)
    cut(L.ell(J(0, 0.55, 4.6), (1.7, 0.95, 3.9), JR), 0.2)
    T = yd.catmull([L.p(J(0, 0.0, 1.8)), L.p(J(0, 0.35, 4.0)), L.p(J(0, 0.55, 5.6)), L.p(J(0, 1.2, 6.8))], 5)
    for q in tube_chunks(T, list(np.linspace(0.95, 0.55, len(T)) * L.s), 20, exact=True):
        a(q, 0.25)
    tip = config.fdm_pick(0.32, 0.5) / L.s
    root = config.fdm_pick(0.58, 0.66)
    n = config.fdm_pick(6, 5)
    for sg in (-1, 1):  # teeth, following the U of each jaw; the second from the front is a tusk
        for i in range(n):
            u = i / (n - 1)
            x, z = sg * (0.55 + 1.35 * math.sin(u * math.pi / 2) ** 0.8), 8.1 - 5.4 * u ** 1.25
            ln = (0.9, 1.75, 1.0, 1.2, 0.85, 0.6)[i]
            a(L.cone((x, -0.55, z), (x * 1.04, -1.05 - ln, z - 0.15), root, tip), 0.12)
            x, z = sg * (0.42 + 1.4 * math.sin(u * math.pi / 2) ** 0.8), 7.2 - 5.0 * u ** 1.25
            ln = (0.7, 1.55, 0.8, 1.0, 0.7, 0.5)[i]
            a(L.cone(J(x, -0.15, z), J(x * 1.05, 0.45 + ln, z - 0.2), root, tip), 0.12)
        cut(L.ell((sg * 1.25, 1.35, 8.35), (0.42, 0.36, 0.5)), 0.12)
        e = np.array([sg * 2.2, 0.85, 3.8])  # eye under the brow
        cut(L.ell(e + (sg * 0.55, 0, 0.1), (0.75, 0.6, 0.95)), 0.15)
        a(L.sphere(e + (sg * 0.1, 0.0, 0.05), 0.68), 0.0)
        a(L.cone(e + (sg * 0.05, 0.6, 1.6), e + (sg * 0.6, 1.0, -1.1), 0.42, 0.75), 0.55)
        W = yd.catmull([L.p(q) for q in ((sg * 2.0, 2.0, -0.8), (sg * 4.4, 3.5, -1.5), (sg * 6.3, 4.4, 0.4),
                                         (sg * 6.3, 5.0, 3.8), (sg * 5.0, 6.2, 6.6))], 8)
        t = np.linspace(0, 1, len(W))
        r = 1.55 * (1 - t) ** 0.75 + config.fdm_pick(0.36, 0.5) + 0.1 * np.sin(t * 62) * (t < 0.6)
        for q in tube_chunks(W, list(r * L.s), 40, exact=True):
            a(q, 0.4)
        for y, z, ln in ((0.0, -1.6, 2.8), (-1.6, -1.3, 2.5), (-3.0, -0.6, 1.9)):  # cheek spines, swept back
            H.extend(horn(L.p((sg * 2.6, y, z)), _n(L.R @ np.array([sg * 1.0, 0.1 * y, -0.75])), ln * L.s, 0.7, tip * L.s,
                          (0, 0, 0.1)))
    for z, ln in ((6.2, 0.9), (4.4, 1.2), (2.4, 1.5), (0.3, 1.9)):  # crest along the snout
        H.extend(horn(L.p((0, 1.6 + (0.4 if z < 3 else 0), z)), _n(L.R @ np.array([0, 1.0, -0.45])), (ln + 0.5) * L.s, 0.7,
                      tip * L.s, (0, 0, 0)))
    # chin spikes
    for sg in (-1, 1):
        H.extend(horn(L.p(J(sg * 0.9, -1.2, 6.4)), _n(L.R @ JR @ np.array([sg * 0.3, -1.0, -0.2])), 1.7 * L.s, 0.6, tip * L.s,
                      (0, 0, 0)))
    return M, H


def limb(J, r, bulk):
    """Limb through joints J; bulk: (centre, radii, direction) muscle masses."""
    M = [("add", Ellipsoid(c, rad, np.column_stack(frame(d))), 1.2) for c, rad, d in bulk]
    M.append(("add", yd.limb_tube(J, r, n_per=7), 0.8))
    return M


def digit(pts, r, claw, down):
    pts = [np.asarray(p, float) for p in pts]
    r = [q + config.fdm_pick(0.0, 0.06) for q in r]
    return [("add", yd.limb_tube(pts, r, n_per=5), 0.35)], \
        yd.claw_ops(pts[-1], _n(pts[-1] - pts[-2]), down, claw, 0.62)


def foot(ball, yaw, g):
    """Three broad toes with claws and a heel spur; g: height of the ground under it."""
    M, H = [("add", Ellipsoid(ball + (0, 0.3, 0.1), (2.7, 2.6, 1.7), rot_matrix(0, 0, yaw)), 0.9)], []
    for t in (-36, 0, 36):
        a = math.radians(t + yaw)
        d = np.array([math.sin(a), -math.cos(a), 0])
        p0, p1, p2 = ball + d * 1.0, ball + d * 2.9 + (0, 0, 0.35), ball + d * 4.2
        p0[2], p2[2] = g + 1.3, g + 0.95
        a_, b_ = digit([p0, p1, p2], [1.25, 1.15, 0.95], 2.3, (0, 0, -0.8))
        M += a_
        H += b_
    return M, H


def skin(f, seed, H, sw, quiet):
    """Belly plates across the underside of the trunk, throat and tail; a scale mosaic everywhere else."""
    near = np.nonzero(np.abs(f.d) < 0.9)
    ax = f.axes()
    P = np.stack([ax[k][near[k]] for k in range(3)], 1)
    rng = np.random.default_rng(seed)

    def lattice(a, jit=0.38):
        g = [np.arange(f.lo[k] - a, f.lo[k] + f.h * f.n[k] + a, a) for k in range(3)]
        q = np.stack(np.meshgrid(*g, indexing="ij"), -1).reshape(-1, 3)
        return q + rng.uniform(-jit, jit, q.shape) * a

    a = config.fdm_pick(1.15, 1.6)
    d, _ = cKDTree(lattice(a)).query(P, k=2, workers=-1)
    gap = np.clip((d[:, 1] - d[:, 0]) / (0.34 * a), 0, 1)
    scale = 0.22 * (gap * (2 - gap)) - 0.11
    b = cKDTree(lattice(4.4, 0.45)).query(P, workers=-1)[0]
    scale += 0.32 * np.clip(1 - (b / 1.25) ** 2, 0, 1) ** 0.7
    fine = np.linspace(0, sw.L, int(sw.L / 0.12))
    C = np.stack([np.interp(fine, sw.s, sw.P[:, k]) for k in range(3)], 1)
    dist, i = cKDTree(C).query(P, workers=-1)
    T, D, S = (np.stack([np.interp(fine[i], sw.s, A[:, k]) for k in range(3)], 1) for A in (sw.T, sw.D, sw.S))
    v = P - C[i]
    ang = np.abs(np.arctan2((v * S).sum(1), (v * D).sum(1)))
    rr = np.interp(fine[i], sw.s, sw.r)
    belly = np.clip((ang - 2.28) / 0.12, 0, 1) * np.clip((1.45 * rr + 0.6 - dist) / 0.5, 0, 1) * np.clip((fine[i] - 9) / 3, 0, 1)
    pitch = 1.95
    u = (fine[i] / pitch) % 1.0
    plate = 0.42 * np.clip(u / 0.8, 0, 1) ** 0.6 * np.clip((1 - u) / 0.16, 0, 1) ** 0.6 - 0.2
    lip = -0.22 * np.exp(-((ang - 2.31) / 0.07) ** 2)
    disp = scale * (1 - belly) + (plate + lip) * belly
    for c, r in quiet:  # calmer hide on the face
        disp *= 1 - 0.55 * np.clip((r - np.linalg.norm(P - c, axis=1)) / 1.5, 0, 1)
    f.d[near] -= disp.astype(np.float32)


# ------------------------------------------------------------------ the town
def house(c, yaw, w, l, h, H, tilt=(0, 0), chimney=True):
    """Gabled house (footprint w x l, eaves at h) with a tiled roof, door, windows and chimney."""
    R = rot_matrix(tilt[0], tilt[1], yaw)
    L = Local((c[0], c[1], H - 0.3), R)
    slope = math.radians(50)
    ov = 0.45
    rise = (w / 2 + ov) * math.tan(slope)

    def roof(X, Y, Z):
        d = [X - L.c[0], Y - L.c[1], Z - L.c[2]]
        x, y, z = (sum(R[k, i] * d[k] for k in range(3)) for i in range(3))
        under = h - config.fdm_pick(1.1, 1.35) - z
        s = np.abs(x) * math.sin(slope) + (z - h - rise + 0.35) * math.cos(slope)
        course = (np.abs(x) / 0.85) % 1.0
        s = s - 0.16 * course
        return np.maximum(np.maximum(s, under), np.maximum(np.abs(y) - l / 2 - ov, np.abs(x) - w / 2 - ov))

    ext = max(w, l) * 0.8 + 1.2
    top = h + rise + 1.0
    ops = [("add", L.box((0, 0, h / 2), (w / 2, l / 2, h / 2 + 0.2), 0.1), 0.05),
           ("add", Func(roof, L.c - (ext, ext, 1.0), L.c + (ext, ext, top + 0.8)), 0.0),
           ("add", L.cone((0, -l / 2 - ov, h + rise - 0.6), (0, l / 2 + ov, h + rise - 0.6), 0.42), 0.05)]
    for sg in (-1, 1):
        ops.append(("sub", L.box((0, sg * (l / 2 + ov + 0.1), h + 0.9), (0.42, 0.45, 0.5), 0.05), 0.0))  # gable window
        for y in (-l / 4, l / 4):
            ops.append(("sub", L.box((sg * (w / 2 + 0.05), y, h * 0.36), (0.32, 0.42, 0.45), 0.05), 0.0))
    ops.append(("sub", L.box((0.1, -l / 2 - 0.05, 0.9), (0.5, 0.35, 1.0), 0.05), 0.0))
    if chimney:
        q = np.array([w * 0.24, l * 0.22, 0])
        ops.append(("add", L.box(q + (0, 0, h + rise * 0.55 + 0.6), (0.62, 0.62, rise * 0.5 + 0.7), 0.08), 0.0))
        ops.append(("add", L.box(q + (0, 0, h + rise * 1.05 + 1.0), (0.78, 0.78, 0.25), 0.05), 0.0))
    return ops


def masonry(d, u, z, row=1.0, ln=1.9, dep=0.13):
    """Block joints cut into distance d; u: length along the wall, z: height."""
    j = np.floor(z / row)
    a = np.abs((z / row) % 1.0 - 0.5) * row
    b = np.abs(((u + 0.5 * ln * (j % 2)) / ln) % 1.0 - 0.5) * ln
    e = np.minimum(row / 2 - a, ln / 2 - b)
    return d + dep * np.clip(1 - e / 0.14, 0, 1)


def town_wall(H, R, h, spans, seed):
    """Curved, battlemented wall; spans: (start, end) in degrees, ending in ragged breaks."""
    th = 0.95
    nz = Noise3(1.2, seed)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        q, t = np.hypot(X, Y), np.degrees(np.arctan2(Y, X))
        z, u = Z - H, np.radians(t) * R
        n = nz(X, Y, Z)
        i = np.floor(u / 2.6)
        tm = np.degrees((i + 0.275) * 2.6 / R)  # middle of the merlon in this bay
        merlon = (u / 2.6) % 1.0 < 0.55
        k = math.pi / 180 * R
        gap = np.full(X.shape, 99.0)
        keep = np.zeros(X.shape, bool)
        cap = np.zeros(X.shape)
        for a, b, ra, rb in spans:
            e = np.maximum(a - t, t - b) * k
            gap = np.minimum(gap, e)
            # whole merlons only, and none on the broken steps
            keep |= ((tm - a) * k > (5.2 if ra else 0.8)) & ((b - tm) * k > (5.2 if rb else 0.8))
            for lim, brk in ((t - a, ra), (b - t, rb)):  # stepped collapse toward a broken end
                if brk:
                    step = np.floor(np.clip(lim * k, 0, 99) / 1.1)
                    cap = np.maximum(cap, np.where(e < 0.5, np.clip(3.15 - step * 0.8, 0, 9), 0))
        top = np.where(merlon & keep, h, h - 1.15 - cap) + 0.08 * n
        d = np.maximum(np.abs(q - R) - th - 0.35 * np.clip(1 - z / 1.2, 0, 1), gap)
        d = masonry(d, u, z)
        return np.maximum(d, z - top) * 0.9

    return [("add", Func(fn, (-R - 2, -R - 2, H - 0.5), (R + 2, 2, H + h + 0.4)), 0.0)]


def tower(c, r, h, H, seed):
    """Round wall tower with arrow slits and a corbelled, battlemented top, cracked by the hand on it."""
    C = np.array([c[0], c[1], H])

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = X - C[0], Y - C[1], Z - C[2]
        q, t = np.hypot(x, y), np.arctan2(y, x)
        rad = r + 0.5 * np.clip(1 - z / 1.6, 0, 1) + 0.6 * np.clip((z - h + 2.6) / 0.7, 0, 1)
        d = masonry(q - rad, t * r, z)
        cren = np.where((t / (2 * math.pi) * 8) % 1.0 < 0.56, h, h - 1.2)
        d = np.maximum(d, z - cren)
        well = np.maximum(q - (r - 0.75), h - 1.9 - z)
        return np.maximum(d, -well) * 0.9

    ops = [("add", Func(fn, C - (r + 1.6, r + 1.6, 0.5), C + (r + 1.6, r + 1.6, h + 0.4)), 0.0)]
    for t, z in ((-100, 4.2), (-20, 6.0), (-160, 7.0), (80, 5.0)):
        t = math.radians(t)
        d = np.array([math.cos(t), math.sin(t), 0])
        ops.append(("sub", Box(C + d * r + (0, 0, z), (0.4, 0.27, 0.85), 0.05, rot_matrix(0, 0, math.degrees(t))), 0.0))
    return ops


def rubble(c, rad, h, H, n, rng):
    """Heap of blocks, planks and tiles."""
    c = np.array([c[0], c[1], H])
    ops = [("add", Displace(Ellipsoid(c, (rad, rad * 0.85, h)), lambda X, Y, Z, z=Noise3(0.9, n): 0.3 * z(X, Y, Z), 0.35), 0.2)]
    for i in range(n):
        t, q = rng.uniform(0, 2 * math.pi), rad * rng.uniform(0.15, 1.05)
        p = c + (q * math.cos(t), 0.85 * q * math.sin(t), h * math.sqrt(max(1 - (q / rad) ** 2, 0)) * 0.9 + 0.15)
        R = rot_matrix(*rng.uniform(-40, 40, 2), rng.uniform(0, 180))
        if i % 4 == 0:  # beam
            ops.append(("add", Box(p, (rng.uniform(1.2, 1.9), 0.38, 0.38), 0.06, R), 0.05))
        else:
            ops.append(("add", Box(p, rng.uniform(0.45, 0.85, 3), 0.1, R), 0.05))
    return ops


TOWER, TOWER_R, TOWER_H = (14.2, -13.2), 2.5, 11.4


def build(seed=697):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    h = config.vox(config.fdm_pick(0.172, 0.178))
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 40.0), h)

    # spine from the tail tip to the skull
    sw = Sweep([V(-17.6, -4.2, 4.6), V(-19.4, 1.4, 3.0), V(-18.4, 8.0, 2.6), V(-13.6, 14.2, 3.2), V(-6.6, 16.0, 5.4), V(-1.4, 11.8, 9.2),
                V(0, 6.2, 13.4), V(0, 1.6, 18.0), V(0, -3.4, 22.2), V(0, -8.0, 24.8), V(0, -11.0, 26.0)],
               [0.75, 1.25, 1.9, 2.7, 3.7, 5.0, 6.6, 7.0, 6.0, 4.1, 3.3],
               [(0, 0, 1)] * 5 + [(0, 0.5, 0.9), (0, 0.8, 0.7), (0, 0.8, 0.7), (0, 0.6, 0.8), (0, 0.3, 0.95), (0, 0.2, 1)])
    ops, hard = [], []
    for q in tube_chunks(sw.P, list(sw.r), 12, exact=True):
        ops.append(("add", q, 0.8))
    ops += [("add", Ellipsoid(V(0, -2.6, 19.4), (7.0, 4.9, 5.2), rot_matrix(20, 0, 0)), 1.6),  # chest
            ("add", Ellipsoid(V(0, 1.0, 13.6), (6.3, 6.2, 5.4)), 1.6)]  # belly
    for sg in (-1, 1):  # neck cords and shoulders
        ops.append(("add", Cone(V(sg * 4.6, -3.6, 22.4), V(sg * 1.9, -9.6, 25.4), 2.4, 1.7), 1.2))
        ops.append(("add", Ellipsoid(V(sg * 6.6, -3.6, 20.4), (3.2, 3.4, 3.8)), 1.3))

    G = 2.7  # the right foot stands on a crushed house
    for J, r, bulk, yaw, g in (
        ([V(4.4, 5.6, 12.6), V(7.4, 1.8, 8.8), V(7.0, 6.0, 4.4), V(7.2, 4.0, 1.7)], [4.2, 3.0, 2.0, 2.1],
         [(V(5.6, 4.0, 11.0), (3.4, 4.2, 5.2), (0.45, -0.6, -0.65)), (V(7.2, 4.6, 6.6), (1.9, 2.3, 3.0), (0, 0.6, -0.7))], 14, 0.0),
        ([V(-4.4, 4.0, 12.8), V(-7.6, -3.2, 10.6), V(-7.2, -2.4, 6.0), V(-7.4, -5.6, G + 1.7)], [4.2, 3.0, 2.0, 2.1],
         [(V(-5.6, 0.8, 11.8), (3.4, 4.0, 5.4), (-0.45, -0.9, -0.3)), (V(-7.4, -2.2, 8.2), (1.9, 2.4, 3.0), (0, 0.3, -0.9))], -12, G),
    ):
        ops += limb(J, r, bulk)
        a, b = foot(J[-1], yaw, H + g)
        ops += a
        hard += b
        hard += horn(J[1] + (0, -1.8, 0.4), _n((0, -0.9, 0.45)), 2.6, 1.0, config.fdm_pick(0.36, 0.54), (0, 0, 0.2))  # knee spike

    # left arm: hand closed over the tower's battlements
    T = V(TOWER[0], TOWER[1], TOWER_H)
    pal = T + (-0.6, 1.6, 1.5)
    ops += limb([V(7.0, -3.6, 20.2), V(12.4, -3.2, 16.6), V(13.6, -9.0, 14.6), pal], [2.9, 2.1, 1.55, 1.6],
                [(V(9.6, -3.4, 18.8), (2.2, 2.5, 3.4), (0.8, 0, -0.5)), (V(13.0, -5.8, 16.0), (1.9, 2.0, 2.9), (0.2, -0.9, -0.3))])
    ops.append(("add", Ellipsoid(pal, (2.4, 2.1, 1.35), rot_matrix(12, 0, 0)), 0.7))
    for ang in (-150, -105, -58, -12):
        a = math.radians(ang)
        o = np.array([math.cos(a), math.sin(a), 0])
        k = pal * 0.55 + T * 0.45
        k[2] = T[2]
        x, y = digit([pal + o * 0.9, k + o * 2.6 + (0, 0, 1.5), T + o * 3.9 + (0, 0, -0.5), T + o * 3.85 + (0, 0, -1.9)],
                     [1.0, 0.98, 0.88, 0.8], 2.3, -o * 0.8)
        ops += x
        hard += y
    # right arm: raised, claws spread
    pal = V(-13.2, -10.8, 20.4)
    ops += limb([V(-7.0, -3.6, 20.2), V(-12.8, -3.8, 17.4), V(-13.4, -8.6, 19.6), pal], [2.9, 2.1, 1.55, 1.6],
                [(V(-9.8, -3.6, 19.0), (2.2, 2.5, 3.4), (-0.8, 0, -0.4)), (V(-13.2, -6.2, 18.4), (1.9, 2.0, 2.9), (-0.2, -0.9, 0.35))])
    ops.append(("add", Ellipsoid(pal, (2.2, 1.7, 1.5)), 0.7))
    for ang, up in ((-42, 0.9), (-10, 1.7), (24, 1.5)):
        a = math.radians(ang)
        d = np.array([math.sin(a), -math.cos(a), 0])
        x, y = digit([pal + d * 0.9, pal + d * 2.8 + (0, 0, up), pal + d * 4.3 + (0, 0, up - 0.5)], [1.0, 0.95, 0.8], 2.7, (0, 0.3, -1.0))
        ops += x
        hard += y
    x, y = digit([pal + (0.8, 0, -0.6), pal + (2.3, -1.2, -1.3), pal + (2.8, -2.7, -1.8)], [0.95, 0.88, 0.76], 2.2, (0, 0.2, -1))
    ops += x
    hard += y
    for sg, e in ((1, V(12.4, -2.6, 16.6)), (-1, V(-12.8, -3.2, 17.4))):  # elbow spikes
        hard += horn(e, _n((sg * 0.5, 0.9, -0.1)), 3.9, 1.15, config.fdm_pick(0.36, 0.54), (0, 0, 0.25))

    R = rot_matrix(0, 0, 14)  # head turned a little to its right
    u, v, w = frame(R.T @ _n((0, -1.0, -0.06)))
    L = Local(V(0, -11.6, 26.4), np.column_stack([u, v, w]), 1.12)
    a, b = head(L)
    ops += a
    f.apply_ops(ops)
    skin(f, seed, H, sw, [(L.p((0, 0, 3.0)), 7.0)])
    hard += b
    hard += carapace(H, seed)
    tip = config.fdm_pick(0.36, 0.54)
    for s in np.linspace(1.6, sw.L * 0.50, 13):  # tail spikes, in pairs
        p, t, d, sd, r = sw.at(s)
        for sg in (-1, 1):
            o = _n(d + sd * sg * 0.55)
            hard += horn(p + o * (r - 0.35), _n(o - t * 0.45), 1.3 + 0.42 * r, 0.42 + 0.14 * r, tip, (0, 0, 0))
    p, t, d, sd, r = sw.at(0.0)
    for o in (-t, _n(-t + sd * 0.9), _n(-t - sd * 0.9)):  # end of the tail
        hard += horn(p, _n(o), 3.0, 0.75, tip, (0, 0, 0.1))
    f.apply_ops(hard)

    town = town_wall(H, 21.4, 5.2, ((-172, -112, False, True), (-76, -48, True, False), (-38, -14, False, True)), seed)
    town += tower(TOWER, TOWER_R, TOWER_H, H, seed)
    town += rubble((-7.6, -6.6), 5.0, G + 0.2, H, 34, rng)  # crushed under the right foot
    town += rubble((-1.6, -19.4), 4.0, 1.3, H, 20, rng)  # the breach
    town += rubble((9.6, 18.6), 2.8, 1.1, H, 12, rng)
    town += house((2.4, -13.6), 12, 3.9, 4.8, 3.0, H, tilt=(0, 9))
    town += house((-14.6, -11.8), -38, 3.9, 5.0, 3.0, H)
    town += house((17.4, -3.8), 80, 3.9, 4.9, 3.2, H)
    town += house((18.6, 3.6), 96, 3.9, 4.8, 2.8, H)
    town += house((15.4, 10.6), 128, 3.9, 5.2, 3.2, H, tilt=(-7, 0))
    town += house((-12.4, 6.0), 20, 3.7, 4.4, 2.6, H)
    town += house((2.8, 20.4), 88, 3.6, 4.6, 2.6, H, chimney=False)
    for _ in range(30):  # fallen stones in the streets
        t, q = rng.uniform(0, 2 * math.pi), rng.uniform(6, 22)
        g = rng.uniform(0.4, 0.75)
        town.append(("add", Box((q * math.cos(t), q * math.sin(t), H + 0.3), (g, 0.8 * g, 0.7 * g), 0.1,
                                rot_matrix(*rng.uniform(-20, 20, 2), rng.uniform(0, 180))), 0.08))
    g = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 14.0), h)
    g.apply_ops(town)
    nz = g.d.shape[2]
    f.d[:, :, :nz] = np.minimum(f.d[:, :, :nz], g.d)

    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.1), f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    HEAD_TOP = float(L.p((0, 3.2, 0.3))[2] - H)
    base, _ = textured_base(D, "cobblestone", seed=seed)
    parts = sorted((base + f.to_manifold()).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs cut off by the rim may be dropped
        if q.volume() > 0.5:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


def measure_height(m):
    """Crown of the skull above the base top (horns and carapace spikes excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tarrasque.py",
#  "items": [
#   {"id": "detail:tarrasque", "name": "Tarrasque", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/tarrasque.jpg", "hp": 697, "armor_class": 25, "challenge": 30.0, "stat_block": "Tarrasque (SRD 5.2)", "engraved": "HP 697",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["bludgeoning", "piercing", "slashing", "thunder"],
#     "environment": ["urban"],
#     "features": ["belly plates", "crushed houses", "forward-curving horns", "gaping jaws", "rubble", "ruined town", "scaly hide", "spiked carapace", "spiked tail", "tower", "town wall", "tusk-like teeth"],
#     "immunity": ["fire", "poison"],
#     "pose": ["striding through a walled town, jaws agape, one hand on a tower, the other raised to strike"],
#     "race": ["tarrasque"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["titanic destroyer"],
#     "weapons": ["bite", "claws", "horns", "tail"]}}
#  ]}
# ///
