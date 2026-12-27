"""Worg (new monster), Large, 50 mm base. An evil, intelligent wolf of goblin war-bands, built on the
Dire Wolf realism kit (`dire_wolf.py`: stout canine legs, compact paws, the heavy broad-skulled
snarling head, directional lock fur) but posed and dressed differently: stalking, all four paws
planted, the left fore paw stepping out ahead, the head carried low and thrust forward below the
line of the back with the jaws open in a snarl. A worg reads as more intelligent and malevolent
than the dire wolf: a heavy overhanging brow that narrows the eyes, frown furrows between them and
deep wrinkling across the muzzle.

Raised hackles: clumped locks of fur standing up and sweeping back along the spine, rising out of
the neck ruff at the nape, tallest over the shoulders and lying flatter toward the loin. The tail
is a bushy brush, its long locks parted by twisting V grooves converging on the tip.

Gear of a goblin mount: a riveted leather collar with a ring of long conical iron spikes and a
buckle with its tongue at the throat; a hide saddle pad that drapes over the withers and down the
flanks, with a rolled hem round its edge, stitching inside the hem, a pommel roll and cantle and a
rope stirrup loop hanging on each side; a girth strap over the pad round the barrel, with a ring
under the chest.

Rocky base with a gnawed human skull, a long bone, a goblin arrow snapped in two and a torn
harness strap with its buckle. Engraved HP 26 (SRD 5.1 Worg)."""
from detailkit import rustmodel
from detailkit.bases import base_dims

META = {"name": "Worg", "diam": 50.0, "size": "L", "height": 30.0, "color": (122, 116, 110)}
TAGS = {"category": "monster", "race": "worg", "creature_type": "monstrosity", "role": "mount",
        "weapons": [], "gear": ["spiked collar", "saddle pad", "stirrup loops", "girth strap", "skull", "bone", "broken arrow", "harness strap"], "armor": "none",
        "features": ["snarl", "hackles", "tail", "claws", "fur"], "pose": "stalking"}


def build():
    return rustmodel.build("worg")  # dnd-models/src/models/worg.rs


def measure_height(m):
    """Highest point of the back (hackles) above the base top."""
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/worg.py",
#  "items": [
#   {"id": "detail:worg", "name": "Worg", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/worg.jpg", "hp": 26, "armor_class": 13, "challenge": 0.5, "stat_block": "Worg (SRD 5.1)", "engraved": "HP 26",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["forest", "grassland", "hills"],
#     "features": ["claws", "fur", "hackles", "snarl", "tail"],
#     "gear": ["bone", "broken arrow", "girth strap", "harness strap", "saddle pad", "skull", "spiked collar", "stirrup loops"],
#     "origin": ["norse"],
#     "pose": ["stalking"],
#     "race": ["worg"],
#     "role": ["mount"]}}
#  ]}
# ///
