"""Infernal Citadel (#229), batch 3: the buildings where the damned are held, punished and shown off.

  hell_soul_prison    Soul Prison (#237, 3x2): six barred cells round a guard room; faces press out of the walls.
  hell_torture_works  Hall of Torment (#238, 2x2): rack, wheel, iron maiden, brazier and hanging cages (no gore).
  hell_arena          Blood Arena (#239, 3x3): 51 mm arena floor in a lava moat, two beast gates, a lord's box.

Common parts: `soul_face` (screaming face and hands pressing out of a wall), `grate`
(barred cell front), `hip_cover` (lift-off roof of overlapping basalt slabs that prints without supports), `hung_cage`,
`claw` (claw buttress), `maw` (fanged doorway with horns). The other infernal parts come from `hell_kit.py`.

Face-local frame: x along the face, y = 0 on the surface with -y outward, z up. Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def soul_prison():
    """Soul Prison (#237), 3x2. Pieces: base, roof."""
    return rustmodel.pieces("hell_soul_prison")


soul_prison.open_view = (("roof",),)
soul_prison.open_el = 60.0


def torture_works():
    """Hall of Torment (#238), 2x2. Pieces: base, roof. A forecourt with two gibbets lies before the door."""
    return rustmodel.pieces("hell_torture_works")


torture_works.open_view = (("roof",),)
torture_works.open_el = 60.0


def arena():
    """Blood Arena (#239), 3x3. Pieces: base, canopy and two portcullises."""
    return rustmodel.pieces("hell_arena")


arena.open_view = ((), ("canopy", "portcullis_left", "portcullis_right"))
arena.open_el = 52.0


HELL_PUNISHMENT = {
    "hell_soul_prison": ("Soul Prison", (3, 2), soul_prison),
    "hell_torture_works": ("Hall of Torment", (2, 2), torture_works),
    "hell_arena": ("Blood Arena", (3, 3), arena),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/hell_punishment.py",
#  "items": [
#   {"id": "village:hell_arena", "name": "Blood Arena", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/hell_arena.jpg", "function": "arena",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_soul_prison", "name": "Soul Prison", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_soul_prison.jpg", "function": "soul_prison",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_torture_works", "name": "Hall of Torment", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_torture_works.jpg", "function": "torture_works",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}}
#  ]}
# ///
