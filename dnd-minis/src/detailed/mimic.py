"""Mimic: an iron-bound plank chest whose lid gapes open as a mouth.

Realism pass: the planks carry real wood grain (flowing growth lines that swerve round knots, stretched fibre
streaks), knots with growth rings, plank seams laid in by displacement that wander, open into uneven gaps and
let neighbouring planks sit proud or warp, cupped and worn plank edges and chipped corners; the iron straps are
dented, and their rivets vary in size and seat. The teeth are irregular, curved, raked tubes of varied length
and spacing (a few broken stubs with chipped tops, curved corner fangs), set in lumpy gum linings that swell
round each root and blend into the wood rim. The palate is a fleshy lining with curved transverse rugae and a
median raphe; the mouth floor folds down into a throat with ridges converging on it, and a lip roll lines the
back rim. The tongue is one seamless swept, flattened, tapering muscle with a median groove, paired lateral
ridges and papillae, lolling over the front rim and curling up off the floor. Four pseudopods emerge from
flesh collars squeezed out under the chest: seamless, muscular tubes with creased skin and raised veins,
spreading into flat, lobed gripping pads with a couple of hooked spurs. Saliva strands, mouth-corner flesh,
a lock plate with keyhole, a hanging hasp and spilled coins on a flagstone base.

The lid is modelled closed in its own frame (hinge at the origin, front edge at -Y), meshed, then swung open
about the hinge axis and joined to the body."""
from detailkit import rustmodel

META = {"name": "Mimic", "diam": 25.0, "size": "M", "height": 17.5, "color": (168, 132, 96)}
TAGS = {"category": "monster", "race": "mimic", "creature_type": "monstrosity", "role": "monster",
        "weapons": [], "gear": [], "armor": "none", "features": ["open mouth", "teeth", "claws", "tongue",
        "spilled coins"], "pose": "gaping"}
INFO = {}


def build():
    return rustmodel.build("mimic", INFO)  # dnd-models/src/models/mimic.rs


def measure_height(m):
    return INFO["fig_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mimic.py",
#  "items": [
#   {"id": "detail:mimic", "name": "Mimic", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.5, "preview": "dnd-minis/previews/detail/mimic.jpg", "hp": 58, "armor_class": 12, "challenge": 2.0, "stat_block": "Mimic (SRD 5.1)", "engraved": "HP 58",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["acid", "bludgeoning", "piercing"],
#     "environment": ["caves", "desert", "laboratory", "ruins", "underdark", "urban"],
#     "features": ["claws", "open mouth", "spilled coins", "teeth", "tongue"],
#     "immunity": ["acid"],
#     "pose": ["gaping"],
#     "race": ["mimic"],
#     "role": ["monster"]}}
#  ]}
# ///
