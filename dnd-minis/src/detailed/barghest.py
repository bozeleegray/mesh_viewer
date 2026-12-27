"""Barghest, Large, 50 mm base: the monstrous black dog of northern English folklore, chiefly of Yorkshire
(Britannic), a huge black hound with great teeth and claws and eyes as big as saucers. It haunts the
snickelways of York, the ravine of Troller's Gill and the roads round Whitby, and lurks in churchyards;
to see it, or hear its howl, foretells a death. Here it has climbed onto a fallen gravestone in a
churchyard at night, forepaws planted on the slab, hackles up, head low and jaws parted, glaring with its
saucer eyes at whoever came through the gate with a lantern.

Body on the Cù-sìth's frame (`cu_sith.py`): the Dire Wolf's legs and regional lock fur (`dire_wolf.py`)
and the Wolf's long snarling head (`wolf.py`), scaled up for a beast the size of a calf, with a coarse
shaggy coat all over.

Built here:
- The forehand raised: the forelegs reach up onto the fallen slab, so the back slopes down to the
  haunches; the hind feet stay on the flagstones.
- Head: low and thrust forward over the slab, turned a little to its left, the jaws parted; long upper
  and lower fangs.
- Saucer eyes: big domed eyeballs set wide in deep sockets, standing well proud of the face.
- Hackles: a crest of bristling locks standing up along the nape and withers.
- Huge paws with long hooked claws, gripping the edge of the slab.
- Ground (flagstone base): the fallen gravestone, cracked across, with a carved cross and worn lines of
  lettering; an upright headstone behind on the left, leaning, with a round head and an incised cross;
  the dropped lantern on its side; a few loose stones.

FDM: shallower lock tiers, thicker claws, and the carving, crack and lettering cut wider and shallower.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Barghest", "diam": 50.0, "size": "L", "height": 32.0, "color": (66, 64, 72)}
TAGS = {"category": "monster", "race": "barghest", "creature_type": "fiend", "role": "death omen",
        "weapons": ["bite", "claws"], "gear": [], "armor": "none",
        "features": ["giant dog", "black dog", "shaggy coat", "saucer eyes", "hackles", "fangs", "claws", "fur",
                     "gravestone", "churchyard", "lantern"],
        "pose": "forepaws up on a fallen gravestone, head low, glaring"}
INFO = {}


def build():
    return rustmodel.build("barghest", INFO)  # dnd-models/src/models/barghest.rs


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/barghest.py",
#  "items": [
#   {"id": "detail:barghest", "name": "Barghest", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["grassland", "hills", "tomb", "urban"],
#     "features": ["black dog", "churchyard", "claws", "fangs", "fur", "giant dog", "gravestone", "hackles", "lantern", "saucer eyes", "shaggy coat"],
#     "origin": ["britannic"],
#     "pose": ["forepaws up on a fallen gravestone, head low, glaring"],
#     "race": ["barghest"],
#     "role": ["death omen"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
