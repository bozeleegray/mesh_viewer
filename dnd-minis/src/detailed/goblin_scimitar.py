"""Goblin (scimitar) (#51), Small, 25 mm base: a lean, wiry goblin in a hunched fighting crouch, knees
flexed, weight over the forward left foot and the right heel raised, trunk pitched forward and head
thrust out, a forged scimitar cocked back over the right shoulder and a battered round shield pushed
forward on the left arm.

Head: a sloping forehead over a heavy, scowling brow ridge; deep-set eyes with upper and lower lids
and bags beneath; a long hooked nose with a hump on the bridge and flared nostrils; high cheekbones over
hollow cheeks; a wide, thin-lipped mouth over an underbite, two uneven lower fangs (one broken) jutting
past the upper lip and a small upper fang. Wrinkles: forehead creases, frown furrows, crow's feet,
nasolabial folds and creases at the mouth corners; warts on the nose, cheek and brow. Long ears swept
back and out, tapering to a point, with real cartilage: a rolled helix rim, the scapha groove inside
it, an antihelix ridge forking at its root, a deep concha bowl, a tragus and a small lobe; notches in
the rims, and the right ear torn.

Body: lean and sinewy; limbs are swept elliptical sections with a radius profile (imp `_Limb`), not tubes
and ball joints, and the toes are waisted, knuckled phalanges curling down to hooked claws. Ribs show under taut skin on the flanks and front with a costal arch and a
sternal furrow; clavicles with hollows above them; stringy three-headed deltoids, thin biceps and
triceps, knobbly elbows, forearm tendons and wrist bones; a little pot belly with a navel; scapulae
and a row of vertebra knobs along the hunched back; a stringy neck with sternocleidomastoid cords.
Legs: lean thighs with quadriceps and hamstrings, knees whose patella and condyles stay inside the limb's
silhouette (flattened condyles, a fuller lower thigh and upper calf) instead of ball joints,
a tibial crest, lean calves and Achilles tendons. Long-toed feet: heel, instep with extensor tendons,
four long toes with raised knuckles gripping the rock and hooked nails; cloth wraps spiralling round
the ankles and lower shins, a loose tail on the left. Hands: knuckled three-segment fingers with pointed nails
wrapped round the scimitar grip, the thumb over the index finger.

Gear: a ragged hide half-vest over the left shoulder and chest, its hem cut in uneven tongues, with a
stitched seam and a stitched patch, the hide thinning toward its cut edges; a riveted iron pauldron on
the left shoulder; a hide breech-wrap with a ragged hem and a hide flap hanging behind; a belt with a
buckle, a flapped pouch on a belt loop and a tied sack; cloth wraps spiralling round the sword forearm.
Scimitar: a curved, distally tapered blade of lenticular section (thick squared spine, convex faces) with a ground bevel
along the cutting edge, widening toward a clipped point whose false edge is also bevelled, a narrow
fuller near the spine (a smooth groove in the blade section), nicks in the edge; a crossguard with knobbed quillons (one curling
toward the blade, one toward the pommel) and a langet; a leather-wrapped grip curving to a beaked pommel
with a peened tang. Round plank shield (goblin kit, thicker planks, no chips on the top edge) with
grain, an iron rim, a dented boss, a bite and a split, and an arrow stub. Rocky base.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""


from detailkit import rustmodel

META = {"name": "Goblin (scimitar)", "diam": 25.0, "size": "S", "height": 19.0, "color": (118, 130, 92)}
TAGS = {"category": "monster", "race": "goblin", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["scimitar"], "gear": ["round shield", "pauldron", "pouch", "sack", "belt"], "armor": "hide",
        "features": ["pointed ears", "fangs", "warts", "hunched"], "pose": "crouching"}
INFO = {}


def build():
    return rustmodel.build("goblin_scimitar", INFO)  # dnd-models/src/models/goblin_scimitar.rs


# used by other Python models


def measure_height(m):
    """Crown of the head (ears excluded) above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/goblin_scimitar.py",
#  "items": [
#   {"id": "detail:goblin_scimitar", "name": "Goblin (scimitar)", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.0, "hp": 7, "armor_class": 15, "challenge": 0.25, "stat_block": "Goblin (SRD 5.1)", "engraved": "HP 7 (Goblin)",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "caves", "desert", "feywild", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "sewer", "swamp", "underdark", "urban"],
#     "features": ["fangs", "hunched", "pointed ears", "warts"],
#     "gear": ["belt", "pauldron", "pouch", "round shield", "sack"],
#     "origin": ["britannic", "irish", "scottish"],
#     "pose": ["crouching"],
#     "race": ["goblin"],
#     "role": ["warrior"],
#     "weapons": ["scimitar"]}}
#  ]}
# ///
