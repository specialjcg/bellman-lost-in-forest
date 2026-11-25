import BellmanForest.ProofTree

/-!
# Proof trees over whole rotations

Fix a rational heading `u = (a + b i)/c` with `a² + b² = c²`. A plan escaping
the small forest of height `h' = H/K` from every start with heading `u` meets,
for each edge `e`, a point `q_e` of largest pairing with the turned edge
normal, and `Σ_e C_e · q_e ≥ 2cH` for the integer contact vectors
`C_e = c · 2K · conj(u) ℓ_e n_e`. Otherwise the three slacks have a positive
sum, and since the weighted normals of a triangle cancel, a translation keeps
the whole plan strictly inside.

A tree node stands for contacts `(rotation, edge)` met in order. A branching
node adds the three contacts of a new rotation at every position, a leaf
carries multipliers `ν_θ` and a radius `R`: if every suffix sum of
`ν_θ C_{θ,e}` along the sequence stays in the disc of radius `R`, the plan
is at least `Σ_θ ν_θ 2c_θH / R` long. The root only keeps the orders where
edge 0 of the first rotation comes before its edge 2: a plan walked
backwards meets the same contact points in the reverse order.
-/

open Real

namespace BellmanForest

/-! ### Integer contact vectors -/

/-- `2K ℓ_e n_e` for the base, right side and left side of the forest of
height `H/K`, whose inside is `W_e · z < edgeOffset H e`. -/
def edgeVector (H K : ℤ) : ℕ → ℤ × ℤ
  | 0 => (0, -2 * K)
  | 1 => (2 * H, K)
  | _ => (-2 * H, K)

def edgeOffset (H : ℤ) : ℕ → ℤ
  | 0 => 0
  | _ => H

/-- Pythagorean heading `(a + b i)/c`. -/
structure Heading where
  a : ℤ
  b : ℤ
  c : ℕ

def Heading.valid (heading : Heading) : Bool :=
  decide (0 < heading.c ∧ heading.a * heading.a + heading.b * heading.b = heading.c * heading.c)

/-- `c · conj(u) · W_e`: the edge vector seen from the frame turned by `u`. -/
def Heading.contact (heading : Heading) (H K : ℤ) (edge : ℕ) : ℤ × ℤ :=
  let vector := edgeVector H K edge
  (heading.a * vector.1 + heading.b * vector.2, heading.a * vector.2 - heading.b * vector.1)

noncomputable def pairing (vector : ℤ × ℤ) (point : ℂ) : ℝ :=
  vector.1 * point.re + vector.2 * point.im

noncomputable def Heading.unit (heading : Heading) : ℂ :=
  ⟨heading.a / heading.c, heading.b / heading.c⟩

theorem Heading.unit_norm {heading : Heading} (valid : heading.valid = true) :
    ‖heading.unit‖ = 1 := by
  simp only [Heading.valid, decide_eq_true_eq] at valid
  obtain ⟨positive, pythagoras⟩ := valid
  have c_pos : (0 : ℝ) < heading.c := by exact_mod_cast positive
  have pythagoras_real : (heading.a : ℝ) * heading.a + heading.b * heading.b =
      (heading.c : ℝ) * heading.c := by exact_mod_cast pythagoras
  have squared : ‖heading.unit‖ ^ 2 = 1 := by
    rw [Complex.sq_norm, Complex.normSq_apply]
    simp only [Heading.unit]
    field_simp
    linarith
  nlinarith [norm_nonneg heading.unit]

/-- Turning by `u` then pairing with `W_e`, times `c`, is pairing with `C_e`. -/
theorem Heading.pairing_contact (heading : Heading) (positive : 0 < heading.c) (H K : ℤ)
    (edge : ℕ) (point : ℂ) :
    (heading.c : ℝ) * pairing (edgeVector H K edge) (heading.unit * point) =
      pairing (heading.contact H K edge) point := by
  have c_pos : (0 : ℝ) < heading.c := by exact_mod_cast positive
  simp only [pairing, Heading.contact, Heading.unit, Complex.mul_re, Complex.mul_im]
  field_simp
  push_cast
  ring

theorem contact_sum (heading : Heading) (H K : ℤ) :
    heading.contact H K 0 + heading.contact H K 1 + heading.contact H K 2 = 0 := by
  simp only [Heading.contact, edgeVector, Prod.mk_add_mk, Prod.mk_eq_zero]
  constructor <;> ring

/-! ### Escaping a whole rotation -/

/-- Strictly inside the small forest of height `H/K` means inside the real one. -/
theorem mem_openForest {H K : ℕ} (H_pos : 0 < H) (K_pos : 0 < K)
    (below : (H : ℝ) / K ≤ height) {z : ℂ}
    (base : pairing (edgeVector H K 0) z < edgeOffset H 0)
    (right : pairing (edgeVector H K 1) z < edgeOffset H 1)
    (left : pairing (edgeVector H K 2) z < edgeOffset H 2) : z ∈ openForest := by
  simp only [pairing, edgeVector, edgeOffset] at base right left
  push_cast at base right left
  have K_real : (0 : ℝ) < K := by exact_mod_cast K_pos
  have H_real : (0 : ℝ) < H := by exact_mod_cast H_pos
  have above : 0 < z.im := by nlinarith
  have below_height : (H : ℝ) ≤ height * K := by rwa [div_le_iff₀ K_real] at below
  refine ⟨above, ?_⟩
  rcases abs_cases z.re with ⟨absolute, _⟩ | ⟨absolute, _⟩ <;> rw [absolute]
  · -- `2H x + K y < H` scaled by `height / h' ≥ 1`, the base term only helps.
    nlinarith [mul_le_mul_of_nonneg_right below_height above.le,
      mul_lt_mul_of_pos_left right (show (0 : ℝ) < height by linarith [height_pos])]
  · nlinarith [mul_le_mul_of_nonneg_right below_height above.le,
      mul_lt_mul_of_pos_left left (show (0 : ℝ) < height by linarith [height_pos])]

theorem pairing_add (vector : ℤ × ℤ) (first second : ℂ) :
    pairing vector (first + second) = pairing vector first + pairing vector second := by
  simp only [pairing, Complex.add_re, Complex.add_im]
  ring

/-- A plan escaping from every start with heading `u` meets, for each edge,
a contact point, and these satisfy `Σ_e C_e · q_e ≥ 2cH`. -/
theorem escape_contacts {H K : ℕ} (H_pos : 0 < H) (K_pos : 0 < K)
    (below : (H : ℝ) / K ≤ height) {heading : Heading} (valid : heading.valid = true)
    {γ : ℝ → ℂ} (continuous : Continuous γ) (origin : γ 0 = 0) {length : ℝ}
    (escapes : Escapes γ length) :
    ∃ times : ℕ → ℝ, (∀ edge, times edge ∈ Set.Icc 0 length) ∧
      (2 * heading.c * H : ℝ) ≤ ∑ edge ∈ Finset.range 3,
        pairing (heading.contact H K edge) (γ (times edge)) := by
  have unit := Heading.unit_norm valid
  have c_nat_pos : 0 < heading.c := by
    simp only [Heading.valid, decide_eq_true_eq] at valid
    exact valid.1
  have c_pos : (0 : ℝ) < heading.c := by exact_mod_cast c_nat_pos
  have K_real : (0 : ℝ) < K := by exact_mod_cast K_pos
  have H_real : (0 : ℝ) < H := by exact_mod_cast H_pos
  have zero_mem : (0 : ℂ) ∈ forest := by
    refine ⟨le_rfl, ?_⟩
    simp [height_pos.le]
  obtain ⟨_, ⟨after_start, before_end⟩, _⟩ := escapes 0 zero_mem 1 (by simp)
  have nonneg : 0 ≤ length := after_start.trans before_end
  have nonempty : (Set.Icc 0 length).Nonempty := Set.nonempty_Icc.mpr nonneg
  have maxima : ∀ edge : ℕ, ∃ time ∈ Set.Icc 0 length, ∀ other ∈ Set.Icc 0 length,
      pairing (heading.contact H K edge) (γ other) ≤
        pairing (heading.contact H K edge) (γ time) := by
    intro edge
    have pairing_continuous : Continuous fun time =>
        pairing (heading.contact H K edge) (γ time) := by
      unfold pairing
      fun_prop
    obtain ⟨time, within, largest⟩ :=
      isCompact_Icc.exists_isMaxOn nonempty pairing_continuous.continuousOn
    exact ⟨time, within, fun other inside => largest inside⟩
  choose times within largest using maxima
  refine ⟨times, within, ?_⟩
  by_contra small
  push Not at small
  simp only [Finset.sum_range_succ, Finset.sum_range_zero, zero_add] at small
  set best := fun edge => pairing (heading.contact H K edge) (γ (times edge)) with best_def
  -- Slacks `s_e = edgeOffset_e − M_e / c`, with a positive sum `3ε`.
  set slack := fun edge => (edgeOffset H edge : ℝ) - best edge / heading.c with slack_def
  set margin := (slack 0 + slack 1 + slack 2) / 3 with margin_def
  have margin_pos : 0 < margin := by
    simp only [margin_def, slack_def, edgeOffset]
    have total : (best 0 + best 1 + best 2) / heading.c < 2 * H := by
      rw [div_lt_iff₀ c_pos]
      simp only [best_def]
      linarith
    push_cast
    rw [add_div, add_div] at total
    linarith
  set start_im := (margin - slack 0) / (2 * K) with start_im_def
  set start : ℂ := ⟨(slack 1 - margin - K * start_im) / (2 * H), start_im⟩ with start_def
  have start_pairing : ∀ edge < 3,
      pairing (edgeVector H K edge) start = slack edge - margin := by
    intro edge small_edge
    interval_cases edge <;>
      simp only [pairing, edgeVector, start_def, start_im_def, margin_def] <;>
      push_cast <;> field_simp <;> ring
  have turned : ∀ edge < 3, ∀ time ∈ Set.Icc 0 length,
      pairing (edgeVector H K edge) (heading.unit * γ time) ≤ best edge / heading.c := by
    intro edge _ time inside
    rw [le_div_iff₀ c_pos, mul_comm, Heading.pairing_contact heading c_nat_pos]
    exact largest edge time inside
  have inside : ∀ time ∈ Set.Icc 0 length, start + heading.unit * γ time ∈ openForest := by
    intro time within_time
    have strictly : ∀ edge < 3, pairing (edgeVector H K edge)
        (start + heading.unit * γ time) < edgeOffset H edge := by
      intro edge small_edge
      rw [pairing_add, start_pairing edge small_edge]
      have bound := turned edge small_edge time within_time
      simp only [slack_def] at bound ⊢
      linarith
    exact mem_openForest H_pos K_pos below (strictly 0 (by norm_num)) (strictly 1 (by norm_num))
      (strictly 2 (by norm_num))
  have start_open := inside 0 ⟨le_rfl, nonneg⟩
  rw [origin, mul_zero, add_zero] at start_open
  obtain ⟨time, within_time, outside⟩ :=
    escapes start ⟨start_open.1.le, start_open.2.le⟩ heading.unit unit
  exact outside (inside time within_time)

/-! ### Leaves: contacts met in order -/

section Leaf

variable {α : Type*} (vector : α → ℤ × ℤ) (weight : α → ℕ)

/-- Suffix sums of `weight · vector` from the last item back; `none` as soon
as one leaves the disc of radius `radius`. -/
def suffixFold (radius : ℤ) : List α → Option (ℤ × ℤ)
  | [] => some (0, 0)
  | item :: rest =>
    match suffixFold radius rest with
    | some (sx, sy) =>
      let nx := sx + weight item * (vector item).1
      let ny := sy + weight item * (vector item).2
      if nx * nx + ny * ny ≤ radius * radius then some (nx, ny) else none
    | none => none

/-- Summation by parts: what the items pair with their points is at most the
pairing of the suffix sum with the current point plus `radius` times the
time left. -/
theorem suffixFold_le {γ : ℝ → ℂ} (lipschitz : LipschitzWith 1 γ) (place : α → ℝ) {radius : ℤ}
    (nonneg : 0 ≤ radius) :
    ∀ (items : List α) (sx sy : ℤ) (start length : ℝ),
      suffixFold vector weight radius items = some (sx, sy) →
      Reaches (fun item time => time = place item) start length items →
      (items.map fun item => (weight item : ℝ) * pairing (vector item) (γ (place item))).sum ≤
        pairing (sx, sy) (γ start) + radius * (length - start) := by
  have radius_nonneg : (0 : ℝ) ≤ radius := by exact_mod_cast nonneg
  intro items
  induction items with
  | nil =>
    intro sx sy start length folded reaches
    simp only [suffixFold, Option.some.injEq, Prod.mk.injEq] at folded
    obtain ⟨rfl, rfl⟩ := folded
    simp only [Reaches] at reaches
    simp only [List.map_nil, List.sum_nil, pairing, Int.cast_zero, zero_mul, add_zero]
    nlinarith
  | cons item rest previous =>
    intro sx sy start length folded reaches
    simp only [suffixFold] at folded
    cases suffix : suffixFold vector weight radius rest with
    | none => simp [suffix] at folded
    | some sums =>
      obtain ⟨sx₀, sy₀⟩ := sums
      simp only [suffix] at folded
      split_ifs at folded with inside
      simp only [Option.some.injEq, Prod.mk.injEq] at folded
      obtain ⟨rfl, rfl⟩ := folded
      obtain ⟨time, after, rfl, onwards⟩ := reaches
      have owed := previous sx₀ sy₀ (place item) length suffix onwards
      have inside_real :
          ((sx₀ + weight item * (vector item).1 : ℤ) : ℝ) *
              ((sx₀ + weight item * (vector item).1 : ℤ) : ℝ) +
            ((sy₀ + weight item * (vector item).2 : ℤ) : ℝ) *
              ((sy₀ + weight item * (vector item).2 : ℤ) : ℝ) ≤ (radius : ℝ) * radius := by
        exact_mod_cast inside
      have step := pairing_le_norm radius_nonneg inside_real (γ (place item) - γ start)
      have travel : ‖γ (place item) - γ start‖ ≤ place item - start := by
        have bound := lipschitz.dist_le_mul (place item) start
        rwa [dist_eq_norm, NNReal.coe_one, one_mul, Real.dist_eq, abs_of_nonneg (by linarith)]
          at bound
      have paid := mul_le_mul_of_nonneg_left travel radius_nonneg
      simp only [List.map_cons, List.sum_cons, pairing, Complex.sub_re, Complex.sub_im]
        at owed step ⊢
      push_cast at step owed ⊢
      nlinarith

end Leaf

/-- The three contacts of every rotation of `used`. -/
def triples (used : List ℕ) : List (ℕ × ℕ) := used.flatMap fun rotation =>
  [(rotation, 0), (rotation, 1), (rotation, 2)]

theorem sum_triples {used : List ℕ} {visits : List (ℕ × ℕ)} (perm : visits.Perm (triples used))
    (value : ℕ × ℕ → ℝ) :
    (visits.map value).sum =
      (used.map fun rotation => value (rotation, 0) + value (rotation, 1) +
        value (rotation, 2)).sum := by
  rw [(perm.map value).sum_eq]
  clear perm
  induction used with
  | nil => simp [triples]
  | cons rotation rest previous =>
    simp only [triples, List.flatMap_cons, List.map_append, List.sum_append, List.map_cons,
      List.sum_cons, List.map_nil, List.sum_nil] at previous ⊢
    rw [previous]
    ring

theorem sum_map_le {β : Type*} (items : List β) {small large : β → ℝ}
    (pointwise : ∀ item ∈ items, small item ≤ large item) :
    (items.map small).sum ≤ (items.map large).sum := by
  induction items with
  | nil => simp
  | cons item rest previous =>
    simp only [List.map_cons, List.sum_cons]
    exact add_le_add (pointwise item (by simp))
      (previous fun other inside => pointwise other (by simp [inside]))

/-! ### Trees -/

inductive RotationNode
  /-- Multipliers `(rotation, ν)` and the radius of the suffix disc. -/
  | leaf (radius : ℕ) (multipliers : List (ℕ × ℕ))
  /-- One child per insertion of the three contacts of `rotation`. -/
  | branch (rotation : ℕ) (children : List RotationNode)
  /-- Proved on its own, in another part. -/
  | cut

/-- Forest of height `heightNum / heightDen`, rotations `headings`. -/
structure RotationTree where
  heightNum : ℕ
  heightDen : ℕ
  target : ℚ
  headings : List Heading
  root : RotationNode

namespace RotationTree

variable (tree : RotationTree)

def heading (rotation : ℕ) : Heading := tree.headings.getD rotation ⟨1, 0, 1⟩

def contactOf (item : ℕ × ℕ) : ℤ × ℤ :=
  (tree.heading item.1).contact tree.heightNum tree.heightDen item.2

def weight (multipliers : List (ℕ × ℕ)) (rotation : ℕ) : ℕ :=
  (multipliers.lookup rotation).getD 0

def offset (rotation : ℕ) : ℤ := 2 * (tree.heading rotation).c * tree.heightNum

def leafValue (used : List ℕ) (multipliers : List (ℕ × ℕ)) : ℤ :=
  (used.map fun rotation => (weight multipliers rotation : ℤ) * tree.offset rotation).sum

def checkLeaf (used : List ℕ) (visits : List (ℕ × ℕ)) (radius : ℕ)
    (multipliers : List (ℕ × ℕ)) : Bool :=
  match suffixFold tree.contactOf (fun item => weight multipliers item.1) radius visits with
  | some _ => decide (0 < radius ∧
      tree.target.num * radius ≤ tree.target.den * tree.leafValue used multipliers)
  | none => false

end RotationTree

/-- Positions `(p₀, p₁, p₂)` of the contacts of edges 0, 1, 2 inserted one
after the other into `length` contacts, numbered `(p₀(n+2) + p₁)(n+3) + p₂`. -/
def insertionIndex (length first second third : ℕ) : ℕ :=
  (first * (length + 2) + second) * (length + 3) + third

def childVisits (visits : List (ℕ × ℕ)) (rotation index : ℕ) : List (ℕ × ℕ) :=
  let rest := index / (visits.length + 3)
  ((visits.insertIdx (rest / (visits.length + 2)) (rotation, 0)).insertIdx
    (rest % (visits.length + 2)) (rotation, 1)).insertIdx (index % (visits.length + 3))
    (rotation, 2)

theorem childVisits_insertionIndex (visits : List (ℕ × ℕ)) (rotation : ℕ) {first second third : ℕ}
    (second_small : second < visits.length + 2) (third_small : third < visits.length + 3) :
    childVisits visits rotation (insertionIndex visits.length first second third) =
      ((visits.insertIdx first (rotation, 0)).insertIdx second (rotation, 1)).insertIdx third
        (rotation, 2) := by
  have third_pos : 0 < visits.length + 3 := by omega
  have second_pos : 0 < visits.length + 2 := by omega
  have rest : insertionIndex visits.length first second third / (visits.length + 3) =
      first * (visits.length + 2) + second := by
    rw [insertionIndex, add_comm, Nat.add_mul_div_right _ _ third_pos, Nat.div_eq_of_lt third_small,
      zero_add]
  have last : insertionIndex visits.length first second third % (visits.length + 3) = third := by
    rw [insertionIndex, add_comm, Nat.add_mul_mod_self_right, Nat.mod_eq_of_lt third_small]
  have middle : (first * (visits.length + 2) + second) % (visits.length + 2) = second := by
    rw [add_comm, Nat.add_mul_mod_self_right, Nat.mod_eq_of_lt second_small]
  have front : (first * (visits.length + 2) + second) / (visits.length + 2) = first := by
    rw [add_comm, Nat.add_mul_div_right _ _ second_pos, Nat.div_eq_of_lt second_small, zero_add]
  simp only [childVisits, rest, last, middle, front]

theorem insertionIndex_lt {length first second third : ℕ} (first_small : first ≤ length)
    (second_small : second ≤ length + 1) (third_small : third ≤ length + 2) :
    insertionIndex length first second third < (length + 1) * (length + 2) * (length + 3) := by
  unfold insertionIndex
  have inner : first * (length + 2) + second < (length + 1) * (length + 2) := by nlinarith
  nlinarith

mutual
  /-- Checks `node` as the node of contacts `visits` over rotations `used`,
  taking the pairs in `assumed` as proved. -/
  def RotationTree.checkNode (tree : RotationTree) (assumed : List (List ℕ × List (ℕ × ℕ)))
      (used : List ℕ)
      (visits : List (ℕ × ℕ)) : RotationNode → Bool
    | .leaf radius multipliers => tree.checkLeaf used visits radius multipliers
    | .branch rotation children =>
      decide (rotation < tree.headings.length) &&
        decide (children.length =
          (visits.length + 1) * (visits.length + 2) * (visits.length + 3)) &&
        tree.checkChildren assumed used visits rotation 0 children
    | .cut => decide ((used, visits) ∈ assumed)

  /-- Checks `children`, the first of which is child number `index`. -/
  def RotationTree.checkChildren (tree : RotationTree) (assumed : List (List ℕ × List (ℕ × ℕ)))
      (used : List ℕ)
      (visits : List (ℕ × ℕ)) (rotation index : ℕ) : List RotationNode → Bool
    | [] => true
    | child :: rest =>
      tree.checkNode assumed (rotation :: used) (childVisits visits rotation index) child &&
        tree.checkChildren assumed used visits rotation (index + 1) rest
end

namespace RotationTree

variable (tree : RotationTree)

/-- The three orders of the first rotation's contacts with edge 0 before edge 2. -/
def rootVisits (rotation : ℕ) : List (List (ℕ × ℕ)) :=
  [[(rotation, 1), (rotation, 0), (rotation, 2)], [(rotation, 0), (rotation, 2), (rotation, 1)],
    [(rotation, 0), (rotation, 1), (rotation, 2)]]

def checkRoot (assumed : List (List ℕ × List (ℕ × ℕ))) : RotationNode → Bool
  | .branch rotation [first, second, third] =>
    decide (rotation < tree.headings.length) &&
      tree.checkNode assumed [rotation] [(rotation, 1), (rotation, 0), (rotation, 2)] first &&
      tree.checkNode assumed [rotation] [(rotation, 0), (rotation, 2), (rotation, 1)] second &&
      tree.checkNode assumed [rotation] [(rotation, 0), (rotation, 1), (rotation, 2)] third
  | _ => false

def checkContext : Bool :=
  decide (0 < tree.heightNum ∧ 0 < tree.heightDen) && tree.headings.all Heading.valid

def check : Bool := tree.checkContext && tree.checkRoot [] tree.root

/-- `times θ e` is a contact time of edge `e` for every rotation `θ`. -/
def Contacted (γ : ℝ → ℂ) (length : ℝ) (times : ℕ → ℕ → ℝ) : Prop :=
  ∀ rotation < tree.headings.length,
    (∀ edge, times rotation edge ∈ Set.Icc 0 length) ∧
      (tree.offset rotation : ℝ) ≤ ∑ edge ∈ Finset.range 3,
        pairing (tree.contactOf (rotation, edge)) (γ (times rotation edge))

/-- Every plan whose contacts over `used` are met in the order `visits` is at
least `target` long. -/
def Sound (used : List ℕ) (visits : List (ℕ × ℕ)) : Prop :=
  ∀ ⦃γ : ℝ → ℂ⦄ ⦃length : ℝ⦄ ⦃times : ℕ → ℕ → ℝ⦄, LipschitzWith 1 γ → γ 0 = 0 →
    tree.Contacted γ length times → (∀ rotation ∈ used, rotation < tree.headings.length) →
    visits.Perm (triples used) →
    Reaches (fun item time => time = times item.1 item.2) 0 length visits →
    (tree.target : ℝ) ≤ length

theorem leaf_sound {used : List ℕ} {visits : List (ℕ × ℕ)} {radius : ℕ}
    {multipliers : List (ℕ × ℕ)} (checked : tree.checkLeaf used visits radius multipliers = true) :
    tree.Sound used visits := by
  intro γ length times lipschitz origin contacted used_valid perm reaches
  unfold checkLeaf at checked
  cases folded :
      suffixFold tree.contactOf (fun item => weight multipliers item.1) radius visits with
  | none => simp [folded] at checked
  | some sums =>
    obtain ⟨sx, sy⟩ := sums
    simp only [folded, decide_eq_true_eq] at checked
    obtain ⟨positive, reached⟩ := checked
    have owed := suffixFold_le tree.contactOf (fun item => weight multipliers item.1) lipschitz
      (fun item => times item.1 item.2) (Int.natCast_nonneg radius) visits sx sy 0 length folded
      reaches
    have origin_pairing : pairing (sx, sy) (γ 0) = 0 := by simp [pairing, origin]
    rw [origin_pairing, zero_add, sub_zero, sum_triples perm] at owed
    dsimp only at owed
    have grouped : (tree.leafValue used multipliers : ℝ) ≤
        (used.map fun rotation =>
          (weight multipliers rotation : ℝ) * pairing (tree.contactOf (rotation, 0))
              (γ (times rotation 0)) +
            (weight multipliers rotation : ℝ) * pairing (tree.contactOf (rotation, 1))
              (γ (times rotation 1)) +
            (weight multipliers rotation : ℝ) * pairing (tree.contactOf (rotation, 2))
              (γ (times rotation 2))).sum := by
      rw [leafValue, Int.cast_list_sum, List.map_map]
      apply sum_map_le
      intro rotation inside
      simp only [Function.comp, Int.cast_mul, Int.cast_natCast]
      have reached := (contacted rotation (used_valid rotation inside)).2
      simp only [Finset.sum_range_succ, Finset.sum_range_zero, zero_add] at reached
      have weight_nonneg : (0 : ℝ) ≤ weight multipliers rotation := by positivity
      nlinarith [mul_le_mul_of_nonneg_left reached weight_nonneg]
    have radius_pos : (0 : ℝ) < radius := by exact_mod_cast positive
    have den_pos : (0 : ℝ) < tree.target.den := by exact_mod_cast tree.target.den_pos
    have reached_real : (tree.target.num : ℝ) * radius ≤
        tree.target.den * tree.leafValue used multipliers := by exact_mod_cast reached
    have target_eq : (tree.target : ℝ) = tree.target.num / tree.target.den := by
      exact_mod_cast (Rat.num_div_den tree.target).symm
    rw [target_eq, div_le_iff₀ den_pos]
    have value_le : (tree.leafValue used multipliers : ℝ) ≤ radius * length := by
      push_cast at owed
      linarith
    nlinarith [mul_le_mul_of_nonneg_left value_le den_pos.le]

theorem checkChildren_get (assumed : List (List ℕ × List (ℕ × ℕ))) (used : List ℕ)
    (visits : List (ℕ × ℕ)) (rotation : ℕ) :
    ∀ (children : List RotationNode) (index : ℕ),
      tree.checkChildren assumed used visits rotation index children = true →
      ∀ (offset : ℕ) (inside : offset < children.length),
        tree.checkNode assumed (rotation :: used) (childVisits visits rotation (index + offset))
          children[offset] = true := by
  intro children
  induction children with
  | nil => intro _ _ offset inside; simp at inside
  | cons child rest previous =>
    intro index checked offset inside
    simp only [checkChildren, Bool.and_eq_true] at checked
    cases offset with
    | zero => simpa using checked.1
    | succ offset =>
      have later := previous (index + 1) checked.2 offset (by simpa using inside)
      rw [show index + 1 + offset = index + (offset + 1) by omega] at later
      simpa using later

theorem triples_insert {used : List ℕ} {visits : List (ℕ × ℕ)} (perm : visits.Perm (triples used))
    (rotation : ℕ) {first second third : ℕ} (first_small : first ≤ visits.length)
    (second_small : second ≤ visits.length + 1) (third_small : third ≤ visits.length + 2) :
    (((visits.insertIdx first (rotation, 0)).insertIdx second (rotation, 1)).insertIdx third
      (rotation, 2)).Perm (triples (rotation :: used)) := by
  have first_length := List.length_insertIdx_of_le_length first_small (rotation, 0)
  have second_length := List.length_insertIdx_of_le_length (i := second)
    (as := visits.insertIdx first (rotation, 0)) (by omega) (rotation, 1)
  have inserted :=
    (List.perm_insertIdx (rotation, 2)
        ((visits.insertIdx first (rotation, 0)).insertIdx second (rotation, 1)) (i := third)
        (by omega)).trans
      (((List.perm_insertIdx (rotation, 1) (visits.insertIdx first (rotation, 0)) (i := second)
        (by omega)).trans
        ((List.perm_insertIdx (rotation, 0) visits first_small).cons _)).cons _)
  refine inserted.trans ?_
  have reversed : [(rotation, 2), (rotation, 1), (rotation, 0)].Perm
      [(rotation, 0), (rotation, 1), (rotation, 2)] :=
    List.reverse_perm [(rotation, 0), (rotation, 1), (rotation, 2)]
  simpa [triples] using reversed.append perm

theorem checkNode_sound {assumed : List (List ℕ × List (ℕ × ℕ))}
    (assumed_sound : ∀ pair ∈ assumed, tree.Sound pair.1 pair.2) :
    ∀ (node : RotationNode) (used : List ℕ) (visits : List (ℕ × ℕ)),
      tree.checkNode assumed used visits node = true → tree.Sound used visits
  | .leaf radius multipliers, used, visits, checked => tree.leaf_sound checked
  | .branch rotation children, used, visits, checked => by
    intro γ length times lipschitz origin contacted used_valid perm reaches
    simp only [checkNode, Bool.and_eq_true, decide_eq_true_eq] at checked
    obtain ⟨⟨rotation_valid, child_count⟩, children_checked⟩ := checked
    obtain ⟨contact_times, _⟩ := contacted rotation rotation_valid
    have meets := fun edge => (contact_times edge)
    obtain ⟨first, first_small, first_reaches⟩ :=
      reaches_insert (meets := fun item time => time = times item.1 item.2) (rotation, 0)
        (times rotation 0) rfl visits 0 length reaches (meets 0).1 (meets 0).2
    obtain ⟨second, second_small, second_reaches⟩ :=
      reaches_insert (meets := fun item time => time = times item.1 item.2) (rotation, 1)
        (times rotation 1) rfl _ 0 length first_reaches (meets 1).1 (meets 1).2
    obtain ⟨third, third_small, third_reaches⟩ :=
      reaches_insert (meets := fun item time => time = times item.1 item.2) (rotation, 2)
        (times rotation 2) rfl _ 0 length second_reaches (meets 2).1 (meets 2).2
    have first_length := List.length_insertIdx_of_le_length first_small (rotation, 0)
    have second_length := List.length_insertIdx_of_le_length (i := second)
      (as := visits.insertIdx first (rotation, 0)) second_small (rotation, 1)
    replace second_small : second ≤ visits.length + 1 := by omega
    replace third_small : third ≤ visits.length + 2 := by omega
    have inside : insertionIndex visits.length first second third < children.length := by
      rw [child_count]
      exact insertionIndex_lt first_small second_small third_small
    have child_checked := tree.checkChildren_get assumed used visits rotation children 0
      children_checked _ inside
    rw [zero_add, childVisits_insertionIndex visits rotation (by omega) (by omega)]
      at child_checked
    exact checkNode_sound assumed_sound _ _ _ child_checked lipschitz origin contacted
      (fun other member => by
        rcases List.mem_cons.mp member with same | earlier
        · exact same ▸ rotation_valid
        · exact used_valid other earlier)
      (triples_insert perm rotation first_small second_small third_small) third_reaches
  | .cut, used, visits, checked => by
    simp only [checkNode, decide_eq_true_eq] at checked
    exact assumed_sound _ checked
termination_by node => node
decreasing_by
  have member := List.getElem_mem inside
  have smaller := List.sizeOf_lt_of_mem member
  simp only [RotationNode.branch.sizeOf_spec]
  omega

/-- Checks the nodes of the given pairs one by one, assuming nothing. -/
def checkCuts : List (List ℕ × List (ℕ × ℕ)) → List RotationNode → Bool
  | [], [] => true
  | pair :: rest, node :: nodes => tree.checkNode [] pair.1 pair.2 node && checkCuts rest nodes
  | _, _ => false

theorem sound_of_checkCuts :
    ∀ (cuts : List (List ℕ × List (ℕ × ℕ))) (nodes : List RotationNode),
      tree.checkCuts cuts nodes = true → ∀ pair ∈ cuts, tree.Sound pair.1 pair.2
  | [], _, _ => by simp
  | _ :: _, [], checked => by simp [checkCuts] at checked
  | pair :: rest, node :: nodes, checked => by
    simp only [checkCuts, Bool.and_eq_true] at checked
    intro member inside
    rcases List.mem_cons.mp inside with same | later
    · subst same
      exact tree.checkNode_sound (assumed := []) (by simp) node _ _ checked.1
    · exact sound_of_checkCuts rest nodes checked.2 member later

def rootRotation : RotationNode → ℕ
  | .branch rotation _ => rotation
  | _ => 0

/-- When edge 0 of the first rotation is met before its edge 2, one of the
three root children applies. -/
theorem root_bound {assumed : List (List ℕ × List (ℕ × ℕ))}
    (assumed_sound : ∀ pair ∈ assumed, tree.Sound pair.1 pair.2) {γ : ℝ → ℂ} {length : ℝ}
    {times : ℕ → ℕ → ℝ} (lipschitz : LipschitzWith 1 γ) (origin : γ 0 = 0)
    (contacted : tree.Contacted γ length times) :
    ∀ root : RotationNode, tree.checkRoot assumed root = true →
      rootRotation root < tree.headings.length ∧
        (times (rootRotation root) 0 ≤ times (rootRotation root) 2 →
          (tree.target : ℝ) ≤ length)
  | .branch rotation [first, second, third], checked => by
    simp only [checkRoot, Bool.and_eq_true, decide_eq_true_eq] at checked
    obtain ⟨⟨⟨rotation_valid, first_checked⟩, second_checked⟩, third_checked⟩ := checked
    refine ⟨rotation_valid, fun ordered => ?_⟩
    obtain ⟨within, _⟩ := contacted rotation rotation_valid
    have used_valid : ∀ other ∈ [rotation], other < tree.headings.length := by
      simpa using rotation_valid
    have single : triples [rotation] = [(rotation, 0), (rotation, 1), (rotation, 2)] := by
      simp [triples]
    have sound := fun node visits
        (checked : tree.checkNode assumed [rotation] visits node = true) =>
      tree.checkNode_sound assumed_sound node [rotation] visits checked lipschitz origin contacted
        used_valid
    rcases le_total (times rotation 1) (times rotation 0) with middle_first | edge_zero_first
    · refine sound first _ first_checked (by rw [single]; exact List.Perm.swap _ _ _) ?_
      exact ⟨_, (within 1).1, rfl, _, middle_first, rfl, _, ordered, rfl, (within 2).2⟩
    rcases le_total (times rotation 1) (times rotation 2) with middle_second | middle_last
    · refine sound third _ third_checked (by rw [single]) ?_
      exact ⟨_, (within 0).1, rfl, _, edge_zero_first, rfl, _, middle_second, rfl, (within 2).2⟩
    · refine sound second _ second_checked (by rw [single]; exact (List.Perm.swap _ _ _).cons _) ?_
      exact ⟨_, (within 0).1, rfl, _, ordered, rfl, _, middle_last, rfl, (within 1).2⟩
  | .leaf _ _, checked => by simp [checkRoot] at checked
  | .cut, checked => by simp [checkRoot] at checked
  | .branch _ [], checked => by simp [checkRoot] at checked
  | .branch _ [_], checked => by simp [checkRoot] at checked
  | .branch _ [_, _], checked => by simp [checkRoot] at checked
  | .branch _ (_ :: _ :: _ :: _ :: _), checked => by simp [checkRoot] at checked

/-- Walking the plan backwards meets the same contact points. -/
theorem contacted_reverse {γ : ℝ → ℂ} {length : ℝ} {times : ℕ → ℕ → ℝ}
    (contacted : tree.Contacted γ length times) :
    tree.Contacted (fun time => γ (length - time) - γ length) length
      (fun rotation edge => length - times rotation edge) := by
  intro rotation rotation_valid
  obtain ⟨within, reached⟩ := contacted rotation rotation_valid
  refine ⟨fun edge => ⟨by linarith [(within edge).2], by linarith [(within edge).1]⟩, ?_⟩
  have cancel := contact_sum (tree.heading rotation) tree.heightNum tree.heightDen
  simp only [Prod.ext_iff, Prod.fst_add, Prod.snd_add, Prod.fst_zero, Prod.snd_zero] at cancel
  have cancel_x : (((tree.heading rotation).contact tree.heightNum tree.heightDen 0).1 : ℝ) +
      ((tree.heading rotation).contact tree.heightNum tree.heightDen 1).1 +
      ((tree.heading rotation).contact tree.heightNum tree.heightDen 2).1 = 0 := by
    exact_mod_cast cancel.1
  have cancel_y : (((tree.heading rotation).contact tree.heightNum tree.heightDen 0).2 : ℝ) +
      ((tree.heading rotation).contact tree.heightNum tree.heightDen 1).2 +
      ((tree.heading rotation).contact tree.heightNum tree.heightDen 2).2 = 0 := by
    exact_mod_cast cancel.2
  simp only [Finset.sum_range_succ, Finset.sum_range_zero, zero_add, sub_sub_cancel, pairing,
    contactOf, Complex.sub_re, Complex.sub_im] at reached ⊢
  linear_combination reached + (γ length).re * cancel_x + (γ length).im * cancel_y

theorem reverse_lipschitz {γ : ℝ → ℂ} (lipschitz : LipschitzWith 1 γ) (length : ℝ) :
    LipschitzWith 1 (fun time => γ (length - time) - γ length) := by
  refine LipschitzWith.of_dist_le_mul fun first second => ?_
  simp only [dist_sub_right, NNReal.coe_one, one_mul]
  calc dist (γ (length - first)) (γ (length - second))
      ≤ dist (length - first) (length - second) := by
        simpa using lipschitz.dist_le_mul (length - first) (length - second)
    _ = dist first second := by
        rw [Real.dist_eq, Real.dist_eq, show length - first - (length - second) =
          -(first - second) by ring, abs_neg]

/-- An escaping plan has contact times for every rotation of the tree. -/
theorem contacted_of_escapes (context : tree.checkContext = true)
    (below : (tree.heightNum : ℝ) / tree.heightDen ≤ height) {γ : ℝ → ℂ} {length : ℝ}
    (lipschitz : LipschitzWith 1 γ) (origin : γ 0 = 0) (escapes : Escapes γ length) :
    ∃ times, tree.Contacted γ length times := by
  simp only [checkContext, Bool.and_eq_true, decide_eq_true_eq, List.all_eq_true] at context
  obtain ⟨⟨H_pos, K_pos⟩, all_valid⟩ := context
  have each : ∀ rotation, ∃ times : ℕ → ℝ, rotation < tree.headings.length →
      (∀ edge, times edge ∈ Set.Icc 0 length) ∧
        (tree.offset rotation : ℝ) ≤ ∑ edge ∈ Finset.range 3,
          pairing (tree.contactOf (rotation, edge)) (γ (times edge)) := by
    intro rotation
    by_cases rotation_valid : rotation < tree.headings.length
    · have valid : (tree.heading rotation).valid = true := by
        simp only [heading, List.getD_eq_getElem?_getD, List.getElem?_eq_getElem rotation_valid,
          Option.getD_some]
        exact all_valid _ (List.getElem_mem rotation_valid)
      obtain ⟨times, within, reached⟩ :=
        escape_contacts H_pos K_pos below valid lipschitz.continuous origin escapes
      refine ⟨times, fun _ => ⟨within, ?_⟩⟩
      simp only [offset, contactOf]
      push_cast
      exact reached
    · exact ⟨fun _ => 0, fun inside => absurd inside rotation_valid⟩
  choose times chosen using each
  exact ⟨times, fun rotation rotation_valid => chosen rotation rotation_valid⟩

/-- A checked root, given its assumed cuts, bounds Bellman's constant. -/
theorem target_le_of_checkRoot (context : tree.checkContext = true)
    (below : (tree.heightNum : ℝ) / tree.heightDen ≤ height)
    {assumed : List (List ℕ × List (ℕ × ℕ))}
    (assumed_sound : ∀ pair ∈ assumed, tree.Sound pair.1 pair.2) {root : RotationNode}
    (checked : tree.checkRoot assumed root = true) :
    (tree.target : ℝ) ≤ bellmanConstant := by
  refine le_csInf ⟨2, by norm_num, escapeLength_two⟩ ?_
  rintro length ⟨_, γ, lipschitz, origin, escapes⟩
  obtain ⟨times, contacted⟩ := tree.contacted_of_escapes context below lipschitz origin escapes
  obtain ⟨_, forward⟩ := tree.root_bound assumed_sound lipschitz origin contacted root checked
  rcases le_or_gt (times (rootRotation root) 0) (times (rootRotation root) 2)
    with ordered | reversed
  · exact forward ordered
  · obtain ⟨_, backward⟩ := tree.root_bound assumed_sound (reverse_lipschitz lipschitz length)
      (by simp) (tree.contacted_reverse contacted) root checked
    exact backward (by linarith)

theorem target_le_bellmanConstant (checked : tree.check = true)
    (below : (tree.heightNum : ℝ) / tree.heightDen ≤ height) :
    (tree.target : ℝ) ≤ bellmanConstant := by
  simp only [check, Bool.and_eq_true] at checked
  exact tree.target_le_of_checkRoot checked.1 below (assumed := []) (by simp) checked.2

end RotationTree

end BellmanForest
