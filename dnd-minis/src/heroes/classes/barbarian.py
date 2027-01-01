"""Barbarian: a muscular warrior in a wide, aggressive stance (left foot forward), a double-bitted greataxe
raised overhead in both hands mid-swing, the left hand low near the butt, the right hand above it, the
head poised to come down (re-authored from the Half-Orc Barbarian detail pass, #25, on the shared skeleton
so it fits any race; tusks, mohawks, fur and scales come from the race).

Bare, modelled torso: pectoral masses with a lower border and a sternal furrow, serratus fingers, obliques,
a rectus abdominis cut by three tendinous grooves and the linea alba, lats, scapulae, erector spinae and a
spinal furrow; muscled bare arms and legs with veins over the forearms and biceps; groove scars across the
chest, the right upper arm and the left thigh. A fur loincloth (front, back and side flaps of hide with
ragged hems and strand fur) on a broad belt with a skull buckle; a fur mantle over the left shoulder (a pelt
dome over the deltoid hanging fore and aft, a dangling paw with three claws on the chest) held by a strap
across the chest to the right hip; leather wraps spiralling round both forearms; hide boots with crossed
bindings and rolled cuffs. Greataxe: two crescent blades with ground bevels and nicks, an oval socket with
forged lips, riveted langets, a long spiral leather grip and an iron ferrule. Rocky base.
"""
from heroes.core import ClassKit


class Barbarian(ClassKit):
    KEY = "barbarian"
    NAME = "Barbarian"
    RUST = True  # dnd-models/src/heroes/classes/barbarian.rs
    TAGS = {"role": "barbarian", "weapons": ["greataxe"], "gear": ["belt", "forearm wraps", "fur mantle"], "armor": "hide",
            "features": ["scars", "loincloth", "boots", "muscular", "bare chest"], "pose": "mid-swing"}


KIT = Barbarian()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/barbarian.py", "class": {"key": "barbarian", "name": "Barbarian"}}
# ///
