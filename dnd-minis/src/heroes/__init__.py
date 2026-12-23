"""Race x class hero figures (#1320): every first-party playable species with every class.

A figure is composed from a race kit (`heroes/races/<race>.py`: proportions, head, ears/horns, skin,
feet, tail/wings/shell/extra limbs) and a class kit (`heroes/classes/<class>.py`: stance, outfit and
armour, weapons and gear, headgear preference). `heroes/compose.py` builds one combination;
`build_heroes.py` builds, validates and renders keys `<race>_<class>`.

Conventions follow the rest of the detail kit: millimetres, Z up, the figure faces -Y, x > 0 is the
figure's left side (its right hand is at -X).
"""
