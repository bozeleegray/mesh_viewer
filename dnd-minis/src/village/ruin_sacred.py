"""Fallen City and Sewers (#211), batch 3: Fallen Temple (#216), Broken Statue Plaza (#217) and Plundered Tomb
Row (#218). Three places of one forgotten cult: the sign of its god, a weeping eye in a ring (`eye`), is on the
temple's pediment and statue plinth, on the plinth of the colossus and on the tombs. Shared parts: kits::ruin (dnd-models).

`ruin_fallen_temple` (3x3) - one print:
    temple  - a podium with three front steps. Porch of four columns: two whole ones still carry a piece of the
              architrave, one is broken off, one is a stump; four more columns inside, one of them fallen in
              drums. Cella walls high at the back left, stepping down to one course on the right. In the nave a round
              offering well with old gifts at the bottom, fed by a groove from the plinth of a headless robed
              statue that holds a bowl. The pediment lies on the steps in two fragments.
`ruin_statue_plaza` (2x2) - one print, solid scenery:
    plaza   - radial paving around a moulded plinth with an inscription in invented marks. The sandaled feet of
              a colossus stand on it, broken off at the ankles; head, hand and a piece of the shin lie on the
              ground. A dry round basin full of weeds.
`ruin_necropolis` (3x1) - two prints:
    tombs   - left: stepped-roof tomb with a door slab that robbers have smashed at the foot. Middle: open tomb with
              a 30 mm doorway; inside, a sarcophagus with the lid pushed aside and a shelf of urns. Right: collapsed
              tomb with its burial niches laid open. In front: spade, pick, crowbar, lantern, rope, sack,
              bones and broken urns.
    roof    - gabled slab roof of the middle tomb; it lifts off.

Frame: front = -Y, z up."""

from detailkit import rustmodel


def fallen_temple():
    return rustmodel.pieces("ruin_fallen_temple")


fallen_temple.open_view = ((),)


def statue_plaza():
    return rustmodel.pieces("ruin_statue_plaza")


statue_plaza.open_view = ((),)
statue_plaza.open_el = 40.0


def necropolis():
    return rustmodel.pieces("ruin_necropolis")


necropolis.open_view = (("roof",),)
necropolis.open_el = 48.0


RUIN_SACRED = {
    "ruin_fallen_temple": ("Fallen Temple", (3, 3), fallen_temple),
    "ruin_statue_plaza": ("Broken Statue Plaza", (2, 2), statue_plaza),
    "ruin_necropolis": ("Plundered Tomb Row", (3, 1), necropolis),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ruin_sacred.py",
#  "items": [
#   {"id": "village:ruin_fallen_temple", "name": "Fallen Temple", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "fallen_temple",
#    "tags": {
#     "environment": ["ruins", "sewer", "temple"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_necropolis", "name": "Plundered Tomb Row", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "necropolis",
#    "tags": {
#     "environment": ["ruins", "sewer", "tomb"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_statue_plaza", "name": "Broken Statue Plaza", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "statue_plaza",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}}
#  ]}
# ///
