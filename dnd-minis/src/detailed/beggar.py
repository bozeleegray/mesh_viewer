"""Beggar (#50), Medium, 25 mm base: a hunched, gaunt old beggar shuffling forward, leaning on a shepherd's
crook in the right hand and holding a wooden begging bowl out in the left.

Head: the naturalistic face of the bandit kit, aged and starved: sunken cheeks under sharp cheekbones,
hollow temples, bags under the eyes, crow's feet, three furrows across the brow and a frown crease, the
corners of the mouth turned down, coarse stubble on the jaw, chin and upper lip. The chin is lifted toward
the passer-by from a loose hood drawn forward round the face: a soft point that sags down the back, sides
that fall to the shoulders and end at the jaw in front, leaving the scrawny throat bare, drape grooves running from the
opening back over the crown and hanging from the point, a frayed, bitten edge round the face and a rip in
the side. Layered rags: a long under-robe to mid-calf with tubular folds and a frayed, notched hem with a
few hanging threads; a shorter over-tunic to the hips with its own ragged hem; a flat wool shawl lying
close over the hunched back and shoulders, with fold grooves radiating from the neck, a frayed zig-zag
edge and a woven darn; wide sleeves with torn cuffs over bony wrists (wrist knob and tendons); a rope belt
knotted at the hip; stitched patches on the robe, tunic and shawl. A lumpy sack, cinched at the neck,
rides on the back from a rope slung over the right shoulder; a dented tin cup hangs by its handle from the
belt on the right hip. Thin shins wrapped in bands of cloth; bare feet bound in cloth wrappings with the
toes poking out. Crook: a knotted staff with a rag tied under a hook that curls forward, gripped by a
knuckled hand with raised tendons. Bowl: a turned wooden bowl with a rolled rim and two coins in it,
resting on the upturned palm with the fingers curled up its side.

Base (cobblestone): the crook planted in a rain puddle, a crust of bread broken off a loaf, two dropped
coins and tufts of scattered straw.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Local, Noise3, Sphere, rot_matrix, smax
from detailed import bandit_kit as bk
from detailed.biped import grad, lerp, limb_ops, rope_ops, tube
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.goblin import layer, member, texture
from detailed.goblin_boss import Disc
from detailed.human import Diff, open_hand_ops
from detailed.undead import Garment

META = {"name": "Beggar", "diam": 25.0, "size": "M", "height": 31.0, "color": (150, 138, 120)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "beggar", "weapons": [],
        "gear": ["crook", "bowl", "coins", "rope", "sack", "tin cup"], "armor": "none",
        "features": ["hood", "rags", "hunched", "barefoot", "stubble", "patches", "bread", "straw", "puddle"],
        "pose": "shuffling"}
HEAD_TOP = None
HS = 0.95  # head scale of the bandit-kit head
CRANIUM = ((0, 0.3, 0.2), (1.82, 2.2, 2.15))  # the bandit-kit head's cranium ellipsoid (head units)
UP = np.array([0, 0, 1.0])


def patch(f, origin, direction, w, hgt, seed, up=(0, 0, 1.0), darn=False):
    """Stitched patch laid on the surface hit by the ray: a thin rounded plate with a row of stitch holes.
    darn: a woven darn instead, a low pad cross-hatched with fine grooves."""
    p = f.surface_point(origin, direction, t_max=8.0)
    if p is None:
        return
    n = grad(f, p)
    u = _n(np.cross(up, n))
    v = np.cross(n, u)
    rng = np.random.default_rng(seed)
    rot = rng.uniform(-0.3, 0.3)
    u, v = math.cos(rot) * u + math.sin(rot) * v, -math.sin(rot) * u + math.cos(rot) * v
    th = config.fdm_min(0.15 if darn else 0.22, 0.4)
    f.add(Box(p - n * 0.4, (w / 2, hgt / 2, 0.4 + th), 0.3 if darn else 0.15, np.stack([u, v, n], 1)), k=0.15 if darn else 0.1)
    if config.FDM:
        return
    if darn:
        for t in np.linspace(-0.5, 0.5, 6):
            for a_, b_ in ((u, v), (v, u)):
                c = p + n * th + a_ * t * (w if a_ is u else hgt) * 0.85
                L = (hgt if a_ is u else w) * 0.42
                f.sub(Cone(c - b_ * L, c + b_ * L, 0.06), k=0.02)
        return
    for a in np.radians(np.arange(0, 360, 24)):
        q = p + u * (w / 2 - 0.25) * math.cos(a) * 1.08 + v * (hgt / 2 - 0.25) * math.sin(a) * 1.08 + n * th
        f.sub(Sphere(q, 0.09), k=0.02)


def fringe(f, pts_n, length=0.9, r=None, every=1, seed=0):
    """Hanging threads along an edge: short drooping cones from points [(p, outward n)]."""
    rng = np.random.default_rng(seed)
    r = config.r_feature(0.3) if r is None else r
    for i, (p, n) in enumerate(pts_n):
        if i % every:
            continue
        ln = length * rng.uniform(0.6, 1.2)
        end = p + np.array([0, 0, -ln]) + n * 0.15 + rng.normal(0, 0.08, 3)
        f.add(Cone(p - np.array([0, 0, 0.1]), end, r, config.r_feature(r * 0.85)), k=0.12)


def fray(f, dl, edge, amp, cell, seed, w=0.45):
    """Frayed, bitten edge: erode the surface voxels of the layer dl that lie within w of the edge
    surface edge(X, Y, Z) = 0 by positive noise, so the edge gets ragged notches instead of a clean cut."""
    idx = np.nonzero(np.abs(f.d) < 0.45)
    keep = dl[idx] <= f.d[idx] + 1e-4
    idx = tuple(i[keep] for i in idx)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    e = np.abs(edge(P[:, 0], P[:, 1], P[:, 2]))
    near = e < w
    idx = tuple(i[near] for i in idx)
    P, e = P[near], e[near]
    nz = Noise3(cell, seed)(P[:, 0], P[:, 1], P[:, 2])
    f.d[idx] = (f.d[idx] + amp * np.clip(nz * 2.2 - 0.15, 0.0, 1.0) * (1.0 - e / w)).astype(np.float32)


def trace(f, origins_dirs, out=0.0, t_max=6.0):
    """Surface points (outermost crossing) of rays [(origin, direction)], lifted by `out` along the normal."""
    pts = []
    for o, d in origins_dirs:
        q = f.surface_point(np.asarray(o, float), np.asarray(d, float), t_max=t_max)
        if q is not None:
            pts.append(q + grad(f, q) * out if out else q)
    return pts


def grooves(f, pts, r0, k=0.08):
    """Tapered groove along a polyline of surface points (deepest in the middle)."""
    for j, (a_, b_) in enumerate(zip(pts[:-1], pts[1:])):
        taper = math.sin(math.pi * (j + 0.5) / max(len(pts) - 1, 1))
        f.sub(Cone(a_, b_, r0 * (0.45 + 0.55 * taper)), k=k)


def face_ops(P, hs):
    """Age and hunger on the bandit-kit face: sunken cheeks, bags, brow furrows, a downturned mouth."""
    ops = []
    cran = lambda x, z, out=0.03: P((x, 0.3 - (2.2 + out) * math.sqrt(max(0.05, 1 - (x / 1.82) ** 2 - ((z - 0.2) / 2.15) ** 2)), z))
    for sx in (-1, 1):
        ops.append(("sub", Sphere(P((sx * 1.02, -1.66, -1.12)), 0.4 * hs), 0.3))  # hollow under the cheekbone
        ops.append(("add", Ellipsoid(P((sx * 1.08, -1.5, -0.42)), np.array([0.42, 0.4, 0.26]) * hs), 0.18))  # sharp cheekbone
    if config.FDM:
        return ops
    for sx in (-1, 1):
        ops.append(("sub", Cone(P((sx * 0.32, -2.08, -0.45)), P((sx * 0.92, -1.86, -0.38)), 0.055 * hs), 0.03))  # bag under the eye
        ops.append(("sub", Cone(P((sx * 0.5, -2.24, -1.43)), P((sx * 0.66, -2.04, -1.78)), 0.05 * hs), 0.03))  # downturned corner
    for z, w in ((0.85, 0.75), (1.08, 0.85), (1.32, 0.7)):  # furrows across the brow
        xs = np.linspace(-w, w, 7)
        pts = [cran(x, z + 0.06 * math.cos(x * 2.2)) for x in xs]
        for a_, b_ in zip(pts[:-1], pts[1:]):
            ops.append(("sub", Cone(a_, b_, 0.05 * hs), 0.03))
    ops.append(("sub", Cone(cran(0.1, 0.5, -0.05), cran(0.13, 0.78, -0.02), 0.05 * hs), 0.03))  # frown crease
    ops.append(("sub", Cone(cran(-0.1, 0.5, -0.05), cran(-0.12, 0.78, -0.02), 0.05 * hs), 0.03))
    return ops


def base_props(H, seed):
    """Puddle round the crook's foot, a broken crust of bread, two dropped coins, straw tufts."""
    rf = config.r_feature
    ops = []
    # rain puddle: a smooth flat sheet filling the joints between the cobbles
    for c, r in (((-5.9, -3.1), 1.9), ((-6.9, -1.6), 1.3), ((-4.6, -4.6), 1.05)):
        ops.append(("add", Disc(np.array([c[0], c[1], H + 0.2]), UP, r, 0.6, rr=0.2), 0.35))
    # crust of bread: the end of a loaf, rounded crust on top with slashes, the broken face crumbly
    bc, yaw = np.array([5.6, -4.6, H + 0.2]), math.radians(28)
    fw = np.array([math.cos(yaw), math.sin(yaw), 0.0])
    M = _basis(UP, fw)
    loaf = Ellipsoid(bc, np.array([1.05, 1.6, 0.95]), M)
    ops.append(("add", Diff(loaf, Box(bc - fw * 1.35, np.array([2.0, 0.8, 2.0]), 0.0, M), 0.12), 0.05))
    rng = np.random.default_rng(seed + 21)
    for t in (0.15, 0.75):  # baker's slashes across the crust
        c0 = bc + fw * (t - 0.2) * 1.1 + UP * 0.92
        ops.append(("sub", Cone(c0 - np.cross(UP, fw) * 0.65 - UP * 0.15, c0 + np.cross(UP, fw) * 0.65 - UP * 0.15, 0.12), 0.05))
    for _ in range(5):  # crumb pits in the broken face
        q = bc - fw * 0.58 + np.cross(UP, fw) * rng.uniform(-0.55, 0.55) + UP * rng.uniform(-0.1, 0.55)
        ops.append(("sub", Sphere(q, 0.15), 0.04))
    for q in ((4.2, -5.8), (6.6, -6.1)):  # crumbs
        ops.append(("add", Sphere(np.array([q[0], q[1], H + 0.3]), rf(0.32)), 0.08))
    # two dropped coins, one flat and one tilted against a cobble, each on a hidden plug
    for c, n, in (((-2.6, -6.6, H + 0.48), (0.08, -0.05, 1.0)), ((3.1, -7.7, H + 0.62), (0.35, 0.3, 1.0))):
        c = np.array(c)
        ops.append(("add", Disc(c, n, 0.55, config.fdm_pick(0.45, 0.7), rr=0.12), 0.03))
        ops.append(("add", Cone(c - UP * 0.1, c - UP * 0.85, 0.32, 0.4), 0.05))
    # straw: loose tufts of stalks lying on the stones
    for k, (cx, cy) in enumerate(((4.6, 4.9), (-3.8, 6.2), (7.6, 0.4))):
        rng = np.random.default_rng(seed + 40 + k)
        a0 = rng.uniform(0, 2 * math.pi)
        for _ in range(7):
            a = a0 + rng.normal(0, 0.45)
            ln = rng.uniform(1.6, 2.8)
            off = rng.normal(0, 0.35, 2)
            p0 = np.array([cx + off[0], cy + off[1], H + 0.28])
            p1 = p0 + np.array([math.cos(a) * ln, math.sin(a) * ln, rng.uniform(0.0, 0.15)])
            pm = (p0 + p1) / 2 + UP * 0.1
            r = config.fdm_pick(0.17, 0.5)
            ops += [("add", Cone(p0, pm, rf(r)), 0.04), ("add", Cone(pm, p1, rf(r), rf(r * 0.8)), 0.04)]
    return ops


def build(seed=50):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.102, 0.107))
    Z = lambda z: H + z
    g = H + 0.05
    rf = config.r_feature
    waist = np.array([0.0, 0.9, Z(19.4)])
    lean = rot_matrix(37, 0, 0)  # bent well forward from the waist
    L = Local(waist, lean)
    ops = []
    # ---- body under the rags: waist, sunken chest, hunched back, bony shoulders
    trunk = [(L.p((0, 0, 0.4)), (2.6, 2.0, 2.3), lean, 0.0),
             (L.p((0, -0.5, 3.6)), (2.85, 1.9, 2.6), lean, 1.2),
             (L.p((0, 2.05, 5.0)), (2.85, 2.35, 2.45), lean, 2.0)]  # hunch: the upper back bowed
    ops += [("add", Ellipsoid(c_, r_, R_), k) for c_, r_, R_, k in trunk]
    sh = {sx: L.p((sx * 2.8, -0.3, 5.5)) for sx in (-1, 1)}  # shoulders rolled forward
    for sx in (-1, 1):
        ops.append(("add", Sphere(sh[sx], 1.2), 1.0))
    head_c = L.p((0, -1.5, 9.6))
    head_R = rot_matrix(-27, 0, 6)  # chin lifted toward the passer-by, turned a little to the bowl
    ops.append(("add", Cone(L.p((0, 0.2, 5.8)), head_c + head_R @ np.array([0, 0.3, -1.4]), 1.05, 0.78), 0.6))  # thin neck craned forward
    # ---- under-robe: a core and tubular folds from the waist to mid-calf
    robe_top, robe_bot = Z(17.0), Z(4.6)
    robe = [("add", Cone((0, 0.2, robe_top), (0, 0.3, robe_bot - 1.0), 2.6, 4.2), 1.0)]
    rng = np.random.default_rng(seed)
    n_f = 9
    for i in range(n_f):
        a = 2 * math.pi * (i + rng.uniform(-0.2, 0.2)) / n_f
        a2 = a + rng.uniform(-0.12, 0.12)
        top = (2.3 * math.cos(a), 0.2 + 1.8 * math.sin(a), Z(16.3))
        bot = (4.25 * math.cos(a2), 0.3 + 4.0 * math.sin(a2), robe_bot + 0.2)
        robe.append(("add", Cone(top, bot - np.array([0, 0, 1.2]), 0.6, rng.uniform(1.25, 1.5)), 0.55))
    robe.append(("add", Ellipsoid((1.3, -2.0, Z(11.0)), (1.7, 1.7, 2.4)), 1.2))  # left knee pushing the robe forward
    # ---- legs below the robe: thin shins and wrapped feet
    knees = {1: np.array([1.35, -2.1, Z(10.4)]), -1: np.array([-1.35, -0.4, Z(10.2)])}
    ankles = {1: np.array([1.5, -2.6, Z(1.45)]), -1: np.array([-1.5, 1.2, Z(1.45)])}
    fwds = {1: (0.15, -1.0, 0.0), -1: (-0.25, -1.0, 0.0)}
    feet = {}
    for sx in (-1, 1):
        ops += limb_ops([knees[sx], ankles[sx]], [0.95, 0.68], k=0.3)
        ops.append(("add", Ellipsoid(lerp(knees[sx], ankles[sx], 0.3) + np.array([0, 0.25, 0]), (0.85, 0.85, 1.6)), 0.3))  # calf
        fw = _n(np.array(fwds[sx]))
        M = _basis((0, 0, 1), fw)
        a = ankles[sx]
        fc = a + fw * 1.35
        ops.append(("add", Ellipsoid(a + np.array([0, 0, -0.45]), (0.85, 0.9, 0.9), M), 0.35))  # ankle and heel
        ops.append(("add", Ellipsoid(np.array([fc[0], fc[1], g + 0.6]), (1.05, 1.9, 0.62), M), 0.4))  # foot
        feet[sx] = (a, fw, fc)
    # ---- arms in wide ragged sleeves
    bowl_c = np.array([1.55, -7.0, Z(16.1)])
    hand_r = np.array([-4.0, -4.6, Z(18.2)])  # grip on the crook
    arms = {-1: [sh[-1], np.array([-4.6, -1.8, Z(19.3)]), hand_r + np.array([0.15, 0.95, -0.2])],
            1: [sh[1], np.array([3.9, -2.7, Z(19.0)]), bowl_c + np.array([0.75, 1.7, -0.6])]}
    cuffs = []
    for sx, J in arms.items():
        ops += limb_ops(J, [1.1, 1.15, 1.45], k=0.5)
        ops.append(("add", Cone(J[1] + np.array([0, 0.2, -0.5]), J[2] + np.array([0, 0.3, -1.1]), 0.8, 1.05), 0.6))  # hanging drape
        cuffs.append((J[2], _n(J[2] - J[1])))
    props = base_props(H, seed)
    # ---- field
    los, his = zip(*[p.bbox() for op, p, _k in ops + props if op == "add"])
    lo, hi = np.min(los, 0) - 2.0, np.max(his, 0) + 2.0
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    hi[2] = max(hi[2], Z(32.5))
    f = Field(lo, hi, h)
    f.apply_ops(ops)

    def robe_hem(X, Y):
        ang = np.arctan2(Y - 0.3, X)
        return robe_bot + 0.3 * np.sin(3 * ang + 1.0) + 0.12 * np.sin(11 * ang)

    def robe_cut(X, Y, Zg, d):
        return smax(d, robe_hem(X, Y) - Zg, config.fdm_pick(0.3, 0.4))
    dr = layer(f, robe, robe_cut)
    # cloth: soft undulation and creases
    idx = np.nonzero(np.abs(f.d) < 0.6)
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    nA, nB = Noise3(2.0, seed), Noise3(0.6, seed + 1)
    cloth = (Pk[:, 2] > Z(4.0)).astype(float)
    f.d[idx] = (f.d[idx] + cloth * (0.08 * nA(Pk[:, 0], Pk[:, 1], Pk[:, 2]) + 0.03 * nB(Pk[:, 0], Pk[:, 1], Pk[:, 2]))).astype(np.float32)
    # robe hem: torn notches and an uneven, frayed line, a few threads hanging from it
    hem_pts = []
    for a in np.radians(np.arange(0, 360, 9)):
        d = np.array([math.cos(a), math.sin(a), 0.0])
        zc = robe_bot + 0.5 + 0.3 * math.sin(3 * a + 1.0) + 0.12 * math.sin(11 * a)
        p = f.surface_point(np.array([0, 0.3, zc]), d, t_max=8.0)
        if p is not None:
            hem_pts.append((p, d))
    for i, (p, d) in enumerate(hem_pts):
        if i % 3 == 1:
            f.sub(Ellipsoid(p + np.array([0, 0, -0.55]) - d * 0.2, (0.55, 0.55, 0.75), _basis((0, 0, 1), d)), k=0.15)  # tears
    fray(f, dr, lambda X, Y, Zg: Zg - robe_hem(X, Y), config.fdm_pick(0.25, 0.22), 0.45, seed + 30, w=0.45)
    fringe(f, [(p - d * 0.25 + np.array([0, 0, -0.35]), d) for i, (p, d) in enumerate(hem_pts) if i % 3 != 1], length=0.75, every=4, seed=seed)
    # hollow cuffs with bony wrists emerging, torn edges
    for c0, d in cuffs:
        f.sub(Cone(c0 + d * 0.5, c0 + d * 2.2, 0.85, 0.95), k=0.15)
        f.add(Cone(c0 - d * 1.0, c0 + d * 1.0, 0.46, 0.4), k=0.15)  # thin wrist
        u = _n(np.cross(d, (0, 0, 1.0)))
        v = np.cross(d, u)
        f.add(Sphere(c0 + d * 0.75 + v * 0.3 + u * 0.12, 0.24), k=0.1)  # knob of the wrist bone
        if not config.FDM:
            for o in (-0.18, 0.15):  # tendons on the inside of the wrist
                f.add(Cone(c0 + d * 0.2 - v * 0.33 + u * o, c0 + d * 1.0 - v * 0.3 + u * o * 0.8, 0.09), k=0.06)
        for a in np.radians((20, 150, 260)):
            f.sub(Sphere(c0 + d * 0.65 + (u * math.cos(a) + v * math.sin(a)) * 1.45, 0.42), k=0.1)  # notches in the cuff
    # ---- over-tunic to the hips: the trunk grown by the cloth thickness, ragged hem
    gr = config.fdm_pick(0.4, 0.5)
    sops = [("add", Ellipsoid(c_, np.array(r_) + gr, R_), k) for c_, r_, R_, k in trunk]
    sops.append(("add", Cone((0, 0.25, Z(17.0)), (0, 0.3, Z(13.4)), 2.85 + gr, 3.2 + gr), 1.0))
    for sx in (-1, 1):
        sops.append(("add", Sphere(sh[sx], 1.2 + gr), 0.9))

    def tun_hem_z(X, Y):
        ang = np.arctan2(X, -(Y - 0.3))
        return Z(13.5) + 0.35 * np.sin(ang * 5.0 + 0.5) + 0.15 * np.sin(ang * 13.0)

    def cut(X, Y, Zg, d):
        return smax(d, tun_hem_z(X, Y) - Zg, config.fdm_pick(0.25, 0.35))
    dt = layer(f, sops, cut)
    in_tunic = member(f, dt)
    texture(f, in_tunic, 0.04, 0.5, seed + 4, stretch=(1.0, 1.0, 0.4))
    fray(f, dt, lambda X, Y, Zg: Zg - tun_hem_z(X, Y), config.fdm_pick(0.35, 0.3), 0.4, seed + 31, w=0.45)
    # ---- rope belt over the tunic, knotted at the left hip
    belt = []
    for a in np.radians(np.arange(0, 360, 12)):
        p = f.surface_point((0, 0.3, Z(16.6)), (math.cos(a), math.sin(a), 0), t_max=8.0)
        if p is not None:
            belt.append(p + grad(f, p) * 0.25)
    for op, p, k in rope_ops(belt + belt[:1], config.fdm_pick(0.42, 0.62)):
        f.apply(p, op, k)
    kp = f.surface_point((0, 0.3, Z(16.6)), (math.cos(math.radians(-35)), math.sin(math.radians(-35)), 0), t_max=8.0)
    if kp is not None:
        nk = grad(f, kp)
        knot = kp + nk * 0.45
        f.add(Sphere(knot, 0.7), k=0.15)
        for i, a in enumerate((-25.0, -45.0)):
            pts = [knot]
            for dz in np.arange(0.8, 4.8, 0.8):
                q = f.surface_point((0, 0.3, Z(16.6) - dz), (math.cos(math.radians(a)), math.sin(math.radians(a)), 0.0), t_max=9.0)
                if q is not None:
                    pts.append(q + grad(f, q) * (0.42 + 0.05 * i))
            for op, p, k in rope_ops(pts, config.fdm_pick(0.36, 0.58), twist=2.6):
                f.apply(p, op, k)
    # tin cup hanging by its handle from the belt on the right hip
    ca = math.radians(196)
    cp = f.surface_point((0, 0.3, Z(15.0)), (math.cos(ca), math.sin(ca), 0), t_max=8.0)
    if cp is not None:
        nc = _n(grad(f, cp) * np.array([1, 1, 0.0]))
        cc = cp + nc * 0.72 - UP * 0.4
        wall = config.fdm_pick(0.45, 0.76)  # FDM: a shallow dish of a mouth rather than a thin-walled cup
        inner = Cone(cc - UP * (0.3 if not config.FDM else -0.4), cc + UP * 0.95, 0.66 - wall + 0.05, 0.76 - wall + 0.05)
        f.add(Diff(Cone(cc - UP * 0.65, cc + UP * 0.65, 0.66, 0.76), inner, 0.08), k=0.12)
        f.add(Torus(cc + UP * 0.62, UP, 0.74, rf(0.13)), k=0.04)  # rolled rim
        f.sub(Sphere(cc + nc * 0.85 + np.cross(UP, nc) * 0.3 + UP * 0.1, 0.32), k=0.15)  # dent
        tg = np.cross(UP, nc)
        hc_ = cc + tg * 0.85 + UP * 0.15
        f.add(Torus(hc_, nc, 0.45, config.fdm_pick(0.34, 0.5)), k=0.05)  # handle
        bp = f.surface_point((0, 0.3, Z(16.6)), (math.cos(ca + 0.25), math.sin(ca + 0.25), 0), t_max=8.0)
        if bp is not None:
            f.add(Cone(hc_ + UP * 0.45, bp + grad(f, bp) * 0.3, config.fdm_pick(0.36, 0.5)), k=0.06)  # thong to the belt
    # ---- head (naturalistic, aged and gaunt)
    Jh = {"hs": HS, "head": head_c, "Rh": head_R}
    hb, hd, P = bk.head_ops(Jh, hair=None, ears=False, age=1.0, jaw=0.9)
    f.apply_ops(hb + hd + face_ops(P, HS))

    def jaw(Pp):  # stubble: fine bumps on the jaw, chin and upper lip
        q = (Pp - head_c) @ head_R / HS
        return (q[:, 1] < -0.9) & (q[:, 2] < -0.95) & (q[:, 2] > -2.5)
    if not config.FDM:
        texture(f, jaw, 0.022, 0.12, seed + 6, band=0.2)
    # ---- shawl: flat wool lying close over the hunched back and shoulders, zig-zag hem, frayed
    sh_parts = [Ellipsoid(c_, r_, R_) for c_, r_, R_, _k in trunk[1:]]
    for sx in (-1, 1):
        sh_parts.append(Sphere(sh[sx] + np.array([0, 0.1, 0.0]), 0.75))

    def keep_s(X, Y, Zg):
        lz = (X - waist[0]) * lean[0, 2] + (Y - waist[1]) * lean[1, 2] + (Zg - waist[2]) * lean[2, 2]
        ang = np.arctan2(X - waist[0], -(Y - waist[1]))
        zz = 3.5 + 0.45 * np.abs(np.sin(ang * 4.0)) + 0.12 * np.sin(ang * 11.0)
        return zz - lz
    shawl = Garment(sh_parts, gr + config.fdm_pick(0.5, 0.6), k=1.0, keep=keep_s)
    ds = layer(f, [("add", shawl, 0.0)])
    texture(f, member(f, ds), 0.025, 0.9, seed + 8, stretch=(1.0, 1.0, 0.6))
    fray(f, ds, keep_s, config.fdm_pick(0.4, 0.35), 0.4, seed + 33, w=0.45)
    if not config.FDM:  # fold grooves radiating from the neck over the shoulders and down the back
        for a in range(-160, 181, 22):
            if -40 < a < 40:
                continue  # under the chin, hidden by the head
            ar = math.radians(a)
            rays = [(L.p((0, 0.4, z)), lean @ np.array([math.sin(ar), -math.cos(ar), -0.15])) for z in np.linspace(6.6, 4.0, 6)]
            grooves(f, trace(f, rays, out=0.02, t_max=7.0), 0.13)
    # ---- patches and a darn
    patch(f, (0, 0.3, Z(8.0)), (-0.4, -1.0, 0.0), 1.9, 1.6, seed + 11)  # robe front
    patch(f, (0, 0.3, Z(7.0)), (0.3, 1.0, 0.0), 1.7, 2.0, seed + 12)  # robe back
    patch(f, L.p((0, 0.3, 2.5)), lean @ np.array([1.0, 0.1, 0.0]), 1.4, 1.2, seed + 13)  # tunic, left flank
    patch(f, L.p((0, 0.6, 5.0)), lean @ np.array([0.55, 1.0, 0.4]), 1.5, 1.3, seed + 14)  # shawl, back left
    patch(f, L.p((1.4, 0.6, 4.8)), lean @ np.array([0.6, 0.5, 0.8]), 1.2, 1.1, seed + 15, darn=True)  # shawl, left shoulder blade
    # ---- sack on the back, slung from a rope over the right shoulder
    q = f.surface_point(L.p((-0.3, 0.8, 3.0)), lean @ _n(np.array([-0.2, 1.0, -0.2])), t_max=8.0)
    if q is not None:
        nq = grad(f, q)
        sc = q + nq * 1.2 - UP * 0.1
        Ms = _basis(UP, -nq)
        f.add(Ellipsoid(sc, np.array([2.2, 1.3, 1.85]), Ms), k=0.45)  # body of the sack, slumped against the back
        f.add(Ellipsoid(sc + Ms @ np.array([1.0, -0.25, -0.8]), np.array([1.1, 0.95, 1.0]), Ms), k=0.35)  # lumps of the contents
        f.add(Ellipsoid(sc + Ms @ np.array([-1.1, -0.3, 0.3]), np.array([0.95, 0.85, 0.9]), Ms), k=0.35)
        f.add(Ellipsoid(sc + Ms @ np.array([0.2, -0.35, 0.9]), np.array([0.9, 0.8, 0.75]), Ms), k=0.35)
        if not config.FDM:
            for a_, b_ in (((-0.35, 1.5), (-1.3, -0.4)), ((0.0, 1.6), (0.15, -1.0)), ((0.35, 1.5), (1.4, -0.2))):  # gathers fanning from the neck
                p0, p1 = sc + Ms @ np.array([a_[0], -1.25, a_[1]]), sc + Ms @ np.array([b_[0], -1.25, b_[1]])
                grooves(f, trace(f, [(sc, p0 - sc), ((sc + Ms @ np.array([(a_[0] + b_[0]) / 2, 0, (a_[1] + b_[1]) / 2])), (p0 + p1) / 2 - sc), (sc, p1 - sc)], t_max=4.0), 0.12)
        neck = sc + Ms @ np.array([-0.3, 0.1, 2.05])
        f.add(Cone(sc + Ms @ np.array([-0.1, 0.05, 1.0]), neck, 0.7, 0.42), k=0.25)  # gathered neck
        f.add(Cone(neck, neck + Ms @ np.array([-0.2, -0.1, 0.55]), 0.42, 0.62), k=0.1)  # ruffled mouth above the tie
        f.add(Torus(neck - Ms @ np.array([0, 0, 0.05]), Ms[:, 2], 0.46, rf(0.16)), k=0.04)  # cinch cord
        if not config.FDM:
            for a in np.radians(np.arange(0, 360, 40)):  # gathers below the tie
                d_ = Ms @ np.array([math.cos(a), math.sin(a), 0.0])
                f.sub(Cone(neck - Ms[:, 2] * 0.15 + d_ * 0.47, sc + Ms[:, 2] * 0.55 + d_ * 1.05, 0.07), k=0.04)
        # the rope: from the sack's neck up the back, over the right shoulder, ending tucked under the shawl
        rays = [(L.p((-0.9, 0.6, 5.0)), lean @ np.array([-0.2, 1.0, 0.25])),
                (L.p((-1.5, 0.4, 5.6)), lean @ np.array([-0.25, 0.6, 1.0])),
                (L.p((-1.9, 0.0, 5.7)), lean @ np.array([-0.15, 0.0, 1.0])),
                (L.p((-1.8, -0.3, 5.4)), lean @ np.array([-0.15, -0.7, 0.8]))]
        pts = [neck + Ms[:, 2] * 0.05] + trace(f, rays, out=0.3, t_max=6.0)
        for op, p, k in rope_ops(pts, config.fdm_pick(0.34, 0.55), twist=2.6):
            f.apply(p, op, k)
    # ---- hood: loose over the skull and drawn forward round the face, a soft point sagging down the
    # back, sides falling to the shoulders; open under the chin so the scrawny throat shows
    lh = Local(head_c, head_R, HS)
    hood_parts = [lh.ell((0, 0.35, 0.3), (1.95, 2.28, 2.15)),
                  lh.cone((0, 1.8, 1.2), (0.15, 3.4, -1.7), 1.05, 0.45),  # the point, sagging down the back
                  Cone(lh.p((0, 0.8, -0.7)), L.p((0, 0.7, 6.5)), 1.7 * HS, 1.9),  # sides falling to the shoulders
                  Ellipsoid(L.p((0, 1.0, 6.1)), (2.4, 2.2, 0.9), lean)]  # lies on the shawl

    def keep(X, Y, Zg):  # the hood ends at the jaw in front, lower down the sides and back
        lz = ((X - head_c[0]) * head_R[0, 2] + (Y - head_c[1]) * head_R[1, 2] + (Zg - head_c[2]) * head_R[2, 2]) / HS
        ly = ((X - head_c[0]) * head_R[0, 1] + (Y - head_c[1]) * head_R[1, 1] + (Zg - head_c[2]) * head_R[2, 1]) / HS
        tz = (X - waist[0]) * lean[0, 2] + (Y - waist[1]) * lean[1, 2] + (Zg - waist[2]) * lean[2, 2]
        ty = (X - waist[0]) * lean[0, 1] + (Y - waist[1]) * lean[1, 1] + (Zg - waist[2]) * lean[2, 1]
        k_head = -1.9 - 0.3 * np.clip(ly + 1.6, 0.0, 1.0) - 2.0 * np.clip(ly + 0.6, 0.0, 1.0) ** 1.5 - lz
        k_chest = 6.9 - tz - 3.0 * np.clip(ty + 0.2, 0.0, 1.0)  # nothing below the collarbones in front
        return np.maximum(k_head, k_chest)
    opening = lh.ell((0, -2.85, -0.7), (1.6, 1.75, 2.05))
    holes = [opening, lh.ell((-2.25, 0.9, 0.7), (0.45, 0.55, 0.7))]  # face opening, rip in the side
    hood = Garment(hood_parts, config.fdm_pick(0.6, 0.7), k=0.9, keep=keep, holes=holes)
    dh = layer(f, [("add", hood, 0.0)])
    texture(f, member(f, dh), 0.03, 0.8, seed + 7, stretch=(1.0, 1.0, 0.5))
    fray(f, dh, opening, config.fdm_pick(0.22, 0.2), 0.42, seed + 32, w=0.35)
    fray(f, dh, keep, config.fdm_pick(0.3, 0.25), 0.4, seed + 34, w=0.35)
    if not config.FDM:  # drape grooves (resin: at FDM size they leave walls under the minimum)
        hc = head_c + head_R @ (np.array([0, 0.5, 0.3]) * HS)
        for a in (-62, -36, -12, 14, 40, 66):  # from the opening back over the crown
            ar = math.radians(a)
            rays = [(hc, head_R @ np.array([math.sin(ar) * 0.95, -0.55 + 1.3 * u, math.cos(ar) * (0.95 - 0.3 * u)]))
                    for u in np.linspace(0.25, 1.0, 6)]
            grooves(f, trace(f, rays, out=0.02, t_max=5.0), 0.11 * HS)
        for sx in (-1, 1):  # folds hanging from the point and down the sides
            rays = [(hc, head_R @ np.array([sx * (0.5 + 0.4 * u), 0.9 + 0.3 * u, 0.6 - 1.5 * u])) for u in np.linspace(0, 1, 5)]
            grooves(f, trace(f, rays, out=0.02, t_max=5.0), 0.12 * HS)
            rays = [(hc, head_R @ np.array([sx * 1.0, -0.3 + 0.4 * u, -0.2 - 1.2 * u])) for u in np.linspace(0, 1, 5)]
            grooves(f, trace(f, rays, out=0.02, t_max=5.0), 0.12 * HS)
    # ---- cloth bands on the shins, wrapped feet with the toes out
    for sx in (-1, 1):
        k_, a_ = knees[sx], ankles[sx]
        ax = _n(a_ - k_)
        u = _n(np.cross(ax, (0.3, 0.6, 0.2)))
        v = np.cross(ax, u)
        for j, t_ in enumerate(np.linspace(0.62, 0.98, 5)):  # spiral bands, overlapping
            c0 = lerp(k_, a_, t_)
            tilt = ax * 0.3 * (1 if j % 2 else -1)
            ring = []
            for a in np.radians(np.arange(0, 361, 30)):
                d = math.cos(a) * u + math.sin(a) * v + tilt * math.cos(a)
                p = f.surface_point(c0, d, t_max=3.0)
                if p is not None:
                    ring.append(p)
            tube(f, ring, rf(0.33), k=0.12)
        a, fw, fc = feet[sx]
        sd = np.cross(fw, (0, 0, 1))
        for t_ in (-0.4, 0.15, 0.7):  # wrapping bands across the foot
            c0 = np.array([*(a[:2] + fw[:2] * (1.35 + t_ * 1.2)), g + 0.7])
            ring = []
            for b in np.radians(np.arange(0, 181, 20)):
                d = math.cos(b) * sd + math.sin(b) * np.array([0, 0, 1.0]) + fw * 0.25 * (1 if t_ > 0 else -1)
                p = f.surface_point(c0, d, t_max=3.0)
                if p is not None:
                    ring.append(p)
            tube(f, ring, rf(0.33), k=0.12)
        for j, x in enumerate((-0.6, -0.2, 0.2, 0.55, 0.85)):  # bare toes poking out of the wrappings
            tp = fc + fw * (1.75 - 0.25 * abs(x)) + sd * x * 1.0 * (-sx)
            tp[2] = g + 0.32 - 0.04 * j
            r_ = 0.36 if j == 0 else 0.3
            f.add(Ellipsoid(tp, (r_, r_ * 1.25, r_), _basis((0, 0, 1), fw)), k=0.15)
            if not config.FDM:
                f.sub(Ellipsoid(tp + fw * r_ * 0.9 + np.array([0, 0, 0.12]), (r_ * 0.6, 0.1, r_ * 0.4), _basis(fw, (0, 0, 1))), k=0.04)  # nails
    # ---- crook: knotted staff from the ground, hook curling forward, rag tied below it
    hd_ = _n(np.array([0.08, -0.05, 1.0]))
    base_p = np.array([hand_r[0] - hd_[0] * (hand_r[2] - g) / hd_[2], hand_r[1] - hd_[1] * (hand_r[2] - g) / hd_[2], H - 0.2])
    rs = config.r_haft(0.5)
    top = hand_r + hd_ * 7.6
    tube(f, [base_p, lerp(base_p, top, 0.5) + np.array([0.08, 0.05, 0]), top], [rs * 1.1, rs, rs * 0.95], k=0.05)
    for t_ in (0.18, 0.42, 0.86):  # knots
        f.add(Sphere(lerp(base_p, top, t_) + np.array([0.12, -0.08, 0]), rs * 1.35), k=0.1)
    C = top + np.array([0, -1.25, 0.0])
    hook = [C + 1.25 * (np.array([0, math.sin(a), 0]) * -1.0 + np.array([0, 0, math.cos(a)])) for a in np.radians(np.linspace(-90, 120, 12))]
    tube(f, [top] + hook, rs * 0.95, k=0.05)
    f.add(Sphere(hook[-1], rs * 1.05), k=0.06)
    rag = top - hd_ * 0.8
    f.add(Cone(rag - hd_ * 0.35, rag + hd_ * 0.35, rs + 0.35), k=0.12)  # rag knot
    for j, d in enumerate(((0.35, 0.5, -1.0), (-0.1, 0.65, -1.0))):  # rag ends
        e = rag + np.array(d) * (1.8 - 0.4 * j)
        f.add(Box(lerp(rag, e, 0.5), (0.35, 0.25 + config.fdm_pick(0.0, 0.1), float(np.linalg.norm(e - rag)) / 2), 0.12,
                  _basis(e - rag, (1.0, 0, 0))), k=0.1)
    f.apply_ops(bk.grip_ops(hand_r, hd_, (-1.0, 0.1, 0.1), rs, s=1.08))
    # ---- bowl on the upturned left palm, fingers curled up its side
    f.apply_ops(open_hand_ops(bowl_c + np.array([0.05, 0.75, -0.9]), (0.0, -1.0, 0.1), (0, 0, 1.0), s=1.08, spread=0.6))
    rb, hb_ = 1.65, 0.95
    outer = Ellipsoid(bowl_c, (rb, rb, hb_ * 1.4))
    above = Box(bowl_c + np.array([0, 0, 2.0]), (3.0, 3.0, 2.0))
    inner = Ellipsoid(bowl_c + np.array([0, 0, 0.1]), (rb - config.fdm_pick(0.45, 0.7), rb - config.fdm_pick(0.45, 0.7), hb_ * 1.4 - 0.45))
    f.add(Diff(Diff(outer, above, 0.05), inner, 0.08), k=0.08)
    f.add(Cone(bowl_c + np.array([0, 0, -hb_ * 1.3]), bowl_c + np.array([0, 0, -hb_ * 1.05]), 0.8), k=0.12)  # foot ring
    ring = [bowl_c + np.array([(rb - 0.2) * math.cos(a), (rb - 0.2) * math.sin(a), -0.05]) for a in np.radians(np.arange(0, 361, 15))]
    tube(f, ring, rf(0.32), k=0.06)  # rolled rim
    for q_, n_ in (((0.2, 0.1, -0.85), (0.15, 0, 1.0)), ((-0.45, -0.3, -0.75), (-0.3, 0.2, 1.0))):  # coins
        f.add(Disc(bowl_c + np.array(q_), n_, 0.48, config.fdm_pick(0.3, 0.6), rr=0.1), k=0.03)
    for i, x in enumerate((-0.6, -0.2, 0.2, 0.6)):  # fingertips curled up the bowl's side
        q_ = bowl_c + np.array([x * 1.6, -rb * 0.55 - 0.1, -0.55])
        f.add(Cone(q_ + np.array([0, 0.45, -0.45]), q_ + np.array([0, -0.25, 0.2]), rf(0.26), rf(0.23)), k=0.12)
    # ---- base vignette
    f.apply_ops(props)
    if not config.FDM:  # ripple rings round the crook's foot in the puddle
        for r_ in (0.75, 1.2):
            f.sub(Torus(np.array([base_p[0], base_p[1], H + 0.5]), UP, r_, 0.07), k=0.03)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    cz = head_c + head_R @ (np.array(CRANIUM[0], float) * HS)
    HEAD_TOP = float(cz[2] + HS * math.sqrt(sum((head_R[2, i] * r) ** 2 for i, r in enumerate(CRANIUM[1]))) - H)
    base, _ = textured_base(D, "cobblestone", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the head (under the hood) above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/beggar.py",
#  "items": [
#   {"id": "detail:beggar", "name": "Beggar", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/beggar.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["barefoot", "bread", "hood", "hunched", "patches", "puddle", "rags", "straw", "stubble"],
#     "gear": ["bowl", "coins", "crook", "rope", "sack", "tin cup"],
#     "pose": ["shuffling"],
#     "race": ["human"],
#     "role": ["beggar"]}}
#  ]}
# ///
