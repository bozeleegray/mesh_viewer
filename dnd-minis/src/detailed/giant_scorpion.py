"""Giant Scorpion (new monster), Large, 50 mm base: a desert scorpion braced on eight legs, pincers
raised and open, the tail arched high over its back with the sting poised to strike forward.

Body: a cephalothorax under a carapace plate with a median eye pair on a tubercle and three lateral
eyes either side of the front edge, small chelicerae in front; a seven-segment mesosoma of
overlapping tergite plates, each with a raised rear lip and a keel line; a five-segment tail
(metasoma) of keeled, waisted segments arching up and forward, ending in a bulbous telson and a
curved sting.

Pedipalps: femur, patella and a heavy chela (a swollen hand with a fixed finger and a movable
finger, open, each tapering and lined with a row of teeth on the inner edge).

Legs: four per side, each coxa, femur, patella, tibia and tarsus with joint swellings, knees high,
the feet set wide on the sand with a pair of small claws.

Base (packed earth, a desert floor): a ribcage and long bone half sunk in sand, pebbles and a
dropped curved dagger.

Realism pass: legs and palps are chains of podomeres (detailed/arthro.py): each segment narrow at its
base, swelling to a belly and ending in a slightly flared rim, meeting the next at a narrow articular
membrane instead of a ball joint, flattened and keeled. The four leg pairs now radiate from the
prosoma (front pair reaching forward, back pair back, knees high), with trochanter, femur, patella,
tibia, basitarsus and tarsus, pedal spurs, tarsal claws and macrosetae; before, they stood in a
parallel comb. The body is carried low and flat: a subquadrate, granular carapace with a notched front
edge, superciliary ridges and furrows; tergites with granular median and submedian keels over a
softer belly that shows as the pleural membrane. The metasoma segments lengthen toward the sting
(segment V longest) and carry dorsal keels; a bulbous vesicle, a long down-curved aculeus and a
subaculear tubercle. Chelae: a swollen, keeled manus and two curved fingers with denticle rows.

Detail pass (#55, Personal#648): shorter, thicker legs (femur 3.2, patella 2.5, tibia 3.1 mm at the
front pair, was 4.2/2.9/3.5) with a rake that changes from pair to pair (the front femora rise steeply,
the back ones lie lower and trail); a granular manus and a raised condyle at the movable finger's hinge;
a ring of articular membrane at each tail joint and granules along the tail's dorsal keels (resin); a
granular vesicle; a sagging pleural fold along each side of the mesosoma. Base: wind ripples in three
drifts, a round shield half sunk on its rim (boss, rivets, iron rim, plank seams), a desiccated shrub of
forking, leafless twigs, and a larger curved dagger with finials on the guard, a wire-bound grip and a
round pommel.

Detail pass 2 (#55): the tail segments are rounded squares in section (`square` in detailed/arthro.py),
with the keels along the corners. Underneath: five sternite plates with grooves between them and spiracle
slits, the genital operculum, and a pair of pectines (a spine with a row of teeth; the spine alone on FDM).

Engraved HP 52 (SRD 5.1 Giant Scorpion).

Conventions: millimetres, Z up, the scorpion faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Scorpion", "diam": 50.0, "size": "L", "height": 30.0, "color": (150, 120, 84)}
TAGS = {"category": "monster", "race": "giant scorpion", "creature_type": "beast", "role": "predator",
        "weapons": ["pincers", "sting"], "gear": ["bones", "dagger"], "armor": "none",
        "features": ["carapace", "pincers", "stinger", "segmented tail", "eight legs"], "pose": "sting raised"}
INFO = {}


def build():
    return rustmodel.build("giant_scorpion", INFO)  # dnd-models/src/models/giant_scorpion.rs


def measure_height(m):
    """Top of the telson above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_scorpion.py",
#  "items": [
#   {"id": "detail:giant_scorpion", "name": "Giant Scorpion", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "hp": 52, "armor_class": 15, "challenge": 3.0, "stat_block": "Giant Scorpion (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["desert", "forest", "jungle", "shadowfell"],
#     "features": ["carapace", "eight legs", "pincers", "segmented tail", "stinger"],
#     "gear": ["bones", "dagger"],
#     "pose": ["sting raised"],
#     "race": ["giant scorpion"],
#     "role": ["predator"],
#     "weapons": ["pincers", "sting"]}}
#  ]}
# ///
