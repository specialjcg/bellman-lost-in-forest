# BellmanForest (Lean 4 + Mathlib)

Énoncé formel du problème de la forêt de Bellman pour le triangle 80-80-20.

- `EscapeLength L` : un plan de longueur ≤ L sort toujours.
- `bellmanConstant` : la longueur du plus court.
- **Prouvé** (axiomes standard seulement) : le plan de Gibbs sort toujours,
  donc `bellmanConstant ≤ 2`. Cœur : aucun triangle équilatéral de côté 1 ne
  tient strictement dans la forêt (`no_unit_equilateral_inside`). C'est serré à
  exactement 80° : 10 arcs d'orientation, sur chacun une combinaison des
  contraintes, égalité exacte aux deux bouts (identités en cos 10°, sin 10°,
  √3, certificats générés par `scripts/gen_equilateral_certificates.py`).
- **Prouvé** : bornes inférieures `4/5 ≤ bellmanConstant` (`tree080_bound`) et
  `1 ≤ bellmanConstant` (`tree100_bound`), par des arbres de preuve vérifiés
  dans le noyau (`decide +kernel`, axiomes standard seulement).
  `11/10 ≤ bellmanConstant` (`Trees/Tree110.lean`) se vérifie à part, hors du
  build par défaut : ~6 min et ~18 Go de RAM.
  `63/50 ≤ bellmanConstant` (`tree126_bound`, `Trees/Tree126/`) se vérifie
  aussi à part, découpé en 52 fichiers de ≤ 5 000 nœuds : ≤ 8 Go par fichier.
  - `Certificate.lean` : des multiplicateurs λ ≥ 0 dont les sommes de suffixes
    restent dans le disque unité prouvent qu'atteindre des demi-plans dans
    l'ordre coûte au moins Σ λ·c (une récurrence de quelques lignes). Tout est
    entier : le noyau calcule environ 6 fois plus vite sur ℤ que sur ℚ.
  - `ProofTree.lean` : forêt rétrécie à une hauteur rationnelle h' ≤ tan 80°/2,
    poses rationnelles (directions pythagoriciennes), demi-plans de sortie
    stockés en entiers et comparés une seule fois aux demi-plans exacts. Un
    nœud fermé porte un certificat ; un nœud ouvert branche sur une pose et
    porte un enfant par insertion de cette pose (position × bord). La
    vérification visite chaque nœud une fois. Un gros arbre se découpe :
    le haut marque des sous-arbres `cut`, chacun prouvé à part (`Tree.Sound`)
    puis supposé par le haut (`Tree.sound_of_checkNode`).
  - `Trees/` : générés par
    `bellman-cli certificate --target X --out t.json` puis
    `python3 scripts/gen_proof_tree.py t.json treeXXX > BellmanForest/Trees/TreeXXX.lean`,
    ou découpé : `... t.json tree126 --split 5000 BellmanForest/Trees/Tree126`
    puis `lake build BellmanForest.Trees.Tree126.Bound` (lake lance un fichier
    par cœur : sur 32 Go, construire les parties deux par deux).
- **Prouvé** : `3/2 ≤ bellmanConstant` (`Trees/Rotation150/`),
  `8/5 ≤ bellmanConstant` (`rotation160_bound`, `Trees/Rotation160/`) et
  `1783/1000 ≤ bellmanConstant` (`grid40_bound`, `Trees/Grid40/`), axiomes
  standard seulement, tous hors du build par défaut.
  - `RotationTree.lean` : les translations sont éliminées. Pour une rotation
    pythagoricienne fixée, sortir de chaque placement force
    `Σ_e C_e · q_e ≥ 2cH` (vecteurs de contact entiers) ; un nœud branche sur
    une rotation, une feuille porte des multiplicateurs entiers.
  - `grid40_bound` n'utilise que les 9 multiples de 40° (remplacés par les
    rotations pythagoriciennes les plus proches) : toute famille finie de
    rotations donne une borne valide. Valeurs exactes des grilles (calcul
    flottant) : 40° → 1,78332 ; 30° → 1,88205 ; 20° → 1,96962 = 2 cos 10°.
  - Générés par
    `bellman-cli rotation-bound --exact --bitonic --target X [--atoms-step 40] --out t.json`
    puis `python3 scripts/gen_rotation_tree.py t.json grid40 --split 500 BellmanForest/Trees/Grid40`
    et `lake build BellmanForest.Trees.Grid40.Bound`. Lake n'a pas d'option
    `-j` : sur une machine partagée, construire les parties par lots
    (`lake build BellmanForest.Trees.Grid40.PartK` sous `xargs -P N`), puis
    `Bound`.

| Borne | Nœuds | Recherche (Rust) | Vérification (Lean) |
|---|---|---|---|
| 0,8 | 130 | 0,6 s | 9 s |
| 0,9 | 274 | 0,8 s | 10 s |
| 1,0 | 5 761 | 9 s | 70 s |
| 1,1 | 22 282 | 38 s | 335 s (découpé : 180 s, 6 Go/fichier) |
| 1,26 | 202 789 | 258 s | découpé : 32 min (2 parties en parallèle), ≤ 7,5 Go/fichier |
| 1,5 (rotations) | 138 676 | — | découpé en 55 parties |
| 1,6 (rotations) | 4 095 | — | 24 parties : 59 s sur 24 cœurs |
| 1,783 (grille 40°) | 72 922 | 44 s | 174 parties : ~21 h CPU, 1 h 56 sur 12 cœurs, ≤ 95 Go/fichier |

- `sorry` restant : `gibbs_conjecture` — le problème ouvert.

```bash
lake exe cache get && lake build
```
