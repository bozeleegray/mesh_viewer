"""Hydra, Large (on a 50 mm base), a squat, heavy reptile wading out of a marsh on four sprawling legs,
five serpentine necks rising from its shoulders and fanning out, each ending in a snapping dragon head:
the centre head high and roaring, two lunging low to either side, two craning back; the thick tail
drags behind through the reeds.

Body: the Giant Lizard's technique (`giant_lizard`): a seamless form swept along a Catmull-Rom spline
with a changing section, here short and barrel-bodied, with beaded scales in rows that follow the
body (`spinefur.spine_coords`), a low ridge of knobbed scutes down the spine and four short,
muscled, sprawling legs with five clawed toes. Necks: thick Bezier tubes from a heavy shoulder
collar, ringed with scale bands. Heads: the Young Dragon's (`young_dragon.head_ops` with its eye
details), built once in its own field in the kit's orientation, grown by 0.35 mm (final size) so the
teeth and frills stay printable at this scale, then posed as meshes (yawed, pitched, scaled 0.6) onto
each neck. The growth keeps the horn tips attached; the head keeps its largest component as a safeguard.

Detail pass (#746): the heads vary: jaw angles per head (roaring, snapping, hissing), three healed claw
scars cut across one cheek after the growth step so they stay crisp, and the fifth neck cut short in a
cauterised stump (a charred, puckered cap) with two small heads budding from it. Necks of varied
thickness with irregular scale bands and belly plates; a sagging belly; sealed pin-hole voids under the
hide filled (`_fill_voids`); a gentler FDM skin grain (the old one raised flakes over the soft flanks).

Base (earth): marsh mud with a still pool (a slumped mud bank round it, notched lily pads), reeds and cattails, a half-sunk shield and a skull.

Engraved HP 172 (SRD 5.1 Hydra).

Conventions: millimetres, Z up, the hydra faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy import ndimage

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.giant_lizard import catmull, frame_at
from detailed.mummy import Band
from detailed.otyugh import bezier
from detailed.parts import bezier_tube_ops, skull_ops
from detailed.spinefur import spine_coords
from detailed import young_dragon as yd

META = {"name": "Hydra", "diam": 50.0, "size": "L", "height": 34.0, "color": (92, 112, 96)}
TAGS = {"category": "monster", "race": "hydra", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["bites"], "gear": ["sunken shield", "skull"], "armor": "none",
        "features": ["five heads", "serpentine necks", "beaded scales", "claws", "tail", "marsh base"],
        "pose": "wading forward, heads fanned out"}
CTRL = [(0.0, -6.5, 8.0), (0.0, -3.0, 8.6), (0.0, 1.0, 8.4), (0.0, 5.0, 7.0), (0.6, 9.0, 4.4), (2.6, 13.0, 2.2),
        (6.0, 16.0, 1.2), (10.0, 16.6, 0.9)]
HEAD_TOP = None


def profile(u):
    k = np.array([(0.0, 4.4, 3.6), (0.12, 6.4, 4.8), (0.3, 7.0, 5.2), (0.45, 6.2, 4.6), (0.6, 3.6, 2.8),
                  (0.8, 1.9, 1.6), (1.0, 0.6, 0.6)])
    return float(np.interp(u, k[:, 0], k[:, 1])), float(np.interp(u, k[:, 0], k[:, 2]))


# (neck end offset from the shoulder collar, head yaw, head pitch)
NECKS = [((0.0, -9.0, 22.0), 0.0, -14.0),  # centre, high, roaring
         ((-9.0, -10.0, 8.0), -38.0, 18.0), ((9.0, -10.0, 8.6), 36.0, 14.0),  # lunging low to either side
         ((-10.5, -2.0, 17.0), -70.0, -4.0), ((10.5, -1.0, 16.0), 72.0, -2.0)]  # craning back and out
# per neck: thickness, which head (jaw angle variant), and its role
NECK_R = [1.18, 1.0, 0.94, 0.86, 1.06]
HEAD_OF = ["roar", "snap", "snap", "hiss", None]  # neck 4 ends in a cauterised stump regrowing two heads
JAWS = {"roar": 44.0, "snap": 30.0, "hiss": 14.0, "bud": 22.0}
SCARRED = 1  # the low left head carries three healed claw scars across its cheek and eye


def _fill_voids(f):
    """Fill sealed pin-hole voids: any outside region of the field that does not reach the grid edge.
    The skin texture and the head kit's growth-ring grooves can lift a few near-zero interior samples
    (at primitive seams) above zero, which would leave hollow specks under the surface."""
    lab, _ = ndimage.label(f.d > 0)
    edge = np.unique(np.concatenate([lab[0].ravel(), lab[-1].ravel(), lab[:, 0].ravel(), lab[:, -1].ravel(),
                                     lab[:, :, 0].ravel(), lab[:, :, -1].ravel()]))
    f.d[(lab > 0) & ~np.isin(lab, edge)] = -0.01
    return f


def build(seed=172):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.15, 0.17))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf, rh = config.r_feature, config.r_haft
    pts, u = catmull([(x, y, H + z) for x, y, z in CTRL], n=300)
    tang = np.gradient(pts, axis=0)
    ops = []
    for i in range(0, len(pts), 2):
        w, hh = profile(u[i])
        Rm = frame_at(tang[i])
        ops.append(("add", Ellipsoid(pts[i] - Rm[:, 2] * 0.2 * hh, (w, np.linalg.norm(tang[i]) * 1.8 + 0.3, hh), Rm), 0.8))
    collar = np.array([0.0, -6.6, Z(10.5)])
    ops.append(("add", Ellipsoid(collar, (6.0, 4.0, 4.2)), 1.5))  # heavy shoulder collar the necks rise from
    # ---- four short sprawling legs
    legs = []
    for ui, sp, fw in ((0.12, 4.2, -1.4), (0.45, 4.6, 1.0)):
        i = int(ui * (len(pts) - 1))
        Rm = frame_at(tang[i])
        sx_ax, fwd = Rm[:, 0], Rm[:, 1]
        for sx in (-1, 1):
            hip = pts[i] + sx_ax * sx * profile(ui)[0] * 0.7 - Rm[:, 2] * 1.0
            foot = hip + sx_ax * sx * sp + fwd * fw
            foot[2] = H
            knee = hip + sx_ax * sx * sp * 0.75 + fwd * fw * 0.5 + np.array([0, 0, 1.2])
            ankle = np.array([foot[0], foot[1], H + 1.1])
            r0 = 2.3
            ops += [("add", Cone(hip, knee, r0, r0 * 0.7), 1.0), ("add", Sphere(knee, r0 * 0.68), 0.6),
                    ("add", Cone(knee, ankle, r0 * 0.68, r0 * 0.48), 0.6)]
            legs.append((ankle, sx, sx_ax, fwd))
    # ---- necks: thick Bezier tubes from the collar
    neck_ends = []
    for k_, (off, yaw, pitch) in enumerate(NECKS):
        root = collar + np.array([off[0] * 0.25, -1.5, 1.5])
        end = collar + np.array(off)
        mid1 = root + np.array([off[0] * 0.25, off[1] * 0.2, off[2] * 0.55 + 2.0])
        mid2 = end + np.array([-off[0] * 0.15, 3.0, -2.0 if off[2] > 12 else 3.0])
        C = [bezier([root, mid1, mid2, end], t) for t in np.linspace(0, 1, 30)]
        rs = [NECK_R[k_] * (2.0 - 0.85 * t) for t in np.linspace(0, 1, 30)]
        if HEAD_OF[k_] is None:  # the stump neck is cut short
            C = [bezier([root, mid1, mid2, end], t) for t in np.linspace(0, 0.8, 30)]
        for i in range(29):
            ops.append(("add", Cone(C[i], C[i + 1], rs[i], rs[i + 1]), 0.5 if i == 0 else 0.15))
        neck_ends.append((C, rs, yaw, pitch))
    # break up the barrel: a sagging belly
    for ui, dz, w in ((0.18, -2.6, (4.6, 4.2, 2.6)), (0.36, -2.4, (4.4, 3.8, 2.4))):
        i = int(ui * (len(pts) - 1))
        ops.append(("add", Ellipsoid(pts[i] + np.array([0, 0, dz]), w), 1.2))
    f = field_from_ops(ops, h, pad=2.0)
    # ---- skin: beaded scales along the body
    n1 = Noise3(0.4, seed)
    if config.FDM:
        X, Y, Zg = f.grid()
        band = np.abs(f.d) < 0.6
        # a gentle, broad grain: stronger noise raised flakes over the soft smooth-union flanks
        nf = Noise3(0.7, seed + 3)
        f.d[band] = (f.d[band] + 0.04 * np.broadcast_to(nf(X, Y, Zg), f.d.shape)[band]).astype(np.float32)
    else:
        band, j, P, arc, along, ang, r = spine_coords(f, pts, tang, 0.6)
        p = 0.6
        row = np.floor(along / p)
        fa = along / p - row - 0.5
        fc = arc / p + 0.5 * (row % 2)
        fc = fc - np.round(fc)
        bead = np.clip(1.0 - (fa * fa + fc * fc) * 3.2, 0.0, 1.0)
        f.d[band] = (f.d[band] - 0.05 * bead + 0.025 + 0.03 * n1(P[:, 0], P[:, 1], P[:, 2])).astype(np.float32)
    # scale bands round the necks
    for k_, (C, rs, yaw, pitch) in enumerate(neck_ends):
        i = 3
        while i < 27:  # scale bands, irregularly spaced (the belly plates ride over them in front)
            tg = _n(C[i + 1] - C[i - 1])
            f.sub(Torus(C[i], tg, rs[i] + 0.06, 0.15), k=0.05)
            i += int(rng.integers(2, 4))
        for i in range(2, 28, 2):  # belly plates down the front of each neck
            tg = _n(C[i + 1] - C[i - 1])
            fr = np.array([0, -1.0, -0.5])
            fr = _n(fr - tg * (fr @ tg))
            M = np.stack([_n(np.cross(tg, fr)), tg, fr], 1)
            f.add(Ellipsoid(C[i] + fr * rs[i] * 0.78, (rs[i] * 0.72, 0.62, rs[i] * 0.32), M), k=0.1)
    # spine ridge of knobbed scutes (roots first)
    knobs = []
    for i in range(int(0.08 * len(pts)), int(0.85 * len(pts)), 6):
        Rm = frame_at(tang[i])
        q = f.surface_point(pts[i], Rm[:, 2], t_max=8.0)
        if q is not None:
            knobs.append((q, Rm, 0.9 * (1 - u[i]) + 0.4))
    for q, Rm, s in knobs:
        f.add(Cone(q - Rm[:, 2] * 0.2, q + Rm[:, 2] * s + Rm[:, 1] * 0.2, rf(0.55 * s + 0.15), rf(0.2)), k=0.12)
    # feet with five clawed toes
    for ankle, sx, sx_ax, fwd in legs:
        sole = np.array([ankle[0], ankle[1], H + 0.45])
        f.add(Ellipsoid(sole, (1.6, 1.6, 0.6)), k=0.3)
        bd = _n(sx_ax * sx * 0.5 - fwd * 0.8)
        for k_ in range(5):
            a = math.radians(-60 + 30 * k_)
            d = _n(np.array([bd[0] * math.cos(a) - bd[1] * math.sin(a), bd[0] * math.sin(a) + bd[1] * math.cos(a), 0]))
            p1 = sole + d * 1.8
            p1[2] = H + 0.35
            f.add(Cone(sole, p1, rh(0.5), rh(0.42)), k=0.15)
            p2 = p1 + d * 0.8
            p2[2] = H + 0.05
            f.add(Cone(p1, p2, rh(0.4), rf(0.14)), k=0.05)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(pts[int(0.25 * len(pts))], (0, 0, 1), t_max=10.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    _fill_voids(f)
    m_body = f.to_manifold()
    # ---- the heads: one Young Dragon head, built once in the kit's orientation, posed as meshes
    hs = 0.6

    def make_head(jaw, scale, grow, scars=False):
        hb, hd, info = yd.head_ops(np.zeros(3), rot_matrix(10, 0, 0), jaw_open=jaw)
        los, his = zip(*[p.bbox() for op, p, _k in hb + hd if op == "add"])
        hf = Field(np.min(los, 0) - 0.8, np.max(his, 0) + 0.8, config.vox(0.17))  # coarse: it is scaled down
        hf.apply_ops(hb)
        for op, p, k in hd:
            hf.apply(p, op, k)
        yd.eye_details(hf, info)
        hf.d = (hf.d - grow / scale).astype(np.float32)  # grow so teeth and frills stay printable when scaled down
        if scars:  # three healed claw rakes across the left cheek and brow, cut after the growth so they stay crisp
            Rk = rot_matrix(10, 0, 0)
            for j in range(3):
                a = Rk @ np.array([2.4, 0.2 - 0.8 * j, 1.6 - 0.15 * j])
                b = Rk @ np.array([2.4, -2.6 - 0.8 * j, -1.2 - 0.15 * j])
                pa = hf.surface_point(a * np.array([0.0, 1, 1]), (1, 0, 0), t_max=4.0)
                pb = hf.surface_point(b * np.array([0.0, 1, 1]), (1, 0, 0), t_max=4.0)
                if pa is not None and pb is not None:
                    hf.sub(Cone(pa, pb, 0.34, 0.26), k=0.12)
                    hf.add(Cone(pa + np.array([0.12, 0.25, 0.1]), pb + np.array([0.12, 0.25, 0.1]), 0.2, 0.16), k=0.15)  # welted edge
        _fill_voids(hf)
        return max(hf.to_manifold().decompose(), key=lambda m: m.volume())  # safeguard (one component)

    heads = {}
    for k_, (C, rs, yaw, pitch) in enumerate(neck_ends):
        kind = HEAD_OF[k_]
        end, d = C[-1], _n(C[-1] - C[-4])
        if kind is None:
            # cauterised stump: a charred, puckered cap where a head was burned off, two new heads budding from it
            cap = end + d * 0.3
            sops = [("add", Sphere(cap, rs[-1] * 1.08), 0.0)]
            for j in range(7):
                a = 2 * math.pi * j / 7
                e1 = _n(np.cross(d, (0, 0, 1)))
                e2 = np.cross(d, e1)
                q = cap + d * rs[-1] * 0.75 + (e1 * math.cos(a) + e2 * math.sin(a)) * rs[-1] * 0.55
                sops.append(("add", Sphere(q, 0.45), 0.25))  # puckered scar lobes
            sf = field_from_ops(sops, config.vox(0.1), pad=0.6)
            Xs, Ys, Zs = sf.grid()
            sf.d = (sf.d + 0.06 * Noise3(0.18, seed + 9)(Xs, Ys, Zs)).astype(np.float32)
            m_body = m_body + _fill_voids(sf).to_manifold()
            if "bud" not in heads:
                heads["bud"] = make_head(JAWS["bud"], 0.34, 0.26)
            e1 = _n(np.cross(d, (0, 0, 1)))
            for sgn, yw, pt in ((1, yaw - 30.0, -20.0), (-1, yaw + 35.0, 4.0)):
                b0 = cap + e1 * sgn * rs[-1] * 0.45
                b1 = b0 + _n(d + e1 * sgn * 0.9 + np.array([0, 0, 0.5 + 0.3 * sgn])) * 3.4
                bops = bezier_tube_ops(b0, (b0 + b1) / 2 + np.array([0, 0, 0.8]), b1, 0.72, 0.5, n=10, k=0.15)
                m_body = m_body + _fill_voids(field_from_ops(bops, config.vox(0.1), pad=0.6)).to_manifold()
                hm = heads["bud"].rotate((pt, 0.0, 0.0)).rotate((0.0, 0.0, yw)).scale((0.34, 0.34, 0.34))
                bd = _n(b1 - (b0 + b1) / 2)
                m_body = m_body + hm.translate(tuple(b1 + bd * 0.25))
            continue
        key = (kind, k_ == SCARRED)
        if key not in heads:
            heads[key] = make_head(JAWS[kind], hs, 0.35, scars=(k_ == SCARRED))
        hm = heads[key].rotate((pitch, 0.0, 0.0)).rotate((0.0, 0.0, yaw)).scale((hs, hs, hs))
        m_body = m_body + hm.translate(tuple(end + d * 0.6 + np.array([0, 0, 0.3])))
    # ---- marsh
    Rp = rot_matrix(0, 0, -25)
    pc = np.array([13.0, -11.5, Z(0.1)])
    gops = [("add", Ellipsoid(pc, (7.2, 5.0, 0.5), Rp), 0.0)]  # still pool, its surface flat and glassy
    for j in range(22):  # a slumped mud bank round it
        a = 2 * math.pi * j / 22 + rng.uniform(-0.08, 0.08)
        q = pc + Rp @ np.array([7.4 * math.cos(a), 5.2 * math.sin(a), 0.1])
        if np.hypot(q[0], q[1]) < R_top - 1.5:
            gops.append(("add", Ellipsoid(q, (1.3, 1.0, rng.uniform(0.55, 0.85)), rot_matrix(0, 0, math.degrees(a))), 0.5))
    for q, r_ in (((11.5, -9.5), 1.3), ((15.5, -13.0), 1.0), ((13.6, -15.0), 0.8)):  # lily pads, each notched
        gops.append(("add", Ellipsoid((q[0], q[1], Z(0.62)), (r_, r_, 0.18)), 0.15))
    for cx, cy, n in ((-16.0, 8.0, 8), (15.0, 8.0, 7), (-4.0, 19.0, 7), (-18.0, -7.0, 6)):
        for j in range(n):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 1.4)
            p0 = np.array([cx + r * math.cos(a), cy + r * math.sin(a), Z(-0.2)])
            lean = _n(np.array([rng.uniform(-0.25, 0.25), rng.uniform(-0.25, 0.25), 1.0]))
            p2 = p0 + lean * rng.uniform(4.0, 8.0)
            gops += bezier_tube_ops(p0, (p0 + p2) / 2 + np.array([0.2, 0, 0]), p2, rf(0.42), rf(0.3), n=6, k=0.1)
            if j % 3 == 0:
                gops.append(("add", Cone(p2 - lean * 0.4, p2 + lean * 1.6, 0.6, 0.55), 0.2))
    gops.append(("add", Band((-9.0, -16.0, Z(0.5)), _n(np.array([0.3, -0.2, 1.0])), 2.6, 2.6, 0.45, rr=0.15), 0.0))  # sunken shield
    gops.append(("add", Sphere((-9.0, -16.0, Z(0.8)), 0.8), 0.2))  # its boss
    gops += skull_ops((5.0, -19.0, Z(1.0)), yaw=-20, pitch=-15, scale=1.0)
    ground = field_from_ops(gops, config.vox(0.1), pad=0.6)
    for q, r_ in (((11.5, -9.5), 1.3), ((15.5, -13.0), 1.0), ((13.6, -15.0), 0.8)):
        ground.sub(Cone((q[0], q[1], Z(0.9)), (q[0] + r_ * 1.1, q[1] - r_ * 0.2, Z(0.9)), 0.12, 0.3), k=0.0)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + _fill_voids(ground).to_manifold() + m_body


def measure_height(m):
    """Top of the back above the base top (necks and heads excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hydra.py",
#  "items": [
#   {"id": "detail:hydra", "name": "Hydra", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/hydra.jpg", "hp": 172, "armor_class": 15, "challenge": 8.0, "stat_block": "Hydra (SRD 5.1)", "engraved": "HP 172",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["caves", "plane-of-water", "swamp", "water"],
#     "features": ["beaded scales", "claws", "five heads", "marsh base", "serpentine necks", "tail"],
#     "gear": ["skull", "sunken shield"],
#     "origin": ["greek", "roman"],
#     "pose": ["wading forward, heads fanned out"],
#     "race": ["hydra"],
#     "role": ["brute"],
#     "weapons": ["bites"]}}
#  ]}
# ///
