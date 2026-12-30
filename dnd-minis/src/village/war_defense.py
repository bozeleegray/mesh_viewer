"""Goblinoid War Camp (#189), batch 7: the defences of the camp. Modeled in Rust on the set kit kits::war; the parts of this
batch are in kits::war_defense (dnd-models).

`war_gate`              - Spiked War Gate (#207, 3x1): two plank towers with archers' decks at 28 and 36 mm, banners and
                          skulls, a giant horned skull over the opening, and on it a stork's nest with two chicks
                          and a goblin sentry, whom the stork feeds a frog. Pieces: `gate`, and `leaf_left` and `leaf_right`,
                          which turn on a pin and in a ring and stand ajar.
`war_spike_wall`        - Spike Wall, straight (#208, 2x1): pointed logs and a bay of planks on a mud bank, ditch, outward
                          stakes, fire-step; a goblin angler on top. Pieces: `wall`, and `clip` for one joint.
`war_spike_wall_corner` - Outer corner (1x1), joints at +X and +Y; a sentry asleep. Piece: `wall`.
`war_spike_wall_breach` - Breached module (2x1): broken logs, a ramp of mud, a door on its own. Pieces: `wall`,
                          `clip`.
`war_watchtower`        - Rickety Watchtower (#209, 2x2): leans 8 degrees on two shores; decks at 36 and 68 mm, ladders, a
                          hoist on which a pig has pulled a goblin up, an alarm gong. Pieces: `base`, and `top`,
                          the upper deck.

Joint of gate and walls: a half dog-bone socket (vkit_join defaults) at each end of the fire-step, 8 mm up, at y = 2.4.

Frame: front = -Y (the outer side), z up. Units mm."""
from detailkit import rustmodel


def gate():
    """Spiked War Gate (3x1): two crooked plank towers with archers' decks, and between them an opening under a log with a giant
    horned skull. A stork has built its nest between the horns. The goblin sentry who went up to throw it out now sits in the
    nest between two chicks, its eyes shut and its teeth together, while the stork holds a frog to its nose. FDM builds have
    fewer and thicker fingers. Pieces: gate, leaf_left, leaf_right (the leaves turn)."""
    return rustmodel.pieces("war_gate")


def spike_wall():
    """Spike Wall, straight (2x1): the sentry sits on a folded sack on top of the planks and fishes. Its hook has caught the
    horned skull on the outside of the same wall, and it pulls with all its might. A pail on the step holds a boot.
    Pieces: wall, clip."""
    return rustmodel.pieces("war_spike_wall")


def spike_wall_corner():
    """Spike Wall, outer corner (1x1): the sentry snores in the corner behind the logs. Its watch has lasted so long that
    toadstools grow on it and a snail crosses its head. Piece: wall."""
    return rustmodel.pieces("war_spike_wall_corner")


def spike_wall_breach():
    """Spike Wall, breached (2x1): a locked door stands alone in the breach. The doorkeeper pushes against it to keep it
    shut; one hen has walked round it, another sits on the lintel. Pieces: wall, clip."""
    return rustmodel.pieces("war_spike_wall_breach")


def watchtower():
    """Rickety Watchtower (2x2): four stolen beams lean 8 degrees to the right on two shores, with walls of scrap, two decks,
    ladders, an alarm gong and a mast. The goblins wanted to hoist a stolen pig. The pig is heavier than the goblin at the
    other end of the rope, so the goblin went up: it hangs under the pulley and kicks. The pig eats the apples from a
    tipped bucket, and the lookout on the lower deck points and laughs. FDM builds have a thicker rope.
    Pieces: base, top (the upper deck, lifts off)."""
    return rustmodel.pieces("war_watchtower")


gate.open_view = ((), ("leaf_left", "leaf_right"))
spike_wall.open_view = spike_wall_corner.open_view = spike_wall_breach.open_view = ((),)
watchtower.open_view = (("top",),)


WAR_DEFENSE = {
    "war_gate": ("Spiked War Gate", (3, 1), gate),
    "war_spike_wall": ("Spike Wall: Straight", (2, 1), spike_wall),
    "war_spike_wall_corner": ("Spike Wall: Corner", (1, 1), spike_wall_corner),
    "war_spike_wall_breach": ("Spike Wall: Breached", (2, 1), spike_wall_breach),
    "war_watchtower": ("Rickety Watchtower", (2, 2), watchtower),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/war_defense.py",
#  "items": [
#   {"id": "village:war_gate", "name": "Spiked War Gate", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "gate",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}},
#   {"id": "village:war_spike_wall", "name": "Spike Wall: Straight", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "spike_wall",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}},
#   {"id": "village:war_spike_wall_breach", "name": "Spike Wall: Breached", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "spike_wall_breach",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}},
#   {"id": "village:war_spike_wall_corner", "name": "Spike Wall: Corner", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "spike_wall_corner",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}},
#   {"id": "village:war_watchtower", "name": "Rickety Watchtower", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "watchtower",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}}
#  ]}
# ///
