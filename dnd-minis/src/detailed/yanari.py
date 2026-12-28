"""Yanari, Medium, 25 mm base: the "house rattlers" of Japanese folklore, a gang of small oni that shake, knock and
pry at an old house in the night, which is why it creaks.

Second detail pass, sculpted from scratch, with fewer and much larger oni than before and a house that gives way:
- The ringleader winds up with a banded mallet behind his head to hit the corner post again.
- One hugs the post with arms and legs and shakes it, tongue out; one has burst head first through the paper of the
  shoji; one stamps on the beam, arms flung up, howling; one heaves up a floorboard with an iron bar; the smallest sits
  on the broken wall and beats a cooking pot with a ladle.
- House: a leaning post splitting where it is struck, a snapped and sagging crossbeam, a shoji jumping out of its
  track, a plaster wall fallen off its bamboo lath, a veranda with a sprung board, a stepping stone, wooden clogs
  thrown off it and tiles fallen from the eaves.
In FDM the fingers, horns, lattice and lath are thicker and fewer, and wood grain and stripes are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Yanari", "diam": 25.0, "size": "M", "height": 17.2, "color": (150, 70, 60)}
TAGS = {"category": "monster", "race": "yanari", "creature_type": "fiend", "role": "house rattler swarm",
        "weapons": ["mallet", "iron bar"], "gear": ["cooking pot", "ladle", "shoji screen", "wooden clogs"],
        "armor": "none",
        "features": ["swarm of tiny oni", "house corner", "horns", "tusks", "wild hair", "tiger-stripe loincloths",
                     "broken crossbeam", "torn shoji", "fallen plaster", "sprung floorboard", "veranda step"],
        "pose": "swarming over the corner of an old house, hammering, shaking and prying it apart"}


def build():
    return rustmodel.build("yanari")  # dnd-models/src/models/yanari.rs


def measure_height(m):
    """Top of the crossbeam above the base top (the oni on it excluded)."""
    return META["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yanari.py",
#  "items": [
#   {"id": "detail:yanari", "name": "Yanari", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.2, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["urban"],
#     "features": ["broken crossbeam", "fallen plaster", "horns", "house corner", "sprung floorboard", "swarm of tiny oni", "tiger-stripe loincloths", "torn shoji", "tusks", "veranda step", "wild hair"],
#     "gear": ["cooking pot", "ladle", "shoji screen", "wooden clogs"],
#     "origin": ["japanese"],
#     "pose": ["swarming over the corner of an old house, hammering, shaking and prying it apart"],
#     "race": ["yanari"],
#     "role": ["house rattler swarm"],
#     "weapons": ["iron bar", "mallet"]}}
#  ]}
# ///
