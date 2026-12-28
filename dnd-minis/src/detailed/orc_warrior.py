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

from detailed.biped import rays_points, tube
from detailed.bugbear import Drape, _perp
from detailed.canine import FlatCone, _basis, _n, _tip
from detailed.parts import bezier_tube_ops
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Noise2, Sphere, frame

META = {"name": "Orc Warrior", "diam": 25.0, "size": "M", "height": 34.0, "color": (118, 132, 104)}
TAGS = {"category": "monster", "race": "orc", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["greataxe"], "gear": ["belt", "skulls", "pauldron"], "armor": "hide", "features": ["mohawk",
        "tusks", "scars", "loincloth", "boots", "muscular"], "pose": "wide stance"}
INFO = {}


def build():
    return rustmodel.build("orc_warrior", INFO)  # dnd-models/src/models/orc_warrior.rs


# used by other Python models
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


def measure_height(m):
    """Crown of the head (below the hair crest) above the base top."""
    return INFO["head_top"]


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
