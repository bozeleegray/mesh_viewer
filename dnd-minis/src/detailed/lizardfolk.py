"""Lizardfolk, Medium, 25 mm base: a scaled reptilian warrior striding out of the reeds, a stone-headed
wooden war club cocked back over its right shoulder and a turtle-shell shield braced on its left forearm.

Body: an upright, slightly forward-leaning torso on plantigrade legs and a thick tail that sweeps back
and curls round on the base (it doubles as a third support). Limbs are swept elliptical sections with
a radius profile (`ghoul._Seg`), not tubes with ball joints: a heavy thigh with the outer thigh muscle
bulging over a blunt knee, a calf bulging behind the shin and a slim ankle; a deltoid-capped upper arm,
an elbow, a forearm swelling below it and slimming to the wrist. Feet: a heel pad and long sole, four
splayed knuckled toes of tapering phalanges with a transverse scute over every joint and a curved,
tapering talon, transverse scutes over the instep, a dewclaw. Hands: the club hand closes round the
haft with four knuckled fingers slanting across it, tendons fanning over the back of the hand, a scute
over every phalanx, talons hooking into the wood and a thumb locked over the index finger; the shield
hand is a knuckled, taloned hand (`ghoul._hand`) closed behind the shield. Head: crocodilian, with a
flat cranial table rimmed by bony ridges and bosses, a heavy bony brow ridge over a lidded slit-pupil
eye with a boss behind it, a long narrow snout ending in a bulbous rostrum with nostrils on raised
bosses, a narrower lower jaw tucked under a grooved lip line, labial scales, long interlocking teeth
(the big fourth tooth in a notch), a rimmed tympanum. Crest: keeled, lens-section scutes standing out
of the dorsal midline, tallest and backswept on the neck (growth striations on resin), low down the
back, then a double row along the tail that merges into one on its last third; two pairs of big keeled
nuchal osteoderms on the neck.

Skin: regional scalation laid out in the frame of the body axis (`Spine`: arc length, angle and a row
coordinate following the curve from the nape to the tail tip), so rows and columns follow the body:
big domed, keeled osteoderms in paired rows down the back (smaller and narrower on the neck),
continuing as ringed whorls of rectangular scales round the tail, keeled on top, fading into granules
at the tip; broad, transverse, shingled belly scutes on the chest and belly with faint longitudinal
divisions, small rounded scutes on the throat; small domed granules with scattered enlarged keeled
tubercles on the flanks and limbs; fine granules on the head, hands, feet and the tail tip.

Gear: a hide loincloth (a front flap and a rear flap over the right buttock, cloth sheets falling in
soft pipe folds to a ragged, tongued hem; thong stitches on resin) on a twisted rope belt with a knot
and hanging tails; a necklace of curved teeth with beads between; a hide wrap on the club forearm; the
club (a slightly crooked, swelling root-wood haft with wavy grain grooves swirling round knots and
knot holes, a rope-bound grip, a flared knob pommel, a knapped stone lashed into the split crown with
crossing cords and a binding, and croc teeth set in pitch in two rows down the head); a domed
turtle-shell shield (vertebral, costal and marginal scutes with growth rings, a lashed rim cord and a
hanging feather-and-bead charm). Earth base with a reed bed on a mud hummock, a fish skeleton and
pebbles.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from scipy.spatial import cKDTree
import numpy as np

from detailed.canine import _smoothstep
from detailkit import rustmodel

META = {"name": "Lizardfolk", "diam": 25.0, "size": "M", "height": 31.0, "color": (112, 136, 96)}
TAGS = {"category": "monster", "race": "lizardfolk", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["club"], "gear": ["turtle shell shield", "necklace", "rope belt", "reed bed", "fish skeleton"],
        "armor": "none", "features": ["loincloth", "scales", "claws", "tail", "crest"],
        "pose": "striding"}
INFO = {}


def build():
    return rustmodel.build("lizardfolk", INFO)  # dnd-models/src/models/lizardfolk.rs


# used by other Python models


def _voronoi(X, sp, jit, salt):
    """Jittered-grid Voronoi: (gap to the second-nearest site, offset from the nearest site, a random
    value in [0, 1) per site)."""
    lo, hi = X.min(0) - sp, X.max(0) + sp
    g = [np.arange(lo[k], hi[k], sp) for k in range(3)]
    G = np.stack(np.meshgrid(*g, indexing="ij"), -1).reshape(-1, 3)
    rng = np.random.default_rng(salt)
    G += rng.uniform(-jit, jit, G.shape) * sp
    hv = rng.uniform(0, 1, len(G))
    d, i = cKDTree(G).query(X, k=2)
    return d[:, 1] - d[:, 0], X - G[i[:, 0]], hv[i[:, 0]]


def measure_height(m):
    """Crown of the head above the base top (crest spines excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lizardfolk.py",
#  "items": [
#   {"id": "detail:lizardfolk", "name": "Lizardfolk", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "hp": 22, "armor_class": 13, "challenge": 0.5, "stat_block": "Lizardfolk (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["forest", "jungle", "swamp"],
#     "features": ["claws", "crest", "loincloth", "scales", "tail"],
#     "gear": ["fish skeleton", "necklace", "reed bed", "rope belt", "turtle shell shield"],
#     "pose": ["striding"],
#     "race": ["lizardfolk"],
#     "role": ["warrior"],
#     "weapons": ["club"]}}
#  ]}
# ///
