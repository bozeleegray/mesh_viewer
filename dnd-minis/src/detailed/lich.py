"""Lich, Medium, 25 mm base: an undead archmage standing tall in the centre of a ritual circle, the
left hand raised palm-up conjuring a crackling orb of necrotic power wound with bands of energy, the right
hand gripping a tall staff topped with a horned skull and a caged gem.

Body on the human kit (`human.solve_pose`, `arm_ops`, `leg_ops`): a gaunt frame under heavy robes. Head:
an enlarged bare skull (`parts.skull_ops`) with ember points burning in the orbits, each trailing a wisp
of flame, and a slack jaw, crowned with a spiked iron circlet. Robes: a high stiff collar of ribs with a
web between them (`membrane.membrane_ops`), a rolled hem and gems at the rib tips; a bodice with a V
neckline and drape folds; a mantle over the shoulders with a rolled hem; a long robe falling in pipe
folds to a pooled hem torn with rents, a band of embroidered runes round the skirt; a sash with hanging
tails; and drooping bell sleeves with folds and a ragged edge, hanging open over skeletal forearms. Bony,
clawed hands (`ghoul._hand`). The phylactery, a small reliquary box with a gem, hangs on a chain at the
chest; a ribcage shows through a rent in the robe front. The conjured orb crackles with jagged, forked
lightning.

Base (flagstone): a ritual circle (a raised double ring with rune bars), three candle stubs with
drips, a tome lying open and a scatter of bones and a skull.

Detail pass: the conjured orb is larger and pushed out in front of the bodice so it reads from the front and
3/4 views, with its energy bands and forked lightning scaled to match.

Engraved HP 135 (SRD 5.1 Lich).

Conventions: millimetres, Z up, the lich faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Lich", "diam": 25.0, "size": "M", "height": 25.0, "color": (120, 110, 132)}
TAGS = {"category": "monster", "race": "lich", "creature_type": "undead", "role": "spellcaster",
        "weapons": ["staff", "spells"], "gear": ["phylactery", "crown", "robes", "staff", "tome", "candles"],
        "armor": "none", "features": ["skull", "glowing eyes", "skeletal hands", "high collar", "ritual circle"],
        "pose": "conjuring an orb, staff in hand"}
INFO = {}


def build():
    return rustmodel.build("lich", INFO)  # dnd-models/src/models/lich.rs


def measure_height(m):
    """Crown of the skull above the base top (circlet spikes, collar and staff excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lich.py",
#  "items": [
#   {"id": "detail:lich", "name": "Lich", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/lich.jpg", "hp": 135, "armor_class": 17, "challenge": 21.0, "stat_block": "Lich (SRD 5.1)", "engraved": "HP 135",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["cold", "necrotic"],
#     "environment": ["laboratory", "ruins", "shadowfell", "tomb"],
#     "features": ["glowing eyes", "high collar", "ritual circle", "skeletal hands", "skull"],
#     "gear": ["candles", "crown", "phylactery", "robes", "staff", "tome"],
#     "immunity": ["bludgeoning", "piercing", "poison", "slashing"],
#     "pose": ["conjuring an orb, staff in hand"],
#     "race": ["lich"],
#     "resistance": ["cold", "lightning", "necrotic"],
#     "role": ["spellcaster"],
#     "weapons": ["spells", "staff"]}}
#  ]}
# ///
