"""Turn a proof tree exported by `bellman-cli certificate --out` into Lean.

Only the placements a node branches on are kept, renumbered in order of
first use. Each branching node becomes its own definition, emitted before
its parents, so no Lean term grows beyond one node and its closed children.

The kernel checks integers much faster than rationals: exit half-planes are
scaled to integer coefficients once per placement, and multipliers become
natural numbers over a common scale. Every certificate is re-checked here in
exact arithmetic, as Lean will, before being written.

Usage: python3 gen_proof_tree.py tree.json name > BellmanForest/Trees/Name.lean
"""

import json
import math
import sys
from fractions import Fraction

GIBBS_HEIGHT = Fraction(2835640909, 1000000000)
EDGE_COUNT = 3
# Decimal digits of precision kept by the multipliers beyond the plane scales.
MULTIPLIER_DIGITS = 18


def rational(value):
    value = Fraction(value)
    if value.denominator == 1:
        return f"({value.numerator} : ℚ)"
    return f"({value.numerator} / {value.denominator} : ℚ)"


def real_literal(value):
    if value.denominator == 1:
        return f"({value.numerator} : ℝ)"
    return f"(({value.numerator} : ℝ) / {value.denominator})"


def children_of(visits, placement):
    for position in range(len(visits) + 1):
        for edge in range(EDGE_COUNT):
            child = list(visits)
            child.insert(position, (placement, edge))
            yield tuple(child)


def exit_planes(height, placement):
    """Exit half-planes `(nx, ny, offset)` in the path frame, as Lean's `exitPlane`."""
    px, py = (Fraction(value) for value in placement["start"])
    ux, uy = (Fraction(value) for value in placement["direction"])
    world = [(Fraction(0), Fraction(-1), Fraction(0)),
             (2 * height, Fraction(1), height),
             (-2 * height, Fraction(1), height)]
    return [(ux * nx + uy * ny, ux * ny - uy * nx, offset - (nx * px + ny * py))
            for nx, ny, offset in world]


def scaled(plane):
    """Positive factor and integer plane it turns `plane` into."""
    factor = math.lcm(*(value.denominator for value in plane))
    return factor, tuple(int(value * factor) for value in plane)


def certificate_value(scale, planes, multipliers):
    """Lean's `certFold`: the value `Σ m·c`, or None when infeasible."""
    sx = sy = value = 0
    for (nx, ny, offset), multiplier in zip(reversed(planes), reversed(multipliers)):
        sx += multiplier * nx
        sy += multiplier * ny
        if sx * sx + sy * sy > scale * scale:
            return None
        value += multiplier * offset
    return value


class Emitter:
    def __init__(self, tree, name):
        self.name = name
        self.nodes = {tuple(map(tuple, node["visits"])): node for node in tree["nodes"]}
        self.target = Fraction(tree["target"])
        self.exits = [[scaled(plane) for plane in exit_planes(GIBBS_HEIGHT, placement)]
                      for placement in tree["placements"]]
        largest_factor = max(factor for exits in self.exits for factor, _ in exits)
        self.scale = 10 ** (len(str(largest_factor)) + MULTIPLIER_DIGITS)
        self.renumber = {}
        self.definitions = []

    def integer_multipliers(self, visits, multipliers):
        planes = []
        integers = []
        for (placement, edge), multiplier in zip(visits, multipliers):
            factor, plane = self.exits[placement][edge]
            planes.append(plane)
            integers.append(Fraction(multiplier) * self.scale // factor)
        value = certificate_value(self.scale, planes, integers)
        if value is None or self.target.numerator * self.scale > self.target.denominator * value:
            sys.exit(f"certificate of {visits} fails after scaling")
        return integers

    def placement_index(self, placement):
        return self.renumber.setdefault(placement, len(self.renumber))

    def term(self, visits):
        """Lean term of the node of `visits`, emitting definitions as needed."""
        node = self.nodes[visits]
        if "branch" not in node:
            integers = self.integer_multipliers(visits, node["multipliers"])
            return ".closed [" + ", ".join(str(value) for value in integers) + "]"
        placement = node["branch"]
        index = self.placement_index(placement)
        children = [self.term(child) for child in children_of(visits, placement)]
        definition = f"{self.name}Node{len(self.definitions)}"
        body = ",\n    ".join(children)
        self.definitions.append(
            f"noncomputable def {definition} : Node := .branch {index} [\n    {body}]"
        )
        return definition


def main(path, name):
    with open(path) as source:
        tree = json.load(source)
    if Fraction(tree["height"]) != GIBBS_HEIGHT:
        sys.exit(f"height {tree['height']} differs from gibbsHeight")
    sys.setrecursionlimit(100_000)
    emitter = Emitter(tree, name)
    root = emitter.term(())
    target = Fraction(tree["target"])
    used = sorted(emitter.renumber, key=emitter.renumber.get)

    lines = [
        "import BellmanForest.ProofTree",
        "",
        f"/-! Generated by `scripts/gen_proof_tree.py`: lower bound {float(target)},",
        f"{len(tree['nodes'])} nodes, {len(used)} placements. -/",
        "",
        "-- Checked by the kernel only: no executable code, no linting needed.",
        "set_option linter.all false",
        "",
        "namespace BellmanForest",
        "",
    ]
    for definition in emitter.definitions:
        lines += [definition, ""]
    lines += [
        f"noncomputable def {name} : Tree where",
        "  height := gibbsHeight",
        f"  target := {rational(target)}",
        "  placements := [",
    ]
    for index, placement_index in enumerate(used):
        placement = tree["placements"][placement_index]
        fields = ", ".join(rational(value) for value in placement["start"] + placement["direction"])
        separator = "," if index + 1 < len(used) else ""
        lines.append(f"    ⟨{fields}⟩{separator}")
    lines.append("  ]")
    lines.append("  exits := [")
    for index, placement_index in enumerate(used):
        planes = ", ".join(f"({factor}, ⟨{nx}, {ny}, {offset}⟩)"
                           for factor, (nx, ny, offset) in emitter.exits[placement_index])
        separator = "," if index + 1 < len(used) else ""
        lines.append(f"    [{planes}]{separator}")
    lines += [
        "  ]",
        f"  scale := {emitter.scale}",
        f"  root := {root}",
        "",
        f"theorem {name}_checked : {name}.check = true := by decide +kernel",
        "",
        f"theorem {name}_bound : {real_literal(target)} ≤ bellmanConstant := by",
        f"  have bound := {name}.target_le_bellmanConstant {name}_checked gibbsHeight_le",
        f"  rw [show {name}.target = {rational(target)} from rfl,",
        f"    show (({rational(target)} : ℚ) : ℝ) = {real_literal(target)} by norm_num] at bound",
        "  exact bound",
        "",
        f"#print axioms {name}_bound",
        "",
        "end BellmanForest",
        "",
    ]
    print("\n".join(lines))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
