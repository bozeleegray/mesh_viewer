"""Tiefling Warlock (#26), Medium, 25 mm base: a tiefling warlock standing with the weight on the left leg,
the right hand held out at chest height palm up under a floating orb of eldritch energy whose tendrils
swirl down round the fingers and wrist, the left hand carrying a closed pact tome by its spine at the hip
with its sigil cover turned forward.

Head: a narrow tiefling face (sharp brows, high cheekbones, a narrow pointed chin, a faint smirk) with long
pointed ears; ram-like horns rising from the brow, curling back over the ears and round toward the cheeks,
ridged along their length; long hair slicked back over the crown and falling in a curtain over the back of
the collar and the cloak.

Body: a fitted coat (double row of buttons down a raised placket, piped front edges) with a high standing
collar open at the throat; long coattails split at the back and cut away at the front, with rolled hems;
fitted sleeves with turned cuffs; trousers and high boots. A short cloak (a shoulder cape) hangs from both
shoulders to the small of the back, fastened by a clasp at each shoulder. A pointed tail leaves the coat's
back vent and sweeps round to the right, its spade tip lying on the base.

Orb: a sphere with swirling grooves over the open right palm; three tendrils spiral from it down round the
hand to the wrist. Tome: a thick closed book (boards proud of the page block, pages lined on three edges),
a strap clasp across the fore-edge with a buckle, a raised sigil (a ring, a horned crescent and a
three-pointed star) on the front cover. Flagstone base.

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, nostril wings, lips) in
place of the old blob head, given tiefling features: brows low at the nose sweeping up to sharp outer
points, high, hard cheekbones over hollow cheeks, a narrow pointed chin, a smirk drawn up at the left
corner, and flat leaf ears swept back under the horn coils. The ram horns are rebuilt as one swept
distance field with an elliptic section (broad across the coil, flatter in its plane) that roots at the
top of the brow, sweeps up and back over the skull, curls down behind the ear and forward to a blunt point
beside the temple, the coil widening outward as it turns; shallow growth grooves ring it at a steady
pitch and fade out toward the smooth tip, instead of a round tube strung with rings. Hair: the noodle
locks and dripping strand clumps are gone; the hair is slicked back, a cap over the skull with its
hairline cut back from the brow and temples and strands combed back over the crown, running into one
curtain over the nape, the collar and the back of the cloak that ends between the shoulder blades in five
pointed locks of different lengths, with partings and strand grooves. Body: muscled arms and legs and cut
boots from the bandit kit; the ball deltoids are dropped for squared coat shoulders with a seam; slim
sleeve folds. The short cloak no longer ends in a flat rim round the neck: a yoke slopes up to the collar
behind the neck, with folds fanning down the back either side of the hair, pinned by a clasp at the front
of each shoulder; the standing collar is lower. Orb: a smooth sphere with four grooves swirling from pole
to pole (no stacked rings); the three tendrils taper as they spiral down round the hand and fade into
wisps at the wrist. The tome hangs from its spine in the left fist (a knuckled gripping hand), its sigil
cover turned forward and out, the sigil redrawn upright for the landscape cover; the tail is thicker at
the root and the spade has a midrib. FDM leaves off the lids (kit), brows, smirk, ear folds, hair and
curtain grooves, horn grooves, shoulder seams, sleeve and cloak folds, orb grooves and spade midrib,
gives the locks blunt ends and keeps the tendrils 1.0-1.1 mm thick.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""


from detailkit import rustmodel

META = {"name": "Tiefling Warlock", "diam": 25.0, "size": "M", "height": 31.0, "color": (128, 112, 126)}
TAGS = {"category": "hero", "race": "tiefling", "creature_type": "humanoid", "role": "warlock",
        "weapons": [], "gear": ["orb", "pact tome"], "armor": "none", "features": ["pointed ears", "horns",
        "long hair", "coat", "cape", "boots", "tail", "magic effect"], "pose": "standing"}
INFO = {}


def build():
    return rustmodel.build("tiefling_warlock", INFO)  # dnd-models/src/models/tiefling_warlock.rs


def measure_height(m):
    """Crown of the skull above the base top (the horns rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tiefling_warlock.py",
#  "items": [
#   {"id": "detail:tiefling_warlock", "name": "Tiefling Warlock", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["boots", "cape", "coat", "horns", "long hair", "magic effect", "pointed ears", "tail"],
#     "gear": ["orb", "pact tome"],
#     "pose": ["standing"],
#     "race": ["tiefling"],
#     "role": ["warlock"]}}
#  ]}
# ///
