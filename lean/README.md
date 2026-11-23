# BellmanForest (Lean 4 + Mathlib)

Énoncé formel du problème de la forêt de Bellman pour le triangle 80-80-20.

- `EscapeLength L` : un plan de longueur ≤ L sort toujours.
- `bellmanConstant` : la longueur du plus court.
- Prouvé : le chemin de Gibbs est 1-lipschitzien ; s'il échouait, un triangle
  équilatéral de côté 1 tiendrait strictement dans la forêt.
- `sorry` restants :
  - `no_unit_equilateral_inside` — cœur géométrique, serré à exactement 80°
    (à 80,0000002° un triangle équilatéral unité tient) ;
  - `gibbs_conjecture` — le problème ouvert.

```bash
lake exe cache get && lake build
```
