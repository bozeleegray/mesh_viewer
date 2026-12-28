"""Futakuchi-onna, Medium, 25 mm base: the two-mouthed woman of Japanese folklore. A miser is delighted with a wife who
never eats, until he sees why his rice store is empty: a second mouth gapes in the back of her head, and her own hair
feeds it.

Detail pass 2 (modelled from scratch; she was a stiff doll and the mouth was lost behind her):
- Pose: she stands in a trailing kimono, weight on one hip, and takes a single grain of rice from a small bowl with her
  chopsticks, eyes lowered. Her head is turned to her right, which brings the second mouth out to the side.
- Second mouth: wider than her face, with fat lips, gums, two rows of teeth and a long tongue out for the next bite.
- Hair: combed flat from a parting in front; behind, it opens round the mouth into five ropes of strands. One feeds the
  mouth a rice ball, one swings a fish by the tail, one is deep in the rice tub, one steals from the tray and one has
  the sake flask.
- Dress: crossed collars, a wide patterned obi with a cord and a bow, hanging sleeves, plum blossom, a padded hem that
  opens over a pleated under-robe and trails behind her.
- Base: a plank kitchen floor with a lacquered tray-table, a hooped rice tub heaped full, its lid, a fish skeleton and
  spilled rice.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. Built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Futakuchi-onna", "diam": 25.0, "size": "M", "height": 27.0, "color": (156, 74, 84)}
TAGS = {"category": "monster", "race": "futakuchi-onna", "creature_type": "monstrosity", "role": "devourer",
        "weapons": [], "gear": ["kimono", "obi", "chopsticks", "rice bowl", "hairpins"], "armor": "none",
        "features": ["second mouth in the back of the head", "tentacle hair", "rice balls", "stolen fish", "rice tub",
                     "tray-table", "sake flask", "fish skeleton", "plank floor"],
        "pose": "standing with lowered eyes over a single grain of rice while her hair feeds the mouth behind"}
INFO = {}


def build():
    return rustmodel.build("futakuchi_onna", INFO)  # dnd-models/src/models/futakuchi_onna.rs


def measure_height(m):
    """Top of the topknot above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/futakuchi_onna.py",
#  "items": [
#   {"id": "detail:futakuchi_onna", "name": "Futakuchi-onna", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/futakuchi_onna.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["urban"],
#     "features": ["fish skeleton", "plank floor", "rice balls", "rice tub", "sake flask", "second mouth in the back of the head", "stolen fish", "tentacle hair", "tray-table"],
#     "gear": ["chopsticks", "hairpins", "kimono", "obi", "rice bowl"],
#     "origin": ["japanese"],
#     "pose": ["standing with lowered eyes over a single grain of rice while her hair feeds the mouth behind"],
#     "race": ["futakuchi-onna"],
#     "role": ["devourer"]}}
#  ]}
# ///
