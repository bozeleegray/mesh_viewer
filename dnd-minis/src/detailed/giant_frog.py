"""Giant Frog, Medium, 25 mm base: a giant bullfrog / toad hybrid crouched low on its folded hind legs, mouth
agape, its tongue lashed out over the lower lip onto a beetle on the ground in front of it.

Realism pass: squat, broad body with a sloping back rising to a low sacral hump and dropping to the vent,
the flanks spreading over a smooth belly, the dorsolateral ridges running from behind the parotoids to the
groin. Wide, flat head with a rounded snout; the gape runs back along a long jawline under the eye to a
fleshy mouth corner beneath the tympanum, the lower jaw dropped, the lips rimmed, the palate and the mouth
floor hollowed. Protruding eyes on raised turrets with a thick upper lid, a thin lower lid, a raised brow
(the toad's cranial crests) and horizontal pupils; nostrils on raised rims at the tip of the snout with a
canthus ridge to the eye; a large tympanum with a raised tympanic ring and a central papilla, ringed above
and behind by the supratympanic fold running down to the shoulder; kidney-shaped parotoid glands with pores
behind the eyes. A loose gular pouch sags under the jaw in transverse folds; skin folds at the armpit and
groin. Hind legs folded in a natural crouch: a muscular thigh against the flank, the shank folded back
under it with a calf belly, a long tarsus forward to a long foot with five long toes (the fourth longest)
in full scalloped webbing, tip tubercles and an inner metatarsal tubercle. Forelimbs with the elbow out,
the hands turned inward, four slender fingers with knuckles and round toe pads and a nuptial pad on the
thumb. Glandular skin: warts and glands of mixed sizes, densest over the back, the parotoids and the
haunches, sparser on the flanks and legs, the belly smooth. The tongue is thick and fleshy, flipped out
from the front of the mouth floor over the lower lip with a median sulcus and papillae, ending in a
bilobed sticky pad that wraps the beetle, with mucus strings and drips. Bulrushes behind: flat strap
leaves twisting as they rise and arch, and stalks carrying cylindrical brown seed heads with the thin male
spike above. A stone and an earth base.
Second realism pass: bigger, fully bulging eyeballs (radius 1.45 mm, turned further out to the side)
in place of the hooded half-domes: the upper lid is now a fold over the top of the globe only, its
edge rolled with a smooth intersection rather than a sharp cap that left a jagged seam; the lower lid
is narrower; iris ring and horizontal pupil enlarged to match. The rolled lips are thinned to a jaw
margin, so the upper jaw no longer reads as an overhanging shelf."""

from detailkit import rustmodel

META = {"name": "Giant Frog", "diam": 25.0, "size": "M", "height": 11.8, "color": (118, 150, 92)}
TAGS = {"category": "monster", "race": "giant frog", "creature_type": "beast", "role": "animal", "weapons": [],
        "gear": ["beetle", "bulrushes", "stone"], "armor": "none", "features": ["open mouth", "long tongue", "warts"],
        "pose": "crouching"}
INFO = {}


def build():
    return rustmodel.build("giant_frog", INFO)  # dnd-models/src/models/giant_frog.rs


def measure_height(m):
    return INFO["fig_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_frog.py",
#  "items": [
#   {"id": "detail:giant_frog", "name": "Giant Frog", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 11.8, "hp": 18, "armor_class": 11, "challenge": 0.25, "stat_block": "Giant Frog (SRD 5.1)", "engraved": "HP 18",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["forest", "jungle", "swamp", "water"],
#     "features": ["long tongue", "open mouth", "warts"],
#     "gear": ["beetle", "bulrushes", "stone"],
#     "pose": ["crouching"],
#     "race": ["giant frog"],
#     "role": ["animal"]}}
#  ]}
# ///
