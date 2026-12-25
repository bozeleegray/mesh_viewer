"""Giant Frog, Medium, 25 mm base: a giant bullfrog / toad hybrid crouched low on its folded hind legs, mouth
agape, its tongue lashed out over the lower lip onto a beetle on the ground in front of it.

Realism pass: squat, broad body with a sloping back rising to a low sacral hump and dropping to the vent,
the flanks spreading over a smooth belly, the dorsolateral ridges running from behind the parotoids to the
groin. Wide, flat head with a rounded snout; the gape runs back along a long jawline under the eye to a
fleshy mouth corner beneath the tympanum, the lower jaw dropped, the lips rimmed, the palate and the mouth
floor hollowed. Protruding eyes on raised turrets with a thick upper lid, a thin lower lid, a raised brow
(the toad's cranial crests) and horizontal pupils; nostrils on raised rims at the tip of the snout with a
canthus ridge to the eye; a large tympanum with a raised tympanic ring and a central papilla, ringed above
and behind by the supratympanic fold running down to the shoulder; kidney-shaped parotoid glands with pores
behind the eyes. A loose gular pouch sags under the jaw in transverse folds; skin folds at the armpit and
groin. Hind legs folded in a natural crouch: a muscular thigh against the flank, the shank folded back
under it with a calf belly, a long tarsus forward to a long foot with five long toes (the fourth longest)
in full scalloped webbing, tip tubercles and an inner metatarsal tubercle. Forelimbs with the elbow out,
the hands turned inward, four slender fingers with knuckles and round toe pads and a nuptial pad on the
thumb. Glandular skin: warts and glands of mixed sizes, densest over the back, the parotoids and the
haunches, sparser on the flanks and legs, the belly smooth. The tongue is thick and fleshy, flipped out
from the front of the mouth floor over the lower lip with a median sulcus and papillae, ending in a
bilobed sticky pad that wraps the beetle, with mucus strings and drips. Bulrushes behind: flat strap
leaves twisting as they rise and arch, and stalks carrying cylindrical brown seed heads with the thin male
spike above. A stone and an earth base.
Second realism pass: bigger, fully bulging eyeballs (radius 1.45 mm, turned further out to the side)
in place of the hooded half-domes: the upper lid is now a fold over the top of the globe only, its
edge rolled with a smooth intersection rather than a sharp cap that left a jagged seam; the lower lid
is narrower; iris ring and horizontal pupil enlarged to match. The rolled lips are thinned to a jaw
margin, so the upper jaw no longer reads as an overhanging shelf."""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, frame, rot_matrix
from detailed.kobold import catmull

META = {"name": "Giant Frog", "diam": 25.0, "size": "M", "height": 11.8, "color": (118, 150, 92)}
TAGS = {"category": "monster", "race": "giant frog", "creature_type": "beast", "role": "animal", "weapons": [],
        "gear": ["beetle", "bulrushes", "stone"], "armor": "none", "features": ["open mouth", "long tongue", "warts"],
        "pose": "crouching"}


def _rf(r):
    return config.r_feature(r)


def _smax(a, b, r):
    """Smooth maximum (rounded intersection) of two distance fields, blend radius r."""
    h = np.clip(0.5 - 0.5 * (b - a) / r, 0.0, 1.0)
    return b + (a - b) * h + r * h * (1.0 - h)


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _rot2(v, deg):
    a = math.radians(deg)
    return np.array([v[0] * math.cos(a) - v[1] * math.sin(a), v[0] * math.sin(a) + v[1] * math.cos(a)])


def _axis_R(axis, ref=(0.0, 0.0, 1.0)):
    """Rotation whose local z runs along axis (local x horizontal where possible)."""
    u, v, w = frame(axis, ref)
    return np.stack([u, v, w], 1)


def _spindle(a, b, t, ru, rv, frac, off=(0.0, 0.0, 0.0)):
    """Muscle belly: ellipsoid on segment a-b at parameter t, long axis along the segment."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    return Ellipsoid(a + (b - a) * t + np.asarray(off, float), (ru, rv, frac * L), _axis_R(b - a))


def _about(c, R, pivot, Rh):
    """Centre and rotation of an ellipsoid (c, R) turned by Rh about pivot."""
    c, pivot = np.asarray(c, float), np.asarray(pivot, float)
    return pivot + Rh @ (c - pivot), Rh @ (np.eye(3) if R is None else R)


def _torus(c, nrm, Rm, rm):
    c, nrm = np.asarray(c, float), _n(nrm)

    def fn(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        dn = dx * nrm[0] + dy * nrm[1] + dz * nrm[2]
        dp = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - dn * dn, 0.0))
        return np.sqrt((dp - Rm) ** 2 + dn * dn) - rm
    e = Rm + rm + 0.05
    return Func(fn, c - e, c + e)


def _rcyl(a, b, r, rr):
    """Cylinder a-b of radius r with its rims rounded by rr."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    w = (b - a) / L

    def fn(X, Y, Z):
        px, py, pz = X - a[0], Y - a[1], Z - a[2]
        t = px * w[0] + py * w[1] + pz * w[2]
        rad = np.sqrt(np.maximum(px * px + py * py + pz * pz - t * t, 0.0))
        dx = rad - (r - rr)
        dy = np.abs(t - 0.5 * L) - (0.5 * L - rr)
        return np.minimum(np.maximum(dx, dy), 0.0) + np.sqrt(np.maximum(dx, 0) ** 2 + np.maximum(dy, 0) ** 2) - rr
    e = r + 0.1
    return Func(fn, np.minimum(a, b) - e, np.maximum(a, b) + e)


def _web(pts, zc, t, notches):
    """Flat webbing slab: convex polygon pts (counter-clockwise, XY) at height zc, half thickness t,
    with circular notches [(x, y, r)] cut into the free edge."""
    P = np.asarray(pts, float)
    edges = []
    for i in range(len(P)):
        a, b = P[i], P[(i + 1) % len(P)]
        d = b - a
        nrm = np.array([d[1], -d[0]]) / np.linalg.norm(d)  # outward for CCW
        edges.append((a, nrm))

    def fn(X, Y, Z):
        d2 = None
        for a, nrm in edges:
            e = (X - a[0]) * nrm[0] + (Y - a[1]) * nrm[1]
            d2 = e if d2 is None else np.maximum(d2, e)
        for x, y, r in notches:
            d2 = np.maximum(d2, r - np.sqrt((X - x) ** 2 + (Y - y) ** 2))
        dz = np.abs(Z - zc) - t
        return np.sqrt(np.maximum(d2, 0) ** 2 + np.maximum(dz, 0) ** 2) + np.minimum(np.maximum(d2, dz), 0)
    lo = (P[:, 0].min() - 0.3, P[:, 1].min() - 0.3, zc - t - 0.3)
    hi = (P[:, 0].max() + 0.3, P[:, 1].max() + 0.3, zc + t + 0.3)
    return Func(fn, lo, hi)


def _chain(ops, pts, r0, r1, k):
    pts = np.asarray(pts, float)
    n = len(pts)
    for i in range(n - 1):
        ra = r0 + (r1 - r0) * i / max(n - 1, 1)
        rb = r0 + (r1 - r0) * (i + 1) / max(n - 1, 1)
        ops.add(Cone(pts[i], pts[i + 1], ra, rb), k)


def _strap(a, b, u, v, hwa, hwb, ht):
    """One straight piece of a flat strap a-b: stadium cross-section of half width hw (tapering from
    hwa to hwb) along u and half thickness ht along v, with rounded ends."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    w = (b - a) / L

    def fn(X, Y, Z):
        px, py, pz = X - a[0], Y - a[1], Z - a[2]
        s = px * w[0] + py * w[1] + pz * w[2]
        sc = np.clip(s, 0.0, L)
        qx, qy, qz = px - w[0] * sc, py - w[1] * sc, pz - w[2] * sc
        qa = np.abs(qx * u[0] + qy * u[1] + qz * u[2])
        qb = qx * v[0] + qy * v[1] + qz * v[2]
        core = np.maximum(hwa + (hwb - hwa) * sc / L - ht, 0.0)
        return np.sqrt(np.maximum(qa - core, 0.0) ** 2 + qb * qb + (s - sc) ** 2) - ht
    e = max(hwa, hwb) + 0.1
    return Func(fn, np.minimum(a, b) - e, np.maximum(a, b) + e)


def _strap_frames(pts, ref, twist):
    """Width / thickness directions along pts, the width starting along ref and turning by twist degrees."""
    pts = np.asarray(pts, float)
    n = len(pts)
    ref = np.asarray(ref, float)
    out = []
    for i in range(n - 1):
        w = _n(pts[i + 1] - pts[i])
        u0 = ref - (ref @ w) * w
        u0 /= np.linalg.norm(u0)
        v0 = np.cross(w, u0)
        th = math.radians(twist * i / max(n - 2, 1))
        u = math.cos(th) * u0 + math.sin(th) * v0
        out.append((u, np.cross(w, u)))
    return out


def _ribbon(ops, pts, hw, ht, twist, ref, k):
    """Flat strap leaf along pts: half width hw[i] (len(pts) values), half thickness ht, twisting."""
    for i, (u, v) in enumerate(_strap_frames(pts, ref, twist)):
        ops.add(_strap(pts[i], pts[i + 1], u, v, hw[i], hw[i + 1], ht), k)


def _normal(f, p):
    e = f.h
    g = np.array([float(np.subtract(*f.sample(np.array([p + d, p - d]))))
                  for d in (np.array([e, 0, 0]), np.array([0, e, 0]), np.array([0, 0, e]))])
    return _n(g)


# ------------------------------------------------------------------ limbs
def _hind_leg(ops, sx, H):
    """Folded crouch: thigh forward along the flank, shank folded back under it, tarsus forward again,
    long foot with five toes in full webbing. Returns the thigh axis (hip, knee) for later details."""
    hip = np.array([sx * 2.9, 5.0, H + 3.8])
    knee = np.array([sx * 5.9, 1.3, H + 2.55])
    ankle = np.array([sx * 4.5, 7.0, H + 1.3])
    tars = np.array([sx * 6.5, 3.8, H + 0.62])
    # thigh: one smooth muscular mass, deepest a third of the way down, flattened against the flank
    ops.add(Cone(hip, knee, 1.75, 0.78), 0.9)
    ops.add(_spindle(hip, knee, 0.4, 1.5, 1.3, 0.42, (sx * 0.15, 0, 0.1)), 0.8)
    ops.add(_spindle(hip, knee, 0.62, 1.05, 0.95, 0.3, (sx * 0.25, 0, -0.15)), 0.5)
    ops.add(Sphere(knee, 0.78), 0.35)
    # shank: lies folded back under the thigh, calf belly behind the knee, slim towards the ankle
    ops.add(Cone(knee, ankle, 0.88, 0.5), 0.45)
    ops.add(_spindle(knee, ankle, 0.3, 0.92, 0.78, 0.3, (sx * 0.2, 0, -0.1)), 0.4)
    ops.add(Sphere(ankle, 0.55), 0.3)
    # tarsus: the frog's long ankle segment, running forward along the ground
    ops.add(Cone(ankle, tars, 0.55, 0.5), 0.3)
    d = _n((tars - ankle)[:2])
    lens = (2.2, 2.9, 3.7, 4.6, 3.4)
    angs = (-40, -20, -2, 16, 36)
    rt = config.fdm_pick(0.32, 0.5)
    tips, webs = [], []
    for j, (L, a) in enumerate(zip(lens, angs)):
        dd = _rot2(d, a * sx)
        dd3 = np.array([dd[0], dd[1], 0.0])
        p0 = tars + np.array([0, 0, -0.05])
        p1 = tars + dd3 * 0.36 * L + np.array([0, 0, 0.0])
        p2 = tars + dd3 * 0.72 * L
        p2[2] = H + 0.68
        tip = tars + dd3 * L
        tip[2] = H + 0.45
        ops.add(Cone(p0, p1, 0.5, max(0.42, rt)), 0.25)
        ops.add(Cone(p1, p2, max(0.42, rt), max(0.36, rt)), 0.12)
        ops.add(Cone(p2, tip, max(0.36, rt), rt), 0.08)
        ops.add(Sphere(p2, max(0.4, rt + 0.04)), 0.08)                       # toe joint
        tr = config.fdm_pick(0.42, 0.56)                                     # tip tubercle
        ops.add(Ellipsoid(tip + dd3 * 0.05, (tr, tr, tr * 0.78), _axis_R(dd3)), 0.08)
        tips.append(tip)
        webs.append(tars + dd3 * L * (0.74 if j == 3 else 0.9))
        if j == 0:  # inner metatarsal tubercle (the toad's digging spade)
            sp = tars + dd3 * 0.3 * L + np.array([sx * 0.35 * d[1], -sx * 0.35 * d[0], 0.1])
            ops.add(Ellipsoid(sp, (0.5, 0.32, 0.32), _axis_R(dd3)), 0.12)
    # full webbing between the toes, to near the tips (short of the fourth toe), with scalloped edges
    hz = config.fdm_pick(0.3, 0.5)
    pts = np.array([tars[:2]] + [w[:2] for w in webs])
    area = 0.5 * sum(pts[i, 0] * pts[(i + 1) % len(pts), 1] - pts[(i + 1) % len(pts), 0] * pts[i, 1]
                     for i in range(len(pts)))
    order = list(range(len(webs)))
    if area < 0:
        pts = np.vstack([pts[:1], pts[1:][::-1]])
        order = order[::-1]
    notches = []
    for a, b in zip(webs[:-1], webs[1:]):
        m = 0.5 * (a[:2] + b[:2])
        c = float(np.linalg.norm(a[:2] - b[:2]))
        s = 0.3 * c
        r = (c * c / 4 + s * s) / (2 * s)
        out = _n(m - tars[:2])
        cc = m + out * (r - s)
        notches.append((cc[0], cc[1], r))
    ops.add(_web(pts, H + 0.4, hz, notches), 0.2)
    return hip, knee, ankle


def _front_leg(ops, sx, H):
    """Elbow out and back, forearm forward to a hand turned inward; four slender fingers with toe pads."""
    sh = np.array([sx * 3.3, -1.9, H + 3.8])
    el = np.array([sx * 5.0, -1.5, H + 2.2])
    wr = np.array([sx * 4.35, -5.1, H + 0.85])
    ops.add(Cone(sh, el, 1.1, 0.78), 0.6)
    ops.add(_spindle(sh, el, 0.4, 0.95, 0.85, 0.35), 0.4)
    ops.add(Cone(el, wr, 0.8, 0.5), 0.35)
    ops.add(_spindle(el, wr, 0.28, 0.82, 0.72, 0.28, (0, 0, 0.05)), 0.35)
    palm = wr + np.array([sx * -0.1, -0.4, -0.3])
    ops.add(Ellipsoid(palm, (0.78, 0.72, 0.36), rot_matrix(0, 0, 20 * sx)), 0.3)
    rt = config.fdm_pick(0.3, 0.5)
    fingers = []
    for a, L in ((-58, 1.5), (-24, 1.9), (6, 2.4), (36, 1.9)):
        dd = _rot2(np.array([0.0, -1.0]), (a - 22) * sx)
        dd3 = np.array([dd[0], dd[1], 0.0])
        kn = palm + dd3 * 0.48 * L
        kn[2] = H + 0.72
        tip = palm + dd3 * L
        tip[2] = H + 0.42
        ops.add(Cone(palm, kn, 0.4, max(0.34, rt)), 0.15)
        ops.add(Cone(kn, tip, max(0.34, rt), rt), 0.06)
        ops.add(Sphere(kn, max(0.37, rt + 0.04)), 0.06)                     # knuckle
        pr = config.fdm_pick(0.42, 0.58)                                     # toe pad
        ops.add(Ellipsoid(tip + dd3 * 0.08, (pr, pr, pr * 0.62), _axis_R(dd3)), 0.06)
        fingers.append((dd3, L))
    # nuptial pad on the inner side of the thumb
    dd3, L = fingers[0]
    ops.add(Ellipsoid(palm + dd3 * 0.55 + np.array([0, 0, 0.12]), (0.45, 0.32, 0.3), _axis_R(dd3)), 0.12)
    return sh, el


def _ring_arc(axis_a, axis_b, t, rad, a0, a1, n=7):
    """Points on a ring round the limb axis a-b at parameter t, from angle a0 to a1 (deg; 0 = up)."""
    a, b = np.asarray(axis_a, float), np.asarray(axis_b, float)
    u, v, w = frame(b - a)
    c = a + (b - a) * t
    return [c + rad * (math.cos(math.radians(x)) * v + math.sin(math.radians(x)) * u)
            for x in np.linspace(a0, a1, n)]


# ------------------------------------------------------------------ build
def build(seed=17):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.09)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 14.0), h)
    skin = Noise3(1.6, seed + 1)
    fine = Noise3(0.6, seed + 2)
    papil = Noise3(0.3, seed + 3)
    FDM = config.FDM

    def sk(X, Y, Z):  # skin undulation, fading towards the smooth belly
        w = np.clip((Z - (H + 2.2)) / 2.0, 0.25, 1.0)
        return w * (0.07 * skin(X, Y, Z) + 0.035 * fine(X, Y, Z))

    ops = OpList()
    # --------------------------------------------------------------- body
    body_c = np.array([0.0, 2.0, H + 3.9])
    ops.add(Displace(Ellipsoid(body_c, (4.8, 5.4, 2.85), rot_matrix(-13, 0, 0)), sk, 0.11))
    ops.add(Displace(Ellipsoid((0, -1.2, H + 4.5), (4.4, 2.7, 2.3)), sk, 0.11), 1.4)     # shoulders
    for sx in (-1, 1):                                                                 # spreading flanks
        ops.add(Displace(Ellipsoid((sx * 3.1, 1.8, H + 2.9), (2.5, 4.3, 2.0)), sk, 0.11), 1.2)
    ops.add(Displace(Ellipsoid((0, 4.4, H + 5.5), (2.3, 1.9, 1.1)), sk, 0.11), 1.2)       # sacral hump
    ops.add(Displace(Ellipsoid((0, 6.4, H + 3.2), (2.7, 1.7, 2.0)), sk, 0.11), 1.0)       # rump to the vent
    ops.add(Ellipsoid((0, 0.8, H + 1.6), (3.8, 4.8, 1.5)), 1.0)                         # smooth belly
    # --------------------------------------------------------------- head: wide and flat, lower jaw dropped
    yh, zh = -1.3, H + 5.2                       # mouth corner (jaw hinge) line
    tu, tl = math.tan(math.radians(5)), math.tan(math.radians(15))
    Rh = rot_matrix(15, 0, 0)                    # lower jaw turned down about the hinge
    piv = np.array([0.0, yh, zh])
    ops.add(Displace(Ellipsoid((0, -4.5, zh + 0.8), (4.5, 3.9, 1.55), rot_matrix(-5, 0, 0)), sk, 0.11), 1.2)
    ops.add(Displace(Ellipsoid((0, -6.9, zh + 0.8), (2.8, 1.5, 1.1), rot_matrix(-5, 0, 0)), sk, 0.11), 0.9)
    ops.add(Displace(Ellipsoid((0, -2.2, zh + 0.65), (4.4, 2.4, 1.75)), sk, 0.11), 1.2)  # cheeks / temples
    c, Rj = _about((0, -4.4, zh - 0.45), None, piv, Rh)
    ops.add(Displace(Ellipsoid(c, (4.2, 3.8, 1.25), Rj), sk, 0.11), 1.0)               # lower jaw
    ops.add(Ellipsoid((0, -3.0, H + 3.0), (3.5, 3.0, 1.35)), 1.1)                       # gular pouch
    ops.add(Ellipsoid((0, -2.6, H + 2.3), (2.7, 2.1, 0.9)), 0.8)                        # loose sag of the throat

    def zu(Y):
        return zh + 0.06 + tu * np.maximum(yh - Y, 0.0)

    def zl(Y):
        return zh - 0.06 - tl * np.maximum(yh - Y, 0.0)

    def mouth(X, Y, Z):
        return np.maximum(np.maximum(Z - zu(Y), zl(Y) - Z), Y - yh)
    ops.sub(Func(mouth, (-6.5, -11.0, zh - 3.0), (6.5, yh + 0.6, zh + 1.5)), 0.18)
    # palate vault and mouth floor hollowed inside the lip margins
    ry_p = config.fdm_pick(2.75, 2.35)
    ops.sub(Ellipsoid((0, -4.7, float(zu(-4.7))), (config.fdm_pick(3.4, 3.0), ry_p, 0.5), rot_matrix(-5, 0, 0)), 0.3)
    c, Rf = _about((0, -4.5, zh - 0.06), None, piv, Rh)
    ops.sub(Ellipsoid(c, (config.fdm_pick(3.2, 2.8), config.fdm_pick(2.65, 2.3), 0.6), Rf), 0.3)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- limbs, eyes, tongue, beetle, scenery
    ops = OpList()
    thighs, arms = {}, {}
    for sx in (-1, 1):
        thighs[sx] = _hind_leg(ops, sx, H)
        arms[sx] = _front_leg(ops, sx, H)
    # eyes: turret, eyeball, thick upper lid, thin lower lid
    eyes = []
    ER = 1.45  # eyeball radius
    for sx in (-1, 1):
        ec = np.array([sx * 2.5, -4.35, H + 8.0])
        gz = _n(np.array([sx * 0.8, -0.5, 0.3]))
        eyes.append((ec, gz))
        ops.add(Ellipsoid((sx * 2.3, -4.15, H + 7.2), (1.75, 1.95, 1.05)), 0.6)       # eye turret
        ops.add(Sphere(ec, ER), 0.12)                                                 # eyeball, a full bulging globe
        nu = _n(np.array([0, 0, 1.0]) - 0.35 * gz)
        lid_t = config.fdm_pick(0.34, 0.45)

        def lid(X, Y, Z, ec=ec, nu=nu, lid_t=lid_t):  # a fold over the top of the globe only, its edge rolled
            dx, dy, dz = X - ec[0], Y - ec[1], Z - ec[2]
            sph = np.sqrt(dx * dx + dy * dy + dz * dz) - (ER + lid_t)
            return _smax(sph, 0.62 * ER - (dx * nu[0] + dy * nu[1] + dz * nu[2]), 0.3)
        e = ER + lid_t + 0.1
        ops.add(Func(lid, ec - e, ec + e), 0.25)                                       # upper lid
        nd = _n(np.array([0, 0, -1.0]) - 0.2 * gz)
        lt = config.fdm_pick(0.2, 0.35)

        def lowlid(X, Y, Z, ec=ec, nd=nd, lt=lt):
            dx, dy, dz = X - ec[0], Y - ec[1], Z - ec[2]
            sph = np.sqrt(dx * dx + dy * dy + dz * dz) - (ER + lt)
            return _smax(sph, 0.75 * ER - (dx * nd[0] + dy * nd[1] + dz * nd[2]), 0.2)
        ops.add(Func(lowlid, ec - e, ec + e), 0.1)                                     # lower lid
    # tongue: flipped out from the front of the mouth floor, over the lower lip, arching down to the beetle
    tp = [(0.0, -5.0, zh - 1.25), (-0.05, -7.0, zh - 1.2), (-0.3, -8.7, zh - 1.3), (-0.85, -10.0, zh - 0.95),
          (-1.55, -10.7, H + 2.6), (-2.05, -10.45, H + 1.55), (-2.2, -10.1, H + 1.25)]
    path = catmull(tp, 7)
    n = len(path)
    uw = _n(np.cross(_n(np.array([-0.3, -1.0, 0.0])), (0, 0, 1)))  # width direction, normal to the arc
    tht = config.fdm_pick(0.55, 0.62)
    tframes = []
    for i in range(n - 1):
        a, b = path[i], path[i + 1]
        w = _n(b - a)
        u = uw - (uw @ w) * w
        u /= np.linalg.norm(u)
        v = np.cross(w, u)
        if v[2] < 0 and i < 0.6 * (n - 1):
            v, u = -v, -u
        if tframes and v @ tframes[-1][1] < 0:
            v, u = -v, -u
        tframes.append((u, v))
        ta, tb_ = i / (n - 1), (i + 1) / (n - 1)
        el = _strap(a, b, u, v, 0.95 - 0.2 * ta, 0.95 - 0.2 * tb_, tht)
        if FDM:
            ops.add(el, 0.15)
        else:
            ops.add(Displace(el, lambda X, Y, Z: 0.035 * papil(X, Y, Z), 0.04), 0.15)
    # the tongue's root: a broad fleshy body filling the mouth floor
    c, Rt0 = _about((0, -4.7, zh - 0.42), None, piv, Rh)
    tb = Ellipsoid(c, (config.fdm_pick(2.7, 2.3), config.fdm_pick(2.3, 2.0), 0.45), Rt0)
    ops.add(tb if FDM else Displace(tb, lambda X, Y, Z: 0.035 * papil(X, Y, Z), 0.04), 0.35)
    tip_c = np.array([-2.25, -10.0, H + 1.4])
    tu_ = tframes[-1][0]
    for s in (-1, 1):                                                                   # bilobed sticky pad
        ops.add(Displace(Ellipsoid(tip_c + tu_ * s * 0.5, (0.85, 0.9, 0.55), rot_matrix(0, 0, -20)),
                         lambda X, Y, Z: 0.05 * fine(X * 2, Y * 2, Z * 2), 0.05), 0.35)
    mr = config.fdm_pick(0.32, 0.5)
    for dx, dy in ((-1.0, 0.3), (0.55, 0.75), (-0.2, -0.95), (0.9, -0.4)):             # mucus pooled round the pad
        ops.add(Ellipsoid((tip_c[0] + dx, tip_c[1] + dy, H + 0.35), (0.55, 0.45, 0.3), rot_matrix(0, 0, 40 * dx)), 0.3)
    i3 = int(0.55 * (n - 1))                                                            # mucus drip under the arch
    top = path[i3] - tframes[i3][1] * (tht * 0.6)
    bot = top + np.array([0, 0, -0.9])
    ops.add(Cone(top, bot, mr, mr * 0.9), 0.15)
    ops.add(Sphere(bot + np.array([0, 0, -0.1]), mr + 0.1), 0.1)
    # mucus string from the palate to the tongue inside the gape
    pa = np.array([0.9, -6.4, float(zu(-6.4)) + 0.2])
    ops.add(Cone(pa, np.array([0.75, -6.55, zh - 0.9]), mr, mr), 0.15)
    # beetle under the tongue pad
    bc = np.array([-2.3, -9.85, H + 0.75])
    fwd = _n(np.array([0.6, 0.8, 0.0]))
    side = np.array([fwd[1], -fwd[0], 0.0])
    yaw = math.degrees(math.atan2(-fwd[0], fwd[1]))
    ops.add(Ellipsoid(bc, (1.0, 1.45, 0.65), rot_matrix(0, 0, yaw)), 0.1)
    hc = bc + fwd * 1.55 + np.array([0, 0, -0.05])
    ops.add(Ellipsoid(hc, (0.55, 0.45, 0.4), rot_matrix(0, 0, yaw)), 0.1)
    for s in (-1, 1):  # antennae and legs
        ops.add(Cone(hc + fwd * 0.3 + side * s * 0.25, hc + fwd * 1.1 + side * s * 0.75 + np.array([0, 0, -0.25]),
                     _rf(0.3), _rf(0.3)), 0.05)
        for k, off in enumerate((0.7, 0.0, -0.7)):
            root = bc + fwd * off + side * s * 0.75 + np.array([0, 0, -0.2])
            knee = root + side * s * 0.75 + fwd * (0.25 * (1 - k)) + np.array([0, 0, 0.2])
            foot = knee + side * s * 0.45 + fwd * (0.45 * (1 - k)) + np.array([0, 0, -0.55])
            foot[2] = max(foot[2], H + 0.25)
            ops.add(Cone(root, knee, _rf(0.3)), 0.05)
            ops.add(Cone(knee, foot, _rf(0.3)), 0.05)
    # bulrushes at the back left: mud mound, twisting strap leaves, stalks with seed heads and spikes
    clump = np.array([-6.3, 8.0])
    ops.add(Displace(Ellipsoid((clump[0], clump[1], H + 0.1), (2.3, 1.9, 0.55), rot_matrix(0, 0, 35)),
                     lambda X, Y, Z: 0.15 * skin(X * 1.5, Y * 1.5, Z), 0.16), 0.4)
    tang = _n(np.array([-clump[1], clump[0]]))  # along the base rim
    rad = _n(clump)
    lht = config.fdm_pick(0.31, 0.55)
    lhw = config.fdm_pick(0.85, 0.95)
    leaves = (  # (root offset along tang, radial), lean (tang, radial, inward-to-centre), height, twist, droop
        ((-1.0, 0.0), (-3.0, -1.2), 8.4, 170, 0.0),
        ((0.9, -0.2), (2.9, -1.2), 9.4, -150, 0.1),
        ((0.1, 0.3), (-0.9, 0.4), 10.4, 120, 0.0),
        ((-0.3, -0.6), (1.2, -2.4), 7.0, -200, 0.0),
        ((1.5, 0.0), (3.2, -1.0), 6.2, 140, 0.1),
        ((-1.6, -0.3), (-2.4, -2.0), 5.8, -120, 0.0),
    )
    for (ot, orr), (lt_, lr), ht, tw, droop in leaves:
        root2 = clump + tang * ot + rad * orr
        lean = tang * lt_ + rad * lr
        p0 = np.array([root2[0], root2[1], H - 0.1])
        p1 = np.array([root2[0] + 0.15 * lean[0], root2[1] + 0.15 * lean[1], H + 0.45 * ht])
        p2 = np.array([root2[0] + 0.5 * lean[0], root2[1] + 0.5 * lean[1], H + 0.8 * ht])
        p3 = np.array([root2[0] + lean[0], root2[1] + lean[1], H + ht - droop])
        pts = catmull([p0, p1, p2, p3], 18)
        m = len(pts) - 1
        hw = [lhw * (1.0 - 0.1 * i / m if i < 0.6 * m else max(0.35, 0.94 - 1.6 * (i / m - 0.6))) for i in range(m + 1)]
        hw = [max(x, config.fdm_pick(0.3, 0.5)) for x in hw]
        refd = _n(np.array([-lean[1], lean[0], 0.0]) if np.linalg.norm(lean) > 1e-3 else np.array([1.0, 0, 0]))
        _ribbon(ops, pts, hw, lht, tw, refd, 0.12)
    stalks = (((-6.5, 7.7), (0.5, -0.3), 11.6, 3.0), ((-5.5, 8.5), (0.9, 0.1), 9.9, 2.6),
              ((-7.4, 6.8), (-0.3, -0.6), 8.3, 2.2))
    rs = config.r_haft(0.42)
    for (x, y), lean, ht, hl in stalks:
        hb = H + ht - 1.6 - 0.3 - hl                  # bottom of the seed head
        p = [np.array([x, y, H - 0.2]), np.array([x + 0.25 * lean[0], y + 0.25 * lean[1], H + 0.5 * (hb - H)]),
             np.array([x + lean[0], y + lean[1], hb])]
        pts = catmull(p, 6)
        _chain(ops, pts, rs + 0.05, rs, 0.05)
        ax = _n(pts[-1] - pts[-3])
        h_bot = pts[-1]
        h_top = h_bot + ax * hl                       # female head: a dense brown cylinder
        s_bot = h_top + ax * 0.3                      # short bare gap, then the thin male spike
        top = s_bot + ax * 1.6
        hr = config.fdm_pick(0.88, 0.92)
        ops.add(Cone(h_bot, s_bot, config.fdm_pick(0.34, 0.5)), 0.05)
        head = _rcyl(h_bot, h_top, hr, 0.3)
        ops.add(Displace(head, lambda X, Y, Z: 0.04 * fine(X * 3, Y * 3, Z * 3), 0.045), 0.12)
        sr = _rf(0.3)
        ops.add(Displace(Cone(s_bot, top, sr + 0.05, sr), lambda X, Y, Z: 0.03 * fine(X * 4, Y * 4, Z * 4), 0.035), 0.05)
    # stone at the front right
    ops.add(Displace(Ellipsoid((7.4, -6.4, H + 0.55), (1.6, 1.25, 1.0), rot_matrix(0, 0, 30)),
                     lambda X, Y, Z: 0.18 * skin(X * 1.3, Y * 1.3, Z), 0.2), 0.3)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- surface details
    ops = OpList()
    tymps = []
    parot = []
    for sx, (ec, gz) in zip((-1, 1), eyes):
        # tympanum: raised ring, recessed membrane, central papilla
        nt = _n(np.array([sx * 1.0, 0.12, 0.2]))
        pt = f.surface_point(np.array([sx * 1.5, -1.95, zh + 1.45]), nt)
        Rt = 1.2
        if pt is not None:
            tymps.append((pt, nt))
            Rtm = _axis_R(nt)
            ops.add(Ellipsoid(pt - nt * 0.12, (Rt + 0.1, Rt + 0.1, 0.32), Rtm), 0.25)
            ops.add(_torus(pt + nt * 0.15, nt, Rt, config.fdm_pick(0.2, 0.35)), 0.08)
            # supratympanic fold: from behind the eye over the tympanum and down behind it to the shoulder
            eu = np.array([0, 0, 1.0]) - (nt[2]) * nt
            eu /= np.linalg.norm(eu)
            eb = np.cross(nt, eu) * sx * -1
            if eb[1] < 0:
                eb = -eb
            fold = []
            for a in np.linspace(150, -50, 9):
                q = pt + (Rt + 0.55) * (math.cos(math.radians(a)) * eb + math.sin(math.radians(a)) * eu)
                s = f.surface_point(q - nt * 2.0, nt)
                if s is not None:
                    fold.append(s - nt * 0.1)
            last = fold[-1] if fold else pt
            for q in (last + np.array([sx * 0.1, 0.6, -0.7]), last + np.array([sx * 0.2, 1.0, -1.4])):
                s = f.surface_point(q - np.array([sx * 2.0, 0, 0]), (sx, 0, 0))
                if s is not None:
                    fold.append(s - np.array([sx * 0.1, 0, 0]))
            fr = config.fdm_pick(0.36, 0.5)
            _chain(ops, fold, fr, fr * 0.8, 0.3)
        # parotoid gland behind the eye, above the fold
        po = np.array([sx * 1.4, -0.9, H + 4.5])
        pdir = _n(np.array([sx * 0.6, 0, 1.0]))
        pp = f.surface_point(po, pdir)
        if pp is not None:
            pn = _normal(f, pp)
            long_ = _n(np.array([sx * 0.25, 1.0, -0.1]) - (np.array([sx * 0.25, 1.0, -0.1]) @ pn) * pn)
            Rp = np.stack([long_, np.cross(pn, long_), pn], 1)
            ops.add(Displace(Ellipsoid(pp - pn * 0.15, (2.0, 0.95, 0.62), Rp), lambda X, Y, Z: 0.04 * fine(X, Y, Z), 0.05), 0.4)
            parot.append((pp, pn, long_, np.cross(pn, long_)))
        # brow: the upper lid swelling and the toad's cranial crest along the inner edge of the eye
        crest = []
        for a in np.linspace(-60, 110, 7):  # 0 = straight inward, positive towards the back
            dirv = np.array([-sx * math.cos(math.radians(a)), math.sin(math.radians(a)), 0.0])
            q = ec + dirv * 1.75 + np.array([0, 0, -0.2])
            s = f.surface_point(q - np.array([0, 0, 2.0]), (0, 0, 1))
            if s is not None:
                crest.append(s - np.array([0, 0, 0.12]))
        _chain(ops, crest, config.fdm_pick(0.33, 0.48), config.fdm_pick(0.3, 0.45), 0.3)
        # nostril rims at the snout tip, canthus ridge to the eye
        nn = f.surface_point(np.array([sx * 0.85, -6.6, zh + 0.8]), (0, -0.55, 0.85))
        if nn is not None:
            ops.add(Sphere(nn, config.fdm_pick(0.38, 0.52)), 0.15)
            can = []
            for t in np.linspace(0.15, 0.85, 5):
                q = nn + (ec + np.array([0, -1.2, -0.6]) - nn) * t
                s = f.surface_point(np.array([q[0] * 0.3, q[1], zh]), _n(q - np.array([q[0] * 0.3, q[1], zh])))
                if s is not None:
                    can.append(s - _n(q - np.array([q[0] * 0.3, q[1], zh])) * 0.12)
            _chain(ops, can, config.fdm_pick(0.28, 0.45), config.fdm_pick(0.3, 0.45), 0.25)
        # fleshy mouth corner
        mc = f.surface_point(np.array([sx * 1.5, yh - 0.2, zh - 0.15]), (sx, 0, 0))
        if mc is not None:
            ops.add(Ellipsoid(mc + np.array([-sx * 0.25, 0.35, -0.25]), (0.55, 1.0, 0.6), rot_matrix(30, 0, 0)), 0.3)
        # dorsolateral ridge from behind the parotoid to the groin
        ridge = []
        for y in np.linspace(1.1, 5.8, 9):
            x = sx * (2.95 - 0.15 * (y - 1.1) / 4.7)
            q = f.surface_point(np.array([x * 0.5, y, H + 4.0]), (x * 0.1, 0.0, 1.0))
            if q is not None:
                ridge.append(q - np.array([0, 0, 0.12]))
        rr = config.fdm_pick(0.36, 0.5)
        for i, (a, b) in enumerate(zip(ridge[:-1], ridge[1:])):
            ta = min(1.0, 0.55 + 0.45 * min(i, len(ridge) - 2 - i) / 2.0)
            ops.add(Cone(a, b, rr * ta, rr * ta), 0.4)
        # skin folds at the armpit (behind the arm root) and over the groin
        sh, el = arms[sx]
        ar = _ring_arc(sh, el, 0.12, 1.05, 60, 200, 7)
        _chain(ops, ar, config.fdm_pick(0.32, 0.5), config.fdm_pick(0.26, 0.5), 0.3)
        hip, knee, ankle = thighs[sx]
        gr = _ring_arc(hip, knee, 0.16, 1.65, -40, 110, 8)
        _chain(ops, gr, config.fdm_pick(0.34, 0.5), config.fdm_pick(0.28, 0.5), 0.35)
    # lip margins along both jaws
    lr = config.fdm_pick(0.15, 0.45)  # a thin jaw margin, not a rolled lip
    for upper in (True, False):
        lip = []
        for a in np.linspace(-84, 84, 23):
            dr = np.array([math.sin(math.radians(a)), -math.cos(math.radians(a)), 0.0])
            yg = -4.6 + dr[1] * 3.6
            z = float(zu(yg)) + 0.22 if upper else float(zl(yg)) - 0.24
            o = np.array([0.0, -4.6, z])
            s = f.surface_point(o, dr)
            if s is not None and s[1] < yh - 0.4:
                lip.append(s - dr * 0.1)
        for a, b in zip(lip[:-1], lip[1:]):
            if np.linalg.norm(a - b) < 1.5:
                ops.add(Cone(a, b, lr, lr), 0.15)
    # warts and glands: mixed sizes, densest on the back, the parotoids and the haunches, none on the belly
    warts = []
    rmin = config.fdm_pick(0.3, 0.5)

    def try_wart(p, nrm, r):
        if p is None or nrm[2] < 0.12:
            return False
        if any(np.linalg.norm(p - ec) < 2.1 for ec, _ in eyes):
            return False
        if any(np.linalg.norm(p - q) < 1.75 for q, _ in tymps):
            return False
        if p[1] < yh + 0.3 and p[2] < zh + 0.5:      # jaws and lips
            return False
        if p[2] < H + 2.0:
            return False
        if any(np.linalg.norm(p - q) < 0.85 * (r + rq) for q, rq in warts):
            return False
        warts.append((p, r))
        el = rng.uniform(1.0, 1.45)
        tang_ = _n(np.cross(nrm, (0, 0, 1)) if abs(nrm[2]) < 0.97 else np.array([1.0, 0, 0]))
        rot = rng.uniform(0, math.pi)
        u = math.cos(rot) * tang_ + math.sin(rot) * np.cross(nrm, tang_)
        Rw = np.stack([u, np.cross(nrm, u), nrm], 1)
        ops.add(Ellipsoid(p - nrm * 0.2 * r, (r * el, r, r * 0.6), Rw), 0.1)
        return True

    def wart_r(dorsal):
        x = rng.uniform()
        if FDM:
            return rng.uniform(0.5, 0.7) if x < 0.35 * dorsal else 0.5
        if x < 0.22 * dorsal:
            return rng.uniform(0.5, 0.72)
        if x < 0.65:
            return rng.uniform(0.36, 0.5)
        return rng.uniform(0.3, 0.36)

    target = config.fdm_pick(210, 110)
    tries = 0
    o = body_c + np.array([0, 0.3, -0.6])
    while len(warts) < target and tries < 5000:
        tries += 1
        th = rng.uniform(0, 2 * math.pi)
        ph = rng.uniform(0.0, 1.35)
        d = np.array([math.cos(th) * math.sin(ph), math.sin(th) * math.sin(ph) * 1.25, math.cos(ph)])
        p = f.surface_point(o, d)
        if p is None or p[1] < -2.2:
            continue
        nrm = _normal(f, p)
        dorsal = float(np.clip(nrm[2], 0, 1))
        if rng.uniform() > dorsal ** 1.5 + 0.08:   # flanks get fewer
            continue
        try_wart(p, nrm, wart_r(dorsal))
    # small warts on the crown and around the parotoids
    for _ in range(config.fdm_pick(60, 25)):
        d = _n(np.array([rng.uniform(-1, 1), rng.uniform(-0.5, 0.9), 0.9]))
        p = f.surface_point(np.array([0, -3.2, zh + 0.6]), d)
        if p is None:
            continue
        try_wart(p, _normal(f, p), rmin if FDM else rng.uniform(0.3, 0.38))
    # tubercles on the upper surfaces of the thighs and shanks
    for sx in (-1, 1):
        hip, knee, ankle = thighs[sx]
        for _ in range(config.fdm_pick(30, 14)):
            a, b = (hip, knee) if rng.uniform() < 0.65 else (knee, ankle)
            c = a + (b - a) * rng.uniform(0.1, 0.9)
            d = _n(np.array([sx * rng.uniform(0.2, 1.0), rng.uniform(-0.4, 0.4), rng.uniform(0.4, 1.0)]))
            p = f.surface_point(c, d)
            if p is None:
                continue
            try_wart(p, _normal(f, p), rmin if FDM else rng.uniform(0.3, 0.42))
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- fine cuts
    ops = OpList()
    for ec, gz in eyes:  # horizontal pupils, iris rim
        u = _n(np.cross((0, 0, 1), gz))
        Rp = np.stack([u, np.cross(gz, u), gz], 1)
        if FDM:
            ops.sub(Ellipsoid(ec + gz * ER, (0.8, 0.38, 0.3), Rp), 0.05)
        else:
            ops.sub(Ellipsoid(ec + gz * ER, (0.74, 0.3, 0.2), Rp), 0.03)
            ops.sub(_torus(ec + gz * (ER - 0.15), gz, 0.78, 0.07), 0.02)
    for pt, nt in tymps:  # recessed membrane and its papilla
        ops.sub(Ellipsoid(pt + nt * 0.32, (1.05, 1.05, 0.22), _axis_R(nt)), 0.08)
        if not FDM:
            ops.add(Sphere(pt + nt * 0.0, 0.24), 0.08)
    for sx in (-1, 1):  # nostril openings
        nn = f.surface_point(np.array([sx * 0.85, -6.6, zh + 0.8]), (0, -0.55, 0.85))
        if nn is not None:
            ops.sub(Sphere(nn + np.array([sx * 0.05, -0.05, 0.12]), config.fdm_pick(0.2, 0.36)), 0.05)
    if not FDM:
        for pp, pn, lu, lv in parot:  # gland pores
            for _ in range(8):
                a, b = rng.uniform(-0.75, 0.75), rng.uniform(-0.55, 0.55)
                if a * a + b * b > 0.6:
                    continue
                q = pp - pn * 0.15 + lu * a * 2.0 + lv * b * 0.95 + pn * 0.62 * math.sqrt(max(0.0, 1 - a * a - b * b))
                ops.sub(Sphere(q, 0.15), 0.04)
        for p, r in warts:
            if r > 0.55 and rng.uniform() < 0.6:
                nrm = _normal(f, p)
                ops.sub(Sphere(p + nrm * (r * 0.38), 0.13), 0.03)
    # gular folds: loose transverse skin folds under the throat
    for y in (-2.2, -3.2, -4.1):
        g = []
        for x in np.linspace(-2.3, 2.3, 7):
            s = f.surface_point(np.array([x, y, H + 3.4]), (0, -0.25, -1.0))
            if s is not None and s[2] > H + 1.7:
                g.append(s)
        for a, b in zip(g[:-1], g[1:]):
            ops.sub(Cone(a, b, config.fdm_pick(0.16, 0.3)), 0.15)
    # tongue: median sulcus on the exposed upper face
    for i in range(int(0.25 * (n - 1)), int(0.7 * (n - 1))):
        a, b = path[i], path[i + 1]
        u, v = tframes[i]
        ops.sub(Cone(a + v * (tht + 0.03), b + v * (tht + 0.03), config.fdm_min(0.16, 0.4)), 0.1)
    f.apply_ops(ops.ops)
    fig = f.to_manifold()

    global FIG_TOP
    base, _ = textured_base(D, "earth", seed=seed)
    out = base + fig
    FIG_TOP = out.bounding_box()[5] - H
    return out


FIG_TOP = None


def measure_height(m):
    return FIG_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_frog.py",
#  "items": [
#   {"id": "detail:giant_frog", "name": "Giant Frog", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 11.8, "preview": "dnd-minis/previews/detail/giant_frog.jpg", "hp": 18, "armor_class": 11, "challenge": 0.25, "stat_block": "Giant Frog (SRD 5.1)", "engraved": "HP 18",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["forest", "jungle", "swamp", "water"],
#     "features": ["long tongue", "open mouth", "warts"],
#     "gear": ["beetle", "bulrushes", "stone"],
#     "pose": ["crouching"],
#     "race": ["giant frog"],
#     "role": ["animal"]}}
#  ]}
# ///
