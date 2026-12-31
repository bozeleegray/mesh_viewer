"""Steppe Nomad Camp (#162), batch 7: the camp's defences, built on the set kit (dnd-models/src/kits/steppe_camp.rs).

  steppe_eagle_tower   Eagle Lookout (#188, 1x1): four leaning legs with lashed cross-braces carry a plank
                       deck 32 mm up, with a ladder on the front. The corners of the deck hold the posts, so a
                       25 mm base fits on it: over the front posts, down, and back under the screen. Between the tall back posts hang a felt wind screen
                       and a perch bar with a hooded hunting eagle; a signal horn hangs from the bar and a
                       mast lashed to it carries a horsehair tassel and two streamers; a quiver hangs on a front post.
                       A saddle, a bedroll and a rope coil lie under the deck. Three jerboas play blind man's
                       buff with the eagle: one tickles it under the beak with its tail, one giggles with a
                       feather behind its ears, one pulls the jess like a bell rope. Pieces: tower.
  steppe_stake_wall          Stake Wall (#187, 2x1), straight module: leaning stakes lashed to two rails on an earth bank,
                       hides on the outside, a step 7 mm up behind it. A beaver family fells it: one stake is gnawed
                       to an hourglass, the next lies on the short stakes, a kit has its teeth in the rail.
                       Pieces: wall, clip.
  steppe_stake_wall_corner   Outer corner (1x1), joints at +X and +Y, a horse skull on the corner stake. Piece: wall.
  steppe_stake_wall_gate     Gate (2x1): 26 mm wide and 33 mm high under the lintel, two hide-covered leaves standing
                       open, and a log barrier with crossed stakes that lifts out. Pieces: gate, barrier.

Joint of the stake wall: one half dog-bone socket per end (vkit_join defaults) in the step, at y = 3.4.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def eagle_tower():
    """Eagle Lookout (1x1): three jerboas play blind man's buff with the hooded eagle. One piece."""
    return rustmodel.pieces("steppe_eagle_tower")



def stake_wall():
    return rustmodel.pieces("steppe_stake_wall")


def stake_wall_corner():
    return rustmodel.pieces("steppe_stake_wall_corner")


def stake_wall_gate():
    return rustmodel.pieces("steppe_stake_wall_gate")


STEPPE_DEFENSE = {
    "steppe_eagle_tower": ("Eagle Lookout", (1, 1), eagle_tower),
    "steppe_stake_wall": ("Stake Wall: Straight", (2, 1), stake_wall),
    "steppe_stake_wall_corner": ("Stake Wall: Corner", (1, 1), stake_wall_corner),
    "steppe_stake_wall_gate": ("Stake Wall: Gate", (2, 1), stake_wall_gate),
}

eagle_tower.open_view = ((),)
eagle_tower.open_el = 40.0
stake_wall.open_view = ((),)
stake_wall_corner.open_view = ((),)
stake_wall_gate.open_view = ((), ("barrier",))


# /// mesh_viewer
# {"path": "dnd-minis/src/village/steppe_defense.py",
#  "items": [
#   {"id": "village:steppe_eagle_tower", "name": "Eagle Lookout", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "eagle_tower",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_stake_wall", "name": "Stake Wall: Straight", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "stake_wall",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_stake_wall_corner", "name": "Stake Wall: Corner", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "stake_wall_corner",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_stake_wall_gate", "name": "Stake Wall: Gate", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "stake_wall_gate",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}}
#  ]}
# ///
