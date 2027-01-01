"""Giant Spider (#71), Large: a crouched hunting spider (wolf-spider / tarantula build).

Eight legs of seven segments (coxa, trochanter, femur, patella, tibia, metatarsus, tarsus) posed by
forward kinematics in a crouched gait: the femora rise steeply to high knees, the tibiae fall away and
the metatarsi and tarsi are solved so every tip is planted on the rock; the front pairs sweep forward
and the hind pairs back. Each podomere is one seamless tapering tube, pinched to a narrow articular
membrane at both ends and swelling to its own belly (stout coxa, femur thickest a third of the way out,
swollen patella at the knee, slimmer metatarsus and tarsus), so the joints read as hinges rather than
balls; the coxae blend into the sternum edge. The legs carry low, sunken, combed setae broken into short
strands and conical, raked macrosetae (a dorsal femoral spine, paired ventro-lateral rows on the tibiae
and metatarsi). Leg-like pedipalps built the same way; robust chelicerae with curved fangs; a low domed
carapace with a raised eye tubercle (four small anterior eyes, two large posterior medians, two posterior
laterals; domed lenses set in low rims), a fovea, radiating striae and radial hair; sternum and coxae
underneath; a narrow pedicel; an ovoid abdomen under a pile of fine front-to-back combed hair, with a
raised lanceolate heart mark, sigilla and chevrons, an epigastric furrow with book-lung opercula and
slits and a tracheal spiracle on the venter, ending in finger-like spinnerets; web strands (>= 0.9 mm)
over a rocky 50 mm base. Realism passes: #351, a later anatomy pass, and a podomere/setae pass."""

from detailkit import rustmodel

META = {"name": "Giant Spider", "diam": 50.0, "size": "L", "height": 20.0, "color": (150, 140, 128)}
TAGS = {"category": "monster", "race": "giant spider", "creature_type": "beast", "role": "animal", "weapons": [],
        "gear": [], "armor": "none", "features": ["fangs", "many legs"], "pose": "crouching"}
INFO = {}


def build():
    return rustmodel.build("giant_spider", INFO)  # dnd-models/src/models/giant_spider.rs


def measure_height(m):
    return INFO["body_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_spider.py",
#  "items": [
#   {"id": "detail:giant_spider", "name": "Giant Spider", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 20.0, "hp": 26, "armor_class": 14, "challenge": 1.0, "stat_block": "Giant Spider (SRD 5.1)", "engraved": "HP 26",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["caves", "feywild", "forest", "jungle", "ruins", "shadowfell", "swamp", "underdark", "urban"],
#     "features": ["fangs", "many legs"],
#     "pose": ["crouching"],
#     "race": ["giant spider"],
#     "role": ["animal"]}}
#  ]}
# ///
