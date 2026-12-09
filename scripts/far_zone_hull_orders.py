"""Far zone, step 4: the good chord only depends on the hull and the order the path visits its corners.

Every contact of a chord (its two ends and the four supports) is a corner of the convex hull of the path. For a
path in general position each corner is visited once, so whether the path has a good chord only depends on the
hull polygon and on the permutation giving the order of visit of its corners. This script draws convex polygons
(regular, random, thin, with near-parallel edges), tries every visiting order, and reports the largest badness
(far_zone_badness.py). Badness <= 1 for all of them means: every path whose hull has these corners has a good
chord, hence length >= 2 if it escapes.

From the repository root:
  python3 scripts/far_zone_hull_orders.py
  python3 scripts/far_zone_hull_orders.py --polygons 2000 --corners 4 5 6 7 --workers 40
"""
import argparse
import itertools
import json
import math
import multiprocessing

import numpy as np

import far_zone_badness as badness_module
import far_zone_search as search

GOOD_NORM = badness_module.GOOD_NORM


def convex_polygon(corner_count, generator):
    shape = generator.integers(4)
    if shape == 0:
        headings = np.sort(generator.uniform(0, 2 * math.pi, corner_count))
    elif shape == 1:
        headings = np.linspace(0, 2 * math.pi, corner_count, endpoint=False) + generator.normal(0, 0.15, corner_count)
    elif shape == 2:
        headings = np.sort(np.concatenate([generator.normal(0, 0.3, corner_count // 2), generator.normal(math.pi, 0.3, corner_count - corner_count // 2)]))
    else:
        headings = np.sort(generator.uniform(0, 2 * math.pi, corner_count))
    points = np.column_stack([np.cos(headings), np.sin(headings)])
    stretch = np.diag([1.0, generator.uniform(0.05, 1.0)]) if shape >= 2 else np.eye(2)
    turn = generator.uniform(0, 2 * math.pi)
    rotation = np.array([[math.cos(turn), -math.sin(turn)], [math.sin(turn), math.cos(turn)]])
    return points @ stretch @ rotation.T


EXHAUSTIVE_UP_TO = 7
SAMPLED_VISITS = 3000


def visiting_orders(corner_count, generator):
    if corner_count > EXHAUSTIVE_UP_TO:
        for sample in range(SAMPLED_VISITS):
            yield tuple(generator.permutation(corner_count))
        return
    for permutation in itertools.permutations(range(1, corner_count)):
        visit = (0, *permutation)
        if visit[1] < visit[-1]:
            yield visit


def worst_orders(task):
    index, corner_count = task
    generator = np.random.default_rng([search.RANDOM_SEED, 41, corner_count, index])
    polygon = convex_polygon(corner_count, generator)
    if len(search.hull_chord_axes(polygon)) != corner_count:
        return None
    worst = (-math.inf, None)
    for visit in visiting_orders(corner_count, generator):
        value = badness_module.badness(polygon[list(visit)])
        worst = max(worst, (value, visit), key=lambda entry: entry[0])
    return worst[0], worst[1], polygon.tolist()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--polygons", type=int, default=200)
    parser.add_argument("--corners", type=int, nargs="+", default=(4, 5, 6))
    parser.add_argument("--workers", type=int, default=1)
    arguments = parser.parse_args()
    badness_module.order_bounds()
    with multiprocessing.Pool(arguments.workers) as pool:
        for corner_count in arguments.corners:
            tasks = [(index, corner_count) for index in range(arguments.polygons)]
            results = [result for result in pool.imap_unordered(worst_orders, tasks) if result is not None]
            results.sort(key=lambda entry: -entry[0])
            above = [entry for entry in results if entry[0] > GOOD_NORM]
            print(f"{corner_count} corners: {len(results)} polygons x visiting orders (all up to {EXHAUSTIVE_UP_TO} corners, {SAMPLED_VISITS} sampled above), largest badness {results[0][0]:.6f}, {len(above)} polygons with an order without good chord")
            for value, visit, polygon in above[:3]:
                print(f"  badness {value:.6f}, visit {visit}, corners " + json.dumps([[round(coordinate, 6) for coordinate in point] for point in polygon]))


if __name__ == "__main__":
    main()
