# Zone lointaine : chemins sans corde admissible

2026-12-09 · en cours · théorème de la corde à poids libres : preuve à la main, contrôlé numériquement ; conjecture
combinatoire « toute enveloppe a une bonne corde » : aucun contre-exemple sur 3,6 millions de cas, pas de preuve ;
Lean : rien

But : couvrir les chemins où `chord_bound` ne s'applique pas, ceux dont aucune corde ne voit ses six contacts dans
un ordre admissible. Avec le [théorème local](theoreme-local.md), cela donnerait `gibbs_conjecture`.

## Cadre

- Forêt, échelles λ, cordes, repère de la corde, cinq appuis, contacts S′, E′, P₁₉₀, P₂₅₀, P₂₉₀, P₃₅₀ : comme dans
  [théorème local](theoreme-local.md), « Courbes proches de Gibbs ».
- Corde d'un chemin polygonal : une arête de son enveloppe convexe.
- Rapport d'un chemin : sa longueur divisée par sa plus petite échelle sur toutes les rotations, soit la longueur de
  sa copie réduite jusqu'à sortir tout juste à toutes les rotations. La conjecture dit : rapport ≥ 2.
- Bon ordre : ordre des six contacts dont toutes les sommes partielles sont de norme ≤ 1, pour des poids à choisir
  (section suivante). Bonne corde : corde dont les contacts, ex æquo compris, peuvent être rencontrés dans un bon
  ordre. Mauvaiseté M* d'un chemin : plus petite borne des sommes partielles sur ses cordes, ses choix de contacts et
  ses poids ; bonne corde ⇔ M* ≤ 1.

## Premier relevé : la recherche de la session précédente

`scripts/far_zone_search.py` (non suivi par git) minimise le rapport sur les chemins sans corde admissible, avec
les 16 ordres et les poids fixes du théorème de la corde.

- Admissibilité testée avec une tolérance de 10⁻⁶ sur les appuis : les ex æquo élargissent les ordres possibles,
  donc un chemin gardé comme « sans corde admissible » le reste pour tout départage dans cette tolérance.
- Départs : V tordus, V extrêmes, Gibbs bruité, crochets aux bouts, zigzags, arcs, spirales, aléatoires ; 3 à 20
  sommets ; descente aléatoire puis Nelder–Mead (coefficients de Gao et Han) ; l'objectif vaut +∞ dès qu'une corde
  devient admissible.
- Chaque champion est recontrôlé : échelle sur une grille de 0,01° avec un code indépendant, cordes par force brute
  sur les paires de sommets, distance à l'admissibilité (plus petite tolérance qui rend une corde admissible).
- Contrôles : Gibbs a le rapport 2 et une corde admissible ; 300 chemins à deux segments, tous admissibles ; le test
  par les arêtes de l'enveloppe et la force brute concordent sur 300 départs.

Recherche complète, 2026-12-06, sur gpu-ollama : 4 runs de 2 160 départs (8 familles × 9 nombres de sommets × 30
graines), 3 sauts de 3 000 pas puis 3 000 évaluations de Nelder–Mead chacun, environ 1 h par run sur 32 workers.
Sorties : `gpu-ollama:~/bellman/far-zone/far_zone{,_robust,_grid10,_grid5}.jsonl`, hors dépôt.

| run | infimum du rapport sans corde admissible | forme |
|---|---|---|
| toutes rotations, tolérance 10⁻⁶ | 2,1375 (8 familles entre 2,1375 et 2,1424) | « coupe » à 3 segments, un coin dédoublé |
| toutes rotations, tolérance 0,01 | 2,2087 | même coupe, vrai petit crochet au coin |
| grille de 10° | 2,0554 (2,1607 sur toutes les rotations) | coupe à coin dédoublé |
| grille de 5° | 2,0957 (2,1475 sur toutes les rotations) | idem |

- Aucun rapport sous 2. Médiane de tous les runs : 2,3605, un Z à 4 sommets sans corde admissible à aucune
  tolérance.
- Champion à 10⁻⁶ : `[[0,0],[0.013498,-0.066898],[0.07103,-0.339066],[0.071026,-0.339056],[0.256615,-0.39215],
  [0.466534,0.01775]]`. Segments 0,346, 0,193, 0,460 ; angles 117,9° et 101,2° ; corde des bouts 0,467. Les sommets
  2 et 3 sont à 10⁻⁵ : cet éperon infinitésimal fait passer P₂₅₀ juste avant P₁₉₀ au coin. Fusionnés, la corde
  devient admissible : le minimiseur est sur la frontière de la zone, à 2,1374.
- Avec la contrainte « pas de corde admissible », une grille de 10° ne plafonne plus sous 2 : 2,055 contre 1,977
  sans elle (`grid_ceiling.py`).
- Défaut signalé par la session : au run à 0,01, le test d'admissibilité portait sur le chemin non normalisé ; 2
  des 5 premiers champions avaient en fait une corde admissible. Corrigé dans le script, run non relancé ; le
  champion cité est vérifié sans corde admissible jusqu'à 0,1.

Lecture de la session : l'infimum colle à la frontière « égalité d'appui », et un théorème de corde tolérant aux
inversions de contacts proches fermerait ce bord. Le théorème à poids libres ci-dessous fait mieux : il couvre ces
champions sans tolérance.

## Théorème de la corde à poids libres

Le théorème de la corde fixe deux choses que rien n'impose.

- Les poids. Pour des poids y₂₀, y₁₂₀, y₂₂₀ ≥ 0 quelconques, Σ yᵢ λᵢ reste une somme pondérée des cinq appuis, avec
  t = tan 10° :

      w(90°)  = (y₂₀ + y₂₂₀) / cos 10° + 2t·y₁₂₀
      w(190°) = 2t·y₂₀ + y₁₂₀ / cos 10°          w(350°) = 2t·y₂₂₀ + y₁₂₀ / cos 10°
      w(290°) = y₂₀ / cos 10°                    w(250°) = y₂₂₀ / cos 10°

  Les poids de la corde (y₂₀ = y₂₂₀ ≈ 0,9076) redonnent τ, κ et μ.
- Le partage de l'appui à 90°. Tout point de la droite de corde réalise h(90°) : son poids se partage en α et 1 − α
  entre S′ et E′, pour tout α ∈ [0, 1], pas seulement en deux moitiés.

La sommation par parties ne change pas : Σ yᵢ λᵢ = −Σ ⟨p_{j+1} − p_j, V_j⟩ ≤ M·L, M étant la plus grande norme des
sommes partielles V_j dans l'ordre où le chemin rencontre les contacts. Les vecteurs sont de somme nulle pour tous
poids, car Σ ℓ_e n_e = 0 pour chaque rotation.

Théorème (corde à poids libres). Si un chemin rencontre les six contacts d'une de ses cordes dans un ordre où, pour
des poids de somme 2 et un partage α, toutes les sommes partielles sont de norme ≤ M, alors L ≥ Σ yᵢ λᵢ / M. S'il
sort à toutes les rotations, L ≥ 2 / M.

### Les bons ordres

Sur les 720 ordres des six contacts, poids et partage optimisés (grille de pas 0,05 sur les poids, 0,05 sur α, puis
Nelder–Mead près de 1) :

| | ordres avec M ≤ 1 |
|---|---|
| poids et partage du théorème de la corde | 304 |
| poids et partage libres | 432 |

- Les 32 ordres où le minimum vaut exactement 1 sont tous des ordres à poids fixes : le cas serré est celui de Gibbs,
  déjà couvert par `chord_bound`.
- Les 400 autres ont M* ≤ 0,9639. Pire cas : P₃₅₀, P₂₅₀, E′, S′, P₂₉₀, P₁₉₀, avec y₂₀ = y₂₂₀ = 0,85, y₁₂₀ = 0,3,
  α = 0. Une bonne corde de ce type donne L ≥ 2 / 0,9639 ≈ 2,075, avec du jeu : des poids rationnels suffisent pour
  un certificat exact.
- Lecture simple par la place des extrémités de corde parmi les six contacts (rangs 0 à 5) : si au plus un appui
  vient avant la première extrémité et au plus un après la dernière (rangs {0 ou 1} et {4 ou 5}), l'ordre est bon
  pour les 24 ordres des quatre appuis ; si les deux extrémités sont en tête ou en queue (rangs 0 et 1, ou 4 et 5),
  aucun ne l'est ; les autres placements sont mêlés.

| rangs de S′ et E′ | bons ordres sur 48 |
|---|---|
| (0, 4), (0, 5), (1, 4), (1, 5) | 48 |
| (0, 3), (2, 5) | 40 |
| (1, 3), (2, 4) | 32 |
| (0, 2), (3, 5) | 24 |
| (1, 2), (2, 3), (3, 4) | 16 |
| (0, 1), (4, 5) | 0 |

Champions de la recherche, M* calculé sans arrêt anticipé :

| chemin | rapport | M* | borne 2 / M* |
|---|---|---|---|
| coupe à coin dédoublé (10⁻⁶) | 2,1375 | 0,9518 | 2,1013 |
| coupe à crochet (0,01) | 2,2087 | 0,9518 | 2,1013 |
| Z à 4 sommets | 2,3605 | 0,9002 | 2,2218 |

Contrôle indépendant : sur 3 000 chemins aléatoires de 3 à 20 sommets, échelles aux trois rotations de la corde
recalculées par `multi_vertex_test.scales` (formule à cinq appuis vérifiée à 10⁻¹² près au passage), L − Σ yᵢ λᵢ / M
≥ 1,9·10⁻⁴.

## Réduction : enveloppe et ordre de visite

Les six contacts d'une corde sont des coins de l'enveloppe convexe. Pour un chemin en position générale, chaque coin
est visité une fois : avoir une bonne corde ne dépend que du polygone enveloppe et de l'ordre dans lequel le chemin
visite ses coins. Mieux : le coin d'appui dans une direction ψ est celui dont le cône normal contient ψ, donc les
contacts d'une arête ne dépendent que des directions des normales des arêtes, pas de leurs longueurs. Les sommets
intérieurs à l'enveloppe ne comptent pas, sauf pour la longueur.

Passage aux courbes quelconques : une courbe est limite de lignes brisées inscrites en position générale, de longueur
au plus L, dont les échelles convergent. Il suffit donc de traiter les chemins polygonaux en position générale.

## Conjecture : toute enveloppe a une bonne corde

Conjecture. Pour tout polygone convexe et tout ordre de visite de ses coins, une arête a ses six contacts dans un bon
ordre.

Avec le théorème de la corde à poids libres, elle entraîne `gibbs_conjecture`, et même : un chemin sans corde
admissible a un rapport ≥ 2 / 0,9639 ≈ 2,075.

Tests, flottant, tolérance 10⁻⁹ sur les ex æquo :

| test | cas | sans bonne corde |
|---|---|---|
| chemins aléatoires des 8 familles, 4 à 20 sommets | 4 000, dont 668 sans corde admissible | 0 |
| tirage, 3 à 25 sommets | 20 000 | 0 |
| montées sur la mauvaiseté, 4 000 pas | 12 | 0 (M* max 1) |
| polygones de 4 à 7 coins, tous les ordres de visite | 1 200 polygones | 0 |
| polygones de 8, 10, 12 et 16 coins, 3 000 ordres tirés chacun | 1 200 polygones, 3,6·10⁶ couples | 0 |
| recherche de rapport minimal sans bonne corde (`far_zone_free_weights.py`) | 16 départs | aucun départ ne quitte l'ensemble des chemins à bonne corde en 300 essais |

Le test a du pouvoir : avec les poids fixes, le même code trouve un ordre sans corde admissible pour 29 polygones
à 5 coins sur 100 (M* jusqu'à 1,255).

Polygones tirés : coins sur un cercle, réguliers bruités, ou en deux paquets opposés, puis étirés jusqu'à un rapport
d'axes 0,05 et tournés.

### Pistes de preuve, et ce qui ne marche pas

- Relaxation par l'enveloppe : L + |SE| ≥ périmètre de l'enveloppe, donc rapport ≥ (périmètre − diamètre) / échelle.
  Échoue : Nelder–Mead trouve des hexagones à 1,793 et des pentagones à 1,810. Gibbs y est à 2 et ne s'en distingue
  pas.
- Règle forte seule (au plus un appui avant la première extrémité, au plus un après la dernière) : manque 6 à 13 %
  des couples (polygone, ordre) de 4 à 7 coins, 2 % à 12 coins.
- Règles de choix d'une arête, sur 21 600 couples de 4 à 12 coins : arête de plus grand écart de temps entre ses
  extrémités 92,2 % ; une des arêtes de plus grand écart 96,8 % ; une arête au premier ou au dernier coin visité
  96,5 %. Aucune ne suffit seule : la preuve devra combiner plusieurs arêtes.
- Piste finie : pour un nombre de coins donné, le problème ne dépend que de la position de chaque normale décalée de
  +100°, +160°, +200°, +260° parmi les normales des arêtes, et de la permutation. C'est un nombre fini de types,
  vérifiable par énumération exacte, sans flottant. Il manque une réduction qui borne le nombre de coins utiles, par
  exemple un lemme qui retire un coin sans détruire toutes les bonnes cordes.

## Ce qui manque

1. Preuve de la conjecture combinatoire, ou un contre-exemple. Prochaine étape : énumérer exactement les types
   combinatoires à 4, 5, 6 coins, chercher à la main le mécanisme, puis une réduction en nombre de coins.
2. Certificat exact du théorème à poids libres : poids rationnels pour les 400 ordres non serrés (marge ≥ 0,036),
   les 32 serrés étant ceux de `chord_bound`. Formaliser en Lean ensuite, sur le modèle de `chord_bound`.
3. Relancer le run à tolérance 0,01 de `far_zone_search.py` avec le test corrigé.
4. Relecture du théorème à poids libres par un mathématicien.

## Reproduire

Depuis `scripts/`, numpy, flottant :

- `python3 far_zone_search.py` (quelques secondes) : premier relevé, essai court ; `--full --workers 32` pour la
  recherche complète (environ 1 h par run sur gpu-ollama), `--report <fichier.jsonl>` pour la relire.
- `python3 far_zone_free_weights.py --workers 4` (10 s) : bons ordres, contrôle indépendant de la borne, recherche
  de chemins sans bonne corde.
- `python3 far_zone_badness.py --samples 20000 --descents 12 --workers 6` (16 s) : tirage et montées sur la
  mauvaiseté.
- `python3 far_zone_hull_orders.py --corners 4 5 6 7 --polygons 300 --workers 6` (16 s), puis `--corners 8 10 12 16`
  (12 min) : enveloppes et ordres de visite.
