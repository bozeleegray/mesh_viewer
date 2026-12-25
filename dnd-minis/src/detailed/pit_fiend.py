"""Pit Fiend, Large, 50 mm base: a towering lord of the Hells, standing regal and terrible on a throne-dais
of black basalt, its vast bat wings mantled high behind it like a cloak, a great flanged mace held across
its body in the right fist, a ball of hellfire roiling in the raised left palm, a crown of horns on its
brow and its scaled tail coiled round its feet.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), heavy and powerful, in a wide,
regal stance: a deep chest armoured in overlapping scale plates, banded belly scales, plated shoulders,
spurred forearms and shins, and digitigrade legs (raised hocks with heel spurs, long metatarsi down to clawed
three-toed feet). A cellular scale texture (`_scales`) covers the limbs, back and tail. Head: a brutal
devil-lord visage: a heavy jutting brow with knots over the eyes, a wide jaw, great upper fangs and lower
tusks, a spiny beard, a bone circlet carrying a crown of nine horns (tallest at the centre), and two great
curled horns. Wings: the Bone Devil's knuckled wing with its thumb claw (`bone_devil._wing`, intact), scaled
up and swept forward round the body like a cloak. Mace: a long haft with a flanged head and a spike.
Hellfire: a great ball of fire rising off the left palm, with licks (`flameskull.lick`) swirling round and
up off it. Tail: thick, plated, coiling round the feet, ending in a barbed tip.

Base (rocky): a dais of basalt with two steps (bead-moulded edges, carved rune panels on the risers),
fissures with crusted lips and a glowing seam welling in each, a brazier of hellfire on three legs at the
back, and a skull.

Engraved HP 300 (SRD 5.1 Pit Fiend).

Conventions: millimetres, Z up, the fiend faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, OpList, Prim, Sphere, field_from_ops
from detailed.bone_devil import _cubic, _frame_z, _tube, _wing
from detailed.canine import _n
from detailed.flameskull import lick
from detailed.ghoul import _hand
from detailed.human import arm_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops, skull_ops
from detailed.folk import Torus

META = {"name": "Pit Fiend", "diam": 50.0, "size": "L", "height": 50.0, "color": (140, 30, 30)}
TAGS = {"category": "monster", "race": "pit fiend", "creature_type": "fiend", "role": "overlord",
        "weapons": ["mace", "claws", "tail", "hellfire"], "gear": ["mace"], "armor": "none",
        "features": ["bat wings", "horn crown", "scales", "fangs", "tail", "hellfire"], "pose": "regal, mace across body, hellfire raised"}
HEAD_TOP = None


class _Xform(Prim):
    """A primitive built round the origin, scaled by k, rotated by R and moved to c."""

    def __init__(self, p, k, R, c):
        self.p, self.k, self.R, self.c = p, float(k), np.asarray(R, float), np.asarray(c, float)
        self.pad = getattr(p, "pad", 0.0) * self.k

    def bbox(self):
        lo, hi = (np.asarray(v, float) for v in self.p.bbox())
        cs = np.array([[x, y, z] for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])])
        w = (self.R @ (cs.T * self.k)).T + self.c
        return w.min(0), w.max(0)

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        R = self.R
        lx = (R[0, 0] * dx + R[1, 0] * dy + R[2, 0] * dz) / self.k
        ly = (R[0, 1] * dx + R[1, 1] * dy + R[2, 1] * dz) / self.k
        lz = (R[0, 2] * dx + R[1, 2] * dy + R[2, 2] * dz) / self.k
        return self.p(lx, ly, lz) * self.k


def _scales(f, mask_fn, cell, amp, seed):
    """Cellular scale texture: every band voxel is raised by a dome round its nearest jittered cell centre,
    so the skin reads as overlapping scales. mask_fn(P) -> weight 0..1 where scales apply."""
    idx = np.nonzero(np.abs(f.d) < 0.6)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    w = mask_fn(P)
    sel = w > 1e-3
    P, w = P[sel], w[sel]
    idx = tuple(a[sel] for a in idx)
    g = np.floor(P / cell).astype(np.int64)
    best = np.full(len(P), 1e9)
    for dx in (-1, 0, 1):
        for dy in (-1, 0, 1):
            for dz in (-1, 0, 1):
                c = g + np.array([dx, dy, dz])
                hsh = (c[:, 0] * 73856093) ^ (c[:, 1] * 19349663) ^ (c[:, 2] * 83492791) ^ seed
                jit = np.stack([((hsh >> s_) & 1023) / 1023.0 for s_ in (0, 10, 20)], 1)
                cp = (c + 0.15 + 0.7 * jit) * cell
                best = np.minimum(best, np.linalg.norm(P - cp, axis=1))
    bump = np.clip(1.0 - best / (cell * 0.62), 0.0, 1.0) ** 0.6
    f.d[idx] = (f.d[idx] - amp * w * (bump - 0.35)).astype(np.float32)


def build(seed=1300):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.7, "pelvis": (0.0, 1.5, Z(23.0)), "pelvis_rot": (0, 0, 0), "chest_rot": (4, 0, -6),
            "head_rot": (-8, 0, 6), "span_mul": 1.18, "head_scale": 0.95,
            "ankle": {-1: (-6.6, 0.6, Z(6.2)), 1: (6.6, 3.0, Z(6.2))},  # a wide, regal stance; ankles raised: digitigrade
            "toe": {-1: (-0.35, -1.0, 0.0), 1: (0.35, -1.0, 0.0)},
            "knee_pole": {-1: (-0.55, -1.0, 0.0), 1: (0.55, -1.0, 0.0)},
            "hand": {-1: (-3.0, -7.6, Z(28.0)), 1: (15.0, -5.0, Z(36.0))},
            "elbow_pole": {-1: (-1.0, 0.2, -0.8), 1: (1.0, 0.4, -0.6)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc = J["Rc"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=0.2, chest_mul=1.3)
    ops.append(("add", Ellipsoid(Pc((0, 0.6, 1.6)), np.array([4.0, 2.4, 2.2]) * s, Rc), 0.9))
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.12, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=1.18)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        sd = np.cross(tf, (0, 0, 1))
        ball = np.array([an[0], an[1], Z(1.3)]) + tf * 3.2
        ops += [("add", Cone(an, ball, 1.5, 1.3), 0.4),  # the long metatarsus down to the toes: it stands on them
                ("add", Sphere(an + np.array([0, 0, 0.2]) + tf * -0.3, 1.45), 0.4),  # the hock
                ("add", Cone(an - tf * 0.4, an - tf * 1.9 + np.array([0, 0, -1.2]), 0.8, rf(0.34)), 0.1)]  # a spur off the heel
        for a in (-1, 0, 1):
            d = _n(tf + sd * a * 0.4)
            ops += [("add", Cone(ball, ball + d * 2.2 + np.array([0, 0, -0.3]), 0.9, 0.75), 0.2),
                    ("add", Cone(ball + d * 2.2 + np.array([0, 0, -0.3]), ball + d * 3.4 + np.array([0, 0, -1.0]), 0.62, rf(0.32)), 0.06)]
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=1.35)
    ops += hb
    det += hd
    # ---- mace across the body in the right fist
    gh = J[("hand", -1)]
    max_ = _n(np.array([0.55, -0.15, 1.0]))
    fb, fd = fist_ops(gh, max_, _n(np.array([-1.0, -0.2, 0.0])), s=s * 0.95, rh=0.85)
    ops += fb
    det += fd
    rhh = config.r_haft(0.85)
    butt, top = gh - max_ * 5.0, gh + max_ * 12.0
    ops += [("add", Cone(butt, top, rhh, rhh * 0.95), 0.0), ("add", Sphere(butt, rhh * 1.5), 0.2)]
    mh = top + max_ * 1.4
    ops.append(("add", Ellipsoid(mh, (1.7, 1.7, 2.2), _frame_z(max_)), 0.3))
    ref = _n(np.cross(max_, (0, 0, 1)))
    for j in range(7):  # flanges
        ang = 2 * math.pi * j / 7
        d = math.cos(ang) * ref + math.sin(ang) * np.cross(max_, ref)
        ops.append(("add", Box(mh + d * 1.8, np.array([config.fdm_pick(0.35, 0.52), 1.0, 1.8]), 0.12, np.stack([np.cross(max_, d), d, max_], 1)), 0.08))
    ops.append(("add", Cone(mh + max_ * 1.8, mh + max_ * 3.6, 0.8, rf(0.34)), 0.1))  # spike
    # ---- left hand open, palm up, hellfire roiling off it
    hops = OpList()
    wl = J[("wrist", 1)]
    hdl = _n(wl - J[("elbow", 1)])
    _hand(hops, wl, hdl, np.array([0, 0, 1.0]), s=s * 1.05, spread=28.0, curl=30.0, talon=0.9)
    fire = []
    fc = wl + hdl * 2.6 + np.array([0, 0, 3.0])  # over the palm the hand actually reaches (the IK target is out of reach)
    fire.append(("add", Sphere(fc, 3.4), 0.4))  # a great ball of hellfire
    fire.append(("add", Cone(wl + hdl * 2.0 + np.array([0, 0, 0.6]), fc, 1.0, 1.8), 0.5))  # rising off the palm
    for j in range(7):  # licks swirling round and up off it
        a = 2 * math.pi * j / 7
        lick(fire, fc + np.array([2.6 * math.cos(a), 2.6 * math.sin(a), 0.8]), (0.5 * math.cos(a + 1.2), 0.5 * math.sin(a + 1.2), 1.0),
             rng.uniform(4.0, 6.0), config.fdm_pick(rf(1.1), 1.3), rng, curl=(math.cos(a + 1.6), math.sin(a + 1.6), 0.4), fork=(j % 2 == 0), n=8)
    # ---- tail coiling round the feet
    tc = [J["pelvis"] + J["Rp"] @ np.array([0, 3.0, -1.2]), np.array([-6.0, 14.0, Z(4.0)]), np.array([-16.0, -2.0, Z(1.6)]),
          np.array([-9.0, -13.0, Z(2.2)])]
    tpts = [_cubic(tc, t) for t in np.linspace(0, 1, 34)]
    _tube(ops, tpts, 2.4, 0.8, k=0.3)
    for i in range(2, 32, 2):  # overlapping dorsal plates down the tail
        tg = _n(tpts[i + 1] - tpts[i - 1])
        r = 2.4 - 1.6 * i / 33
        ops.append(("add", Ellipsoid(tpts[i] + np.array([0, 0, r * 0.4]) - tg * 0.3, (r * 1.05, r * 0.9, 0.5 * r + 0.3), _frame_z(tg)), 0.2))
    end, td = tpts[-1], _n(tpts[-1] - tpts[-3])
    sd_ = _n(np.cross(td, (0, 0, 1)))
    ops.append(("add", Cone(end, end + td * 2.6, 0.9, rf(0.34)), 0.12))
    for sg in (-1, 1):
        ops.append(("add", Cone(end + td * 1.0, end + td * 0.2 + sd_ * sg * 1.4, 0.6, rf(0.32)), 0.06))
    # ---- wings: larger, mantled high and swept forward round it like a cloak (knuckles and thumb claw from _wing)
    t_mem = config.fdm_pick(0.85, 1.1)
    wings = []
    ks = 1.32
    for sx in (-1, 1):
        root = Pc((sx * 2.2, 1.8, 2.0))
        w, _ = _wing(sx, np.zeros(3), rng, t_mem / ks, torn=False)
        a = math.radians(-sx * 52)  # swing the wing's span forward round the body
        Rz = np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1.0]])
        wings += [(op, _Xform(p_, ks, Rz, root), kk * ks) for op, p_, kk in w]
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(62.0)), h)
    f.apply_ops(ops)
    hcen = J["head"]

    def scale_mask(Pp):  # scales over the limbs, back and tail; not on the face, chest plates or mace
        far_head = np.clip((np.linalg.norm(Pp - hcen, axis=1) - 4.0) / 1.0, 0, 1)
        ax = _n(top - butt)
        t = np.clip((Pp - butt) @ ax, 0, np.linalg.norm(top - butt) + 3.0)
        far_mace = np.clip((np.linalg.norm(Pp - (butt + np.outer(t, ax)), axis=1) - 1.6) / 0.6, 0, 1)
        return far_head * far_mace
    _scales(f, scale_mask, config.fdm_pick(0.95, 1.2), config.fdm_pick(0.22, 0.28), seed)
    f.apply_ops(wings + fire)
    for op, p, k in det + hops.ops:
        f.apply(p, op, k)
    hs, Rh = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    # ---- face: jutting brow, fangs, spiny beard, crown of horns, two great curled horns
    f.add(E((0, -1.95, 0.5), (1.75, 0.62, 0.5)), k=0.3)  # a heavy, jutting brow
    for sx in (-1, 1):
        f.add(E((sx * 1.0, -1.85, 0.85), (0.7, 0.5, 0.4)), k=0.25)  # brow knots over each eye
        f.add(E((sx * 1.3, -1.2, -1.55), (0.6, 0.9, 0.7)), k=0.35)  # the wide jaw hinge
    f.add(E((0, -1.6, -1.75), (1.65, 1.05, 0.85)), k=0.4)  # a wide, heavy jaw
    f.sub(E((0, -2.35, -1.45), (1.15, 0.4, 0.3)), k=0.08)  # snarling mouth
    for sx in (-1, 1):
        f.sub(E((sx * 0.62, -2.05, 0.1), (0.35, 0.3, 0.22)), k=0.08)
        f.add(Sphere(P((sx * 0.62, -1.92, 0.1)), rf(0.3)), k=0.04)
        f.add(Cone(P((sx * 0.85, -2.35, -1.2)), P((sx * 0.85, -2.5, -2.05)), rf(0.5), rf(0.3)), k=0.04)  # great upper fangs
        f.add(Cone(P((sx * 0.55, -2.35, -1.8)), P((sx * 0.6, -2.5, -1.2)), rf(0.42), rf(0.3)), k=0.04)  # lower tusks
        f.add(Cone(P((sx * 0.3, -2.4, -1.25)), P((sx * 0.3, -2.45, -1.55)), rf(0.34), rf(0.3)), k=0.03)
        f.apply_ops(bezier_tube_ops(P((sx * 1.4, -0.2, 1.4)), P((sx * 3.8, 1.0, 1.0)), P((sx * 3.2, -0.8, -1.4)),
                                    rf(1.0), rf(0.4), n=14, k=0.2))  # great curled horns
    crown = [P((1.7 * math.sin(a), -1.55 * math.cos(a) * 0.9 + 0.25, 1.55)) for a in np.linspace(-1.5, 1.5, 12)]
    for q0, q1 in zip(crown[:-1], crown[1:]):  # a regal circlet of bone round the brow
        f.add(Cone(q0, q1, rf(0.45), rf(0.45)), k=0.15)
    for j in range(9):  # its crown of horns, tallest at the centre, alternating long and short
        a = -1.3 + 2.6 * j / 8
        q = P((1.7 * math.sin(a), -1.55 * math.cos(a) * 0.9 + 0.25, 1.65))
        d = Rh @ _n(np.array([math.sin(a) * 0.45, 0.45, 1.0]))
        L = (2.6 - 1.0 * abs(a)) * (1.0 if j % 2 == 0 else 0.6)
        f.add(Cone(q, q + d * L, rf(0.55), rf(0.3)), k=0.1)
    for j in range(7):  # spiny beard
        x = -0.9 + 0.3 * j
        q = P((x, -1.9, -2.2))
        f.add(Cone(q, q + Rh @ np.array([x * 0.2, -0.3, -1.4]), rf(0.4), rf(0.28)), k=0.08)
    # ---- scale armour: chest plates, banded belly, plated shoulders, spurs
    for row in range(4):
        for col in range(5):
            x = -2.4 + 1.2 * col + 0.6 * (row % 2)
            tp = f.surface_point(Pc((x * 0.6, 0, 2.0 - 1.1 * row)), _n(Rc @ np.array([x * 0.25, -1.0, 0.1])), t_max=8.0)
            if tp is not None:
                nn = _n(Rc @ np.array([x * 0.25, -1.0, 0.25]))
                f.add(Ellipsoid(tp + nn * 0.05, (1.1, 0.85, 0.4), _frame_z(nn)), k=0.15)
    for j in range(5):
        tp = f.surface_point(J["pelvis"] + Rc @ np.array([0, 0, 1.0 + 0.9 * j]) * s, _n(Rc @ np.array([0, -1.0, 0])), t_max=8.0)
        if tp is not None:
            f.add(Ellipsoid(tp, (2.0, 0.5, 0.45), Rc), k=0.15)
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        for j in range(3):
            f.add(Ellipsoid(sh + Rc @ np.array([sx * 0.3 * j, 0.2 * j, 1.4 - 0.6 * j]) * s, np.array([1.5, 1.4, 0.45]) * s, Rc), k=0.2)
        for a, b in ((J[("elbow", sx)], J[("wrist", sx)]), (J[("knee", sx)], J[("ankle", sx)])):
            out = _n(np.cross(b - a, (0, 0, 1)) * -sx + np.array([0, 0, 0.3]))
            tp = f.surface_point((a + b) / 2, out, t_max=5.0)
            if tp is not None:
                f.add(Cone(tp - out * 0.2, tp + _n(out - _n(b - a) * 0.6) * 1.6, 0.6, rf(0.32)), k=0.1)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=5.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- basalt dais: two steps with carved, moulded edges, a brazier of hellfire, glowing fissures, a skull
    gops = [("add", Box((0, 4.0, Z(0.3)), np.array([16.0, 16.0, 1.0]), 0.4), 0.0),
            ("add", Box((0, 10.0, Z(1.1)), np.array([13.0, 10.0, 1.0]), 0.4), 0.0)]
    for (cy, hx, hy, zt) in ((4.0, 16.0, 16.0, Z(1.3)), (10.0, 13.0, 10.0, Z(2.1))):  # a bead moulding along each step's edge
        for a0, a1 in (((-hx, cy - hy), (hx, cy - hy)), ((-hx, cy - hy), (-hx, cy + hy)), ((hx, cy - hy), (hx, cy + hy))):
            gops.append(("add", Cone((a0[0], a0[1], zt - 0.35), (a1[0], a1[1], zt - 0.35), config.fdm_pick(0.42, 0.58), config.fdm_pick(0.42, 0.58)), 0.1))
        for x in np.linspace(-hx + 2.0, hx - 2.0, 7):  # carved rune panels on its riser
            gops.append(("sub", Box((x, cy - hy - 0.1, zt - 0.9), np.array([0.8, 0.3, 0.3]), 0.05), 0.03))
    bz = np.array([-11.0, 12.0])  # a brazier on three legs at the back of the dais, heaped with hellfire
    for j in range(3):
        a = 2 * math.pi * j / 3 + 0.5
        gops.append(("add", Cone((bz[0] + 1.6 * math.cos(a), bz[1] + 1.6 * math.sin(a), Z(2.0)), (bz[0] + 0.8 * math.cos(a), bz[1] + 0.8 * math.sin(a), Z(5.4)), config.fdm_pick(0.42, 0.58), config.fdm_pick(0.42, 0.58)), 0.1))
    gops += [("add", Ellipsoid((bz[0], bz[1], Z(6.0)), (2.4, 2.4, 1.2)), 0.2),
             ("sub", Ellipsoid((bz[0], bz[1], Z(6.9)), (2.0, 2.0, 0.9)), 0.1),
             ("add", Torus((bz[0], bz[1], Z(6.7)), (0, 0, 1), 2.25, 0.4), 0.1)]
    frng = np.random.default_rng(seed + 9)
    for j in range(6):
        a = 2 * math.pi * j / 6 + 0.3
        q0 = np.array([bz[0] + 1.0 * math.cos(a), bz[1] + 1.0 * math.sin(a), Z(6.6)])
        gops += [("add", Cone(q0, q0 + np.array([0.4 * math.cos(a + 1), 0.4 * math.sin(a + 1), frng.uniform(1.6, 2.6)]), config.fdm_pick(0.6, 0.75), config.fdm_pick(rf(0.32), 0.5)), 0.25)]
    for _ in range(5):  # fissures split across the dais, their lips crusted, a glowing seam welling in each
        a = rng.uniform(0, 2 * math.pi)
        p0 = np.array([4.0 * math.cos(a), 4.0 + 4.0 * math.sin(a), Z(2.2)])
        p1 = p0 + np.array([8.0 * math.cos(a), 8.0 * math.sin(a), 0])
        sdv = np.array([-math.sin(a), math.cos(a), 0])
        if config.FDM:  # FDM: a plain, wider fissure
            gops.append(("sub", Cone(p0, p1, 0.65, 0.5), 0.15))
            continue
        gops.append(("sub", Cone(p0, p1, 0.6, 0.45), 0.08))
        for sg in (-1, 1):
            gops.append(("add", Cone(p0 + sdv * sg * 0.85, p1 + sdv * sg * 0.7, 0.36, 0.3), 0.15))  # crusted lips
        gops.append(("add", Cone(p0 - np.array([0, 0, 0.45]), p1 - np.array([0, 0, 0.45]), 0.34, 0.25), 0.12))  # the glowing seam, raised inside
    gops += skull_ops(np.array([13.0, -14.0, Z(1.6)]), yaw=-30.0, pitch=-10.0, scale=1.5)
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (horns, wings, mace and fire excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pit_fiend.py",
#  "items": [
#   {"id": "detail:pit_fiend", "name": "Pit Fiend", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/pit_fiend.jpg", "hp": 300, "armor_class": 19, "challenge": 20.0, "stat_block": "Pit Fiend (SRD 5.1)", "engraved": "HP 300",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["bludgeoning", "piercing", "slashing"],
#     "environment": ["nine-hells"],
#     "features": ["bat wings", "fangs", "hellfire", "horn crown", "scales", "tail"],
#     "gear": ["mace"],
#     "immunity": ["fire", "poison"],
#     "pose": ["regal, mace across body, hellfire raised"],
#     "race": ["pit fiend"],
#     "resistance": ["bludgeoning", "cold", "piercing", "slashing"],
#     "role": ["overlord"],
#     "weapons": ["claws", "hellfire", "mace", "tail"]}}
#  ]}
# ///
