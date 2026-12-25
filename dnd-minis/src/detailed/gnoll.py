"""Gnoll, Medium, 25 mm base: a hyena-headed raider stalking forward on digitigrade legs, head thrown
back in a cackle, a crude barbed spear gripped upright in the right fist and the clawed left hand raised
and spread beside the head.

Head (on the canine kit), pushed forward on a long, thick neck: a heavy hyena muzzle with the jaw
dropped open over blunt, robust bone-crusher teeth, a tongue lying low in the lower jaw, a sagittal
crest and masseters, and large, rounded, upright ears: thin cupped blades (`EarCup`: a flat-backed
leaf whose side edges curl forward, inside an oval outline) with hair lines fanning up the back, an inner ridge and tragus on a thickened base, added after the fur so the rims stay crisp.

Fur (realism pass): `HairFur`, a short coat drawn as hair. The Boar / Bugbear lock tiers are kept low
(a hint of overlapping tufts along the lie of the fur) and cut by fine V-groove strands drawn out along
the lie and gently waved, so the coat reads as short hair with the muscle masses showing through
instead of clay or wax drips; shortest on the muzzle and feet, a little longer on the chest, cheeks and
shoulders, with shallow recessed hyena spots. Mane: a low hair band along the spine from the back of
the skull to the withers (the hair lying up and back), with rows of two or three tapered locks rooted on
it that rise off the skin and sweep back, longest over the nape and withers. Short tail ending in a
bushy, pointed brush of long strands with a few short tufts at the tip.

Body: hunched hyena build with high, heavy forequarters (trapezius hump, deep chest, high withers) and a
back sloping to narrow hips. Lean, muscled arms; the right hand closes round the spear (a flat back of
the hand with a knuckle ridge, tapered three-segment fingers slanting across the haft, index thickest
and little finger smallest, a two-segment thumb wrapping the other way over the index finger, short
hooked claws); the raised left hand has knuckled three-segment fingers hooking toward the palm, a claw at
each tip. Digitigrade legs (thigh and hamstrings, forward knee, high hock with a tendon) on compact
four-toed clawed feet. Gear: a folded hide loincloth front and back with ragged hems under a knotted rope
belt, a strap across the chest and back, and a necklace of fangs on a twisted cord. Spear: a knobbly
haft with a rope binding below a jagged, barbed iron head. Earth base with a gnawed long bone, a
trophy skull and pebbles.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Func, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.arms import Plate
from detailed.biped import lerp, limb_ops, rays_points, rope_ops, strap, tube
from detailed.bugbear import Drape, LockFur, _perp, _seg_ell, first_hit, foot_ops
from detailed.canine import _basis, _n, _smoothstep, _tip, fur_pass, head_ops, surface_details
from detailed.membrane import polyline
from detailed.parts import bezier_tube_ops, bone_ops, skull_ops

META = {"name": "Gnoll", "diam": 25.0, "size": "M", "height": 33.0, "color": (150, 128, 92)}
TAGS = {"category": "monster", "race": "gnoll", "creature_type": "humanoid", "role": "raider", "weapons": ["spear"],
        "gear": ["necklace", "skull", "bone", "rope"], "armor": "none", "features": ["open mouth", "loincloth",
        "tail", "claws", "fur", "mane", "spots", "digitigrade"], "pose": "stalking"}
HEAD_TOP = None
S_HEAD = 1.02


# ------------------------------------------------------------------ fur
class HairFur(LockFur):
    """Short, fine hyena coat for canine.fur_pass: the Boar / Bugbear LockFur tiers kept low (a hint of
    overlapping tufts), cut by fine V-groove hair strands drawn out along the lie of the fur and gently
    waved by a low-frequency warp, so the coat reads as short hair over visible muscle instead of
    clay locks. width / length / amp size the tufts; strand: strand spacing (mm); s_amp: strand
    groove depth (mm). FDM keeps a low plain tuft pass, as the strands would not print."""

    def __init__(self, caps, flow, width, length, amp, seed, strand=0.32, s_amp=0.1, tier=0.5, warp=0.6):
        super().__init__(caps, flow, width, length, amp, seed)
        self.ws, self.s_amp, self.tier, self.warp = float(strand), float(s_amp), float(tier), float(warp)
        self.n_s1 = Noise3(1.0, seed + 77, n=96)
        self.n_s2 = Noise3(1.0, seed + 91, n=96)
        self.n_w = Noise3(1.0, seed + 13, n=64)

    def value(self, P):
        if config.FDM:
            return 0.75 * super().value(P)
        v = self.tier * super().value(P)
        q = P @ self.U.T
        a, b, c = q[:, 0], q[:, 1], q[:, 2]
        ws = self.ws
        wv = self.n_w(a / (self.W * 2.5), b / (self.W * 2.5), c / (self.L * 2.0))
        a2, b2 = a + self.warp * 2.0 * ws * wv, b - self.warp * 2.0 * ws * wv
        n1 = self.n_s1(a2 / ws, b2 / ws, c / (ws * 9.0))
        n2 = self.n_s2(a2 / (ws * 0.6), b2 / (ws * 0.6), c / (ws * 6.0))
        g = np.clip(1.0 - np.abs(n1) / 0.22, 0.0, 1.0) + 0.6 * np.clip(1.0 - np.abs(n2) / 0.2, 0.0, 1.0)
        return v + self.s_amp * (g - 0.35)


# ------------------------------------------------------------------ parts
class EarCup(Func):
    """Thin cupped ear blade of thickness t inside an elliptical outline (half width wo, half height ho):
    a flat middle whose side edges curl forward (depth profile 1 - u^4 across the width, a slight curve
    along the height), so the back reads as a flattened leaf with an edge rather than a dome. Concave face
    toward the frame's second column. c: centre of the outline; M: columns (across, bowl opening, up the
    ear); depth: depth of the bowl at its centre."""

    def mid(self, x, z):
        """Local Y of the mid-surface at local (x, z)."""
        u, w = x / self.wo, z / self.ho
        return -self.dp * (1.0 - u ** 4) * (1.0 - 0.3 * w * w)

    def __init__(self, c, M, wo, ho, depth, t):
        self.c, self.M = np.asarray(c, float), np.asarray(M, float)
        self.wo, self.ho, self.dp, self.t = float(wo), float(ho), float(depth), float(t)
        r = max(self.wo, self.ho) + self.t + self.dp
        super().__init__(self._d, self.c - r, self.c + r)

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        M = self.M
        x = M[0, 0] * dx + M[1, 0] * dy + M[2, 0] * dz
        y = M[0, 1] * dx + M[1, 1] * dy + M[2, 1] * dz
        z = M[0, 2] * dx + M[1, 2] * dy + M[2, 2] * dz
        u, w = x / self.wo, z / self.ho
        r2 = u * u + w * w
        cu, cw = 1.0 - u ** 4, 1.0 - 0.3 * w * w  # flat middle, side edges curling forward
        ys = -self.dp * cu * cw
        gx, gz = 4 * self.dp * u ** 3 * cw / self.wo, 0.6 * self.dp * cu * w / self.ho
        dpl = np.abs(y - ys) / np.sqrt(1.0 + gx * gx + gz * gz) - self.t / 2
        drim = (np.sqrt(r2) - 1.0) * min(self.wo, self.ho)
        rr = self.t / 2
        q0, q1 = dpl + rr, drim + rr
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - rr


def hyena_ear_ops(b0, tip, n_hint, s=1.0):
    """Large, rounded, upright hyena ear from its root b0 toward tip, the bowl opening toward n_hint:
    a thin cupped blade with a round top (broadest above the middle), a rolled rim, a thickened base
    folding into the skull, an inner ridge (antihelix) and a tragus at the root of the bowl. Added
    after the fur pass so the rim stays crisp."""
    b0, tip = np.asarray(b0, float), np.asarray(tip, float)
    e = _n(tip - b0)
    L = float(np.linalg.norm(tip - b0))
    n = _perp(n_hint, e)
    sd = np.cross(n, e)
    M = np.stack([sd, n, e], 1)
    t = config.fdm_pick(0.68, 1.15)
    c = b0 + e * 0.52 * L
    wo, ho = 0.44 * L * s, 0.52 * L
    dp = 0.3 * wo
    cup = EarCup(c, M, wo, ho, dp, t)
    ops = [("add", Ellipsoid(b0 + e * 0.08 * L - n * (dp + 0.1), np.array([0.62 * s, 0.38 * s, 0.3 * L]), M), 0.3),  # base
           ("add", cup, 0.25)]
    loc = lambda x, z, off: c + M @ np.array([x, cup.mid(x, z) + off, z])
    if not config.FDM:  # hair lines fanning up the back of the ear from its root
        for a in np.radians((-48, -24, 0, 24, 48)):
            q0, q1 = (-0.15 * math.sin(a) * wo, -0.55 * ho), (0.78 * math.sin(a) * wo, -0.55 * ho + 1.3 * ho * math.cos(a) * 0.95)
            pts = [loc(q0[0] + (q1[0] - q0[0]) * k, q0[1] + (q1[1] - q0[1]) * k, -t / 2) for k in np.linspace(0, 1, 5)]
            for p0, p1 in zip(pts[:-1], pts[1:]):
                ops.append(("sub", Cone(p0, p1, 0.07), 0.03))
    ops.append(("add", Ellipsoid(b0 + e * 0.38 * L - n * dp * 0.55 - sd * 0.12 * L, np.array([0.24, 0.22, 0.3 * L]) * s,
                                 _basis(e + sd * 0.25, n)), 0.1))  # inner ridge
    ops.append(("add", Sphere(b0 + e * 0.2 * L - n * dp * 0.4 + sd * 0.25 * L, 0.3 * s), 0.1))  # tragus
    return ops


def lean_arm_ops(J, s=0.82):
    """Long, lean, ropy arm (the bugbear's muscle layout, scaled by s)."""
    S, E, W = (np.asarray(j, float) for j in J)
    ua, fa = E - S, W - E
    fl_u = _perp(fa, ua)
    fl_f = _perp(-ua, fa)
    out_f = _n(np.cross(fa, fl_f))
    return [("add", Cone(S, E, 1.65 * s, 1.3 * s), 0.6),
            ("add", Sphere(E, 1.3 * s), 0.4),
            ("add", Cone(E, W, 1.45 * s, 0.88 * s), 0.5),
            ("add", _seg_ell(S, E, 0.1, np.array([1.9, 1.9, 2.1]) * s), 0.8),  # deltoid cap
            ("add", _seg_ell(S, E, 0.55, np.array([1.2, 1.2, 2.0]) * s, fl_u * 0.55 * s), 0.5),  # biceps
            ("add", _seg_ell(S, E, 0.45, np.array([1.3, 1.3, 2.4]) * s, -fl_u * 0.5 * s), 0.5),  # triceps
            ("add", Sphere(E - fl_u * 0.9 * s, 0.7 * s), 0.35),  # point of the elbow
            ("add", _seg_ell(E, W, 0.27, np.array([1.5, 1.4, 2.0]) * s, (out_f * 0.4 + fl_f * 0.3) * s), 0.5),  # forearm
            ("add", _seg_ell(E, W, 0.35, np.array([1.25, 1.2, 1.8]) * s, (-out_f * 0.35 + fl_f * 0.1) * s), 0.4),  # flexors
            ("add", _seg_ell(E, W, 0.93, np.array([1.05, 0.8, 0.9]) * s, up=fl_f), 0.35)]  # flattened wrist


def raised_claw_hand(c, fwd, palm, s=1.0, spread=1.0, flen=1.0):
    """Raised, threatening clawed hand: palm at c, fingers toward fwd and spread, each finger in three
    knuckled segments hooking toward the palm side `palm`, a hooked claw at every tip; the thumb swung
    out to the side. flen scales the finger segment lengths. Returns (body ops, claw ops)."""
    fw = _n(fwd)
    pn = _perp(palm, fw)
    sd = np.cross(pn, fw)
    M = np.stack([sd, pn, fw], 1)
    P = lambda q: np.asarray(c, float) + s * (M @ np.asarray(q, float))
    rf = config.r_feature
    body = [("add", Ellipsoid(P((0, 0.0, 0.0)), np.array([1.0, 0.55, 1.05]) * s, M), 0.25 * s)]
    claws = []
    for k in range(4):
        x = (-0.72 + 0.48 * k)
        a = math.radians((-1.5 + k) * 10 * spread)
        d = np.array([math.sin(a), 0, math.cos(a)])
        curl = (0.12 + 0.05 * abs(k - 1.5), 0.32, 0.42)  # radians at each joint, toward the palm
        p = np.array([x * 0.85, 0.05, 0.8])
        pts = [p]
        for seg, (ln, cu) in enumerate(zip(((0.95 - 0.1 * abs(k - 1.5)) * flen, 0.68 * flen, 0.5 * flen), curl)):
            ang = sum(curl[:seg + 1])
            dd = d * math.cos(ang) + np.array([0, math.sin(ang), 0])  # local +Y is the palm side
            pts.append(pts[-1] + dd * ln)
        fr = config.fdm_pick(1.0, 1.15)
        r = (rf(0.4 * s) * fr, rf(0.37 * s) * fr, rf(0.34 * s) * fr, rf(0.32 * s) * fr)
        body.append(("add", Sphere(P(pts[0]) - pn * 0.08 * s, r[0] * 1.1), 0.14 * s))  # knuckle
        for i in range(3):
            body.append(("add", Cone(P(pts[i]), P(pts[i + 1]), r[i], r[i + 1] * 0.92), 0.1 * s))
            if i:  # joint: a slight dorsal bump, not a bead
                body.append(("add", Sphere(P(pts[i]) - pn * 0.06 * s, r[i] * 1.0), 0.08 * s))
        tg = _n(P(pts[3]) - P(pts[2]))
        c1 = P(pts[3]) + tg * 0.3 * s
        hook = _n(tg + pn * 0.9)
        claws.append(("add", Cone(P(pts[3]) - tg * 0.05, c1, rf(0.33 * s), rf(0.31 * s)), 0.04))
        claws.append(("add", Cone(c1, c1 + hook * 0.32 * s, rf(0.31 * s), rf(0.27)), 0.04))
    th0 = np.array([-0.95, 0.2, -0.1])  # thumb, swung out and forward
    th1 = th0 + np.array([-0.55, 0.45, 0.75])
    th2 = th1 + np.array([-0.05, 0.45, 0.45])
    body.append(("add", Cone(P(th0), P(th1), rf(0.42 * s), rf(0.36 * s)), 0.12 * s))
    body.append(("add", Sphere(P(th1), rf(0.38 * s)), 0.06 * s))
    body.append(("add", Cone(P(th1), P(th2), rf(0.36 * s), rf(0.3 * s)), 0.08 * s))
    tg = _n(P(th2) - P(th1))
    claws.append(("add", Cone(P(th2), P(th2) + _n(tg + pn * 0.7) * 0.45 * s, rf(0.3 * s), _tip(0.17)), 0.04))
    for x in (-0.55, 0.0, 0.55):  # tendons on the back of the hand
        body.append(("add", Cone(P((x * 0.8, -0.42, -0.5)), P((x, -0.4, 0.6)), rf(0.16 * s)), 0.15 * s))
    return body, claws


def bristle(f, root, out, sweep, ln, r0, rng, k=0.12):
    """One tapered tuft of bristles: from root (sunk under the surface) standing out along `out`, then
    bending to sweep back along `sweep`, tapering to a blunt point (the printable minimum)."""
    r_tip = config.fdm_pick(0.3, 0.5)
    bend = root + out * ln * 0.55 + sweep * ln * 0.15
    tip = bend + out * ln * 0.2 + sweep * ln * 0.45 + rng.normal(0, 0.06, 3)
    rm = r_tip + (r0 - r_tip) * 0.4
    f.add(Cone(root, bend, r0, rm), k=k)
    f.add(Cone(bend, tip, rm, r_tip), k=0.05)


def _mane_frame(spine, u):
    """Point on the inner spine curve (inside the neck and back), backward tangent and the dorsal
    direction (perpendicular to the spine in the sagittal plane, up and back) at u."""
    p = spine(u)
    tang = _n(spine(min(u + 0.03, 1.0)) - spine(max(u - 0.03, 0.0)))
    tang = _n(tang * np.array([0.0, 1.0, 1.0]))
    return p, tang, np.array([0.0, -tang[2], tang[1]])


def mane_height(u):
    """Height of the mane (mm) along the spine curve: low behind the skull, tallest over the nape and
    withers, dying out down the back."""
    return (0.4 + 0.9 * math.exp(-((u - 0.35) / 0.2) ** 2)) * _smoothstep(0.06, 0.2, u) * (1.0 - _smoothstep(0.62, 0.9, u)) + 0.1


def mane_ridge(f, path):
    """Hyena mane, solid part: a low band of hair along the spine from the back of the skull to the
    middle of the back, raised most over the nape and withers. Returns its hair-fur regions
    [(capsules, flow)], the hair lying up and back."""
    regs = []
    for u in np.linspace(0.1, 0.85, 28):
        p, tang, up = _mane_frame(path, u)
        sp = first_hit(f, p, up, t_max=5.0)
        if sp is None:
            continue
        hgt = mane_height(u)
        ax = _n(up + tang * 0.45)
        f.add(Ellipsoid(sp + ax * hgt * 0.05, (0.8, 0.9, 0.3 + hgt * 0.3), _basis(ax, tang)), k=0.4)  # hair band
    for u0, u1 in ((0.0, 0.3), (0.3, 0.6), (0.6, 0.95)):
        p0, tang, up = _mane_frame(path, (u0 + u1) / 2)
        regs.append(([(path(u0) + up * 2.2, path(u1) + up * 2.2, 1.5)], _n(up + tang * 0.9)))
    return regs


def mane_crest(f, spine, rng):
    """Bristling hyena mane down the nape and withers: rows of tapered locks rooted on the hair band
    along the spine, two or three to a row with a little splay, each rising off the skin and sweeping
    back in a curve, longest over the nape and withers (the Orc Warrior's crest locks, laid along the
    neck)."""
    rf = config.r_feature
    side0 = np.array([1.0, 0, 0])
    r0 = config.fdm_pick(0.5, 0.6)
    for i, u in enumerate(np.arange(0.1, 0.64, 0.036)):
        p, tang, up = _mane_frame(spine, u)
        hgt = mane_height(u)
        L = (0.55 + 0.85 * hgt) * rng.uniform(0.85, 1.12)
        xs = (-0.32, 0.32) if i % 2 == 0 else (-0.45, 0.0, 0.45)
        for x in xs:
            d0 = _n(up + side0 * x * 0.7)
            sp = first_hit(f, p + side0 * x * 0.6, d0, t_max=5.0)
            if sp is None:
                continue
            Lk = L * rng.uniform(0.8, 1.0) * (1.0 - 0.3 * abs(x))
            spl = side0 * (x * 0.5 + rng.uniform(-0.12, 0.12))
            p0 = sp - d0 * 0.3
            p1 = sp + d0 * Lk * 0.6 + tang * Lk * 0.1 + spl * 0.4
            p2 = sp + d0 * Lk * (0.85 - 0.35 * u) + tang * Lk * (0.6 + 0.4 * u) + spl
            for op, prim, k in bezier_tube_ops(p0, p1, p2, r0, rf(0.31), n=7, k=0.12):
                f.apply(prim, op, k)


def barbed_spear(f, B, ax, flat, length, rs):
    """Crude spear from the butt B along ax: knobbly haft, rope binding, jagged barbed head. Returns the tip."""
    ax = _n(ax)
    nn = _n(np.asarray(flat, float) - ax * (np.asarray(flat, float) @ ax))
    wd = np.cross(nn, ax)
    rf = config.r_feature
    T = B + ax * length
    tube(f, [B + ax * t for t in np.linspace(0, length, 8)], rs, k=0.0)
    for t, a in ((0.18, 0.4), (0.41, 2.1), (0.63, 4.0), (0.79, 1.2)):  # knots in the wood
        f.add(Sphere(B + ax * length * t + (math.cos(a) * nn + math.sin(a) * wd) * rs * 0.75, rs * 0.55), k=0.12)
    f.add(Cone(B - ax * 0.05, B + ax * 0.8, rs * 0.8, rs * 1.0), k=0.08)  # worn butt
    for op, p, k in rope_ops([T - ax * 2.6, T + ax * 0.2], config.fdm_pick(0.46, 0.64), twist=3.0):  # binding
        f.apply(p, op, k)
    f.add(Cone(T - ax * 0.4, T + ax * 0.6, rs * 1.15, rs * 0.7), k=0.06)  # tang collar
    L = 6.0
    hw = config.fdm_pick(1.05, 1.2)
    # jagged blade: two pairs of backward barbs below a long point, ragged notches along the edges
    b1, b2 = config.fdm_pick(1.45, 1.25), config.fdm_pick(1.35, 1.2)  # barb reach (blunter in FDM)
    pts = [(0.0, -0.4), (0.5, -hw * b1), (0.9, -hw * 0.75), (1.9, -hw * 1.05), (2.6, -hw * b2), (2.9, -hw * 0.7),
           (4.0, -hw * 0.62), (4.3, -hw * 0.5), (L, 0.0),
           (4.4, hw * 0.48), (4.0, hw * 0.65), (2.9, hw * 0.72), (2.6, hw * b2), (1.9, hw * 1.0), (0.9, hw * 0.78),
           (0.5, hw * b1), (0.0, 0.4)]
    t = config.fdm_pick(0.95, 1.15)
    f.add(Plate(T + ax * 0.2, ax, wd, pts, t, te=config.fdm_pick(0.58, 0.95), bevel=0.6,
                edge_mask=[True] * (len(pts) - 1) + [False], rr=0.04), k=0.05)
    for sg in (-1, 1):  # hammered midrib
        f.add(Cone(T + ax * 0.2 + nn * sg * t * 0.3, T + ax * (L - 0.8) + nn * sg * t * 0.2, rf(0.26), 0.1), k=0.05)
    if not config.FDM:
        for a in (1.2, 3.4):  # pitting on the blade faces
            for sg in (-1, 1):
                f.sub(Sphere(T + ax * (0.2 + a) + wd * 0.45 * (1 if a > 2 else -1) + nn * sg * (t * 0.5 + 0.05), 0.14), k=0.03)
    return T + ax * (L + 0.2)


def grip_hand(c, axis, out, rh, thumb_end=1):
    """Clawed hand closed round a haft of radius rh at c (back of the hand toward `out`): a flat
    back of the hand with a knuckle ridge, four tapered three-segment fingers (index thickest, little
    finger smallest and shortest) curled round the haft, a two-segment thumb locked over the index
    finger at the `thumb_end` (+1 / -1 along axis) end, and a short hooked claw at every tip.
    Returns (ops, claw ops)."""
    c = np.asarray(c, float)
    u, v, w = frame(axis, up=out)
    M = np.stack([u, v, w], 1)
    rf0 = config.fdm_pick(0.42, 0.52)
    ops = [("add", Ellipsoid(c + v * (rh + 0.7) + u * 0.1 + w * thumb_end * 0.2, (1.1, 0.6, 1.5), M), 0.35),  # back of the hand
           ("add", Ellipsoid(c + v * (rh + 0.25) + u * (rh + 0.3) - w * thumb_end * 0.5, (0.6, 0.6, 1.1), M), 0.35)]  # heel of the palm
    claws = []
    tz = thumb_end
    ring = lambda z, a, r: c + w * (z - tz * 0.16 * a) + r * (math.cos(a) * v + math.sin(a) * u)  # fingers slant across the haft
    for kf, (zf, sc, a_end) in enumerate(((1.28, 1.0, 228), (0.42, 0.98, 232), (-0.42, 0.93, 228), (-1.2, 0.82, 218))):
        z = tz * zf
        rf = rf0 * sc
        rr = rh + rf * 0.92
        a0, j1, j2, ae = (math.radians(x) for x in (-30, 62, 142, a_end))
        ops.append(("add", Sphere(ring(z, a0, rr + 0.18), rf * 1.08), 0.2))  # knuckle
        segs = ((a0, j1, rf, rf * 0.96), (j1, j2, rf * 0.96, rf * 0.9), (j2, ae, rf * 0.9, rf * 0.84))
        for p, q, r0, r1 in segs:
            ops.append(("add", Cone(ring(z, p, rr), ring(z, q, rr), r0, r1), 0.1))
        for q, r in ((j1, rf * 0.96), (j2, rf * 0.9)):  # joint: a slight bump on the outside of the bend
            ops.append(("add", Sphere(ring(z, q, rr + 0.06), r), 0.1))
        tp = ring(z, ae, rr)
        tg = -math.sin(ae) * v + math.cos(ae) * u
        inward = -(math.cos(ae) * v + math.sin(ae) * u)
        p1 = tp + tg * 0.4 * sc + inward * 0.05
        claws.append(("add", Cone(tp - tg * 0.1, p1, config.r_feature(0.29 * sc), config.r_feature(0.24)), 0.05))
        claws.append(("add", Cone(p1, p1 + (tg * 0.3 + inward * 0.3) * sc, config.r_feature(0.24), _tip(0.14)), 0.04))
    ops.append(("add", Ellipsoid(ring(0.0, math.radians(-25), rh + rf0 + 0.2), (0.45, 0.4, 1.9), M), 0.2))  # knuckle ridge
    # thumb: wraps the other way round the haft, over the index finger's middle joint
    tring = lambda z, a, r: c + w * z + r * (math.cos(a) * v + math.sin(a) * u)
    t0 = tring(tz * 1.45, math.radians(-50), rh + 0.7)
    t1 = tring(tz * 1.4, math.radians(-100), rh + 0.55)
    t2 = tring(tz * 0.75, math.radians(-140), rh + 0.6)
    ops.append(("add", Cone(t0, t1, 0.5, 0.43), 0.15))
    ops.append(("add", Sphere(t1 + (t1 - c) * 0.03, 0.43), 0.08))
    ops.append(("add", Cone(t1, t2, 0.43, 0.36), 0.1))
    ops.append(("add", Ellipsoid(tring(tz * 1.1, math.radians(-40), rh + 0.5), (0.55, 0.5, 0.8), M), 0.3))  # thenar pad
    tgt = _n(t2 - t1)
    claws.append(("add", Cone(t2, t2 + tgt * 0.4 - _n(t2 - c - w * ((t2 - c) @ w)) * 0.15, config.r_feature(0.27), _tip(0.12)), 0.05))
    return ops, claws


# ------------------------------------------------------------------ model
def build(seed=211):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.11, 0.115))
    Z = lambda z: H + z
    g = H + 0.05
    rh = config.r_haft
    rng = np.random.default_rng(seed)
    ops, det, ears = [], [], []
    hunch = rot_matrix(30, 0, 0)
    # ---- hunched torso: narrow waist, deep chest, sloping hyena back (high shoulders, low hips)
    ops += [("add", Ellipsoid((0, 1.4, Z(14.4)), (2.7, 2.3, 2.3)), 0.0),  # pelvis, narrow hyena hips
            ("add", Ellipsoid((0, 0.2, Z(18.0)), (2.8, 2.2, 2.6), rot_matrix(18, 0, 0)), 1.4),  # waist
            ("add", Ellipsoid((0, -1.5, Z(21.6)), (3.7, 2.9, 3.2), hunch), 1.5),  # chest
            ("add", Ellipsoid((0, 0.9, Z(23.4)), (3.8, 2.6, 2.6), hunch), 1.5),  # hunched upper back
            ("add", Ellipsoid((0, 0.4, Z(25.0)), (2.2, 2.0, 1.6), hunch), 1.0),  # high withers
            ("add", Cone((0, -1.4, Z(23.6)), (0, -4.9, Z(26.4)), 2.25, 1.65), 0.9),  # long thick neck, thrust forward
            ("add", Ellipsoid((0, -1.2, Z(25.2)), (2.6, 2.2, 1.5), rot_matrix(-25, 0, 0)), 1.0)]  # trapezius hump: high, heavy forequarters
    for sx in (-1, 1):
        ops.append(("add", Sphere((sx * 4.0, -1.2, Z(23.6)), 1.6), 1.0))  # shoulders
        ops.append(("add", Ellipsoid((sx * 1.6, -3.2, Z(22.0)), (1.6, 0.8, 1.3), rot_matrix(20, 0, sx * 12)), 0.8))  # pectorals
        ops.append(("add", Ellipsoid((sx * 2.2, -1.9, Z(18.6)), (1.0, 0.9, 2.0), rot_matrix(14, 0, sx * 8)), 0.8))  # ribcage under the arm
        ops.append(("add", Ellipsoid((sx * 1.9, 1.8, Z(22.4)), (1.4, 1.0, 2.4), rot_matrix(-20, 0, sx * 14)), 0.8))  # lats
    # ---- head: canine kit (heavy jaw, nose tipped up in a cackle, turned a little to its left)
    hc = np.array([0.25, -6.4, Z(27.7)])
    hR = rot_matrix(-16, 0, 9)
    hb, hd, info = head_ops(hc, hR, s=S_HEAD, wide=1.04, jaw_open=32.0, heavy=1.2, ear_back=0.35, ears=False)
    ops += hb
    HP = lambda q: hc + S_HEAD * (hR @ np.asarray(q, float))
    ops.append(("add", Ellipsoid(HP((0, 0.9, 1.35)), np.array([0.45, 1.3, 0.5]) * S_HEAD, hR), 0.45))  # sagittal crest
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(HP((sx * 1.3, -0.3, -0.6)), np.array([0.55, 1.1, 0.85]) * S_HEAD, hR @ rot_matrix(30, 0, 0)), 0.5))  # masseters
        ears += hyena_ear_ops(HP((sx * 1.2, 0.5, 1.05)), HP((sx * 1.95, 0.95, 3.35)), hR @ np.array([sx * 0.85, -1.0, 0.1]), s=S_HEAD)
    det += hd + ears
    # robust, blunt bone-crusher teeth over the kit's slender ones (same roots), and a thick tongue
    JO = 32.0
    JP = lambda q: HP(np.array([0, -1.0, -0.9]) + rot_matrix(JO, 0, 0) @ (np.asarray(q, float) - np.array([0, -1.0, -0.9])))
    mh = 1.2
    rf = config.r_feature
    for sx in (-1, 1):
        det.append(("add", Cone(HP((sx * 0.56 * mh, -4.15, -0.9)), HP((sx * 0.5 * mh, -4.28, -1.7)), rf(0.42), rf(0.3)), 0.05))
        det.append(("add", Cone(JP((sx * 0.44 * mh, -4.0, -1.05)), JP((sx * 0.42 * mh, -3.85, -0.4)), rf(0.41), rf(0.3)), 0.05))
        for k in range(3):
            yk = -3.55 + 0.45 * k
            det.append(("add", Cone(HP((sx * 0.72 * mh, yk, -0.92)), HP((sx * 0.72 * mh, yk + 0.05, -1.3)), rf(0.4), rf(0.36)), 0.05))
            det.append(("add", Cone(JP((sx * 0.58 * mh, yk + 0.1, -1.05)), JP((sx * 0.58 * mh, yk + 0.1, -0.72)), rf(0.4), rf(0.36)), 0.05))
    for k in range(6):  # incisors
        x = (-0.45 + 0.18 * k) * mh
        det.append(("add", Sphere(HP((x, -4.82 + 0.06 * abs(k - 2.5), -0.98)), rf(0.36)), 0.05))
        det.append(("add", Sphere(JP((x * 0.85, -4.55 + 0.05 * abs(k - 2.5), -0.98)), rf(0.35)), 0.05))
    det.append(("add", Ellipsoid(JP((0, -2.9, -1.38)), np.array([0.44 * mh, 1.3, 0.24]) * S_HEAD, hR @ rot_matrix(JO, 0, 0)), 0.12))  # tongue, low in the jaw
    det.append(("sub", Cone(JP((0, -3.9, -1.08)), JP((0, -2.4, -1.05)), 0.1), 0.05))  # its median groove
    # ---- mane path: crown to the middle of the back
    mane_path = [HP((0, 1.4, 1.5)), np.array([0, -2.6, Z(27.2)]), np.array([0, 0.6, Z(26.0)]),
                 np.array([0, 2.6, Z(22.4)]), np.array([0, 3.2, Z(18.2)])]
    mane = polyline(mane_path)
    # ---- digitigrade legs: thigh, knee forward, hock high and back, compact four-toed feet; left foot leading
    legs = {1: [(2.4, 0.9, Z(14.0)), (3.1, -3.4, Z(9.0)), (3.3, -0.8, Z(3.9)), (3.3, -1.6, g + 1.15)],
            -1: [(-2.4, 1.6, Z(14.0)), (-3.1, -0.6, Z(8.6)), (-3.3, 3.9, Z(3.9)), (-3.3, 3.1, g + 1.15)]}
    for sx, J in legs.items():
        J = [np.array(j, float) for j in J]
        ops += limb_ops(J, [2.0, 1.35, 0.95, 0.85], k=0.6)
        ops.append(("add", Ellipsoid(lerp(J[0], J[1], 0.45), (1.95, 2.1, 2.9), _basis(J[1] - J[0], (0, -1, 0))), 0.8))  # thigh
        ops.append(("add", Ellipsoid(lerp(J[0], J[1], 0.55) + np.array([sx * 0.2, 0.9, 0]), (1.5, 1.4, 2.4), _basis(J[1] - J[0], (0, 1, 0))), 0.6))  # hamstrings
        ops.append(("add", Ellipsoid(lerp(J[1], J[2], 0.3) + np.array([0, 0.4, 0.2]), (1.2, 1.35, 2.0), _basis(J[2] - J[1], (0, 0, 1))), 0.6))  # calf
        ops.append(("add", Cone(lerp(J[1], J[2], 0.55) + np.array([0, 0.5, 0]), J[2] + np.array([0, 0.75, 0.1]), 0.55, 0.42), 0.3))  # hock tendon
        legs[sx] = J
        fo, fd = foot_ops(J[3], (0.1 * sx, -1.0, 0), s=config.fdm_pick(0.78, 1.0), ground=g)
        ops += fo
        det += fd
    # ---- short bushy tail, hanging and kinked, rooted above the belt
    tail = [(0, 3.3, Z(16.2)), (0.5, 5.6, Z(15.0)), (1.2, 6.3, Z(11.8)), (1.6, 6.5, Z(9.8)), (1.5, 6.0, Z(8.4))]
    ops += bezier_tube_ops(tail[0], tail[1], tail[2], 1.0, 1.3, n=9, k=0.5)
    ops += bezier_tube_ops(tail[2], tail[3], tail[4], 1.3, rh(0.6), n=6, k=0.4)
    t2, t3, t4 = (np.array(q, float) for q in tail[2:])
    ops.append(("add", Ellipsoid(lerp(t2, t3, 0.7), (1.45, 1.45, 1.9), _basis(t3 - t2, (0, 1, 0))), 0.5))  # bushy brush
    ops.append(("add", Cone(t3, t4 + np.array([0.0, -0.1, -0.9]), 1.25, config.fdm_pick(0.45, 0.6)), 0.5))  # brush tapering to a point
    # ---- arms: right fist round the spear, left hand raised and clawing
    r_grip = np.array([-5.6, -4.4, Z(17.2)])
    ax_s = _n(np.array([0.08, -0.28, 1.0]))
    rs = rh(0.55)
    o_r = _n(np.array([-1.0, 0.2, 0.0]) - ax_s * (np.array([-1.0, 0.2, 0.0]) @ ax_s))
    arms = {-1: [(-4.0, -1.2, Z(23.6)), (-6.3, -1.4, Z(19.0)), None],
            1: [(4.0, -1.2, Z(23.6)), (6.4, -3.2, Z(21.6)), (6.0, -5.6, Z(26.0))]}
    arms[-1][2] = r_grip + o_r * (rs + 0.8) + _n(np.array(arms[-1][1]) - r_grip) * 0.9
    for sx, J in arms.items():
        J = [np.array(j, float) for j in J]
        ops += lean_arm_ops(J)
        arms[sx] = J
    el, wr = arms[1][1], arms[1][2]
    fa = _n(wr - el)
    hb_, claws = raised_claw_hand(wr + fa * 0.95, fa, (-0.3, -1.0, -0.1), s=config.fdm_pick(1.12, 1.25), spread=1.25)
    det += hb_
    # ---- field
    f = field_from_ops(ops, h, pad=2.4)
    spine = polyline([np.array([0, -4.3, Z(26.5)]), np.array([0, -2.6, Z(25.1)]), np.array([0, -0.6, Z(24.1)]),
                      np.array([0, 1.2, Z(22.0)]), np.array([0, 2.0, Z(19.0)])])
    mane_regs = mane_ridge(f, spine)
    # ---- fur: directional locks; short and coarse on the face and limbs, long in the mane and tail
    sp_tail = (np.array(tail[0]), np.array(tail[4]), 1.9)
    HF = HairFur
    regions = [HF([(info["muzzle0"], info["muzzle1"], 1.4)], hR @ np.array([0, 1.0, 0.3]), 0.3, 0.6, 0.03, seed, strand=0.22, s_amp=0.04),
               HF([(hc, info["skull"], 2.5), (info["brow"], info["muzzle0"], 1.6)], hR @ np.array([0, 1.0, 0.15]), 0.35, 0.8, 0.05, seed + 1, strand=0.25, s_amp=0.05),
               HF([(mane(0.7), mane(1.0), 1.9)], (0, 0.75, -0.65), 0.45, 1.2, 0.12, seed + 2, strand=0.3, s_amp=0.09),  # end of the mane
               HF([sp_tail], _n(np.array(tail[4]) - np.array(tail[0])), 0.45, 1.5, 0.2, seed + 3, strand=0.32, s_amp=0.13, tier=0.6),
               HF([((0, -2.8, Z(23.0)), (0, -2.4, Z(18.5)), 2.4)], (0, -0.15, -1.0), 0.45, 1.1, 0.1, seed + 4, s_amp=0.08)]  # chest
    for i, (caps, flow) in enumerate(mane_regs):  # hair standing up the crest
        regions.append(HF(caps, flow, 0.4, 1.3, 0.14, seed + 30 + i, strand=0.3, s_amp=0.11, tier=0.6))
    for sx in (-1, 1):
        S, E, W = arms[sx]
        regions.append(HF([(HP((sx * 1.6, 0.2, -1.0)), (sx * 1.4, -3.0, Z(24.2)), 1.5)], (sx * 0.35, 0.8, -0.6), 0.4, 1.0, 0.1, seed + 5 + sx, s_amp=0.08))  # cheek ruff
        regions.append(HF([(S, lerp(S, E, 0.5), 2.0)], (sx * 0.4, 0.2, -1.0), 0.4, 0.9, 0.07, seed + 8 + sx))  # shoulder
        regions.append(HF([(lerp(S, E, 0.4), E, 1.5)], E - S, 0.35, 0.8, 0.05, seed + 11 + sx, strand=0.26))  # upper arm
        regions.append(HF([(E, lerp(E, W, 0.85), 1.5)], _n(E - W) + np.array([0, 0, -0.7]), 0.35, 0.8, 0.05, seed + 14 + sx, strand=0.26))  # forearm
        Hp, K, A, Ft = legs[sx]
        regions.append(HF([(Hp, lerp(Hp, K, 0.9), 2.3)], (0, 0.2, -1.0), 0.4, 0.9, 0.06, seed + 17 + sx))  # thigh
        regions.append(HF([(K, A, 1.6)], (0, 0.35, -1.0), 0.32, 0.7, 0.05, seed + 20 + sx, strand=0.26))  # shank
        regions.append(HF([(A, Ft, 1.3)], _n(Ft - A), 0.28, 0.5, 0.03, seed + 23 + sx, strand=0.22, s_amp=0.05))  # metatarsus
    body_fur = HF([], (0, 0.5, -1.0), 0.4, 0.9, 0.07, seed + 26)
    quiet = [(info["muzzle1"], info["nose"], 1.2), (info["jaw0"], info["jaw1"], 1.1)]
    fur_pass(f, regions, body_fur, quiet=quiet, band=0.9)
    spot_pass(f, seed + 6, depth=config.fdm_pick(0.07, 0.1), avoid=[(hc, info["nose"], 3.6), (arms[1][1], arms[1][2] + fa * 3.0, 2.2), (arms[-1][1], arms[-1][2], 2.0),
                                  (mane(0.0), mane(1.0), 1.6)], z_min=Z(5.0))
    for op, p, k in det + claws:
        f.apply(p, op, k)
    surface_details(f, info)
    # ---- erect mane crest, tail brush
    mane_crest(f, spine, rng)
    tp = polyline([np.array(q, float) for q in tail])
    for u in (0.9,):  # a few short tufts at the tip of the brush
        c0 = tp(u)
        tg = _n(tp(min(u + 0.05, 1.0)) - tp(u - 0.05))
        uu, vv, _w = frame(tg)
        for a in np.radians(np.linspace(0, 360, 4, endpoint=False) + 20):
            rd = math.cos(a) * uu + math.sin(a) * vv
            sp = first_hit(f, c0, rd, t_max=3.0)
            if sp is not None:
                bristle(f, sp - rd * 0.35, _n(rd * 0.35 + tg), tg, rng.uniform(0.7, 0.95),
                        config.fdm_pick(0.5, 0.6), rng)
    # ---- hide loincloth front and back (folded, ragged hem) under a rope belt
    th = config.fdm_pick(1.0, 1.45)
    for args in ((0.3, 2.0, 2.6, -1.6, -4.4, Z(16.0), Z(9.4), th, seed + 40, 2.4, 0.38, 0.6),
                 (-0.1, 2.3, 2.8, 3.5, 4.8, Z(15.8), Z(10.2), th, seed + 41, 2.6, 0.38, 2.0)):
        dr = Drape(*args[:9], lam=args[9], fold=args[10], phase=args[11])
        if config.FDM:  # broader, shallower tongues on the hem
            rag0 = dr.rag
            dr.rag = lambda x, y, r0=rag0: 0.6 * r0(x * 0.6, y)
        f.add(dr, k=0.1)
    belt_c = np.array([0, 1.2, Z(15.6)])
    belt = rays_points(f, [(belt_c, (math.cos(a), math.sin(a) * 1.0, 0.0)) for a in np.radians(np.arange(0, 360, 12))], off=-0.05, t_max=7.0)
    loop = [p for p, _n_ in belt] + [belt[0][0]]
    for op, p, k in rope_ops(loop, config.fdm_pick(0.44, 0.64), twist=3.2):
        f.apply(p, op, k)
    kn = f.surface_point(belt_c, (0.55, -1.0, 0))
    if kn is not None:  # knot and two hanging ends at the left hip
        f.add(Sphere(kn + _n((0.55, -1.0, 0)) * 0.3, 0.75), k=0.15)
        for dx in (-0.35, 0.4):
            for op, p, k in rope_ops([kn + np.array([dx, -0.3, -0.3]), kn + np.array([dx * 1.6, -0.55, -3.0])], config.fdm_pick(0.4, 0.62)):
                f.apply(p, op, k)
            f.add(Sphere(kn + np.array([dx * 1.6, -0.55, -3.1]), config.r_feature(0.42)), k=0.1)  # frayed knot at the end
    # ---- chest strap (right shoulder to left hip), necklace of fangs
    a0, a1 = np.array([-3.8, -1.4, Z(24.2)]), np.array([2.8, -0.6, Z(16.2)])
    rays = [(lerp(a0, a1, t), _n((0, -1.0, 0.35))) for t in np.linspace(0, 1, 10)]
    strap(f, rays_points(f, rays, off=0.0, t_max=6.0), 1.0, 0.45, rivets=0)
    b0, b1 = np.array([-3.4, 0.6, Z(24.6)]), np.array([2.6, 2.2, Z(16.0)])
    rays_b = [(lerp(b0, b1, t), _n((0, 1.0, 0.25))) for t in np.linspace(0, 1, 10)]
    strap(f, rays_points(f, rays_b, off=0.0, t_max=6.0), 1.0, 0.45, rivets=0)
    neck_c = np.array([0, -3.0, Z(24.6)])
    nl = rays_points(f, [(neck_c, _n((math.cos(a) * 1.0, -0.15 + math.sin(a) * 0.95, -0.55 + 0.2 * math.sin(a))))
                         for a in np.radians(np.arange(200, 341, 14))], off=0.1, t_max=6.0)
    if len(nl) > 2:
        for op, p, k in rope_ops([p for p, _n_ in nl], config.fdm_pick(0.34, 0.62), twist=3.0):
            f.apply(p, op, k)
        for i, (p, n) in enumerate(nl[1:-1]):  # fangs hanging from the cord
            down = _n(np.array([0, 0, -1.0]) + n * 1.1)  # tipped out off the chest
            f.add(Cone(p + down * 0.1, p + down * (0.75 + 0.15 * (i % 2)), config.r_feature(0.45), rf(0.28)), k=0.05)
    # ---- spear in the right fist
    B = r_grip - ax_s * ((r_grip[2] - g) / ax_s[2])
    tip = barbed_spear(f, B, ax_s, (1.0, 0.25, 0.0), 23.6, rs)
    hops, hclaws = grip_hand(r_grip, ax_s, o_r, rs, thumb_end=1)
    for op, p, k in hops + hclaws:
        f.apply(p, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(hc + np.array([0, 0.6, 0]), (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- ground: gnawed long bone and pebbles
    gops = bone_ops((5.2, 6.8, H + 0.45), (9.4, 1.2, H + 0.5), r=0.55, knob=0.95)
    sk_c, sk_s, sk_R = np.array([-9.0, -1.9, H + 0.9]), config.fdm_pick(0.72, 0.8), rot_matrix(-12, -8, -22)
    gops += skull_ops(sk_c, yaw=-22, pitch=-12, roll=-8, scale=sk_s)  # trophy skull, face turned to the front and 3/4 views
    for (x, y, r) in [(-8.6, -6.0, 0.9), (-9.6, -4.6, 0.6), (8.4, -7.2, 0.75), (-6.0, 8.4, 0.8), (1.6, 9.6, 0.6)]:
        gops.append(("add", Ellipsoid((x, y, H - 0.1), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = field_from_ops(gops, config.vox(0.11), pad=0.8)
    skull_sutures(gf, sk_c, sk_R, sk_s)
    for x, y in ((6.6, 4.9), (8.0, 3.0)):  # tooth marks
        gf.sub(Sphere((x, y, H + 1.0), 0.22), k=0.05)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    INFO["spear_tip"] = tip
    return base + gf.to_manifold() + m_body


INFO = {}


def skull_sutures(f, c, R, s):
    """Cranial sutures on parts.skull_ops' cranium (centre c, rotation R, scale s), so the skull reads
    as a skull from behind and above too: the sagittal suture over the crown, the coronal suture across
    the top behind the brow, the lambdoid suture across the back, and a nuchal ridge low on the
    occiput. Grooves are cut on the cranium ellipsoid's surface; FDM keeps only the ridge."""
    cen, rad = np.array([0.0, 0.2, 0.0]), np.array([1.95, 2.3, 2.0])
    W = lambda q: c + s * (R @ q)
    on = lambda d: cen + np.asarray(d, float) / np.linalg.norm(np.asarray(d, float) / rad)  # cranium surface along d
    f.add(Ellipsoid(W(on((0, 1.0, -0.45)) - s * (R @ np.array([0, 0.15, 0]))), np.array([1.1, 0.22, 0.2]) * s, R), k=0.1)  # nuchal ridge
    if config.FDM:
        return
    r = 0.09
    lines = [[(0, -0.55 + 1.6 * t, 1.0 - 0.4 * t * t) for t in np.linspace(0, 1, 7)],  # sagittal
             [(math.sin(a), -0.3, math.cos(a)) for a in np.radians(np.linspace(-80, 80, 9))],  # coronal
             [(0.95 * math.sin(a), 1.0, 0.5 * math.cos(a) + 0.1) for a in np.radians(np.linspace(-85, 85, 9))]]  # lambdoid
    for ln in lines:
        pts = [W(on(d)) for d in ln]
        jit = np.random.default_rng(len(pts)).normal(0, 0.04, (len(pts), 3))
        for p0, p1, j0, j1 in zip(pts[:-1], pts[1:], jit[:-1], jit[1:]):
            f.sub(Cone(p0 + j0, p1 + j1, r), k=0.03)


def spot_pass(f, seed, avoid=(), z_min=-1e9, depth=0.11, band=1.0):
    """Shallow recessed hyena spots: blobs where a cellular-ish noise exceeds a threshold, in the band
    |d| < band, fading out inside the `avoid` capsules (face, hands) and below z_min."""
    idx = np.nonzero(np.abs(f.d) < band)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    n1 = Noise3(1.15, seed, n=96)
    v = n1(P[:, 0], P[:, 1], P[:, 2])
    w = _smoothstep(0.28, 0.42, v)
    if avoid:
        from detailed.canine import capsule_weight
        w *= 1.0 - capsule_weight(P, avoid)
    w *= _smoothstep(z_min - 0.5, z_min + 0.5, P[:, 2])
    f.d[idx] = (f.d[idx] + depth * w).astype(np.float32)


def measure_height(m):
    """Crown of the head above the base top (ears and mane excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gnoll.py",
#  "items": [
#   {"id": "detail:gnoll", "name": "Gnoll", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/gnoll.jpg", "hp": 22, "armor_class": 15, "challenge": 0.5, "stat_block": "Gnoll (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["abyss", "desert", "forest", "grassland", "hills", "jungle", "mountain", "urban"],
#     "features": ["claws", "digitigrade", "fur", "loincloth", "mane", "open mouth", "spots", "tail"],
#     "gear": ["bone", "necklace", "rope", "skull"],
#     "pose": ["stalking"],
#     "race": ["gnoll"],
#     "role": ["raider"],
#     "weapons": ["spear"]}}
#  ]}
# ///
