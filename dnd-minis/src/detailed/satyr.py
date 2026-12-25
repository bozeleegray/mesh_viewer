"""Satyr, Medium, 25 mm base: a goat-legged fey reveller caught mid-dance on a forest floor, its left
hoof up on a mossy tree stump, playing a set of panpipes held to its lips in both hands.

Body: a lean, bare human torso (pectorals, collarbones, a shallow abdomen with a navel, deltoids,
shoulder blades) leaning back a little and turned to its left, on goat legs: heavy furred haunches, a
forward knee, a slim shank back to a high hock, a long cannon bone, a fetlock with two dewclaws behind
it, a short pastern and a cloven hoof (two toes with a cleft between them, a coronet band). The fur is
shaggy goat hair in overlapping locks lying downward (`bugbear.StrandFur`), longest over the haunches,
shorter down the shank, with a ragged fringe of hanging tufts round the waist where the hair meets the
skin and feathering over each fetlock. A short goat tail flicks up behind.

Head: tilted back a little into the tune, cheeks full; a human face (brow, straight nose, eyes, lips on
the pipes) under a mop of curls, a pointed goatee, goat ears standing out sideways with hollowed
fronts, and two goat horns rising from the forehead and sweeping up and back, ridged with growth rings
and curving a little outward at the tips. An ivy wreath sits in the curls between the horns.

Gear: panpipes (seven reed tubes stepping down in length, a growth node on each, bound by two cord bands)
held at the lower lip, the hands cupping either end of the row; a leather baldric from the right
shoulder to the left hip carrying a shortsword in its scabbard behind the left hip; a cord belt over the
waist fringe with a wineskin (stoppered neck, a tie) at the right hip.

Base: forest earth; a sawn tree stump (bark ridges, growth rings on the top, two roots running into the
ground, a moss cushion) under the raised hoof, a cluster of three toadstools, a fallen oak leaf, an
acorn and pebbles. Engraved HP 31 (SRD 5.1 Satyr).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.biped import grad, lerp, limb_ops, rays_points, strap, tube
from detailed.bugbear import StrandFur
from detailed.canine import FlatCone, FurRegion, _basis, _n, _tip, fur_pass
from detailed.human import head_ops, two_bone
from detailed.kobold import catmull

META = {"name": "Satyr", "diam": 25.0, "size": "M", "height": 30.0, "color": (150, 120, 96)}
TAGS = {"category": "monster", "race": "satyr", "creature_type": "fey", "role": "reveller",
        "weapons": ["shortsword"], "gear": ["panpipes", "baldric", "scabbard", "wineskin", "ivy wreath",
                                             "tree stump", "toadstools", "acorn"],
        "armor": "none", "features": ["horns", "goat legs", "hooves", "fur", "tail", "goatee", "curly hair",
                                      "pointed ears", "musical instrument"],
        "pose": "dancing, playing panpipes"}

INFO = {}


def _rf(r):
    return config.r_feature(r)


# ------------------------------------------------------------------ parts
def _hoof_ops(top, bottom, fwd):
    """Cloven hoof from the pastern end `top` to the sole centre `bottom`: a coronet band, two toes
    (half-ellipsoids tilted forward) and a cleft between them. Returns (add ops, cut ops)."""
    top, bottom = np.asarray(top, float), np.asarray(bottom, float)
    fw = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.cross(fw, (0, 0, 1))
    up = np.array([0, 0, 1.0])
    ops = [("add", Cone(top + up * 0.2, bottom + up * 0.55 + fw * 0.15, 0.72, 0.8), 0.25),
           ("add", Cone(top - up * 0.05, top + up * 0.3, 0.86), 0.12)]  # coronet band
    for s in (-1, 1):
        c = bottom + sd * s * 0.43 + fw * 0.35 + up * 0.55
        M = _basis(up * 0.55 + fw * 0.85, sd * s)
        ops.append(("add", Ellipsoid(c, (0.5, 0.46, 0.95), M), 0.18))  # toe, sloping to the front
    cut = [("sub", Box(bottom + fw * 0.95 + up * 0.55, (config.fdm_pick(0.08, 0.17), 0.8, 0.75), 0.04,
                       _basis(up, fw)), 0.04)]  # cleft between the toes
    return ops, cut


def _pipes(f, top_c, X, Dn, Fw, r):
    """Panpipes: seven tubes in a row along X, open tops on a line through top_c, hanging along Dn,
    stepping down in length from the -X end. Bound by two cord bands. Returns tube centres and lengths."""
    pitch = 2.0 * r + 0.04
    lens = [4.6, 4.0, 3.5, 3.05, 2.65, 2.3, 2.0]
    xs = [(i - 3) * pitch for i in range(7)]
    tops = []
    for x, ln in zip(xs, lens):
        t = top_c + X * x
        b = t + Dn * ln
        f.add(Cone(t, b, r, r * 0.97), k=0.06)
        f.add(Sphere(b, r * 0.97), k=0.05)  # rounded, stopped end
        tops.append((t, ln))
    for x, ln in zip(xs, lens):
        t = top_c + X * x
        if not config.FDM:  # growth node on each reed
            f.add(Cone(t + Dn * (ln * 0.62 - 0.08), t + Dn * (ln * 0.62 + 0.08), r + 0.06), k=0.03)
    # cord bands across front and back of the row
    for dz in (0.55, 1.35):
        a = top_c + X * (xs[0] - r * 0.6) + Dn * dz
        b = top_c + X * (xs[-1] + r * 0.6) + Dn * dz
        f.add(Box((a + b) / 2, (np.linalg.norm(b - a) / 2, r + config.fdm_pick(0.1, 0.18), config.fdm_pick(0.17, 0.3)), 0.12,
                  np.stack([X, Fw, -Dn], 1)), k=0.04)
    return xs, lens


def _pipe_hand(f, c, out, fwd, dn, r, s=1.0):
    """Hand cupping the end of the pipe row: palm on the outer end tube (centre c), fingers across the
    front of the tubes, the thumb across the back. out: along the row, away from it. Returns the wrist."""
    out, fwd, dn = _n(out), _n(fwd), _n(dn)
    palm = c + out * (r + 0.42 * s)
    f.add(Ellipsoid(palm, np.array([0.48, 0.95, 1.05]) * s, np.stack([out, fwd, dn], 1)), k=0.15)
    rf = _rf(0.31 * s)
    for i in range(4):
        z = (-0.85 + 0.55 * i) * s
        a = palm + fwd * 0.55 * s + dn * z
        m = c + fwd * (r + rf * 0.7) + out * 0.15 + dn * z
        e = c + fwd * (r + rf * 0.5) - out * (1.05 - 0.12 * abs(i - 1.5)) * s + dn * z
        f.add(Cone(a, m, rf * 1.1, rf), k=0.08)
        f.add(Sphere(m, rf * 1.08), k=0.05)  # knuckle
        f.add(Cone(m, e, rf, rf * 0.9), k=0.06)
    t0 = palm - fwd * 0.5 * s - dn * 0.4 * s
    t1 = c - fwd * (r + 0.28) - out * 0.9 * s - dn * 0.3 * s
    f.add(Cone(t0, t1, _rf(0.3 * s), _rf(0.26 * s)), k=0.1)  # thumb behind the row
    return palm + out * 0.2 * s + dn * 1.15 * s - fwd * 0.15 * s


def _horn(f, P, sx, s=1.0):
    """Goat horn from the forehead, sweeping up and back and turning outward at the tip; growth rings."""
    pts = catmull([P((sx * 0.72, -1.25, 1.55)), P((sx * 0.95, -0.85, 2.75)), P((sx * 1.25, 0.35, 3.55)),
                   P((sx * 1.6, 1.85, 3.55)), P((sx * 2.0, 2.95, 2.85)), P((sx * 2.4, 3.45, 2.1))], 5)
    u = np.linspace(0, 1, len(pts))
    rs = [max(0.68 * s * (1 - t) ** 0.6, config.fdm_pick(0.33, 0.5)) for t in u]
    rs[-1] = config.fdm_pick(0.26, 0.5)
    for i in range(len(pts) - 1):
        f.add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), k=0.25 if i == 0 else 0.05)
    rings = config.fdm_pick((0.1, 0.17, 0.24, 0.31, 0.39, 0.47, 0.56, 0.66), (0.15, 0.35, 0.55))
    for t in rings:
        i = int(t * (len(pts) - 1))
        tg = _n(pts[i + 1] - pts[i])
        w = config.fdm_pick(0.06, 0.13)
        f.add(Cone(pts[i] - tg * w, pts[i] + tg * w, rs[i] + config.fdm_pick(0.07, 0.08)), k=0.03)
    return pts


def _leaf(f, base, tip, face, r=0.55, t=None, veins=True):
    """Small pointed leaf from base to tip, its flat face toward `face`."""
    base, tip = np.asarray(base, float), np.asarray(tip, float)
    t = config.fdm_pick(0.78, 1.0) if t is None else t
    ax = _n(tip - base)
    side = np.cross(_n(face), ax)
    f.add(FlatCone(base, tip, r, _tip(0.08), t, side, rr=0.12), k=0.06)
    f.add(FlatCone(base, lerp(base, tip, 0.55), r * 0.4, r * 0.85, t, side, rr=0.12), k=0.15)  # broad lobe
    if veins and not config.FDM:
        f.sub(Cone(base + _n(face) * t * 0.5, lerp(base, tip, 0.85) + _n(face) * t * 0.5, 0.05), k=0.02)


# ------------------------------------------------------------------ build
def build(seed=41):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.1)
    g = H + 0.05
    Z = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 32.5), h)
    n1, n2 = Noise3(0.9, seed + 1), Noise3(0.3, seed + 2)
    fine = not config.FDM

    def skin(X, Y, Z_):
        v = 0.02 * n1(X, Y, Z_)
        return v + 0.012 * n2(X, Y, Z_) if fine else v

    AMP = 0.04
    lean = rot_matrix(-6, 0, 10)  # leaning back, turned to its left
    pc = Z(0, 0.7, 14.2)
    tor = lambda q: pc + lean @ np.asarray(q, float)  # noqa: E731

    # --------------------------------------------------------------- trunk: furred haunches, bare torso
    ops = [("add", Ellipsoid(tor((0, 0.15, 0)), (2.55, 2.0, 1.85), lean), 0.0),  # haunches
           ("add", Displace(Ellipsoid(tor((0, -0.1, 2.6)), (2.05, 1.5, 1.95), lean), skin, AMP), 1.1),  # abdomen
           ("add", Displace(Ellipsoid(tor((0, 0.05, 5.4)), (2.65, 1.75, 2.3), lean), skin, AMP), 1.2),  # ribcage
           ("add", Ellipsoid(tor((0, 0.45, 6.3)), (2.45, 1.2, 1.8), lean), 0.9)]  # upper back
    sh = {sx: tor((sx * 2.95, 0.25, 6.95)) for sx in (-1, 1)}
    for sx in (-1, 1):
        ops.append(("add", Displace(Sphere(sh[sx], 1.05), skin, AMP), 0.8))  # deltoids
        ops.append(("add", Ellipsoid(tor((sx * 1.3, -1.2, 6.05)), (1.3, 0.45, 0.95), lean @ rot_matrix(8, 0, sx * 12)), 0.6))  # pectorals
        ops.append(("add", Ellipsoid(tor((sx * 1.35, 1.4, 6.3)), (0.9, 0.3, 1.1), lean @ rot_matrix(-8, 0, sx * 10)), 0.45))  # shoulder blades
        ops.append(("add", Cone(tor((sx * 0.4, -1.2, 7.55)), tor((sx * 2.6, -0.35, 7.45)), 0.3), 0.35))  # collarbones
        ops.append(("add", Ellipsoid(tor((sx * 1.75, -0.4, 3.0)), (0.6, 1.1, 1.7), lean @ rot_matrix(0, sx * 10, 0)), 0.6))  # obliques
    # neck and head: head tipped back a little, turned with the shoulders
    hc = Z(-0.35, -0.6, 26.0)
    hR = rot_matrix(-9, 0, 14)
    neck0 = tor((0, 0.25, 7.2))
    neck1 = hc + hR @ np.array([0, 0.35, -1.7])
    ops.append(("add", Displace(Cone(neck0, neck1, 1.2, 0.98), skin, AMP), 0.6))
    J = {"hs": 1.0, "head": hc, "Rh": hR}
    hb, hdet, P = head_ops(J, ears=False, hair="none", jaw=0.95)
    ops += hb
    for sx in (-1, 1):  # cheeks puffed round the pipes
        ops.append(("add", Ellipsoid(P((sx * 1.05, -1.6, -1.15)), (0.62, 0.5, 0.5), hR), 0.3))

    # --------------------------------------------------------------- goat legs
    up = np.array([0, 0, 1.0])
    legs = {}
    # right leg: weight-bearing; left leg: hoof up on the stump
    stump_c, stump_top = np.array([3.7, -3.3]), 4.0
    spec = {-1: dict(hip=tor((-1.6, 0.35, -0.3)), hock=Z(-2.0, 2.2, 4.7), fet=Z(-2.25, 0.5, 1.85),
                     htop=Z(-2.35, -0.35, 1.05), hbot=Z(-2.4, -0.75, 0.0), fwd=(-0.12, -1.0, 0)),
            1: dict(hip=tor((1.6, 0.35, -0.3)), hock=Z(3.0, 0.9, 8.4), fet=Z(3.4, -1.5, 5.95),
                    htop=Z(3.6, -2.55, 5.15), hbot=Z(3.7, -3.05, stump_top - 0.15), fwd=(0.12, -1.0, 0))}
    hoof_cut = []
    for sx, L in spec.items():
        knee, _ = two_bone(L["hip"], L["hock"], 5.4, 4.9, (sx * 0.15, -1.0, 0.25))
        Jl = [L["hip"], knee, L["hock"], L["fet"], L["htop"]]
        legs[sx] = Jl
        ops += limb_ops(Jl, [1.8, 0.95, 0.66, 0.48, 0.5], k=0.4, knuckle=1.1)
        ops.append(("add", Ellipsoid(lerp(Jl[0], Jl[1], 0.42) + np.array([0, 0.35, 0]), (1.9, 2.0, 2.9),
                                     _basis(Jl[1] - Jl[0], (0, -1, 0))), 0.7))  # heavy haunch
        ops.append(("add", Ellipsoid(lerp(Jl[1], Jl[2], 0.3) + np.array([0, 0.35, 0.05]), (1.0, 1.1, 1.9),
                                     _basis(Jl[2] - Jl[1], (0, 1, 0))), 0.45))  # gaskin
        ops.append(("add", Sphere(Jl[2] + np.array([0, 0.25, 0.1]), 0.6), 0.25))  # point of the hock
        ops.append(("add", Sphere(Jl[3] + np.array([0, 0.12, 0]), 0.55), 0.2))  # fetlock joint
        ho, hc_ = _hoof_ops(L["htop"], L["hbot"], L["fwd"])
        ops += ho
        hoof_cut += hc_

    # --------------------------------------------------------------- tail
    tb = tor((0, 1.9, 0.9))
    tt = tor((0, 3.3, 2.6))
    ops.append(("add", Cone(tb, tt, 0.75, 0.42), 0.4))

    # --------------------------------------------------------------- arms (posed to the pipes)
    X, Fw, Dn = hR[:, 0], -hR[:, 1], -hR[:, 2]
    r_p = config.fdm_pick(0.42, 0.52)
    mouth = P((0, -2.32, -1.42))
    top_c = mouth + Fw * (r_p + 0.12) + Dn * 0.05
    pitch = 2.0 * r_p + 0.04
    end = {sx: top_c + X * sx * 3 * pitch for sx in (-1, 1)}
    grip = {-1: end[-1] + Dn * 1.7, 1: end[1] + Dn * 1.05}
    wr = {}
    arm_J = {}
    for sx in (-1, 1):
        # provisional wrist for the IK (refined by the hand below)
        w0 = grip[sx] + X * sx * (r_p + 0.62) + Dn * 1.15 - Fw * 0.15
        el, _ = two_bone(sh[sx], w0, 4.7, 4.1, (sx * 0.9, 0.35, -1.0))
        arm_J[sx] = [sh[sx], el, w0]
        ops += limb_ops(arm_J[sx], [0.95, 0.68, 0.52], k=0.35)
        ops.append(("add", Displace(Ellipsoid(lerp(sh[sx], el, 0.45), (0.95, 0.9, 1.75), _basis(el - sh[sx], (0, -1, 0))), skin, AMP), 0.4))  # biceps
        ops.append(("add", Ellipsoid(lerp(el, w0, 0.3), (0.75, 0.7, 1.35), _basis(w0 - el, (0, 0, 1))), 0.35))  # forearm
    f.apply_ops(ops)

    # --------------------------------------------------------------- fur pass: shaggy goat legs
    regions = []
    for sx, Jl in legs.items():
        Hp, K, A, Ft, Ht = Jl
        regions.append(StrandFur([(Hp + np.array([0, 0, 1.0]), lerp(Hp, K, 0.95), 2.6)], (0, 0.25, -1.0), 0.6, 1.2, 0.2, seed + 10 + sx, tier=0.9, strand=0.3))  # haunch
        regions.append(StrandFur([(K, A, 1.6)], _n(A - K) + np.array([0, 0, -0.6]), 0.5, 0.9, 0.15, seed + 20 + sx, tier=0.8, strand=0.28))  # shank
        regions.append(StrandFur([(A, Ft, 1.1)], _n(Ft - A), 0.4, 0.6, 0.08, seed + 30 + sx, tier=0.7, strand=0.24))  # cannon
    regions.append(StrandFur([(tor((0, 0.2, 0.3)), tor((0, 0.3, -1.2)), 2.7)], (0, 0.2, -1.0), 0.6, 1.2, 0.2, seed + 40, tier=0.9))  # haunches
    regions.append(StrandFur([(tb, tt, 1.1)], _n(tt - tb), 0.4, 0.8, 0.15, seed + 41, tier=0.9))  # tail
    none = FurRegion([], (0, 0, 1), 1.0, 1.0, 0.0, seed)
    quiet = [(tor((0, -0.1, 3.4)), tor((0, 0.1, 9.0)), 2.9)]  # keep the bare torso smooth
    fur_pass(f, regions, none, quiet=quiet, band=0.9)

    # waist fringe: hanging tufts where the hair meets the skin
    wc = tor((0, 0.15, 1.35))
    for i, a in enumerate(np.radians(np.arange(0, 360, 20) + rng.uniform(-5, 5, 18))):
        d = lean @ np.array([math.cos(a), math.sin(a), 0.0])
        q = f.surface_point(wc, d, t_max=6.0)
        if q is None:
            continue
        ln = rng.uniform(1.0, 1.6)
        tip = q + d * 0.35 - lean @ np.array([0, 0, ln]) + d * 0.15
        f.add(Cone(q - d * 0.2 + lean @ np.array([0, 0, 0.25]), tip, _rf(0.52), _tip(0.2)), k=0.18)
    # fetlock feathering and tail tuft
    for sx, Jl in legs.items():
        Ft, Ht = Jl[3], Jl[4]
        for j in range(5):
            a = math.radians(40 + 25 * j)  # round the back of the fetlock
            d = np.array([math.cos(a) * (1 if j % 2 else -1) * 0.7, math.sin(a), 0.0])
            q = Ft + _n(d) * 0.4
            f.add(Cone(q + up * 0.3, q + _n(d) * 0.35 - up * config.fdm_pick(1.0, 0.8), _rf(0.36), _tip(0.22)), k=0.1)
        for s_ in (-1, 1):  # two dewclaws behind the fetlock
            fw = _n(np.array([*spec[sx]["fwd"][:2], 0.0]))
            sd = np.cross(fw, up)
            q = Ft - fw * 0.55 + sd * s_ * 0.28 - up * 0.25
            f.add(Ellipsoid(q, (0.22 if fine else 0.5, 0.28 if fine else 0.5, 0.32 if fine else 0.5), _basis(up, fw)), k=0.06)
    for j, (dx, dz) in enumerate(((0, 1.0), (-0.45, 0.75), (0.45, 0.75))):
        f.add(Cone(tt - _n(tt - tb) * 0.3, tt + lean @ np.array([dx, 0.35, dz]), _rf(0.56), _tip(0.25)), k=0.12)
    for op, p, k in hoof_cut:
        f.apply(p, op, k)

    # --------------------------------------------------------------- torso details
    if fine:
        nv = f.surface_point(tor((0, 0.0, 2.0)), lean @ np.array([0, -1.0, 0]), t_max=4.0)
        if nv is not None:
            f.sub(Sphere(nv + lean @ np.array([0, -0.05, 0]), 0.22), k=0.08)  # navel
        f.sub(Cone(tor((0, -1.65, 3.0)), tor((0, -1.95, 5.6)), 0.12), k=0.15)  # linea alba
        for z in (3.6, 4.6):  # abdominal divisions
            f.sub(Cone(tor((-0.9, -1.55, z)), tor((0.9, -1.55, z)), 0.08), k=0.15)

    # --------------------------------------------------------------- face, hair, beard, ears, horns
    for op, p, k in hdet:
        f.apply(p, op, k)
    # curly hair: small curls over the crown, back and sides of the skull
    curls = 0
    for i in range(config.fdm_pick(110, 60)):
        u_, v_ = rng.uniform(-1, 1), rng.uniform(0, 1)
        az = math.pi * u_  # 0: forward
        el = math.asin(v_ * 1.1 - 0.15) if v_ * 1.1 - 0.15 < 1 else math.pi / 2
        dl = np.array([math.sin(az) * math.cos(el), -math.cos(az) * math.cos(el), math.sin(el)])
        if dl[1] < -0.25 and dl[2] < 0.55:  # leave the face clear
            continue
        if dl[2] < -0.05 and dl[1] < 0.3:  # not on the cheeks
            continue
        d = hR @ dl
        q = f.surface_point(hc, d, t_max=4.0)
        if q is None:
            continue
        rc = config.fdm_pick(rng.uniform(0.4, 0.5), 0.55)
        f.add(Sphere(q + d * rc * 0.3, rc), k=0.08)
        curls += 1
    # goatee: a pointed beard from the chin, its strands grooved
    chin = P((0, -1.72, -2.25))
    gt = [chin + hR @ np.array([0, 0.25, 0.3]), chin + hR @ np.array([0, -0.15, -0.7]), chin + hR @ np.array([0, -0.35, -1.9])]
    tube(f, gt, [0.62, 0.48, _tip(0.12) if fine else 0.5], k=0.2)
    if fine:
        for dx in (-0.25, 0.0, 0.25):
            f.sub(Cone(gt[0] + X * dx * 1.4 - hR[:, 1] * 0.55, gt[2] + X * dx * 0.3 - hR[:, 1] * 0.1, 0.05), k=0.02)
    # goat ears, standing out sideways with hollowed fronts
    for sx in (-1, 1):
        b0 = P((sx * 1.75, 0.35, -0.05))
        tip = P((sx * 3.55, 0.75, -0.55))
        tE = config.fdm_pick(0.72, 1.05)
        f.add(FlatCone(b0, tip, 0.62, 0.16 if fine else 0.45, tE, hR[:, 2], rr=0.14), k=0.2)
        nrm = _n(np.cross(_n(tip - b0), hR[:, 2]))
        if nrm @ hR[:, 1] > 0:
            nrm = -nrm
        if fine:
            f.sub(Ellipsoid(lerp(b0, tip, 0.42) + nrm * 0.42, (0.3, 0.12, 0.6), _basis(tip - b0, nrm)), k=0.06)
    horns = {sx: _horn(f, P, sx) for sx in (-1, 1)}
    # ivy wreath in the curls: a twisted vine with leaves round the crown
    ring = []
    for a in np.radians(np.arange(-150, 151, 20)):
        dl = np.array([math.sin(a) * 0.82, -math.cos(a) * 0.82, 0.58])
        q = f.surface_point(hc, hR @ dl, t_max=4.5)
        if q is not None:
            ring.append(q)
    if len(ring) > 6:
        tube(f, ring, _rf(0.22), k=0.08)
        for i, q in enumerate(ring[1:-1:2]):
            nn = grad(f, q)
            tg = _n(ring[min(2 * i + 2, len(ring) - 1)] - ring[2 * i])
            _leaf(f, q, q + _n(tg * 0.6 + nn * 0.5) * 1.3, nn - tg * 0.4, r=0.55, veins=False)

    # --------------------------------------------------------------- panpipes and hands
    _pipes(f, top_c, X, Dn, Fw, r_p)
    for sx in (-1, 1):
        wrist = _pipe_hand(f, grip[sx], X * sx, Fw, Dn, r_p, s=1.0)
        el = arm_J[sx][1]
        tube(f, [el, lerp(el, wrist, 0.6), wrist], [0.62, 0.52, 0.45], k=0.25)  # forearm to the true wrist

    # --------------------------------------------------------------- baldric, scabbard, belt, wineskin
    rays = []
    for t in np.linspace(0, 1, 9):
        o = lerp(tor((-1.9, 0.2, 7.2)), tor((1.9, 0.2, 0.9)), t)
        rays.append((o, lean @ np.array([0.0, -1.0, 0.15])))
    front = rays_points(f, rays, off=-0.05, t_max=5.0)
    rays = [(lerp(tor((1.9, 0.2, 0.9)), tor((-1.9, 0.2, 7.2)), t), lean @ np.array([0.0, 1.0, 0.15])) for t in np.linspace(0, 1, 9)]
    back = rays_points(f, rays, off=-0.05, t_max=5.0)
    over = rays_points(f, [(sh[-1] + np.array([0.6, 0.0, -0.5]), (0.0, 0.1, 1.0))], off=-0.05, t_max=4.0)
    strap(f, front + back + over, 0.9, 0.3, k=0.06, closed=True)
    # shortsword in its scabbard behind the left hip, hilt forward and up
    hip_b = tor((2.25, 1.5, 0.8))
    s_dir = _n(np.array([0.2, 0.38, -0.9]))
    s_tip = hip_b + s_dir * 5.4
    tube(f, [hip_b, s_tip], [config.fdm_pick(0.55, 0.62), config.fdm_pick(0.4, 0.5)], k=0.1)
    f.add(Ellipsoid(s_tip, (0.48, 0.48, 0.6), _basis(s_dir, (0, 0, 1))), k=0.08)  # chape
    f.add(Cone(hip_b - s_dir * 0.1, hip_b + s_dir * 0.35, 0.72), k=0.06)  # throat
    gc = hip_b - s_dir * 0.25
    gsd = _n(np.cross(s_dir, (0, 0, 1)))
    f.add(Box(gc, (1.25, config.fdm_pick(0.22, 0.5), config.fdm_pick(0.22, 0.5)), 0.1, _basis(s_dir, (0, 0, 1)) @ rot_matrix(0, 0, 0)), k=0.04)  # crossguard
    f.add(Cone(gc, gc - s_dir * 1.6, 0.36, 0.34), k=0.04)  # grip
    f.add(Sphere(gc - s_dir * 1.8, 0.48), k=0.05)  # pommel
    if fine:
        for j in range(4):  # grip wrap
            c = gc - s_dir * (0.3 + 0.35 * j)
            f.add(Cone(c - s_dir * 0.06, c + s_dir * 0.06, 0.42), k=0.02)
    _ = gsd
    # cord belt over the waist fringe
    belt_c = tor((0, 0.15, 1.15))
    belt = rays_points(f, [(belt_c, lean @ np.array([math.cos(a), math.sin(a), 0.0])) for a in np.radians(np.arange(0, 360, 12))], off=-0.08, t_max=6.0)
    loop = [p for p, _nn in belt] + [belt[0][0]]
    tube(f, loop, _rf(0.32) if fine else 0.55, k=0.06)
    # wineskin at the right hip
    ws_top = f.surface_point(belt_c, lean @ np.array([-1.0, -0.35, 0.0]), t_max=6.0)
    if ws_top is not None:
        bag = ws_top + np.array([-0.95, -0.35, -2.0])
        f.add(Ellipsoid(bag, (1.05, 0.8, 1.5), rot_matrix(6, -14, 20)), k=0.25)
        nk = bag + np.array([0.15, -0.35, 1.55])
        f.add(Cone(bag + np.array([0, 0, 0.9]), nk, 0.55, 0.35), k=0.2)
        f.add(Cone(nk, nk + np.array([0.05, -0.1, 0.55]), 0.36, 0.3), k=0.05)  # stopper
        tube(f, [nk + np.array([0, 0, 0.2]), lerp(nk, ws_top, 0.5) + np.array([0, -0.3, 0]), ws_top], _rf(0.22) if fine else 0.5, k=0.06)
        if fine:
            f.add(Cone(nk - np.array([0, 0, 0.1]), nk + np.array([0, 0, 0.1]), 0.48), k=0.03)  # tie
            for z in (-0.6, 0.3):  # creases in the skin
                f.sub(Cone(bag + np.array([-0.9, -0.5, z]), bag + np.array([0.6, -0.8, z + 0.25]), 0.06), k=0.05)

    # --------------------------------------------------------------- clip, mesh the figure
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    Xg, Yg, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.25)).astype(np.float32)
    crown = max(max(p[2] for p in horns[-1]), max(p[2] for p in horns[1]), (hc + hR @ np.array([0, 0.3, 2.6]))[2])
    INFO["crown"] = float(crown - H)
    INFO["curls"] = curls
    m_body = f.to_manifold()

    # --------------------------------------------------------------- ground: stump, toadstools, leaf, acorn
    gops = []
    sc = np.array([stump_c[0], stump_c[1], H - 0.3])
    top_z = H + stump_top
    rs = 2.05
    gops.append(("add", Cone(sc, np.array([sc[0], sc[1], top_z - 0.1]), rs + 0.35, rs), 0.0))
    gops.append(("add", Cone(np.array([sc[0], sc[1], top_z - 0.25]), np.array([sc[0], sc[1], top_z]), rs - 0.1, rs - 0.2), 0.15))
    for j in range(config.fdm_pick(14, 8)):  # bark ridges
        a = 2 * math.pi * j / config.fdm_pick(14, 8) + rng.uniform(-0.12, 0.12)
        d = np.array([math.cos(a), math.sin(a), 0.0])
        gops.append(("add", Cone(sc + d * (rs + 0.3), np.array([sc[0], sc[1], top_z - 0.35]) + d * (rs - 0.05),
                                 config.fdm_pick(0.22, 0.35), config.fdm_pick(0.18, 0.3)), 0.08))
    gops.append(("sub", Box(np.array([sc[0], sc[1], top_z + 2.0]), (rs + 0.8, rs + 0.8, 2.0), 0.0), 0.05))  # sawn flat top
    for a, ln in ((math.radians(200), 2.8), (math.radians(95), 2.4)):  # roots running into the ground
        d = np.array([math.cos(a), math.sin(a), 0.0])
        p0 = sc + d * (rs - 0.2) + np.array([0, 0, 1.4])
        p1 = sc + d * (rs + ln * 0.5) + np.array([0, 0, 0.55])
        p2 = sc + d * (rs + ln) + np.array([0, 0, 0.1])
        gops.append(("add", Cone(p0, p1, 0.8, 0.55), 0.3))
        gops.append(("add", Cone(p1, p2, 0.55, 0.3), 0.2))
    # moss cushion on the stump top behind the hoof
    gops.append(("add", Ellipsoid(np.array([sc[0] + 0.6, sc[1] + 1.0, top_z + 0.05]), (1.05, 0.8, 0.38)), 0.25))
    # three toadstools behind the right leg
    for (x, y, hs, rcap) in ((-6.8, 4.6, 3.1, 1.35), (-5.2, 6.3, 2.2, 1.0), (-7.9, 2.6, 1.6, 0.8)):
        b = np.array([x, y, H - 0.2])
        top = b + np.array([0.15, 0.1, hs])
        gops.append(("add", Ellipsoid(top + np.array([0, 0, 0.15]), (rcap, rcap, rcap * 0.55)), 0.15))
        gops.append(("sub", Ellipsoid(top - np.array([0, 0, 0.42 * rcap]), (rcap * 0.72, rcap * 0.72, rcap * 0.4)), 0.08))  # gills underneath
        gops.append(("add", Cone(b, top + np.array([0, 0, 0.2]), _rf(0.42 * rcap + 0.08), _rf(0.3 * rcap + 0.06)), 0.1))  # stem, into the cap
        if fine:
            for _ in range(4):  # spots on the cap
                az = rng.uniform(0, 2 * math.pi)
                rr_ = rng.uniform(0.25, 0.7) * rcap
                q = top + np.array([math.cos(az) * rr_, math.sin(az) * rr_, 0.15 + rcap * 0.55 * math.sqrt(max(0.0, 1 - (rr_ / rcap) ** 2))])
                gops.append(("add", Sphere(q, 0.17), 0.04))
    if fine:  # concentric growth rings on the stump top (after the moss so they cut the wood only)
        for rr_ in (0.6, 1.1, 1.55):
            n = 24
            pts = [np.array([sc[0] + math.cos(2 * math.pi * i / n) * rr_, sc[1] + math.sin(2 * math.pi * i / n) * rr_, top_z]) for i in range(n + 1)]
            for a_, b_ in zip(pts[:-1], pts[1:]):
                gops.append(("sub", Cone(a_, b_, 0.06), 0.02))
    gf_parts = []
    # fallen oak leaf and acorn at the front, pebbles
    lf = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 2.0), config.vox(0.1))
    _leaf(lf, np.array([-3.6, -8.4, H + 0.1]), np.array([-0.9, -9.6, H + 0.25]), (0, 0, 1), r=1.05, t=config.fdm_pick(0.5, 1.0))
    for s_ in (-1, 1):  # oak-leaf lobes
        for t in (0.3, 0.6):
            p = lerp(np.array([-3.6, -8.4, H + 0.1]), np.array([-0.9, -9.6, H + 0.25]), t)
            dd = _n(np.cross(np.array([2.7, -1.2, 0.0]), (0, 0, 1))) * s_
            lf.add(Ellipsoid(p + dd * 0.8, (0.55, 0.45, config.fdm_pick(0.25, 0.5)), _basis((0, 0, 1), dd)), k=0.15)
    ac = np.array([1.6, -9.0, H + 0.45])
    lf.add(Ellipsoid(ac, (0.55, 0.85, 0.55), rot_matrix(0, 0, 60)), k=0.0)
    cup = ac + np.array([0.45, 0.25, 0.0])
    lf.add(Ellipsoid(cup, (0.62, 0.45, 0.62), rot_matrix(0, 0, 60)), k=0.1)
    lf.add(Cone(cup + np.array([0.3, 0.2, 0.1]), cup + np.array([0.75, 0.45, 0.2]), _rf(0.15)), k=0.05)
    for (x, y, r) in [(8.6, 3.6, 0.6), (-1.2, 9.6, 0.55), (9.6, -3.4, 0.5), (5.8, 8.0, 0.65), (-9.6, -2.6, 0.5), (0.4, 7.4, 0.45)]:
        lf.add(Ellipsoid((x, y, H - 0.1), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), k=0.2)
    lf.d = np.maximum(lf.d, (H - 0.6) - np.broadcast_to(lf.grid()[2], lf.d.shape)).astype(np.float32)
    gf_parts.append(lf.to_manifold())
    gf = field_from_ops(gops, config.vox(0.1), pad=0.8)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    out = base + gf.to_manifold() + m_body
    for p in gf_parts:
        out = out + p
    return out


def measure_height(m):
    """Top of the horns or head above the base top."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t, INFO)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/satyr.py",
#  "items": [
#   {"id": "detail:satyr", "name": "Satyr", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/satyr.jpg", "hp": 31, "armor_class": 14, "challenge": 0.5, "stat_block": "Satyr (SRD 5.1)", "engraved": "HP 31",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["feywild", "forest", "hills", "jungle"],
#     "features": ["curly hair", "fur", "goat legs", "goatee", "hooves", "horns", "musical instrument", "pointed ears", "tail"],
#     "gear": ["acorn", "baldric", "ivy wreath", "panpipes", "scabbard", "toadstools", "tree stump", "wineskin"],
#     "origin": ["greek", "roman"],
#     "pose": ["dancing, playing panpipes"],
#     "race": ["satyr"],
#     "role": ["reveller"],
#     "weapons": ["shortsword"]}}
#  ]}
# ///
