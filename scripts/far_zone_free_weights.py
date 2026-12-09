"""Far zone, step 2: widen the chord theorem with free weights, then search what is left.

Chord theorem with free weights. At the three rotations of a chord, with weights y20, y120, y220 >= 0 of sum 2,
y20 * scale20 + y120 * scale120 + y220 * scale220 is a weighted sum of the support values in five directions of
the chord frame (90, 190, 250, 290, 350 degrees). The support at 90 degrees is met by every point of the chord
line, so its weight may be split between the two chord contacts in any proportion (split, 1 - split). Summation by
parts over the six contacts, in the order the path meets them, gives
    length >= (sum of weighted scales) / largest partial sum norm,
so a path escaping at the three rotations has length >= 2 as soon as some weights and split make every partial
sum of norm <= 1. Such an order of the six contacts is called good. docs/theoreme-local.md fixes the weights and
the split at one half: 304 good orders. Free weights and split: more.

A path has a good chord when for one edge of its convex hull, some choice of the six contacts (ties allowed,
contacts at one vertex in any order) comes in a good order. This script counts the good orders, then minimises
length / smallest escaping scale over paths with no good chord, reusing far_zone_search.py.

Needs numpy. From the repository root:
  python3 scripts/far_zone_free_weights.py                    good orders + short search
  python3 scripts/far_zone_free_weights.py --full --workers 40 --output far_zone_free.jsonl
  python3 scripts/far_zone_free_weights.py --report far_zone_free.jsonl
"""
import argparse
import functools
import itertools
import json
import math
import multiprocessing

import numpy as np

import far_zone_search as search
import multi_vertex_test as reference

TAN_TEN = math.tan(math.radians(10))
COS_TEN = math.cos(math.radians(10))
LABELS = ("S", "E", "P190", "P250", "P290", "P350")
WEIGHT_GRID = np.linspace(0.0, 2.0, 41)
SPLIT_GRID = np.linspace(0.0, 1.0, 21)
REFINE_EVALUATIONS = 600
REFINE_ABOVE = 1.05
GOOD_NORM = 1.0 + 1e-9
DEFAULT_LEG_WEIGHT = math.sqrt(3) / (math.sqrt(3) + TAN_TEN)
DEFAULT_PARAMETERS = (DEFAULT_LEG_WEIGHT, DEFAULT_LEG_WEIGHT, 0.5)


def unit(heading):
    return np.array([math.cos(math.radians(heading)), math.sin(math.radians(heading))])


def contact_vectors(leg_first, leg_second, split):
    base_weight = 2.0 - leg_first - leg_second
    chord_weight = (leg_first + leg_second) / COS_TEN + 2 * TAN_TEN * base_weight
    return {
        "S": split * chord_weight * unit(90),
        "E": (1 - split) * chord_weight * unit(90),
        "P190": (2 * TAN_TEN * leg_first + base_weight / COS_TEN) * unit(190),
        "P350": (2 * TAN_TEN * leg_second + base_weight / COS_TEN) * unit(350),
        "P290": leg_first / COS_TEN * unit(290),
        "P250": leg_second / COS_TEN * unit(250),
    }


def largest_partial_sum(order, parameters):
    leg_first, leg_second, split = parameters
    if min(leg_first, leg_second) < 0 or leg_first + leg_second > 2 or not 0 <= split <= 1:
        return math.inf
    vectors = contact_vectors(leg_first, leg_second, split)
    partial, largest = np.zeros(2), 0.0
    for label in order[:-1]:
        partial = partial + vectors[label]
        largest = max(largest, float(np.linalg.norm(partial)))
    return largest


def grid_parameters():
    return np.array([
        (leg_first, leg_second, split)
        for leg_first in WEIGHT_GRID
        for leg_second in WEIGHT_GRID
        if leg_first + leg_second <= 2 + 1e-12
        for split in SPLIT_GRID
    ] + [DEFAULT_PARAMETERS])


@functools.cache
def grid_vectors():
    candidates = grid_parameters()
    by_candidate = [contact_vectors(*parameters) for parameters in candidates]
    return candidates, {label: np.array([vectors[label] for vectors in by_candidate]) for label in LABELS}


def best_weights(order):
    candidates, vectors = grid_vectors()
    partial, largest = np.zeros((len(candidates), 2)), np.zeros(len(candidates))
    for label in order[:-1]:
        partial = partial + vectors[label]
        largest = np.maximum(largest, np.linalg.norm(partial, axis=1))
    best = int(np.argmin(largest))
    if largest[best] <= GOOD_NORM or largest[best] > REFINE_ABOVE:
        return float(largest[best]), tuple(candidates[best])
    refined, value = search.nelder_mead(lambda flat: largest_partial_sum(order, flat), candidates[best], REFINE_EVALUATIONS)
    return min((value, tuple(refined)), (float(largest[best]), tuple(candidates[best])))


GOOD_ORDERS = None


def set_good_orders(orders):
    global GOOD_ORDERS
    GOOD_ORDERS = orders


def good_orders():
    if GOOD_ORDERS is None:
        set_good_orders(frozenset(order for order in itertools.permutations(LABELS) if best_weights(order)[0] <= GOOD_NORM))
    return GOOD_ORDERS


def report_orders():
    fixed = sum(largest_partial_sum(order, DEFAULT_PARAMETERS) <= GOOD_NORM for order in itertools.permutations(LABELS))
    values = sorted((best_weights(order)[0], order) for order in itertools.permutations(LABELS))
    good = [order for value, order in values if value <= GOOD_NORM]
    print(f"good orders: {fixed} with the weights of the chord theorem, {len(good)} with free weights and split")
    print("smallest partial-sum bound among the other orders: " + ", ".join(f"{value:.4f} {' '.join(order)}" for value, order in values[len(good):len(good) + 4]))


def vertex_orders(assignment):
    # Contacts at one vertex may be met in any order: the path does not move between them.
    by_vertex = {}
    for label, vertex in zip(LABELS, assignment):
        by_vertex.setdefault(vertex, []).append(label)
    blocks = [by_vertex[vertex] for vertex in sorted(by_vertex)]
    for arrangement in itertools.product(*(itertools.permutations(block) for block in blocks)):
        yield tuple(label for block in arrangement for label in block)


def has_good_chord(points, tolerance=search.SEARCH_TOLERANCE):
    return good_chord(points, tolerance) is not None


def good_chord(points, tolerance=search.SEARCH_TOLERANCE):
    orders = good_orders()
    for axis in search.hull_chord_axes(points):
        on_chord = search.supporting(points, axis, tolerance)
        candidates = [
            on_chord,
            on_chord,
            search.supporting(points, axis + search.BASE_CORNER_TURN, tolerance),
            search.supporting(points, axis + search.APEX_TURN, tolerance),
            search.supporting(points, axis - search.APEX_TURN, tolerance),
            search.supporting(points, axis - search.BASE_CORNER_TURN, tolerance),
        ]
        for assignment in itertools.product(*candidates):
            for order in vertex_orders(assignment):
                if order in orders:
                    return axis, order, dict(zip(LABELS, assignment))
    return None


CHORD_ROTATION_OFFSET = 150.0
LEG_FIRST_ROTATION, BASE_ROTATION, LEG_SECOND_ROTATION = 20.0, 120.0, 220.0
CHECK_SAMPLES = 3000
CHECK_SLACK = 1e-9


def chord_scales(points, axis):
    rotations = np.array([LEG_FIRST_ROTATION, BASE_ROTATION, LEG_SECOND_ROTATION]) + CHORD_ROTATION_OFFSET - axis
    return reference.scales(points, rotations)


def support_in_chord_frame(points, axis, heading):
    return float((points @ unit(axis - 90.0 + heading)).max())


def check_five_supports(points, axis):
    support = functools.partial(support_in_chord_frame, points, axis)
    leg_first = 2 * TAN_TEN * support(190) + (support(90) + support(290)) / COS_TEN
    base = 2 * TAN_TEN * support(90) + (support(190) + support(350)) / COS_TEN
    leg_second = 2 * TAN_TEN * support(350) + (support(90) + support(250)) / COS_TEN
    assert np.allclose(chord_scales(points, axis), [leg_first, base, leg_second], atol=1e-12)


def check_free_weight_bound(generator):
    # Independent of the five-support bookkeeping: scales from multi_vertex_test, weights and bound from the order.
    checked, slack = 0, math.inf
    for sample in range(CHECK_SAMPLES):
        family = list(search.STARTS)[sample % len(search.STARTS)]
        points = search.STARTS[family](int(generator.integers(3, 21)), generator)
        witness = good_chord(points, search.STRICT_TOLERANCE)
        if witness is None:
            continue
        axis, order, _ = witness
        check_five_supports(points, axis)
        bound, (leg_first, leg_second, split) = best_weights(order)
        weights = np.array([leg_first, 2.0 - leg_first - leg_second, leg_second])
        certified = float(weights @ chord_scales(points, axis)) / bound
        margin = reference.path_length(points) - certified
        assert margin >= -CHECK_SLACK, (points.tolist(), axis, order, margin)
        checked, slack = checked + 1, min(slack, margin)
    print(f"length >= weighted chord scales / bound on {checked} paths with a good chord, smallest margin {slack:.2e}")


def penalized_ratio(points):
    length = reference.path_length(points)
    if length < search.SHORTEST_PATH or has_good_chord(points):
        return math.inf
    return reference.ratio_over_all_rotations(points)


def run_start(task):
    family, vertex_count, seed, budget = task
    generator = np.random.default_rng([search.RANDOM_SEED, 7, list(search.STARTS).index(family), vertex_count, seed])
    start, escape_attempts = search.escape(search.STARTS[family](vertex_count, generator), generator, penalized_ratio)
    record = {"family": family, "vertex_count": vertex_count, "seed": seed, "escape_attempts": escape_attempts}
    if start is None:
        return {**record, "ratio": None, "points": None}
    best_points, best_ratio = start, penalized_ratio(start)
    for hop in range(budget.hops):
        kicked = best_points if hop == 0 else best_points + search.KICK_SIZE * generator.normal(size=best_points.shape)
        descended, _ = search.descend(kicked, generator, budget.descent_rounds, penalized_ratio)
        points, ratio = search.polish(descended, budget.polish_evaluations, penalized_ratio)
        if ratio < best_ratio:
            best_points, best_ratio = points, ratio
    return {**record, "ratio": best_ratio, "points": best_points.tolist()}


def report(records):
    finished = sorted((record for record in records if record["ratio"] is not None), key=lambda record: record["ratio"])
    by_family = {}
    for record in finished:
        by_family.setdefault(record["family"], record)
    stuck = sum(record["ratio"] is None for record in records)
    print(f"{len(finished)} runs, {stuck} starts never left the paths with a good chord")
    for family, record in sorted(by_family.items(), key=lambda item: item[1]["ratio"]):
        points = np.array(record["points"])
        assert not has_good_chord(points), record
        print(
            f"{family}: best {record['ratio']:.6f} ({record['vertex_count']} vertices),"
            f" admissible chord of the fixed theorem: {search.has_admissible_chord(points)},"
            f" no-good-chord distance {search.distance_to_admissibility(points):.0e} (fixed-theorem ladder)"
        )
    if finished:
        print("best vertices " + json.dumps([[round(value, 6) for value in point] for point in finished[0]["points"]]))
        if finished[0]["ratio"] < search.GIBBS_LENGTH:
            print("BELOW 2: candidate counterexample, check it by hand")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--full", action="store_true")
    parser.add_argument("--workers", type=int, default=1)
    parser.add_argument("--seeds", type=int, default=search.FULL_SEEDS)
    parser.add_argument("--output")
    parser.add_argument("--report")
    arguments = parser.parse_args()
    if arguments.report:
        with open(arguments.report) as source:
            report([json.loads(line) for line in source])
        return
    report_orders()
    assert has_good_chord(search.GIBBS_PATH)
    check_free_weight_bound(np.random.default_rng(search.RANDOM_SEED))
    if arguments.full:
        work = search.tasks(search.VERTEX_COUNTS, arguments.seeds, search.FULL_BUDGET, ())
    else:
        work = search.tasks(search.SHORT_VERTEX_COUNTS, search.SHORT_SEEDS, search.SHORT_BUDGET, ())
    records = []
    output = open(arguments.output, "w") if arguments.output else None
    with multiprocessing.Pool(arguments.workers, initializer=set_good_orders, initargs=(good_orders(),)) as pool:
        for record in pool.imap_unordered(run_start, work):
            records.append(record)
            if output:
                output.write(json.dumps(record) + "\n")
                output.flush()
    if output:
        output.close()
    report(records)


if __name__ == "__main__":
    main()
