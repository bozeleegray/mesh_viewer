"""Village Priestess (#43), Medium, 25 mm base: a priestess standing still with her weight on her left leg,
head bowed a little over an open holy book that she holds out in both hands at the height of her waist.

Head: a calm, gentle face (soft jaw, full lips, closed-mouth half smile, lowered lids) framed by a
wimple: a linen shell round the head, chin and throat with an oval opening for the face, a rolled hem
round the opening and soft folds where it gathers under the chin; a band across the brow; a veil
falling from the crown down the back to the shoulder blades with folds and a curved hem. Vestments: an
ankle-length under-robe with tubular folds and a rolled hem over pointed shoes; a calf-length over-robe
with wide bell sleeves (hollow turned cuffs) whose hem carries an embroidered band (two raised cords
with a running zigzag and a row of small lozenges between them); a knotted cord girdle with tasselled
ends; a stole over the shoulders and down the front to below the knees, each end with an embroidered
cross and a fringe. Holy symbol: a sun disc (a raised boss, twelve rays) on a cord at the breastbone.
Book: an open book (two boards, page blocks bowed up toward the gutter, page-edge lines on the
fore-edges, lines of text on both pages, a ribbon), her hands under its lower corners and her thumbs on
the pages. Flagstone base (temple floor).

Realism pass: a naturalistic young face (open eyes under softly lowered lids, a straight nose with
nostril wings, a philtrum, separate full lips with a closed half smile, a defined small chin) in
place of the earlier mask-like one, with only light cheek fullness so the shadow under the chin no
longer reads as a beard; slimmer, sloping shoulders, and bell sleeves cut closer to the arm above the
elbow so the arms read as cloth over slender limbs; the veil gains a weighted, beaded hem and two
deeper folds down the back; the under-robe pools at the hem behind her. Base: an iron pricket
candlestick with a dripping candle and a small offering bowl on the flagstones. FDM keeps the earlier
head (its lids and lip cuts fall below 1 mm) and drops the wax drips.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is her left side.
"""
import numpy as np

from detailkit import rustmodel
from detailkit.sdf import Cone, Ellipsoid, Sphere

META = {"name": "Village Priestess", "diam": 25.0, "size": "M", "height": 31.0, "color": (132, 124, 118)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "priest",
        "weapons": [], "gear": ["holy book", "holy symbol", "cord girdle", "candlestick", "offering bowl"], "armor": "none",
        "features": ["wimple", "veil", "robe", "stole"], "pose": "standing"}
INFO = {}

# used by other figures


def face_ops(J, P):
    """Gentle face: soft jaw, cheeks, full lips, a half smile, lowered lids. Returns ops."""
    s, R = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    ops = [("add", E((0, -1.85, 0.3), (1.4, 0.45, 0.55)), 0.5),  # smooth forehead over the brow ridge
           ("add", Cone(P((0, -2.18, 0.1)), P((0, -2.55, -0.68)), 0.2 * s, 0.27 * s), 0.18),  # straight nose
           ("add", E((0, -2.12, -1.48), (0.5, 0.24, 0.22)), 0.1)]  # full lips
    for sx in (-1, 1):
        ops.append(("add", Sphere(P((sx * 0.95, -1.75, -0.75)), 0.5 * s), 0.4))  # soft cheeks
        ops.append(("add", E((sx * 0.6, -2.02, 0.05), (0.36, 0.2, 0.22)), 0.06))  # lowered lids over the eyes
    pts = [P((x, -2.33 + 0.12 * x * x, -1.5 + 0.05 * x * x)) for x in np.linspace(-0.4, 0.4, 7)]
    ops += [("sub", Cone(a, b, 0.055 * s), 0.03) for a, b in zip(pts[:-1], pts[1:])]  # mouth line
    return ops


def build():
    return rustmodel.build("priestess", INFO)  # dnd-models/src/models/priestess.rs


def measure_height(m):
    """Crown of the skull above the base top (the wimple and veil add about 0.8 mm)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/priestess.py",
#  "items": [
#   {"id": "detail:priestess", "name": "Village Priestess", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/priestess.jpg", "hp": 27, "armor_class": 13, "challenge": 2.0, "stat_block": "Priest (SRD 5.1)", "engraved": "HP 27 (Priest)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["robe", "stole", "veil", "wimple"],
#     "gear": ["candlestick", "cord girdle", "holy book", "holy symbol", "offering bowl"],
#     "pose": ["standing"],
#     "race": ["human"],
#     "role": ["priest"]}}
#  ]}
# ///
