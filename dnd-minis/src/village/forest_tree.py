"""Forest Treetop Village (#314): the modular tree system.

- Great Tree Trunk (#315, `forest_great_trunk`, 2x2): a stack of barked trunk modules. Pieces:
    base    - moss plate with buttress roots, toadstools and stones; a flared trunk foot rising one
              module (SEC = 36 mm) above the plate, so its top joint is at Z_BASE = 38 mm.
    section - one stackable trunk module, SEC tall: a keyed socket underneath, a keyed spigot on top.
              Print as many as wanted; every one is identical.
    crown   - the top cap: a keyed socket underneath, the trunk tapering into five leafy limbs.
  Every trunk module carries one full turn of a spiral stair (ten treads, 36 degrees and 3.6 mm
  apart, each on a 45-degree bracket), so the stair runs on unbroken across the joints, and a raised
  bark collar just under its top joint. The joints sit at set heights (38, 74, 110 ... mm) and are the
  platform sockets: a spigot of radius RJ with one key tab on the +Y side, which fits the trunk
  module above, the crown, or a platform piece in the one orientation that keeps the stair continuous.
- Treetop Platform House (#316, `forest_platform_house`, 3x3): a round plank platform that plugs onto
  any trunk joint, with a round living-wood house on it. Pieces:
    platform - deck (keyed socket under the trunk axis), the trunk rising through the house two
               modules (72 mm) to another spigot, so trunk modules and the crown stack above the roof;
               a hatch in the floor over the top stair tread; curved walls of woven living branches.
    roof     - an oblique cone of overlapping leaf shingles from the eave ring to a collar round the
               trunk; lifts off over the trunk (lift any modules above the roof first).
  The trunk stands TP = 15 mm behind the platform centre, so the floor in front of it clears a 25 mm
  circle. Bridge connector sockets: three pin pairs in the deck rim, at the front and on both sides.
- Sky Bridge (#318, `forest_sky_bridge`, 3x1): a sagging rope-and-plank span between two plank
  connector plates. Each plate has two pins underneath that drop into one connector pin pair of a
  platform deck; the span leaves the deck edge, so two platform houses whose connectors face each other
  stand 135 mm apart (centre to centre) when bridged. Vine handrails with leaves, suspender vines and
  four lanterns on the end posts.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


# ------------------------------------------------------------------ Great Tree Trunk (#315)
def great_trunk():
    """Great Tree Trunk (2x2). Pieces: base, section, crown."""
    return rustmodel.pieces("forest_great_trunk")


def platform_house():
    """Treetop Platform House (3x3). Pieces: platform, roof."""
    return rustmodel.pieces("forest_platform_house")


platform_house.open_view = (("roof",),)
platform_house.open_el = 70.0


# ------------------------------------------------------------------ Sky Bridge (#318)
def sky_bridge():
    """Sky Bridge (3x1). One piece: bridge."""
    return rustmodel.pieces("forest_sky_bridge")


sky_bridge.on_pins = ("bridge",)     # locating pins below the end plates, for the platforms' holes


FOREST_TREE = {
    "forest_great_trunk": ("Great Tree Trunk", (2, 2), great_trunk),
    "forest_platform_house": ("Treetop Platform House", (3, 3), platform_house),
    "forest_sky_bridge": ("Sky Bridge", (3, 1), sky_bridge),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/forest_tree.py",
#  "items": [
#   {"id": "village:forest_great_trunk", "name": "Great Tree Trunk", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/forest_great_trunk.jpg", "function": "great_trunk",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}},
#   {"id": "village:forest_platform_house", "name": "Treetop Platform House", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/forest_platform_house.jpg", "function": "platform_house",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}},
#   {"id": "village:forest_sky_bridge", "name": "Sky Bridge", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/forest_sky_bridge.jpg", "function": "sky_bridge",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}}
#  ]}
# ///
