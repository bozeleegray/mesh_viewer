"""Town Guard (spear) (#40), Medium, 25 mm base: a town watchman standing at attention, heels together and
toes turned out, the spear grounded beside his right foot and held upright in his right fist, a round
shield carried on his left forearm and turned a little outward.

Helm: a kettle hat (a round skull with a raised rib front to back, a wide brim that slopes down and ends
in a rolled edge, rivets where brim meets skull, a chin strap with a buckle) over a quilted arming cap;
the face is open (heavy brows, a broken nose, a thick moustache). Body: a gambeson quilted in vertical
channels (sleeves, the skirt below the tabard and the standing collar show it) under a tabard in the
town's colours: the tabard is edged with a piped border, and the town crest (a tower with three merlons and a gate on a heater shield) is raised
on the chest; the tabard hangs in front and back panels to above the knee. A belt with a buckle and a
pouch over the tabard. Hose with soft folds, ankle boots. Spear: an ash shaft with an iron butt ferrule,
a socket with two collars and a rivet, and a leaf-shaped blade with a raised midrib and bevelled edges.
Shield: a planked disc with a rolled rim and rim nails, its painted field parted per pale (one half
raised a little proud of the other) inside a border ring, and the town crest (the same tower) large in
relief across the face; on the back two arm straps round the forearm.
Cobblestone base (the town street).

Realism pass: arms and legs are built on the bandit realism kit (deltoids, biceps and triceps, an
olecranon and forearm mass under the quilted sleeves; quadriceps, kneecaps, calves and slim ankles
under the hose), with trapezius slopes and neck cords under the collar. The face is a naturalistic
head (open lidded eyes, nasolabial folds, crow's feet, ears) keeping the broken nose, heavy brows and
the drooping moustache, with stubble on the jaw. The right hand wraps the spear with four jointed
fingers and the thumb over the index finger. The tabard has the crest repeated on the back panel and a
centre seam; a flap pouch and a sheathed knife hang from the belt; the hose wrinkle over the ankles.
Base: a wooden tankard on its side and a loose, sunken cobble. FDM keeps the earlier head and fist,
and drops the stubble, seam, knife, hose wrinkles, neck cords and Adam's apple (they fall below 1 mm).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Town Guard (spear)", "diam": 25.0, "size": "M", "height": 31.0, "color": (128, 124, 118)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "guard",
        "weapons": ["spear", "knife"], "gear": ["round shield", "tabard", "belt", "pouch", "tankard"], "armor": "padded",
        "features": ["helm", "moustache", "boots", "stubble", "ears"], "pose": "at attention"}
INFO = {}


def build():
    return rustmodel.build("town_guard_spear", INFO)  # dnd-models/src/models/town_guard_spear.rs


def measure_height(m):
    """Crown of the skull above the base top (the kettle hat rises about 1 mm above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/town_guard_spear.py",
#  "items": [
#   {"id": "detail:town_guard_spear", "name": "Town Guard (spear)", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/town_guard_spear.jpg", "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)", "engraved": "HP 11 (Guard)",
#    "tags": {
#     "armor": ["padded"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["coast", "desert", "forest", "grassland", "hills", "mountain", "urban"],
#     "features": ["boots", "ears", "helm", "moustache", "stubble"],
#     "gear": ["belt", "pouch", "round shield", "tabard", "tankard"],
#     "pose": ["at attention"],
#     "race": ["human"],
#     "role": ["guard"],
#     "weapons": ["knife", "spear"]}}
#  ]}
# ///
