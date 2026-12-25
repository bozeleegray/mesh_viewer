"""Sahuagin, Medium, 25 mm base: a shark-headed sea devil come ashore on a tide-pool rock, hunched
forward and snarling, a bone-and-coral trident in its right hand and its webbed left claw raised.

Body: a deep, forward-leaning trunk (pelvis, belly, deep chest, a humped upper back with shoulder
blades), pectorals and heavy deltoids; plantigrade legs with the left foot leading; webbed feet with four
clawed toes, scalloped webbing between them and a dewclaw. A short, thick tail sweeps back from the
pelvis and drops to the rock, ending in a shark's caudal fin: a tall upper lobe and a short lower lobe
resting on the ground. A tall dorsal fin rises from the spine between the shoulder blades, raked back;
each forearm carries a raked fin along its outer edge past the elbow, each calf a small swept-back fin.

Realism pass. Limbs are swept elliptical sections with a radius profile (imp `_Limb`) instead of
tubes meeting at ball joints: deltoid caps, a biceps belly and a triceps mass over a bony olecranon, a
flexor belly wasting to a flat wrist; a quadriceps belly with vastus medialis over a kneecap, a shin
crest, a calf belly high behind the shin wasting to an ankle with malleoli. Hands and feet have
knuckled, waisted phalanges (imp `_digit` style) ending in tapering hooked claws, with scalloped webbing
spanned between the digits to the second knuckle. Every fin (dorsal, caudal lobes, forearm, calf,
crown) is a thin membrane stretched between tapering fin rays, fluted (each panel bowed alternately to
either side) with its trailing edge scalloped between the ray tips. The skin is countershaded: a
denticle-rough dark back raised a fraction over a smoother pale belly, with a soft boundary along the
flanks (and along the jaw line on the head).

Head: a shark's head on a thick, short neck. A flattened conical snout (one swept section tapering to
a blunt point) peppered with ampullae pores (resin); nostrils under the snout near the tip, each a
sunken slit with an anterior skin flap; eyes set laterally in sockets, the lower half of each eyeball
covered by a nictitating membrane, a flattened supraorbital ridge above. The jaws are thrust forward
and hang open: an underslung upper dental arch and a dropped mandible, both with exposed gums, a front
row of erect triangular teeth and a second, smaller row folded back behind it (resin); labial furrows at
the corners of the mouth, jaw muscles; a low raked crest along the crown. Five curved gill slits each
side behind the jaw, each overhung by the overlapping skin flap in front of it (resin; shallow slits in
FDM). Healed scars on the chest and right thigh.

Gear: the trident (straight grained shaft, cord wound in a spiral above and below the hand, a ferrule
of cockle shells tied on by cord runs between two wrapped cord collars, a gnarled coral crossbar
X-lashed to the shaft with polyp bumps, three barbed bone tines, the outer two bound at the root); a twisted kelp-rope belt with a knot and a
sharkskin loincloth with a torn hem; a cord necklace hung with shark teeth. Rocky base: a branching
coral stand, a starfish, a cockle shell, two rocks and pebbles.

Engraved HP 22 (SRD 5.1 Sahuagin).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, field_from_ops, frame, rot_matrix
from detailed.biped import grad, grip_ops, lerp, rays_points, rope_ops, tube
from detailed.canine import _basis, _n, _tip
from detailed.imp import _claw, _Limb, _perp, rot_axis
from detailed.kobold import catmull
from detailed.membrane import membrane_ops, polyline
from detailed.undead import Tube

META = {"name": "Sahuagin", "diam": 25.0, "size": "M", "height": 30.0, "color": (92, 128, 132)}
TAGS = {"category": "monster", "race": "sahuagin", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["trident"], "gear": ["kelp rope belt", "shark tooth necklace", "coral", "starfish", "cockle shell"],
        "armor": "none", "features": ["loincloth", "fins", "gills", "shark head", "teeth", "webbed hands",
                                      "webbed feet", "claws", "tail", "scars"],
        "pose": "snarling, claw raised"}

INFO = {}


def _rf(r):
    return config.r_feature(r)


def _smooth(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0.0, 1.0)
    return t * t * (3 - 2 * t)


# ------------------------------------------------------------------ fins
def _ray_fin(f, roots, tips, nrm, sag=0.06, scallop=0.04, k=0.12, lead=1.3):
    """Fin membrane stretched between fin rays running from roots[i] (inside the body) to tips[i]. The
    panels between rays are bowed alternately to either side of the fin plane (normal nrm), so the fin is
    fluted, with a thin, continuous free edge barely scalloped between the rays. The rays are low ridges
    tapering into the membrane short of the edge; the first (leading) ray is `lead` times thicker and
    runs out to the edge."""
    t = config.fdm_pick(0.68, 1.05)
    sag = config.fdm_pick(sag, sag * 0.4)
    scallop = config.fdm_pick(scallop, 0.0)
    rays = [[np.asarray(a, float), lerp(a, b, 0.5), np.asarray(b, float)] for a, b in zip(roots, tips)]
    for i in range(len(rays) - 1):
        ops = membrane_ops(polyline(rays[i]), polyline(rays[i + 1]), t, nu=6, nv=3, scallop=scallop,
                           sag=sag, hint=np.asarray(nrm, float) * (1 if i % 2 else -1), k=0.03)
        for op, p, kk in ops:
            f.apply(p, op, kk)
    nrm = _n(nrm)
    lr0, lr1 = config.fdm_pick(0.4 * lead / 1.3, 0.62), config.fdm_pick(0.36, 0.53)
    a, m, b = rays[0]
    f.add(Tube([a, m, b], [lr0, (lr0 + lr1) / 2, lr1]), k=k * 1.2)  # rounded leading edge
    for i, (a, m, b) in enumerate(rays[1:], 1):
        e = lerp(a, b, 0.9)
        if config.FDM:
            f.add(Cone(a, lerp(a, b, 0.5), 0.6, 0.53), k=k)
            continue
        n_i = nrm
        for sg in (-1, 1):  # a fine ray ridge on each face, fading out short of the edge
            f.add(Cone(a + n_i * sg * t * 0.4, e + n_i * sg * t * 0.36, 0.17, 0.12), k=0.05)
        f.add(Cone(a, lerp(a, b, 0.25), 0.45, t / 2), k=k)  # ray root thickening into the body


def _fan(root0, root1, edge, n):
    """n (root, tip) pairs: roots evenly along root0-root1, tips evenly by arc length along the
    smoothed edge curve."""
    E = np.asarray(catmull([np.asarray(p, float) for p in edge], 8))
    L = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(E, axis=0), axis=1))]
    L /= L[-1]
    roots = [lerp(root0, root1, j / (n - 1)) for j in range(n)]
    tips = [np.array([np.interp(j / (n - 1), L, E[:, c]) for c in range(3)]) for j in range(n)]
    return roots, tips


# ------------------------------------------------------------------ digits, hands, feet
def _finger(ops, base, d, palm, lens, r, curl, claw, claw_curl=55.0):
    """Knuckled finger or toe from base along d: waisted phalanges (swept sections with knuckle
    swellings) curling toward `palm` by `curl` degrees per joint, ending in a tapering hooked claw.
    Returns the joint points (base, knuckles, claw root)."""
    p, dd = np.asarray(base, float), _n(d)
    pts = [p]
    rmin = config.fdm_pick(0.29, 0.5)
    rr = r
    for i, L in enumerate(lens):
        q = p + dd * L
        pn = _perp(palm, dd)
        rr = r * (1.0 - 0.1 * i)
        prof = [(0.0, rr * 1.16, rr * 1.1, 0.02), (0.5, rr * 0.88, rr * 0.82, 0.0), (1.0, rr * 1.04, rr, 0.01)]
        ops.add(_Limb(p, q, -pn, prof, rmin=rmin), 0.06)
        p = q
        pts.append(p)
        ax = _n(np.cross(dd, pn))
        dd = _n(rot_axis(dd, ax, curl))
    pn = _perp(palm, dd)
    _claw(ops, p, dd, _n(np.cross(dd, pn)), max(rr * 0.85, rmin + 0.02), claw, curl=claw_curl)
    return pts


def _web(ops, digits, n_pts, palm_off, scallop=0.32):
    """Scalloped webbing between consecutive digits, spanning their first n_pts joints, shifted by
    palm_off (toward the palm / sole) from the digit centre lines."""
    tw = config.fdm_pick(0.6, 1.0)
    for A, B in zip(digits[:-1], digits[1:]):
        a = [np.asarray(p) + palm_off for p in A[:n_pts]]
        b = [np.asarray(p) + palm_off for p in B[:n_pts]]
        ops.ops += membrane_ops(polyline(a), polyline(b), tw, nu=6, nv=3, scallop=scallop, sag=0.0, hint=palm_off, k=0.04)


def _webbed_hand(f, wr, fwd, palm, s=1.0, spread=1.0, curl=16.0):
    """Webbed claw at the wrist, fingers fanned along fwd with the palm toward `palm`: a flattened
    palm with knuckle heads and a thenar pad, four knuckled fingers with hooked claws and scalloped
    webbing to the second knuckle, and an opposed thumb."""
    fw = _n(fwd)
    pn = _perp(palm, fw)
    sd = np.cross(pn, fw)
    ops = OpList()
    c = np.asarray(wr, float) + fw * 0.7 * s
    M = np.stack([sd, pn, fw], 1)
    ops.add(Ellipsoid(c, np.array([1.0, config.fdm_pick(0.48, 0.55), 0.85]) * s, M), 0.25)
    ops.add(Ellipsoid(c - sd * 0.45 * s + pn * 0.25 * s - fw * 0.15 * s, np.array([0.45, 0.32, 0.55]) * s, M), 0.15)  # thenar pad
    digits = []
    for x in (-0.66, -0.22, 0.22, 0.66):
        dv = _n(fw + sd * x * 0.75 * spread)
        kn = c + sd * x * 0.92 * s + fw * 0.6 * s
        ops.add(Ellipsoid(kn - pn * 0.1 * s, np.array([0.3, 0.28, 0.3]) * s, M), 0.08)  # knuckle head
        ln = (0.78 - 0.1 * abs(x)) * s
        digits.append(_finger(ops, kn, dv, pn, [ln, ln * 0.78, ln * 0.6], _rf(0.3 * s), curl, 0.8 * s, claw_curl=65.0))
    _web(ops, digits, 3, pn * 0.08 * s, scallop=0.18)
    tb = c - sd * 0.9 * s - fw * 0.15 * s + pn * 0.2 * s
    _finger(ops, tb, _n(fw * 0.6 - sd * 0.55 + pn * 0.5), pn, [0.5 * s, 0.4 * s], _rf(0.31 * s), 18.0, 0.5 * s)
    f.apply_ops(ops.ops)


def _foot_ops(ankle, fwd, g, s=1.0):
    """Webbed clawed foot: heel pad, a long sole with an instep, four splayed knuckled toes with hooked
    claws that dig into the rock, scalloped webbing between the toes, a dewclaw. Returns
    (body ops, toe ops)."""
    fw = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.cross(fw, (0, 0, 1))
    up = np.array([0, 0, 1.0])
    a = np.asarray(ankle, float)
    M = _basis(up, fw)
    body = [("add", Ellipsoid(np.array([a[0], a[1], g + 0.75]) - fw * 0.1, np.array([1.15, 1.6, 0.8]) * s, M), 0.6),  # heel
            ("add", Ellipsoid(np.array([a[0], a[1], g + 0.62]) + fw * 1.4 * s, np.array([1.3, 1.25, 0.6]) * s, M), 0.45)]  # instep
    ops = OpList()
    ball = np.array([a[0], a[1], g]) + fw * 2.0 * s
    r = config.fdm_pick(0.4, 0.5) * s
    toes = []
    for x in (-0.8, -0.27, 0.27, 0.8):
        dv = _n(fw + sd * x * 0.62 + up * 0.08)
        ln = (1.0 - 0.18 * abs(x)) * s
        st = ball + sd * x * 0.55 * s + up * (r * 1.05) - dv * 0.35
        toes.append(_finger(ops, st, dv, -up, [ln * 0.78, ln * 0.62, ln * 0.48], r, 11.0, 0.7 * s, claw_curl=70.0))
    _web(ops, toes, 3, -up * 0.12)
    dw = np.array([a[0], a[1], g + 1.05]) - sd * 0.95 * s + fw * 0.35
    _finger(ops, dw, _n(-sd * 0.6 + fw * 0.3 - up * 0.6), -up, [0.32], _rf(0.28), 0.0, 0.4)
    return body, ops.ops


# ------------------------------------------------------------------ limbs
def leg_ops(J, sx):
    """Heavy piscine-humanoid leg as swept elliptical sections: a quadriceps belly over a kneecap with
    the vastus medialis bulging above it on the inside, a calf belly high behind the shin wasting to the
    ankle, a shin crest and ankle bones."""
    hip, knee, ank = (np.asarray(p, float) for p in J)
    fr = np.array([0.12 * sx, -1.0, 0.0])
    ops = [("add", _Limb(hip, knee, fr, [(0.0, 2.0, 2.05, 0.0), (0.28, 2.1, 2.25, 0.18), (0.6, 1.75, 1.9, 0.16),
                                         (0.86, 1.25, 1.28, 0.05), (1.0, 1.1, 1.12, 0.0)]), 0.75),
           ("add", _Limb(knee, ank, fr, [(0.0, 1.05, 1.1, 0.0), (0.2, 1.15, 1.38, -0.32), (0.45, 1.0, 1.18, -0.26),
                                         (0.78, 0.68, 0.7, -0.04), (1.0, 0.72, 0.74, 0.0)]), 0.4)]
    th = _n(knee - hip)
    kf = _perp(fr, th)
    sh_ax = _n(ank - knee)
    sf = _perp(fr, sh_ax)
    inner = _n(np.cross(th, kf)) * (1 if np.cross(th, kf)[0] * sx < 0 else -1)
    ops.append(("add", Ellipsoid(knee + _n(kf + _perp(fr, sh_ax)) * 0.75, (0.62, 0.42, 0.7), _basis(ank - hip, kf)), 0.3))  # kneecap
    ops.append(("add", Ellipsoid(lerp(hip, knee, 0.78) + inner * 0.85 + kf * 0.35, (0.7, 0.62, 1.05), _basis(th, kf)), 0.45))  # vastus medialis
    ops.append(("add", Ellipsoid(lerp(hip, knee, 0.5) - inner * 1.0 - kf * 0.2, (0.75, 0.95, 1.9), _basis(th, kf)), 0.6))  # vastus lateralis
    ops.append(("add", Tube([lerp(knee, ank, 0.12) + sf * 0.8, lerp(knee, ank, 0.5) + sf * 0.72, lerp(knee, ank, 0.85) + sf * 0.45],
                            [0.42, 0.38, 0.32]), 0.3))  # shin crest
    for sg in (-1, 1):  # malleoli
        ops.append(("add", Sphere(ank + inner * sg * 0.62 + sh_ax * (0.15 if sg > 0 else 0.3), 0.32), 0.2))
    return ops


def arm_ops(J, sx, flex):
    """Muscular arm as swept elliptical sections: a deltoid cap, biceps belly in front and triceps
    behind, a bony olecranon at the elbow, a flexor belly below the elbow wasting to a flat wrist.
    flex: direction of the flexor (palm) side of the forearm."""
    sh, el, wr = (np.asarray(p, float) for p in J)
    ua, fa = _n(el - sh), _n(wr - el)
    out = _n(el - 0.5 * (sh + wr))  # outside of the elbow bend
    fu = _perp(-out, ua)  # biceps side
    ops = [("add", _Limb(sh, el, fu, [(0.0, 1.35, 1.3, 0.0), (0.3, 1.3, 1.38, 0.1), (0.58, 1.12, 1.3, 0.18),
                                      (0.88, 0.9, 0.92, 0.02), (1.0, 0.84, 0.84, 0.0)]), 0.55),
           ("add", _Limb(el, wr, flex, [(0.0, 0.88, 0.88, 0.0), (0.22, 1.05, 1.0, 0.1), (0.55, 0.85, 0.76, 0.04),
                                        (1.0, 0.62, 0.46, 0.0)]), 0.35)]
    lat = _n(np.array([sx, 0.0, 0.25]))
    ops.append(("add", Ellipsoid(lerp(sh, el, 0.12) + _perp(lat, ua) * 0.35, (1.45, 1.35, 1.85), _basis(ua, _perp(lat, ua))), 0.7))  # deltoid
    ops.append(("add", Ellipsoid(lerp(sh, el, 0.5) - fu * 0.7, (0.8, 0.7, 1.7), _basis(ua, fu)), 0.45))  # triceps
    ops.append(("add", Ellipsoid(el + out * 0.62 - fa * 0.1, (0.42, 0.42, 0.55), _basis(fa, out)), 0.22))  # olecranon
    ops.append(("add", Ellipsoid(lerp(el, wr, 0.25) + _perp(np.cross(fa, flex), fa) * 0.5, (0.45, 0.45, 1.1), _basis(fa, flex)), 0.3))  # brachioradialis
    return ops


# ------------------------------------------------------------------ head
def _head_ops(hc, R, skin_h, amp):
    """Shark head masses, local -Y forward: cranium, a flattened conical snout tapering to a blunt
    point (one swept section), the dropped mandible thrust forward, jaw muscles."""
    P = lambda q: hc + R @ np.asarray(q, float)  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(q), rad, R if rr is None else R @ rr)  # noqa: E731
    Zl = R[:, 2]
    ops = [("add", Displace(E((0, 0.85, 0.15), (2.05, 2.4, 1.4)), skin_h, amp), 1.0),  # cranium
           ("add", Displace(_Limb(P((0, 0.4, 0.3)), P((0, -4.95, 0.2)), Zl,
                                  [(0.0, 1.9, 1.45, 0.0), (0.3, 1.7, 1.2, 0.0), (0.6, 1.3, 0.88, 0.04),
                                   (0.85, 0.88, 0.58, 0.06), (1.0, 0.5, 0.36, 0.06)]), skin_h, amp), 0.6)]  # snout
    # mandible: a U of bone dropped open and thrust forward, a throat floor between its arms
    arch = _mandible_arch()
    rs = [0.36 + 0.24 * abs(u) for u in np.linspace(-1, 1, len(arch))]
    ops.append(("add", Displace(Tube([P(q) for q in arch], rs), skin_h, amp), 0.3))
    ops.append(("add", Displace(E((0, -0.9, -1.75), (0.95, 1.6, 0.36), rot_matrix(-12, 0, 0)), skin_h, amp), 0.35))  # throat
    for sx in (-1, 1):
        ops.append(("add", E((sx * 1.45, 0.3, -0.6), (0.8, 1.25, 1.0)), 0.5))  # jaw muscles
    return ops


def _arch(y0, depth, hw, z0, dz, n):
    """U-shaped dental arch (local head coords): front at (0, y0, z0), corners at (+-hw, y0 + depth,
    z0 + dz)."""
    out = []
    for u in np.linspace(-1, 1, n):
        out.append(np.array([hw * math.sin(1.2 * u) / math.sin(1.2), y0 + depth * u * u, z0 + dz * u * u]))
    return out


def _upper_arch(n=9):
    return _arch(-3.55, 3.0, 1.22, -0.5, 0.05, n)


def _mandible_arch(n=9):
    return _arch(-3.2, 3.05, 1.18, -2.0, 0.95, n)


class _Cap(Func):
    """Sphere (c, r) cut by the plane through c + nrm * off with normal nrm: the part on the -nrm
    side (a lid or membrane over the lower part of an eyeball)."""

    def __init__(self, c, r, nrm, off):
        c, nrm = np.asarray(c, float), _n(nrm)

        def fn(X, Y, Z):
            ds = np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2 + (Z - c[2]) ** 2) - r
            dp = (X - c[0]) * nrm[0] + (Y - c[1]) * nrm[1] + (Z - c[2]) * nrm[2] - off
            return np.maximum(ds, dp)
        super().__init__(fn, c - r - 0.1, c + r + 0.1)


def _head_details(f, hc, R, rng):
    """Open jaws with gums and two rows of teeth, labial furrows, lateral eyes with nictitating
    membranes under a flattened supraorbital ridge, nostrils with flaps under the snout, ampullae pores,
    a low crown crest."""
    P = lambda q: hc + R @ np.asarray(q, float)  # noqa: E731
    X, Y, Zl = R[:, 0], R[:, 1], R[:, 2]
    fine = not config.FDM
    # ---- mouth cavity between the jaws, open at the front
    f.sub(Ellipsoid(P((0, -1.7, -1.15)), (1.0, config.fdm_pick(2.1, 1.9), 0.48), R @ rot_matrix(-10, 0, 0)), k=0.18)
    f.sub(Ellipsoid(P((0, -0.2, -1.05)), (0.9, 1.2, 0.36)), k=0.15)  # throat
    # ---- gums: rolled fleshy bands along both jaws
    up_a = [P(q) for q in _upper_arch(11)]
    lo_a = [P(q + np.array([0, 0.08, 0.3 - 0.08 * (q[1] + 3.2) / 3.05])) for q in _mandible_arch(11)]
    rg = config.fdm_pick(0.34, 0.5)
    f.add(Tube(up_a, [rg] * len(up_a)), k=0.15)
    f.add(Tube(lo_a, [rg * 0.88] * len(lo_a)), k=0.1)
    # ---- teeth: an erect front row of triangular teeth, a smaller second row folded back behind it
    rows = [(1.0, 0.0, 0.0, config.fdm_pick(9, 5), ("up", "lo"))]
    if fine:  # replacement teeth folded back against the palate
        rows.append((0.8, 0.3, 1.0, 7, ("up",)))
    rt = _rf(0.21)
    for scale, inset, fold, n_t, jaws in rows:
        for jaw, arch, sgn in (("up", _upper_arch(n_t + 2)[1:-1], -1.0), ("lo", _mandible_arch(n_t + 2)[1:-1], 1.0)):
            if jaw not in jaws:
                continue
            for i, q in enumerate(arch):
                u = -1 + 2 * (i + 1) / (n_t + 1)
                inward = _n(np.array([-q[0] * 0.8, 1.0 - abs(u) * 0.2, 0.0]))  # toward the mouth interior
                base = q + inward * (0.08 + inset) + np.array([0, 0, -0.08 if jaw == "up" else 0.28])
                ln = (0.82 - 0.28 * abs(u)) * scale * (0.92 if jaw == "lo" else 1.0)
                dirn = _n(np.array([0, 0, sgn]) * (1.0 - 0.75 * fold) + inward * (0.15 + 0.85 * fold) - np.array([0, 0.12, 0]) * (1 - fold))
                root = P(base)
                tipp = P(base + dirn * ln)
                f.add(Cone(root, tipp, rt * (1.12 if abs(u) < 0.6 else 1.0) * (1.0 if scale == 1.0 else 0.95), _tip(0.05)), k=0.03)
    # ---- labial furrows at the mouth corners
    if fine:
        for sx in (-1, 1):
            a = f.surface_point(P((sx * 0.9, -0.35, -0.75)), X * sx, t_max=3.0)
            b = f.surface_point(P((sx * 0.9, -1.4, -0.45)), _n(X * sx - Zl * 0.3), t_max=3.0)
            if a is not None and b is not None:
                f.sub(Cone(a + X * sx * 0.06, b + X * sx * 0.06, 0.15, 0.1), k=0.04)
    # ---- eyes: lateral, socketed, the lower half under a nictitating membrane
    eyes = []
    for sx in (-1, 1):
        ne = _n(X * sx * 1.0 - Y * 0.25 + Zl * 0.18)
        q = f.surface_point(P((0, -1.45, 0.5)), ne, t_max=4.0)
        if q is None:
            continue
        f.sub(Sphere(q + ne * 0.1, 0.6), k=0.08)  # socket
        ec = q - ne * 0.34
        f.add(Sphere(ec, 0.56), k=0.03)  # eyeball, glossy
        f.add(_Cap(ec, 0.61 if fine else 0.63, Zl, -0.05), k=0.04)  # nictitating membrane over the lower half
        fwd = _perp(-Y, ne)
        f.add(Ellipsoid(q + Zl * 0.5 - ne * 0.3 - fwd * 0.1, config.fdm_pick((0.22, 0.3, 0.8), (0.5, 0.5, 1.0)), _basis(fwd, ne)), k=0.45)  # supraorbital ridge
        eyes.append(q)
        # nostril under the snout near the tip: a sunken slit with an anterior flap
        q2 = f.surface_point(P((sx * 0.55, -3.95, 0.15)), _n(-Zl + X * sx * 0.35), t_max=3.0)
        if q2 is not None:
            nn = grad(f, q2)
            ax = _perp(-Y + X * sx * 0.7, nn)
            f.sub(Ellipsoid(q2, (config.fdm_pick(0.2, 0.26), 0.18, 0.5), _basis(ax, nn)), k=0.05)
            if fine:
                f.add(Ellipsoid(q2 + ax * 0.3 + nn * 0.02, (0.3, 0.16, 0.24), _basis(ax, nn)), k=0.06)  # nasal flap
    # ---- ampullae of Lorenzini: clusters of pores over the snout (resin)
    if fine:
        n_p = 0
        for _ in range(140):
            if n_p >= 46:
                break
            t = rng.uniform(0.25, 0.92)
            a = rng.uniform(-math.pi * 0.95, math.pi * 0.95)  # around the snout axis, 0 = up
            if abs(a) > 2.3:
                continue
            o = P((0, 0.4 - 5.35 * t, 0.25))
            d = _n(Zl * math.cos(a) + X * math.sin(a) - Y * 0.2)
            q = f.surface_point(o, d, t_max=3.0)
            if q is None:
                continue
            f.sub(Sphere(q + d * 0.05, 0.12), k=0.02)
            n_p += 1
    # ---- crown crest: a low raked fin from the brow to the nape
    roots = [P((0, -0.6, 0.9)), P((0, 0.6, 1.1)), P((0, 1.8, 1.2)), P((0, 2.8, 1.1))]
    tips = [P((0, 0.4, 1.95)), P((0, 1.6, 2.15)), P((0, 2.7, 2.05)), P((0, 3.4, 1.65))]
    _ray_fin(f, roots, tips, X, k=0.1)
    return eyes


# ------------------------------------------------------------------ trident
def _helix(c, ax, r, z0, z1, pitch, phase=0.0, n_per=10):
    u, v, w = frame(ax)
    turns = (z1 - z0) / pitch
    n = max(int(turns * n_per), 4)
    pts = []
    for i in range(n + 1):
        t = i / n
        a = phase + 2 * math.pi * turns * t
        pts.append(c + w * (z0 + (z1 - z0) * t) + r * (math.cos(a) * u + math.sin(a) * v))
    return pts


def _ring(c, a, b, ra, rb, n=20):
    return [c + a * ra * math.cos(t) + b * rb * math.sin(t) for t in np.linspace(0, 2 * math.pi, n + 1)]


def trident(f, B, d, length, seed):
    """Trident from the butt B along d: a straight grained shaft, a ferrule of cockle shells tied on
    with cord runs between two wrapped collars below the head, a gnarled coral crossbar X-lashed to the shaft, three barbed bone
    tines (the middle one longest) each bound at the root. Returns the shaft radius."""
    rng = np.random.default_rng(seed + 5)
    B = np.asarray(B, float)
    d = _n(d)
    rh = config.r_haft(0.42)
    rc = _rf(0.2)  # cord
    fine = not config.FDM
    s1 = _n(np.array([1.0, 0, 0]) - d * d[0])  # tine spread: across the figure's front
    s2 = np.cross(d, s1)
    T = B + d * length
    tube(f, [B, T], [rh * 1.05, rh * 0.95], k=0.05)
    f.add(Sphere(B + d * 0.15, rh * 1.15), k=0.05)  # butt knob
    if fine:  # wood grain
        for gi in range(6):
            a = 2 * math.pi * gi / 6 + rng.uniform(-0.2, 0.2)
            o = math.cos(a) * s1 + math.sin(a) * s2
            f.sub(Cone(B + d * 1.0 + o * (rh + 0.02), T - d * 3.0 + o * (rh * 0.95 + 0.02), 0.045), k=0.015)
    # ferrule: cockle shells lashed round the shaft just below the head
    fc = T - d * 1.6
    ns = config.fdm_pick(5, 3)
    for kk in range(ns):
        a = 2 * math.pi * kk / ns
        o = math.cos(a) * s1 + math.sin(a) * s2
        f.add(Ellipsoid(fc + o * (rh + 0.2), (0.42, 0.62, 0.22) if fine else (0.55, 0.7, 0.5), _basis(o, d)), k=0.12)
    if fine:  # cross-wound lashing over the shells, a wrapped collar at each end
        for z in (-1.1, 1.0):  # a wrapped collar of cord at each end of the shells
            hx = _helix(fc + d * z, d, rh + 0.05, -0.45, 0.45, 0.62)
            f.add(Tube(hx, [rc] * len(hx)), k=0.04)
        for kk in range(ns):  # a cord run between each pair of shells, collar to collar
            a = 2 * math.pi * (kk + 0.5) / ns
            o = math.cos(a) * s1 + math.sin(a) * s2
            f.add(Cone(fc + o * (rh + 0.08) - d * 1.1, fc + o * (rh + 0.08) + d * 1.0, rc), k=0.04)
    else:
        for z in (-0.9, 0.85):
            f.add(Cone(fc + d * (z - 0.18), fc + d * (z + 0.18), rh + 0.3), k=0.1)
    # coral crossbar: a gnarled bar with a few polyp bumps, curving up at the ends
    cb = T + d * 0.4
    bar = [cb - s1 * 2.1 + d * 0.65, cb - s1 * 1.1, cb, cb + s1 * 1.1, cb + s1 * 2.1 + d * 0.65]
    tube(f, catmull(bar, 4), _rf(0.48), k=0.12)
    f.add(Sphere(cb, rh * 1.35), k=0.2)
    if fine:
        for kk in range(7):
            t = rng.uniform(-2.0, 2.0)
            if abs(t) < 0.7:
                continue
            o = _n(s2 * rng.choice([-1, 1]) + d * rng.uniform(-0.6, 0.2))
            f.add(Sphere(cb + s1 * t + d * 0.3 * (abs(t) / 2.0) ** 2 + o * 0.42, rng.uniform(0.15, 0.22)), k=0.05)
        # X lashing binding the crossbar to the shaft: diagonal loops passing front and back
        for sg in (-1, 1):
            dg = _n(s1 + d * sg)
            for off in (-0.12, 0.12):
                f.add(Tube(_ring(cb + _n(s1 - d * sg) * off, dg, s2, 0.66, rh * 1.3), [rc] * 21), k=0.04)
    # tines: bone, tapering to points, each with a backward barb and a binding at the root
    for xs, ln in ((-1.95, 3.9), (0.0, 5.0), (1.95, 3.9)):
        base = cb + s1 * xs + d * (0.65 if xs else 0.4)
        lean = -s1 * xs * 0.04
        pts = [base, base + _n(d + lean) * ln * 0.55, base + _n(d + lean * 2) * ln]
        r0 = config.fdm_pick(0.42, 0.55)
        f.add(Cone(pts[0], pts[1], r0, r0 * 0.85), k=0.08)
        f.add(Cone(pts[1], pts[2], r0 * 0.85, _tip(0.06)), k=0.04)
        bp = lerp(pts[1], pts[2], 0.45)
        out = _n(s1 * (xs if xs else 1.0))
        f.add(Cone(bp, bp + out * 0.75 - d * 0.75, _rf(0.24), _tip(0.07)), k=0.05)  # barb
        if xs == 0.0:
            f.add(Cone(bp, bp - out * 0.75 - d * 0.75, _rf(0.24), _tip(0.07)), k=0.05)
        if fine and xs:
            hx = _helix(base + d * 0.5, _n(d + lean), r0 * 0.8, -0.6, 0.6, 0.62)
            f.add(Tube(hx, [rc] * len(hx)), k=0.04)
    return rh


# ------------------------------------------------------------------ build
def build(seed=29):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.1)
    g = H + 0.05
    Z = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 40.5), h)
    n1, n2 = Noise3(0.6, seed + 1), Noise3(0.22, seed + 2)
    fine = not config.FDM

    lean = rot_matrix(20, 0, 0)
    pc = Z(0, 1.0, 12.8)
    tor = lambda q: pc + lean @ np.asarray(q, float)  # noqa: E731
    back_n = lean @ np.array([0, 1.0, 0])
    hc = Z(0, -4.0, 23.0)
    hR = rot_matrix(-6, 0, 6)  # looks slightly down and to its left
    up_h = hR[:, 2]
    STEP = config.fdm_pick(0.045, 0.0)

    def denticles(X, Y, Z_):
        v = 0.035 * n1(X, Y, Z_)
        return v + 0.025 * n2(X, Y, Z_) if fine else v

    def skin(X, Y, Z_):  # limbs: dark denticle skin throughout
        return denticles(X, Y, Z_) - STEP

    def skin_t(X, Y, Z_):  # trunk, neck and tail: countershaded, a dark rough back over a smooth pale belly
        dd = (X - pc[0]) * back_n[0] + (Y - pc[1]) * back_n[1] + (Z_ - pc[2]) * back_n[2]
        w = _smooth(-1.2, -0.7, dd)
        return w * (denticles(X, Y, Z_) - STEP) + (1 - w) * 0.012 * n1(X, Y, Z_)

    def skin_h(X, Y, Z_):  # head: the boundary runs along the jaw line
        dz = (X - hc[0]) * up_h[0] + (Y - hc[1]) * up_h[1] + (Z_ - hc[2]) * up_h[2]
        w = _smooth(-0.75, -0.35, dz)
        return w * (denticles(X, Y, Z_) - STEP) + (1 - w) * 0.012 * n1(X, Y, Z_)

    AMP = 0.11

    # --------------------------------------------------------------- trunk
    ops = [("add", Displace(Ellipsoid(tor((0, 0, 0)), (2.8, 2.25, 2.1), lean), skin_t, AMP), 0.0),  # pelvis
           ("add", Displace(Ellipsoid(tor((0, -0.35, 3.0)), (2.6, 2.15, 2.3), lean), skin_t, AMP), 1.3),  # belly
           ("add", Displace(Ellipsoid(tor((0, -0.3, 6.2)), (3.5, 2.6, 2.7), lean), skin_t, AMP), 1.4),  # chest
           ("add", Displace(Ellipsoid(tor((0, 1.0, 7.0)), (3.3, 2.1, 2.4), lean), skin_t, AMP), 1.2)]  # upper back hump
    sh = {sx: tor((sx * 3.6, 0.1, 7.5)) for sx in (-1, 1)}
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(tor((sx * 1.7, -2.1, 6.8)), (1.6, 0.8, 1.3), lean @ rot_matrix(10, 0, sx * 14)), 0.8))  # pectorals
        ops.append(("add", Ellipsoid(tor((sx * 1.6, 2.7, 7.0)), (1.2, 0.55, 1.4), lean @ rot_matrix(-10, 0, sx * 10)), 0.5))  # shoulder blades
        ops.append(("add", Ellipsoid(tor((sx * 2.4, 1.6, 4.4)), (0.9, 1.3, 2.2), lean @ rot_matrix(0, sx * 12, 0)), 0.7))  # latissimus
        ops.append(("add", Ellipsoid(tor((sx * 2.2, -1.2, 2.4)), (0.7, 1.0, 1.5), lean @ rot_matrix(0, -sx * 8, 0)), 0.6))  # obliques
    # neck runs straight into the shoulders, head forward and a little low
    neck0 = tor((0, 0.3, 8.0))
    neck1 = hc + hR @ np.array([0, 1.5, -0.5])
    ops.append(("add", Displace(Cone(neck0, neck1, 2.35, 1.95), skin_t, AMP), 1.0))
    for sx in (-1, 1):  # trapezius slopes from the nape to the shoulders
        ops.append(("add", Cone(tor((0, 1.6, 9.0)), lerp(tor((0, 1.6, 9.0)), sh[sx], 0.8), 1.1, 0.9), 0.9))
    ops += _head_ops(hc, hR, skin_h, AMP)

    # --------------------------------------------------------------- legs
    legs = {1: [tor((2.1, 0.1, -0.4)), Z(2.9, -2.5, 7.1), Z(3.0, -1.7, 1.9)],
            -1: [tor((-2.1, 0.1, -0.4)), Z(-3.0, 0.9, 7.0), Z(-3.2, 2.7, 1.9)]}
    fwd = {1: (0.15, -1.0, 0), -1: (-0.2, -1.0, 0)}
    toe_ops = []
    for sx, J in legs.items():
        ops += [(op, Displace(p, skin, AMP) if op == "add" and i < 2 else p, k) for i, (op, p, k) in enumerate(leg_ops(J, sx))]
        b_, t_ = _foot_ops(J[2], fwd[sx], g, s=1.0)
        ops += b_
        toe_ops += t_

    # --------------------------------------------------------------- tail
    tail_ctrl = [tor((0, 1.6, -0.4)), Z(0.4, 4.6, 9.2), Z(1.3, 6.8, 5.0), Z(2.3, 8.0, 2.4), Z(2.9, 8.6, 1.6)]
    tail_pts = catmull(tail_ctrl, 5)
    nt = len(tail_pts)
    tr = [max(2.0 * (1 - i / (nt - 1)) ** 0.9, config.r_haft(0.5)) for i in range(nt)]
    ops.append(("add", Displace(Tube(list(tail_pts), tr), skin_t, AMP), 0.6))

    # --------------------------------------------------------------- arms
    # right: hand round the trident shaft at hip height
    Bt = Z(-7.0, 3.0, 0.3)
    d_t = _n((0.12, -0.28, 1.0))
    L_t = 30.0
    rh = config.r_haft(0.42)
    grip_c = Bt + d_t * 15.0
    o_r = _n(np.array([-1.0, 0.3, 0.0]) - d_t * (np.array([-1.0, 0.3, 0.0]) @ d_t))
    elR = Z(-6.6, 1.0, 17.0)
    wrR = grip_c + o_r * (rh + 0.55)
    wrR = wrR - _n(wrR - elR) * 0.9
    # left: raised, the webbed claw spread at head height
    elL = Z(6.7, -1.6, 17.6)
    wrL = Z(6.3, -4.3, 21.0)
    arms = {-1: [sh[-1], elR, wrR], 1: [sh[1], elL, wrL]}
    flex = {-1: _n(np.array([1.0, -0.3, 0.0])), 1: _n(np.array([0.1, -1.0, 0.35]))}
    for sx, J in arms.items():
        ops += [(op, Displace(p, skin, AMP) if i < 2 else p, k) for i, (op, p, k) in enumerate(arm_ops(J, sx, flex[sx]))]
    f.apply_ops(ops)
    f.apply_ops(toe_ops)

    # --------------------------------------------------------------- head features
    _head_details(f, hc, hR, rng)

    # --------------------------------------------------------------- gills: five curved slits each side, each overhung by a flap
    for sx in (-1, 1):
        for i in range(5):
            t = 0.2 + 0.13 * i
            c = lerp(neck1, neck0, t)
            dside = _n(np.array([sx * 1.0, -0.25, -0.15]))
            q0 = f.surface_point(c, dside, t_max=5.0)
            if q0 is None:
                continue
            nn = grad(f, q0)
            ax = _perp(np.array([0, -0.3, 1.0]), nn)  # slit runs up the neck
            fw = _n(np.cross(nn, ax)) * (-sx)  # toward the head
            if fw @ (neck1 - neck0) < 0:
                fw = -fw
            ln = 1.6 - 0.1 * i
            curve = []
            for s in np.linspace(-1, 1, 7):
                p = q0 + ax * s * ln / 2 + fw * 0.22 * (1 - s * s)  # bowed toward the head
                q = f.surface_point(p - nn * 1.5, nn, t_max=3.0)
                if q is not None:
                    curve.append(q)
            if len(curve) < 5:
                continue
            if fine:
                # the flap in front of the slit: thick at its free rear edge, feathering into the neck
                f.add(Tube([q + fw * 0.45 - nn * 0.1 for q in curve], [0.22] + [0.32] * (len(curve) - 2) + [0.22]), k=0.2)
                f.sub(Tube([q - fw * 0.16 + nn * 0.02 for q in curve], [0.14] + [0.24] * (len(curve) - 2) + [0.14]), k=0.06)
            else:
                f.sub(Tube([q + nn * 0.12 for q in curve], [0.3] * len(curve)), k=0.05)

    # --------------------------------------------------------------- fins
    # dorsal fin, raked back from the spine between the shoulder blades
    roots, tips = _fan(tor((0, 1.6, 8.8)), tor((0, 2.3, 3.6)),
                       [tor(q) for q in ((0, 6.4, 11.4), (0, 6.0, 9.9), (0, 5.4, 8.2), (0, 4.7, 6.2), (0, 3.4, 4.0))], 8)
    _ray_fin(f, roots, tips, np.array([1.0, 0, 0]), k=0.14)
    dt = tor((0, 6.3, 11.3))
    # forearm fins: raked back past the elbow on the outer edge
    for sx, J in arms.items():
        el, wr = J[1], J[2]
        ax = _n(el - wr)
        outer = np.array([sx * 1.0, 0.4, 0.0])
        outer = _n(outer - ax * (outer @ ax))
        nrm = np.cross(ax, outer)
        roots, tips = _fan(lerp(el, wr, 0.6) + outer * 0.3, lerp(el, wr, 0.08) + outer * 0.3,
                           [lerp(el, wr, 0.45) + outer * 1.0, lerp(el, wr, 0.2) + outer * 1.45,
                            el + ax * 0.9 + outer * 1.55, el + ax * 2.0 + outer * 1.05], 5)
        _ray_fin(f, roots, tips, nrm, k=0.1)
    # calf fins
    for sx, J in legs.items():
        c0 = lerp(J[1], J[2], 0.25) + np.array([0, 0.85, 0])
        roots, tips = _fan(c0, c0 + np.array([0, -0.1, -1.4]),
                           [c0 + np.array([sx * 0.15, 1.2, -0.2]), c0 + np.array([sx * 0.2, 2.1, -1.2]),
                            c0 + np.array([sx * 0.2, 1.6, -2.0])], 4)
        _ray_fin(f, roots, tips, np.array([1.0, 0, 0]), k=0.1)
    # caudal fin: a tall upper lobe and a short lower lobe resting on the rock
    te = tail_pts[-1]
    tdir = _n(tail_pts[-1] - tail_pts[-3])
    nrm_c = _n(np.cross(tdir, np.array([0, 0, 1.0])))
    notch = Z(3.3, 10.0, 2.3)
    roots, tips = _fan(te + np.array([-0.35, -0.45, 1.0]), te + np.array([0.05, 0.15, 0.1]),
                       [Z(3.4, 10.7, 5.9), Z(3.5, 10.95, 4.7), Z(3.45, 10.6, 3.3), notch], 6)
    _ray_fin(f, roots, tips, nrm_c, k=0.18)
    roots, tips = _fan(te + np.array([0.0, -0.1, -0.35]), te + np.array([-0.1, -0.2, 0.45]),
                       [Z(3.45, 11.0, 0.55), Z(3.4, 10.65, 1.5), notch], 4)
    _ray_fin(f, roots, tips, nrm_c, k=0.18)

    # --------------------------------------------------------------- scars (resin: raised welts)
    if fine:
        for c0, c1 in ((tor((-1.6, -2.6, 6.6)), tor((1.2, -2.5, 4.6))), (tor((0.6, -2.7, 7.4)), tor((2.2, -2.2, 5.9)))):
            pts = []
            for t in np.linspace(0, 1, 7):
                p = lerp(c0, c1, t)
                q = f.surface_point(p + np.array([0, 2.5, 0]), (0, -1.0, 0), t_max=6.0)
                if q is not None:
                    pts.append(q)
            tube(f, pts, 0.16, k=0.05)
        J = legs[-1]
        for t0 in (0.3, 0.42):
            pts = []
            for t in np.linspace(0, 1, 5):
                c = lerp(J[0], J[1], t0 + 0.12 * t)
                q = f.surface_point(c, _n(np.array([-0.6, -1.0, 0.1 - 0.3 * t])), t_max=5.0)
                if q is not None:
                    pts.append(q)
            tube(f, pts, 0.15, k=0.05)

    # --------------------------------------------------------------- trident and right hand
    trident(f, Bt, d_t, L_t, seed)
    for op, p, k in grip_ops(grip_c, d_t, o_r, rh, s=1.1):
        f.apply(p, op, k)
    u_, v_, w_ = frame(d_t, up=o_r)
    for kf in range(4):  # claw tips curling round the shaft
        z = -0.62 * 1.1 * 1.5 + 0.62 * 1.1 * kf
        a = math.radians(250)
        p0 = grip_c + w_ * z + (rh + 0.35) * (math.cos(a) * v_ + math.sin(a) * u_)
        f.add(Cone(p0, p0 + u_ * 0.45 - v_ * 0.1, _rf(0.22), _tip(0.07)), k=0.03)
    rc = _rf(0.2)
    if fine:  # cord wound in a spiral above and below the hand
        for z0, z1 in ((-2.9, -1.6), (1.6, 2.9)):
            hx = _helix(grip_c, d_t, rh + 0.02, z0, z1, 0.62)
            f.add(Tube(hx, [rc] * len(hx)), k=0.04)

    # --------------------------------------------------------------- left hand: webbed claw raised
    _webbed_hand(f, wrL, _n((0.05, -0.45, 1.0)), (0.1, -1.0, 0.35), s=1.15, spread=1.1)

    # --------------------------------------------------------------- belt, loincloth, necklace
    belt_c = tor((0, 0.0, 1.0))
    belt = rays_points(f, [(belt_c, (math.cos(a), math.sin(a), 0.0)) for a in np.radians(np.arange(0, 360, 12))], off=-0.05, t_max=6.0)
    loop = [p for p, _nn in belt] + [belt[0][0]]
    if config.FDM:
        tube(f, loop, 0.55, k=0.06)
    else:
        for op, p, k in rope_ops(loop, _rf(0.36), twist=3.0):
            f.apply(p, op, k)
    kn = f.surface_point(belt_c, (-0.8, -1.0, 0), t_max=6.0)
    if kn is not None:  # knot with two hanging kelp ends
        f.add(Sphere(kn + _n((-0.8, -1.0, 0)) * 0.3, 0.65), k=0.15)
        for dx in (-0.3, 0.3):
            tube(f, [kn + np.array([dx, -0.4, -0.3]), kn + np.array([dx * 1.6, -0.6, -1.6]), kn + np.array([dx * 1.2, -0.5, -2.8])],
                 _rf(0.34), k=0.05)
    front = f.surface_point(belt_c, (0, -1.0, 0), t_max=6.0)
    if front is not None:
        yb, zb = front[1] + 0.15, belt_c[2] - 0.2
        tk = config.fdm_pick(0.8, 1.1)
        xb = front[0]
        A_ = [(xb - 1.6, yb, zb), (xb - 1.55, yb - 0.35, zb - 1.7), (xb - 1.35, yb - 0.4, zb - 3.3)]
        B_ = [(xb + 1.6, yb, zb), (xb + 1.6, yb - 0.35, zb - 1.7), (xb + 1.5, yb - 0.45, zb - 3.0)]
        for op, p, k in membrane_ops(polyline(A_), polyline(B_), tk, nu=10, nv=6, scallop=0.15, sag=0.25, hint=(0, -1, 0)):
            f.apply(p, op, k)
        for x in (-0.6, 0.5):  # torn hem
            f.sub(Ellipsoid(np.array([xb + x, yb - 0.42, zb - 3.3]), (0.2, 0.9, 0.5)), k=0.05)
    # necklace of shark teeth round the base of the neck
    nk_c = lerp(neck0, neck1, 0.12) + np.array([0, 0, -0.5])
    nax = _n(neck1 - neck0)
    ring = []
    for a in np.radians(np.arange(0, 360, 15)):
        u, v, _w = frame(nax)
        d = math.cos(a) * u + math.sin(a) * v
        q = f.surface_point(nk_c, d, t_max=6.0)
        if q is not None:
            ring.append((q, a))
    if len(ring) > 8:
        pts = [q for q, _a in ring] + [ring[0][0]]
        tube(f, pts, _rf(0.2) if not config.FDM else 0.5, k=0.05)
        front_pts = sorted(ring, key=lambda qa: qa[0][1])[:config.fdm_pick(5, 3)]
        for q, _a in front_pts:
            nn = grad(f, q)
            f.add(Cone(q + nn * 0.15, q + nn * 0.3 + np.array([0, 0, -1.0]), config.fdm_pick(0.32, 0.5), _tip(0.07)), k=0.05)

    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    crown = hc + hR @ np.array([0, 1.6, 2.4])
    INFO["crown"] = float(max(crown[2], dt[2]) - H)
    m_body = f.to_manifold()

    # --------------------------------------------------------------- ground: coral, starfish, cockle, rocks
    gops = []
    # branching coral stand at the front right
    cr = np.array([-6.3, -5.6, H - 0.2])
    rng2 = np.random.default_rng(seed + 9)

    def branch(p, d, ln, r, depth):
        q = p + d * ln
        gops.append(("add", Cone(p, q, r, r * 0.85), 0.12))
        gops.append(("add", Sphere(q, r * 0.95), 0.08))
        if depth == 0 or r < _rf(0.33):
            return
        for sg in ((-1, 1) if depth % 2 else (-1, 0, 1)):
            a = rng2.uniform(0.35, 0.7) * sg if sg else rng2.uniform(0.05, 0.2)
            az = rng2.uniform(0, 2 * math.pi)
            dd = _n(d + a * np.array([math.cos(az), math.sin(az), 0.0]))
            branch(q, dd, ln * rng2.uniform(0.68, 0.82), max(r * 0.78, _rf(0.33)), depth - 1)

    gops.append(("add", Ellipsoid(cr + np.array([0, 0, 0.3]), (1.2, 1.1, 0.7)), 0.2))
    branch(cr + np.array([0, 0, 0.5]), _n((-0.1, -0.1, 1.0)), 2.0, config.fdm_pick(0.62, 0.7), 4)
    branch(cr + np.array([0.6, 0.4, 0.4]), _n((0.5, 0.3, 1.0)), 1.5, config.fdm_pick(0.5, 0.6), 3)
    # starfish on the rock at the front left
    sf = np.array([5.6, -7.6, H + 0.2])
    gops.append(("add", Ellipsoid(sf, (0.9, 0.9, 0.42)), 0.0))
    for j in range(5):
        a = math.radians(18 + 72 * j)
        dd = np.array([math.cos(a), math.sin(a), 0.0])
        tipp = sf + dd * 2.6 + np.array([0, 0, -0.05 + 0.25 * (j == 2)])
        gops.append(("add", Ellipsoid(lerp(sf, tipp, 0.5), (0.55, 1.4, 0.35), _basis((0, 0, 1), dd)), 0.3))
        if not config.FDM:
            for t in (0.3, 0.55, 0.8):
                gops.append(("add", Sphere(lerp(sf, tipp, t) + np.array([0, 0, 0.32 - 0.12 * t]), 0.13), 0.04))
    # cockle shell behind the left foot: ribbed dome
    cs = np.array([7.6, 3.4, H - 0.1])
    gops.append(("add", Ellipsoid(cs, (1.5, 1.3, 0.8), rot_matrix(0, 0, 30)), 0.0))
    for j in range(config.fdm_pick(9, 5)):
        a = math.radians(-70 + 140 * j / (config.fdm_pick(9, 5) - 1) + 30 + 90)
        dd = np.array([math.cos(a), math.sin(a), 0.0])
        hinge = cs - np.array([math.cos(math.radians(120)), math.sin(math.radians(120)), 0.0]) * 1.1
        gops.append(("add", Cone(hinge + np.array([0, 0, 0.55]), cs + dd * 1.35 + np.array([0, 0, 0.1]), _rf(0.18), _rf(0.22)), 0.06))
    # rocks and pebbles
    for (x, y, rx, ry, rz) in [(-5.4, 7.8, 1.6, 1.2, 1.1), (-8.2, 5.2, 1.0, 0.9, 0.7)]:
        gops.append(("add", Ellipsoid((x, y, H), (rx, ry, rz), rot_matrix(0, 0, x * 17)), 0.3))
    for (x, y, r) in [(-9.4, -2.0, 0.7), (0.6, -9.6, 0.55), (9.6, -2.4, 0.6), (6.4, 7.6, 0.6), (-2.4, -8.6, 0.5)]:
        gops.append(("add", Ellipsoid((x, y, H - 0.1), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = field_from_ops(gops, config.vox(0.11), pad=0.8)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the dorsal fin or head above the base top (the trident rises higher)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sahuagin.py",
#  "items": [
#   {"id": "detail:sahuagin", "name": "Sahuagin", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/sahuagin.jpg", "hp": 22, "armor_class": 12, "challenge": 0.5, "stat_block": "Sahuagin (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["coast", "desert", "water"],
#     "features": ["claws", "fins", "gills", "loincloth", "scars", "shark head", "tail", "teeth", "webbed feet", "webbed hands"],
#     "gear": ["cockle shell", "coral", "kelp rope belt", "shark tooth necklace", "starfish"],
#     "pose": ["snarling, claw raised"],
#     "race": ["sahuagin"],
#     "role": ["warrior"],
#     "weapons": ["trident"]}}
#  ]}
# ///
