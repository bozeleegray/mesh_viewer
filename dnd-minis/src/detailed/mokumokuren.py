"""Mokumokuren, Medium, 25 mm base: the many-eyed paper screen of Japanese folklore, the torn shoji of an
abandoned house in which dozens of eyes open, one to a pane, and follow anyone who enters. A corner of the
ruined house stands on its rotten veranda: two shoji screens in a timber frame with a lintel and a scrap of
tiled eave above, their paper torn and sagging, eyes of every size staring out of the panes, a few of them
blinking half-shut. A fallen paper lantern and fallen roof tiles lie on the boards.

Built directly as one signed-distance field in the 25 mm frame: a veranda of planks with gaps and a
raised sill, two posts and a lintel, an eave of round tiles over a rafter end, two shoji screens with a
kumiko lattice of thin bars over a paper web, several panes torn open with ragged edges, and an eye
(socket, lids, eyeball, iris, pupil) in most of the intact panes.

Base (flagstone): the yard of the ruined house.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Mokumokuren", "diam": 25.0, "size": "M", "height": 20.0, "color": (190, 170, 140)}
TAGS = {"category": "monster", "race": "mokumokuren", "creature_type": "aberration", "role": "watcher",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["many eyes", "shoji screen", "haunted house", "torn paper", "tsukumogami"],
        "pose": "eyes staring from every pane of a ruined screen"}
INFO = {}


def build():
    return rustmodel.build("mokumokuren", INFO)  # dnd-models/src/models/mokumokuren.rs


def measure_height(m):
    """Top of the eave tiles above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mokumokuren.py",
#  "items": [
#   {"id": "detail:mokumokuren", "name": "Mokumokuren", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/mokumokuren.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["ruins", "urban"],
#     "features": ["haunted house", "many eyes", "shoji screen", "torn paper", "tsukumogami"],
#     "origin": ["japanese"],
#     "pose": ["eyes staring from every pane of a ruined screen"],
#     "race": ["mokumokuren"],
#     "role": ["watcher"]}}
#  ]}
# ///
