"""Bulette, Large, 50 mm base: the armoured "land shark" bursting up out of the ground, its forequarters
heaving clear of a crater of broken earth, the jaws gaping skyward, the dorsal crest raised, the
heavy clawed forelegs flung out to either side; the back of the body and the hind legs are still
under the churned soil, which heaves up in slabs and clods behind it.

Body: a wedge-headed, barrel-bodied form swept along a curve (the head high and forward, the
body plunging back down into the ground) under a carapace of overlapping armour plates (thick,
bevelled scutes laid in rows over the back and sides, each a rounded slab with a raised edge),
softer folded hide on the belly and in the joints. The raised dorsal crest is a fan of stiff plates
along the spine behind the head. Head: a heavy beaked upper jaw and a lower jaw dropped wide, rows of
blunt crushing teeth, small eyes deep under armoured brow plates. Forelegs: thick, plated, with
three huge digging claws.

Base (earth): the crater rim of upturned slabs and clods, a scatter of stones and a broken fence
post with a rail, for the farmstead it came up under.

Engraved HP 94 (SRD 5.1 Bulette).

Conventions: millimetres, Z up, the bulette faces -Y, x > 0 is its left side.

Detail pass: scutes varied in size, shingled (rear edges proud) with a bevelled crown; a dorsal crest
of separate tapered plates raked progressively back; a beaked upper lip, heavier brow plates and
nostril slits (it read frog-like); plates down the forelegs and an elbow spur; ventral plates over the
throat banding; a raised rim of heaved soil round the crater.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import _n, _tip
from detailed.giant_lizard import catmull, frame_at

META = {"name": "Bulette", "diam": 50.0, "size": "L", "height": 32.0, "color": (120, 112, 96)}
TAGS = {"category": "monster", "race": "bulette", "creature_type": "monstrosity", "role": "burrowing predator",
        "weapons": ["bite", "claws"], "gear": ["fence post"], "armor": "none",
        "features": ["armour plates", "dorsal crest", "gaping jaws", "digging claws", "erupting from the ground"],
        "pose": "bursting out of the ground, jaws to the sky"}
# spine from the snout tip back and down into the ground
CTRL = [(0.0, -19.5, 25.5), (0.0, -16.5, 23.5), (0.0, -12.5, 20.5), (0.0, -7.5, 16.5), (0.0, -2.5, 12.0),
        (0.0, 2.5, 7.5), (0.0, 8.0, 3.0), (0.0, 13.0, -1.0), (0.0, 16.0, -4.0)]
HEAD_TOP = None


def profile(u):
    """Half-width, half-height of the section at u (0 snout, 1 buried end)."""
    k = np.array([(0.0, 2.8, 1.5), (0.06, 3.9, 2.4), (0.14, 4.6, 3.6), (0.22, 5.4, 4.2), (0.34, 7.6, 5.8),
                  (0.5, 8.4, 6.4), (0.7, 8.0, 6.0), (1.0, 7.0, 5.4)])
    return float(np.interp(u, k[:, 0], k[:, 1])), float(np.interp(u, k[:, 0], k[:, 2]))


def build(seed=9494):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.13)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pts, u = catmull([(x, y, H + z) for x, y, z in CTRL], n=260)
    tang = np.gradient(pts, axis=0)
    ops = []
    for i in range(0, len(pts), 2):
        w, hh = profile(u[i])
        Rm = frame_at(tang[i])
        ops.append(("add", Ellipsoid(pts[i], (w, np.linalg.norm(tang[i]) * 1.8 + 0.3, hh), Rm), 1.0))
    # ---- jaws: the upper jaw a heavy beak; the lower jaw dropped wide
    i0 = 0
    Rh = frame_at(tang[8])
    hx, hy, hz = Rh[:, 0], Rh[:, 1], Rh[:, 2]
    snout = pts[i0]
    hinge = pts[int(0.16 * len(pts))] - hz * 1.4
    jaw_dir = _n(np.array([0, -1.0, -0.42]))  # the lower jaw swung down and forward, the gape a wide V
    jaw_tip = hinge + jaw_dir * 9.0
    Rj = frame_at(jaw_tip - hinge)
    ops.append(("add", Ellipsoid(hinge + (jaw_tip - hinge) * 0.45, (4.4, 5.6, 1.5), Rj), 1.0))  # broad, flat lower jaw
    ops.append(("add", Ellipsoid(jaw_tip - (jaw_tip - hinge) * 0.12, (3.4, 1.8, 1.4), Rj), 0.8))  # its blunt chin
    # ---- forelegs flung out, plated, three digging claws each
    legs = []
    ish = int(0.36 * len(pts))
    Rs = frame_at(tang[ish])
    for sx in (-1, 1):
        sh = pts[ish] + Rs[:, 0] * sx * 6.4 - Rs[:, 2] * 1.5
        el = sh + np.array([sx * 4.6, -2.2, -2.6])
        wr = el + np.array([sx * 1.6, -2.4, -4.2])  # kept inside the base so the claws are not clipped
        wr[2] = max(wr[2], Z(3.6))  # forefeet flung out, clear of the ground
        ops.append(("add", Cone(sh, el, 3.4, 2.7), 1.2))
        ops.append(("add", Cone(el, wr, 2.6, 2.0), 0.8))
        ops.append(("add", Ellipsoid(wr + np.array([sx * 0.6, -0.8, -0.4]), (2.4, 2.6, 1.4)), 0.7))  # broad forefoot
        legs.append((sh, el, wr, sx))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(36.0)), h)
    f.apply_ops(ops)
    # mouth: carve the gape between the jaws
    gape = [(snout + jaw_tip) / 2 - hy * 1.0, hinge + np.array([0, -1.5, 0.2])]
    f.sub(Cone(gape[0], gape[1], 2.2, 2.0), k=0.8)  # the gape between the jaws
    # ---- armour plates over the back and sides: rounded bevelled scutes in rows (roots found first)
    plates = []
    for i in range(int(0.08 * len(pts)), int(0.78 * len(pts)), 7):
        Rm = frame_at(tang[i])
        w, hh = profile(u[i])
        for a in np.radians(np.arange(-75, 76, 25) + (12 if (i // 7) % 2 else 0)):
            d = _n(Rm[:, 2] * math.cos(a) + Rm[:, 0] * math.sin(a))
            p = f.surface_point(pts[i], d, t_max=14.0)
            if p is not None and p[2] > Z(0.6):
                plates.append((p, d, Rm[:, 1], (1.5 + 0.6 * (w / 8.4)) * rng.uniform(0.78, 1.25)))
    # ventral plates across the throat and belly, over the banding of the swept body
    for i in range(int(0.12 * len(pts)), int(0.55 * len(pts)), 6):
        Rm = frame_at(tang[i])
        p = f.surface_point(pts[i], -Rm[:, 2], t_max=12.0)
        if p is not None and p[2] > Z(1.0):
            w, hh = profile(u[i])
            f.add(Ellipsoid(p + Rm[:, 2] * config.fdm_pick(0.2, 0.35), (w * 0.62, 1.1, config.fdm_pick(0.5, 0.8)), Rm), k=config.fdm_pick(0.3, 0.5))
    for p, d, along, r in plates:
        sd = _n(np.cross(d, along))
        back = _n(np.cross(sd, d))  # toward the tail along the surface
        # shingled: each scute tipped so its rear edge stands proud over the next one behind
        tilt = 0.22
        nn = _n(d + back * tilt)
        M = np.stack([sd, _n(np.cross(sd, nn)), nn], 1)
        c = p - d * 0.15 - back * 0.25
        f.add(Ellipsoid(c, (r * 1.15, r * 1.08, 0.85), M), k=0.25)  # the scute, sunk into the hide
        f.add(Ellipsoid(c + nn * 0.35 - back * 0.1, (r * 0.72, r * 0.68, 0.6), M), k=0.12)  # its bevelled crown
    # ---- dorsal crest: a fan of stiff plates along the spine behind the head
    crest = []
    for k_, t in enumerate(np.linspace(0.16, 0.34, 7)):
        i = int(t * len(pts))
        Rm = frame_at(tang[i])
        p = f.surface_point(pts[i], Rm[:, 2], t_max=12.0)
        if p is not None:
            crest.append((p, Rm, 3.6 * math.sin(math.pi * (k_ + 1) / 8) + 1.0))
    for k_, (p, Rm, ht) in enumerate(crest):  # a fan of separate tapered plates, raked further back toward the tail
        rake = 0.2 + 0.12 * k_
        top = p + Rm[:, 2] * ht + Rm[:, 1] * ht * rake
        ax = _n(top - p)
        M = np.stack([Rm[:, 0], _n(np.cross(ax, Rm[:, 0])), ax], 1)
        f.add(Ellipsoid(p + ax * ht * 0.42, (config.fdm_pick(0.42, 0.55), 1.15, ht * 0.62), M), k=0.2)  # blade, tapering to its tip
        f.add(Ellipsoid(p + ax * 0.2, (0.9, 1.4, 0.8), M), k=0.3)  # its socket in the hide
    # ---- the head: armoured brow plates, small deep eyes, blunt crushing teeth
    ie = int(0.1 * len(pts))
    Re = frame_at(tang[ie])
    w, hh = profile(u[ie])
    for sx in (-1, 1):
        e = pts[ie] + Re[:, 0] * sx * (w - 0.5) + Re[:, 2] * 0.9
        f.sub(Sphere(e, 0.9), k=0.2)
        f.add(Sphere(e - Re[:, 0] * sx * 0.35, 0.6), k=0.1)  # eye, deep in its socket
        f.add(Ellipsoid(e + Re[:, 2] * 0.85 + Re[:, 1] * 0.1 - Re[:, 0] * sx * 0.1, (2.0, 2.3, 0.85), Re @ rot_matrix(0, -sx * 12, 0)), k=0.3)  # heavy brow plate
    # a beaked upper lip: the snout hooked down at its tip, and two nostril slits on top
    f.add(Cone(snout + hz * 0.6 - hy * 0.4, snout - hz * 1.6 - hy * 1.2, 1.8, 0.7), k=0.6)
    for sx in (-1, 1):
        ns = snout + hx * sx * 1.0 + hz * 1.0 + hy * 1.6
        f.sub(Ellipsoid(ns, (0.25, 0.9, 0.35), Rh @ rot_matrix(0, 0, sx * 20)), k=0.1)
    for j in range(9):  # teeth: blunt pegs along both jaws
        t = 0.1 + 0.85 * j / 8
        for sx in (-1, 1):
            q_up = snout + (hinge - snout) * t + hx * sx * (1.2 + 1.8 * t) - hz * 0.9
            f.add(Cone(q_up + hz * 0.6, q_up - hz * 0.7, rf(0.6), rf(0.42)), k=0.1)
            q_lo = jaw_tip + (hinge - jaw_tip) * t + hx * sx * (1.2 + 1.6 * t) + jaw_dir * 0.0
            nrm = _n(np.cross(jaw_dir, hx))
            if nrm @ (snout - hinge) < 0:
                nrm = -nrm
            f.add(Cone(q_lo - nrm * 0.4, q_lo + nrm * 1.2, rf(0.6), rf(0.42)), k=0.1)
    # ---- claws: three huge digging claws on each forefoot
    for sh, el, wr, sx in legs:
        for j in range(3):
            a = math.radians(-35 + 35 * j)
            d = _n(np.array([sx * 0.6 * math.cos(a) + 0.0, -math.cos(a) * 0.8 + math.sin(a) * 0.4 * sx, -0.2]))
            c0 = wr + np.array([sx * 0.6, -0.8, -0.4]) + d * 2.0
            c1 = c0 + d * 3.6 + np.array([0, 0, -1.3])  # hooked down at the tip
            c1[2] = max(c1[2], Z(0.3))
            f.add(Cone(c0, c1, rf(1.0), _tip(0.22)), k=0.3)
        for a0, b0, rr0 in ((sh, el, 3.2), (el, wr, 2.5)):  # overlapping plates down the whole leg
            for t in (0.2, 0.5, 0.8):
                q0 = a0 + (b0 - a0) * t
                up = _n(np.array([sx * 0.5, 0.2, 1.0]))
                p_ = f.surface_point(q0, up, t_max=6.0)
                if p_ is None:
                    continue
                ax = _n(b0 - a0)
                M = np.stack([_n(np.cross(up, ax)), ax, up], 1)
                f.add(Ellipsoid(p_ - up * 0.4, (rr0 * 0.42, rr0 * 0.36, 0.62), M), k=0.35)
        f.add(Cone(el + np.array([0, 1.0, 0.5]), el + np.array([sx * 0.8, 2.6, 0.9]), rf(0.8), _tip(0.2)), k=0.3)  # elbow spur
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(pts[int(0.2 * len(pts))], (0, 0, 1), t_max=10.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = max(f.to_manifold().decompose(), key=lambda m: m.volume())  # safeguard against stray slivers
    # ---- the crater: upturned slabs and clods round where it broke through, stones, a broken fence
    nG = Noise3(1.6, seed + 5)
    soil = lambda X, Y, Z_: 0.25 * nG(X, Y, Z_)  # noqa: E731
    gops = [("add", Displace(Ellipsoid((0, 11.0, Z(0.0)), (11.5, 10.5, 6.0)), soil, 0.3), 0.0)]  # heaved mound over the buried body
    for j in range(28):  # a raised rim of heaved soil round the hole it burst from
        a = 2 * math.pi * j / 28
        c = np.array([9.2 * math.cos(a), 4.0 + 8.4 * math.sin(a), Z(0.5)])
        if np.hypot(c[0], c[1]) < R_top - 2.0:
            gops.append(("add", Displace(Ellipsoid(c, (2.2, 1.6, 1.4), rot_matrix(0, 0, math.degrees(a) + 90)), soil, 0.3), 0.6))
    for j in range(16):
        a = 2 * math.pi * j / 16 + rng.uniform(-0.1, 0.1)
        rr = rng.uniform(9.5, 13.0)
        c = np.array([rr * math.cos(a), 6.0 + rr * math.sin(a) * 1.05, Z(0.9)])
        if np.hypot(c[0], c[1]) > R_top - 2.5:
            continue
        sz = rng.uniform(1.6, 3.0)
        tilt = rng.uniform(25, 55)
        gops.append(("add", Displace(Box(c, (sz, sz * 0.75, 0.6), 0.25,
                                         rot_matrix(tilt * math.sin(a), -tilt * math.cos(a), math.degrees(a))), soil, 0.3), 0.3))
    for _ in range(18):  # clods and stones
        a, rr = rng.uniform(0, 2 * math.pi), rng.uniform(4.0, 20.0)
        c = np.array([rr * math.cos(a), rr * math.sin(a), Z(0.3)])
        if np.hypot(c[0], c[1]) < R_top - 1.5:
            r = rng.uniform(0.5, 1.2)
            gops.append(("add", Displace(Ellipsoid(c, (r * 1.2, r, r * 0.8)), soil, 0.3), 0.15))
    fp = np.array([-15.0, -12.0, Z(0.0)])  # a broken fence post, leaning, with its rail
    gops.append(("add", Box(fp + np.array([0, 0, 3.2]), (0.7, 0.7, 3.4), 0.15, rot_matrix(18, -14, 10)), 0.1))
    gops.append(("add", Box(np.array([-10.0, -15.0, Z(0.7)]), (4.5, 0.5, 0.6), 0.12, rot_matrix(0, 6, -30)), 0.1))
    ground = field_from_ops(gops, config.vox(0.11), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head (crest excluded) above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bulette.py",
#  "items": [
#   {"id": "detail:bulette", "name": "Bulette", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/bulette.jpg", "hp": 94, "armor_class": 17, "challenge": 5.0, "stat_block": "Bulette (SRD 5.1)", "engraved": "HP 94",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["desert", "forest", "grassland", "hills", "mountain", "plane-of-earth", "ruins", "urban"],
#     "features": ["armour plates", "digging claws", "dorsal crest", "erupting from the ground", "gaping jaws"],
#     "gear": ["fence post"],
#     "pose": ["bursting out of the ground, jaws to the sky"],
#     "race": ["bulette"],
#     "role": ["burrowing predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
