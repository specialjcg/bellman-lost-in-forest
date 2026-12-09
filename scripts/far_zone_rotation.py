"""Far zone, step 7: the rotation argument, every hull has a good chord, for any number of corners.

Lemma (orders). If P250 or P290 lies strictly between S' and E' in the order of the six contacts, the order is good:
these 360 orders are all among the 432 good orders of far_zone_free_weights (32 of them tight, M* = 1, the others
M* <= 0.9518).

Lemma (rotation). Let c(phi) be the hull corner whose normal cone contains the direction phi, t its visit time.
If no cone is 160 degrees wide or more, c(phi) != c(phi + 160) and the sign of t(c(phi)) - t(c(phi + 160)) can only
change when one of the two corners jumps:
  - c(phi) jumps across edge e (phi = nu_e): c(phi + 160) is the P250 of e, the sign changes iff P250 is visited
    between the ends of e;
  - c(phi + 160) jumps across edge e (phi + 160 = nu_e): c(phi) = c(nu_e + 200) is the P290 of e, same.
If no edge had P250 or P290 between its ends, t(c(phi)) < t(c(phi + 160)) for every phi (or > for every phi), and
nine steps of 160 degrees (1440 = 4 x 360) give t(c(phi)) < t(c(phi)). If a cone [nu, nu'] is 160 degrees wide or
more, the edge entering it (normal nu) has P250 = its own end E': the tie lets P250 sit just inside [S', E'].

This script checks both lemmas numerically: the order lemma on the 720 orders, the rotation lemma on every exact type
up to --corners and on random alcoves up to --random-corners.

From the repository root:
  python3 scripts/far_zone_rotation.py --corners 3 4 5 6 --random-corners 10 20 40 --workers 4
"""
import argparse
import collections
import itertools
import multiprocessing

import numpy as np

import far_zone_contraction as contraction
import far_zone_exact_types as exact
import far_zone_free_weights as free

FAR_SLOTS = (3, 4)
WIDE_CONE_UNITS = 8
RANDOM_POLYGONS = 300
RANDOM_VISITS = 200


def far_support_between(order):
    ends = sorted((order.index("S"), order.index("E")))
    return any(ends[0] < order.index(label) < ends[1] for label in ("P250", "P290"))


def check_order_lemma(good):
    orders = [order for order in itertools.permutations(free.LABELS) if far_support_between(order)]
    assert all(order in good for order in orders)
    values = sorted(free.best_weights(order)[0] for order in orders)
    tight = sum(value > 1 - 1e-9 for value in values)
    print(f"order lemma: {len(orders)} orders with P250 or P290 between the chord ends, all good;"
          f" {tight} tight (M* = 1), the others M* <= {max(value for value in values if value <= 1 - 1e-9):.4f}")


def edge_has_far_between(contact, rank):
    low, high = sorted((rank[contact[0]], rank[contact[1]]))
    return any(low < rank[contact[slot]] < high for slot in FAR_SLOTS)


def classify(normals, contacts, rank, stats):
    stats["pairs"] += 1
    if any(edge_has_far_between(contact, rank) for contact in contacts):
        return
    corner_count = len(normals)
    full_turn = exact.TURN_UNITS * corner_count
    wide = [corner for corner in range(corner_count) if (normals[corner] - normals[corner - 1]) % full_turn >= WIDE_CONE_UNITS * corner_count]
    entering = [contacts[(corner - 1) % corner_count] for corner in wide]
    if not entering:
        stats["ROTATION LEMMA FAILS"] += 1
        return
    assert all(contact[3] == contact[1] for contact in entering)
    good = any(exact.contacts_are_good(tuple(rank[corner] for corner in contact)) for contact in entering)
    stats["wide cone, entering edge good" if good else "WIDE CONE, ENTERING EDGE BAD"] += 1


def check_type(task):
    normals, corner_count = task
    contacts = exact.edge_contacts(normals)
    stats = collections.Counter()
    for visit in itertools.permutations(range(corner_count)):
        rank = [0] * corner_count
        for position, corner in enumerate(visit):
            rank[corner] = position
        classify(normals, contacts, rank, stats)
    return stats


def check_random(task):
    corner_count, seed = task
    generator = np.random.default_rng(seed)
    normals = contraction.random_alcove(corner_count, generator)
    contacts = exact.edge_contacts(normals)
    stats = collections.Counter()
    for sample in range(RANDOM_VISITS):
        classify(normals, contacts, [int(value) for value in generator.permutation(corner_count)], stats)
    return stats


def report(label, stats):
    print(f"{label}: " + ", ".join(f"{key} {value}" for key, value in sorted(stats.items())), flush=True)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--corners", type=int, nargs="*", default=(3, 4, 5))
    parser.add_argument("--random-corners", type=int, nargs="*", default=(10, 20))
    parser.add_argument("--workers", type=int, default=1)
    arguments = parser.parse_args()
    good = free.good_orders()
    check_order_lemma(good)
    with multiprocessing.Pool(arguments.workers, initializer=free.set_good_orders, initargs=(good,)) as pool:
        for corner_count in arguments.corners:
            stats = collections.Counter()
            tasks = [(normals, corner_count) for normals in contraction.type_representatives(corner_count)]
            for part in pool.imap_unordered(check_type, tasks, chunksize=4):
                stats.update(part)
            report(f"{corner_count} corners, every type and visiting order", stats)
        for corner_count in arguments.random_corners:
            stats = collections.Counter()
            tasks = [(corner_count, [corner_count, 5, index]) for index in range(RANDOM_POLYGONS)]
            for part in pool.imap_unordered(check_random, tasks):
                stats.update(part)
            report(f"{corner_count} corners, {RANDOM_POLYGONS} random hulls x {RANDOM_VISITS} orders", stats)


if __name__ == "__main__":
    main()
