"""Basilisk, Medium, 25 mm base: a squat, eight-legged reptile coiled on a rocky ledge, its forequarters
reared up and head thrust forward, jaws parted, fixing its prey with its petrifying gaze; behind it the
heavy tail sweeps round the base past what is left of the last adventurer who met its eyes: a stone
arm with a clenched fist, and a stone shield split across.

Body: the Giant Lizard's technique (`giant_lizard`): one seamless form swept along a Catmull-Rom
spline with a changing section, here stocky and short-necked with a heavy, blunt wedge head, and four
pairs of short, sprawling, muscled legs, each to a foot of five clawed toes. Skin: beaded scales laid
in rows that follow the body (`spinefur.spine_coords`), coarse knobbed osteoderms in bands across the
back, and a crest of tall, back-raked spines from the nape to the tail root, longest over the
shoulders. Head: a heavy horned brow over large, bulging, unlidded eyes (the gaze), a pair of swept
horns behind, jowl spikes, a jaw parted on rows of fangs, nostrils, and a short forked tongue.

Base (rocky): broken stone of a petrified victim: a forearm with a clenched fist and a cracked shield
with a boss, both chipped, plus rubble.

Engraved HP 52 (SRD 5.1 Basilisk).

Conventions: millimetres, Z up, the basilisk faces -Y, x > 0 is its left side.

Detail pass: the head a sharper wedge with a deep brow jutting over each eye, a jaw hinge line and a
jaw angle; the front legs bent out at the elbows under the reared chest; smaller, blended hip masses
(they bulged as humps); the stone forearm in a vambrace with rolled edges and straps, its fingers
curled; the body moved 1.2 mm back so the snout and tongue are no longer clipped at the rim. FDM:
no fangs, a narrower mouth cut, thicker vambrace edges, no broken elbow face, a tail no finer than
the nozzle.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.giant_lizard import catmull, frame_at
from detailed.mummy import Band
from detailed.spinefur import spine_coords

META = {"name": "Basilisk", "diam": 25.0, "size": "M", "height": 10.0, "color": (118, 128, 96)}
TAGS = {"category": "monster", "race": "basilisk", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite", "petrifying gaze"], "gear": ["petrified arm", "petrified shield"], "armor": "none",
        "features": ["eight legs", "spine crest", "horns", "bulging eyes", "beaded scales", "fangs", "long tail"],
        "pose": "reared forequarters, staring"}
CTRL = [(-0.2, -10.6, 5.6), (0.0, -9.0, 5.9), (0.3, -7.0, 5.4), (0.5, -4.8, 4.1), (0.5, -2.4, 3.0), (0.2, 0.2, 2.5),
        (-0.6, 2.8, 2.4), (-2.6, 5.4, 1.9), (-5.6, 6.6, 1.4), (-8.4, 5.4, 1.1), (-9.6, 2.4, 0.95), (-9.2, -0.8, 0.85),
        (-7.8, -3.4, 0.8)]
TOP = None


def profile(u):
    """Half-width and half-height at u (0 snout tip, 1 tail tip): stocky, short-necked, heavy head."""
    k = np.array([(0.0, 0.64, 0.58), (0.03, 0.86, 0.8), (0.07, 1.18, 1.0), (0.1, 1.5, 1.1), (0.13, 1.3, 1.05),  # a sharper wedge
                  (0.18, 1.55, 1.2), (0.26, 2.3, 1.55), (0.36, 2.45, 1.6), (0.46, 2.2, 1.45), (0.53, 1.65, 1.2),
                  (0.68, 0.95, 0.8), (0.85, 0.55, 0.5), (1.0, 0.26, 0.26)])
    lo = config.fdm_pick(0.0, 0.5)  # FDM: no tail tip finer than the nozzle
    return max(lo, float(np.interp(u, k[:, 0], k[:, 1]))), max(lo, float(np.interp(u, k[:, 0], k[:, 2])))


def build(seed=5252):
    global TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.075)
    rh, rf = config.r_haft, config.r_feature
    rng = np.random.default_rng(seed)
    pts, u = catmull([(x, y + 1.2, H + z) for x, y, z in CTRL], n=360)  # (shifted back: the snout clipped at the rim)
    tang = np.gradient(pts, axis=0)
    ops = []
    for i in range(0, len(pts), 2):
        w, hh = profile(u[i])
        Rm = frame_at(tang[i])
        ln = np.linalg.norm(tang[i]) * 1.8 + 0.2
        ops.append(("add", Ellipsoid(pts[i] - Rm[:, 2] * 0.2 * hh, (w, ln, hh), Rm), 0.35))
    ith = int(0.12 * (len(pts) - 1))  # throat: a loose dewlap fold
    ops.append(("add", Ellipsoid(pts[ith] - frame_at(tang[ith])[:, 2] * 0.85, (0.85, 1.3, 0.6), frame_at(tang[ith])), 0.4))
    # ---- four pairs of short sprawling legs
    legs = []
    for ui, sp, fw in ((0.2, 2.1, -0.9), (0.29, 2.5, -0.3), (0.38, 2.6, 0.3), (0.47, 2.6, 0.8)):
        i = int(ui * (len(pts) - 1))
        Rm = frame_at(tang[i])
        side_x, fwd = Rm[:, 0], Rm[:, 1]
        for sx in (-1, 1):
            hip = pts[i] + side_x * sx * profile(ui)[0] * 0.7 - Rm[:, 2] * 0.3
            foot = hip + side_x * sx * sp + fwd * fw
            foot[2] = H
            ankle = np.array([foot[0], foot[1], H + 0.62])
            if ui < 0.25:  # under the reared chest: the elbow bent out to the side, not a straight stilt
                knee = hip + side_x * sx * sp * 1.15 + fwd * fw * 0.35
                knee[2] = ankle[2] + (hip[2] - ankle[2]) * 0.55
                foot = foot - side_x * sx * 0.35
                ankle = np.array([foot[0], foot[1], H + 0.62])
            else:
                knee = hip + side_x * sx * sp * 0.8 + fwd * fw * 0.5 + np.array([0, 0, 0.55])
            r0 = 0.95 if ui < 0.25 else 1.05
            out = _n(knee - hip)
            ops.append(("add", Ellipsoid(hip + out * r0 * 0.3, (r0 * 0.82, r0 * 0.78, r0 * 0.62),
                                         frame_at(np.array([out[1], -out[0], 0.0]) * sx + 1e-6)), 0.9))  # blended, not a hump
            ops.append(("add", Cone(hip, knee, r0, r0 * 0.66), 0.55))
            ops.append(("add", Sphere(knee + np.array([0, 0, 0.05]), r0 * 0.64), 0.35))
            ops.append(("add", Cone(knee, ankle, r0 * 0.64, r0 * 0.42), 0.35))
            ops.append(("add", Ellipsoid(knee + (ankle - knee) * 0.3, (r0 * 0.6, r0 * 0.6, r0 * 0.72), frame_at(ankle - knee)), 0.35))
            legs.append((ankle, sx, side_x, fwd, ui))
    f = field_from_ops(ops, h, pad=2.4)
    # ---- skin: beaded scales in rows that follow the body
    n1 = Noise3(0.32, seed)
    if config.FDM:
        X, Y, Z = f.grid()
        band = np.abs(f.d) < 0.6
        f.d[band] = (f.d[band] + 0.07 * np.broadcast_to(n1(X, Y, Z), f.d.shape)[band]).astype(np.float32)
    else:
        band, j, P, arc, along, ang, r = spine_coords(f, pts, tang, 0.5)
        uu = j / (len(pts) - 1)
        p = np.interp(uu, [0.0, 0.12, 0.2, 0.5, 1.0], [0.3, 0.34, 0.42, 0.42, 0.3])
        row = np.floor(along / p)
        off = 0.5 * (row % 2)
        fa = along / p - row - 0.5
        fc = arc / p + off
        fc = fc - np.round(fc)
        bead = np.clip(1.0 - (fa * fa + fc * fc) * 3.2, 0.0, 1.0)
        nz = n1(P[:, 0], P[:, 1], P[:, 2])
        f.d[band] = (f.d[band] - 0.04 * bead + 0.02 + 0.02 * nz).astype(np.float32)
    # ---- feet: five clawed toes
    for ankle, sx, side_x, fwd, ui in legs:
        sole = np.array([ankle[0], ankle[1], H + 0.3])
        f.add(Ellipsoid(sole, (0.75, 0.75, 0.35)), k=0.25)
        base_dir = _n(side_x * sx * 0.55 - fwd * (0.8 if ui < 0.3 else 0.2))
        for k in range(5):
            a = math.radians(-60 + 120 * k / 4)
            d = _n(np.array([base_dir[0] * math.cos(a) - base_dir[1] * math.sin(a),
                             base_dir[0] * math.sin(a) + base_dir[1] * math.cos(a), 0]))
            tl = 0.9 + 0.5 * math.sin(math.pi * k / 4)
            p1 = sole + d * tl
            p1[2] = H + 0.25
            f.add(Cone(sole, p1, rh(0.32), rh(0.27)), k=0.12)
            p2 = p1 + d * 0.5
            p2[2] = H + 0.05
            f.add(Cone(p1, p2, rh(0.25), rf(0.12)), k=0.04)  # claw
    # ---- head: horned brow over bulging eyes, swept horns, jowl spikes, parted jaws, fangs, tongue
    ie = int(0.075 * (len(pts) - 1))
    Rh = frame_at(tang[ie])
    hx, hy, hz = Rh[:, 0], Rh[:, 1], Rh[:, 2]
    w, hh = profile(u[ie])
    for sx in (-1, 1):
        e = pts[ie] + hx * sx * (w - 0.2) + hz * 0.35
        f.add(Sphere(e, 0.58), k=0.1)  # bulging, unlidded eye
        f.sub(Ellipsoid(e + hx * sx * 0.5, (0.12, 0.22, 0.42), Rh), k=0.02)  # slit pupil
        f.add(Ellipsoid(e + hz * 0.45 - hy * 0.05 + hx * sx * 0.05, (0.68, 0.9, 0.34), Rh @ rot_matrix(0, sx * 12, 0)), k=0.12)  # deep brow ridge jutting over the eye
        for k in range(3):  # brow horns, small to large
            q = e + hz * 0.6 + hy * (0.4 + 0.45 * k) - hx * sx * 0.05
            f.add(Cone(q, q + hz * (0.45 + 0.15 * k) + hy * 0.35 + hx * sx * 0.15, rf(0.4), _tip(0.15)), k=0.08)
        ia = int(0.13 * (len(pts) - 1))
        ra = frame_at(tang[ia])
        hb = pts[ia] + ra[:, 0] * sx * (profile(u[ia])[0] * 0.75) + ra[:, 2] * 0.7
        f.add(Cone(hb, hb + ra[:, 1] * 2.4 + ra[:, 0] * sx * 0.8 + ra[:, 2] * 0.9, rf(0.45), _tip(0.12)), k=0.12)  # swept horn
        jw = pts[ia] + ra[:, 0] * sx * (profile(u[ia])[0] * 0.9) - ra[:, 2] * 0.6
        for k in range(2):  # jowl spikes
            q = jw + ra[:, 1] * 0.5 * k
            f.add(Cone(q, q + ra[:, 0] * sx * 0.65 + ra[:, 1] * 0.35 - ra[:, 2] * 0.2, rf(0.28), _tip(0.1)), k=0.05)
    # parted jaws: a wedge cut from the snout, fangs along both lips
    i0, i1 = 0, int(0.09 * (len(pts) - 1))
    m0, m1 = pts[i0] - hz * 0.15, pts[i1] - hz * 0.1
    f.sub(Cone(m0 - hy * 0.15, m1, config.fdm_pick(0.3, 0.22), 0.1), k=0.08)
    for k in range(5 if not config.FDM else 0):  # fangs (resin)
        t = 0.15 + 0.17 * k
        q = m0 + (m1 - m0) * t
        wi = profile(u[int(t * i1)])[0] * 0.8
        for sx in (-1, 1):
            f.add(Cone(q + hx * sx * wi + hz * 0.25, q + hx * sx * wi * 0.95 - hz * 0.2, rf(0.16), _tip(0.07)), k=0.03)
            f.add(Cone(q + hx * sx * wi * 0.9 - hz * 0.55, q + hx * sx * wi * 0.85 - hz * 0.12, rf(0.15), _tip(0.07)), k=0.03)
    for sx in (-1, 1):  # the jaw hinge: a line from the mouth corner back under the eye, and the jaw angle
        jc0 = m1 + hx * sx * profile(u[i1])[0] * 0.95 - hz * 0.05
        jc1 = pts[int(0.13 * (len(pts) - 1))] + hx * sx * profile(0.13)[0] * 0.92 - hz * 0.35
        f.sub(Cone(jc0, jc1, config.fdm_pick(0.1, 0.0) + 1e-3, config.fdm_pick(0.08, 0.0) + 1e-3), k=0.04)
        f.add(Ellipsoid(jc1 - hz * 0.25 + hy * 0.1, (0.4, 0.55, 0.45), Rh), k=0.2)
    for sx in (-1, 1):  # nostrils
        f.sub(Sphere(pts[3] + hx * sx * 0.38 + hz * 0.32, rf(0.14)), k=0.03)
    td = -_n(tang[0])
    t0 = pts[0] - hz * 0.25
    t1 = t0 + td * 0.75 - hz * 0.3
    f.add(Cone(t0, t1, rh(0.3), rh(0.28)), k=0.08)
    for sx in (-1, 1):
        f.add(Cone(t1, t1 + td * 0.4 + hx * sx * 0.25 - hz * 0.1, rh(0.2), rf(0.1)), k=0.05)
    # ---- crest of back-raked spines from the nape to the tail root, and knobbed osteoderm bands
    spines, knobs = [], []  # find every root first, so no ray lands on a spine already added
    for i in range(int(0.13 * len(pts)), int(0.62 * len(pts)), 5):
        Rm = frame_at(tang[i])
        p = f.surface_point(pts[i], Rm[:, 2], t_max=5.0)
        if p is not None:
            spines.append((p, Rm, 0.75 * max(0.0, 1.0 - abs(u[i] - 0.27) * 2.6) + 0.3))
    for i in range(int(0.2 * len(pts)), int(0.6 * len(pts)), 11):
        Rm = frame_at(tang[i])
        w, hh = profile(u[i])
        for x in (-0.7, -0.35, 0.35, 0.7):
            p = f.surface_point(pts[i] + Rm[:, 0] * x * w * 0.6, _n(Rm[:, 2] + Rm[:, 0] * x * 0.6), t_max=5.0)
            if p is not None:
                knobs.append((p, Rm))
    for p, Rm, ht in spines:
        f.add(Cone(p - Rm[:, 2] * 0.15, p + Rm[:, 2] * ht * 0.9 + Rm[:, 1] * ht * 0.55, rf(0.55), rf(0.24)), k=0.1)
    for p, Rm in knobs:
        f.add(Cone(p - Rm[:, 2] * 0.1, p + Rm[:, 2] * 0.35, rf(0.36), rf(0.2)), k=0.1)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    tp = f.surface_point(pts[int(0.27 * len(pts))], (0, 0, 1), t_max=6.0)
    TOP = float(tp[2] - H) if tp is not None else None
    m_body = f.to_manifold()
    # ---- petrified remains: a stone forearm with a clenched fist, a cracked shield, rubble
    nS = Noise3(0.6, seed + 9)
    stone = lambda X, Y, Z: 0.06 * nS(X, Y, Z)  # noqa: E731
    gops = []
    a0, a1 = np.array([7.6, 5.8, H + 0.7]), np.array([4.4, 3.4, H + 0.75])  # forearm, broken off at the elbow
    gops.append(("add", Displace(Cone(a0, a1, 0.95, 0.8), stone, 0.1), 0.0))
    fc = a1 + _n(a1 - a0) * 1.05 + np.array([0, 0, 0.1])
    fR = np.stack([_n(np.cross(a1 - a0, (0, 0, 1))), _n(a1 - a0), np.array([0, 0, 1.0])], 1)
    gops.append(("add", Displace(Ellipsoid(fc, (0.95, 1.05, 0.85), fR), stone, 0.1), 0.3))  # fist
    for k in range(4):  # curled fingers, each in two knuckled segments folding under the palm
        x = -0.6 + 0.4 * k
        k1 = fc + fR @ np.array([x, 0.75, 0.4])
        k2 = fc + fR @ np.array([x * 0.95, 1.25, -0.05])
        gops.append(("add", Sphere(k1, 0.34), 0.12))
        gops.append(("add", Cone(k1, k2, 0.3, 0.27), 0.08))
        gops.append(("add", Cone(k2, fc + fR @ np.array([x * 0.9, 0.8, -0.5]), 0.27, 0.25), 0.08))
    # a vambrace round the forearm, its rolled edges and straps turned to stone with it
    av = _n(a1 - a0)
    for t, rr_ in ((0.38, 1.06), (0.85, 0.98)):
        gops.append(("add", Torus(a0 + (a1 - a0) * t, av, rr_, config.fdm_pick(0.2, 0.36)), 0.05))  # rolled edge
    gops.append(("add", Cone(a0 + (a1 - a0) * 0.38, a0 + (a1 - a0) * 0.85, 1.03, 0.93), 0.1))  # the plate
    for t in (0.45, 0.65):
        gops.append(("add", Torus(a0 + (a1 - a0) * t, av, 1.06 - 0.12 * t, config.fdm_pick(0.12, 0.3)), 0.03))  # strap
    gops.append(("add", Cone(fc + fR @ np.array([-0.9, -0.2, 0.2]), fc + fR @ np.array([-0.5, 0.7, 0.45]), 0.4), 0.15))  # thumb
    if not config.FDM:
        gops.append(("sub", Sphere(a0 + _n(a0 - a1) * 0.55, 0.6), 0.15))  # broken face at the elbow
    sc = np.array([6.2, -6.0, H + 0.45])  # cracked shield lying face up, a boss in the middle
    gops.append(("add", Displace(Band(sc, (0, 0, 1), 2.9, 2.9, 0.5, rr=0.15), stone, 0.1), 0.0))  # flat disc
    gops.append(("add", Sphere(sc + np.array([0, 0, 0.35]), 0.85), 0.25))  # boss
    gops.append(("add", Torus(sc + np.array([0, 0, 0.32]), (0, 0, 1), 2.65, rf(0.2)), 0.05))  # rim
    pts_c = [sc + np.array([-2.8, 1.0, 0.4]), sc + np.array([-1.2, 0.3, 0.4]), sc + np.array([0.6, -0.5, 0.4]),
             sc + np.array([2.9, -1.4, 0.4])]
    for q0, q1 in zip(pts_c[:-1], pts_c[1:]):
        gops.append(("sub", Cone(q0, q1, 0.16), 0.03))  # the crack across it
    gops.append(("sub", Sphere(sc + np.array([2.3, 1.8, 0.3]), 0.7), 0.1))  # chipped rim
    for c, r in (((2.0, 8.6), 0.7), ((9.0, 1.6), 0.55), ((-2.6, -9.4), 0.6), ((3.4, -10.0), 0.45)):
        gops.append(("add", Displace(Ellipsoid((c[0], c[1], H + 0.15), (r * 1.2, r, r * 0.75),
                                               rot_matrix(0, 0, rng.uniform(0, 180))), stone, 0.1), 0.1))
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the shoulders above the base top (crest excluded)."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/basilisk.py",
#  "items": [
#   {"id": "detail:basilisk", "name": "Basilisk", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 10.0, "preview": "dnd-minis/previews/detail/basilisk.jpg", "hp": 52, "armor_class": 12, "challenge": 3.0, "stat_block": "Basilisk (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "poison"],
#     "environment": ["caves", "desert", "forest", "hills", "jungle", "mountain", "plane-of-earth", "ruins"],
#     "features": ["beaded scales", "bulging eyes", "eight legs", "fangs", "horns", "long tail", "spine crest"],
#     "gear": ["petrified arm", "petrified shield"],
#     "origin": ["greek", "roman"],
#     "pose": ["reared forequarters, staring"],
#     "race": ["basilisk"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "petrifying gaze"]}}
#  ]}
# ///
