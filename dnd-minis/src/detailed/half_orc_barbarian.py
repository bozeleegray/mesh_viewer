"""Half-Orc Barbarian (#25), Medium, 25 mm base: a muscular half-orc in a wide, aggressive stance (left foot
forward), a double-bitted greataxe raised overhead in both hands mid-swing: the left hand low near the butt,
the right hand above it, the haft rising over the right shoulder with the head poised to come down.

Head: the orc kit's prognathous face (heavy bossed brow with frown furrows, deep-set hooded eyes, broad flat
nose, massive jaw with a jutting lower lip) with two lower tusks; shorter, half-orc ears (a hollowed bowl,
a rolled rim, two notches, iron rings in the left ear). Mohawk: a crest of swept-back locks in strand groups
from the hairline to the crown, with a bound, twisted queue hanging onto the upper back. Scars as 0.15 mm
grooves: across the brow and cheek, the chest, the right upper arm and the left thigh.

Body: the orc kit's modelled musculature (trapezius, sternocleidomastoids, three-headed deltoids, pectorals
with a lower border and sternal furrow, serratus fingers, obliques, a rectus abdominis cut by tendinous
grooves and the linea alba, scapulae, erector spinae, lats; biceps, triceps, brachioradialis and flexor
mass); veins over the forearms and biceps; skin with low lumps and pores. The shoulders are lifted for the
raised arms.

Gear: a fur loincloth (front, back and side flaps of fur-textured hide with ragged hems) on a broad belt
with a skull buckle; a fur mantle over the left shoulder (a pelt dome over the deltoid and trapezius,
hanging fore and aft, a dangling paw with three claws on the chest) held by a strap across the chest to the
right hip; leather wraps spiralling round both forearms from the wrist toward the elbow; hide boots with
crossed bindings and rolled cuffs.

Greataxe: a double-bitted head (two symmetric crescent blades, lens-section with ground bevels, a few nicks)
on an oval socket with forged lips, short riveted langets, a long spiral leather grip under both hands and
an iron ferrule at the butt. The blades face forward and back, in the plane of the swing, inside the 25 mm
base disk. Rocky base.

Realism pass: the loincloth and mantle fur, ridged noise stretched downward that read as dripping wax, is the
Bugbear's strand fur (`StrandFur`): tiers of pointed locks lying down the hide, streaked with fine hair
strands along their lie (on FDM, the plain locks, lower). The skin's lumps and pores are halved, as the skin
read as warty rather than weathered.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Sphere, frame, rot_matrix
from detailed.biped import lerp, limb_ops, rays_points, rope_ops, strap, tube
from detailed.bugbear import Drape, StrandFur, _perp, grip_hand_ops
from detailed.canine import fur_pass
from detailed.canine import _n, _tip
from detailed.orc_warrior import CRANIUM, AxeBlade, ShellCap, SideDrape, arm_ops, boot_ops, ear_ops, head_ops, vein
from detailed.parts import skull_ops

META = {"name": "Half-Orc Barbarian", "diam": 25.0, "size": "M", "height": 33.0, "color": (126, 134, 108)}
TAGS = {"category": "hero", "race": "half-orc", "creature_type": "humanoid", "role": "barbarian",
        "weapons": ["greataxe"], "gear": ["belt", "forearm wraps"], "armor": "none", "features": ["mohawk", "tusks",
        "scars", "loincloth", "boots", "muscular"], "pose": "mid-swing"}
HEAD_TOP = None
INFO = {}

# symmetric crescent outline (a along the haft from the eye centre, b out along the blade)
CRESCENT = [(0.95, 0.6), (1.25, 1.6), (2.05, 2.85), (3.05, 4.1), (3.6, 4.85), (2.7, 5.2), (1.35, 5.4), (0.0, 5.45),
            (-1.35, 5.4), (-2.7, 5.2), (-3.6, 4.85), (-3.05, 4.1), (-2.05, 2.85), (-1.25, 1.6), (-0.95, 0.6)]


class _Bare:
    """Default region for canine.fur_pass that leaves the surface alone."""

    def value(self, P):
        return np.zeros(len(P))


def strand_fur(f, caps, flow, seed, width, length, amp, quiet=()):
    """Strand fur (realism pass): lock tiers along `flow`, streaked with fine hair strands, where the
    capsules apply; elsewhere the surface is left as it is."""
    fur_pass(f, [StrandFur(caps, flow, width, length, amp, seed, strand=0.24)], _Bare(), quiet=quiet, band=0.7)


def groove_scar(f, rays, r=0.15):
    """Scar cut as a groove of radius r along surface points hit by rays."""
    pts = []
    for p, nn in rays_points(f, rays, t_max=6.0):
        if not pts or np.linalg.norm(p - pts[-1]) < 2.2:
            pts.append(p)
    if len(pts) >= 2:
        tube(f, pts, r, k=0.04, op="sub")


def double_greataxe(f, B, T, fwd_hint, seed):
    """Haft from butt B to the eye centre T; two crescent blades along +-e, e being fwd_hint made
    perpendicular to the haft. Returns e."""
    B, T = np.asarray(B, float), np.asarray(T, float)
    d = _n(T - B)
    e = _perp(fwd_hint, d)
    nrm = np.cross(d, e)
    rh = config.r_haft(0.55)
    rf = config.r_feature
    L = float(np.linalg.norm(T - B))
    tube(f, [B, T + d * 1.45], [rh * 1.06, rh], k=0.05)  # haft
    f.add(Cone(T + d * 1.4, T + d * 1.65, rh * 0.95, rh * 0.75), k=0.06)  # haft end, proud of the eye
    f.add(Cone(B - d * 0.15, B + d * 0.9, rh + 0.2, rh + 0.16), k=0.05)  # iron ferrule
    f.add(Sphere(B - d * 0.25, rh + 0.12), k=0.1)
    for t in (0.25, 0.75):
        f.add(Cone(B + d * (0.9 * t - 0.06), B + d * (0.9 * t + 0.06), rh + 0.26), k=0.03)
    u_, v_, _w = frame(d)
    t0, t1 = 0.1, 0.55  # one long spiral leather grip under both hands
    n_turn = (t1 - t0) * L / 0.42
    ts = np.linspace(t0, t1, int(n_turn * 10) + 2)
    pts = [B + (T - B) * t + (rh + 0.02) * (math.cos(2 * math.pi * n_turn * (t - t0) / (t1 - t0)) * u_ +
                                             math.sin(2 * math.pi * n_turn * (t - t0) / (t1 - t0)) * v_) for t in ts]
    tube(f, pts, rf(0.17), k=0.04)
    for t in (t0, t1):
        p = B + (T - B) * t
        f.add(Cone(p - d * 0.12, p + d * 0.12, rh + 0.2), k=0.04)
    Mh = np.stack([e, nrm, d], 1)
    f.add(Box(T, (0.9, 0.8, 1.45), 0.35, Mh), k=0.12)  # oval socket
    for a in (-1.5, 1.4):
        f.add(Box(T + d * a, (0.98, 0.88, config.fdm_pick(0.3, 0.5)), 0.12, Mh), k=0.06)  # forged lips
    for s in (-1, 1):  # short riveted langets down the haft
        a0, a1 = T - d * 1.55 + nrm * s * rh * 0.9, T - d * 3.0 + nrm * s * rh * 0.9
        f.add(Box((a0 + a1) / 2, (0.36, config.fdm_pick(0.32, 0.55), 0.78), 0.12, np.stack([e, nrm * s, d], 1)), k=0.06)
        f.add(Sphere(lerp(a0, a1, 0.6) + nrm * s * 0.25, rf(0.2)), k=0.03)
    te = config.fdm_pick(0.62, 1.02)
    rng = np.random.default_rng(seed)
    for sg in (-1, 1):
        es = e * sg
        f.add(AxeBlade(T, d, es, np.cross(d, es), CRESCENT, config.fdm_pick(1.6, 1.75), config.fdm_pick(1.05, 1.25),
                       3.0, te, 0.22, seed + (sg > 0)), k=0.18)
        for a, b, r in ((1.9 * sg, 5.25, 0.24), (-0.5 * sg, 5.47, 0.28), (-2.4 * sg, 5.12, 0.2)):  # nicks
            f.sub(Sphere(T + d * a + es * (b + 0.12), r), k=0.04)
        if not config.FDM:  # forge scale pits
            for _ in range(6):
                a, b = rng.uniform(-2.0, 2.0), rng.uniform(1.6, 3.8)
                f.sub(Sphere(T + d * a + es * b + nrm * rng.choice((-1, 1)) * 0.78, 0.22), k=0.05)
    return e


def forearm_wrap(f, el, wr, seed, turns=3.0):
    """Leather strip spiralling round the forearm from the wrist toward the elbow, with a binding at each end."""
    ax = _n(wr - el)
    u = _n(np.cross(ax, (0.3, 0.2, 1.0)))
    v = np.cross(ax, u)
    rays = []
    for t in np.linspace(0, 1, int(turns * 10) + 1):
        a = 2 * math.pi * turns * t + seed
        rays.append((lerp(wr, el, 0.05 + 0.55 * t), math.cos(a) * u + math.sin(a) * v))
    strap(f, rays_points(f, rays, off=0.0, t_max=3.5), 0.62, 0.28)
    for t in (0.05, 0.62):
        c0 = lerp(wr, el, t)
        ring = rays_points(f, [(c0, math.cos(a) * u + math.sin(a) * v) for a in np.radians(np.arange(0, 360, 30))], t_max=3.5)
        strap(f, ring, 0.5, 0.3, closed=True)


# ------------------------------------------------------------------ model
def build(seed=25):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.112, 0.118))
    Z = lambda z: H + z + 1.8 * min(1.0, max(0.0, (z - 2.4) / 12.6))  # torso lifted over the straight-leg layout
    g = H + 0.05
    ops, det = [], []
    lean = rot_matrix(8, 0, 0)
    # ---- torso (the orc kit's muscle groups)
    ops += [("add", Ellipsoid((0, -0.1, Z(18.0)), (3.1, 2.25, 2.7)), 0.0),  # abdomen
            ("add", Ellipsoid((0, -0.35, Z(22.4)), (3.95, 2.65, 3.0), lean), 1.4),  # rib cage
            ("add", Ellipsoid((0, 0.4, Z(15.2)), (3.3, 2.25, 2.2)), 1.2),  # pelvis
            ("add", Cone((0, 0.0, Z(25.0)), (0, -1.3, H + 29.6), 1.8, 1.5), 0.8)]  # thick neck
    for sx in (-1, 1):
        ops += [("add", Cone((sx * 0.9, 0.6, Z(27.2)), (sx * 4.3, 0.0, Z(25.9)), 1.45, 0.95), 0.9),  # trapezius, shrugged
                ("add", Ellipsoid((sx * 1.7, 1.7, Z(23.8)), (1.9, 0.9, 2.6), rot_matrix(0, sx * 14, 0)), 0.8),  # upper back
                ("add", Ellipsoid((sx * 2.0, -2.3, Z(23.2)), (2.15, 1.0, 1.6), rot_matrix(8, -sx * 14, 0)), 0.55),  # pecs, stretched up
                ("add", Ellipsoid((sx * 3.3, 0.6, Z(21.2)), (1.25, 2.0, 3.3), rot_matrix(0, -sx * 16, 0)), 0.8),  # lats, stretched
                ("add", Ellipsoid((sx * 2.7, -0.7, Z(16.9)), (1.1, 1.65, 1.6)), 0.7)]  # obliques
        ops.append(("add", Cone((sx * 0.9, -1.3, H + 29.8), (sx * 0.45, -1.95, Z(25.5)), 0.45, 0.4), 0.3))  # sternocleidomastoids
        for z in (20.2, 21.2, 22.2):  # serratus fingers
            det.append(("add", Ellipsoid((sx * 3.5, -1.25, Z(z - 0.4 * (sx > 0))), (0.35, 0.55, 0.36), rot_matrix(0, 0, -sx * 35) @ rot_matrix(25, 0, 0)), 0.2))
        det.append(("add", Ellipsoid((sx * 0.72, -2.15, Z(17.4)), (0.66, 0.38, 2.4)), 0.35))  # rectus abdominis
        det.append(("add", Ellipsoid((sx * 2.1, 1.0, Z(24.6)), (1.25, 0.45, 1.25), rot_matrix(0, sx * 30, 0)), 0.35))  # scapulae, rotated up
        det.append(("add", Ellipsoid((sx * 0.75, 1.75, Z(19.0)), (0.6, 0.55, 3.4)), 0.4))  # erector spinae
        det.append(("sub", Cone((sx * 0.4, -3.1, Z(21.8)), (sx * 3.5, -2.3, Z(21.9)), 0.16), 0.12))  # lower border of the pecs
        det.append(("sub", Cone((sx * 3.2, -1.5, Z(16.5)), (sx * 0.9, -2.8, Z(13.7)), 0.15), 0.12))  # inguinal line
    for z in (16.55, 18.0, 19.45):  # tendinous intersections
        det.append(("sub", Cone((-1.35, -2.82, Z(z + 0.12)), (1.35, -2.82, Z(z - 0.12)), 0.13), 0.1))
    det.append(("sub", Cone((0, -2.82, Z(15.2)), (0, -2.87, Z(20.5)), 0.13), 0.1))  # linea alba
    det.append(("sub", Cone((0, -3.15, Z(21.0)), (0, -2.9, Z(24.4)), 0.17), 0.12))  # sternal furrow
    det.append(("sub", Cone((0, 2.6, Z(16.4)), (0, 2.75, Z(25.4)), 0.2), 0.14))  # spinal furrow
    head_c = np.array([0.0, -2.0, H + 31.4])
    head_R = rot_matrix(-6, 0, -8)  # chin up a little, turned toward the swing
    P = lambda q: head_c + head_R @ np.asarray(q, float)
    hb, hd, _orc_ears, _orc_rings, hair = head_ops(head_c, head_R)
    ops += hb
    det += hd
    ears, rings = [], []
    for sx in (-1, 1):  # shorter half-orc ears
        eo, er = ear_ops(P((sx * 1.9, 0.0, 0.15)), P((sx * 2.95, 0.85, 0.7)), head_R @ np.array([sx * 0.4, -1.0, 0.25]),
                         rings=2 if sx > 0 else 0)
        ears += eo
        rings += er
    # ---- legs: wide aggressive stance, left foot forward
    legs = {1: [(2.2, 0.3, Z(15.0)), (4.7, -1.9, Z(8.2)), (6.0, -2.4, Z(2.4))],
            -1: [(-2.2, 0.4, Z(15.0)), (-4.8, 0.9, Z(8.2)), (-6.0, 2.4, Z(2.4))]}
    boots = []
    for sx, J in legs.items():
        J = [np.array(j) for j in J]
        legs[sx] = J
        ops += limb_ops(J, [2.0, 1.42, 1.0], k=0.7)
        from detailed.canine import _basis
        th_b = _basis(J[1] - J[0], (0, -1, 0))
        ops.append(("add", Ellipsoid(lerp(J[0], J[1], 0.5) + np.array([0, -0.55, 0]), (1.55, 1.4, 2.8), th_b), 0.7))  # quadriceps
        ops.append(("add", Ellipsoid(lerp(J[0], J[1], 0.68) + np.array([sx * 0.55, -0.6, 0]), (0.95, 0.9, 1.4), th_b), 0.45))  # vastus medialis
        ops.append(("add", Ellipsoid(lerp(J[0], J[1], 0.45) + np.array([0, 0.5, 0]), (1.55, 1.4, 2.6), th_b), 0.7))  # hamstrings
        ops.append(("add", Ellipsoid(J[1] + np.array([0, -0.85, -0.25]), (0.65, 0.45, 0.6)), 0.3))  # kneecap
        ops.append(("add", Ellipsoid(lerp(J[1], J[2], 0.3) + np.array([0, 0.55, 0]), (1.3, 1.3, 1.9),
                                     _basis(J[2] - J[1], (0, -1, 0))), 0.55))  # calf
        bo, bd, bi = boot_ops(J[2], (0.2 * sx, -1.0, 0), s=1.15, ground=g)
        ops += bo
        det += bd
        boots.append(bi)
    # ---- arms raised, both hands on the haft above the head
    hand = {1: np.array([1.0, -3.0, H + 37.0]), -1: np.array([-0.8, -2.6, H + 38.4])}
    d = _n(hand[-1] - hand[1])
    B = hand[1] - d * 1.6
    T = B + d * 10.0
    rh = config.r_haft(0.55)
    elbows = {1: np.array([4.7, -2.1, H + 31.8]), -1: np.array([-4.4, -1.5, H + 32.9])}
    outs = {1: (0.35, -1.0, 0.25), -1: (-0.35, -1.0, 0.25)}
    arms, grips = {}, []
    for sx in (-1, 1):
        hc, elbow = hand[sx], elbows[sx]
        o = _perp(outs[sx], d)
        wrist = hc + o * (rh + 0.85) + _n(elbow - hc) * 1.15
        sh = np.array([sx * 4.8, -0.3, Z(25.4)])
        J = [sh, elbow, wrist]
        arms[sx] = J
        ops += arm_ops(J)
        grips.append((hc, o, elbow))
    # ---- field
    los, his = zip(*[p.bbox() for op, p, _k in ops if op == "add"])
    lo, hi = np.min(los, 0) - 2.0, np.max(his, 0) + 2.0
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    hi[2] = max(hi[2], T[2] + 7.5)
    f = Field(lo, hi, h)
    for op, p, k in ops:
        p.pad = max(p.pad, 6.0)
        f.apply(p, op, k)
    for op, p, k in det:
        f.apply(p, op, k)
    idx = np.nonzero(np.abs(f.d) < 0.6)  # skin: faint lumps and fine pores (realism pass: halved, the skin read as warty)
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    nA, nB = Noise3(1.4, seed), Noise3(0.32, seed + 1)
    pores = np.abs(nB(Pk[:, 0], Pk[:, 1], Pk[:, 2]))
    f.d[idx] = (f.d[idx] + 0.03 * nA(Pk[:, 0], Pk[:, 1], Pk[:, 2]) + 0.03 * np.clip(0.25 - pores, 0, None) / 0.25).astype(np.float32)
    for op, p, k in ears + hair:
        f.apply(p, op, k)
    for _tag, pts, r in rings:
        tube(f, pts, r, k=0.03)
    # ---- queue bound at the nape
    q0 = head_c + head_R @ np.array([0, 2.35, 0.6])
    qpath = [q0, q0 + np.array([0, 0.6, -0.9]), q0 + np.array([0.1, 0.8, -2.1]), q0 + np.array([0.25, 0.65, -3.3])]
    for op, p, k in rope_ops(qpath, 0.42, twist=2.4):
        f.apply(p, op, k)
    f.add(Cone(qpath[0], qpath[-1], 0.38, config.r_feature(0.3)), k=0.1)
    for t, r in ((0.35, 0.62), (0.95, 0.55)):
        p = lerp(qpath[0], qpath[1], t)
        ax = _n(qpath[1] - qpath[0])
        f.add(Cone(p - ax * 0.15, p + ax * 0.15, r), k=0.04)
    f.add(Cone(qpath[-1], qpath[-1] + np.array([0.05, -0.15, -0.7]), 0.33, _tip(0.18)), k=0.08)
    # ---- veins
    for sx, (S, E_, W) in arms.items():
        vein(f, lerp(E_, W, 0.1), W - E_, 0.8 * float(np.linalg.norm(W - E_)), (math.radians(-110 if sx < 0 else 70), 0.35), seed + 3 + sx)
        vein(f, lerp(S, E_, 0.35), E_ - S, 0.5 * float(np.linalg.norm(E_ - S)), (math.radians(90), 0.25), seed + 7 + sx, r=0.12)
    # ---- scars as 0.15 mm grooves: chest, right upper arm, left thigh
    groove_scar(f, [((0, -0.5, Z(22.2)), _n(v)) for v in ((-0.65, -1, 0.42), (-0.4, -1, 0.22), (-0.15, -1, 0.06), (0.1, -1, -0.1), (0.35, -1, -0.26))])
    groove_scar(f, [((0, -0.5, Z(20.6)), _n(v)) for v in ((0.4, -1, 0.3), (0.58, -1, 0.15), (0.75, -1, 0.0))])
    S, E_, _W = arms[-1]
    groove_scar(f, [(lerp(S, E_, t), _n((-1.0, -0.7, -0.2 + 0.8 * (t - 0.3)))) for t in (0.3, 0.42, 0.54, 0.66)])
    J = legs[1]
    groove_scar(f, [(lerp(J[0], J[1], t), _n((0.6, -1.0, 0.6 - 1.4 * (t - 0.35)))) for t in (0.35, 0.45, 0.55, 0.65)])
    # ---- leather wraps on the forearms
    for sx, (S, E_, W) in arms.items():
        forearm_wrap(f, E_, W, 1.3 + sx)
    # ---- boots: welt stitching, crossed bindings, rolled cuff
    for bi in boots:
        a = bi["ankle"]
        if not config.FDM:
            for p in bi["welt"]:
                f.sub(Sphere(p, 0.1), k=0.02)
        for s in (-1, 1):
            rays = []
            for t in np.linspace(0, 1, 13):
                ang = math.radians(s * 540 * t + (0 if s > 0 else 180))
                rays.append((a + np.array([0, 0, 0.1 + 3.0 * t]), (math.cos(ang), math.sin(ang), 0.0)))
            strap(f, rays_points(f, rays, off=0.0, t_max=3.5), 0.5, 0.3)
        ring = rays_points(f, [(a + np.array([0, 0, 3.55]), (math.cos(q), math.sin(q), 0.0)) for q in np.radians(np.arange(0, 360, 30))], t_max=3.5)
        rc = config.fdm_pick(0.42, 0.6)
        tube(f, [p + nn * (0.4 - rc) for p, nn in ring] + [ring[0][0] + ring[0][1] * (0.4 - rc)], rc, k=0.12)
    # ---- fur loincloth on a belt with a skull buckle
    th = config.fdm_pick(1.0, 1.55)
    f.add(Drape(0.0, 2.1, 2.6, -2.95, -3.85, Z(16.6), Z(9.2), th, seed + 40, lam=2.2, fold=0.42, phase=0.4), k=0.12)
    f.add(Drape(0.0, 2.4, 2.8, 3.1, 3.95, Z(16.6), Z(9.6), th, seed + 41, lam=2.5, fold=0.42, phase=1.7), k=0.12)
    for sx in (-1, 1):
        f.add(SideDrape(sx, 0.0, 1.5, 1.9, 2.95, 4.2, Z(16.3), Z(12.0), th, seed + 42 + sx, lam=2.2, fold=0.3, phase=0.9 * sx), k=0.12)
    caps = [((0, -3.4, Z(15.8)), (0, -3.8, Z(9.6)), 2.9), ((0, 3.5, Z(15.8)), (0, 3.9, Z(10.0)), 3.1),
            ((3.4, 0, Z(15.8)), (3.6, 0, Z(12.4)), 2.2), ((-3.4, 0, Z(15.8)), (-3.6, 0, Z(12.4)), 2.2)]
    caps = [(np.array(a, float), np.array(b, float), r) for a, b, r in caps]
    strand_fur(f, caps, (0, 0, -1.0), seed + 7, 0.45, 1.3, config.fdm_pick(0.17, 0.13),
               quiet=[(np.array([-6.0, 0, Z(9.0)]), np.array([6.0, 0, Z(9.0)]), 1.2)])
    belt = rays_points(f, [((0, 0.3, Z(16.5)), (math.cos(a), math.sin(a), -0.05)) for a in np.radians(np.arange(0, 360, 15))], off=0.1, t_max=7.0)
    strap(f, belt, 1.35, 0.5, closed=True, rivets=0)
    for op, p, k in skull_ops((0.0, -3.75, Z(16.3)), yaw=0, pitch=-5, scale=0.5, jaw=False):
        f.apply(p, op, k)
    # ---- fur mantle over the left shoulder, a paw hanging on the chest, strap to the right hip
    Sm = np.array([3.9, -0.3, Z(24.2)])
    tm = config.fdm_pick(1.0, 1.55)
    f.add(ShellCap(Sm, 2.9, tm, (0.35, 0, 1.0), 62), k=0.25)
    f.add(ShellCap(Sm + np.array([0, 0.3, -0.4]), 3.2, tm, (0.15, 0.85, 0.45), 48), k=0.3)  # hanging down the back
    f.add(ShellCap(Sm + np.array([0, -0.2, -0.4]), 3.2, tm, (0.1, -0.9, 0.35), 42), k=0.3)  # and over the pec
    paw0 = np.array([2.4, -3.35, Z(21.4)])
    paw1 = np.array([2.2, -3.55, Z(19.4)])
    f.add(Cone(paw0 + np.array([0.2, 0.3, 0.9]), paw1, 0.75, 0.62), k=0.25)  # foreleg of the pelt
    f.add(Ellipsoid(paw1 + np.array([0, -0.05, -0.35]), (0.85, 0.55, 0.6)), k=0.2)  # paw
    for j in (-1, 0, 1):  # three claws
        c0 = paw1 + np.array([0.42 * j, -0.25, -0.75])
        f.add(Cone(c0, c0 + np.array([0.05 * j, 0.25, -0.75]), config.r_feature(0.26), _tip(0.1)), k=0.06)
    caps_m = [(Sm + np.array([-0.6, 0, 1.2]), Sm + np.array([1.4, 0, 0.6]), 3.4),
              (Sm + np.array([-0.4, 1.8, -1.2]), Sm + np.array([-0.4, 2.4, -3.0]), 2.4),
              (paw0, paw1, 1.0)]
    strand_fur(f, caps_m, (0.25, 0, -1.0), seed + 9, 0.42, 1.15, config.fdm_pick(0.17, 0.13), quiet=[(head_c, head_c, 2.8)])
    rays = [(lerp((2.2, -0.6, Z(23.6)), (-3.4, -0.2, Z(16.8)), t), _n((0.0, -1.0, 0.25))) for t in np.linspace(0, 1, 9)]
    rays += [(lerp((-3.4, -0.2, Z(16.8)), (2.4, 0.4, Z(23.8)), t), _n((0.0, 1.0, 0.25))) for t in np.linspace(0.08, 1, 9)]
    strap(f, rays_points(f, rays, off=0.05), 0.95, 0.4, rivets=0)
    # ---- greataxe and hands
    double_greataxe(f, B, T, (0, -1.0, 0), seed + 50)
    INFO["axe_top"] = float(T[2] + 5.0 - H)
    for hc, o, elb in grips:
        hops, _claws = grip_hand_ops(hc, d, o, rh, a1=225.0, thumb_end=1)
        for op, p, k in hops:
            f.apply(p, op, k)
        u, v, w = frame(d, up=o)
        for kf in (range(4) if not config.FDM else ()):  # flat nails
            z = (kf - 1.5) * 0.86
            ae = math.radians(225.0)
            rr = rh + config.fdm_pick(0.42, 0.52) * 1.8
            nd = _n(math.cos(ae) * v + math.sin(ae) * u)
            p = hc + w * z + rr * nd
            f.add(Ellipsoid(p - nd * 0.1, (0.3, 0.25, 0.32), np.stack([w, nd, np.cross(w, nd)], 1)), k=0.05)
        el_dir = _perp(elb - hc, d)
        for kf in range(4):  # extensor tendons
            z = (kf - 1.5) * 0.86
            kn = hc + w * z + (rh + 0.6) * (math.cos(math.radians(-35)) * v + math.sin(math.radians(-35)) * u)
            f.add(Cone(hc + v * (rh + 1.35) + w * z * 0.55 + el_dir * 0.9, kn + v * 0.35, config.r_feature(0.15)), k=0.15)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    cz = head_c + head_R @ np.array(CRANIUM[0], float)
    ext = math.sqrt(sum((head_R[2, i] * r) ** 2 for i, r in enumerate(CRANIUM[1])))
    HEAD_TOP = float(cz[2] + ext - H)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the head (below the mohawk) above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/half_orc_barbarian.py",
#  "items": [
#   {"id": "detail:half_orc_barbarian", "name": "Half-Orc Barbarian", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/half_orc_barbarian.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["boots", "loincloth", "mohawk", "muscular", "scars", "tusks"],
#     "gear": ["belt", "forearm wraps"],
#     "pose": ["mid-swing"],
#     "race": ["half-orc"],
#     "role": ["barbarian"],
#     "weapons": ["greataxe"]}}
#  ]}
# ///
