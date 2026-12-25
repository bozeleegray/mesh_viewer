"""Shield Guardian, Large, 50 mm base: a hulking bodyguard construct of seasoned timber bound in bronze,
planted in a wide guarding stance on a temple dais, a great tower shield braced forward on its right arm
and its left arm drawn back over its shoulder with a heavy bronze maul-fist, the socket of its master's amulet glowing in
its chest. Gears turn at its shoulders, elbows and knees, and a domed helm with three eye-slits sits low
between its shoulders.

Body on the human kit's joints (`human.solve_pose`, scaled to Large) built as a construct in a low, wide,
hunched stance with broad, heavy shoulders: timber limb segments (tapered cylinders with plank grooves)
bound by bronze bands with rivets, toothed gear wheels at the shoulders, elbows and knees, heavy shoulder
blocks under three layered, riveted bronze pauldron lames, a barrel chest of staves bound in hoops with a
round amulet socket and rune-etched plate, and on its back a riveted boiler hatch with vents and an exposed
drive gear. Waist: a narrow core with a segmented spine column up the back, a piston either side (cylinder
on the chest, rod into the pelvis) and a gear turning in the belly. A fauld of bronze lames, block feet
with bronze toe caps. Head: a squat domed helm with a heavy brow guard over three deep eye-slits, a lens
recessed in each, a crest ridge and curved horns. Shield: a tall tower shield curved round an arc of
vertical strips, bronze-rimmed and studded, with a boss inside an emblem ring and a sunburst of rays,
battle damage (a hacked notch, gouges, a split strip) and two buckled straps to the forearm. Left hand:
a massive flanged bronze maul-fist, drawn back over the shoulder to strike.

Base (flagstone): a temple dais step curving round the back of the base, with a bead moulding along its
carved edge and incised runes on the tread; an offering bowl on a pedestal heaped with petals, and petals
strewn across the floor.

FDM: no plank or stave grooves, vents or eye lenses; thicker lames, hoops, gear teeth and horns.

Engraved HP 142 (SRD 5.1 Shield Guardian).

Conventions: millimetres, Z up, the guardian faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere, field_from_ops
from detailed.bone_devil import _frame_z
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import solve_pose
from detailed.parts import bezier_tube_ops

META = {"name": "Shield Guardian", "diam": 50.0, "size": "L", "height": 50.0, "color": (150, 120, 84)}
TAGS = {"category": "monster", "race": "shield guardian", "creature_type": "construct", "role": "bodyguard",
        "weapons": ["fists"], "gear": ["tower shield", "amulet"], "armor": "plate",
        "features": ["timber body", "bronze bands", "gears", "domed helm", "amulet socket"], "pose": "guarding, shield braced"}
HEAD_TOP = None


def _limb(f, a, b, ra, rb, bands=2, rf=None):
    """Timber limb segment with plank grooves and bronze bands."""
    f.add(Cone(a, b, ra, rb), k=0.2)
    ax = _n(b - a)
    ref = _n(np.cross(ax, (0.3, 0.2, 1.0)))
    for j in range(config.fdm_pick(6, 0)):  # plank grooves (FDM: left off)
        ang = 2 * math.pi * j / 6
        d = math.cos(ang) * ref + math.sin(ang) * np.cross(ax, ref)
        f.sub(Cone(a + ax * 0.6 + d * ra * 1.02, b - ax * 0.6 + d * rb * 1.02, 0.18, 0.18), k=0.04)
    for t in np.linspace(0.18, 0.82, bands):
        c = a + (b - a) * t
        r = ra + (rb - ra) * t
        f.add(Torus(c, ax, r + 0.05, 0.42), k=0.08)
        for j in range(5):
            ang = 2 * math.pi * j / 5
            d = math.cos(ang) * ref + math.sin(ang) * np.cross(ax, ref)
            f.add(Sphere(c + d * (r + 0.42), rf(0.3)), k=0.03)


def _gear(f, c, axis, R, rf):
    ax = _n(axis)
    f.add(Cone(c - ax * 0.55, c + ax * 0.55, R, R), k=0.1)
    ref = _n(np.cross(ax, (0.3, 0.2, 1.0)))
    for j in range(12):
        ang = 2 * math.pi * j / 12
        d = math.cos(ang) * ref + math.sin(ang) * np.cross(ax, ref)
        f.add(Box(c + d * (R + 0.3), np.array([config.fdm_pick(0.42, 0.52), 0.45, config.fdm_pick(0.55, 0.62)]), 0.1, np.stack([np.cross(ax, d), d, ax], 1)), k=0.04)
    f.add(Sphere(c + ax * 0.6, R * 0.35), k=0.1)  # hub


def build(seed=1142):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    pose = {"scale": 1.6, "pelvis": (0.0, 1.5, Z(15.6)), "pelvis_rot": (6, 0, 8), "chest_rot": (14, 0, 10),
            "head_rot": (-10, 0, -12), "span_mul": 1.38, "head_scale": 0.9, "leg_mul": 0.92,
            "ankle": {-1: (-8.2, -1.5, Z(3.0)), 1: (7.2, 4.6, Z(3.0))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.6, -1.0, 0.0), 1: (0.6, -1.0, 0.0)},
            "hand": {-1: (-8.5, -7.0, Z(24.0)), 1: (8.6, 7.6, Z(33.0))},
            "elbow_pole": {-1: (-1.0, 0.3, -0.5), 1: (1.0, 0.8, -0.9)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(52.0)), h)
    # ---- barrel chest of staves bound in hoops, waist, pelvis block
    f.add(Ellipsoid(Pc((0, 0, 0.4)), np.array([4.0, 3.0, 3.6]) * s, Rc), k=0.0)
    wt, wb = Pc((0, 0, -2.6)), J["pelvis"] + Rp @ np.array([0, 0, 0.6])
    f.add(Cone(wt, wb, 1.5 * s, 1.4 * s), k=0.5)  # the waist core
    for j in range(5):  # a segmented spine column up the back of the waist
        q = wt + (wb - wt) * (0.1 + 0.2 * j) + Rc @ np.array([0, 1.3, 0]) * s
        f.add(Cone(q - (wb - wt) * 0.06, q + (wb - wt) * 0.06, 1.0 * s, 1.0 * s), k=0.1)
        f.add(Box(q + Rc @ np.array([0, 0.6, 0]) * s, np.array([config.fdm_pick(0.35, 0.45), 0.6, config.fdm_pick(0.35, 0.45)]) * s, 0.1, Rc), k=0.08)  # spinous process
    for sx in (-1, 1):  # pistons either side, cylinders on the chest, rods into the pelvis
        p0 = Pc((sx * 2.3, -0.6, -2.4))
        p1 = J["pelvis"] + Rp @ np.array([sx * 2.2, -0.4, 0.9]) * s
        mid = p0 + (p1 - p0) * 0.55
        f.add(Cone(p0, mid, 0.85, 0.85), k=0.15)  # cylinder
        f.add(Torus(mid, _n(p1 - p0), 0.85, config.fdm_pick(0.25, 0.4)), k=0.05)
        f.add(Cone(mid, p1, config.fdm_pick(0.42, 0.55), config.fdm_pick(0.42, 0.55)), k=0.05)  # rod
        f.add(Sphere(p1, 0.7), k=0.1)
        f.add(Sphere(p0, 0.8), k=0.1)
    _gear(f, wt + (wb - wt) * 0.5 + Rc @ np.array([0, -1.6, 0]) * s, Rc @ np.array([0, -1.0, 0]), 1.3, rf)  # a gear turning in the belly
    f.add(Box(J["pelvis"], np.array([3.0, 2.0, 1.3]) * s, 0.6, Rp), k=0.6)
    up = Rc @ np.array([0, 0, 1.0])
    for j in range(config.fdm_pick(14, 0)):  # staves (FDM: their grooves leave knife-edge lips)
        a = 2 * math.pi * j / 14
        d = Rc @ np.array([math.cos(a) * 4.0, math.sin(a) * 3.0, 0]) * s
        f.sub(Cone(Pc((0, 0, -2.4)) + d * 1.0, Pc((0, 0, 3.0)) + d * 0.85, 0.2, 0.2), k=0.04)
    for zz, rr in ((2.4, 0.82), (-1.6, 0.9)):  # bronze hoops
        c = Pc((0, 0, zz))
        f.add(Ellipsoid(c, np.array([4.0 * rr + 0.25, 3.0 * rr + 0.25, config.fdm_pick(0.5, 0.65)]) * s, Rc), k=0.1)
    # amulet socket with a rune plate
    fr = Pc((0, -2.95, 0.6))
    nf = _n(Rc @ np.array([0, -1.0, 0.1]))
    f.add(Ellipsoid(fr, (3.0, 3.0, 0.5), _frame_z(nf)), k=0.3)
    f.add(Torus(fr + nf * 0.4, nf, 1.5, 0.4), k=0.1)
    f.add(Sphere(fr + nf * 0.2, 1.05), k=0.1)  # the amulet gem
    Fz = _frame_z(nf)
    for j in range(8):
        a = 2 * math.pi * j / 8
        q = fr + nf * 0.45 + (Fz[:, 0] * math.cos(a) + Fz[:, 1] * math.sin(a)) * 2.4
        f.sub(Box(q, np.array([0.18, 0.45, 0.2]), 0.05, np.stack([Fz[:, 0] * -math.sin(a) + Fz[:, 1] * math.cos(a), Fz[:, 0] * math.cos(a) + Fz[:, 1] * math.sin(a), nf], 1)), k=0.03)
    # the back of the chest: a riveted boiler hatch with vents and an exposed drive gear
    bk = Pc((0, 3.0, 0.4))
    nb = _n(Rc @ np.array([0, 1.0, 0.05]))
    Fb = _frame_z(nb)
    f.add(Box(bk, np.array([2.4, 2.8, 0.45]), 0.3, Fb), k=0.3)
    for x in (-2.0, 2.0):
        for y in (-2.4, -0.8, 0.8, 2.4):
            f.add(Sphere(bk + Fb @ np.array([x, y, 0.45]), rf(0.35)), k=0.03)
    for y in ((-1.6, -0.6, 0.4) if not config.FDM else ()):  # vents
        f.sub(Box(bk + Fb @ np.array([0, y, 0.55]), np.array([1.3, 0.18, 0.4]), 0.05, Fb), k=0.03)
    _gear(f, bk + Fb @ np.array([0, 1.6, 0.4]), nb, 1.0, rf)
    # fauld of bronze lames
    for j in range(3):
        c = J["pelvis"] + Rp @ np.array([0, -0.6, -0.4 - 1.0 * j]) * s
        f.add(Ellipsoid(c, np.array([3.4 + 0.2 * j, 2.4, config.fdm_pick(0.45, 0.6)]) * s, Rp), k=0.15)
    # ---- limbs: timber segments, bronze bands, gears at the joints
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        hp, kn, an = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
        f.add(Sphere(sh, 3.1), k=0.8)  # heavy shoulder block
        for j in range(3):  # layered bronze pauldron lames
            q = sh + np.array([sx * (0.5 + 0.5 * j), 0, 1.6 - 1.0 * j])
            Rl = Rc @ np.array([[math.cos(math.radians(sx * (20 + 14 * j))), 0, math.sin(math.radians(sx * (20 + 14 * j)))], [0, 1.0, 0],
                                [-math.sin(math.radians(sx * (20 + 14 * j))), 0, math.cos(math.radians(sx * (20 + 14 * j)))]])
            f.add(Ellipsoid(q, np.array([3.2 - 0.3 * j, 3.0, config.fdm_pick(0.6, 0.85)]), Rl), k=0.25)
            f.add(Sphere(q + Rl @ np.array([0, -2.4, 0.5]), rf(0.4)), k=0.03)
        _limb(f, sh, el, 2.0, 1.7, 2, rf)
        _limb(f, el, wr, 1.75, 1.5, 2, rf)
        _limb(f, hp, kn, 2.4, 2.0, 2, rf)
        _limb(f, kn, an, 2.0, 1.75, 2, rf)
        _gear(f, sh + np.array([sx * 2.2, 0, 0.3]), (sx * 1.0, 0, 0), 1.7, rf)
        _gear(f, el, _n(np.cross(el - sh, wr - el)) if np.linalg.norm(np.cross(el - sh, wr - el)) > 1e-3 else (1, 0, 0), 1.3, rf)
        _gear(f, kn + np.array([sx * 1.6, 0, 0]), (sx * 1.0, 0, 0), 1.5, rf)
        f.add(Sphere(kn, 2.1), k=0.4)
        # block feet with bronze toe caps
        tf = J[("toe", sx)]
        fc = np.array([an[0], an[1], Z(1.2)]) + tf * 1.4
        Rf = np.stack([np.cross(tf, (0, 0, 1)), tf, np.array([0, 0, 1.0])], 1)
        f.add(Box(fc, np.array([2.0, 3.0, 1.2]), 0.5, Rf), k=0.5)
        f.add(Ellipsoid(fc + tf * 2.6 + np.array([0, 0, -0.1]), (2.1, 1.1, 1.1), Rf), k=0.3)
        f.add(Cone(an + np.array([0, 0, 0.6]), fc + np.array([0, 0, 0.6]), 1.9, 1.9), k=0.5)
    # ---- head: squat domed helm with three eye slits
    Rh = J["Rh"]
    hc = J["head"] + Rh @ np.array([0, 0, -1.0])
    f.add(Cone(J["neck"] - np.array([0, 0, 1.5]), hc, 2.0, 2.0), k=0.5)
    f.add(Ellipsoid(hc, (2.6, 2.6, 2.6), Rh), k=0.5)
    f.add(Torus(hc + Rh @ np.array([0, 0, -0.4]), Rh @ np.array([0, 0, 1.0]), 2.65, config.fdm_pick(0.5, 0.65)), k=0.15)  # brim band
    f.add(Cone(hc + Rh @ np.array([0, -0.3, 2.3]), hc + Rh @ np.array([0, 2.4, 1.2]), 0.6, 0.4), k=0.2)  # crest ridge
    for x in (-1.0, 0.0, 1.0):  # three deep eye slits, a glowing lens recessed in each
        q = hc + Rh @ np.array([x, -2.4, 0.25 + (0.25 if x == 0 else 0)])
        f.sub(Box(q, np.array([config.fdm_pick(0.26, 0.35), 1.3, 0.6]), 0.08, Rh), k=config.fdm_pick(0.04, 0.12))
        if not config.FDM:
            f.add(Ellipsoid(q + Rh @ np.array([0, 0.55, 0]), (0.2, 0.25, 0.42), Rh), k=0.03)
    f.add(Ellipsoid(hc + Rh @ np.array([0, -2.0, 1.05]), (2.0, 0.6, config.fdm_pick(0.45, 0.6)), Rh), k=0.2)  # a heavy brow guard over the slits
    for sx in (-1, 1):  # curved horns sweeping out and forward from the helm's sides
        h0 = hc + Rh @ np.array([sx * 2.3, 0.2, 0.6])
        ho = bezier_tube_ops(h0, h0 + Rh @ np.array([sx * 2.0, 0.2, 1.0]), h0 + Rh @ np.array([sx * 2.6, -1.6, 2.6]), config.fdm_pick(0.75, 0.9), config.fdm_pick(rf(0.3), 0.55), n=10, k=0.25)
        f.apply_ops(ho[:1] + [(o, p_, 0.03) for o, p_, _ in ho[1:]])
        if not config.FDM:
            f.add(Torus(h0 + Rh @ np.array([sx * 0.25, 0, 0.05]), Rh @ np.array([sx * 1.0, 0, 0.4]), 0.75, 0.25), k=0.05)  # horn collar
    # ---- left hand: a flanged bronze maul-fist
    wr = J[("wrist", 1)]
    ax = _n(J[("hand", 1)] - J[("elbow", 1)])
    mc = wr + ax * 1.8
    f.add(Cone(wr, mc + ax * 1.2, 1.9, 2.1), k=0.4)
    for j in range(6):
        ang = 2 * math.pi * j / 6
        ref = _n(np.cross(ax, (0, 0, 1)))
        d = math.cos(ang) * ref + math.sin(ang) * np.cross(ax, ref)
        f.add(Box(mc + d * 2.0, np.array([0.4, 0.9, 1.4]), 0.15, np.stack([np.cross(ax, d), d, ax], 1)), k=0.1)
    # ---- the tower shield on the right arm, braced forward
    wl, el = J[("wrist", -1)], J[("elbow", -1)]
    sn = _n(np.array([-0.3, -1.0, 0.05]))
    sc = wl + sn * 1.8 + np.array([0.6, 0, -2.0])
    Fs = _frame_z(sn)
    sd = _n(np.cross(sn, (0, 0, 1)))
    Rs = np.stack([sd, np.cross(sn, sd), sn], 1)
    if Rs[:, 1][2] < 0:
        Rs[:, 1] = -Rs[:, 1]
        Rs[:, 0] = -Rs[:, 0]
    t_sh = 0.62
    for i in range(9):  # a curved face: vertical strips laid round an arc, the edges swept back
        x = -4.8 + 1.2 * i
        bend = 0.07 * x * x
        f.add(Box(sc + Rs @ np.array([x, 0, -bend]), np.array([0.7, 9.0, t_sh]), 0.3, Rs @ _ry_(-math.degrees(math.atan(0.14 * x)))), k=0.25)
    for sgn in (-1, 1):  # bronze rim down the edges and across top and bottom
        f.add(Cone(sc + Rs @ np.array([sgn * 5.2, -9.0, -1.8]), sc + Rs @ np.array([sgn * 5.2, 9.0, -1.8]), 0.7, 0.7), k=0.2)
        for i in range(5):
            x0, x1 = -5.2 + 2.6 * i, -5.2 + 2.6 * (i + 1)
            f.add(Cone(sc + Rs @ np.array([x0, sgn * 9.0, 0.6 - 0.07 * x0 * x0]), sc + Rs @ np.array([x1, sgn * 9.0, 0.6 - 0.07 * x1 * x1]), 0.65, 0.65), k=0.15)
    emb = sc + Rs @ np.array([0, 1.0, 0.6])
    f.add(Sphere(emb, 1.5), k=0.3)  # boss
    f.add(Torus(emb + Rs @ np.array([0, 0, -0.1]), Rs @ np.array([0, 0, 1.0]), 2.6, 0.38), k=0.1)  # emblem ring
    for j in range(8):  # a sunburst of rays round the boss
        a = 2 * math.pi * j / 8
        dv = Rs @ np.array([math.cos(a), math.sin(a), 0])
        f.add(Cone(emb + dv * 3.1 + Rs @ np.array([0, 0, -0.15]), emb + dv * (4.4 if j % 2 == 0 else 3.8) + Rs @ np.array([0, 0, -0.35]), 0.42, rf(0.3)), k=0.08)
    for x in (-3.9, 3.9):
        for y in (-7.0, -3.5, 4.5, 7.5):
            f.add(Sphere(sc + Rs @ np.array([x, y, 0.62 - 0.07 * x * x]), rf(0.42)), k=0.04)
    # battle damage: a notch hacked from the top edge, gouges across the face, a split strip
    f.sub(Box(sc + Rs @ np.array([2.6, 9.4, 0]), np.array([0.9, 1.4, 2.0]), 0.05, Rs @ _rz_(35)), k=0.05)
    for (x0, y0, x1, y1) in ((-3.5, -4.0, -0.8, -6.5), (1.4, -2.0, 3.6, -4.4), (-2.5, 5.5, -0.5, 3.6)):
        f.sub(Cone(sc + Rs @ np.array([x0, y0, 0.62 - 0.07 * x0 * x0 + 0.1]), sc + Rs @ np.array([x1, y1, 0.62 - 0.07 * x1 * x1 + 0.1]), 0.28, 0.18), k=0.04)
    f.sub(Box(sc + Rs @ np.array([-1.2, -7.8, 0.3]), np.array([0.14, 1.2, 1.2]), 0.02, Rs), k=0.02)
    # the arm strap: two bronze-buckled straps from the forearm to the shield's back, and a grip
    for t in (0.25, 0.7):
        q = el + (wl - el) * t
        back = sc + Rs @ np.array([1.0 + (t - 0.5) * 2, -2.0 + 4.0 * t, -0.9])
        f.add(Cone(q, back, 0.55, 0.55), k=0.2)
        f.add(Torus(q, _n(wl - el), 1.55, 0.35), k=0.05)
    f.add(Cone(wl, sc - sn * 0.4, 1.5, 1.5), k=0.5)  # the arm strap and grip into the shield
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=6.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(hc[2] + 2.6 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- temple dais: a carved step curving round the back of the base, an offering bowl, petals
    ri, ro, zt = 16.5, R_top - 0.8, Z(1.2)

    def step(X, Y, Zz):
        r = np.sqrt(X ** 2 + Y ** 2)
        ang = np.arctan2(Y, X)
        cut = np.maximum(np.sin(math.radians(25)) * np.abs(X) - np.cos(math.radians(25)) * Y, -Y + 3.0)  # only behind
        return np.maximum(np.maximum(np.maximum(r - ro, ri - r), np.maximum(Zz - zt, Z(-0.5) - Zz)), cut * 0.7 - 0.0 * ang)
    gops = [("add", Func(step, (-ro, 0, Z(-0.5)), (ro, ro, zt)), 0.25)]
    for a in np.linspace(math.radians(30), math.radians(150), 25):  # a bead moulding along the step's carved front edge
        q = np.array([ri * math.cos(a), ri * math.sin(a), zt - 0.35])
        gops.append(("add", Sphere(q, 0.42), 0.15))
    for a in np.linspace(math.radians(40), math.radians(140), 9):  # incised runes on the tread
        q = np.array([(ri + 2.6) * math.cos(a), (ri + 2.6) * math.sin(a), zt + 0.05])
        gops.append(("sub", Box(q, np.array([0.18, 0.7, 0.3]), 0.04, _rz_(math.degrees(a) + 25)), 0.03))
        gops.append(("sub", Box(q + np.array([0.3 * math.cos(a), 0.3 * math.sin(a), 0]), np.array([0.5, 0.15, 0.3]), 0.04, _rz_(math.degrees(a))), 0.03))
    bc = np.array([14.0, -11.5])
    def frustum(z0, z1, r0, r1):
        def fn(X, Y, Zz):
            t = np.clip((Zz - z0) / (z1 - z0), 0, 1)
            return np.maximum((np.sqrt((X - bc[0]) ** 2 + (Y - bc[1]) ** 2) - (r0 + (r1 - r0) * t)) * 0.85, np.maximum(z0 - Zz, Zz - z1))
        e = max(r0, r1)
        return Func(fn, (bc[0] - e, bc[1] - e, z0), (bc[0] + e, bc[1] + e, z1))
    gops += [("add", frustum(Z(-0.3), Z(1.4), 1.7, 1.1), 0.3),  # pedestal foot
             ("add", frustum(Z(1.4), Z(3.5), 1.9, 3.2), 0.4),  # the offering bowl
             ("sub", frustum(Z(2.3), Z(4.5), 1.3, config.fdm_pick(2.9, 2.6)), 0.15),
             ("add", Torus(np.r_[bc, Z(3.55)], (0, 0, 1), 3.0, config.fdm_pick(0.45, 0.6)), 0.12)]  # rolled lip
    for j in range(3):  # petals heaped in the bowl
        a = 2 * math.pi * j / 3
        gops.append(("add", Ellipsoid(np.r_[bc + 1.0 * np.array([math.cos(a), math.sin(a)]), Z(2.9)], (1.2, 0.75, 0.35), _rz_(math.degrees(a) + 40)), 0.1))
    for _ in range(9):  # petals strewn across the floor
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(9.0, 15.5)
        gops.append(("add", Ellipsoid((r * math.cos(a), r * math.sin(a), Z(0.2)), (1.25, 0.8, 0.32), _rz_(rng.uniform(0, 180))), 0.05))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    out = base + ground.to_manifold() + m_fig
    parts = out.decompose()
    return max(parts, key=lambda q: q.volume()) if len(parts) > 1 else out  # drop sealed voids inside the gears


def _ry_(deg):
    a = math.radians(deg)
    return np.array([[math.cos(a), 0, math.sin(a)], [0, 1.0, 0], [-math.sin(a), 0, math.cos(a)]])


def _rz_(deg):
    a = math.radians(deg)
    return np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1.0]])


def measure_height(m):
    """Crown of the helm above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shield_guardian.py",
#  "items": [
#   {"id": "detail:shield_guardian", "name": "Shield Guardian", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/shield_guardian.jpg", "hp": 142, "armor_class": 17, "challenge": 7.0, "stat_block": "Shield Guardian (SRD 5.1)", "engraved": "HP 142",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "damage": ["bludgeoning"],
#     "environment": ["laboratory", "ruins", "temple", "tomb", "urban"],
#     "features": ["amulet socket", "bronze bands", "domed helm", "gears", "timber body"],
#     "gear": ["amulet", "tower shield"],
#     "immunity": ["poison"],
#     "pose": ["guarding, shield braced"],
#     "race": ["shield guardian"],
#     "role": ["bodyguard"],
#     "weapons": ["fists"]}}
#  ]}
# ///
