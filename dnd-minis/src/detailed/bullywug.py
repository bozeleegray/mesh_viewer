"""Bullywug, Medium, 25 mm base: a squat frog-folk warrior standing guard in the shallows, a crude
hafted spear planted butt-down at its right side and a hide-and-wicker shield raised on its left arm.

Realism pass: the skin is now a toad's, displaced into the surface instead of stuck-on balls. A
jittered, domain-warped Voronoi pass lays low, flattened warts of very mixed sizes sunk into the skin
(a faint moat round each), densest and largest over the back, head and the outer limbs, thinning down
the flanks, with smaller warts and fine granules between them and a low lumpy swell under it all; the
pale belly, throat and vocal sac carry only fine granules, the eyes, lips and tympana stay clean.
Elongated kidney-shaped parotoid glands with pores sit behind the eyes, and broken, tapering
dorsolateral folds run from them down the back to the hips. Limbs are seamless swept elliptical
sections (a heavy thigh bellying a third of the way down, a calf belly behind the shin, a slim
forearm) instead of cone chains with ball joints.

Body: a pot-bellied, hunch-shouldered trunk on bent frog legs (heavy thighs splayed out and forward, the
knees out over the feet, the shanks folding back to long tarsi) ending in long webbed feet: four splayed,
tapering two-jointed toes with flattened adhesive disc pads, an inner metatarsal tubercle and scalloped
webbing between the toes lying on the mud. A small back hump, shoulder blades and a sacral bump. Arms:
the right hand wrapped round the spear shaft at chest height, the left gripping the shield's handle bar,
the shield also strapped to the forearm.

Head: wide, flat and frog-like, set straight onto the shoulders with no neck. A broad, rounded snout and
a wide toad mouth: a fine lip line running right round the front under an overhanging upper lip, nearly
straight across the snout and curving down behind the eyes to fleshy mouth corners, the lower jaw set
back under it, and an inflated vocal sac bulging under the chin. Bulging eyes on raised turrets with a
heavy upper lid, a thin lower lid and a horizontal pupil; nostrils on raised rims at the snout tip; a big
rimmed tympanum disc behind each eye under a supratympanic fold.

Gear: a twisted rope belt with a knot, a hide loincloth hanging in soft pipe folds to a ragged hem in
front and a shorter flap behind, a woven-reed baldric from the right shoulder to the left hip with a
hanging bone charm, the spear (`kobold.forged_spear`: crooked shaft, grain, knots, rawhide lashing,
forged leaf blade), and a round shield of hide stretched over a wicker frame: a slightly irregular
outline, the hide domed and sagging between six unevenly spaced spokes that show through it as ridges,
bound to a withy rim by thongs wrapped over it at uneven intervals, a stitched patch, and a scallop shell
lashed on off-centre as the boss; on its back the wicker spokes and a handle bar on two posts. Earth
base: a reed and cattail clump on a mud hummock (`lizardfolk.reed_clump_ops`), a notched lily pad with
radial veins, a snail shell, pebbles.

Engraved HP 11 (SRD 5.1 Bullywug).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Bullywug", "diam": 25.0, "size": "M", "height": 21.0, "color": (110, 138, 84)}
TAGS = {"category": "monster", "race": "bullywug", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["spear"], "gear": ["hide shield", "scallop shell", "rope belt", "baldric", "bone charm",
                                       "reed bed", "lily pad", "snail shell"],
        "armor": "none", "features": ["loincloth", "warts", "parotoid glands", "webbed feet", "bulging eyes",
                                      "throat sac", "wide mouth", "tympanum"],
        "pose": "standing guard"}
INFO = {}


def build():
    return rustmodel.build("bullywug", INFO)  # dnd-models/src/models/bullywug.rs


def measure_height(m):
    """Top of the eye turrets above the base top (the spear rises higher)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bullywug.py",
#  "items": [
#   {"id": "detail:bullywug", "name": "Bullywug", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/bullywug.jpg", "hp": 11, "armor_class": 15, "challenge": 0.25, "stat_block": "Bullywug (Monster Manual 2014)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["swamp", "water"],
#     "features": ["bulging eyes", "loincloth", "parotoid glands", "throat sac", "tympanum", "warts", "webbed feet", "wide mouth"],
#     "gear": ["baldric", "bone charm", "hide shield", "lily pad", "reed bed", "rope belt", "scallop shell", "snail shell"],
#     "pose": ["standing guard"],
#     "race": ["bullywug"],
#     "role": ["warrior"],
#     "weapons": ["spear"]}}
#  ]}
# ///
