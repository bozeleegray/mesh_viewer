"""Jorogumo, Large, 50 mm base: the binding bride of Japanese folklore, a golden orb-weaver spider that
lives four hundred years and gains the power to take the form of a beautiful woman, luring men to her lair
with the music of a biwa and binding them in silk. She is shown half-transformed: the upper body of a woman
in a kimono rising from the front of a huge spider's body, her long hair loose, one hand plucking a thread of
her web like a lute string, the other beckoning; the spider's eight striped legs stand on the stones of a
waterfall pool, a wrapped victim hangs in the web strung between two dead trees behind her.

Built directly as one signed-distance field in the 50 mm frame: a large banded abdomen and a cephalothorax;
eight long jointed legs with banded segments and claw tips; the woman's torso in a kimono bodice with crossed
collar and obi, arms in sleeves, a face with a calm smile, hair in a loose fall with pins; two dead trees
with an orb web of radial and spiral threads between them; a silk-wrapped victim; pool stones.

Base (rocky): a stony pool edge.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Jorogumo", "diam": 50.0, "size": "L", "height": 30.0, "color": (150, 110, 60)}
TAGS = {"category": "monster", "race": "jorogumo", "creature_type": "monstrosity", "role": "seducer",
        "weapons": [], "gear": ["web"], "armor": "none",
        "features": ["spider body", "woman's torso", "orb web", "wrapped victim", "kimono"],
        "pose": "rearing on eight legs before her web, beckoning"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=4004):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 32.0), config.vox(config.fdm_pick(0.12, 0.126)))  # FDM a touch coarser to stay under the triangle cap
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.3
    fp = config.fdm_pick
    th_r = fp(0.3, 0.5)  # silk thread radius
    # ---- a waterfall pool at the front: rim stones, still water, a fall off a rock ledge
    P0 = np.array([1.0, -17.2])
    pa, pb = 5.6, 3.4
    f.add(Ellipsoid(np.array([P0[0], P0[1], G - 0.1]), (pa, pb, 0.6)), k=0.3)  # water surface
    for (dx, dy, rr) in ((-2.6, -0.4, 0.9), (-2.4, 0.3, 1.6), (-1.8, -0.2, 2.3)):  # ripples spreading from the fall
        f.add(Torus(np.array([P0[0] + dx, P0[1] + dy, G + 0.5]), (0, 0, 1.0), rr, fp(0.18, 0.3)), k=0.05)
    for j in range(13):  # rim stones
        t = 2 * math.pi * j / 13 + rng.uniform(-0.08, 0.08)
        c = np.array([P0[0] + (pa + 0.5) * math.cos(t), P0[1] + (pb + 0.5) * math.sin(t), G + 0.35])
        f.add(Displace(Box(c, np.array([rng.uniform(0.9, 1.3), rng.uniform(0.6, 0.9), rng.uniform(0.5, 0.8)]), 0.4, rot_matrix(0, 0, math.degrees(t))),
                       lambda X, Y, Z: 0.12 * nz(X * 1.5, Y * 1.5, Z * 1.5), 0.14), k=0.2)
    ledge = np.array([P0[0] - 6.4, P0[1] - 0.4, G])
    for (dx, dy, dz, ex, ey, ez) in ((0, 0, 1.3, 1.9, 1.7, 1.4), (0.2, 0.3, 3.4, 1.6, 1.5, 1.0), (0.5, -0.1, 4.6, 1.3, 1.2, 0.5)):
        f.add(Displace(Box(ledge + np.array([dx, dy, dz]), np.array([ex, ey, ez]), 0.45), lambda X, Y, Z: 0.15 * nz(X * 1.3, Y * 1.3, Z * 1.3), 0.17), k=0.35)  # rock ledge
    fall = spline([ledge + np.array([1.7, 0, 5.0]), ledge + np.array([2.4, 0, 4.0]), ledge + np.array([2.8, 0, 2.2]), ledge + np.array([3.0, 0, 0.5])], 3)
    fth = fp(0.36, 0.5)
    for i in range(len(fall) - 1):  # the falling sheet of water
        tg = _n(fall[i + 1] - fall[i])
        wv = np.array([0, 1.0, 0])
        nn = np.cross(tg, wv)
        L = float(np.linalg.norm(fall[i + 1] - fall[i]))
        f.add(Box((fall[i] + fall[i + 1]) / 2, np.array([L / 2 + 0.15, 1.0 + 0.08 * i, fth]), 0.15, np.column_stack([tg, wv, nn])), k=0.1)
    for (dy, dz) in ((-0.9, 0.4), (-0.3, 0.6), (0.4, 0.5), (0.9, 0.3)):  # foam where it lands
        f.add(Sphere(ledge + np.array([3.2, dy, dz]), 0.5), k=0.2)
    # ---- two dead trees with an orb web between them, at the back
    wy = 13.5
    tops = []
    for sx in (-1, 1):
        b = np.array([sx * 15.0, wy, G - 0.5])
        Q = spline([b, b + np.array([-sx * 0.8, 0.3, 10.0]), b + np.array([-sx * 0.3, -0.3, 20.0]), b + np.array([-sx * 1.6, 0.0, 28.0])], 4)
        n = len(Q)
        f.add(Displace(Tube(Q, [1.9 - 1.2 * i / (n - 1) for i in range(n)]), lambda X, Y, Z: 0.15 * nz(X, Y, Z * 0.3), 0.17), k=0.3)
        for (t, dx, dz) in ((0.55, -1, 1), (0.8, 1, 1)):  # bare branches
            p = Q[int(t * (n - 1))]
            f.add(Tube(spline([p, p + np.array([sx * dx * 2.4, 0, dz * 1.6]), p + np.array([sx * dx * 4.0, 0.3, dz * 3.4])], 3), [max(r, fp(0.36, 0.55)) for r in (0.7, 0.6, 0.5, 0.42, 0.38, 0.36, 0.36)]), k=0.25)
        tops.append(Q[-1])
    wc = np.array([0, wy, G + 17.0])
    anchors = [np.array([-14.2, wy, G + 26.0]), np.array([14.2, wy, G + 26.0]), np.array([-14.6, wy, G + 8.0]), np.array([14.6, wy, G + 8.0]),
               np.array([-14.4, wy, G + 17.0]), np.array([14.4, wy, G + 17.0]), np.array([0, wy, G + 1.0])]
    for a in anchors:  # radial threads (also braces)
        f.add(Cone(wc, a, rf(0.33), rf(0.33)), k=0.05)
    for j in range(10):  # extra radials
        ang = j * 2 * math.pi / 10 + 0.15
        e = wc + np.array([math.cos(ang) * 11.0, 0, math.sin(ang) * 9.0])
        e[2] = max(e[2], G + 1.0)
        f.add(Cone(wc, e, rf(0.32), rf(0.32)), k=0.04)
    f.add(Sphere(wc, 0.9), k=0.2)  # hub
    # a true spiral, slack between the radials (bowing in and sagging), with a few broken strands and dew drops
    nr = 12
    breaks = ((3.1, 3.6), (7.9, 8.4), (12.5, 13.0))
    seg = []
    T = 5.0 * 2 * math.pi
    for th_ in np.linspace(0, T, 5 * 72 + 1):
        r = 2.0 + 7.4 * th_ / T
        fr = (th_ * nr / (2 * math.pi)) % 1.0
        sag = math.sin(math.pi * fr)
        rr_ = r * (1 - 0.05 * sag)
        p = wc + np.array([math.cos(th_) * rr_ * 1.15, -0.05 * sag, math.sin(th_) * rr_ - 0.28 * sag])
        broken = any(b0 <= th_ <= b1 for (b0, b1) in breaks)
        if broken or p[2] < G + 1.2:
            if len(seg) > 1:
                f.add(Tube(seg, [th_r] * len(seg)), k=0.03)
            if broken and len(seg) > 1:  # the broken end hangs down
                f.add(Tube([seg[-1], seg[-1] + np.array([0.2, -0.1, -1.2]), seg[-1] + np.array([0.1, -0.15, -2.0])], [th_r] * 3), k=0.03)
            seg = []
            continue
        seg.append(p)
    if len(seg) > 1:
        f.add(Tube(seg, [th_r] * len(seg)), k=0.03)
    for j in range(14):  # dew drops on the spiral
        th_ = rng.uniform(0.5, T - 0.5)
        r = 2.0 + 7.4 * th_ / T
        p = wc + np.array([math.cos(th_) * r * 1.15 * 0.97, -0.03, math.sin(th_) * r - 0.2])
        if p[2] > G + 1.5 and not any(b0 - 0.3 <= th_ <= b1 + 0.3 for (b0, b1) in breaks):
            f.add(Sphere(p, fp(0.42, 0.55)), k=0.05)
    HEAD_TOP = float(max(t[2] for t in tops) + 0.8 - H)
    # silk-wrapped victim hanging in the web
    vc = wc + np.array([5.0, -0.4, -3.0])
    f.add(Displace(Ellipsoid(vc, (1.3, 1.2, 3.2), rot_matrix(0, 15, 0)), lambda X, Y, Z: 0.1 * nz(X * 3, Y * 3, Z * 3), 0.12), k=0.3)
    for z in np.linspace(-2.4, 2.4, 6):
        f.add(Torus(vc + np.array([z * 0.25, 0, z]), (0.25, 0, 1.0), 1.15 * math.sqrt(max(1 - (z / 3.2) ** 2, 0.2)), 0.18), k=0.05)  # silk bands
    # ---- the spider body: golden orb-weaver abdomen with raised stripes
    ab = np.array([0, 5.5, G + 9.0])
    Ra = rot_matrix(-15, 0, 0)
    f.add(Displace(Ellipsoid(ab, (6.0, 7.0, 5.0), Ra), lambda X, Y, Z: 0.05 * nz(X, Y, Z), 0.06), k=0.6)  # abdomen
    for j in range(7):  # transverse bands, sharp and raised
        t = -0.72 + 0.24 * j
        c = ab + Ra @ np.array([0, 7.0 * t, 0])
        rr = math.sqrt(max(1 - t * t, 0.05))
        f.add(Ellipsoid(c, (6.0 * rr + 0.28, 0.42, 5.0 * rr + 0.28), Ra), k=0.12)
    for sx in (-1, 1):  # paired longitudinal stripes down the back and flanks
        for (ox, oz) in ((0.32, 0.93), (0.78, 0.55)):
            pts = []
            for t in np.linspace(-0.8, 0.8, 9):
                q = math.sqrt(max(1 - t * t - 0.0, 0.0))
                pts.append(ab + Ra @ np.array([sx * 6.0 * ox * q, 7.0 * t, 5.0 * oz * q]))
            f.add(Tube(pts, [fp(0.35, 0.5)] * len(pts)), k=0.15)
    for t in (-0.45, -0.05, 0.35):  # dorsal spots
        q = math.sqrt(1 - t * t)
        f.add(Sphere(ab + Ra @ np.array([0, 7.0 * t, 5.0 * q]), 0.6), k=0.2)
    ct = np.array([0, -2.0, G + 8.0])
    f.add(Ellipsoid(ct, (4.0, 4.2, 2.8)), k=0.8)  # cephalothorax
    for sx in (-1, 1):  # eight long, thin, hairy legs, banded with raised rings and set with spines
        for i in range(4):
            root = ct + np.array([sx * 3.2, -2.4 + 1.6 * i, -0.2])
            ang = math.radians(-50 + 33 * i)
            out = np.array([sx * math.cos(ang), math.sin(ang), 0])
            knee = root + out * 7.0 + np.array([0, 0, 9.0 - 0.7 * i])
            foot = root + out * 15.5
            foot[2] = G + 0.4
            if np.linalg.norm(foot[:2]) > R_top - 1.5:
                foot[:2] *= (R_top - 1.5) / np.linalg.norm(foot[:2])
            ank = foot + (knee - foot) * 0.3 + np.array([0, 0, 1.4])
            segs = ((root, knee, 0.72, 0.52, 4), (knee, ank, 0.5, 0.42, 3), (ank, foot, 0.4, 0.32, 2))
            for (a_, b_, r0, r1, nb) in segs:
                r0, r1 = max(r0, fp(0.3, 0.5)), max(r1, fp(0.3, 0.5))
                f.add(Tube([a_, b_], [r0, r1]), k=0.25)
                d = _n(b_ - a_)
                for jb in range(nb):  # raised bands
                    t = (jb + 0.6) / (nb + 0.4)
                    f.add(Torus(a_ + (b_ - a_) * t, d, r0 + (r1 - r0) * t, fp(0.17, 0.3)), k=0.05)
                u_ = _n(np.cross(d, (0, 0, 1)))
                for js in range(2 * nb):  # spines / bristles
                    t = (js + 0.5) / (2 * nb)
                    side = u_ * (1 if js % 2 else -1)
                    p = a_ + (b_ - a_) * t
                    rad = r0 + (r1 - r0) * t
                    dd = _n(side * 0.7 + d * 1.2 + np.array([0, 0, 0.3]))  # raked toward the tip, like bristles
                    f.add(Cone(p + dd * rad * 0.7, p + dd * (rad + 0.5), fp(0.3, 0.45), rf(0.12)), k=0.06)
            f.add(Sphere(knee, 0.72), k=0.2)
            f.add(Sphere(ank, max(0.5, fp(0.3, 0.5))), k=0.15)
    # ---- the woman rising from the front of the spider, scaled up to lead the front view
    wb = ct + np.array([0, -2.6, 2.0])
    SW = 1.4
    W = lambda v: wb + SW * (np.asarray(v, float) - wb)
    f.add(Cone(wb, W(wb + np.array([0, -0.6, 4.5])), 2.0 * SW, 1.5 * SW), k=0.8)  # waist rising from the cephalothorax
    f.add(Torus(W(wb + np.array([0, -0.4, 2.2])), _n(np.array([0, 0.15, 1.0])), 1.75 * SW, 0.55 * SW), k=0.2)  # obi
    f.add(Box(W(wb + np.array([0, 1.6, 2.5])), np.array([1.1, 0.5, 0.7]) * SW, 0.3, rot_matrix(-10, 0, 0)), k=0.2)  # obi bow at the back
    ch = wb + np.array([0, -0.7, 5.8])
    f.add(Ellipsoid(W(ch), np.array([2.2, 1.6, 2.0]) * SW), k=0.6)  # bodice
    def bod(x, z, lift=0.0):  # a point on the bodice's front surface
        q = 1 - (x / 2.2) ** 2 - (z / 2.0) ** 2
        return W(ch + np.array([x, -1.6 * math.sqrt(max(q, 0.0)) - lift, z]))
    for sx in (-1, 1):
        # crossed collar: a broad band from each side of the neck down to the obi, left over right, in a V
        f.add(Tube([bod(sx * 0.6, 1.5, 0.05), bod(sx * 0.35, 0.4, 0.12), bod(-sx * 0.12, -1.3, 0.12 if sx > 0 else 0.04)], [0.3 * SW] * 3), k=0.15)
        for (x0, x1) in ((1.25, 0.8), (1.7, 1.35)):  # soft kimono folds from the shoulder down to the obi
            pts = [bod(sx * x0, 1.0, -0.1), bod(sx * (x0 + x1) / 2, 0.0, -0.1), bod(sx * x1, -1.2, -0.1)]
            f.add(Tube(pts, [fp(0.16, 0.3) * SW] * 3), k=0.25)
    # right hand plucking a web thread like a lute string; left hand beckoning; sleeves hanging from the forearms
    sh = ch + np.array([-2.0, 0, 1.0])
    el = sh + np.array([-1.5, -1.0, -1.6])
    hd = el + np.array([-0.4, -2.0, 1.4])
    sh2 = ch + np.array([2.0, 0, 1.0])
    el2 = sh2 + np.array([1.4, -1.4, -0.4])
    hd2 = el2 + np.array([0.2, -1.2, 2.2])
    for (s_, e_, h_) in ((sh, el, hd), (sh2, el2, hd2)):
        f.add(Tube([W(s_), W(e_), W(h_)], [0.75 * SW, 0.6 * SW, 0.45 * SW]), k=0.3)
        ax = _n(W(h_) - W(e_))
        u = _n(np.array([ax[0], ax[1], 0.0]))  # the sleeve hangs plumb below the forearm
        dn = np.array([0, 0, -1.0])
        c0 = W(e_) + u * 0.35 * SW + dn * 1.05 * SW
        st = fp(0.32, 0.5)
        f.add(Box(c0, np.array([0.95, 1.35, 0]) * SW + np.array([0, 0, st]), st * 0.9, np.column_stack([u, dn, np.cross(u, dn)])), k=0.35)  # long furisode sleeve, square-cut
        f.add(Tube([c0 + dn * 1.25 * SW - u * 0.7 * SW, c0 + dn * 1.35 * SW, c0 + dn * 1.25 * SW + u * 0.7 * SW], [fp(0.3, 0.5)] * 3), k=0.15)  # sleeve hem
    f.add(Ellipsoid(W(hd), np.array([0.4, 0.5, 0.35]) * SW), k=0.1)
    f.add(Cone(W(hd + np.array([0, -0.4, 0.2])), wc + np.array([-9.5, 0, -6.5]), rf(0.3), rf(0.3)), k=0.03)  # the thread she plucks
    f.add(Ellipsoid(W(hd2), np.array([0.38, 0.32, 0.5]) * SW), k=0.1)
    for j in range(4):
        f.add(Cone(W(hd2 + np.array([-0.1 + 0.07 * j, -0.1, 0.35])), W(hd2 + np.array([-0.2 + 0.1 * j, -0.6, 0.65 + 0.05 * j])), rf(0.2 * SW), rf(0.18 * SW)), k=0.04)  # curling fingers
    hc = ch + np.array([0, -0.4, 3.4])
    f.add(Cone(W(ch + np.array([0, 0, 1.6])), W(hc + np.array([0, 0.2, -1.2])), 0.6 * SW, 0.6 * SW), k=0.3)
    f.add(Ellipsoid(W(hc), np.array([1.25, 1.35, 1.6]) * SW), k=0.2)
    f.add(Ellipsoid(W(hc + np.array([0, -0.45, -0.85])), np.array([0.9, 0.9, 0.7]) * SW), k=0.35)
    fy = hc[1] - 1.4
    for sx in (-1, 1):
        f.add(Ellipsoid(W(np.array([hc[0] + sx * 0.5, fy + 0.15, hc[2] + 0.15])), np.array([0.42, 0.14, 0.14]) * SW, rot_matrix(0, sx * 10, 0)), k=0.04)  # almond eyes
        f.add(Tube([W(np.array([sx * 0.2, fy + 0.25, hc[2] + 0.5])), W(np.array([sx * 0.75, fy + 0.3, hc[2] + 0.55]))], [rf(0.1 * SW)] * 2), k=0.04)  # fine brows
    f.add(Cone(W(np.array([0, fy + 0.1, hc[2]])), W(np.array([0, fy - 0.15, hc[2] - 0.45])), 0.17 * SW, 0.24 * SW), k=0.1)
    f.add(Ellipsoid(W(np.array([0, fy + 0.25, hc[2] - 0.85])), np.array([0.38, 0.14, 0.12]) * SW), k=0.04)  # calm smile
    hair = lambda X, Y, Z: 0.05 * nz(X * 3, Y * 3, Z * 3)
    f.add(Displace(Ellipsoid(W(hc + np.array([0, 0.35, 0.4])), np.array([1.45, 1.45, 1.6]) * SW), hair, 0.06), k=0.15)
    f.add(Displace(Ellipsoid(W(hc + np.array([0, 0.6, 1.6])), np.array([1.3, 0.8, 0.75]) * SW), hair, 0.06), k=0.25)  # bun
    for sx in (-1, 1):
        pe = W(hc + np.array([sx * 1.6, 0.9, 2.05]))
        f.add(Cone(W(hc + np.array([sx * 0.4, 0.6, 1.7])), pe, rf(0.24), rf(0.22)), k=0.04)  # kanzashi pins
        f.add(Sphere(pe, 0.4), k=0.05)  # ornament
    f.add(Displace(Box(W(ch + np.array([0, 1.4, 0.2])), np.array([1.4, 0.45, 3.4]) * SW, 0.35, rot_matrix(-10, 0, 0)), hair, 0.06), k=0.4)  # long hair down her back
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the dead trees above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jorogumo.py",
#  "items": [
#   {"id": "detail:jorogumo", "name": "Jorogumo", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/jorogumo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves", "water"],
#     "features": ["kimono", "orb web", "spider body", "woman's torso", "wrapped victim"],
#     "gear": ["web"],
#     "origin": ["japanese"],
#     "pose": ["rearing on eight legs before her web, beckoning"],
#     "race": ["jorogumo"],
#     "role": ["seducer"]}}
#  ]}
# ///
