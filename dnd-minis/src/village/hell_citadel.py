"""Infernal Citadel (#229), batch 1, on the set kit (village/hell_kit.py): the walls and the ruler's hall.

  hell_gatehouse    Fanged Gatehouse (#230, 3x2). The gate passage (26 x 40 mm pointed arch, wide enough for a 25 mm base)
                    is the maw of a devil's face between two octagonal towers. The citadel wall joins the back half: its walk
                    (WALK = 36 mm) runs over both wings, and steps lead up to the deck over the passage, where a horned
                    windlass stands behind the portcullis slot. Pieces: gate, portcullis, spire_left, spire_right, clip.
  hell_wall         Citadel Wall (#231, 2x1), straight; hell_wall_corner and hell_wall_tower (1x1 each). Outer face -Y;
                    walk 21.5 mm wide behind a parapet of horned merlons. Ends lock with vkit_join dog-bone clips.
  hell_throne_hall  Archdevil's Throne Hall (#232, 3x3). Pieces: hall, throne, roof. The round dais takes a 50 mm base
                    when the loose throne is lifted off.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def wall_straight():
    """Citadel Wall, straight module (#231), 2x1. Pieces: wall, clip."""
    return rustmodel.pieces("hell_wall")


def wall_corner():
    """Citadel Wall, corner module (#231), 1x1. Outer faces -Y and -X; ends at +X and +Y. Pieces: corner, clip."""
    return rustmodel.pieces("hell_wall_corner")


def wall_tower():
    """Citadel Wall, tower module (#231), 1x1. The walk runs through the upper storey (20 mm wide, 30 mm arches at both
    ends); the spire lifts off the open top. Pieces: tower, spire, clip."""
    return rustmodel.pieces("hell_wall_tower")


wall_tower.open_view = (("spire",),)


def gatehouse():
    """Fanged Gatehouse (#230), 3x2. See the module docstring."""
    return rustmodel.pieces("hell_gatehouse")


gatehouse.open_view = (("spire_left", "spire_right", "portcullis"),)


def throne_hall():
    """Archdevil's Throne Hall (#232), 3x3. See the module docstring."""
    return rustmodel.pieces("hell_throne_hall")


throne_hall.open_view = (("roof",), ("roof", "throne"))


HELL_CITADEL = {
    "hell_gatehouse": ("Fanged Gatehouse", (3, 2), gatehouse),
    "hell_throne_hall": ("Archdevil's Throne Hall", (3, 3), throne_hall),
    "hell_wall": ("Citadel Wall, straight", (2, 1), wall_straight),
    "hell_wall_corner": ("Citadel Wall, corner", (1, 1), wall_corner),
    "hell_wall_tower": ("Citadel Wall, tower", (1, 1), wall_tower),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/hell_citadel.py",
#  "items": [
#   {"id": "village:hell_gatehouse", "name": "Fanged Gatehouse", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_gatehouse.jpg", "function": "gatehouse",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_throne_hall", "name": "Archdevil's Throne Hall", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/hell_throne_hall.jpg", "function": "throne_hall",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_wall", "name": "Citadel Wall, straight", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/hell_wall.jpg", "function": "wall_straight",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_wall_corner", "name": "Citadel Wall, corner", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/hell_wall_corner.jpg", "function": "wall_corner",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_wall_tower", "name": "Citadel Wall, tower", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/hell_wall_tower.jpg", "function": "wall_tower",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}}
#  ]}
# ///
