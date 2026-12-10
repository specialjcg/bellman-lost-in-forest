# Zone lointaine : chemins sans corde admissible

2026-12-09 · relu · théorème de la corde à poids libres : prouvé en Lean (`good_chord_bound`, 360 ordres
du lemme 1, poids rationnels) ; « toute enveloppe a une bonne corde » : démontré pour tout nombre de coins (argument de rotation,
à la main, relu par un arbitre indépendant), vérifié exactement jusqu'à 7 coins ; Lean : tout est prouvé (`bellmanConstant_eq_two`,
`lean/BellmanForest/Gibbs.lean`), axiomes standard seulement ; pas de relecture humaine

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
  un certificat exact, fait depuis en Lean (`freeWeightTable`, vérifiée par le noyau, dans `good_chord_bound`).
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

Passage aux courbes quelconques. Soit γ une courbe de longueur L qui sort à toutes les rotations, non réduite à un
point. Pour n ≥ 1, soit γₙ la ligne brisée inscrite sur une subdivision de pas 1/n, ses sommets légèrement déplacés
pour être en position générale : longueur ≤ L + 1/n. L'enveloppe de γₙ tend vers celle de γ pour la distance de
Hausdorff. L'échelle λ(θ) = Σ_e ℓ_e h(R₋θ n_e) / (2·aire) est linéaire en la fonction d'appui h de l'enveloppe, et
|Δh| ≤ distance de Hausdorff : λ est lipschitzienne, de constante Σ_e ℓ_e / (2·aire) indépendante de θ, donc
λ(γₙ) → λ(γ) uniformément en la rotation, et la plus petite échelle λₙ* de γₙ vérifie λₙ* ≥ (1 − εₙ) λ*(γ) avec
εₙ → 0. La copie de γₙ réduite par λₙ* sort tout juste à toutes les rotations ; le résultat polygonal lui donne une
longueur ≥ 2, soit (L + 1/n) / λₙ* ≥ 2, d'où L ≥ 2 (1 − εₙ) λ*(γ) − 1/n. À la limite, L ≥ 2 λ*(γ) : rapport ≥ 2. Il
suffit donc de traiter les chemins polygonaux en position générale.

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

### Vérification exacte jusqu'à 7 coins

`scripts/far_zone_exact_types.py`. Normales ν₀ = 0 < ν₁ < … < ν_{k−1} des arêtes, angles extérieurs (écarts
cycliques) dans ]0°, 180°[ : ce sont exactement les suites de normales des k-gones convexes. Le coin j a le cône
normal [ν_{j−1}, ν_j], l'arête i joint les coins i et i + 1, ses appuis sont les coins dont le cône contient
ν_i + 100°, + 160°, + 200°, + 260°.

- Tous les changements de contacts ont lieu sur des hyperplans ν_j − ν_i = multiple de 20°. En unités de 20°, ils
  font partie de l'arrangement ν_j − ν_i ∈ ℤ, dont les cellules ouvertes (alcôves) sont fixées par les parties
  entières des ν_j et l'ordre de leurs parties fractionnaires. Un point par alcôve : ν_j ∈ (1/k)ℤ, parties
  fractionnaires 1/k, …, (k − 1)/k dans un ordre quelconque. Arithmétique entière, contacts uniques.
- Bords des cellules : un appui y est ex æquo entre deux coins, les choix de contacts contiennent ceux de chaque
  alcôve voisine. Une alcôve voisine bonne suffit : tester les alcôves couvre tous les polygones.
- Bons ordres : `good_orders`, en flottant, mais avec une marge large (bons : M* = 1 ou ≤ 0,9639 ; mauvais :
  M* ≥ 1,0077). Les bons ordres sont stables par renversement : on ne teste que la moitié des ordres de visite.
- Contrôle : sur 12 000 couples (polygone réalisé, ordre de visite) de 3 à 8 coins, le test combinatoire et
  `far_zone_badness` concordent.

| coins | alcôves | types de contacts, à rotation près | couples (type, ordre de visite) | sans bonne corde |
|---|---|---|---|---|
| 3 | 81 | 6 | 18 | 0 |
| 4 | 2 916 | 35 | 420 | 0 |
| 5 | 72 171 | 185 | 11 100 | 0 |
| 6 | 1 535 274 | 1 006 | 362 160 | 0 |
| 7 | 30 292 137 | 5 474 | 13 794 480 | 0 |

Donc, au flottant des bons ordres près : tout chemin polygonal en position générale dont l'enveloppe a au plus 7
coins a une bonne corde, et
s'il sort à toutes les rotations, sa longueur est au moins 2. Reste le cas d'un nombre quelconque de coins.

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

## Preuve pour tout nombre de coins : l'argument de rotation

`scripts/far_zone_rotation.py`. La conjecture se démontre sans réduction, pour tout k, en deux lemmes : le premier
est prouvé en Lean (`good_chord_bound`), le second à la main. Notations :
c(φ) est le coin de l'enveloppe dont le cône normal contient la direction φ, t(·) le temps de visite d'un coin. Pour
l'arête e de normale ν, ses appuis lointains sont P₂₅₀ = c(ν + 160°) et P₂₉₀ = c(ν + 200°).

**Lemme 1 (ordres), prouvé en Lean (`good_chord_bound`).** Si P₂₅₀ ou P₂₉₀ est strictement entre S′ et E′ dans
l'ordre des six contacts, l'ordre est bon. Ce sont 360 ordres sur 720, tous parmi les 432 bons : 32 serrés (M* = 1,
ceux de `chord_bound`, ses 16 ordres admissibles et leurs échanges S′ ↔ E′), les 328 autres M* ≤ 0,9518. Contrôle
mécanique : les 360 ordres sont tous dans la liste `GoodOrder` de `lean/BellmanForest/Chord/FreeChord.lean`
(`tightOrders` + `freeWeightTable`, contacts numérotés comme `directions`, S′ et E′ = 0 et 4), dont les 32 de
`tightOrders`. Le Lean ne garde que ces 360 ordres (328 par 42 certificats et leurs images par les huit symétries de
`Chord/Symmetry.lean`, + 32 serrés) ; la liste complète des 432 bons
ordres (`gen_free_weight_certificates.py --all-orders`) coïncide avec ceux de `far_zone_free_weights.py`, pour les
deux étiquetages S′/E′. Lecture : la place de S′, E′, P₂₅₀, P₂₉₀ décide presque tout. Selon l'ordre induit sur ces quatre-là,
il y a 12 motifs toujours bons (30 complétions sur 30) : les deux intervalles de temps {S′, E′} et {P₂₅₀, P₂₉₀} se
croisent, ou le premier contient le second. 4 motifs sont bons à 18 sur 30 : le second contient strictement le
premier. 8 motifs ne sont jamais bons : les deux intervalles sont séparés.

**Lemme 2 (rotation).** Toute enveloppe convexe, avec tout ordre de visite de ses coins, a une arête dont P₂₅₀ ou
P₂₉₀ est visité strictement entre ses deux extrémités, ou bien un cône d'au moins 160°.

Preuve. Supposons tous les cônes de largeur < 160°. Alors c(φ) ≠ c(φ + 160°) pour tout φ, et
g(φ) = t(c(φ)) − t(c(φ + 160°)) ne s'annule pas. On suppose de plus qu'aucune normale décalée ν + 100°, + 160°,
+ 200°, + 260° ne tombe sur une autre normale. Sinon, on perturbe les normales (pas les temps) : chaque décalage qui
tombait sur une normale passe d'un côté, et le contact perturbé est l'un des deux coins ex æquo de l'original, donc un
choix valide pour lui. Une bonne corde du polygone perturbé est alors une bonne corde de l'original. Les largeurs de
cône bougent à peine : un cône d'exactement 160° peut tomber dans l'une ou l'autre branche de la preuve, et les deux
concluent. Après perturbation, c(φ) et c(φ + 160°) ne sautent jamais ensemble, et g ne change qu'au saut d'un des
deux coins :

- c(φ) saute de a à b en φ = ν_e, la normale de l'arête e = (a, b). Le coin fixe c(ν_e + 160°) est le P₂₅₀ de e.
  Le signe de g change si et seulement si ce P₂₅₀ est visité entre a et b.
- c(φ + 160°) saute à travers l'arête e, en φ + 160° = ν_e. Le coin fixe c(φ) = c(ν_e − 160°) = c(ν_e + 200°) est
  le P₂₉₀ de e. Même conclusion.

Si aucune arête n'avait un appui lointain entre ses extrémités, g garderait un signe constant sur tout le cercle,
disons t(c(φ)) < t(c(φ + 160°)) pour tout φ. Neuf pas de 160° font 1 440° = 4 tours, d'où
t(c(φ)) < t(c(φ + 160°)) < … < t(c(φ + 1 440°)) = t(c(φ)) : contradiction. ∎

**Cône de 160° ou plus.** Soit [ν, ν′] ce cône, au coin c. L'arête qui y entre a pour normale ν et pour extrémité c,
et son P₂₅₀ = c(ν + 160°) est c lui-même. Les deux contacts sont au même sommet, donc dans n'importe quel ordre : on
place P₂₅₀ juste à l'intérieur de [S′, E′], et le lemme 1 conclut.

**Théorème.** Tout chemin polygonal en position générale a une bonne corde, quel que soit le nombre de coins de son
enveloppe. Avec la réduction aux enveloppes et le passage aux courbes, plus le théorème de la corde à poids libres
restreint aux 360 ordres du lemme 1, tout chemin qui sort de la forêt à toutes les rotations a une longueur ≥ 2. Le
chemin réduit à un point est exclu : ses échelles sont nulles et il ne sort pas. Un
chemin sans corde admissible, c'est-à-dire dont la bonne corde n'est pas un des 32 ordres serrés, a un rapport
≥ 2 / 0,9518 ≈ 2,101.

Contrôles numériques du lemme 2 :

| test | couples | arête avec P₂₅₀ ou P₂₉₀ entre ses extrémités | sinon : cône ≥ 160°, arête entrante bonne |
|---|---|---|---|
| tous les types exacts × tous les ordres, 3 à 6 coins | 747 396 | 747 218 | 178 |
| 300 alcôves tirées × 200 ordres, 8, 10, 20, 40 coins | 240 000 | 240 000 | 0 |

Aucun cas hors des deux branches.

## Réduction du nombre de coins : contraction d'arête (dépassée)

Piste abandonnée depuis l'argument de rotation, gardée pour mémoire.

`scripts/far_zone_contraction.py`. Recherche d'un lemme qui ramène un k-gone sans bonne corde à un (k − 1)-gone sans
bonne corde : avec l'énumération exacte jusqu'à 7 coins, il prouverait la conjecture pour tout k.

**Opération.** Contracter l'arête (d, m) de l'enveloppe : retirer sa normale. Le cône de d rejoint celui de m, tout
contact d devient m, l'arête (d, m) disparaît, le coin fusionné garde le rang de visite de m. Géométriquement : on
retire le coin d de l'enveloppe, la nouvelle arête prend une normale tout près de celle de l'arête voisine. Valide si
le cône fusionné reste sous 180°.

**Ce qu'il faut.** La fenêtre de la contraction est l'ensemble des arêtes qui ont d parmi leurs six contacts. Les
autres arêtes gardent leurs contacts et leur ordre. Si toutes les arêtes sont mauvaises, la contraction garde toutes
les arêtes mauvaises dès que chaque arête de la fenêtre reste mauvaise après la substitution d → m. Il suffit donc
d'une règle qui choisit, sur toute enveloppe, une contraction vérifiant « fenêtre toute mauvaise ⇒ images toutes
mauvaises ».

**Lemme des rangs consécutifs (prouvé).** Si d et m sont voisins sur l'enveloppe et visités l'un juste après l'autre
(parmi les coins), la substitution garde l'ordre relatif des contacts de chaque arête de la fenêtre, donc sa bonté. Une
seule exception : une arête qui a d et m tous deux pour contacts devient ex æquo. Les paires possibles sont (E′, P₁₉₀)
et (P₃₅₀, S′), voisines sur l'enveloppe. Pour les paires d'appuis voisins (P₁₉₀, P₂₅₀), (P₂₅₀, P₂₉₀), (P₂₉₀, P₃₅₀),
échanger les deux ne change jamais la bonté. Pour (E′, P₁₉₀) et (P₃₅₀, S′), un mauvais ordre devient bon par échange
dans 4 ordres seulement : P₂₅₀ E′ P₁₉₀ S′ P₃₅₀ P₂₉₀, P₂₅₀ P₁₉₀ E′ P₃₅₀ S′ P₂₉₀ et leurs miroirs. Mais une telle paire de
coins voisins à rangs consécutifs n'existe pas toujours : beaucoup d'ordres de visite alternent.

**Règle testée : les rangs les plus proches.** Parmi les contractions valides, prendre celles dont les deux coins ont
l'écart de rang de visite minimal, dans les deux sens, et exiger qu'une d'elles vérifie l'implication.

| test | couples | la règle échoue |
|---|---|---|
| tous les types exacts × tous les ordres, 4 coins | 420 | 0 |
| idem, 5 coins | 11 100 | 0 |
| idem, 6 coins | 362 160 | 0 |
| 7 coins, 600 types tirés × tous les ordres | 1 512 000 | **24** |
| alcôves tirées, 300 ordres chacune, 8, 10, 14 coins | 45 166 | 0 |
| ordres poussés vers le minimum d'arêtes bonnes (montée de 3 000 échanges), 200 enveloppes à 8, 10, 12, 16, 20 coins | 1 000 | 0 |

**La règle des rangs les plus proches est donc fausse** : 24 couples à 7 coins où aucune contraction d'écart minimal
ne garde la mauvaiseté. Elle n'aurait de toute façon été utile que sur une enveloppe sans bonne corde, qui n'existe pas à
7 coins ; ses échecs ne contredisent pas la conjecture, ils montrent que le choix doit être plus fin. Ce qui tient
partout : **au moins une** contraction vérifie l'implication, dans tous les couples testés, 4 à 7 coins compris, et
dans les tests forcés. C'est l'énoncé de réduction à prouver, sans règle de choix explicite pour l'instant.

Les tests forcés sont les plus parlants : la montée laisse une seule arête bonne dans 971 enveloppes sur 1 000 (deux
dans les autres), et 17 368 fenêtres de contraction y sont toutes mauvaises : l'implication est vraiment mise à
l'épreuve.

Ce qui ne marche pas :

- Une direction fixe : supprimer le premier ou le dernier coin visité échoue (6 coins : 7 455 et 12 414 couples) ;
  supprimer le coin au cône le plus étroit échoue (60 couples à 6 coins).
- Une paire quelconque : sous stress à 8 coins, sur 111 paires testées dans les deux sens, 51 échouent dans les
  deux sens. Le choix de la paire compte.
- Le seul ordre des rangs : une contraction dont aucune arête de la fenêtre n'a de contact de rang strictement
  entre ceux de d et m garde la mauvaiseté sans rien savoir des bons ordres. Il en existe dans 88 % des couples à
  5 coins, 95 % à 8, 99,7 % à 20, pas toujours.
- Une suppression avec normale intermédiaire μ (le coin d s'étale entre ses deux voisins) : 11 échecs locaux sur
  4 471 fenêtres toutes mauvaises à 5 coins.

Où est la difficulté : pour un écart de rang g ≥ 2, des contacts de la fenêtre peuvent avoir un rang entre ceux de d
et m. Les voisins de d et de m sur l'enveloppe ne le peuvent pas, sinon l'écart ne serait pas minimal ; mais les
appuis lointains, si. La bonté n'est pas monotone quand une étiquette avance d'un cran : échanger deux voisins de rang
peut rendre bon un mauvais ordre, dans les deux sens, surtout pour les quatre paires (S′ ou E′, P₂₅₀ ou P₂₉₀), à
27 ordres par paire et par sens. La preuve doit
donc utiliser la structure des 432 bons ordres, pas seulement l'ordre des rangs.

## Preuve complète

Version à jour, sur le chemin continu et sans les étapes 1 et 2 ci-dessous : [preuve.md](preuve.md). Le tableau
garde la version polygonale d'origine.

Énoncé : tout chemin de longueur L (1-lipschitzien, partant de 0) qui sort de la forêt à toutes les rotations, non
réduit à un point, vérifie L ≥ 2. Avec le chemin de Gibbs, qui sort avec L = 2 (`escapeLength_two`, Lean), la
constante de Bellman vaut 2.

| étape | contenu | statut |
|---|---|---|
| 1. Courbes → lignes brisées | ligne brisée inscrite, sommets en position générale, longueur ≤ L + 1/n ; échelles lipschitziennes en la distance de Hausdorff des enveloppes, d'où L ≥ 2 (1 − εₙ) λ* − 1/n → L ≥ 2 λ* (§ Réduction) | à la main |
| 2. Ligne brisée → enveloppe et ordre de visite | les six contacts d'une arête de l'enveloppe sont des coins, visités une fois chacun ; ils ne dépendent que des normales ; perturbation des normales pour les cas limites, chaque contact perturbé restant un choix ex æquo valide de l'original | à la main |
| 3. Lemme 2, rotation | toute enveloppe, tout ordre de visite : une arête a P₂₅₀ ou P₂₉₀ visité strictement entre ses extrémités, ou un cône ≥ 160° dont l'arête entrante a P₂₅₀ = une extrémité | à la main, relu ; contrôlé sur tous les types jusqu'à 6 coins et 240 000 couples tirés jusqu'à 40 coins |
| 4. Lemme 1, ordres | P₂₅₀ ou P₂₉₀ entre S′ et E′ ⇒ ordre parmi les 432 bons | Lean (`good_of_between`) : 360 ordres, exactement `GoodOrder` |
| 5. Borne | bonne corde + sortie ⇒ L ≥ 2 (`good_chord_bound`, poids rationnels vérifiés par le noyau, axiomes standard) | Lean |
| 6. Conclusion | inf des longueurs ≥ 2, et ≤ 2 par Gibbs (`bellmanConstant_le_two`) | Lean pour ≤ 2 ; ≥ 2 par les étapes 1 à 5 |

Le théorème local (`gibbs_neighbourhood_bound`, Lean) n'est plus nécessaire à la borne : près de Gibbs, l'ordre forcé
est un des 32 ordres serrés, cas particulier des étapes 3 à 5. Il reste utile pour l'égalité : la borne est serrée
seulement par les ordres de `chord_bound`, et un chemin sans corde admissible a un rapport ≥ 2 / 0,9518 ≈ 2,101.

En Lean : toute la chaîne, menée directement sur les temps d'appui du chemin continu, sans polygone ni position
générale (`Chord/Maximizers.lean`, `Chord/Rotation.lean`, `Chord/Between.lean`, `Gibbs.lean`) :
`bellmanConstant_eq_two`, axiomes standard seulement.

## Ce qui manque

1. Relecture humaine : les définitions de `Basic.lean` (forêt, sortie, longueur) et la preuve à la main.
2. Relancer le run à tolérance 0,01 de `far_zone_search.py` avec le test corrigé (sans enjeu pour la preuve).

## Reproduire

Depuis `scripts/`, numpy, flottant :

- `python3 far_zone_search.py` (quelques secondes) : premier relevé, essai court ; `--full --workers 32` pour la
  recherche complète (environ 1 h par run sur gpu-ollama), `--report <fichier.jsonl>` pour la relire.
- `python3 far_zone_free_weights.py --workers 4` (10 s) : bons ordres, contrôle indépendant de la borne, recherche
  de chemins sans bonne corde.
- `python3 far_zone_badness.py --samples 20000 --descents 12 --workers 6` (16 s) : tirage et montées sur la
  mauvaiseté.
- `python3 far_zone_exact_types.py --corners 3 4 5 6 --workers 6` (2 min ; avec 7 : 15 min) : vérification exacte par
  types. Puis `python3 far_zone_hull_orders.py --corners 4 5 6 7 --polygons 300 --workers 6` (16 s), et `--corners 8 10 12 16`
  (12 min) : enveloppes et ordres de visite.
- `python3 far_zone_rotation.py --corners 3 4 5 6 --random-corners 8 10 20 40 --workers 6` (1 min 30) : les deux
  lemmes de l'argument de rotation.
- `python3 far_zone_contraction.py --corners 4 5 6 --stress-corners 8 12 --workers 4` : piste de la contraction
  (dépassée).
