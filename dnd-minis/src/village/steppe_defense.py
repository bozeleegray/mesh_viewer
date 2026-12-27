"""Steppe Nomad Camp (#162), batch 7: the camp's defences, built on the set kit (village/steppe_kit.py).

  steppe_eagle_tower   Eagle Lookout (#188, 1x1): four leaning legs with lashed cross-braces carry a plank
                       deck 32 mm up, with a ladder on the front. The corners of the deck hold the posts, so a
                       25 mm base fits on it: over the front posts, down, and back under the screen. Between the tall back posts hang a felt wind screen
                       and a perch bar with a hooded hunting eagle; a signal horn hangs from the bar and a
                       mast lashed to it carries a horsehair tassel and two streamers; a quiver hangs on a front post.
                       A saddle, a bedroll and a rope coil lie under the deck. Pieces: tower.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def eagle_tower():
    return rustmodel.pieces("steppe_eagle_tower")


STEPPE_DEFENSE = {
    "steppe_eagle_tower": ("Eagle Lookout", (1, 1), eagle_tower),
}

eagle_tower.open_view = ((),)
eagle_tower.open_el = 40.0


# /// mesh_viewer
# {"path": "dnd-minis/src/village/steppe_defense.py",
#  "items": [
#   {"id": "village:steppe_eagle_tower", "name": "Eagle Lookout", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/steppe_eagle_tower.jpg", "function": "eagle_tower",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}}
#  ]}
# ///
