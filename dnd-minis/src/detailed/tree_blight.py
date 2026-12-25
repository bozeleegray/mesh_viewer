"""Tree Blight, Huge (on the 50 mm Large base, like the Hydra and Demogorgon): a dead tree that eats. It hauls itself along
on its roots, and one of them has a victim by the ribs and is lifting the bones to the maw.

The trunk is short, thick and twisted, split by a rotten maw (`_maw`) ringed with splinters for teeth, under two unequal
hollows. Of its six roots, five carry it, arched and gripping, and the sixth is the grasping root, coiled round a
skeleton. Two boughs claw forward; the crown is bare, broken and hooked (`_dead`), with the skulls and
bones of older meals tangled in it.

Bark (`_bark`): ridges and furrows stretched along every limb, laid out in coordinates carried along its axis, so they twist
with it. Base (earth): the ground heaved up round the roots, bones, a dropped sword and a dead sapling.

No SRD stat block, so the base is engraved with the name only. Size, the six grasping roots, the gnashing maw and the
remains in the branches are from https://www.aidedd.org/monster/tree-blight. The sculpt is an original design.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, frame, rot_matrix
from detailed.canine import _n
from detailed.galeb_duhr import Facet
from detailed.parts import bone_ops, sword_ops
from detailed.treant import _fill_voids
from detailed.undead import Tube, pelvis_ops, ribcage_ops, skull_ops, spine_ops, spline

META = {"name": "Tree Blight", "diam": 50.0, "size": "L", "height": 50.0, "color": (112, 98, 84)}
TAGS = {"category": "monster", "race": "blight", "creature_type": "plant", "role": "devourer",
        "weapons": ["branches", "grasping roots", "gnashing maw"], "gear": [], "armor": "none",
        "features": ["splintered maw", "six roots", "bare hooked crown", "bones in the branches", "seized skeleton"],
        "pose": "hauling itself forward, lifting a skeleton to its maw"}
HEAD_TOP = None
UP = np.array([0.0, 0.0, 1.0])


class _Limbs:
    """Limbs of the tree: tapered tubes, with their axes kept for the bark."""

    def __init__(self, f):
        self.f, self.axes = f, []

    def add(self, pts, r0, r1, k=0.6, n=7, ease=1.0, knots=0.0, bark=True):
        Q = np.array(spline(pts, n))
        m = len(Q) - 1
        rs = [(r1 + (r0 - r1) * (1 - i / m) ** ease) * (1 + knots * math.sin(0.75 * i + 5 * pts[-1][0])) for i in range(m + 1)]
        self.f.add(Tube(Q, rs), k=k)
        if bark:
            self.axes.append((Q, rs))
        return Q


def _bark(f, axes, amp, seed, quiet=()):
    """Cut furrows along the limbs: noise stretched along the axis of the nearest limb and wrapped
    round it; softer within the spheres quiet = [(centre, radius), ...]."""
    I = np.nonzero(np.abs(f.d) < 0.9)
    P = np.stack([f.lo[k] + f.h * I[k] for k in range(3)], 1)
    best, c = np.full(len(P), 1e9), np.zeros((3, len(P)))
    wt = np.zeros(len(P))
    s0 = 0.0
    for Q, rs in axes:
        u = frame(Q[1] - Q[0])[0]
        rm = float(np.mean(rs))  # one wrap scale per limb, so the grain runs through the joints
        for i in range(len(Q) - 1):
            e = Q[i + 1] - Q[i]
            L = float(np.linalg.norm(e))
            e = e / L
            u = _n(u - e * (u @ e))  # carried along the axis, so the grain does not jump at a bend
            v = np.cross(e, u)
            near = np.nonzero(np.all(np.abs(P - (Q[i] + Q[i + 1]) / 2) < L / 2 + rs[i] * 1.6 + 1.5, 1))[0]
            w = P[near] - Q[i]
            t = np.clip(w @ e, 0, L)
            q = w - t[:, None] * e
            r = np.linalg.norm(q, axis=1)
            d = r - (rs[i] + (rs[i + 1] - rs[i]) * t / L)
            ok = d < best[near]
            j = near[ok]
            best[j] = d[ok]
            rr = np.maximum(r[ok], 1e-3)
            c[0, j], c[1, j] = (q[ok] @ u) / rr * rm, (q[ok] @ v) / rr * rm
            c[2, j] = s0 + t[ok]
            wt[j] = min(1.0, rs[i] / 1.5)
            s0 += L
        s0 += 7.0
    for q, r in quiet:
        wt *= 0.2 + 0.8 * np.clip((np.linalg.norm(P - q, axis=1) - r) / 1.0, 0, 1)
    n1, n2 = Noise3(1.0, seed), Noise3(0.55, seed + 1)
    tw = 0.10 * c[2]  # the grain spirals up the limbs
    x, y = c[0] * np.cos(tw) - c[1] * np.sin(tw), c[0] * np.sin(tw) + c[1] * np.cos(tw)
    a = n1(x * 0.95, y * 0.95, c[2] * 0.12)
    b = n2(x * 0.8, y * 0.8, c[2] * 0.25)
    cut = np.clip(1 - np.abs(a) / 0.3, 0, 1) * 0.95 + 0.3 * np.clip(1 - np.abs(b) / 0.2, 0, 1) - 0.25
    g = np.zeros_like(f.d)
    g[I] = amp * wt * cut * np.clip((3.0 - best) / 0.6, 0, 1)
    f.d += gaussian_filter(g, config.fdm_pick(0.16, 0.2) / f.h)  # no shreds where two limbs meet


def _dead(T, p, d, L, r, rng, depth, tips):
    """A dead branch: crooked, forking, ending in hooks. Collects the forks and tips."""
    d = _n(d)
    s = _n(np.cross(d, rng.normal(0, 1, 3)))
    end = p + d * L
    Q = T.add([p, p + d * L * 0.35 + s * 0.13 * L, p + d * L * 0.7 - s * 0.09 * L, end], r, r * 0.62, k=0.35, n=4, bark=r > 0.9)
    tips.append((end, d, r * 0.62))
    if depth == 0:
        e = _n(d + s * 0.9 - UP * 0.5)  # a hooked end
        T.add([end - d * 0.2, end + d * 0.8 + e * 0.3, end + d * 1.2 + e * 1.3], max(r * 0.62, config.fdm_pick(0.3, 0.68)), config.fdm_pick(0.34, 0.68), k=0.12, n=4, bark=False)
        return
    a = rng.uniform(0, 6.28)
    u, v, _w = frame(d)
    for i in range(2):
        o = u * math.cos(a + math.pi * i) + v * math.sin(a + math.pi * i)
        _dead(T, Q[-1 - i * 4], _n(d + o * rng.uniform(0.6, 0.95) + UP * 0.15), L * rng.uniform(0.6, 0.78), max(r * 0.62, config.fdm_pick(0.42, 0.7)), rng, depth - 1, tips)


def _maw(f, c, ax, w, t, rng):
    """A rotten split in the trunk at c, facing ax: a swollen rim, a deep hollow and splinters pointing in."""
    s = _n(np.cross(UP, ax))
    v = np.cross(ax, s)
    M = np.stack([s, v, ax], 1)
    f.add(Ellipsoid(c - ax * 0.9, (w + 1.5, t + 1.5, 1.9), M), k=1.2)
    f.sub(Displace(Ellipsoid(c + ax * 0.4, (w, t, 6.6), M), lambda X, Y, Z, n=Noise3(1.6, 77): 0.35 * n(X, Y, Z), 0.4), k=0.3)
    for i in range(15):
        a = 2 * math.pi * i / 15 + rng.uniform(-0.09, 0.09)
        rim = c + s * math.cos(a) * w * 1.02 + v * math.sin(a) * t * 1.02
        q = f.surface_point(rim - ax * 6, ax, t_max=11.0)
        q = rim if q is None else q - ax * 0.7
        inn = _n((c - rim) * np.array([1, 1, 1.0]) + ax * rng.uniform(-0.6, 1.6))
        L = rng.uniform(1.5, 2.6) * (0.6 + 0.4 * abs(math.sin(a)))
        f.add(Cone(q, q + inn * L * 0.5 + ax * 0.25, 0.75, 0.55), k=0.2)
        f.add(Cone(q + inn * L * 0.5 + ax * 0.25, q + inn * L, 0.6, config.fdm_pick(0.26, 0.55)), k=0.05)


def _coil(c, ax, r, turns, pitch, a0, n=10):
    u, v, w = frame(ax)
    m = int(turns * n)
    return [c + (u * math.cos(a0 + 2 * math.pi * i / n) + v * math.sin(a0 + 2 * math.pi * i / n)) * r + w * pitch * (i / n - turns / 2) for i in range(m + 1)]


def build(seed=1048):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.17, 0.175))
    rng = np.random.default_rng(seed)
    Z = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_b, -R_b, H - 0.8), (R_b, R_b, H + 58.0), h)
    T = _Limbs(f)
    # ---- trunk: two stems grown together and twisted, leaning toward the prey
    T.add([Z(-1.6, 5.0, 7.0), Z(-1.7, 4.2, 12.5), Z(-0.6, 2.8, 18.5), Z(0.4, 1.8, 24.0), Z(-0.8, 2.6, 30.0)], 6.0, 3.9, knots=0.04)
    T.add([Z(2.8, 6.2, 6.5), Z(3.2, 4.0, 13.0), Z(2.0, 1.4, 19.0), Z(-1.8, 2.2, 25.0), Z(-3.4, 4.4, 31.0)], 4.2, 2.6, k=1.3, knots=0.05, bark=False)
    f.add(Displace(Ellipsoid(Z(0, 5.2, 7.6), (6.8, 5.6, 3.6)), lambda X, Y, W, n=Noise3(2.5, seed): 0.5 * n(X, Y, W), 0.6), k=1.5)
    # ---- five roots carry it, arched like legs
    for a, r, zt, r0 in ((-104, 15.5, 8.8, 2.6), (-14, 15.0, 8.6, 2.6), (46, 14.0, 8.0, 2.5), (112, 13.0, 8.4, 2.5), (188, 15.0, 9.2, 2.6)):
        t = math.radians(a)
        o, s = np.array([math.cos(t), math.sin(t), 0]), np.array([-math.sin(t), math.cos(t), 0])
        c = Z(0.3, 4.6, 0)
        w = rng.uniform(-1.6, 1.6)
        Q = T.add([c + o * 2.0 + UP * 7.5, c + o * 5.6 + UP * zt + s * w * 0.4, c + o * 9.4 + UP * (zt * 0.72) + s * w, c + o * (r - 1.6) + UP * 2.4 + s * w * 0.6, c + o * r + UP * 0.9],
                  r0, 1.3, k=1.2, knots=0.06)
        for b, L in ((-0.75, 3.8), (0.0, 4.8), (0.8, 3.6)):  # split toes
            d = o * math.cos(b) + s * math.sin(b)
            e = Q[-1]
            T.add([e + UP * 0.9 - d * 0.5, e + d * L * 0.4 + UP * 0.35, e + d * L * 0.75 + s * 0.4 * math.sin(3 * b + a) - UP * 0.5, e + d * L - UP * 1.2], 1.15, config.fdm_pick(0.5, 0.7), k=0.4, n=4)
        for j in (6, 12, 17):  # rootlets
            q = Q[j]
            d = _n(-UP + s * rng.uniform(-0.7, 0.7) + o * rng.uniform(-0.3, 0.3))
            L = min(rng.uniform(2.0, 3.6), q[2] - H - 0.5)
            if L > 1.0:
                T.add([q, q + d * L * 0.5 + s * 0.3, q + d * L], 0.75, config.fdm_pick(0.38, 0.6), k=0.35, n=4, bark=False)
    # ---- the sixth, the grasping root: out over the ground, up, and three times round the victim's ribs
    vc, vR = Z(8.6, -13.4, 16.4), rot_matrix(-14, 24, -32)
    vax = _n(vR @ np.array([0, 0, 1.0]))
    coil = _coil(vc - vax * 0.6, vax, 3.5, 1.9, 2.7, 3.9)
    T.add([Z(2.6, 2.4, 7.0), Z(5.6, -2.0, 6.2), Z(7.4, -7.0, 3.2), Z(10.6, -11.6, 4.0), Z(13.6, -12.8, 8.6), (coil[0] + Z(13.4, -11.6, 11.2)) / 2 + UP * 0.4] + coil[1:], 2.3, 0.62, k=0.7, n=4, ease=0.8)
    # ---- boughs that claw forward
    R1 = T.add([Z(-1.8, 2.0, 25.0), Z(-7.6, 0.6, 27.4), Z(-13.2, -2.4, 26.6), Z(-15.4, -7.4, 22.0), Z(-13.6, -11.8, 17.4)], 2.9, 1.5, k=1.2, knots=0.08)
    L1 = T.add([Z(1.6, 1.8, 24.5), Z(7.4, 0.6, 28.4), Z(13.0, -2.2, 30.0), Z(15.2, -7.0, 33.0), Z(13.0, -11.6, 34.6)], 2.9, 1.5, k=1.2, knots=0.08)
    for Q in (R1, L1):
        e, d = Q[-1], _n(Q[-1] - Q[-5])
        u, v, _w = frame(d)
        f.add(Sphere(e, 1.8), k=0.6)
        for a, L in ((0.4, 6.0), (1.7, 6.8), (2.9, 6.2), (4.6, 4.6)):  # long hooked claws
            o = u * math.cos(a) + v * math.sin(a)
            T.add([e, e + d * 0.35 * L + o * 2.1, e + d * 0.75 * L + o * 2.3 - UP * 0.3, e + d * L + o * 0.9 - UP * 1.4], 1.05, config.fdm_pick(0.34, 0.6), k=0.45, n=5)
        for i, o, L in ((8, (0.1, 0.5, 1), 4.2), (13, (0.2, -0.6, 1), 3.6), (17, (-0.4, 0.8, -0.6), 3.0)):
            _dead(T, Q[i], np.array(o) * (np.sign(e[0]), 1, 1), L, 0.95, rng, 1 if L > 3.5 else 0, [])
    # ---- the bare crown
    tips = []
    for d, L, r, z in (((-0.35, 0.25, 1), 8.0, 2.1, 29.5), ((0.75, 0.35, 0.85), 8.0, 1.9, 28.0), ((-0.95, 0.45, 0.65), 7.6, 1.8, 28.5), ((0.15, 1.0, 0.6), 7.4, 1.8, 28.0), ((0.35, -0.55, 1), 7.0, 1.6, 28.5), ((-0.4, 0.9, 1.0), 6.4, 1.5, 29.0)):
        _dead(T, Z(-1.6 if d[0] < 0 else 0.2, 2.8, z - 1.5), d, L, r, rng, 3, tips)
    # ---- the maw, and two unequal hollows over it
    q = f.surface_point(Z(0.2, 4.0, 15.2), (0, -1, 0), t_max=16.0)
    _bark(f, T.axes, config.fdm_pick(0.85, 0.75), seed + 3)
    _maw(f, q + (0, 0.3, 0), _n((0.08, -1, 0.05)), 4.0, 5.0, rng)
    for x, z, a, b in ((-2.5, 22.6, 1.5, 1.05), (2.5, 23.2, 1.15, 0.85)):
        p = f.surface_point(Z(x, 3.0, z), (0.1 * np.sign(x), -1, 0), t_max=14.0)
        M = rot_matrix(0, np.sign(x) * 26, 0)
        f.add(Ellipsoid(p + (0, 0.5, 0), (a + 0.9, 1.3, b + 0.85), M), k=0.7)
        f.sub(Ellipsoid(p - (0, 0.6, 0), (a, 2.6, b), M), k=0.25)
    # ---- the victim: a skeleton hanging in the coil, skull thrown back
    rc, ci = ribcage_ops(vc, vR, 1.12, droop=1.0)
    V = lambda q: vc + vR @ np.asarray(q, float)  # noqa: E731
    pc = V((0.3, 0.6, -6.6))
    pv, pi = pelvis_ops(pc, vR @ rot_matrix(12, 0, 10), 1.05)
    sk, si = skull_ops(V((0.5, 0.9, 6.3)), vR @ rot_matrix(-38, 16, 14), 1.0, 32.0)
    back = _n(vR @ np.array([0, 1.0, 0]))
    ops = rc + pv + sk + spine_ops([pi["sacrum_top"], (pi["sacrum_top"] + ci["spine"][0]) / 2 + back * 0.2] + ci["spine"] + [si["base"]], back)
    for sx, el, wr in ((1, (1.6, -0.6, -4.2), (1.3, -2.4, -7.6)), (-1, (-1.8, -1.6, -3.4), (-0.8, -4.6, -5.6))):  # arms hang plumb
        S0 = ci["shoulders"][sx]
        E0, W0 = S0 + el, S0 + wr
        ops += bone_ops(S0, E0, r=0.45, knob=0.8) + bone_ops(E0, W0, r=0.45, knob=0.75)
        for j in (-1, 0, 1):
            ops.append(("add", Cone(W0, W0 + _n(W0 - E0) * 1.7 + np.array([0.5 * j, 0.2 * j, 0]), config.fdm_pick(0.36, 0.55)), 0.1))
    for sx in (1, -1):
        h0 = pi["hips"][sx]
        k0 = h0 + np.array([0.9 * sx, -1.3, -5.4]) if sx > 0 else h0 + np.array([-0.6, -0.8, -4.0])
        ops += bone_ops(h0, k0, r=0.52, knob=0.9)  # the right leg is gone below the knee
    f.apply_ops(ops)
    # ---- older meals: skulls spiked on the crown, bones caught in the forks
    big = [t for t in tips if t[2] > config.fdm_pick(0.4, 0.6)]
    used = []
    for e, d, r in sorted(big, key=lambda t: t[0][1]):  # the front ones first
        if len(used) < 4 and all(np.linalg.norm(e - g) > 7.5 for g in used) and np.hypot(e[0], e[1]) < 19.5:
            used.append(e)
            ops, _ = skull_ops(e + UP * 0.9, rot_matrix(rng.uniform(-10, 15), rng.uniform(-20, 20), rng.uniform(-40, 40)), 1.0, 14.0)
            f.apply_ops(ops)
    n = 0
    for e, d, r in big[::-1]:
        if n < 5 and all(np.linalg.norm(e - g) > 4.0 for g in used):
            o = _n(np.array([rng.normal(), rng.normal(), 0.4]))
            f.apply_ops(bone_ops(e - o * 2.6 + UP * 0.2, e + o * 2.8 + UP * 0.2, r=0.5, knob=0.85))
            used.append(e)
            n += 1
    HEAD_TOP = float(max(t[0][2] for t in tips) - H)
    # ---- base: heaved soil, clods, bones, a dropped sword, a dead sapling
    nz = Noise3(1.7, seed + 8)
    lump = lambda X, Y, W: 0.45 * nz(X, Y, W)  # noqa: E731
    for i in range(16):
        a = 2 * math.pi * i / 16 + rng.uniform(-0.1, 0.1)
        s = rng.uniform(1.4, 2.4)
        f.add(Displace(Ellipsoid(Z(0.4 + 8.2 * math.cos(a), 5.4 + 7.6 * math.sin(a), 0.1), (s * 1.2, s, s * 0.62), rot_matrix(0, 0, math.degrees(a))), lump, 0.5), k=0.6)
    for i in range(16):
        a, r, s = rng.uniform(0, 6.28), rng.uniform(12, 21), rng.uniform(0.6, 1.4)
        f.add(Facet(Z(r * math.cos(a), r * math.sin(a), 0.3 * s), (s, 0.85 * s, 0.75 * s), rot_matrix(0, 0, 40 * i), seed + 30 + i, n=12, k=0.2), k=0.15)
    ops = sword_ops(Z(-4.4, -19.8, 0.75), _n((-1.0, 0.62, 0.05)), blade_len=9.5, spin=90.0)
    s2, _ = skull_ops(Z(-12.6, -8.4, 1.5), rot_matrix(-12, 14, -20), 1.0, 0.0)
    ops += s2 + bone_ops(Z(2.6, -17.8, 0.65), Z(7.4, -19.6, 0.65), r=0.5, knob=0.9) + bone_ops(Z(17.8, 2.0, 0.65), Z(19.4, 7.0, 0.65), r=0.5, knob=0.9)
    ops += bone_ops(Z(-19.6, 1.6, 0.65), Z(-17.6, -3.6, 0.65), r=0.5, knob=0.85) + bone_ops(Z(-6.0, 19.2, 0.65), Z(-1.0, 20.0, 0.65), r=0.5, knob=0.85)
    f.apply_ops(ops)
    T2 = _Limbs(f)
    _dead(T2, Z(-13.4, 11.2, -0.4), (-0.1, 0.1, 1), 4.6, 0.95, rng, 2, [])
    X, Y, W = f.grid()
    rr = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, np.where(W < H + 2.0, np.maximum((H - 0.6) - W, rr - (R_top - 0.2)), rr - (R_b - 0.1))).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + _fill_voids(f).to_manifold()


def measure_height(m):
    """Top of the highest branch above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tree_blight.py",
#  "items": [
#   {"id": "detail:tree_blight", "name": "Tree Blight", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/tree_blight.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["forest"],
#     "features": ["bare hooked crown", "bones in the branches", "seized skeleton", "six roots", "splintered maw"],
#     "pose": ["hauling itself forward, lifting a skeleton to its maw"],
#     "race": ["blight"],
#     "role": ["devourer"],
#     "weapons": ["branches", "gnashing maw", "grasping roots"]}}
#  ]}
# ///
