# Preuve de la conjecture de Gibbs pour la forêt 80-80-20

2026-12-10 · preuve papier calquée sur le Lean, à relire par un humain · #bellman #preuve

Preuve directe sur le chemin continu : aucune ligne brisée, aucune position générale, aucune perturbation. Chaque
lemme renvoie à son théorème Lean (`lean/BellmanForest/`), tous prouvés avec les axiomes standard seulement. Elle
remplace les étapes 1 et 2 de la « Preuve complète » de [zone-lointaine.md](zone-lointaine.md), qui passaient par
des lignes brisées.

## Énoncé

- **Forêt.** F, le triangle isocèle de base 1 et d'angles 80°, 80°, 20°, sa base sur l'axe réel, symétrique par
  rapport à l'axe imaginaire, de hauteur H = tan 80° / 2. On note F° son intérieur. Côtés de longueur
  ℓ = 1 / (2 sin 10°).
- **Plan.** γ : ℝ → ℂ, 1-lipschitzien, γ(0) = 0, parcouru pendant [0, L]. Sa longueur est au plus L.
- **Sortie.** γ sort en L si, pour tout départ p ∈ F et tout cap unitaire u, il existe t ∈ [0, L] avec
  p + u·γ(t) ∉ F° (`Escapes`).
- **Constante.** B = inf { L ≥ 0 : un plan sort en L } (`bellmanConstant`).

**Théorème.** B = 2 (`bellmanConstant_eq_two`).

La borne B ≤ 2 vient du chemin de Gibbs, deux segments unité à 60°. Il sort parce qu'aucun triangle équilatéral de
côté 1 ne tient dans F° (`no_unit_equilateral_inside`, `bellmanConstant_le_two`). Le reste de ce document prouve
L ≥ 2 pour tout plan qui sort en L.

## Notations

- ⟨v, z⟩ = Re v · Re z + Im v · Im z (`pair`). Pour un angle θ, e(θ) = (cos θ, sin θ).
- s = sin 10°, c = cos 10°. Donc sin 20° = 2sc et cos 20° = 2c² − 1.

**Temps d'appui.** Pour un angle θ, T(θ) est l'ensemble des t ∈ [0, L] qui maximisent ⟨e(θ), γ(t)⟩ (`IsTop`).
- T(θ) est non vide pour L ≥ 0 : fonction continue sur un compact (`exists_isTop`).
- T(θ + 360°) = T(θ) (`isTop_add_turns`).
- On note h(θ) la valeur maximale, appelée l'appui dans la direction θ.

## Lemme A : sortir à rotation fixée

Fixons le cap u. F° s'écrit { z : ⟨W_e, z⟩ < c_e } pour ses trois bords e :
- W_e = 2ℓ_e n_e, avec n_e la normale sortante et ℓ_e la longueur du bord ;
- Σ W_e = 0 et Σ c_e = 2H.

**Lemme A.** Si γ sort en L, alors Σ_e max_{t ∈ [0,L]} ⟨W_e, u·γ(t)⟩ ≥ 2H (`escape_contacts_real`).

*Preuve.*
- Posons m_e = max_t ⟨W_e, uγ(t)⟩ et supposons Σ m_e < 2H.
- Alors δ = (Σ (c_e − m_e)) / 3 > 0, et les nombres x_e = c_e − m_e − δ ont une somme nulle.
- Deux des W_e sont indépendants et Σ W_e = 0. On trouve donc p avec ⟨W_e, p⟩ = x_e pour les trois bords.
- Alors ⟨W_e, p + uγ(t)⟩ ≤ x_e + m_e = c_e − δ < c_e pour tout t et tout bord : le plan reste dans F°.
- p = p + uγ(0) est donc dans F°, a fortiori dans F, et le plan ne sort pas : contradiction. ∎

En divisant par 2 : Σ_e ℓ_e h_u(n_e) ≥ H, où h_u est l'appui du plan tourné par u.

## Lemme B : les trois rotations d'une corde

**Repère.** On fixe une direction θ et on tourne le plan pour que θ devienne 90° (`headingFrame`). Dans ce repère :
- 90° est la direction de la corde ;
- θ + 100° devient 190°, θ + 160° devient 250°, θ − 160° devient 290°, θ + 260° devient 350° (`pair_frame_*`).

Les angles extérieurs de la forêt valent 100° aux angles de base et 160° au sommet. Trois rotations posent un bord
de la forêt sur la direction 90° :

| rotation | bord sur 90° | autres normales | lemme A, multiplié par 2 sin 10° |
|---|---|---|---|
| 20° | côté gauche | 190° (base), 290° (côté droit) | c ≤ 2s·h(190°) + h(290°) + h(90°) |
| 120° | base | 190°, 350° (côtés) | c ≤ 2s·h(90°) + h(190°) + h(350°) |
| 220° | côté droit | 350° (base), 250° (côté gauche) | c ≤ 2s·h(350°) + h(90°) + h(250°) |

Ces inégalités viennent du lemme A, des identités `rotation20`, `rotation120` et `rotation220` (`FiveSupports.lean`),
et de 2H·sin 10° = cos 10° (`two_height_mul`). Leur assemblage est `chord_rotations`.

## Lemme C : la corde à poids libres

**Contacts.** Six temps, indexés 0 à 5, dans le repère de la corde :

| indice | 0 | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|---|
| contact | S | P₁₉₀ | P₂₅₀ | P₂₉₀ | E | P₃₅₀ |
| temps d'appui dans la direction | 90° | 190° | 250° | 290° | 90° | 350° |

S et E sont les deux bouts de la corde. Ils ont le même appui h(90°), pas forcément le même temps (`ChordContacts`).

**Poids.** On prend :
- y₂₀, y₁₂₀, y₂₂₀ ≥ 0, de somme Y > 0 ;
- un partage α réel ;
- A = y₂₀ + y₂₂₀ + 2s·y₁₂₀.

On en tire les vecteurs (`FreeWeights.vectors`) :

    v_S = α·A·e(90°)                 v_E = (1 − α)·A·e(90°)
    v₁₉₀ = (2s·y₂₀ + y₁₂₀)·e(190°)    v₃₅₀ = (2s·y₂₂₀ + y₁₂₀)·e(350°)
    v₂₅₀ = y₂₂₀·e(250°)               v₂₉₀ = y₂₀·e(290°)

Ils sont de somme nulle (`balanced`), par c² + s² = 1.

En sommant les trois inégalités du lemme B avec les poids y₂₀, y₁₂₀, y₂₂₀, et en partageant h(90°) = ⟨e(90°), γ(t_S)⟩
= ⟨e(90°), γ(t_E)⟩ en α et 1 − α :

    Y·c ≤ Σ_k ⟨v_k, γ(t_k)⟩                                        (`free_lower`)

**Sommation par parties.** On suppose que le plan rencontre les contacts dans l'ordre σ, c'est-à-dire
t_{σ(0)} ≤ … ≤ t_{σ(5)}. Les sommes partielles V_j = v_{σ(0)} + … + v_{σ(j)} vérifient V₅ = 0. Donc

    Σ_k ⟨v_k, γ(t_k)⟩ = − Σ_{j<5} ⟨V_j, γ(t_{σ(j+1)}) − γ(t_{σ(j)})⟩ ≤ max_j |V_j| · (t_{σ(5)} − t_{σ(0)}) ≤ max_j |V_j| · L,

le plan étant 1-lipschitzien (`path_sum_le`, `free_path_le`). La même borne vaut si le plan rencontre les contacts
dans l'ordre inverse.

**Bon ordre.** Un ordre σ est bon s'il existe des poids et un partage tels que toutes les sommes partielles vérifient
|V_j| ≤ c·Y/2.

**Lemme C.** Si un plan qui sort rencontre les six contacts d'une corde dans un bon ordre, alors L ≥ 2
(`good_chord_bound`). *Preuve* : Y·c ≤ (c·Y/2)·L. ∎

## Lemme D : les ordres utiles sont bons

On s'intéresse aux ordres où P₂₅₀ ou P₂₉₀ est strictement entre S et E. Il y en a 360 sur 720.

**Lemme D.** Ces 360 ordres sont tous bons (`good_of_between`, vérifié par le noyau sur les 720 ordres).

*Preuve.* Trois symétries gardent un ordre bon, avec des sommes partielles de mêmes normes (`Chord/Symmetry.lean`) :

| symétrie | ordre | poids | effet sur les vecteurs |
|---|---|---|---|
| échange des bouts | S ↔ E | α ↦ 1 − α | mêmes vecteurs, renommés |
| miroir | S ↔ E, 190° ↔ 350°, 250° ↔ 290° | y₂₀ ↔ y₂₂₀, α ↦ 1 − α | chaque vecteur réfléchi par l'axe vertical, renommé |
| renversement | lu à l'envers | inchangés | sommes partielles opposées, car Σ v = 0 |

Elles engendrent un groupe d'ordre 8, qui découpe les 360 ordres en 48 orbites.

- **6 orbites, 32 ordres serrés.** S et P₁₉₀, puis P₂₅₀ et P₂₉₀, puis E et P₃₅₀, libres dans chaque paire, à
  échange S ↔ E et renversement près. On prend les poids fixes du théorème de la corde : y₂₀ = y₂₂₀ et α = 1/2.
  - Les sommes partielles sont calculées en forme close dans [theoreme-local.md](theoreme-local.md), § Sommation par
    parties.
  - Deux d'entre elles atteignent la borne exactement : ce sont, au signe près, les directions des deux côtés de
    Gibbs.
  - Les autres restent dessous, par tan 10° < 2 − √3, tan 20° < 1/√3 et cos 10° > 1/2 (`chord_bound`, `admissible_le`).
- **42 orbites, 328 ordres.** Chaque orbite a un certificat à poids rationnels (`FreeWeightTable.lean`, produit par
  `scripts/gen_free_weight_certificates.py`). La vérification est exacte (`Entry.check`, `decide +kernel`) :
  - s est encadré dans [0,173647 ; 0,17365], comme racine de 8s³ − 6s + 1 dans ]0, 7/40[ (sin 30° = 1/2), et c par
    c² = 1 − s² (`SineBracket.lean`) ;
  - chaque somme partielle est bornée par arithmétique d'intervalles rationnels, et son carré comparé à
    (c_bas·Y/2)².
  - Avec Y = 2, donc une borne c : marge minimale c² − |V_j|² ≥ 0,094. Pire rapport max |V_j| / c : 0,9464.

Les 360 ordres sont exactement ceux de `GoodOrder`. 72 autres ordres sont bons aussi (432 en tout, option
`--all-orders`), mais la preuve n'en a pas besoin. ∎

## Lemme E : la rotation

**Lemme E.** Il existe un angle θ et des temps a, b ∈ T(θ), c ∈ T(θ + 160°) ∪ T(θ − 160°) avec a ≤ c ≤ b
(`far_support_between`). Les égalités sont permises, et a = b aussi.

*Preuve.* On suppose le contraire.
- **Deux ensembles.**
  - A est l'ensemble des θ tels qu'il existe a ∈ T(θ) et c ∈ T(θ + 160°) avec a ≤ c.
  - B est l'ensemble des θ tels qu'il existe c ∈ T(θ + 160°) et a ∈ T(θ) avec c ≤ a.
- **Fermés** (`isClosed_ordered`). Le graphe {(θ, a, c) : a ∈ T(θ), c ∈ T(θ + 160°), a ≤ c} est fermé dans
  ℝ × [0, L]², par continuité de (θ, t) ↦ ⟨e(θ), γ(t)⟩. A est sa projection sur ℝ, fermée car [0, L]² est compact.
  Même argument pour B.
- **Recouvrement.** Pour tout θ, on prend a ∈ T(θ) et c ∈ T(θ + 160°). Alors a ≤ c ou c ≤ a.
- **Disjoints.** Soit θ ∈ A ∩ B, avec a ≤ c et c′ ≤ a′, où a, a′ ∈ T(θ) et c, c′ ∈ T(θ + 160°).
  - Si c ≤ a′ : a ≤ c ≤ a′, contraire à l'hypothèse (direction θ, bouts a et a′).
  - Sinon c′ ≤ a′ < c : a′ ∈ T((θ + 160°) − 160°) tombe entre c′ et c, deux temps de la direction θ + 160°. Contraire
    à l'hypothèse aussi.
- **Connexité.** A est fermé, et son complémentaire B l'est aussi. ℝ est connexe, donc A = ℝ ou A = ∅.
  - Si A = ℝ : B = ∅. Pour tout θ, tout a ∈ T(θ) et tout c ∈ T(θ + 160°), on a a < c. On choisit t₀ ∈ T(0°) et des
    tᵢ ∈ T(i·160°) pour i = 1, …, 8. Comme 9 × 160° = 4 × 360°, on a t₀ ∈ T(9 × 160°). D'où
    t₀ < t₁ < … < t₈ < t₀ : contradiction.
  - Si A = ∅ : pour tout θ, tout c ∈ T(θ + 160°) et tout a ∈ T(θ), on a c < a. Les temps croissent donc strictement à
    chaque pas de −160°, et neuf pas font −4 tours : même contradiction (`no_strict_chain`). ∎

## Lemme F : un ordre trié

**Lemme F.** Soient six temps avec t_S ≤ t_P ≤ t_E ou t_E ≤ t_P ≤ t_S, pour P = P₂₅₀ ou P₂₉₀. Alors il existe un
ordre σ, suivi par le plan (t_{σ(0)} ≤ … ≤ t_{σ(5)}), où P est strictement entre S et E (`exists_good_order`).

*Preuve.* On trie les contacts par (temps, priorité) dans l'ordre lexicographique (`sorted_between`), avec la priorité
0 pour le premier bout, 1 pour P, 2 pour le second bout et 3 pour les autres. Les ex æquo sont alors départagés dans
l'ordre bout, P, bout. ∎

## Preuve du théorème

1. Soit γ qui sort en L. Alors L ≥ 0 : la sortie depuis 0 avec le cap 1 donne un t ∈ [0, L].
2. Le lemme E donne θ, a, b ∈ T(θ) et c ∈ T(θ ± 160°) avec a ≤ c ≤ b.
3. Dans le repère de la direction θ :
   - γ(a) et γ(b) réalisent l'appui à 90°. Ce sont S et E, à t_S = a et t_E = b.
   - c est un temps d'appui à 250° (si θ + 160°) ou à 290° (si θ − 160°).
   - On prend les quatre autres contacts parmi les temps d'appui à 190°, 250° ou 290°, et 350° (`chordContacts_of_tops`).
4. Le lemme F donne un ordre suivi où P₂₅₀ ou P₂₉₀ est strictement entre S et E. Le lemme D le dit bon, et le
   lemme C donne L ≥ 2 (`escape_bound`).
5. Donc B ≥ 2. Avec B ≤ 2 : B = 2. ∎

Remarques.
- La « corde » est une droite d'appui touchée en γ(a) et γ(b) : aucune enveloppe convexe, aucun polygone.
- Les temps d'appui ex æquo ne gênent pas, car les lemmes E et F acceptent les égalités. C'est pourquoi la position
  générale et la perturbation des normales de la version polygonale deviennent inutiles.
- L'ordre forcé près de Gibbs (`gibbs_neighbourhood_bound`) n'intervient pas : près de Gibbs, l'ordre est l'un des
  32 ordres serrés, cas particulier des lemmes D et E.

## Correspondance avec le Lean

| Lemme | Lean | Fichier |
|---|---|---|
| B ≤ 2 | `bellmanConstant_le_two` | `Basic.lean` |
| Temps d'appui | `IsTop`, `exists_isTop`, `isTop_add_turns` | `Chord/Maximizers.lean` |
| A | `escape_contacts_real` | `Chord/EscapeReal.lean` |
| B | `rotation20/120/220`, `chord_rotations` | `Chord/FiveSupports.lean`, `Chord/Theorem.lean` |
| C | `free_lower`, `free_path_le`, `good_chord_bound` | `Chord/FreeWeights.lean`, `Chord/FreeChord.lean` |
| D, ordres serrés | `chord_bound`, `admissible_le` | `Chord/Theorem.lean`, `Chord/PartialSums.lean` |
| D, certificats | `Entry.check`, `Entry.Valid.bound`, `freeWeightTable_checked` | `Chord/IntervalCheck.lean`, `Chord/FreeWeightTable.lean` |
| D, symétries | `Entry.orbit`, `Entry.Valid.orbit` | `Chord/Symmetry.lean` |
| D, énumération | `good_of_between` | `Chord/Between.lean` |
| E | `isClosed_ordered`, `no_strict_chain`, `far_support_between` | `Chord/Maximizers.lean`, `Chord/Rotation.lean` |
| F | `sorted_between`, `exists_good_order` | `Chord/Between.lean` |
| Théorème | `chordContacts_of_tops`, `escape_bound`, `bellmanConstant_eq_two` | `Gibbs.lean` |

## À relire

- Les définitions de `Basic.lean`.
  - La sortie exige p ∈ F, un départ fermé, et un point hors de F°, sortie au bord comprise.
  - Les plans sont 1-lipschitziens et partent de 0.
- Le lemme A dans le cas dégénéré d'un plan réduit à un point : L ≥ 0 suffit, la conclusion L ≥ 2 vient ensuite.
- Le passage des contacts du repère tourné aux temps d'appui du plan (`pair_frame_*`).
