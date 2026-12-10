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
- **Prouvé** : `1969/1000 ≤ bellmanConstant` (`grid20_bound`, `Trees/Grid20/`),
  axiomes standard seulement, hors du build par défaut. Arbre de 552 628 nœuds
  sur les 18 multiples de 20°, découpé en 683 parties ; à 0,0007 de la valeur
  exacte de la grille, 2 cos 10° ≈ 1,96962.
- **Prouvé hors dépôt** : `79/40 ≤ bellmanConstant` (`grid10_bound`), axiomes
  standard seulement. Arbre de 4 731 833 nœuds sur les 36 multiples de 10°,
  découpé en 5 732 parties ; 5 734 fichiers, 2,6 Go, non commités. Même
  chaîne que la grille 20° avec `--atoms-step 10 --target 1.975
  --node-budget 30000000` et `grid10` / `Trees/Grid10`. Le sommet (`Base`)
  demande 341 Go : à construire sur une grosse machine.
- **Prouvé** : `chord_bound` (`Chord/`), axiomes standard seulement, dans le build
  par défaut, sans arbre. Un plan qui sort et rencontre les six contacts d'une de
  ses cordes (deux bouts, appuis à 190°, 250°, 290°, 350° dans le repère de la
  corde) dans un ordre admissible a une longueur ≥ 2.
  - `Trig.lean` : tan 10°, tan 20°, √3 + tan 10° via cos 10° et sin 10°, bornes.
  - `PartialSums.lean` : sommation par parties sur six poids de somme nulle,
    sommes partielles dans le disque unité pour les 16 ordres admissibles
    (`admissible_le`).
  - `EscapeReal.lean` : `escape_contacts` pour un cap réel et la forêt exacte.
  - `FiveSupports.lean` : identités de 10° (`linear_combination` sur
    `triple_cos`, `triple_sin`, `pythagoras`), les trois rotations de la corde
    et le regroupement sur les poids du certificat (`collect`).
  - `Theorem.lean` : l'assemblage.
  - `Corner.lean` : une corde au-dessus d'un coin, trois points qui dominent tous
    les appuis, donne un ordre admissible (`corner_chord`).
  - `TwoSegments.lean` : **prouvé**, `two_segment_bound`, un plan à deux segments
    qui sort a une longueur ≥ 2 (corde ES, appuis aux sommets).
  - `Matching.lean` : un plan apparié à une copie de Gibbs (`GibbsMatching`,
    paramétrage commun monotone, écart ≤ rayon) ; ordre hérité (`time_le`).
  - `NearSupport.lean` : vu de sa corde inclinée (sinus ≤ 21/200), un appui est
    apparié à ≤ 2·rayon sous chaque sommet ; zones des six contacts.
  - `Tilt.lean` : la corde inclinée, par valeurs intermédiaires
    (`GibbsMatching.exists_chord`).
  - `Neighbourhood.lean` : **prouvé**, `gibbs_neighbourhood_bound`, un plan à
    rayon ≤ 1/20 d'une copie de Gibbs qui sort a une longueur ≥ 2.
  - Corde à poids libres, **prouvé** : `good_chord_bound`, un plan qui sort et
    rencontre les six contacts d'une corde dans un des 360 bons ordres (appui à
    250° ou 290° entre les bouts, ceux du lemme 1) a une
    longueur ≥ 2. `Theorem.lean` expose les trois rotations (`chord_rotations`).
    - `FreeWeights.lean` : poids libres des trois rotations et partage de la
      corde ; somme nulle, minoration par la sortie, sommation par parties à
      rayon R dans un ordre quelconque (`free_path_le`).
    - `SineBracket.lean` : sin 10° racine de 8s³ − 6s + 1, encadré à 10⁻⁶ sans π ;
      cos 10° par c² = 1 − s².
    - `IntervalCheck.lean` : intervalles rationnels, vérificateur `Entry.check`
      et sa correction (`Entry.valid_of_check`, `Entry.Valid.bound`).
    - `FreeWeightTable.lean` : **généré** par
      `scripts/gen_free_weight_certificates.py --lean`, 42 certificats à poids
      rationnels, un par orbite, vérifiés par le noyau (`decide +kernel`, 13 s),
      et les 32 ordres serrés.
    - `Symmetry.lean` : échange des bouts (partage `1 − split`), miroir (poids
      20° ↔ 220°, vecteurs réfléchis), renversement (sommes partielles opposées) ;
      un certificat valide le reste après chacune (`Entry.orbit`, 8 images), sans
      nouveau calcul. Les 42 certificats couvrent ainsi 328 ordres.
    - `FreeChord.lean` : l'assemblage ; les 32 ordres serrés passent par
      `chord_bound`, bouts de corde échangés au besoin.
- Arbres sur grille :
  - `Reaches.lean` : visites rencontrées dans l'ordre (`Reaches`), et une
    visite de plus s'insère quelque part dans l'ordre (`reaches_insert`).
  - `RotationTree.lean` : les translations sont éliminées. Pour une rotation
    pythagoricienne fixée, sortir de chaque placement force
    `Σ_e C_e · q_e ≥ 2cH` (vecteurs de contact entiers) ; un nœud branche sur
    une rotation, une feuille porte des multiplicateurs entiers dont les sommes
    de suffixes restent dans un disque. Les ordres des enfants sont filtrés en
    ordre de deque après chaque insertion (arête 0, 1, puis 2) : un plan
    standard rencontre tout ensemble de contacts en ordre de deque
    (`Standard/Deque.lean`, lemme A.2), donc un ordre partiel rejeté n'a
    aucune complétion gardée. Coût cubique au lieu de quintique.
  - Un seul vérificateur, `collectNode` : il renvoie les sous-arbres coupés
    rencontrés, dans l'ordre, ou `none`. Une partie prouve
    `collectNode … = some []` ; le sommet prouve `collectRoot root = some Cuts`,
    une seule comparaison au lieu d'une recherche par coupe ;
    `collectNode_sound` remonte la validité des coupes à la racine.
  - Toute famille finie de rotations donne une borne valide (remplacées par
    les rotations pythagoriciennes les plus proches, forêt de hauteur
    rationnelle `gibbsHeight` juste sous la vraie).
  - Générés par
    `bellman-cli rotation-bound --exact --bitonic --atoms-step 20 --target 1.969 --out t.json`
    puis `python3 scripts/gen_rotation_tree.py t.json grid20 --split 1000 BellmanForest/Trees/Grid20`
    et `lake build BellmanForest.Trees.Grid20.Bound`. Le certificat JSON porte
    l'ordre de visite de chaque nœud (`visits`), que le générateur compare à
    son propre calcul de `childOrders`. Les listes de coupes et leur preuve
    sont assemblées en arbre équilibré. Lake n'a pas d'option `-j` : sur une
    machine partagée, construire les parties par lots
    (`lake build BellmanForest.Trees.Grid20.PartK` sous `xargs -P N`), puis
    `Bound`.

Bornes prouvées au fil du projet, celles sous 1,969 impliquées par `grid20_bound` ; les
arbres antérieurs (méthode par placements, `ProofTree.lean`, puis grilles
plus grossières) ont été retirés et restent dans l'historique git :

| Borne | Nœuds | Recherche (Rust) | Vérification (Lean) |
|---|---|---|---|
| 0,8 → 1,26 (placements) | 130 → 202 789 | 0,6 s → 258 s | 9 s → 32 min |
| 1,5 ; 1,6 (rotations) | 138 676 ; 4 095 | — | 55 ; 24 parties |
| 1,783 (grille 40°) | 72 922 | 44 s | ~21 h CPU (avant élagage par insertion) |
| 1,882 (grille 30°) | 304 845 | 13 min | 11,7 h CPU, 59 min sur 12 cœurs |
| 1,969 (grille 20°) | 552 628 | 9 min | 14,3 h CPU, 2 h 09 sur 12 cœurs, ≤ 20 Go/fichier |
| 1,975 (grille 10°) | 4 731 833 | 6,5 h | 270 h CPU, 17 h sur 16 cœurs ; sommet 341 Go, ≤ 50 Go/partie |

- **Prouvé** : `bellmanConstant_eq_two` (`Gibbs.lean`), axiomes standard seulement.
  - `Chord/Between.lean` : lemme 1, un appui à 250° ou 290° entre les deux bouts de corde
    donne un bon ordre (`decide +kernel` sur les 720 ordres) ; tri des temps avec
    départage (`exists_good_order`).
  - `Chord/Maximizers.lean` : n'importe que `PartialSums`, la moitié locale (`Matching`, `NearSupport`, `Tilt`)
    reste hors du chemin de `Gibbs.lean` ; temps d'appui d'un chemin continu par direction (`IsTop`),
    ensembles d'angles ordonnés fermés (projection le long d'un compact).
  - `Chord/Rotation.lean` : lemme 2 (`far_support_between`), connexité de ℝ et chaîne de
    neuf pas de 160°.
  - `Gibbs.lean` : repère de la corde, `escape_bound`, `bellmanConstant_eq_two`.
- Aucun `sorry` : l'ancien énoncé ouvert `gibbs_conjecture` est retiré de `Basic.lean`, remplacé par
  `bellmanConstant_eq_two`. Les arbres de grille (`Trees/Grid20`, hors build par défaut) sont à
  reconstruire contre le nouveau `Basic.lean`.

```bash
lake exe cache get && lake build
```
