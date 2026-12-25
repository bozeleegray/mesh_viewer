"""Orc Warrior (#60), Medium, 25 mm base: a scarred, heavily muscled orc in a wide stance, a greataxe held
diagonally across the body in both hands, the right hand low near the butt and the left high on the haft.

Head: a prognathous orc face. A heavy, bossed brow ridge with frown furrows over deep-set, hooded eyes,
high cheekbones, a broad flat nose with flared nostril wings, nasolabial creases, a massive underslung
jaw whose thick lower lip juts past the upper, and two lower tusks rising from it, splayed outward. Long
swept-back ears with a hollowed bowl, a rolled rim, two notches and iron rings in the left ear. A scar
across the right brow and cheek. Hair: a shaved scalp with a crest of stiffened hair from the hairline to
the crown (realism pass: rows of tapered locks rising off the scalp and sweeping back in curves, tallest
over the crown, replacing a toothed fin; second realism pass: about twice as many, finer locks, four or five
to a row, so the crest reads as stiffened hair rather than stacked beads), gathered at the back into a bound queue (second realism pass: a three-strand plait of continuous strands
instead of a string of beads) that hangs onto the upper
back.

Body: modelled muscle groups rather than balloons. Sloping trapezius from the neck to each shoulder,
sternocleidomastoids, three-headed deltoids, pectorals with a defined lower border and a sternal
furrow, serratus fingers on the ribs, obliques over the hips, a rectus abdominis cut by tendinous
grooves and the linea alba, an inguinal line; on the back the scapulae, erector spinae either side of a
spinal furrow and the lats. Arms: biceps, triceps, olecranon, brachioradialis and flexor mass tapering
to a flattened wrist, raised veins over the forearms and biceps; knuckled hands with three-segment
fingers wrapped round the haft, thumbs over the index fingers. Skin: low lumps (lowered in the second realism pass, so the skin no longer reads as clay) and fine pores; raised
scar welts with stitch marks across the chest, the right upper arm and the right thigh.

Armour and gear: a spiked pauldron of three overlapping lames on the left shoulder, riveted, held by a
riveted strap across the chest; hide bracers with cross laces; a broad belt with a skull buckle and two
small skulls on cords; a hide loincloth hanging front and back in vertical folds that widen toward a
ragged hem, with shorter side flaps; hide boots (heel, instep, rounded toe box, a stitched welt and a
sole) with crossed binding straps spiralling up the shin to a rolled cuff.

Greataxe: a forged bearded head. A lens-section blade (thick at the eye, thinning toward the edge) with
a hammered surface, a ground bevel along the crescent edge and nicks in it, a top horn and a long beard
sweeping back to the haft; a socket with a lip at each end, two langets riveted down the haft, a
rawhide lashing below them and a squared hammer poll at the back. A spirally wrapped leather grip where
the hands hold the haft and an iron ferrule at the butt. It stays inside the 25 mm base disk. Rocky base.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise2, Noise3, Sphere, frame, rot_matrix
from detailed.canine import FlatCone, _basis, _n, _tip
from detailed.biped import grad, lerp, limb_ops, rays_points, strap, tube
from detailed.bugbear import Drape, _perp, _seg_ell, grip_hand_ops
from detailed.parts import bezier_tube_ops, skull_ops

META = {"name": "Orc Warrior", "diam": 25.0, "size": "M", "height": 34.0, "color": (118, 132, 104)}
TAGS = {"category": "monster", "race": "orc", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["greataxe"], "gear": ["belt", "skulls", "pauldron"], "armor": "hide", "features": ["mohawk",
        "tusks", "scars", "loincloth", "boots", "muscular"], "pose": "wide stance"}
HEAD_TOP = None
CRANIUM = ((0, 0.2, 0.2), (2.0, 2.3, 2.25))


class ShellCap(Func):
    """Spherical shell of radius R and thickness t round centre S, limited to a cone of half-angle
    alpha (degrees) round axis A: one curved armour lame with flat rims."""

    def __init__(self, S, R, t, A, alpha):
        self.S, self.R, self.t = np.asarray(S, float), float(R), float(t)
        self.A = _n(A)
        self.ca, self.sa = math.cos(math.radians(alpha)), math.sin(math.radians(alpha))
        r = self.R + self.t
        super().__init__(self._d, self.S - r, self.S + r)

    def _d(self, X, Y, Z):
        qx, qy, qz = X - self.S[0], Y - self.S[1], Z - self.S[2]
        L = np.sqrt(qx * qx + qy * qy + qz * qz) + 1e-9
        cos_t = (qx * self.A[0] + qy * self.A[1] + qz * self.A[2]) / L
        shell = np.abs(L - self.R) - self.t / 2
        cap = L * (self.ca - cos_t) / self.sa
        k = 0.12
        h = np.clip(0.5 - 0.5 * (cap - shell) / k, 0.0, 1.0)
        return cap * (1 - h) + shell * h + k * h * (1 - h)


class SideDrape(Func):
    """A Drape hung on the figure's side: the drape's own X runs front to back and its Y outward
    (sx = +1: the left side, normal +X; sx = -1: the right side, normal -X)."""

    def __init__(self, sx, y0, *args, **kw):
        self.sx, self.y0 = float(sx), float(y0)
        self.dr = Drape(0.0, *args, **kw)
        lo, hi = np.asarray(self.dr.bbox()[0], float), np.asarray(self.dr.bbox()[1], float)
        xs = sorted((self.sx * lo[1], self.sx * hi[1]))
        ys = sorted((self.y0 - self.sx * lo[0], self.y0 - self.sx * hi[0]))
        super().__init__(self._d, (xs[0], ys[0], lo[2]), (xs[1], ys[1], hi[2]))

    def _d(self, X, Y, Z):
        return self.dr._d(self.sx * (self.y0 - Y), self.sx * X, Z)


# ------------------------------------------------------------------ greataxe blade
def _poly_sdf(px, py, V):
    """Signed distance from 2-D points (px, py) to the closed polygon V (n, 2): negative inside."""
    d2 = np.full(px.shape, np.inf)
    inside = np.zeros(px.shape, bool)
    n = len(V)
    for i in range(n):
        ax, ay = V[i]
        bx, by = V[(i + 1) % n]
        ex, ey = bx - ax, by - ay
        wx, wy = px - ax, py - ay
        t = np.clip((wx * ex + wy * ey) / (ex * ex + ey * ey), 0.0, 1.0)
        dx, dy = wx - ex * t, wy - ey * t
        d2 = np.minimum(d2, dx * dx + dy * dy)
        c1 = py >= ay
        c2 = py < by
        c3 = ex * wy > ey * wx
        flip = (c1 & c2 & c3) | (~c1 & ~c2 & ~c3)
        inside ^= flip
    d = np.sqrt(d2)
    return np.where(inside, -d, d)


class AxeBlade(Func):
    """Forged axe blade in the plane of the haft: outline V given in (a, b) = (along the haft from the
    eye centre T, out along the blade direction e); n is the face normal. Lens section: half thickness
    rises from te / 2 at the edge along a ground bevel (slope `bevel`) to the body thickness, which
    tapers from t_eye at b = 0 to t_body at b = b_body; a light hammered texture on the faces."""

    def __init__(self, T, d, e, n, V, t_eye, t_body, b_body, te, bevel, seed):
        self.T = np.asarray(T, float)
        self.M = np.stack([_n(d), _n(e), _n(n)])
        self.V = np.asarray(V, float)
        self.t_eye, self.t_body, self.b_body, self.te, self.bevel = t_eye, t_body, b_body, te, bevel
        self.hammer = Noise2(0.45, seed)
        lo2, hi2 = self.V.min(0) - 0.3, self.V.max(0) + 0.3
        corners = [self.T + self.M[0] * a + self.M[1] * b + self.M[2] * c
                   for a in (lo2[0], hi2[0]) for b in (lo2[1], hi2[1]) for c in (-t_eye, t_eye)]
        super().__init__(self._d, np.min(corners, 0), np.max(corners, 0))

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.T[0], Y - self.T[1], Z - self.T[2]
        M = self.M
        a = M[0, 0] * dx + M[0, 1] * dy + M[0, 2] * dz
        b = M[1, 0] * dx + M[1, 1] * dy + M[1, 2] * dz
        n = M[2, 0] * dx + M[2, 1] * dy + M[2, 2] * dz
        d2 = _poly_sdf(a, b, self.V)
        s = np.maximum(-d2, 0.0)
        body = self.t_eye + (self.t_body - self.t_eye) * np.clip(b / self.b_body, 0.0, 1.0)
        body = body + 0.05 * self.hammer(a, b)
        half = np.minimum(self.te / 2 + self.bevel * s, body / 2)
        dn = np.abs(n) - half
        return np.maximum(d2, dn * 0.85)


# ------------------------------------------------------------------ head
def ear_ops(b0, tip, n_hint, rings=0):
    """Long swept-back orc ear from b0 to tip, its bowl opening toward n_hint: a tapering blade, a
    hollowed bowl inside a rolled rim, two notches in the rim and `rings` iron rings through the rim."""
    rf = config.r_feature
    b0, tip = np.asarray(b0, float), np.asarray(tip, float)
    e = _n(tip - b0)
    L = float(np.linalg.norm(tip - b0))
    n = _perp(n_hint, e)
    sd = np.cross(n, e)
    t = config.fdm_pick(0.95, 1.2)
    M = np.stack([sd, n, e], 1)
    ops = [("add", FlatCone(b0, tip, 0.85, rf(0.16), t, side=sd, rr=0.35 * t), 0.25),
           ("add", Ellipsoid(b0 + e * 0.1 * L - n * 0.1, (0.85, 0.6, 0.8), M), 0.35)]  # thick root
    ops.append(("sub", Ellipsoid(b0 + e * 0.42 * L + n * (t * 0.5 + 0.22), (0.42, 0.45, 0.33 * L), M), 0.12))  # bowl
    ops.append(("add", Sphere(b0 + e * 0.1 * L + n * t * 0.35 + sd * 0.35, 0.3), 0.08))  # tragus
    for u, w in ((0.48, 0.22), (0.66, 0.18)):  # notches bitten out of the upper rim
        ops.append(("sub", Sphere(b0 + e * u * L + sd * (0.85 * (1 - u) + 0.1), w), 0.04))
    det = []
    for j in range(rings):
        p = b0 + e * (0.3 + 0.13 * j) * L - sd * (0.85 * (0.7 - 0.13 * j) - 0.05)
        ra = 0.42
        pts = [p + ra * (math.cos(q) * -sd + math.sin(q) * n) - sd * 0.15 for q in np.radians(np.arange(0, 361, 30))]
        det.append(("ring", pts, rf(0.25)))
    return ops, det


def head_ops(c, R):
    """Orc head (local -Y forward). Returns (body ops, detail ops, ear ops, ring polylines, hair ops)."""
    C = np.asarray(c, float)
    P = lambda q: C + R @ np.asarray(q, float)
    E = lambda q, rad: Ellipsoid(P(q), rad, R)
    rf = config.r_feature
    body = [("add", E(*CRANIUM), 0.0),
            ("add", E((0, -1.85, 0.62), (1.8, 0.62, 0.5)), 0.4),  # heavy brow ridge
            ("add", E((0, -1.25, -1.4), (1.75, 1.45, 1.1)), 0.5),  # massive jaw
            ("add", E((0, -2.25, -1.9), (1.05, 0.7, 0.62)), 0.4),  # underslung chin
            ("add", Cone(P((0, -2.0, 0.35)), P((0, -2.55, -0.35)), 0.42, 0.62), 0.25),  # nose bridge
            ("add", E((0, -2.45, -0.45), (0.78, 0.45, 0.42)), 0.25),  # broad flat nose
            ("add", E((0, -2.2, -0.9), (1.05, 0.42, 0.3)), 0.2),  # upper lip, behind the lower
            ("add", E((0, -2.6, -1.3), (1.22, 0.45, 0.33)), 0.22)]  # thick jutting lower lip
    for sx in (-1, 1):
        body.append(("add", E((sx * 1.2, -1.5, -0.35), (0.72, 0.68, 0.5)), 0.3))  # cheekbones
        body.append(("add", E((sx * 0.85, -2.05, 0.75), (0.68, 0.5, 0.42)), 0.25))  # brow bosses
        body.append(("add", E((sx * 1.45, -0.6, -1.75), (0.7, 1.0, 0.9)), 0.4))  # masseters
    det = []
    for sx in (-1, 1):
        det.append(("sub", Sphere(P((sx * 0.72, -2.15, 0.12)), 0.42), 0.12))  # deep eye sockets
        det.append(("add", Sphere(P((sx * 0.72, -1.98, 0.1)), 0.27), 0.04))  # eyes
        det.append(("add", Ellipsoid(P((sx * 0.72, -2.08, 0.33)), (0.42, 0.22, config.fdm_pick(0.18, 0.26)), R), 0.08))  # hooded lids
        if not config.FDM:
            det.append(("add", Ellipsoid(P((sx * 0.72, -2.04, -0.14)), (0.36, 0.2, 0.16), R), 0.06))  # lower lids
        det.append(("add", E((sx * 0.55, -2.62, -0.58), (0.34, 0.3, 0.3)), 0.1))  # flared nostril wings
        det.append(("sub", E((sx * 0.33, -2.85, -0.68), (0.18, 0.14, 0.12)), 0.05))  # nostrils
        det.append(("sub", Cone(P((sx * 0.72, -2.55, -0.5)), P((sx * 1.15, -2.3, -1.25)), 0.09), 0.05))  # nasolabial creases
        det.append(("sub", Cone(P((sx * 0.25, -2.42, 1.05)), P((sx * 0.15, -2.48, 0.55)), 0.08), 0.04))  # frown furrows
        det.append(("sub", Cone(P((sx * 1.2, -1.95, 0.1)), P((sx * 1.45, -1.75, -0.05)), 0.06), 0.03))  # crow's feet
        # lower tusks: rooted in the jaw behind the lip, rising past the upper lip and splaying out
        det += bezier_tube_ops(P((sx * 0.72, -2.45, -1.45)), P((sx * 0.95, -2.85, -0.95)), P((sx * 1.18, -2.65, -0.2)),
                               rf(0.4), _tip(0.13), n=8, k=0.07)
    det.append(("sub", Cone(P((-0.95, -2.52, -1.08)), P((0.95, -2.52, -1.08)), 0.09), 0.05))  # mouth line
    det.append(("sub", Cone(P((-0.4, -2.88, -1.85)), P((0.4, -2.88, -1.85)), 0.08), 0.05))  # crease under the lip
    det.append(("sub", Cone(P((-1.2, -2.0, 1.05)), P((-0.55, -2.2, -0.85)), 0.11), 0.05))  # scar over the right eye
    ears, rings = [], []
    for sx in (-1, 1):
        eo, er = ear_ops(P((sx * 1.9, 0.0, 0.15)), P((sx * 3.55, 1.25, 0.95)), R @ np.array([sx * 0.4, -1.0, 0.25]),
                         rings=2 if sx > 0 else 0)
        ears += eo
        rings += er
    # ---- hair: a crest of swept-back locks from the hairline to the crown, and a bound queue
    hair = []
    cc, cr = np.array(CRANIUM[0], float), np.array(CRANIUM[1], float)
    on = lambda a, x=0.0, lift=0.0: P(cc + np.array([x, (cr[1] + lift) * math.sin(a), (cr[2] + lift) * math.cos(a)]))
    hair.append(("add", Func(lambda X, Y, Z: _crest_band(X, Y, Z, C, R), C - 3.0, C + 3.0), 0.15))  # hair mass on the scalp
    hair += crest_lock_ops(C, R)  # crest of swept-back locks
    return body, det, ears, rings, hair


def crest_lock_ops(C, R, seed=7):
    """Crest of hair along the scalp's midline, forehead to crown (realism pass): rows of tapered locks
    rooted in the hair band, each rising off the scalp and sweeping back in a curve, two or three to a
    row with slightly different lengths and a little splay, tallest over the crown, so the crest reads
    as stiffened hair instead of a toothed fin."""
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    cc, cr = np.array(CRANIUM[0], float), np.array(CRANIUM[1], float)
    P = lambda q: np.asarray(C, float) + R @ np.asarray(q, float)
    ops = []
    angs = np.radians(np.linspace(-40, 96, 17))
    for i, a in enumerate(angs):
        u = i / (len(angs) - 1)
        root = cc + np.array([0.0, cr[1] * math.sin(a), cr[2] * math.cos(a)])
        nrm = _n(np.array([0.0, math.sin(a) / cr[1], math.cos(a) / cr[2]]))
        tan = np.array([0.0, math.cos(a), -math.sin(a)])  # toward the back of the head
        L = (1.0 + 1.25 * math.sin(math.pi * min(1.0, u * 1.15)) ** 0.7) * rng.uniform(0.9, 1.08)
        xs = (-0.36, -0.12, 0.12, 0.36) if i % 2 == 0 else (-0.45, -0.22, 0.0, 0.22, 0.45)
        for x in xs:
            Lk = L * rng.uniform(0.82, 1.0) * (1.0 - 0.25 * abs(x))
            sp = np.array([x * 0.35, 0.0, 0.0])  # splay
            x = x + rng.uniform(-0.05, 0.05)
            p0 = root + np.array([x, 0, 0]) - nrm * 0.25
            p1 = root + np.array([x, 0, 0]) + nrm * Lk * 0.6 + tan * Lk * 0.12 + sp * 0.5
            p2 = root + np.array([x, 0, 0]) + nrm * Lk * 0.75 + tan * Lk * (0.85 + 0.25 * u) + sp
            ops += bezier_tube_ops(P(p0), P(p1), P(p2), config.fdm_pick(0.3, 0.42), rf(0.2), n=7, k=0.1)
    return ops


def plait_ops(pts, r, pitch=1.5):
    """Three-strand plait along a polyline (second realism pass): three continuous helical strands of
    radius ~0.45 r, 120 degrees apart, each drawn as a chain of short capsules so the queue reads as
    plaited hair rather than a string of beads (biped.rope_ops is made of spheres). `pitch` is the
    length of one full turn in units of r * 2."""
    P = np.asarray(pts, float)
    seg = np.linalg.norm(np.diff(P, axis=0), axis=1)
    L = np.r_[0.0, np.cumsum(seg)]
    n = max(8, int(L[-1] / (r * 0.3)))
    rs = config.fdm_pick(0.48, 0.58) * r
    paths = [[], [], []]
    for i in range(n + 1):
        t = L[-1] * i / n
        j = min(int(np.searchsorted(L, t, side="right")) - 1, len(P) - 2)
        q = P[j] + (P[j + 1] - P[j]) * ((t - L[j]) / max(seg[j], 1e-9))
        u, v, _w = frame(P[j + 1] - P[j], up=(1, 0, 0))
        a = 2 * math.pi * t / (pitch * 2 * r)
        taper = 1.0 - 0.25 * (t / L[-1])
        for k, path in enumerate(paths):
            ak = a + k * 2 * math.pi / 3
            rad = 0.55 * r * taper * (1.0 + 0.18 * math.cos(2 * ak))  # strands cross over and under
            path.append(q + rad * (math.cos(ak) * u + math.sin(ak) * v))
    ops = []
    for path in paths:
        for a_, b_ in zip(path[:-1], path[1:]):
            ops.append(("add", Cone(a_, b_, rs), 0.03))
    return ops


def _crest_band(X, Y, Z, C, R):
    """Strip of hair 1.1 mm wide standing 0.35 mm proud along the scalp's midline, forehead to crown."""
    dx, dy, dz = X - C[0], Y - C[1], Z - C[2]
    lx = R[0, 0] * dx + R[1, 0] * dy + R[2, 0] * dz
    ly = R[0, 1] * dx + R[1, 1] * dy + R[2, 1] * dz
    lz = R[0, 2] * dx + R[1, 2] * dy + R[2, 2] * dz
    cc, cr = CRANIUM
    qy, qz = (ly - cc[1]) / (cr[1] + 0.35), (lz - cc[2]) / (cr[2] + 0.35)
    qx = (lx - cc[0]) / (cr[0] + 0.35)
    shell = (np.sqrt(qx * qx + qy * qy + qz * qz) - 1.0) * 2.2
    ang = np.arctan2(ly - cc[1], lz - cc[2])
    along = np.maximum(np.radians(-48) - ang, ang - np.radians(105)) * 2.3
    return np.maximum(np.maximum(shell, np.abs(lx) - 0.55), along)


# ------------------------------------------------------------------ body
def arm_ops(J):
    """Heavy orc arm through shoulder, elbow and wrist: three-headed deltoid, biceps, triceps,
    olecranon, brachioradialis and flexors tapering to a flattened wrist."""
    S, E, W = (np.asarray(j, float) for j in J)
    ua, fa = E - S, W - E
    fl_u = _perp(fa, ua)  # flexion side of the upper arm
    fl_f = _perp(-ua, fa)
    out_f = _n(np.cross(fa, fl_f))
    fwd = np.array([0, -1.0, 0])
    return [("add", Cone(S, E, 1.6, 1.25), 0.6),
            ("add", Sphere(E, 1.25), 0.4),
            ("add", Cone(E, W, 1.4, 0.85), 0.5),
            ("add", _seg_ell(S, E, 0.16, (1.7, 1.7, 2.2)), 0.7),  # deltoid, middle head
            ("add", _seg_ell(S, E, 0.18, (1.2, 1.1, 1.9), fwd * 0.9), 0.45),  # deltoid, front head
            ("add", _seg_ell(S, E, 0.18, (1.2, 1.1, 1.9), -fwd * 0.9), 0.45),  # deltoid, rear head
            ("add", _seg_ell(S, E, 0.58, (1.3, 1.35, 1.9), fl_u * 0.7), 0.45),  # biceps
            ("add", _seg_ell(S, E, 0.45, (1.35, 1.35, 2.4), -fl_u * 0.6), 0.5),  # triceps
            ("add", Sphere(E - fl_u * 0.95, 0.7), 0.35),  # olecranon
            ("add", _seg_ell(E, W, 0.22, (1.35, 1.25, 1.7), out_f * 0.55 + fl_f * 0.35), 0.45),  # brachioradialis
            ("add", _seg_ell(E, W, 0.3, (1.3, 1.2, 1.9), -out_f * 0.4 + fl_f * 0.15), 0.45),  # flexors
            ("add", _seg_ell(E, W, 0.4, (1.2, 1.1, 2.0), -fl_f * 0.35), 0.45),  # extensors
            ("add", _seg_ell(E, W, 0.92, (1.0, 0.75, 0.85), up=fl_f), 0.3)]  # flattened wrist


def boot_ops(ankle, fwd, s=1.0, ground=None):
    """Hide boot: raised heel, instep, a rounded toe box with the big toe pushing through, a stitched welt
    and a sole; the shaft rises to mid-shin. Returns (ops, det, info)."""
    a = np.asarray(ankle, float)
    fw = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.cross(fw, (0, 0, 1))
    g = ground
    M = _basis((0, 0, 1), fw)
    at = lambda p, z: np.array([p[0], p[1], g + z * s])
    ops = [("add", Ellipsoid(at(a - fw * 0.35 * s, 1.0), np.array([1.05, 1.1, 1.0]) * s, M), 0.45),  # heel
           ("add", Cone(a + np.array([0, 0, -0.3 * s]), at(a + fw * 1.9 * s, 0.9), 1.15 * s, 0.95 * s), 0.45),  # instep
           ("add", Ellipsoid(at(a + fw * 1.7 * s, 0.68), np.array([1.2, 1.7, 0.72]) * s, M), 0.4),  # sole of the foot
           ("add", Ellipsoid(at(a + fw * 2.75 * s, 0.6), np.array([1.1, 0.85, 0.6]) * s, M), 0.35),  # toe box
           ("add", Cone(a - np.array([0, 0, 0.4 * s]), a + np.array([0, 0, 3.2 * s]), 1.18 * s, 1.25 * s), 0.35)]  # shaft
    det = [("add", Ellipsoid(at(a + fw * 2.95 * s + sd * 0.45 * s, 0.68), np.array([0.5, 0.55, 0.45]) * s, M), 0.12)]  # big toe
    sole_c = at(a + fw * 1.25 * s, 0.17)
    det.append(("add", Box(sole_c, np.array([1.12, 2.45, 0.17]) * s, 0.12 * s, M), 0.08))  # sole
    info = {"welt": [at(a + fw * (1.25 + 2.3 * math.sin(q)) * s + sd * 1.08 * math.cos(q) * s, 0.42) for q in np.radians(np.arange(0, 360, 20))],
            "ankle": a, "fw": fw}
    return ops, det, info


def scar(f, rays, r=0.13, stitches=True):
    """Healed scar along surface points hit by rays: a raised welt split by a groove, crossed by stitch
    marks."""
    pts = []
    for p, nn in rays_points(f, rays, t_max=6.0):  # drop hits that jump to another surface
        if not pts or np.linalg.norm(p - pts[-1][0]) < 2.2:
            pts.append((p, nn))
    if len(pts) < 2:
        return
    P_ = [p for p, _ in pts]
    rw = config.fdm_pick(0.4, 0.6)
    tube(f, [p - nn * (rw - 0.16) for p, nn in pts], rw, k=0.12)  # low raised welt
    if not config.FDM:
        tube(f, [p + nn * 0.1 for p, nn in pts], r, k=0.05, op="sub")  # the healed cut
    if stitches and not config.FDM:
        for (p, nn), (q, _m) in zip(pts[:-1], pts[1:]):
            m = (p + q) / 2 + nn * 0.1
            x = _n(np.cross(nn, q - p)) * 0.32
            f.sub(Cone(m - x, m + x, 0.06), k=0.02)


def vein(f, o, d, length, wig, seed, r=0.13):
    """Raised vein laid on the surface: points along o + t * length * d (from inside, rays outward along
    directions turned by a slow wiggle) snapped to the surface."""
    rng = np.random.default_rng(seed)
    d = _n(d)
    u, v, w = frame(d)
    rays = []
    ph = rng.uniform(0, 6.28)
    for t in np.linspace(0, 1, 7):
        ang = wig[0] + wig[1] * math.sin(ph + t * 4.0)
        rays.append((np.asarray(o, float) + d * length * t, math.cos(ang) * u + math.sin(ang) * v))
    pts = [p for p, nn in rays_points(f, rays, off=-0.04, t_max=4.0)]
    if len(pts) >= 3:
        tube(f, pts, [config.r_feature(r)] * len(pts), k=0.08)


# ------------------------------------------------------------------ greataxe
def greataxe(f, B, T, seed):
    """Haft from butt B to the eye centre T; bearded blade toward the figure's left, in the plane of the
    haft and +x; squared poll behind."""
    B, T = np.asarray(B, float), np.asarray(T, float)
    d = _n(T - B)
    e = _n(np.array([1.0, 0, 0]) - d * d[0])
    nrm = np.cross(d, e)
    rh = config.r_haft(0.55)
    rf = config.r_feature
    L = float(np.linalg.norm(T - B))
    tube(f, [B, T + d * 1.45], [rh * 1.06, rh], k=0.05)  # haft
    f.add(Cone(T + d * 1.4, T + d * 1.6, rh * 0.95, rh * 0.8), k=0.06)  # haft end, proud of the eye
    f.add(Cone(B - d * 0.15, B + d * 0.9, rh + 0.2, rh + 0.16), k=0.05)  # iron ferrule
    f.add(Sphere(B - d * 0.25, rh + 0.12), k=0.1)
    for t in (0.25, 0.75):
        f.add(Cone(B + d * (0.9 * t - 0.06), B + d * (0.9 * t + 0.06), rh + 0.26), k=0.03)
    u_, v_, _w = frame(d)
    for t0, t1 in ((0.08, 0.33), (0.47, 0.7)):  # spiral leather grip wraps
        n_turn = (t1 - t0) * L / 0.42
        ts = np.linspace(t0, t1, int(n_turn * 10) + 2)
        pts = [B + (T - B) * t + (rh + 0.02) * (math.cos(2 * math.pi * n_turn * (t - t0) / (t1 - t0)) * u_ +
                                                 math.sin(2 * math.pi * n_turn * (t - t0) / (t1 - t0)) * v_) for t in ts]
        tube(f, pts, rf(0.17), k=0.04)
        for t in (t0, t1):  # binding at each end
            p = B + (T - B) * t
            f.add(Cone(p - d * 0.12, p + d * 0.12, rh + 0.2), k=0.04)
    # socket, lips and langets
    Mh = np.stack([e, nrm, d], 1)
    f.add(Box(T - d * 0.15, (0.95, 0.78, 1.35), 0.35, Mh), k=0.12)  # eye: an oval socket drawn out along the haft
    for a in (-1.45, 1.15):
        f.add(Box(T + d * a, (1.02, 0.85, config.fdm_pick(0.3, 0.5)), 0.12, Mh), k=0.06)  # forged lips
    for s in (-1, 1):
        a0, a1 = T - d * 1.5 + nrm * s * rh * 0.9, T - d * 4.2 + nrm * s * rh * 0.9
        f.add(Box((a0 + a1) / 2, (0.38, config.fdm_pick(0.32, 0.55), 1.35), 0.12, np.stack([e, nrm * s, d], 1)), k=0.06)
        for t in (0.35, 0.85):
            f.add(Sphere(lerp(a0, a1, t) + nrm * s * 0.25, rf(0.2)), k=0.03)
    n_l = 5  # rawhide lashing below the langets, wound on a slant
    pts = [T - d * (4.3 + 1.5 * t) + (rh + 0.04) * (math.cos(2 * math.pi * n_l * t) * u_ + math.sin(2 * math.pi * n_l * t) * v_)
           for t in np.linspace(0, 1, n_l * 10 + 1)]
    tube(f, pts, rf(0.19), k=0.04)
    # squared hammer poll behind the eye
    f.add(Box(T - e * 1.2, (0.5, 0.62, 0.62), 0.16, Mh), k=0.15)  # squared hammer poll
    f.add(Box(T - e * 1.62, (config.fdm_pick(0.3, 0.5), 0.68, 0.68), 0.1, Mh), k=0.05)  # its mushroomed striking face
    # bearded blade
    V = [(1.25, 0.6), (1.45, 1.6), (1.95, 2.7), (2.75, 3.85), (3.55, 4.75), (3.3, 5.15), (2.3, 5.45), (0.9, 5.65), (-0.7, 5.65), (-2.1, 5.45), (-3.4, 5.0), (-4.4, 4.3), (-4.95, 3.55), (-4.43, 3.06), (-3.73, 2.72), (-3.16, 2.2), (-2.74, 1.54), (-2.53, 0.79), (-2.4, 0.6)]  # top horn, crescent edge, hooked beard and the hollow throat back to the haft
    te = config.fdm_pick(0.62, 1.02)
    f.add(AxeBlade(T, d, e, nrm, V, config.fdm_pick(1.6, 1.75), config.fdm_pick(1.05, 1.25), 3.2, te, 0.22, seed), k=0.18)
    for a, b, r in ((2.0, 5.4, 0.24), (-0.4, 5.66, 0.3), (-2.4, 5.36, 0.2), (-4.0, 4.6, 0.22)):  # nicks in the edge
        f.sub(Sphere(T + d * a + e * (b + 0.12), r), k=0.04)
    if not config.FDM:  # forge scale: a few shallow pits on both faces
        rng = np.random.default_rng(seed)
        for _ in range(10):
            a, b = rng.uniform(-2.5, 1.8), rng.uniform(1.6, 4.2)
            s = rng.choice((-1, 1))
            f.sub(Sphere(T + d * a + e * b + nrm * s * 0.78, 0.22), k=0.05)


# ------------------------------------------------------------------ model
def build(seed=60):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.112, 0.118))
    # the torso is lifted 1.8 mm over a straight-legged layout: the shift ramps from the ankles to the hips
    Z = lambda z: H + z + 1.8 * min(1.0, max(0.0, (z - 2.4) / 12.6))
    g = H + 0.05
    ops, det = [], []
    lean = rot_matrix(8, 0, 0)
    # ---- torso
    ops += [("add", Ellipsoid((0, -0.1, Z(18.0)), (3.2, 2.3, 2.7)), 0.0),  # abdomen
            ("add", Ellipsoid((0, -0.35, Z(22.4)), (4.1, 2.7, 3.0), lean), 1.4),  # rib cage
            ("add", Ellipsoid((0, 0.4, Z(15.2)), (3.4, 2.3, 2.2)), 1.2),  # pelvis
            ("add", Cone((0, 0.0, Z(25.0)), (0, -1.3, H + 29.6), 1.85, 1.55), 0.8)]  # thick neck
    for sx in (-1, 1):
        ops += [("add", Cone((sx * 0.9, 0.6, Z(27.2)), (sx * 4.4, 0.0, Z(25.3)), 1.45, 0.9), 0.9),  # trapezius slope
                ("add", Ellipsoid((sx * 1.7, 1.7, Z(23.8)), (1.9, 0.9, 2.6), rot_matrix(0, sx * 14, 0)), 0.8),  # upper back
                ("add", Ellipsoid((sx * 2.05, -2.35, Z(23.0)), (2.2, 1.0, 1.55), rot_matrix(8, -sx * 8, 0)), 0.55),  # pectorals
                ("add", Ellipsoid((sx * 3.3, 0.6, Z(20.8)), (1.2, 2.0, 3.0), rot_matrix(0, -sx * 12, 0)), 0.8),  # lats
                ("add", Ellipsoid((sx * 2.75, -0.7, Z(16.9)), (1.15, 1.7, 1.6)), 0.7)]  # obliques
        ops.append(("add", Cone((sx * 0.9, -1.3, H + 29.8), (sx * 0.45, -1.95, Z(25.5)), 0.45, 0.4), 0.3))  # sternocleidomastoids
        for z in (20.2, 21.2, 22.2):  # serratus fingers on the ribs
            det.append(("add", Ellipsoid((sx * 3.55, -1.25, Z(z - 0.4 * (sx > 0))), (0.35, 0.55, 0.36), rot_matrix(0, 0, -sx * 35) @ rot_matrix(25, 0, 0)), 0.2))
        det.append(("add", Ellipsoid((sx * 0.72, -2.18, Z(17.4)), (0.68, 0.38, 2.4)), 0.35))  # rectus abdominis
        det.append(("add", Ellipsoid((sx * 2.1, 1.0, Z(24.6)), (1.25, 0.45, 1.25), rot_matrix(0, sx * 18, 0)), 0.35))  # scapulae
        det.append(("add", Ellipsoid((sx * 0.75, 1.75, Z(19.0)), (0.6, 0.55, 3.4)), 0.4))  # erector spinae
        det.append(("sub", Cone((sx * 0.4, -3.15, Z(21.6)), (sx * 3.6, -2.3, Z(21.4)), 0.16), 0.12))  # lower border of the pecs
        det.append(("sub", Cone((sx * 3.2, -1.5, Z(16.5)), (sx * 0.9, -2.8, Z(13.7)), 0.15), 0.12))  # inguinal line
    for z in (16.55, 18.0, 19.45):  # tendinous intersections of the abs
        det.append(("sub", Cone((-1.35, -2.85, Z(z + 0.12)), (1.35, -2.85, Z(z - 0.12)), 0.13), 0.1))
    det.append(("sub", Cone((0, -2.85, Z(15.2)), (0, -2.9, Z(20.5)), 0.13), 0.1))  # linea alba
    det.append(("sub", Cone((0, -3.2, Z(21.0)), (0, -2.9, Z(24.4)), 0.17), 0.12))  # sternal furrow
    det.append(("sub", Cone((0, 2.6, Z(16.4)), (0, 2.75, Z(25.4)), 0.2), 0.14))  # spinal furrow
    head_c = np.array([0.0, -2.0, H + 31.55])
    head_R = rot_matrix(4, 0, 0)
    hb, hd, ears, rings, hair = head_ops(head_c, head_R)
    ops += hb
    det += hd
    # ---- legs, wide stance, left foot forward
    legs = {1: [(2.2, 0.3, Z(15.0)), (4.6, -1.3, Z(8.2)), (6.0, -1.2, Z(2.4))],
            -1: [(-2.2, 0.4, Z(15.0)), (-4.7, 0.2, Z(8.2)), (-6.1, 1.1, Z(2.4))]}
    boots = []
    for sx, J in legs.items():
        J = [np.array(j) for j in J]
        legs[sx] = J
        ops += limb_ops(J, [2.05, 1.45, 1.0], k=0.7)
        th_b = _basis(J[1] - J[0], (0, -1, 0))
        ops.append(("add", Ellipsoid(lerp(J[0], J[1], 0.5) + np.array([0, -0.55, 0]), (1.6, 1.4, 2.8), th_b), 0.7))  # quadriceps
        ops.append(("add", Ellipsoid(lerp(J[0], J[1], 0.68) + np.array([sx * 0.55, -0.6, 0]), (0.95, 0.9, 1.4), th_b), 0.45))  # vastus medialis
        ops.append(("add", Ellipsoid(lerp(J[0], J[1], 0.45) + np.array([0, 0.5, 0]), (1.6, 1.4, 2.6), th_b), 0.7))  # hamstrings
        ops.append(("add", Ellipsoid(J[1] + np.array([0, -0.85, -0.25]), (0.65, 0.45, 0.6)), 0.3))  # kneecap
        ops.append(("add", Ellipsoid(lerp(J[1], J[2], 0.3) + np.array([0, 0.55, 0]), (1.3, 1.3, 1.9),
                                     _basis(J[2] - J[1], (0, -1, 0))), 0.55))  # calf
        bo, bd, bi = boot_ops(J[2], (0.15 * sx, -1.0, 0), s=1.2, ground=g)
        ops += bo
        det += bd
        boots.append(bi)
    # ---- arms and hands on the greataxe
    B = np.array([-5.2, -5.5, Z(12.0)])
    T = np.array([5.0, -4.6, Z(35.0)])
    rh = config.r_haft(0.55)
    d = _n(T - B)
    hands = {-1: (lerp(B, T, 0.205), np.array([-6.4, -1.6, Z(18.6)]), (-0.35, -1.0, -0.1)),
             1: (lerp(B, T, 0.585), np.array([4.8, -4.4, Z(20.4)]), (0.3, -1.0, 0.25))}
    arms, grips = {}, []
    for sx, (hc, elbow, out) in hands.items():
        o = _n(np.asarray(out, float) - d * (np.asarray(out, float) @ d))
        wrist = hc + o * (rh + 0.85) + _n(elbow - hc) * 1.15
        sh = np.array([sx * 4.85, -0.3, Z(24.2)])
        J = [sh, elbow, wrist]
        arms[sx] = J
        ops += arm_ops(J)
        grips.append((hc, o, elbow))
    # ---- field
    los, his = zip(*[p.bbox() for op, p, _k in ops if op == "add"])
    lo, hi = np.min(los, 0) - 2.0, np.max(his, 0) + 2.0
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    hi[2] = max(hi[2], Z(38.5))
    f = Field(lo, hi, h)
    for op, p, k in ops:
        p.pad = max(p.pad, 6.0)
        f.apply(p, op, k)
    for op, p, k in det:
        f.apply(p, op, k)
    # skin: low lumps and fine pores
    idx = np.nonzero(np.abs(f.d) < 0.6)
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    nA, nB = Noise3(1.4, seed), Noise3(0.32, seed + 1)
    pores = np.abs(nB(Pk[:, 0], Pk[:, 1], Pk[:, 2]))
    f.d[idx] = (f.d[idx] + 0.03 * nA(Pk[:, 0], Pk[:, 1], Pk[:, 2]) + 0.035 * np.clip(0.25 - pores, 0, None) / 0.25).astype(np.float32)
    for op, p, k in ears + hair:
        f.apply(p, op, k)
    for _tag, pts, r in rings:  # iron rings through the left ear
        tube(f, pts, r, k=0.03)
    # ---- queue of hair bound at the nape, hanging onto the upper back
    q0 = head_c + head_R @ np.array([0, 2.35, 0.6])
    qpath = [q0, q0 + np.array([0, 0.55, -0.9]), q0 + np.array([0, 0.75, -2.1]), q0 + np.array([0.15, 0.6, -3.4])]
    for op, p, k in plait_ops(qpath, 0.42):  # three-strand plait of continuous tubes (were beads)
        f.apply(p, op, k)
    f.add(Cone(qpath[0], qpath[-1], 0.38, config.r_feature(0.3)), k=0.1)  # core of the braid
    for t, r in ((0.35, 0.62), (0.95, 0.55)):  # leather bindings
        p = lerp(qpath[0], qpath[1], t)
        ax = _n(qpath[1] - qpath[0])
        f.add(Cone(p - ax * 0.15, p + ax * 0.15, r), k=0.04)
    f.add(Cone(qpath[-1], qpath[-1] + np.array([0.05, -0.15, -0.7]), 0.33, _tip(0.18)), k=0.08)  # tuft at the end
    # ---- veins on the forearms and biceps
    for sx, (S, E_, W) in arms.items():
        vein(f, lerp(E_, W, 0.1), W - E_, 0.8 * float(np.linalg.norm(W - E_)), (math.radians(-110 if sx < 0 else 70), 0.35), seed + 3 + sx)
        vein(f, lerp(E_, W, 0.05), W - E_, 0.7 * float(np.linalg.norm(W - E_)), (math.radians(-160 if sx < 0 else 20), 0.3), seed + 5 + sx)
        vein(f, lerp(S, E_, 0.35), E_ - S, 0.5 * float(np.linalg.norm(E_ - S)), (math.radians(90), 0.25), seed + 7 + sx, r=0.12)
    # ---- scars: across the chest, the right upper arm and the right thigh
    scar(f, [((0, -0.5, Z(22.4)), _n(v)) for v in ((-0.7, -1, 0.45), (-0.45, -1, 0.25), (-0.2, -1, 0.08), (0.05, -1, -0.07), (0.3, -1, -0.22), (0.5, -1, -0.38))])
    scar(f, [((0, -0.5, Z(21.0)), _n(v)) for v in ((0.45, -1, 0.3), (0.62, -1, 0.15), (0.8, -1, 0.0))], r=0.11)
    for sx, J in ((-1, arms[-1]), (-1, legs[-1])):
        ts = (0.35, 0.45, 0.55, 0.65) if J is arms[-1] else (0.58, 0.67, 0.76, 0.85)
        scar(f, [(lerp(J[0], J[1], t), _n((sx, -1.0, 0.7 - 1.2 * (t - ts[0]) / 0.3))) for t in ts])
    # ---- hide bracers with laces
    for sx, J in arms.items():
        el, wr = J[1], J[2]
        ax = _n(wr - el)
        for t in (0.5, 0.85):
            c0 = lerp(el, wr, t)
            u = _n(np.cross(ax, (0, 0, 1)))
            v = np.cross(ax, u)
            ring = rays_points(f, [(c0, math.cos(a) * u + math.sin(a) * v) for a in np.radians(np.arange(0, 360, 30))], off=0.0, t_max=3.5)
            strap(f, ring, 0.85 if t < 0.6 else 0.7, 0.35, closed=True)
        rays = [(lerp(el, wr, t), _n(np.cross(ax, (0, 0, 1)) * -sx + np.array([0, -0.3, 0.6]))) for t in np.linspace(0.55, 0.82, 4)]
        for q, nq in rays_points(f, rays, off=0.15, t_max=3.5):
            f.add(Cone(q - np.cross(ax, nq) * 0.45, q + np.cross(ax, nq) * 0.45, config.r_feature(0.2)), k=0.04)  # cross laces
    # ---- boots: welt stitching, crossed binding straps spiralling up the shin, rolled cuff
    for bi in boots:
        a, fw = bi["ankle"], bi["fw"]
        if not config.FDM:
            for p in bi["welt"]:
                f.sub(Sphere(p, 0.1), k=0.02)
        for s in (-1, 1):
            rays = []
            for t in np.linspace(0, 1, 13):
                ang = math.radians(s * 540 * t + (0 if s > 0 else 180))
                rays.append((a + np.array([0, 0, 0.1 + 3.0 * t]), (math.cos(ang), math.sin(ang), 0.0)))
            strap(f, rays_points(f, rays, off=0.0, t_max=3.5), 0.5, 0.3)
        ring = rays_points(f, [(a + np.array([0, 0, 3.55]), (math.cos(q), math.sin(q), 0.0)) for q in np.radians(np.arange(0, 360, 30))], t_max=3.5)
        rc = config.fdm_pick(0.42, 0.6)
        tube(f, [p + nn * (0.4 - rc) for p, nn in ring] + [ring[0][0] + ring[0][1] * (0.4 - rc)], rc, k=0.12)  # rolled cuff
    # ---- belt, loincloth and skulls
    th = config.fdm_pick(0.95, 1.15)
    f.add(Drape(0.0, 2.0, 2.45, -2.95, -3.75, Z(16.6), Z(8.8), th, seed + 40, lam=2.4, fold=0.38, phase=0.4), k=0.12)  # front
    f.add(Drape(0.0, 2.3, 2.7, 3.1, 3.85, Z(16.6), Z(9.4), th, seed + 41, lam=2.7, fold=0.4, phase=1.7), k=0.12)  # back
    for sx in (-1, 1):  # shorter side flaps over the hips
        f.add(SideDrape(sx, 0.0, 1.5, 1.9, 2.95, 4.2, Z(16.3), Z(11.8), th, seed + 42 + sx, lam=2.2, fold=0.3, phase=0.9 * sx), k=0.12)
    belt = rays_points(f, [((0, 0.3, Z(16.4)), (math.cos(a), math.sin(a), -0.05)) for a in np.radians(np.arange(0, 360, 15))], off=0.1, t_max=7.0)
    strap(f, belt, 1.35, 0.5, closed=True, rivets=0)
    trophies = []
    trophies += skull_ops((0.0, -3.75, Z(16.2)), yaw=0, pitch=-5, scale=0.5, jaw=False)  # skull buckle
    trophies += skull_ops((4.25, -2.3, Z(13.4)), yaw=-35, pitch=-10, scale=0.42, jaw=True)
    trophies += skull_ops((-4.15, 2.4, Z(13.4)), yaw=180 + 30, pitch=-10, scale=0.42, jaw=True)
    for a, b in (((3.75, -2.4, Z(16.2)), (4.25, -2.3, Z(14.2))), ((-3.7, 2.4, Z(16.2)), (-4.15, 2.4, Z(14.2)))):
        trophies.append(("add", Cone(a, b, config.r_haft(0.4)), 0.12))
    for op, p, k in trophies:
        f.apply(p, op, k)
    # ---- spiked pauldron on the left shoulder and its strap across the chest
    S = np.array([5.0, -0.3, Z(24.6)])
    tl = config.fdm_pick(0.8, 1.1)
    f.add(Sphere(S, 2.35), k=0.6)  # padding under the lames
    for R_, A_, al in ((2.75, (0.4, 0, 1.0), 44), (2.95, (1.0, 0, 0.6), 36), (3.15, (1.0, 0, -0.05), 32)):
        f.add(ShellCap(S, R_, tl, A_, al), k=0.08)
        u = _n(np.cross(_n(A_), (0, 1, 0)))
        for s in (-1, 1):  # rivets along the lower rim
            q = S + (R_ + tl * 0.5) * _n(_n(A_) * math.cos(math.radians(al - 8)) + np.array([0, s, 0]) * math.sin(math.radians(al - 8)))
            f.add(Sphere(q, config.r_feature(0.22)), k=0.03)
    for dv in ((0.25, -0.45, 1.0), (0.45, 0.25, 1.0), (0.85, -0.1, 0.75)):  # spikes
        dd = _n(dv)
        q = S + dd * 3.0
        f.add(Cone(q - dd * 0.3, q + dd * 2.0, 0.55, _tip(0.15)), k=0.1)
    rays = [(lerp((4.0, -0.6, Z(25.2)), (-3.2, -0.3, Z(19.6)), t), _n((0.0, -1.0, 0.2))) for t in np.linspace(0, 1, 9)]
    rays += [(lerp((-3.2, -0.3, Z(19.6)), (3.8, 0.4, Z(25.4)), t), _n((0.0, 1.0, 0.2))) for t in np.linspace(0.05, 1, 9)]
    strap(f, rays_points(f, rays, off=0.05), 1.05, 0.4, rivets=1)
    # ---- greataxe and hands
    greataxe(f, B, T, seed + 50)
    for hc, o, elb in grips:
        hops, _claws = grip_hand_ops(hc, d, o, rh, a1=225.0, thumb_end=1)
        for op, p, k in hops:
            f.apply(p, op, k)
        u, v, w = frame(d, up=o)
        for kf in (range(4) if not config.FDM else ()):  # flat nails at the fingertips
            z = (kf - 1.5) * 0.86
            ae = math.radians(225.0)
            rr = rh + config.fdm_pick(0.42, 0.52) * 1.8
            p = hc + w * z + rr * (math.cos(ae) * v + math.sin(ae) * u)
            f.add(Ellipsoid(p - _n(math.cos(ae) * v + math.sin(ae) * u) * 0.1, (0.3, 0.25, 0.32), np.stack([w, _n(math.cos(ae) * v + math.sin(ae) * u), np.cross(w, _n(math.cos(ae) * v + math.sin(ae) * u))], 1)), k=0.05)
        el_dir = _perp(elb - hc, d)
        for kf in range(4):  # extensor tendons over the back of the hand, wrist to knuckle
            z = (kf - 1.5) * 0.86
            kn = hc + w * z + (rh + 0.6) * (math.cos(math.radians(-35)) * v + math.sin(math.radians(-35)) * u)
            f.add(Cone(hc + v * (rh + 1.35) + w * z * 0.55 + el_dir * 0.9, kn + v * 0.35, config.r_feature(0.15)), k=0.15)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    cz = head_c + head_R @ np.array(CRANIUM[0], float)
    ext = math.sqrt(sum((head_R[2, i] * r) ** 2 for i, r in enumerate(CRANIUM[1])))
    HEAD_TOP = float(cz[2] + ext - H)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the head (below the hair crest) above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/orc_warrior.py",
#  "items": [
#   {"id": "detail:orc_warrior", "name": "Orc Warrior", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/orc_warrior.jpg", "hp": 15, "armor_class": 13, "challenge": 0.5, "stat_block": "Orc (SRD 5.1)", "engraved": "HP 15 (Orc)",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "forest", "grassland", "hills", "mountain", "swamp", "underdark"],
#     "features": ["boots", "loincloth", "mohawk", "muscular", "scars", "tusks"],
#     "gear": ["belt", "pauldron", "skulls"],
#     "origin": ["britannic"],
#     "pose": ["wide stance"],
#     "race": ["orc"],
#     "role": ["warrior"],
#     "weapons": ["greataxe"]}}
#  ]}
# ///
