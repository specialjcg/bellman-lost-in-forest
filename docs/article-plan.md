# Plan d'article : la conjecture de Gibbs pour la forêt 80-80-20

Base : commit `1528834` (PR #15), `bellmanConstant_eq_two` dans `lean/BellmanForest/Gibbs.lean`.
Ce fichier prépare l'article, il n'en est pas le texte.

## 1. Inventaire

| Élément | Existe | Où | Manque |
|---|---|---|---|
| Énoncé formel | oui | `lean/BellmanForest/Basic.lean` (`forest`, `Escapes`, `EscapeLength`, `bellmanConstant`) | énoncé papier : forêt, plan 1-lipschitzien, sortie à toute rotation et translation |
| Historique, état de l'art | partiel | `docs/etat-de-l-art.md` (20 lignes) | Bellman 1955, Zalgaller, Besicovitch, Finch-Wetzel, Gibbs (github PhilipGibbs/Bellman), Temerev (gnomon, Lean), 2606.13987, 2608.01393 ; références à vérifier une à une |
| Borne ≤ 2 | oui, Lean | `Basic.lean` : `no_unit_equilateral_inside`, `escapeLength_two`, `bellmanConstant_le_two` | preuve papier : 10 arcs d'orientation, égalité serrée à 80° |
| Théorème de la corde (32 ordres serrés) | oui, Lean + papier | `Chord/Theorem.lean` `chord_bound` ; papier `docs/theoreme-local.md` § Cinq valeurs d'appui, § Sommation par parties | rédaction propre : trois rotations, cinq appuis, poids explicites |
| Corde à poids libres (360 ordres, S2) | oui, Lean ; papier partiel | `Chord/FreeWeights.lean` `free_path_le`, `Chord/FreeWeightTable.lean`, `Chord/FreeChord.lean` `good_chord_bound` ; papier `docs/zone-lointaine.md` § Théorème de la corde à poids libres | lemme papier général (poids libres, partage de la corde, disque de rayon R) ; table des certificats en annexe |
| Lemme 1 (appui lointain entre les bouts ⇒ bon ordre) | oui, Lean | `Chord/Between.lean` `good_of_between`, `exists_good_order` | énoncé papier ; preuve = vérification finie, à présenter comme telle |
| Lemme 2 (rotation) | oui, Lean ; papier en version polygonale | `Chord/Maximizers.lean` `isClosed_ordered`, `Chord/Rotation.lean` `no_strict_chain`, `far_support_between` ; papier `docs/zone-lointaine.md` § l'argument de rotation | réécrire la preuve papier sur le chemin continu, comme en Lean (voir S4) |
| Assemblage | oui, Lean | `Gibbs.lean` `chordContacts_of_tops`, `escape_bound`, `bellmanConstant_eq_two` | une page papier |
| Ordre forcé près de Gibbs | oui, Lean + papier | `Chord/Matching.lean`, `NearSupport.lean`, `Tilt.lean`, `Neighbourhood.lean` ; `docs/theoreme-local.md` § Près de Gibbs | hors du chemin de la preuve depuis S1 : remarque ou annexe |
| Deux segments, corde sur un coin | oui, Lean | `Chord/TwoSegments.lean`, `Chord/Corner.lean` | hors du chemin : corollaire ou rien |
| Figures | aucune | — | forêt + chemin de Gibbs ; les 9 rotations serrées ; repère de la corde et 5 directions d'appui ; schéma du lemme 2 (pas de 160°, 9 pas = 4 tours) ; graphe des dépendances |
| Certificats numériques | oui | `scripts/gen_free_weight_certificates.py --lean` → `FreeWeightTable.lean`, 328 certificats ; vérifiés par `decide +kernel` ; `--all-orders` redonne les 400 | annexe : table, procédure de régénération |
| Contrôles numériques | oui | `scripts/far_zone_*.py`, `local_certificate.py`, `multi_vertex_test.py` ; commandes dans `docs/zone-lointaine.md` § Reproduire | annexe courte : ils ne portent pas la preuve, seulement l'exploration |
| Bornes par grille (1,969, 1,975) | oui | `RotationTree.lean`, `Trees/Grid20` | section historique seulement ; Grid20 à reconstruire contre le `Basic.lean` actuel |
| Correspondance lemme ↔ Lean | dispersée | `lean/README.md`, ce fichier § 2 | table finale dans l'article |
| Taille, temps de build | oui | chemin de `Gibbs.lean` après S1 et S2 : 16 modules, 2 854 lignes (avant : 19, 3 773). Reconstruction depuis `FreeWeightTable` : 3 min 22 s réels (`Between` 56 s, `decide +kernel` sur 720 ordres) | temps d'un build propre du projet, cache Mathlib seul |
| Relecture humaine | non | — | définitions de `Basic.lean` et preuve papier |

Le tableau « Preuve complète » de `docs/zone-lointaine.md` est périmé. Il marque les étapes 1 à 4 « à la main » et
passe par des lignes brisées, alors que la preuve Lean travaille directement sur le chemin continu.

## 2. Structure de la preuve

1. **Borne supérieure.** Le chemin de Gibbs sort (`bellmanConstant_le_two`).
2. **Temps d'appui.** Pour tout angle θ, le chemin continu sur [0, L] atteint son appui dans la direction θ
   (`exists_isTop`). Pour deux fonctions d'angle continues, l'ensemble des θ où tous les temps d'appui de la
   première précèdent ceux de la seconde est fermé (`isClosed_ordered`).
3. **Lemme 2, rotation.** Il existe une direction dont deux temps d'appui encadrent un temps d'appui à ±160°
   (`far_support_between`). Sinon, la connexité de ℝ donne un ordre fixe, et 9 × 160° = 4 × 360° le contredit
   (`no_strict_chain`).
4. **Repère.** Cette direction donne la corde, ses deux bouts et un appui à 250° ou 290°. Les quatre autres
   contacts sont pris aux temps d'appui (`chordContacts_of_tops`).
5. **Lemme 1, ordres.** Un appui à 250° ou 290° entre les deux bouts donne l'un des 360 ordres, tous bons
   (`good_of_between`). Le tri des temps avec départage donne l'ordre suivi (`exists_good_order`).
6. **Corde à poids libres.** Dans un bon ordre, un plan qui sort a une longueur ≥ 2 (`good_chord_bound`). Les 32
   ordres serrés passent par `chord_bound`, les autres par des certificats rationnels (`free_path_le`, `Entry.bound`).
7. **Conclusion.** `escape_bound`, puis `bellmanConstant_eq_two`.

Dépendances Lean : `Gibbs → {Between → FreeChord → FreeWeightTable → IntervalCheck → FreeWeights → Theorem →
FiveSupports → EscapeReal → PartialSums}`, `Gibbs → Rotation → Maximizers → PartialSums` (avant S1 : `Maximizers → Tilt → NearSupport → Matching`).

## 3. Simplifications

S1 et S2 sont appliquées. S3 à S6 restent des propositions.

Chaque simplification doit garder un build vert, aucun `sorry` et `#print axioms bellmanConstant_eq_two` standard.

| # | Simplification | Gain | Coût, risque |
|---|---|---|---|
| S1 (fait) | `exists_isTop` appelle directement la compacité au lieu de `exists_top` ; `Maximizers.lean` importe `PartialSums` au lieu de `Tilt` | `Matching`, `NearSupport` et `Tilt` (850 lignes) sortent du chemin de `Gibbs.lean`. L'ordre forcé n'est plus une étape de la preuve : il devient une remarque, à présenter ainsi | très faible : un seul nom de `Tilt` est utilisé par la chaîne finale (vérifié par grep). `Tilt` garde une copie ou importe `Maximizers` |
| S2 (fait) | Restreindre la corde à poids libres aux 360 ordres du lemme 1 (générateur filtré, `--all-orders` pour les 720) | table de 400 à 328 certificats, `GoodOrder` = exactement les 360 ordres ; l'énoncé papier porte sur 360 ordres | faible : filtre dans le générateur, `GoodOrder` redéfini. Les 432 ordres peuvent rester un résultat annexe |
| S3 | Quotienter les ordres par leurs symétries : échange des bouts (0 ↔ 4), renversement du temps, miroir (0 ↔ 4, 190 ↔ 350, 250 ↔ 290) | les 360 ordres forment 48 orbites (6 contiennent des ordres serrés) : 42 certificats au lieu de 328, table lisible en annexe. Avec seulement bouts + renversement : 90 orbites, 82 certificats | moyen. L'échange des bouts existe déjà (`swapEnds`). Renversement : les sommes partielles changent de signe, le disque est symétrique ; lemme sur `free_path_le` à écrire. Miroir : forêt isocèle symétrique, plan conjugué ; lemmes de réflexion pour `Escapes` et les trois rotations à écrire. Les trois ensembles (432, 360) sont fermés par ces symétries (vérifié en Python) |
| S4 | Preuve papier calquée sur le Lean continu, sans lignes brisées ni position générale | supprime les étapes 1 et 2 du tableau de `zone-lointaine.md` (réduction de Hausdorff, perturbation des normales) | aucun côté Lean ; réécriture du texte |
| S5 | Corollaires hors chemin (`TwoSegments`, `Corner`, `Neighbourhood`) en remarques | article centré sur 7 étapes | aucun |
| S6 | Piste ouverte : remplacer les certificats par une famille de poids paramétrée, avec une preuve close par orbite | zéro dépendance au calcul | inconnu ; recherche, pas une simplification sûre |

Ordre recommandé ensuite : S3 avec bouts + renversement, puis le miroir si le gain le justifie. S4 et S5
sont du texte. Une simplification par commit, chacune avec son build et son `#print axioms`.

## 4. Plan de l'article

1. Introduction : problème de Bellman, forêts résolues, la forêt 80-80-20 et la conjecture de Gibbs, résultat,
   formalisation Lean.
2. Cadre : forêt, plans, sortie, constante ; fonction d'appui ; sortir à rotation fixée ⇔ trois contacts.
3. Borne supérieure : le chemin de Gibbs sort (triangle équilatéral unité).
4. Corde et cinq appuis : trois rotations où la corde longe un bord, sommation par parties, 32 ordres serrés.
5. Poids libres : lemme général, bons ordres, certificats rationnels (renvoi à l'annexe A).
6. Rotation : temps d'appui, fermeture, lemme 2, lemme 1.
7. Preuve du théorème principal.
8. Formalisation : définitions Lean citées en entier, table lemme ↔ théorème, axiomes, taille, temps de build,
   certificats vérifiés par le noyau sans `native_decide`.
9. Remarques : ordre forcé près de Gibbs, deux segments, bornes par grille (1,969 ; 1,975) et leur plafond,
   unicité du minimum (ouverte).
- Annexe A : table des certificats (42 orbites après S3, sinon 328 ou 400 lignes en fichier).
- Annexe B : reproduction (commandes Lean et scripts).

## 5. Décisions à prendre

- Langue de l'article (anglais pour arXiv ?) et format (LaTeX ?).
- S3 : l'appliquer, avec ou sans le miroir.
- Relecteur humain pour `Basic.lean` et la preuve papier.
- Grid20 : reconstruire contre le `Basic.lean` actuel, ou retirer de l'article.
