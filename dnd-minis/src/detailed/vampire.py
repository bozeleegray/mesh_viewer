"""Vampire, Medium, 25 mm base: an undead noble rising to strike in a crypt, the left arm flung up and
out holding the edge of its great cape so it spreads behind like a wing, the right hand reaching
forward, fingers hooked into long-nailed claws, lips drawn back from the fangs.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `boot_ops`, `head_ops`):
tall and slender. Dress: a coat cut away from the waist front to the sides and falling round the hips to
tails split by a vent at the back (`membrane.membrane_ops` panels with a faced front edge), a waist seam,
turned-back cuffs, a waistcoat with a row of buttons, a jabot of pleated tiers cascading down the chest
under a brooch, close trousers into tall boots. The cape (`membrane.membrane_ops`) hangs from both
shoulders, the left edge carried up and out by the raised fist, billowing behind and pooling on the
floor, with drape folds radiating from the fist over its outer face (placed by probing the field for the
rearmost solid) and a rolled lining edge down both free edges; a high stiff collar flares up behind the
head with a rolled edge. Head: slicked-back hair (`HairCap`, a shell over the cranium cut along a clean
hairline with a widow's peak) with combed strands, pointed ears, a sharp brow, hollow cheeks, a long
straight nose, the mouth open on two long fangs. Clawed right hand (`ghoul._hand`) with long nails and a
signet ring.

Base (flagstone): a crypt floor with a cracked coffin lid lying behind, a toppled goblet and three
candles with wax drips and flames.

Engraved HP 144 (SRD 5.1 Vampire).

Conventions: millimetres, Z up, the vampire faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, OpList, Prim, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, boot_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.membrane import membrane_ops, polyline

META = {"name": "Vampire", "diam": 25.0, "size": "M", "height": 25.0, "color": (96, 84, 104)}
TAGS = {"category": "monster", "race": "vampire", "creature_type": "undead", "role": "noble",
        "weapons": ["claws", "bite"], "gear": ["cape", "coat", "boots", "brooch", "coffin lid", "goblet"],
        "armor": "none", "features": ["fangs", "high collar", "widow's peak", "pointed ears", "claws"],
        "pose": "cape flung out, claw reaching"}
HEAD_TOP = None


class HairCap(Prim):
    """Slicked-back hair in the head frame (P(q) = C + R @ (q * s)): a shell just over the cranium, cut
    off in front along a clean hairline that recedes at the temples and dips to a widow's peak, and
    falling lower at the back to the nape."""

    def __init__(self, C, R, s, c=(0.0, 0.4, 0.5), r=(2.1, 2.32, 2.1)):
        self.C, self.R, self.s = np.asarray(C, float), np.asarray(R, float), float(s)
        self.c, self.r = np.asarray(c, float), np.asarray(r, float)

    def bbox(self):
        e = (np.abs(self.c).max() + self.r.max()) * self.s + 0.2
        return self.C - e, self.C + e

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.C[0], Y - self.C[1], Z - self.C[2]
        R = self.R
        qx, qy, qz = ((R[0, i] * dx + R[1, i] * dy + R[2, i] * dz) / self.s for i in range(3))
        ex, ey, ez = (qx - self.c[0]) / self.r[0], (qy - self.c[1]) / self.r[1], (qz - self.c[2]) / self.r[2]
        de = (np.sqrt(ex * ex + ey * ey + ez * ez) - 1.0) * self.r.min()
        yh = -1.45 + 0.6 * (qx / 1.6) ** 2 - 0.5 * np.exp(-(qx / 0.38) ** 2)  # hairline: temples back, widow's peak
        zl = -0.25 - 1.0 * np.clip((qy + 0.4) / 2.4, 0.0, 1.0)  # lower edge: above the ears, down to the nape
        return np.maximum(de, np.maximum((yh - qy) * 0.8, (zl - qz) * 0.8)) * self.s


def build(seed=1441):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.12, 0.12))
    Z = lambda z: H + z  # noqa: E731
    rf = config.r_feature
    pose = {"scale": 1.0, "pelvis": (0.0, 1.0, Z(14.4)), "pelvis_rot": (4, 0, -8), "chest_rot": (6, 0, -6),
            "head_rot": (-6, 0, 10), "span_mul": 0.95, "head_scale": 1.06, "leg_mul": 1.03,
            "ankle": {-1: (-2.4, 3.4, Z(1.5)), 1: (2.0, -2.0, Z(1.5))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.1, -1.0, 0.0)},
            "hand": {-1: (-3.8, -8.4, Z(18.0)), 1: (8.4, 1.4, Z(25.0))},
            "elbow_pole": {-1: (-0.8, 0.3, -0.8), 1: (0.9, 0.6, -0.6)}}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=-0.4, chest_mul=0.95)
    det = []
    Pp = lambda q: J["pelvis"] + J["Rp"] @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.0)
        ops += leg_ops(J, sx, trouser=0.95)
        b, d = boot_ops(J, sx, cuff=False, top=0.6, ground=Z(0.0))
        ops += b
        det += d
    # coat skirts: open at the front, round the hips, falling to tails split by a vent at the back
    skirt = []
    for sx in (-1, 1):
        Af = polyline([Pp((sx * 0.95, -2.35, 1.1)), Pp((sx * 2.45, -1.95, -1.6)), Pp((sx * 3.3, -0.4, -4.6))])  # cut away to the sides
        Bv = polyline([Pp((sx * 0.32, 2.35, 1.1)), Pp((sx * 0.36, 2.95, -3.0)), Pp((sx * 0.42, 3.4, -6.7))])
        skirt += membrane_ops(Af, Bv, config.fdm_pick(0.8, 1.0), nu=9, nv=5, sag=0.9, hint=(sx, 0.5, 0.0))
        for ua, ub in zip(np.linspace(0, 1, 8)[:-1], np.linspace(0, 1, 8)[1:]):  # the coat's front edge, faced
            skirt.append(("add", Cone(Af(ua), Af(ub), rf(0.4), rf(0.42)), 0.1))
    ops += skirt
    ops.append(("add", Torus(Pp((0, 0.2, 1.15)), J["Rp"] @ np.array([0, 0, 1.0]), 2.75, rf(0.36)), 0.15))  # the waist seam
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.92)
    ops.append(("add", HairCap(J["head"], J["Rh"], J["hs"], r=(2.2, 2.42, 2.25)), 0.08))  # slicked-back hair, a crisp hairline
    ops += hb
    det += hd
    # left fist raised, gripping the cape edge
    hl = J[("hand", 1)]
    fb, fd = fist_ops(hl, np.array([0, 0, 1.0]), _n(hl - J[("elbow", 1)]), s=1.0, rh=0.4)
    ops += fb
    det += fd
    hops = OpList()
    wr = J[("wrist", -1)]
    fw_ = _n(J[("hand", -1)] - J[("elbow", -1)])
    pnv = np.array([0, -0.2, -1.0])
    _hand(hops, wr, fw_, pnv, s=1.05, spread=22.0, curl=40.0, talon=1.55)  # long nails
    pn_ = _n(pnv - fw_ * (pnv @ fw_))
    sd_ = _n(np.cross(pn_, fw_))
    knk = wr + fw_ * 0.75 * 1.05 + fw_ * 0.7 * 1.05 + sd_ * 0.5 * 0.32 * 1.05  # the ring finger's knuckle (as ghoul._hand)
    ring = knk + fw_ * 0.3 - pn_ * 0.36
    hops.add(Ellipsoid(ring, np.array([0.3, 0.16, 0.3]) * config.fdm_pick(1.0, 1.6), np.stack([sd_, -pn_, fw_], 1)), 0.05)  # signet ring
    # ---- the cape: from the shoulders, the left edge carried up and out by the fist, pooling behind
    back = J["Rc"] @ np.array([0, 1.0, 0])
    shL, shR = J[("sh", 1)] + back * 1.0, J[("sh", -1)] + back * 1.0
    A = polyline([shL, hl + np.array([0.0, 0.3, 0.2]), hl + np.array([1.3, 3.2, -9.0]), np.array([8.0, 7.0, Z(0.6)])])
    B = polyline([shR, shR + np.array([-2.0, 2.4, -6.0]), np.array([-6.0, 8.2, Z(0.6)])])
    cape = membrane_ops(A, B, config.fdm_pick(0.85, 1.0), nu=20, nv=9, scallop=0.0, sag=3.3, hint=(0, 1.0, 0.1))
    for E_, u0 in ((A, 0.1), (B, 0.06)):  # the rolled lining edge down both free edges
        us = np.linspace(u0, 1.0, 14)
        for ua, ub in zip(us[:-1], us[1:]):
            cape.append(("add", Cone(E_(ua), E_(ub), rf(0.42), rf(0.42)), 0.12))
    # the high stiff collar standing up behind the head
    nb = J["neck"] + back * 1.2
    C0 = polyline([nb + J["Rc"] @ np.array([-2.0, -0.6, 0.0]), nb + J["Rc"] @ np.array([0, 0.5, 0]), nb + J["Rc"] @ np.array([2.0, -0.6, 0.0])])
    C1 = polyline([nb + J["Rc"] @ np.array([-3.6, 1.1, 3.2]), nb + J["Rc"] @ np.array([0, 2.3, 3.7]), nb + J["Rc"] @ np.array([3.6, 1.1, 3.2])])
    collar = membrane_ops(lambda u: C0(u), lambda u: C1(u), config.fdm_pick(0.85, 0.9), nu=10, nv=4, hint=(0, 1.0, 0))
    us = np.linspace(0.0, 1.0, 10)
    for ua, ub in zip(us[:-1], us[1:]):  # the collar's stiff rolled edge
        collar.append(("add", Cone(C1(ua), C1(ub), rf(0.4), rf(0.4)), 0.1))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(29.0)), h)
    f.apply_ops(ops + cape + collar)
    # ---- drape folds radiating from the raised fist over the cape's outer face (found by probing for the
    # rearmost solid along +Y), widening to the hem
    fops = []
    ys = np.arange(-5.0, 7.0, 0.05)
    for k_ in range(7):
        S_ = A(0.13) + (B(0.06) - A(0.13)) * 0.06 * k_
        w_ = k_ / 6
        E_ = A(0.97) * (1 - w_) + B(0.97) * w_
        found = []
        for t_ in np.linspace(0.1, 1.0, 10):
            q = S_ + (E_ - S_) * t_
            pts = np.stack([np.full_like(ys, q[0]), q[1] + ys, np.full_like(ys, q[2])], 1)
            vals = f.sample(pts)
            inside = np.nonzero(vals < -0.05)[0]
            if len(inside):
                found.append((t_, pts[inside[-1]] - np.array([0, 0.12, 0])))
        if len(found) < 3:
            continue
        ts_ = np.array([a for a, _ in found])
        cs_ = np.array([b for _, b in found])
        cs_[1:-1, 1] = 0.25 * cs_[:-2, 1] + 0.5 * cs_[1:-1, 1] + 0.25 * cs_[2:, 1]  # smooth the probed depth
        for i_ in range(len(cs_) - 1):
            if np.linalg.norm(cs_[i_ + 1] - cs_[i_]) < 3.0:
                fops.append(("add", Cone(cs_[i_], cs_[i_ + 1], rf(0.3 + 0.5 * ts_[i_]), rf(0.3 + 0.5 * ts_[i_ + 1])), 0.3))
    f.apply_ops(fops)
    for op, p, k in det + hops.ops:
        f.apply(p, op, k)
    hs = J["hs"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, J["Rh"])  # noqa: E731
    # ---- face: widow's peak, pointed ears, brow, hollow cheeks, open mouth with fangs
    for sx in (-1, 1):
        f.add(Cone(P((sx * 1.85, 0.2, -0.3)), P((sx * 2.7, 0.75, 0.8)), rf(0.45), _tip(0.12)), k=0.2)  # pointed ears
        f.sub(E((sx * 1.2, -1.6, -1.0), (0.38, 0.45, 0.5)), k=0.2)  # hollow cheeks
        f.add(E((sx * 0.62, -2.0, 0.38), (0.5, 0.22, 0.16)), k=0.08)  # sharp brow
        f.add(Cone(P((sx * 0.32, -2.2, -1.38)), P((sx * 0.3, -2.25, -1.85)), rf(0.16), _tip(0.07)), k=0.02)  # fangs
    f.sub(E((0, -2.3, -1.55), (0.55, 0.3, 0.22)), k=0.08)  # the snarl
    gr = config.fdm_pick(0.13, 0.17) * hs
    for x in np.linspace(-1.7, 1.7, 10):  # combed strands: grooves following the hair's surface front to back
        prev = None
        for y in np.linspace(-1.3, 2.7, 14):
            w2 = 1.0 - (x / 2.2) ** 2 - ((y - 0.4) / 2.42) ** 2
            if w2 <= 0.02:
                prev = None
                continue
            q = P((x, y, 0.5 + 2.25 * np.sqrt(w2)))
            if prev is not None:
                f.sub(Cone(prev, q, gr), k=0.03)
            prev = q
    # ---- jabot, brooch, waistcoat buttons, coat cuffs and lapels
    pr_ = config.fdm_pick(0.3, 0.5)
    for j in range(5):  # the jabot: tiers of vertical pleats cascading down from the throat, narrowing
        w_ = 0.9 - 0.13 * j
        for x_ in np.linspace(-w_, w_, 5):
            q = Pc((x_, -2.45 - 0.1 * j - 0.16 * (1 - (x_ / w_) ** 2), 2.15 - 0.5 * j))
            f.add(Ellipsoid(q, (pr_, pr_, 0.45), J["Rc"] @ rot_matrix(0, -18 * x_ / w_, 0)), k=0.08)
    f.add(Sphere(Pc((0, -2.6, 2.1)), rf(0.36)), k=0.05)  # brooch
    for j in range(3):
        f.add(Sphere(Pc((0.5, -2.2, -0.2 - 0.7 * j)), rf(0.22)), k=0.02)
    for sx in (-1, 1):
        f.add(Cone(Pc((sx * 1.2, -2.2, 2.0)), Pc((sx * 0.7, -2.2, -1.8)), rf(0.4), rf(0.3)), k=0.15)  # lapel edge
        el, wr2 = J[("elbow", sx)], J[("wrist", sx)]
        cuff = wr2 - (wr2 - el) * 0.15
        f.add(Cone(cuff, cuff - (wr2 - el) * 0.18, 0.95 * s, 0.85 * s), k=0.1)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=5.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- crypt floor: a cracked coffin lid behind, a toppled goblet
    Rl = rot_matrix(0, 0, -25)
    lc = np.array([-3.4, 7.4, Z(0.35)])
    gops = [("add", Box(lc, np.array([1.9, 3.6, 0.4]), 0.15, Rl), 0.0),
            ("add", Box(lc + Rl @ np.array([0, -1.0, 0.45]), np.array([0.25, 1.4, 0.15]), 0.05, Rl), 0.05),  # carved cross
            ("add", Box(lc + Rl @ np.array([0, -1.6, 0.45]), np.array([0.9, 0.25, 0.15]), 0.05, Rl), 0.05),
            ("sub", Cone(lc + Rl @ np.array([-2.2, 1.0, 0.5]), lc + Rl @ np.array([2.2, 1.8, 0.5]), 0.12), 0.03)]  # crack
    gc = np.array([-6.6, -5.4, Z(0.75)])
    ga = _n(np.array([1.0, 0.4, 0.0]))
    gops += [("add", Cone(gc, gc + ga * 1.6, 0.45, 0.85), 0.1),  # bowl, on its side
             ("add", Cone(gc - ga * 0.9, gc, 0.22, 0.25), 0.1),  # stem
             ("add", Cone(gc - ga * 1.15, gc - ga * 0.9, 0.7, 0.7), 0.05),  # foot
             ("add", Ellipsoid(gc + ga * 2.6 + np.array([0, 0, -0.55]), (1.3, 0.9, 0.2)), 0.2)]  # spilled wine
    cr = config.fdm_pick(0.48, 0.58)
    for cb, ch in ((lc + Rl @ np.array([1.1, 2.4, 0.4]), 2.2), (lc + Rl @ np.array([-1.0, 2.0, 0.4]), 1.5), (np.array([5.6, -6.2, Z(0.0)]), 1.9)):
        top_ = cb + np.array([0, 0, ch])
        gops += [("add", Cone(cb, top_, cr, cr * 0.94), 0.05),  # candle
                 ("add", Ellipsoid(top_ + np.array([0, 0, 0.62]), (rf(0.3), rf(0.3), 0.55)), 0.1),  # flame
                 ("add", Ellipsoid(top_ + np.array([cr * 0.8, 0, -0.45]), (rf(0.25), rf(0.25), 0.5)), 0.08),  # wax drips
                 ("add", Ellipsoid(top_ + np.array([-cr * 0.6, cr * 0.5, -0.7]), (rf(0.24), rf(0.24), 0.45)), 0.08)]
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (collar and raised hand excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/vampire.py",
#  "items": [
#   {"id": "detail:vampire", "name": "Vampire", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/vampire.jpg", "hp": 144, "armor_class": 16, "challenge": 13.0, "stat_block": "Vampire (SRD 5.1)", "engraved": "HP 144",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["bludgeoning", "necrotic", "piercing"],
#     "environment": ["forest", "hills", "mountain", "ruins", "shadowfell", "tomb", "urban"],
#     "features": ["claws", "fangs", "high collar", "pointed ears", "widow's peak"],
#     "gear": ["boots", "brooch", "cape", "coat", "coffin lid", "goblet"],
#     "origin": ["slavic"],
#     "pose": ["cape flung out, claw reaching"],
#     "race": ["vampire"],
#     "resistance": ["bludgeoning", "necrotic", "piercing", "slashing"],
#     "role": ["noble"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
