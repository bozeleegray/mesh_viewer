"""Lizardfolk: reptilian humanoids, heavy and long-tailed. The lizardfolk kit's crocodilian head (a flat skull
table, a long snout with a bulbous rostrum, a separate lower jaw tucked under the overhanging upper jaw,
interlocking teeth, raised nostrils, brow ridges, slit-pupilled eyes with lids, tympana, jaw muscles and a
gular pouch) on a thick neck, a crest of dorsal spines from the crown down the neck, shingled scales on the
neck and tail and granules on the head, a thick tail lying round on the base, clawed hands and bare clawed
feet."""
from heroes.core import RaceKit


class Lizardfolk(RaceKit):
    KEY = "lizardfolk"
    NAME = "Lizardfolk"
    RUST = True  # dnd-models/src/heroes/races/lizardfolk.rs
    TAGS = {"race": "lizardfolk", "creature_type": "humanoid", "features": ["scales", "tail", "claws", "snout", "spines"]}
    COLOR = (122, 132, 114)


KIT = Lizardfolk()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/lizardfolk.py", "race": {"key": "lizardfolk", "name": "Lizardfolk"}}
# ///
