"""Giant Axe Beak, Huge, on the 50 mm Large base like the other Huge figures: the axe beak grown to the height of a
house, one foot up on the tree trunk it has just chopped through, head high and turned over the next target.

Kept distinct from the Axe Beak (a lean bird pitched forward, striking down at an egg thief): this one stands tall and heavy on two
thick legs, neck in an S, wings half raised, with a beak that is a whole broad axe head.

Beak: the outline of an axe head as a 2-D polygon (`_Axe`), thickest along the top and at the root and thinning to a
cutting edge down the front, with a bevel line behind the edge and old nicks in it. The lower mandible hangs open.
Plumage: overlapping shingles (`roc.Feather`, `roc._plumage`) down the neck and body, longer hackles at the throat,
breeches on the thighs, a crest, a fan tail and short wings of one row of quills under two of coverts.
Legs: bare shanks with scutes down the front, and the Roc's four-toed gripping feet (`roc._foot`).

Base: packed earth, a felled trunk with bark and growth rings, a wedge chopped out of it under the beak, chips, a
sapling stump cut through at a slant, and a round shield split in two.

No SRD stat block, so the base carries the name only. The size (Huge) is as listed on aidedd.org for
the 2024 rules; it was not checked against the book.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit.sdf import Prim, smax
from detailkit import rustmodel

META = {"name": "Giant Axe Beak", "diam": 50.0, "size": "L", "height": 50.0, "color": (150, 116, 80)}
TAGS = {"category": "monster", "race": "axe beak", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["beak", "talons"], "gear": [], "armor": "none",
        "features": ["axe beak", "flightless bird", "vestigial wings", "feather crest", "talons", "chopped tree trunk",
                     "split shield"],
        "pose": "standing tall, one foot on a chopped trunk, beak open"}
INFO = {}


def _outline(pts, n=8, sharp=()):
    """Closed smooth outline through pts; the corners listed in `sharp` stay corners."""
    p = np.asarray(pts, float)
    m, out = len(p), []
    for i in range(m):
        a, b, c, d = p[i - 1], p[i], p[(i + 1) % m], p[(i + 2) % m]
        ta = (c - b) if i in sharp else (c - a) / 2
        tb = (c - b) if (i + 1) % m in sharp else (d - b) / 2
        for t in np.arange(n) / n:
            out.append((2 * t ** 3 - 3 * t ** 2 + 1) * b + (t ** 3 - 2 * t ** 2 + t) * ta + (3 * t ** 2 - 2 * t ** 3) * c + (t ** 3 - t ** 2) * tb)
    return np.array(out)


class _Axe(Prim):
    """A plate in the head's (y, z) plane. poly: its outline; edge: (first, last) outline points of the cutting edge;
    root: half thickness at the root; the plate thins toward the edge."""

    def __init__(self, K, poly, edge, root, thin, slope):
        self.K, self.p, self.root, self.thin, self.slope = K, poly, root, thin, slope
        self.e = poly[edge[0]:edge[1] + 1]

    def bbox(self):
        q = np.array([self.K.p((x, y, z)) for x in (-self.root, self.root) for y, z in self.p])
        return q.min(0) - 0.3, q.max(0) + 0.3

    @staticmethod
    def _dist(y, z, p, closed):
        d, inside = np.full(y.shape, 1e9), np.zeros(y.shape, bool)
        q = np.roll(p, -1, 0) if closed else p[1:]
        for a, b in zip(p, q):
            e = b - a
            t = np.clip(((y - a[0]) * e[0] + (z - a[1]) * e[1]) / (e @ e + 1e-12), 0, 1)
            d = np.minimum(d, (y - a[0] - e[0] * t) ** 2 + (z - a[1] - e[1] * t) ** 2)
            if closed:
                c = (a[1] > z) != (b[1] > z)
                inside ^= c & (y < (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1] + 1e-12) + a[0])
        return np.sqrt(d), inside

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        K = self.K
        w = [(A - K.c[i]) / K.s for i, A in enumerate((X, Y, Z))]
        x, y, z = (sum(K.R[i, j] * w[i] for i in range(3)) for j in range(3))
        d, ins = self._dist(y, z, self.p, True)
        d = np.where(ins, -d, d)
        c, _ = self._dist(y, z, self.e, False)
        bevel = 0.13 * np.exp(-((c - 2.1) / 0.16) ** 2)       # the line where the edge was honed
        th = np.minimum(self.root, self.thin + self.slope * c) - bevel
        return smax(d, np.abs(x) - th, 0.35) * K.s * 0.95


def build():
    return rustmodel.build("giant_axe_beak", INFO)  # dnd-models/src/models/giant_axe_beak.rs


def measure_height(m):
    """Top of the skull, without the crest, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_axe_beak.py",
#  "items": [
#   {"id": "detail:giant_axe_beak", "name": "Giant Axe Beak", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/giant_axe_beak.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "grassland", "hills", "jungle", "swamp"],
#     "features": ["axe beak", "chopped tree trunk", "feather crest", "flightless bird", "split shield", "talons", "vestigial wings"],
#     "pose": ["standing tall, one foot on a chopped trunk, beak open"],
#     "race": ["axe beak"],
#     "role": ["brute"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///
