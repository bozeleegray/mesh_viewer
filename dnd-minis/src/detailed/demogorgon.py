"""Demogorgon, a demon prince of the Abyss (Huge, on the repository's 50 mm Large base, as the hydra and
iron golem are): a hulking, two-headed demon rearing among the ruins of a temple, one tentacle arm raised
and lashing forward, the other coiled tight round a broken column, its two baboon heads on long serpentine
necks each with its own temper: the right head roars up and out with its jaws gaping, the left glares
down at the viewer, head cocked, lips drawn back off its fangs.

Body (custom SDF anatomy, not the human kit): a squat, sprawling reptilian stance on short, heavy legs bowed
out at the knees; a thick pelvis, a heavy, scute-plated belly and a massive barrel chest leaning forward,
a hump of muscle over the back and great shoulders. The arms are muscled from shoulder to elbow (deltoid,
biceps, triceps masses); at the elbow, behind a fleshy collar ringed with hooked spurs, each turns into a
long, tapering tentacle ringed with folds of uneven spacing, a double row of cupped suckers along its
underside (resin; domed studs for FDM). The right tentacle sweeps out, up and forward, its tip curled
into a hook; the left winds down one and a half turns round a fluted column, its suckers gripping the
stone. Two serpentine necks rise from the shoulders in S-curves, each with ring folds, a dorsal row of
spines, and a twisted torc with knobbed terminals. A forked tail sweeps back along the ground and splits
in two, each fork ending in a barbed spade, one lifted.

Heads (`_head`, local frame -Y forward): a mandrill-like baboon head: a rounded cranium with an occipital
crest, a heavy overhanging brow ridge, deep-set eyes in sockets with heavy upper lids and pupils (resin),
high cheekbones, a long muzzle with a raised nasal bridge and three ridges along each side (grooves
cut between them on the finished surface), a flat nose pad with flared nostrils and a philtrum, snarling
upper-lip rolls, gums, long sabre upper canines set outside the lower jaw, lower canines, premolars and
incisors, a hinged lower jaw with a tongue and a chin; small rounded ears pinned back; a mane of strand
clumps over the back of the head and down the neck, flaring cheek tufts and a beard.

Hide: lumpy (two-octave noise near the surface); overlapping scale rows over the legs and the tail; ventral
scutes across the belly; pectorals, a sternum groove and rib ridges on the flanks; a dorsal ridge of spines
from the pelvis to the neck roots flanked by bony plates; spurs on the shoulders; a rolled girdle with
studs, a demon-face boss and a ragged hide loincloth with folds. Feet: four splayed, knuckled toes with
hooked claws dug into the ground, scalloped webbing between them, a heel and a back spur.

Base (rocky): Abyssal temple ruins: a fluted column on a plinth, snapped off in a jagged break (the left
tentacle coils round it), a fallen fluted column drum, rubble, two skulls and scattered bones, and
clusters of jagged Abyssal crystal shards.

Engraved "Demon prince" (no SRD 5.1 entry; no stat line is engraved).

Conventions: millimetres, Z up, the demogorgon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Demogorgon", "diam": 50.0, "size": "L", "height": 54.0, "color": (110, 120, 96)}
TAGS = {"category": "monster", "race": "demogorgon", "creature_type": "fiend", "role": "demon prince",
        "weapons": ["tentacles", "bites", "tail"], "gear": ["neck torcs", "girdle", "loincloth"], "armor": "none",
        "features": ["two baboon heads", "serpentine necks", "tentacle arms", "suckers", "forked tail", "webbed claws",
                     "scales", "spines", "mane", "fangs"],
        "pose": "rearing, one tentacle raised to lash, the other coiled round a column"}
INFO = {}


def build():
    return rustmodel.build("demogorgon", INFO)  # dnd-models/src/models/demogorgon.rs


def measure_height(m):
    """Top of the higher head above the base top (spines and mane excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/demogorgon.py",
#  "items": [
#   {"id": "detail:demogorgon", "name": "Demogorgon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 54.0, "preview": "dnd-minis/previews/detail/demogorgon.jpg", "hp_note": "Demon prince", "engraved": "Demon prince",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss"],
#     "features": ["fangs", "forked tail", "mane", "scales", "serpentine necks", "spines", "suckers", "tentacle arms", "two baboon heads", "webbed claws"],
#     "gear": ["girdle", "loincloth", "neck torcs"],
#     "pose": ["rearing, one tentacle raised to lash, the other coiled round a column"],
#     "race": ["demogorgon"],
#     "role": ["demon prince"],
#     "weapons": ["bites", "tail", "tentacles"]}}
#  ]}
# ///
