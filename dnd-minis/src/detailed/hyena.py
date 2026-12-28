"""Hyena, Medium, 25 mm base: a spotted hyena standing over a scavenged carcass, head carried low and
turned to its right, jaws open in its cackling call, the right fore paw planted on a gnawed femur.

Body (on the Wolf's realism kit, `wolf.py`): the hyena's sloping build, the shoulders standing well
above the hips. A deep, heavy chest and a high hump of withers over long forelegs; the back falls
away along a short loin to a low, narrow croup on short, bent hind legs (`wolf.hindleg_ops` with the
stifle and hock set low and the metatarsus slanted). Canine legs without joint balls on compact oval
paws (`wolf.paw_ops`) with arched toes and claws; massive shoulder blades and triceps tie the forelegs
into the chest, and a lean hamstring mass sits behind each short thigh. A thick, muscular neck
carries the head forward and down from the hump.

Head: the wolf's head kit (`wolf.head_ops`) shortened and widened into the hyena's blunt, heavy skull:
a negative muzzle stretch pulls the nose back so the muzzle is short and deep, a broad cranium with a
raised sagittal crest and bulging jaw muscles (temporalis and masseter) behind the eyes; nose leather
with comma nostrils, the jaws open about 30 degrees with a tongue, canines and incisors. Ears large,
upright and rounded (a short, thick blade widening to a broad round tip, with a shallow forward cup
and an inner ridge), set wide on the skull and pricked forward.

Limbs (realism pass): heavy forearms (an extensor belly in front, flexors behind, thick down to the
carpus) and a muscled gaskin over a broad flat hock, so the legs no longer read as stilts.

Coat: short close lock fur (`bugbear.LockFur`, `canine.fur_pass`), velvet on the muzzle, a short
bristly mane standing up along the crest of the neck and down the back to the loin; the spotted coat
as broad, very shallow, soft-edged dimples scattered over the neck, flanks, haunches and upper legs
(fewer and larger in FDM), so they read as markings rather than pits. A short tail, thin at the root, ending in a bushy dark tuft hanging to the hocks.

Base (earth): the scavenged remains: a gnawed femur under the right fore paw, a ribcage arc (spine
segment with five curved ribs) at the left rear, a split shin bone, pebbles and dry grass tufts.

Engraved HP 5 (SRD 5.1 Hyena).

Conventions: millimetres, Z up, the hyena faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Hyena", "diam": 25.0, "size": "M", "height": 15.0, "color": (176, 150, 112)}
TAGS = {"category": "monster", "race": "hyena", "creature_type": "beast", "role": "animal",
        "weapons": [], "gear": ["bones", "carcass", "pebbles"], "armor": "none",
        "features": ["spotted coat", "mane", "rounded ears", "open jaws", "claws", "tail tuft", "sloping back"],
        "pose": "standing over a carcass, paw on a bone, cackling"}
INFO = {}


def build():
    return rustmodel.build("hyena", INFO)  # dnd-models/src/models/hyena.rs


def measure_height(m):
    """Top of the withers hump above the base top (the hyena's highest point; the head is carried low)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hyena.py",
#  "items": [
#   {"id": "detail:hyena", "name": "Hyena", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "hp": 5, "armor_class": 11, "challenge": 0.0, "stat_block": "Hyena (SRD 5.1)", "engraved": "HP 5",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["desert", "forest", "grassland", "hills", "ruins", "shadowfell"],
#     "features": ["claws", "mane", "open jaws", "rounded ears", "sloping back", "spotted coat", "tail tuft"],
#     "gear": ["bones", "carcass", "pebbles"],
#     "pose": ["standing over a carcass, paw on a bone, cackling"],
#     "race": ["hyena"],
#     "role": ["animal"]}}
#  ]}
# ///
