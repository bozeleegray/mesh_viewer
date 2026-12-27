"""Infernal Citadel (#229), batch 6: the sacred places of the set.

  hell_dark_altar   Altar of Flame (#246, 2x2): horned altar on a three-step octagonal platform. Two lava falls run from
                    the altar down the steps into a ring channel with three arms; four fire bowls stand
                    on the steps and four chained guardians crouch on the corners. One piece, solid scenery.
  hell_portal       Planar Gate (#247, 2x1): freestanding pointed arch, 36 mm clear in width and more in height, of
                    marked rune blocks held by claws, with fallen rune stones at its foot. The swirling portal surface is
                    a separate insert: its foot stands in a groove of the sill, its edge in a rebate open to the back.

Shared parts come from `hell_kit.py`. Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def dark_altar():
    return rustmodel.pieces("hell_dark_altar")


dark_altar.open_view = ((),)
dark_altar.open_el = 58.0


def planar_gate():
    return rustmodel.pieces("hell_portal")


planar_gate.open_view = (("portal",),)
planar_gate.open_el = 25.0


HELL_SACRED = {
    "hell_dark_altar": ("Altar of Flame", (2, 2), dark_altar),
    "hell_portal": ("Planar Gate", (2, 1), planar_gate),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/hell_sacred.py",
#  "items": [
#   {"id": "village:hell_dark_altar", "name": "Altar of Flame", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_dark_altar.jpg", "function": "dark_altar",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_portal", "name": "Planar Gate", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/hell_portal.jpg", "function": "planar_gate",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}}
#  ]}
# ///
