"""Boar (#69), Medium, 25 mm base: charging, head lowered behind its tusks, right fore hoof striking
forward, left fore folded under, right hind driving back. Packed-earth base with clods thrown up
behind the driving hind hoof.

Realism pass: wild-boar proportions, massive wedge-shaped forequarters under a high shoulder hump,
the body laterally narrow and deep, slimmer hindquarters, the back line falling from the withers to
the rump; a long wedge head (straight profile from the crown to the snout disc, heavy jowls, a mobile
snout tapering to a rimmed, dished rhinarium with two nostrils), the upper lip flaring where the tusks
leave the mouth, long lower tusks curving up and back and short upper whetters over them, small
deep-set eyes under a brow; small, erect, leaf-shaped hairy ears set back on the crown.

Second realism pass: the dorsal mane is no longer a heap of separate capsule tufts but one bristle
crest (Crest) raised along the spine from the nape to the loin, longest over the withers and tapering
out at both ends: a narrow fin growing out of a broad ridge of hair, its bristles raked back, the top
edge torn into irregular back-raked points that lean a little left or right like a brush, both faces
scored with shallow raked grooves between the bristle bundles. The body coat is coarse bristle
(StrandFur: lock tiers streaked with strands) on the flanks, spine and rump, the rump fur now falling
straight down (no concentric tiers on the buttocks). Each leg is one seamless tapering tube through
its joints (undead.Tube: no bead or ball at the joints), the cannon and pastern waisted between the
carpus / hock, fetlock and coronet. Cloven hooves rebuilt as two hard horn claws (Claw: flat inner
faces either side of an open cleft, a straight sloping dorsal wall to a pointed toe, toes converging,
a flat sole) over soft heel bulbs, with two small pointed dewclaws tucked high behind the fetlock
instead of round knobs. The thin tail is a single tapering tube hanging in a slight S, ending in a
flattened tassel grooved into strands and drawn to a point. Ungulate legs keep their muscular upper
leg, bony carpus / hock, fetlock and Achilles tendon.

Conventions: millimetres, Z up, the boar faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailed.canine import _n, _tip, paw_frame
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Cone, Ellipsoid, Func, rot_matrix, smax

META = {"name": "Boar", "diam": 25.0, "size": "M", "height": 15.0, "color": (128, 112, 100)}
TAGS = {"category": "monster", "race": "boar", "creature_type": "beast", "role": "animal", "weapons": [], "gear": [],
        "armor": "none", "features": ["tusks", "tail", "fur", "mane", "hooves"], "pose": "charging"}
INFO = {}


def build():
    return rustmodel.build("boar", INFO)  # dnd-models/src/models/boar.rs


# used by other figures
class Claw(Func):
    """One horn claw of a cloven hoof, in the hoof frame M (columns side, forward, up) at sole centre c,
    scale s: a rounded horn body cut by a flat inner face along the cleft (x = sx * cleft), a straight
    dorsal wall sloping from the coronet down to the toe point, a flat sole and the coronet line, the
    cuts rounded by rr. So the two claws read as hard horn wedges with a pointed toe, not as round toes."""

    def __init__(self, c, M, s, sx, cleft, rr=0.06):
        self.c, self.M, self.s, self.sx, self.cl, self.rr = np.asarray(c, float), np.asarray(M, float), float(s), sx, cleft, rr
        self.E = Ellipsoid((sx * 0.3, -0.05, 0.36), (0.36, 0.86, 0.76), rot_matrix(0, 0, sx * 9))  # toes converging
        nw = _n((0.0, 0.88, 0.95))  # dorsal wall normal: through the toe point (0, 0.86, 0) and the coronet front
        self.nw, self.w0 = nw, nw @ np.array([0.0, 0.86, 0.0])
        e = 1.3 * s
        super().__init__(self._d, self.c - e, self.c + e)

    def _d(self, X, Y, Z):
        dx, dy, dz = (X - self.c[0]) / self.s, (Y - self.c[1]) / self.s, (Z - self.c[2]) / self.s
        M = self.M
        x = M[0, 0] * dx + M[1, 0] * dy + M[2, 0] * dz
        y = M[0, 1] * dx + M[1, 1] * dy + M[2, 1] * dz
        z = M[0, 2] * dx + M[1, 2] * dy + M[2, 2] * dz
        d = self.E(x, y, z)
        k = self.rr / self.s
        d = smax(d, self.cl / self.s - self.sx * x, k * 0.6)  # flat inner face along the cleft
        d = smax(d, self.nw[1] * y + self.nw[2] * z - self.w0, k)  # dorsal wall
        d = smax(d, z - 0.86, k)  # coronet
        d = smax(d, -z - 0.05, k)  # sole
        return d * self.s


def hoof_ops(c, f, u=(0, 0, 1), s=1.0):
    """Cloven hoof whose sole centre is c; f: toe direction, u: dorsal (up) direction.
    Two horn claws (Claw: flat inner faces either side of an open cleft, a straight sloping dorsal wall
    to a pointed toe, a flat sole), a coronet band where the hair meets the horn, soft heel bulbs, and
    two small dewclaws set high behind the fetlock, pointing down. Returns (body ops, detail ops); the
    details go on after the fur pass."""
    M = paw_frame(f, u)  # columns: side, forward, up
    P = lambda q: np.asarray(c, float) + s * (M @ np.asarray(q, float))
    rf = config.r_feature
    body, det = [], []
    body.append(("add", Ellipsoid(P((0, -0.3, 0.8)), np.array([0.5, 0.42, 0.4]) * s, M), 0.2 * s))  # coronet / heel core
    cleft = config.fdm_pick(0.07, 0.09)
    for sx in (-1, 1):
        det.append(("add", Claw(c, M, s, sx, cleft, rr=0.06 * s), 0.1 * s))
        det.append(("add", Ellipsoid(P((sx * 0.27, -0.66, 0.26)), np.array([0.26, 0.28, 0.26]) * s, M), 0.1 * s))  # heel bulb
        # dewclaw: a small horn point behind the fetlock, close to the leg, aimed down and a little back
        det.append(("add", Cone(P((sx * 0.22, -0.55, 1.42)), P((sx * 0.3, -0.9, 1.0)), rf(0.16 * s), _tip(0.07 * s)), 0.08 * s))
    return body, det


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/boar.py",
#  "items": [
#   {"id": "detail:boar", "name": "Boar", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/boar.jpg", "hp": 11, "armor_class": 11, "challenge": 0.25, "stat_block": "Boar (SRD 5.1)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["slashing"],
#     "environment": ["forest", "grassland", "hills"],
#     "features": ["fur", "hooves", "mane", "tail", "tusks"],
#     "pose": ["charging"],
#     "race": ["boar"],
#     "role": ["animal"]}}
#  ]}
# ///
