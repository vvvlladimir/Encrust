"""The house style every icon source is held to: see docs/design/ui-icons.md, The rules."""

import re

STAR = "M19 2c.5 2 1 2.5 3 3-2 .5-2.5 1-3 3-.5-2-1-2.5-3-3 2-.5 2.5-1 3-3Z"
OUTLINE = {
    "stroke": "currentColor",
    "stroke-width": "1.5",
    "stroke-linecap": "round",
    "stroke-linejoin": "round",
}
TONE = "0.36"
GRID = 0.5
MARGIN = 2
CORNER, SMALL_CORNER, LARGE_SIDE = 2, 1, 8
DOTS = {1, 1.5}
GEOMETRY = ("d", "x", "y", "width", "height", "rx", "cx", "cy", "r")


def shapes(node):
    """The drawn elements under a node, titles and groups left out."""
    return [child for child in node.iter() if child.tag.endswith(("}path", "}rect", "}circle"))]


def check_grid(shape):
    for key in GEOMETRY:
        for number in re.findall(r"-?(?:\d*\.\d+|\d+)", shape.get(key, "")):
            if float(number) % GRID:
                yield f"{key} has {number}, off the {GRID} grid"


def check_corner(shape):
    if not shape.tag.endswith("}rect"):
        return
    side = min(float(shape.get("width")), float(shape.get("height")))
    corner = float(shape.get("rx", 0))
    wanted = CORNER if side >= LARGE_SIDE else SMALL_CORNER
    if corner not in (wanted, side / 2):
        yield f"a rectangle {side:g} across takes a corner of {wanted}, not {corner:g}"


def check_solids(name, primary):
    """Only dots and the automatic star are solid in an outline."""
    solids = [shape for group in primary if group.get("fill") for shape in shapes(group)]
    solids += [shape for shape in shapes(primary) if shape.get("fill")]
    stars = [shape for shape in solids if shape.get("d") == STAR]
    dots = [shape for shape in solids if float(shape.get("r", 0)) in DOTS]
    if len(stars) + len(dots) != len(solids):
        yield "only the star and dots of radius 1 or 1.5 are solid"
    if len(stars) != name.startswith("auto-"):
        yield "the star stands on every auto- icon, and on no other"


def check(name, groups):
    """Raise with everything the drawing breaks."""
    *tones, primary = groups
    faults = []
    if len(tones) > 1 or any(tone.get("fill-opacity") != TONE for tone in tones):
        faults.append(f"one optional tone of {TONE} goes before the outline")
    if primary.attrib != OUTLINE or any(s.get("stroke-width") for s in shapes(primary)):
        faults.append("the outline is 1.5 wide with round caps and joins")
    for shape in (shape for group in groups for shape in shapes(group)):
        faults += [*check_grid(shape), *check_corner(shape)]
    faults += check_solids(name, primary)
    if faults:
        raise ValueError(f"{name}.svg: " + "; ".join(faults))
