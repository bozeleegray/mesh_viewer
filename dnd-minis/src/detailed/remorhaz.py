"""Remorhaz (#1155), Huge in the SRD, on the 50 mm Large base like the other Huge figures: the full-grown ice
burrower, coiled on melting ice and rearing over a frost giant's lost arms with its frill spread.

Built here (nothing is shared with the Young Remorhaz, a slimmer worm bursting out of an ice hole):
- Body: one swept tube with relief in body coordinates: back plates that rise to an overlapping rear lip, soft
  double folds on the belly, heat cracks across the plates.
- Back: a keel of backswept heat blades, one per plate, and a pointed spur at each side of every plate.
- Head: a wedge skull over a dropped jaw, two rows of teeth, sickle mandibles, two pairs of eyes under a heavy brow,
  backswept horns, and a wide ribbed frill standing out on both sides of the neck.
- Legs: a jointed, clawed pair per segment; those of the reared front part rake forward.
- Ice: tilted floes and ice spikes, rippled meltwater round the hot coils, a round shield half sunk in the melt
  and a great axe frozen in at an angle.

Statistics: name, size and hit points (HP 195) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, frame, rot_matrix, smax
from detailed.arthro import jointed_ops
from detailed.canine import _n
from detailed.purple_worm import Sweep, spike
from detailed.undead import tube_chunks
from detailed.young_dragon import catmull

META = {"name": "Remorhaz", "diam": 50.0, "size": "L", "height": 33.0, "color": (96, 142, 176)}
TAGS = {"category": "monster", "race": "remorhaz", "creature_type": "monstrosity", "role": "burrowing devourer",
        "weapons": ["bite", "mandibles"], "gear": ["giant's shield", "great axe"], "armor": "none",
        "features": ["segmented body", "many legs", "head frill", "heat blades", "mandibles", "horns"],
        "pose": "coiled on melting ice, front reared, frill spread and jaws open"}
HEAD_TOP = None


def relief(f, sw, joints, seed):
    """Displace the skin near sweep sw: overlapping back plates, belly folds and heat cracks."""
    fdm = config.FDM
    near = np.nonzero(np.abs(f.d) < 1.6)
    ax = f.axes()
    X = np.stack([ax[k][near[k]] for k in range(3)], 1)
    fine = np.linspace(0, sw.L, int(sw.L / 0.1) + 2)
    C = np.stack([np.interp(fine, sw.s, sw.P[:, k]) for k in range(3)], 1)
    _, i = cKDTree(C).query(X, workers=-1)
    s = fine[i]
    rr = np.interp(s, sw.s, sw.r)
    T, D, S = (np.stack([np.interp(s, sw.s, A[:, k]) for k in range(3)], 1) for A in (sw.T, sw.D, sw.S))
    v = X - C[i]
    s = np.clip(s + (v * T).sum(1), 0, sw.L)
    a = np.arctan2((v * S).sum(1), (v * D).sum(1))  # 0 on the spine, +-pi on the belly
    j = np.clip(np.searchsorted(joints, s, side="right") - 1, 0, len(joints) - 2)
    ln = joints[j + 1] - joints[j]
    u = np.clip((s - joints[j]) / ln, 0, 1)
    amp = np.clip(rr / 5.0, 0.4, 1.0)
    n1, n2 = Noise3(2.4, seed), Noise3(0.7, seed + 1)
    v1 = n1(*X.T)
    # the plate's rear edge runs back toward the spine, so it reads as a shallow chevron
    back = 1.0 / (1.0 + np.exp((np.abs(a) - 1.7) / 0.07))
    plate = (0.15 + 0.75 * np.clip(u / 0.8, 0, 1) ** 1.2) * np.clip((1 - u) / 0.13, 0, 1) ** 0.6
    belly = 0.42 * np.abs(np.sin(2 * math.pi * u)) ** 0.6 - 0.2
    disp = back * plate * (0.85 if fdm else 1.0) + (1 - back) * belly
    disp += 0.1 * v1 + (0.03 if fdm else 0.06) * n2(*X.T)
    if not fdm:  # branching heat cracks across the plates, and a raised border before the lip
        crack = np.exp(-((np.sin(a * 5.5 + 2.6 * v1 + j * 1.3)) / 0.16) ** 2)
        disp -= 0.16 * back * crack * np.clip(u * 4, 0, 1) * np.clip((0.74 - u) / 0.08, 0, 1)
        disp -= 0.14 * back * np.exp(-(((u - 0.77) * ln) / 0.16) ** 2)
    f.d[near] -= (amp * disp).astype(np.float32)


class Blade(Func):
    """Flat swept-back blade rising from p along `up`, leaning along `back`: a curved triangle of length L (root
    length w), thickest at the root and along its middle, with both edges bevelled."""

    def __init__(self, p, up, back, L, w, th):
        up, back = _n(up), _n(back - up * (np.asarray(back) @ up))
        side = np.cross(up, back)
        lo_t, lo_w = config.fdm_pick(0.42, 0.66), config.fdm_pick(0.6, 1.05)  # the tip leans, so its width is cut across
        bevel = config.fdm_pick(0.6, 0.2)

        def fn(X, Y, Z):
            dx, dy, dz = X - p[0], Y - p[1], Z - p[2]
            z = dx * up[0] + dy * up[1] + dz * up[2]
            y = dx * back[0] + dy * back[1] + dz * back[2]
            x = dx * side[0] + dy * side[1] + dz * side[2]
            t = np.clip(z / L, 0, 1)
            half = np.maximum(0.5 * w * (1 - t) ** 0.8, lo_w)
            e = np.abs(y - 0.75 * L * t ** 1.7) - half
            thick = np.maximum(th * (1 - 0.6 * t), lo_t)
            return smax(smax(np.abs(x) - thick, (e + bevel * np.abs(x)) * 0.75, 0.25), np.maximum(z - L, -1.5 - z), 0.2) * 0.9

        ext = L + w
        super().__init__(fn, np.asarray(p) - ext, np.asarray(p) + ext)


def frill(ops, C, a, S, U):
    """The fan of skin and spines on both sides of the neck at C. a: facing, S: side, U: crown."""
    th = config.fdm_pick(0.48, 0.62)
    ribs = np.radians([-34.0, -8.0, 18.0, 44.0, 70.0])
    lens = np.array([8.8, 11.2, 12.8, 12.6, 10.6])
    back = lambda q: 0.16 * q + 0.030 * q * q  # noqa: E731  sweep of the skin toward the tail

    for sg in (-1, 1):
        def skin(X, Y, Z, sg=sg):
            dx, dy, dz = X - C[0], Y - C[1], Z - C[2]
            t = dx * a[0] + dy * a[1] + dz * a[2]
            x = sg * (dx * S[0] + dy * S[1] + dz * S[2])
            y = dx * U[0] + dy * U[1] + dz * U[2]
            q, ph = np.sqrt(x * x + y * y), np.arctan2(y, x)
            slope = np.sqrt(1 + (0.16 + 0.06 * q) ** 2)
            pos = np.interp(ph, ribs, np.arange(5))
            sag = np.sin(math.pi * (pos % 1.0))  # 0 on a rib, 1 between two
            edge = np.interp(ph, ribs, lens) - 0.9 - 1.25 * sag  # scalloped rim
            fold = 0.55 * sag * np.clip(q / 9, 0, 1)
            sheet = np.abs(t + back(q) + fold) / slope - th
            ang = np.maximum(ribs[0] - ph, ph - ribs[-1]) * np.maximum(q, 0.5)
            return smax(smax(sheet, (q - edge) * 0.8, 0.25), ang, 0.25) * 0.9

        ops.append(("add", Func(skin, C - 15.5, C + 15.5), 0.5))
        for ph, ln in zip(ribs, lens):
            e = S * sg * math.cos(ph) + U * math.sin(ph)
            qs = np.linspace(2.0, ln + 0.9, 9)
            pts = [C + e * q - a * back(q) for q in qs]
            rs = np.interp(qs, (2, ln + 0.9), (1.15, config.fdm_pick(0.42, 0.6)))
            for c in tube_chunks(pts, list(rs), 8, exact=True):
                ops.append(("add", c, 0.3))


def head(ops, C, a, up):
    """Skull, jaws, teeth, eyes, horns and mandibles. C: skull centre, a: facing, up: crown."""
    U = _n(up - a * (up @ a))
    S = np.cross(U, -a)
    R = np.column_stack([S, a, U])
    Q = lambda x, y, z: C + S * x + a * y + U * z  # noqa: E731
    add = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    sub = lambda p, k: ops.append(("sub", p, k))  # noqa: E731
    fine = config.fdm_pick(0.32, 0.55)
    add(Ellipsoid(Q(0, 0, 0.6), (5.3, 5.6, 4.6), R), 0.9)
    add(Ellipsoid(Q(0, 4.6, 1.9), (4.3, 5.4, 2.5), R @ rot_matrix(-6, 0, 0)), 1.0)  # upper jaw
    J = R @ rot_matrix(-30, 0, 0)  # dropped lower jaw
    K = lambda x, y, z: Q(0, 0.6, -2.4) + J @ np.array([x, y, z], float)  # noqa: E731
    add(Ellipsoid(K(0, 4.0, -0.5), (3.9, 5.6, 1.7), J), 0.8)
    # mouth: the wedge between the jaws, running back into a throat
    M = R @ rot_matrix(-15, 0, 0)
    sub(Ellipsoid(Q(0, 6.6, -2.2), (3.0, 6.6, 2.3), M), 0.4)
    sub(Ellipsoid(Q(0, 2.2, -1.2), (2.0, 3.4, 1.6), M), 0.4)
    # tongue
    for c in tube_chunks(catmull([K(0, 0.6, 0.6), K(0, 3.6, 1.2), K(0.2, 6.6, 1.3), K(0.6, 8.6, 2.5)], 6),
                         list(np.linspace(1.35, config.fdm_pick(0.5, 0.65), 19)), 10, exact=True):
        add(c, 0.3)
    # teeth: long at the front, shorter toward the gape
    for t in np.radians(config.fdm_pick((-96, -72, -50, -30, -10, 10, 30, 50, 72, 96), (-90, -58, -30, 0, 30, 58, 90))):
        ln = 2.6 * (0.55 + 0.45 * math.cos(t))
        b = Q(3.45 * math.sin(t), 4.9 + 4.2 * math.cos(t), 0.75 - 0.45 * math.cos(t))
        for c in spike(b, -U + a * 0.15 * math.cos(t), ln + 0.7, config.fdm_pick(0.6, 0.75), fine, bend=-a * 0.15):
            add(c, 0.15)
        t2 = t * 0.93 + 0.12
        b = K(3.15 * math.sin(t2), 4.2 + 4.5 * math.cos(t2), 0.2)
        for c in spike(b, J @ np.array([0, 0.1, 1.0]), ln * 0.85 + 0.6, config.fdm_pick(0.55, 0.72), fine, bend=-a * 0.12):
            add(c, 0.15)
    # snout: nose boss and nostril slits
    add(Ellipsoid(Q(0, 8.6, 2.9), (1.7, 1.3, 0.8), R @ rot_matrix(-20, 0, 0)), 0.9)
    for sg in (-1, 1):
        sub(Ellipsoid(Q(sg * 1.75, 8.5, 3.55), (0.3, 1.0, 0.45), R @ rot_matrix(0, 0, sg * 32)), 0.12)
        # brow: a ridge from the nose to a horn swept back over the frill
        add(Cone(Q(sg * 1.5, 6.2, 3.9), Q(sg * 3.7, 1.8, 4.5), 0.8, 1.35), 0.5)
        W = catmull([Q(sg * 3.3, 1.2, 4.3), Q(sg * 4.6, -2.2, 7.0), Q(sg * 5.4, -6.2, 8.6), Q(sg * 5.2, -10.0, 8.4)], 6)
        r = np.linspace(1.4, config.fdm_pick(0.42, 0.6), len(W)) + 0.1 * np.sin(np.arange(len(W)) * 2.1)
        for c in tube_chunks(W, list(r), 10, exact=True):
            add(c, 0.35)
        # two eyes a side, bulging out below the brow
        for (x, y, z), re in (((3.6, 3.2, 2.5), 1.25), ((4.6, 0.7, 1.8), 1.0)):
            c, g = Q(sg * x, y, z), _n(S * sg * 0.85 + a * 0.55)
            add(Sphere(c + U * 0.15 - g * 0.1, re * 1.3), 0.4)  # heavy lid, opened below and in front
            sub(Ellipsoid(c + g * re * 0.85 - U * re * 0.62, (re * 1.15, re * 1.15, re * 1.05), R), 0.15)
            add(Sphere(c, re), 0.0)
            sub(Ellipsoid(c + g * re * 1.02 - U * re * 0.1, (0.26, 0.26, re * 0.55), R), 0.08)  # slit pupil
        # cheek and sickle mandible, toothed inside
        add(Ellipsoid(Q(sg * 4.2, 1.4, -1.6), (1.9, 2.9, 2.2), R), 0.7)
        M_ = catmull([Q(sg * 4.6, 2.0, -2.2), Q(sg * 7.6, 5.0, -3.0), Q(sg * 7.4, 9.2, -3.6), Q(sg * 3.6, 12.6, -3.8)], 8)
        for c in tube_chunks(M_, list(np.interp(np.linspace(0, 1, len(M_)), (0, 0.35, 1), (1.7, 1.35, config.fdm_pick(0.4, 0.58)))),
                             8, exact=True):
            add(c, 0.4)
        for t in (0.45, 0.6, 0.75):
            p = M_[int(t * (len(M_) - 1))]
            for c in spike(p, -S * sg - a * 0.2, 2.5 - 1.2 * t, 0.75, fine):
                add(c, 0.2)
    # crest knobs down the crown
    for y, z in ((1.6, 4.9), (-0.8, 5.1)):
        for c in spike(Q(0, y, z - 0.3), U - a * 0.7, 2.2, 0.9, fine):
            add(c, 0.35)
    return S, U


def armour(ops, sw, joints):
    """Keel blades and side spurs, one set per back plate."""
    for n, (j0, j1) in enumerate(zip(joints[1:-2], joints[2:-1])):
        s = j0 + 0.55 * (j1 - j0)
        if s < 7.0 or s > sw.L - 1.5:
            continue
        p, t, d, sd, r = sw.at(s)
        if r < 3.4 and n % 2:  # toward the tail the plates are short: every other one is armed
            continue
        k = r / 5.0
        ops.append(("add", Blade(p + d * (r + 0.1), d + t * 0.25, t, 4.4 * k + 0.9, 3.4 * k + 0.6, 0.8), 0.35))
        for sg in (-1, 1):
            e = d * math.cos(1.3) + sd * sg * math.sin(1.3)
            for c in spike(p + e * (r - 0.2) + t * 0.5, e * 0.8 + t * 0.7, 2.6 * k + 1.0, 1.1 * k + 0.25,
                           config.fdm_pick(0.35, 0.55), bend=t * 0.25):
                ops.append(("add", c, 0.4))


def legs(ops, sw, joints, H):
    """A jointed pair per segment: planted where the ice is in reach, raking forward on the reared part."""
    for j in range(2, len(joints) - 2):
        s = 0.5 * (joints[j] + joints[j + 1])
        if s > sw.L - 1.5 or s < 9.5:
            continue
        p, t, d, sd, r = sw.at(s)
        g = p[2] - H
        k = float(np.clip(r / 4.8, 0.6, 1.0))
        for sg in (-1, 1):
            e = sd * sg
            root = p + e * r * 0.78 - d * r * 0.5
            if g < 8.0:
                out = _n((e[0], e[1], 0.0))
                fw = -np.array([t[0], t[1], 0.0])
                sw_ = 1.0 * math.sin(j * 1.9 + 1.5 * sg)
                foot = np.array([p[0], p[1], 0]) + out * (r + 3.2 * k) + fw * sw_
                foot[2] = H + 0.4
                q = np.hypot(foot[0], foot[1])
                if q > 22.0:
                    foot[:2] *= 22.0 / q
                knee = root + out * 2.4 * k + np.array([0, 0, 1.2 * k]) + fw * sw_ * 0.4
                pts = [root, knee, (knee + foot) / 2 + out * 0.8 * k, foot]
            else:
                w = -t * 0.35 - d * 0.9
                x = root + _n(e * 1.0 - d * 0.35) * 3.2
                y = x + _n(w + e * 0.3 + np.array([0, 0, 0.35])) * 3.4
                z = y + _n(w - e * 0.35 - np.array([0, 0, 0.75])) * 3.6
                pts = [root, x, y, z]
            tip = _n(pts[3] - pts[2])
            if g >= 8.0:
                for c in spike(pts[3] - tip * 0.3, tip, 2.0, 0.55, config.fdm_pick(0.32, 0.5), bend=-t * 0.1 - d * 0.1):
                    ops.append(("add", c, 0.12))
            else:
                for q in (-0.55, 0.0, 0.55):  # three toes gripping the ice
                    e2 = _n(out + fw * q * 1.3)
                    ops.append(("add", Cone(pts[3] + np.array([0, 0, 0.45]), pts[3] + e2 * 1.35 * k + np.array([0, 0, 0.3]),
                                            0.52, config.fdm_pick(0.36, 0.5)), 0.12))
            jointed_ops(ops, pts, [(1.35 * k, 1.4 * k, 1.1 * k, 0.5), (1.0 * k, 1.1 * k, 0.8 * k, 0.4),
                                   (0.8 * k, 0.72 * k, 0.45, 0.3)], up=d, k_base=0.4, k_rest=0.08)


def ice_spike(ops, c, d, ln, r):
    """Six-sided tapering ice spike."""
    u, v, w = frame(_n(d))
    c = np.asarray(c, float)

    def fn(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        x, y, z = (dx * q[0] + dy * q[1] + dz * q[2] for q in (u, v, w))
        m = np.max([np.abs(x * math.cos(t) + y * math.sin(t)) for t in (0.2, 1.25, 2.3)], 0)
        rad = np.maximum(r * (1 - np.clip(z / ln, 0, 1)), config.fdm_pick(0.35, 0.55))
        return np.maximum(m - rad, np.maximum(z - ln, -1.0 - z)) * 0.85

    ops.append(("add", Func(fn, c - ln - r, c + ln + r), 0.12))


def ice_field(ops, sw, H, rng):
    """Meltwater round the coils, floes, spikes and the giant's shield and axe."""
    nz = Noise3(2.0, 41)
    add = lambda p, k=0.1: ops.append(("add", p, k))  # noqa: E731
    sub = lambda p, k=0.1: ops.append(("sub", p, k))  # noqa: E731
    low = sw.P[sw.P[:, 2] < H + 7.5][:, :2]
    tree = cKDTree(low[::2])

    def melt(X, Y, Z):  # shallow sheet of meltwater, its ripples running parallel to the coils
        Xb, Yb = np.broadcast_arrays(X[:, :, 0], Y[:, :, 0])
        q = tree.query(np.stack([Xb.ravel(), Yb.ravel()], 1))[0].reshape(Xb.shape)
        q = q + 0.9 * nz(Xb, Yb, np.zeros_like(Xb))
        top = 0.62 + 0.17 * np.cos(2 * math.pi * q / 1.7) * np.clip((9.5 - q) / 4, 0, 1)
        rim = np.maximum(q - 8.4, np.hypot(Xb, Yb) - 22.6)
        return smax(Z - (H + top)[:, :, None], rim[:, :, None] * 0.6, 0.35)

    add(Func(melt, (-23.4, -23.4, H - 0.6), (23.4, 23.4, H + 1.2)), 0.0)
    # tilted floes: broken plates of ice on the far right and behind
    for x, y, ex, ey, yaw, tx, ty in ((-15.5, 8.5, 4.6, 3.2, 25, 8, -20), (-12.0, 15.2, 4.0, 3.0, -30, 22, 6),
                                      (-18.6, 1.6, 2.6, 3.4, 10, -6, -26), (-6.6, 18.6, 3.4, 2.2, 12, 26, -4),
                                      (15.8, 16.0, 2.6, 2.0, 40, 16, 14), (-15.4, -11.8, 3.0, 2.2, 50, 10, -14)):
        F = rot_matrix(0, 0, yaw) @ rot_matrix(tx, ty, 0)
        c = np.array([x, y, H + 1.1])
        add(Displace(Box(c, (ex, ey, 0.95), 0.12, F), lambda X, Y, Z: 0.16 * nz(1.7 * X, 1.7 * Y, 1.7 * Z), 0.2))
        for g in (-0.35, 0.3):  # fracture lines
            sub(Cone(c + F @ np.array([ex * g, -ey, 0.95]), c + F @ np.array([ex * (g + 0.35), ey, 0.95]), 0.2), 0.08)
    for x, y, d, ln, r in ((-13.4, 11.4, (-0.25, 0.1, 1), 10.5, 1.9), (-16.0, 12.0, (-0.5, 0.2, 1), 7.0, 1.5),
                           (-10.6, 12.8, (0.1, 0.35, 1), 7.6, 1.5), (-15.4, 6.4, (-0.45, -0.35, 1), 5.4, 1.3),
                           (-12.6, 14.6, (-0.1, 0.5, 1), 5.0, 1.2)):
        ice_spike(ops, (x, y, H + 0.2), d, ln, r)
    # round shield, tipped and half sunk in the melt
    A = rot_matrix(0, 0, -20) @ rot_matrix(24, -10, 0)
    c = np.array([-7.6, -8.4, H + 1.7])
    Rs = 4.9

    def shield(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        x, y, z = (dx * A[0, i] + dy * A[1, i] + dz * A[2, i] for i in range(3))
        q = np.sqrt(x * x + y * y)
        dome = 0.9 * (1 - (q / Rs) ** 2)
        plank = 0.16 * np.exp(-((np.abs((x + 0.8) % 1.6 - 0.8)) / 0.13) ** 2) * (q < Rs - 0.9)
        return smax(np.abs(z - dome) - 0.62 + plank, q - Rs, 0.2) * 0.9

    add(Func(shield, c - 6.0, c + 6.0), 0.1)
    ring = [c + A @ np.array([(Rs - 0.35) * math.cos(t), (Rs - 0.35) * math.sin(t), 0.25]) for t in np.linspace(0, 2 * math.pi, 41)]
    for q in tube_chunks(ring, [0.72] * 41, 10, exact=True):
        add(q, 0.1)
    add(Sphere(c + A @ np.array([0, 0, 0.9]), 1.45), 0.2)
    for t in np.arange(8) * math.pi / 4:
        add(Sphere(c + A @ np.array([(Rs - 0.35) * math.cos(t), (Rs - 0.35) * math.sin(t), 0.85]), 0.42), 0.08)
    sub(Cone(c + A @ np.array([2.2, 3.4, 1.4]), c + A @ np.array([5.0, 0.4, 0.8]), 0.5), 0.1)  # bite scar
    # great axe standing in the ice, its lower bit buried
    d = _n((-0.42, 0.10, 0.90))
    b = np.array([-14.2, -4.0, H + 0.2])
    n = _n(np.cross(d, (0.15, 1.0, 0.0)))
    m = np.cross(n, d)
    tip = b + d * 12.6
    add(Cone(b, tip, config.r_haft(0.62)), 0.1)
    add(Cone(b + d * 7.6, b + d * 11.8, 0.8), 0.12)  # leather grip with a spiral lashing
    q = np.linspace(0, 1, 61)
    lash = [b + d * (7.8 + 3.8 * t) + (m * math.cos(10 * math.pi * t) + n * math.sin(10 * math.pi * t)) * 0.68 for t in q]
    for c2 in tube_chunks(lash, [0.3] * 61, 12, exact=True):
        add(c2, 0.08)
    add(Ellipsoid(tip, (1.0, 1.0, 0.7), np.column_stack([m, n, d])), 0.15)
    hc = b + d * 2.7

    def axe(X, Y, Z):
        dx, dy, dz = X - hc[0], Y - hc[1], Z - hc[2]
        x, y, z = (dx * q[0] + dy * q[1] + dz * q[2] for q in (m, n, d))
        q = np.abs(x)
        half = 1.05 + 0.10 * q ** 2.0
        th = np.interp(q, (0, 1.2, 4.6), (1.05, 0.75, config.fdm_pick(0.34, 0.55)))
        edge = np.sqrt(x * x + 0.35 * z * z) - 4.5
        return smax(smax(np.abs(y) - th, np.abs(z) - half, 0.15), edge, 0.15) * 0.8

    add(Func(axe, hc - 6.0, hc + 6.0), 0.1)
    add(Displace(Ellipsoid(b, (3.4, 3.0, 1.6)), lambda X, Y, Z: 0.35 * nz(2 * X, 2 * Y, 2 * Z), 0.4), 0.3)
    for _ in range(34):  # ice chips
        t, q = rng.uniform(0, 2 * math.pi), rng.uniform(9, 21.8)
        x, y, g = q * math.cos(t), q * math.sin(t), rng.uniform(0.55, 1.1)
        if tree.query((x, y))[0] < 6.0 or math.hypot(x + 7.6, y + 8.4) < 6.0:
            continue
        add(Box((x, y, H + 0.5 * g), (g, 0.8 * g, 0.7 * g), 0.1, rot_matrix(*rng.uniform(0, 90, 3))), 0.08)


def build(seed=1155):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    h = config.vox(config.fdm_pick(0.165, 0.17))
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    aim = _n((-0.16, -0.95, -0.24))
    hc = V(-1.6, -5.4, 26.0)
    sw = Sweep([hc - aim * 1.0, hc - aim * 5.0, V(0.6, 4.6, 24.6), V(1.6, 8.0, 18.8), V(1.6, 8.8, 12.0), V(3.6, 11.0, 6.6),
                V(9.2, 11.8, 5.1), V(14.0, 7.2, 4.8), V(15.4, 0.4, 4.5), V(13.2, -6.6, 4.0), V(8.0, -12.0, 3.4),
                V(1.4, -15.6, 2.7), V(-4.6, -17.4, 2.1)],
               [4.3, 4.4, 4.8, 5.1, 5.1, 5.0, 4.8, 4.6, 4.3, 3.8, 3.2, 2.4, 1.5],
               [(0, 0, 1), (0, 0.2, 1), (0, 0.8, 1), (0, 1, 0.3), (0, 1, 0.3), (0, 0.8, 0.8), (0, 0.1, 1)] + [(0, 0, 1)] * 6)
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 41.0), h)
    f.apply_ops([("add", tb, 0.2) for tb in tube_chunks(sw.P, list(sw.r), 12, exact=True)])
    joints = sw.rings(0.85)
    relief(f, sw, joints, seed)
    ops = []
    armour(ops, sw, joints)
    legs(ops, sw, joints, H)
    p, t, d, sd, r = sw.at(sw.L)  # forked tail
    for sg in (-1, 1):
        for c in spike(p + sd * sg * 0.5, t + sd * sg * 0.45 + d * 0.3, 4.4, 1.05, config.fdm_pick(0.38, 0.55), bend=d * 0.25):
            ops.append(("add", c, 0.4))
    S, U = head(ops, hc, aim, sw.D[0])
    frill(ops, hc - aim * 4.6, aim, S, U)
    ice_field(ops, sw, H, rng)
    f.apply_ops(ops)
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2), f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    top = f.surface_point(hc, (0, 0, 1), t_max=9.0)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m = f.to_manifold()
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = sorted((base + m).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs cut off by the rim may be dropped
        if q.volume() > 0.5:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


def measure_height(m):
    """Crown of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/remorhaz.py",
#  "items": [
#   {"id": "detail:remorhaz", "name": "Remorhaz", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/remorhaz.jpg", "hp": 195, "armor_class": 17, "challenge": 11.0, "stat_block": "Remorhaz (SRD 5.1)", "engraved": "HP 195",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["fire", "piercing"],
#     "environment": ["arctic", "mountain"],
#     "features": ["head frill", "heat blades", "horns", "mandibles", "many legs", "segmented body"],
#     "gear": ["giant's shield", "great axe"],
#     "immunity": ["cold", "fire"],
#     "pose": ["coiled on melting ice, front reared, frill spread and jaws open"],
#     "race": ["remorhaz"],
#     "role": ["burrowing devourer"],
#     "weapons": ["bite", "mandibles"]}}
#  ]}
# ///
