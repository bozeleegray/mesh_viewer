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
from detailed.bugbear import Drape
from detailed.canine import _basis, _n
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Noise2, frame

META = {"name": "Orc Warrior", "diam": 25.0, "size": "M", "height": 34.0, "color": (118, 132, 104)}
TAGS = {"category": "monster", "race": "orc", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["greataxe"], "gear": ["belt", "skulls", "pauldron"], "armor": "hide", "features": ["mohawk",
        "tusks", "scars", "loincloth", "boots", "muscular"], "pose": "wide stance"}
INFO = {}


def build():
    return rustmodel.build("orc_warrior", INFO)  # dnd-models/src/models/orc_warrior.rs


# used by other Python models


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
#   {"id": "detail:orc_warrior", "name": "Orc Warrior", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 34.0, "hp": 15, "armor_class": 13, "challenge": 0.5, "stat_block": "Orc (SRD 5.1)", "engraved": "HP 15 (Orc)",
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
