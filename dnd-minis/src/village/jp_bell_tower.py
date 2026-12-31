"""Japan-Inspired Village (#230): Temple Bell Tower (#243, `jp_bell_tower`, 1x1).

An open bell pavilion: four splayed timber posts rise from a stone platform with a flight of stone
steps, braced by two levels of penetrating tie beams and capped by a tie-beam ring that seats a tiled
hip-and-gable roof (curved roof kit, village_hip::hip_roof, #136). A bronze bell hangs from a crossbeam
resting in notches in the ring, with a log striker slung on two ropes. Three pieces: the base (with
platform and posts), the bell with its crossbeam, and the roof. Detail pass: bell ribs and bosses, striker
bindings, platform coping, bracket blocks, an offering box, a water basin and a signboard.
Original design; not a copy of a specific building.

Second detail pass (#2819), after the legend of Dojo-ji: Kiyohime, by now a serpent up to the neck, has wound round a post
and looks for the runaway monk in the offering box. He is in the bell right behind her, and his legs hang out of it; one of
his clogs has dropped off, and the temple cat, a paw raised, beckons her over."""
from detailkit import rustmodel


def jp_bell_tower():
    return rustmodel.pieces("jp_bell_tower")


jp_bell_tower.open_view = (("roof",), ("roof", "bell"))

JP_BELL_TOWER = {
    "jp_bell_tower": ("Temple Bell Tower", (1, 1), jp_bell_tower),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_bell_tower.py",
#  "items": [
#   {"id": "village:jp_bell_tower", "name": "Temple Bell Tower", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "jp_bell_tower",
#    "tags": {
#     "environment": ["temple", "urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
