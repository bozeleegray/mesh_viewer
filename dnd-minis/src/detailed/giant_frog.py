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

from detailkit import rustmodel
from detailkit.sdf import Cone, Ellipsoid, Func, frame

META = {"name": "Giant Frog", "diam": 25.0, "size": "M", "height": 11.8, "color": (118, 150, 92)}
TAGS = {"category": "monster", "race": "giant frog", "creature_type": "beast", "role": "animal", "weapons": [],
        "gear": ["beetle", "bulrushes", "stone"], "armor": "none", "features": ["open mouth", "long tongue", "warts"],
        "pose": "crouching"}
INFO = {}


def build():
    return rustmodel.build("giant_frog", INFO)  # dnd-models/src/models/giant_frog.rs


# used by other figures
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


def _normal(f, p):
    e = f.h
    g = np.array([float(np.subtract(*f.sample(np.array([p + d, p - d]))))
                  for d in (np.array([e, 0, 0]), np.array([0, e, 0]), np.array([0, 0, e]))])
    return _n(g)


def measure_height(m):
    return INFO["fig_top"]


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
