"""Giant Centipede, Medium, 25 mm base: the front of its body reared like a cobra's, venom claws spread, over the
skull of an earlier meal.

Detail pass:
- Pose: the body curls in from the front left, round the back, and rears in the middle with its raised legs fanned
  out to both sides. Head, venom claws and legs used to run together.
- Body: built in the frame of its own spine (`_trunk`), with overlapping back plates that have raised hind lips,
  rounded corners and paired furrows, over a softer flank and belly plates.
- Legs: one pair to a segment, arched and jointed, walking in a wave; the last pair trails long and spined.
- Head: a broad shield, eye clusters, long ringed antennae, and two heavy sickle-shaped venom claws.
- Base: a rotten log with split bark, a hollow end and bracket fungi; a skull, leaves and stones on forest earth.

Engraved with the name and hit points. Conventions: millimetres, Z up, faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix, smax, smin
from detailed.undead import HardUnion, Tube, skull_ops, spline

META = {"name": "Giant Centipede", "diam": 25.0, "size": "M", "height": 14.7, "color": (156, 84, 44)}
TAGS = {"category": "monster", "race": "giant centipede", "creature_type": "beast", "role": "ambusher",
        "weapons": ["bite"], "gear": ["skull", "rotten log", "fungi", "leaves"], "armor": "none",
        "features": ["many legs", "antennae", "segmented shell"], "pose": "rearing"}
FIG_TOP = None

# x, y, z above the base top, dorsal direction; tail first
PATH = [((-4.6, -8.3, 1.45), (0, 0, 1)), ((-7.6, -4.6, 1.5), (0, 0, 1)), ((-7.7, 0.6, 1.5), (0, 0, 1)), ((-4.9, 5.4, 1.5), (0, 0, 1)),
        ((0.3, 6.9, 1.6), (0, 0, 1)), ((3.7, 4.7, 1.9), (0, 0.2, 1)), ((3.4, 2.0, 3.4), (0, 0.8, 1)), ((2.0, 0.9, 6.0), (0, 1, 0.2)),
        ((0.8, 0.5, 8.6), (0, 1, 0.1)), ((0.1, -0.9, 10.7), (0, 0.7, 0.8)), ((0.0, -3.0, 11.2), (0, 0.05, 1))]
SEG = 1.72  # length of one body segment


def _n(v):
    v = np.asarray(v, float)
    return v / (np.linalg.norm(v) + 1e-12)


def _step(a, b, x):
    q = np.clip((x - a) / (b - a), 0, 1)
    return q * q * (3 - 2 * q)


def _limb(pts, rs, n=5):
    Q = np.array(spline([np.asarray(p, float) for p in pts], n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


class _Spine:
    """The body's centre line with its frames, sampled every 0.12 mm."""

    def __init__(self, H):
        P = np.array(spline([np.array(p) + (0, 0, H) for p, _u in PATH], 24))
        k = np.linspace(0, len(PATH) - 1, len(P))
        U = np.stack([np.interp(k, np.arange(len(PATH)), [u[i] for _p, u in PATH]) for i in range(3)], 1)
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
        self.L = s[-1]
        self.s = np.arange(0, self.L, 0.12)
        self.P = np.stack([np.interp(self.s, s, P[:, i]) for i in range(3)], 1)
        T = np.gradient(self.P, axis=0)
        self.T = T / np.linalg.norm(T, axis=1, keepdims=True)
        U = np.stack([np.interp(self.s, s, U[:, i]) for i in range(3)], 1)
        U -= self.T * np.einsum("ij,ij->i", U, self.T)[:, None]
        self.U = U / np.linalg.norm(U, axis=1, keepdims=True)
        self.S = np.cross(self.T, self.U)
        self.n = int(self.L / SEG)

    def w(self, s):
        """Half-width: narrow at the tail, full in the middle, slimmer at the neck."""
        t = np.asarray(s, float) / self.L
        return 1.32 + 0.62 * _step(0.0, 0.35, t) - 0.28 * _step(0.86, 1.0, t)

    def at(self, s):
        i = int(np.clip(round(s / 0.12), 0, len(self.s) - 1))
        return self.P[i], self.T[i], self.U[i], self.S[i]


def _trunk(f, sp, seed):
    """Lays the trunk into the field f: every voxel near the spine is measured in the spine's own frame, and the
    plates are cut from that frame's length (s), width (a) and height (b)."""
    tree = cKDTree(sp.P)
    q = 8  # coarse blocks first, so that only voxels near the body are searched
    cs = [f.lo[i] + f.h * (np.arange(0, f.n[i], q) + q / 2) for i in range(3)]
    G = np.stack(np.meshgrid(*cs, indexing="ij"), -1)
    near = tree.query(G.reshape(-1, 3), distance_upper_bound=3.3 + f.h * q)[0].reshape(G.shape[:3]) < 1e6
    mask = np.repeat(np.repeat(np.repeat(near, q, 0), q, 1), q, 2)[:f.n[0], :f.n[1], :f.n[2]]
    idx = np.nonzero(mask)
    X = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    _, j = tree.query(X)
    v = X - sp.P[j]
    along = np.einsum("ij,ij->i", v, sp.T[j])
    s = sp.s[j] + along
    a, b = np.einsum("ij,ij->i", v, sp.S[j]), np.einsum("ij,ij->i", v, sp.U[j])
    w = sp.w(s)
    aa = np.abs(a)
    nz = Noise3(0.55, seed)(X[:, 0], X[:, 1], X[:, 2])
    ph = (s / SEG) % 1.0  # 0 at the hind edge of a plate, 1 at its front edge
    # soft body: flanks pinched between the segments
    pinch = 0.07 * np.cos(2 * np.pi * ph)
    cw, ch = w * 0.76 - pinch, w * 0.52
    e = np.sqrt((aa / cw) ** 2 + (b / ch) ** 2)
    core = (e - 1) * np.minimum(cw, ch) * 0.9
    # belly plates: a flat strip with a step at every joint
    belly = smax(smax(-b - w * 0.56 - 0.05 * (ph - 0.5), aa - w * 0.5, 0.15), b, 0.1)
    belly = np.maximum(belly, 0.10 - 0.5 * SEG * np.minimum(ph, 1 - ph))
    # back plates: a bowed slab, its hind lip lifted over the next plate, corners rounded
    lift = 0.36 * (1 - ph) ** 1.6 * _step(0.0, 0.15, ph)  # rises over 0.25 mm, or the lip meshes as saw teeth
    wide = w * (1.03 - 0.17 * np.abs(2 * ph - 1) ** 3)
    top = w * 0.60 * (1 - 0.55 * (aa / w) ** 2.2) + lift
    top = top - 0.09 * np.exp(-((aa - 0.36 * w) / 0.13) ** 2) * _step(0.05, 0.2, ph) * _step(1.0, 0.88, ph)  # paired furrows
    top = top + 0.05 * np.exp(-((ph - 0.09) / 0.06) ** 2) - 0.035 * nz * _step(0.1, 0.25, ph) * _step(1.0, 0.88, ph)
    rim = 0.08 * np.exp(-((aa - wide + 0.16) / 0.12) ** 2)  # raised side margin
    th = config.fdm_pick(0.62, 0.98)
    plate = smax(smax(b - top - rim, top - th - b, 0.08), aa - wide, 0.16)
    d = smin(np.minimum(plate, belly), core, 0.10) * 0.8
    cap = np.where(s < 0.3, 0.3 - s, np.where(s > sp.L - 0.2, s - sp.L + 0.2, -9.0))
    cap = np.where((j == 0) & (along < 0), -along, cap)
    f.d[idx] = np.minimum(f.d[idx], smax(d, cap, 0.3)).astype(np.float32)


def _leg(ops, root, d1, d2, d3, lens, seed, r=0.5):
    """Jointed leg: thick base, three segments that swell and pinch at the joints, and a claw."""
    rt = config.fdm_pick(0.24, 0.5)
    k = root + d1 * lens[0]
    a = k + d2 * lens[1]
    t = a + d3 * lens[2]
    segs = []
    for p, q, r0, r1 in ((root, k, r, r * 0.86), (k, a, r * 0.86, r * 0.7), (a, t, r * 0.7, rt)):
        m = p + (q - p) * 0.4
        r0, r1 = max(r0, rt), max(r1, rt)
        segs.append(_limb([p, m, q], [r0 * 0.86, (0.65 * r0 + 0.35 * r1) * 1.2, r1 * 0.95], 3))
    ops.add(HardUnion(segs), 0.06)
    return t


def _legs(ops, sp, H, seed):
    zz = np.array([0, 0, 1.0])
    R = 10.9
    for i in range(1, sp.n):
        s = (i + 0.45) * SEG
        if s > sp.L - 1.9:
            break
        p, t, u, sd = sp.at(s)
        w = float(sp.w(s))
        for sx in (-1, 1):
            side = sd * sx
            root = p + side * w * 0.66 - u * 0.28 * w
            up = _step(2.3, 5.0, p[2] - H)  # 0 on the ground, 1 on the reared part
            wave = math.sin(i * 1.15 + (0.9 if sx > 0 else 0.0))
            if up < 0.35:
                out = _n(side * (1, 1, 0))
                fw = _n(t * (1, 1, 0)) * (0.55 * wave - 0.25)
                d = _n(out + fw)
                ln = 1.0 + 0.18 * _step(0.4, 0.0, s / sp.L)
                k = _n(d + zz * 0.62)
                kp = root + k * 1.35 * ln
                tip = root + d * 3.35 * ln
                tip[:2] *= min(1.0, R / max(1e-6, np.linalg.norm(tip[:2])))
                tip[2] = H + 0.32 + 0.35 * max(0.0, wave - 0.55)
                an = kp + (tip - kp) * 0.45 + zz * 0.42
                _leg(ops, root, k, _n(an - kp), _n(tip - an), (1.35 * ln, np.linalg.norm(an - kp), np.linalg.norm(tip - an)), i)
            else:  # reared: fanned out sideways, hooked in at the ends
                f = 0.25 * wave
                k = _n(side + u * 0.32 + t * (0.25 + f))
                _leg(ops, root, k, _n(side * 0.8 - u * 0.55 + t * (0.1 + f)), _n(side * 0.05 - u + t * (0.25 + f)), (1.5, 1.25, 1.25), i)
    # last pair: long, spined, trailing
    p, t, u, sd = sp.at(0.35)
    for sx, pts in ((1, [(0, 0, 0), (1.5, -0.9, 0.9), (3.9, -1.4, 0.55), (6.0, -0.5, -0.75)]),
                    (-1, [(0, 0, 0), (1.1, 0.2, 1.0), (3.0, 1.1, 0.6), (4.4, 2.6, -0.75)])):
        q = [p + np.array(v) for v in pts]
        for v in q:
            v[:2] *= min(1.0, R / np.linalg.norm(v[:2]))
        q[-1][2] = H + 0.4
        ops.add(_limb(q, [0.62, 0.56, 0.46, config.fdm_pick(0.28, 0.52)], 8), 0.12)


def _head(f, sp, seed):
    p, t, u, sd = sp.P[-1], sp.T[-1], sp.U[-1], sp.S[-1]
    t = _n(np.array([0.0, -1.0, -0.22]))
    sd = np.array([1.0, 0, 0])
    u = np.cross(sd, -t)
    u = u if u[2] > 0 else -u
    M = np.stack([sd, -t, u], 1)  # local -y forward, z up
    c = p + t * 0.75 + u * 0.1
    L = lambda x, y, z: c + M @ np.array([x, y, z], float)  # noqa: E731
    E = lambda x, y, z, r, Q=None: Ellipsoid(L(x, y, z), r, M if Q is None else M @ Q)  # noqa: E731
    ops = OpList()
    ops.add(E(0, 0.1, 0.0, (1.55, 1.75, 0.72)), 0.2)  # shield
    ops.add(E(0, -0.75, -0.02, (1.15, 1.15, 0.6)), 0.25)
    ops.add(E(0, 0.25, -0.75, (1.75, 1.35, 0.62)), 0.12)  # base plate of the venom claws
    ops.add(E(0, -1.1, -0.72, (0.72, 0.62, 0.34)), 0.15)  # toothed front of it
    for sx in (-1, 1):
        rt = config.fdm_pick(0.24, 0.52)
        # venom claw: swollen base, elbow, long sickle that closes towards the middle
        ops.add(_limb([L(sx * 1.35, 0.15, -0.85), L(sx * 2.2, -0.75, -0.95), L(sx * 2.45, -1.85, -1.1), L(sx * 1.95, -3.0, -1.35), L(sx * 0.85, -3.75, -1.6)],
                      [0.85, 0.92, 0.74, 0.52, rt], 7), 0.12)
        ops.add(_limb([L(sx * 2.05, -1.55, -1.0), L(sx * 1.45, -1.85, -1.05)], [0.42, rt * 1.1], 2), 0.08)
        for q in (0.25, 0.62):
            ops.add(_limb([L(sx * q, -1.35, -0.75), L(sx * q, -1.95, -0.8)], [0.27, rt], 2), 0.04)
        # antenna, sweeping up and out, ringed
        pts = [L(sx * 0.55, -1.25, 0.3), L(sx * 1.05, -2.4, 1.5), L(sx * 2.2, -3.0, 3.0), L(sx * 4.0, -2.8, 3.9), L(sx * 5.9, -1.8, 3.2)]
        Q = np.array(spline(pts, 12))
        k = np.linspace(0, 1, len(Q))
        ra = np.maximum(0.44 - 0.14 * k, config.fdm_pick(0.3, 0.52)) + (0.05 * (np.arange(len(Q)) % 3 == 0) if not config.FDM else 0)
        ops.add(Tube(Q, ra, exact=True), 0.1)
        for x, y, z, r in ((1.22, -0.78, 0.22, 0.27), (1.4, -0.38, 0.2, 0.27), (1.08, -0.62, 0.45, 0.24), (1.28, -0.2, 0.42, 0.24)):
            ops.add(Sphere(L(sx * x, y, z), config.fdm_pick(r, r + 0.1)), 0.03)
        ops.sub(_limb([L(sx * 0.42, -0.9, 0.62), L(sx * 0.5, 0.2, 0.82), L(sx * 0.42, 1.2, 0.7)], [0.13, 0.15, 0.13], 4), 0.06)
    f.apply_ops(ops.ops)


def _log(H, seed):
    """Rotten log: furrowed bark split from the wood, a hollow end with rings, a branch stub, bracket fungi."""
    a, b = np.array([8.0, -6.6, H + 1.2]), np.array([7.6, 3.4, H + 1.35])
    e = _n(b - a)
    sd = _n(np.cross(e, (0, 0, 1.0)))
    up = np.cross(sd, e)
    L = float(np.linalg.norm(b - a))
    nz, nb = Noise3(1.1, seed + 3), Noise3(3.0, seed + 4)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy, dz = X - a[0], Y - a[1], Z - a[2]
        s = dx * e[0] + dy * e[1] + dz * e[2]
        u = dx * sd[0] + dy * sd[1] + dz * sd[2]
        v = dx * up[0] + dy * up[1] + dz * up[2]
        r, th = np.sqrt(u * u + v * v), np.arctan2(u, v)
        n = nz(X, Y, Z)
        R = 1.95 - 0.03 * s + 0.12 * nb(X, Y, Z)
        ridge = np.abs(np.sin(5.5 * th + 1.3 * nz(s * 0.45, th * 0 + 3.1, th * 0) + 0.5 * n))
        cross = np.abs(np.sin(1.6 * s + 2.2 * np.sin(5.5 * th) + n))
        bark = 0.24 * (1 - ridge) ** 1.5 + 0.10 * (1 - cross) ** 4
        # bark lost from a patch on top: bare, finely grained wood
        patch = _step(0.10, 0.2, 1.0 - np.sqrt(((s - 6.4) / 2.0) ** 2 + ((th + 0.35) / 0.75) ** 2) + 0.18 * n)
        skin = R - bark * (1 - patch) - patch * (0.3 + 0.045 * np.sin(17 * th + n))
        d = r - skin
        ends = np.maximum(-s + 0.35 * n + 0.2 * np.sin(4 * th), s - L + 0.12 * np.sin(4 * th) + 0.15 * n)
        d = smax(d, ends, 0.12)
        hole = smax(r - 1.05 - 0.15 * n - 0.05 * np.sin(9 * r), s - 1.9, 0.2)
        return smax(d, -hole, 0.1) * 0.72
    ops = [("add", Func(fn, np.minimum(a, b) - 2.7, np.maximum(a, b) + 2.7), 0.0)]
    stub = a + e * 4.0 + up * 1.4 + sd * 0.3
    ops.append(("add", _limb([stub, stub + up * 1.2 + sd * 0.2, stub + up * 1.9 + e * 0.5], [0.8, 0.62, 0.5]), 0.3))
    for s, ang, r in ((1.6, -62, 1.05), (2.9, -78, 0.8), (2.3, -40, 0.7), (7.6, -70, 0.9)):  # brackets on the near side
        w = up * math.cos(math.radians(ang)) + sd * math.sin(math.radians(ang)) * -1.0
        q = a + e * s + w * 1.8
        ops.append(("add", Ellipsoid(q + w * 0.25, (r, r * 0.95, 0.46), rot_matrix(0, 0, 0)), 0.05))
        ops.append(("sub", Ellipsoid(q + w * 0.25 + (0, 0, 0.62), (r * 0.8, r * 0.78, 0.4), rot_matrix(0, 0, 0)), 0.1))
    return ops


class Leaf(Func):
    """Pointed leaf blade from p along d (its upper face towards up): bowed, cupped along the midrib, with a raised
    rib and side veins cut into the blade."""

    def __init__(self, p, d, up, ln, wide=0.3):
        p, d = np.asarray(p, float), _n(d)
        n = _n(np.asarray(up, float) - d * (np.asarray(up, float) @ d))
        s = np.cross(d, n)
        th = config.fdm_pick(0.36, 0.56)

        def fn(X, Y, Z):
            v = [X - p[0], Y - p[1], Z - p[2]]
            a, b, t = (v[0] * e[0] + v[1] * e[1] + v[2] * e[2] for e in (s, n, d))
            u = np.clip(t / ln, 0, 1)
            w = ln * wide * (np.sin(np.pi * u ** 0.8) ** 0.8 + 0.12 * (1 - u))
            aa = np.abs(a)
            mid = ln * (0.05 * np.sin(np.pi * u) - 0.09 * u * u) + 0.22 * aa
            vein = 0.07 * np.clip(1 - np.abs(np.sin((t - 0.9 * aa) * 4.6 / ln ** 0.5)) / 0.35, 0, 1) * (aa > 0.12)
            rib = 0.13 * np.exp(-(aa / 0.14) ** 2)
            face = np.abs(b - mid) - th + (vein - rib) * (b > mid)
            edge = np.maximum(aa - w, np.maximum(-t - 0.3, t - ln))
            return smax(face, edge, 0.12) * 0.8
        super().__init__(fn, np.minimum(p, p + d * ln) - ln * 0.45 - 0.5, np.maximum(p, p + d * ln) + ln * 0.45 + 0.5)


def build(seed=31):
    global FIG_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 15.5), config.vox(0.092))
    sp = _Spine(H)
    _trunk(f, sp, seed)
    ops = OpList()
    _legs(ops, sp, H, seed)
    f.apply_ops(ops.ops)
    _head(f, sp, seed)
    ops = OpList()
    ops.ops += _log(H, seed)
    sk, _ = skull_ops(np.array([2.2, -7.4, H + 1.35]), rot_matrix(-10, 9, 24), 0.74, jaw_open=4.0)
    ops.ops += sk
    fine = Noise3(0.5, seed + 2)
    for x, y, q in ((-1.6, -4.6, 0.8), (-2.6, -4.0, 0.5), (-3.0, 1.4, 0.7), (4.7, 8.9, 0.75), (-9.0, 5.0, 0.7), (-8.0, 6.4, 0.45), (4.6, -9.6, 0.5)):
        ops.add(Displace(Ellipsoid((x, y, H + 0.3), (q * 1.25, q, q * 0.8), rot_matrix(8, 0, x * 25)), lambda X, Y, Z: 0.1 * fine(X, Y, Z), 0.12), 0.08)
    for c, yaw, ln, tilt in (((0.2, -9.0, H + 0.5), 195, 1.7, 1), ((1.0, -4.2, H + 0.5), -30, 1.5, -6), ((-3.6, 9.4, H + 0.5), 12, 1.5, 1), ((9.0, 5.0, H + 0.5), 145, 1.7, 1)):
        t = math.radians(yaw)
        ops.add(Leaf(np.array(c), (math.cos(t), math.sin(t), 0.02 * tilt), (0.1, 0.1, 1.0), ln * 1.5), 0.05)
    f.apply_ops(ops.ops)
    f.d -= config.fdm_pick(0.03, 0.08)  # grow thin edges over the minimum feature
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.where(Z < H + 1.0, np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2)), f.d).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    out = base + f.to_manifold()
    FIG_TOP = out.bounding_box()[5] - H
    return out


def measure_height(m):
    return FIG_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_centipede.py",
#  "items": [
#   {"id": "detail:giant_centipede", "name": "Giant Centipede", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 14.7, "preview": "dnd-minis/previews/detail/giant_centipede.jpg", "hp": 4, "armor_class": 13, "challenge": 0.25, "stat_block": "Giant Centipede (SRD 5.1)", "engraved": "HP 4",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["caves", "ruins", "underdark", "urban"],
#     "features": ["antennae", "many legs", "segmented shell"],
#     "gear": ["fungi", "leaves", "rotten log", "skull"],
#     "pose": ["rearing"],
#     "race": ["giant centipede"],
#     "role": ["ambusher"],
#     "weapons": ["bite"]}}
#  ]}
# ///
