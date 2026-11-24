import BellmanForest.Basic
import BellmanForest.Certificate

/-!
# Proof trees for lower bounds

The forest is shrunk to a rational height `h' ≤ height`: every placement of
the small forest is one of the real forest, and leaving the real forest means
leaving the small one, so a bound proved for `h'` holds for the real problem.
Placements are rational: a start inside the small forest and a Pythagorean
direction `ux² + uy² = 1`. Leaving placement `P` through edge `e` is then a
rational half-plane on the path point.

A tree node stands for visits `(placement, edge)` to meet in order, the root
for none. A closed node carries a certificate reaching the target. A
branching node names a placement `P` and holds one child per insertion of
`(P, e)` into its visits, at every position with every edge. A plan escaping
every placement leaves `P` at some time through some edge, so one insertion
is met in order: following those children down reaches a closed node.

`Tree.check` visits each node once and runs in the kernel
(`decide +kernel`) on the generated trees.

A large tree is checked in parts so no kernel run holds all of it: its top
marks some subtrees as `cut`, each checked on its own as `Tree.Sound` for
its visits, and `Tree.sound_of_checkNode` lets the top assume them.
-/

open Real

namespace BellmanForest

/-- Half-plane `offset ≤ nx·x + ny·y` with rational coefficients. -/
structure HalfPlane where
  nx : ℚ
  ny : ℚ
  offset : ℚ

def HalfPlane.Holds (plane : HalfPlane) (point : ℂ) : Prop :=
  (plane.offset : ℝ) ≤ plane.nx * point.re + plane.ny * point.im

/-- Rational placement: start `(px, py)` and direction `(ux, uy)`. -/
structure Placement where
  px : ℚ
  py : ℚ
  ux : ℚ
  uy : ℚ

/-- Exterior of an edge of the forest of height `h`: 0 base, 1 right side,
2 left side, in world coordinates. -/
def worldPlane (h : ℚ) : ℕ → HalfPlane
  | 0 => ⟨0, -1, 0⟩
  | 1 => ⟨2 * h, 1, h⟩
  | _ => ⟨-2 * h, 1, h⟩

/-- The same exterior seen in the path frame of `placement`: the path point
`q` lands at `p + u · q`. -/
def exitPlane (h : ℚ) (placement : Placement) (edge : ℕ) : HalfPlane :=
  let world := worldPlane h edge
  ⟨placement.ux * world.nx + placement.uy * world.ny,
    placement.ux * world.ny - placement.uy * world.nx,
    world.offset - (world.nx * placement.px + world.ny * placement.py)⟩

def Placement.start (placement : Placement) : ℂ := ⟨placement.px, placement.py⟩

def Placement.direction (placement : Placement) : ℂ := ⟨placement.ux, placement.uy⟩

/-- Start inside the forest of height `h`, unit direction. -/
def Placement.valid (h : ℚ) (placement : Placement) : Bool :=
  decide (0 ≤ placement.py ∧ 2 * h * |placement.px| + placement.py ≤ h ∧
    placement.ux * placement.ux + placement.uy * placement.uy = 1)

/-- A proof node. A branching node on placement `P` lists one child per
insertion of `(P, edge)`, position by position, edge by edge: child
`3 · position + edge`. -/
inductive Node
  | closed (multipliers : List ℕ)
  | branch (placement : ℕ) (children : List Node)
  /-- A node whose visits are proved elsewhere and assumed here. -/
  | cut

/-- An integer half-plane together with the positive factor relating it to a
rational one. -/
abbrev ScaledPlane := ℕ × IntPlane

structure Tree where
  height : ℚ
  target : ℚ
  placements : List Placement
  /-- For each placement, its three exit half-planes with integer
  coefficients, computed once by the generator. -/
  exits : List (List ScaledPlane)
  /-- Common denominator of the multipliers. -/
  scale : ℕ
  root : Node

/-- `scaled` is `factor` times `plane`, with a positive factor. -/
def represents (scaled : ScaledPlane) (plane : HalfPlane) : Bool :=
  decide (0 < scaled.1 ∧ (scaled.2.nx : ℚ) = scaled.1 * plane.nx ∧
    (scaled.2.ny : ℚ) = scaled.1 * plane.ny ∧ (scaled.2.offset : ℚ) = scaled.1 * plane.offset)

def Tree.scaledExit (tree : Tree) (visit : ℕ × ℕ) : ScaledPlane :=
  (tree.exits.getD visit.1 []).getD visit.2 (0, ⟨0, 0, 0⟩)

def Tree.plane (tree : Tree) (visit : ℕ × ℕ) : IntPlane := (tree.scaledExit visit).2

/-- Every stored exit is a positive multiple of the exit it stands for. -/
def Tree.exitsMatch (tree : Tree) : Bool :=
  (List.range tree.placements.length).all fun placement =>
    (List.range 3).all fun edge =>
      represents (tree.scaledExit (placement, edge))
        (exitPlane tree.height (tree.placements.getD placement ⟨0, 0, 1, 0⟩) edge)

mutual
  /-- Checks `node` as the node of `visits`, taking the visits in `assumed`
  as proved. -/
  def Tree.checkNode (tree : Tree) (assumed : List (List (ℕ × ℕ))) (visits : List (ℕ × ℕ)) :
      Node → Bool
    | .closed multipliers => certifies tree.scale (visits.map tree.plane) multipliers tree.target
    | .branch placement children =>
      decide (placement < tree.placements.length) &&
        decide (children.length = 3 * (visits.length + 1)) &&
        tree.checkChildren assumed visits placement 0 children
    | .cut => decide (visits ∈ assumed)

  /-- Checks `children`, the first of which is child number `index`. -/
  def Tree.checkChildren (tree : Tree) (assumed : List (List (ℕ × ℕ))) (visits : List (ℕ × ℕ))
      (placement index : ℕ) : List Node → Bool
    | [] => true
    | child :: rest =>
      tree.checkNode assumed (visits.insertIdx (index / 3) (placement, index % 3)) child &&
        tree.checkChildren assumed visits placement (index + 1) rest
end

/-- Checks the nodes of the given visits, one by one, assuming nothing. -/
def Tree.checkCuts (tree : Tree) : List (List (ℕ × ℕ)) → List Node → Bool
  | [], [] => true
  | visits :: rest, node :: nodes => tree.checkNode [] visits node && tree.checkCuts rest nodes
  | _, _ => false

/-- Positive height, valid placements, stored exits matching them. -/
def Tree.checkContext (tree : Tree) : Bool :=
  decide (0 < tree.height) && tree.placements.all (Placement.valid tree.height) &&
    tree.exitsMatch

def Tree.check (tree : Tree) : Bool :=
  tree.checkContext && tree.checkNode [] [] tree.root

/-- Every plan escaping every placement and meeting `visits` in order is at
least `target` long. -/
def Tree.Sound (tree : Tree) (visits : List (ℕ × ℕ)) : Prop :=
  ∀ ⦃γ : ℝ → ℂ⦄ ⦃length : ℝ⦄, LipschitzWith 1 γ → γ 0 = 0 → Escapes γ length →
    Reaches (fun visit time => (tree.plane visit).Holds (γ time)) 0 length visits →
    (tree.target : ℝ) ≤ length

/-! ### Geometry of one placement -/

theorem exitPlane_holds (h : ℚ) (placement : Placement) (edge : ℕ) (point : ℂ) :
    (exitPlane h placement edge).Holds point ↔
      (worldPlane h edge).Holds (placement.start + placement.direction * point) := by
  simp only [HalfPlane.Holds, exitPlane, Placement.start, Placement.direction, Complex.add_re,
    Complex.add_im, Complex.mul_re, Complex.mul_im]
  push_cast
  constructor <;> intro reached <;> linarith

/-- Leaving the real forest means leaving the smaller one. -/
theorem outside_small_forest {h : ℚ} (positive : 0 < h) (below : (h : ℝ) ≤ height) {point : ℂ}
    (outside : point ∉ openForest) :
    point.im ≤ 0 ∨ (h : ℝ) ≤ 2 * h * |point.re| + point.im := by
  by_contra inside
  push Not at inside
  obtain ⟨above_base, below_sides⟩ := inside
  apply outside
  have positive_real : (0 : ℝ) < h := by exact_mod_cast positive
  refine ⟨above_base, ?_⟩
  have scaled := mul_lt_mul_of_pos_left below_sides (height_pos)
  nlinarith [mul_nonneg above_base.le (sub_nonneg.mpr below), abs_nonneg point.re]

/-- A start valid in the small forest lies in the real one. -/
theorem start_mem_forest {h : ℚ} (positive : 0 < h) (below : (h : ℝ) ≤ height)
    {placement : Placement} (valid : placement.valid h = true) : placement.start ∈ forest := by
  simp only [Placement.valid, decide_eq_true_eq] at valid
  obtain ⟨above_base, below_sides, _⟩ := valid
  have above_real : (0 : ℝ) ≤ placement.py := by exact_mod_cast above_base
  have sides_real : 2 * (h : ℝ) * |(placement.px : ℝ)| + placement.py ≤ h := by
    exact_mod_cast below_sides
  have positive_real : (0 : ℝ) < h := by exact_mod_cast positive
  have half_width : 2 * |(placement.px : ℝ)| ≤ 1 := by nlinarith [abs_nonneg (placement.px : ℝ)]
  refine ⟨by simpa [Placement.start] using above_real, ?_⟩
  simp only [Placement.start]
  nlinarith [mul_le_mul_of_nonneg_right below (sub_nonneg.mpr half_width)]

theorem direction_norm {h : ℚ} {placement : Placement} (valid : placement.valid h = true) :
    ‖placement.direction‖ = 1 := by
  simp only [Placement.valid, decide_eq_true_eq] at valid
  have unit : ((placement.ux : ℝ) * placement.ux + placement.uy * placement.uy) = 1 := by
    exact_mod_cast valid.2.2
  have squared : ‖placement.direction‖ ^ 2 = 1 := by
    rw [Complex.sq_norm, Complex.normSq_apply]
    simpa [Placement.direction] using unit
  have nonneg := norm_nonneg placement.direction
  nlinarith

/-- An escaping plan leaves every valid placement through some edge. -/
theorem escape_edge {h : ℚ} (positive : 0 < h) (below : (h : ℝ) ≤ height)
    {placement : Placement} (valid : placement.valid h = true) {γ : ℝ → ℂ} {length : ℝ}
    (escapes : Escapes γ length) :
    ∃ time ∈ Set.Icc 0 length, ∃ edge < 3, (exitPlane h placement edge).Holds (γ time) := by
  obtain ⟨time, within, outside⟩ :=
    escapes _ (start_mem_forest positive below valid) _ (direction_norm valid)
  refine ⟨time, within, ?_⟩
  set point := placement.start + placement.direction * γ time
  rcases outside_small_forest positive below outside with base | sides
  · refine ⟨0, by norm_num, (exitPlane_holds _ _ _ _).mpr ?_⟩
    simp only [HalfPlane.Holds, worldPlane]
    push_cast
    linarith
  · rcases le_or_gt 0 point.re with right | left
    · refine ⟨1, by norm_num, (exitPlane_holds _ _ _ _).mpr ?_⟩
      simp only [HalfPlane.Holds, worldPlane]
      rw [abs_of_nonneg right] at sides
      push_cast
      linarith
    · refine ⟨2, by norm_num, (exitPlane_holds _ _ _ _).mpr ?_⟩
      simp only [HalfPlane.Holds, worldPlane]
      rw [abs_of_neg left] at sides
      push_cast
      linarith

theorem represents_holds {scaled : ScaledPlane} {plane : HalfPlane}
    (matching : represents scaled plane = true) {point : ℂ} (holds : plane.Holds point) :
    scaled.2.Holds point := by
  simp only [represents, decide_eq_true_eq] at matching
  obtain ⟨positive, same_nx, same_ny, same_offset⟩ := matching
  have cast_nx : (scaled.2.nx : ℝ) = scaled.1 * (plane.nx : ℝ) := by exact_mod_cast same_nx
  have cast_ny : (scaled.2.ny : ℝ) = scaled.1 * (plane.ny : ℝ) := by exact_mod_cast same_ny
  have cast_offset : (scaled.2.offset : ℝ) = scaled.1 * (plane.offset : ℝ) := by
    exact_mod_cast same_offset
  have factor_pos : (0 : ℝ) < scaled.1 := by exact_mod_cast positive
  simp only [IntPlane.Holds, HalfPlane.Holds] at holds ⊢
  rw [cast_nx, cast_ny, cast_offset]
  nlinarith [mul_le_mul_of_nonneg_left holds factor_pos.le]

/-! ### Visits met in order -/

theorem reaches_map {α β : Type*} (convert : α → β) (meets : β → ℝ → Prop) :
    ∀ (visits : List α) (start length : ℝ),
      Reaches meets start length (visits.map convert) ↔
        Reaches (fun visit time => meets (convert visit) time) start length visits := by
  intro visits
  induction visits with
  | nil => simp [Reaches]
  | cons visit rest previous =>
    intro start length
    simp only [List.map_cons, Reaches, previous]

/-- A visit met at `time` fits somewhere in a sequence met in order. -/
theorem reaches_insert {α : Type*} {meets : α → ℝ → Prop} (item : α) (time : ℝ)
    (met : meets item time) :
    ∀ (visits : List α) (start length : ℝ), Reaches meets start length visits →
      start ≤ time → time ≤ length →
      ∃ position ≤ visits.length, Reaches meets start length (visits.insertIdx position item) := by
  intro visits
  induction visits with
  | nil =>
    intro start length _ after within
    exact ⟨0, le_rfl, time, after, met, within⟩
  | cons visit rest previous =>
    intro start length reaches after within
    obtain ⟨visit_time, visit_after, visit_met, onwards⟩ := reaches
    rcases le_or_gt time visit_time with earlier | later
    · refine ⟨0, Nat.zero_le _, ?_⟩
      rw [List.insertIdx_zero]
      exact ⟨time, after, met, visit_time, earlier, visit_met, onwards⟩
    · obtain ⟨position, fits, inserted⟩ :=
        previous visit_time length onwards later.le within
      refine ⟨position + 1, by simp [fits], ?_⟩
      rw [List.insertIdx_succ_cons]
      exact ⟨visit_time, visit_after, visit_met, inserted⟩

/-! ### Soundness -/

theorem Tree.checkChildren_get (tree : Tree) (assumed : List (List (ℕ × ℕ)))
    (visits : List (ℕ × ℕ)) (placement : ℕ) :
    ∀ (children : List Node) (index : ℕ),
      tree.checkChildren assumed visits placement index children = true →
      ∀ (offset : ℕ) (inside : offset < children.length),
        tree.checkNode assumed
          (visits.insertIdx ((index + offset) / 3) (placement, (index + offset) % 3))
          children[offset] = true := by
  intro children
  induction children with
  | nil => intro _ _ offset inside; simp at inside
  | cons child rest previous =>
    intro index checked offset inside
    simp only [Tree.checkChildren, Bool.and_eq_true] at checked
    cases offset with
    | zero => simpa using checked.1
    | succ offset =>
      have later := previous (index + 1) checked.2 offset (by simpa using inside)
      rw [show index + 1 + offset = index + (offset + 1) by omega] at later
      simpa using later

theorem Tree.checkNode_sound (tree : Tree) (positive : 0 < tree.height)
    (placements_valid : ∀ placement ∈ tree.placements, placement.valid tree.height = true)
    (exits_match : tree.exitsMatch = true)
    (below : (tree.height : ℝ) ≤ BellmanForest.height) {γ : ℝ → ℂ} {length : ℝ}
    (lipschitz : LipschitzWith 1 γ) (origin : γ 0 = 0) (escapes : Escapes γ length)
    {assumed : List (List (ℕ × ℕ))} (assumed_sound : ∀ visits ∈ assumed, tree.Sound visits) :
    ∀ (node : Node) (visits : List (ℕ × ℕ)), tree.checkNode assumed visits node = true →
      Reaches (fun visit time => (tree.plane visit).Holds (γ time)) 0 length visits →
      (tree.target : ℝ) ≤ length
  | .closed multipliers, visits, checked, reaches => by
    simp only [Tree.checkNode] at checked
    exact certifies_le lipschitz origin checked
      ((reaches_map tree.plane _ visits 0 length).mpr reaches)
  | .branch placement children, visits, checked, reaches => by
    simp only [Tree.checkNode, Bool.and_eq_true, decide_eq_true_eq] at checked
    obtain ⟨⟨exists_placement, child_count⟩, children_checked⟩ := checked
    have chosen_valid := placements_valid _ (List.getElem_mem exists_placement)
    obtain ⟨time, ⟨after, within⟩, edge, edge_lt, met⟩ :=
      escape_edge positive below chosen_valid escapes
    have met_plane : (tree.plane (placement, edge)).Holds (γ time) := by
      simp only [Tree.exitsMatch, List.all_eq_true, List.mem_range] at exits_match
      have matching := exits_match placement exists_placement edge edge_lt
      rw [List.getD_eq_getElem?_getD, List.getElem?_eq_getElem exists_placement,
        Option.getD_some] at matching
      exact represents_holds matching met
    obtain ⟨position, fits, inserted⟩ :=
      reaches_insert (meets := fun visit time => (tree.plane visit).Holds (γ time))
        (placement, edge) time met_plane visits 0 length reaches after within
    have inside : 3 * position + edge < children.length := by omega
    have child_checked :=
      tree.checkChildren_get assumed visits placement children 0 children_checked
        (3 * position + edge) inside
    rw [show (0 + (3 * position + edge)) / 3 = position by omega,
      show (0 + (3 * position + edge)) % 3 = edge by omega] at child_checked
    exact tree.checkNode_sound positive placements_valid exits_match below lipschitz origin
      escapes assumed_sound children[3 * position + edge] _ child_checked inserted
  | .cut, visits, checked, reaches => by
    simp only [Tree.checkNode, decide_eq_true_eq] at checked
    exact assumed_sound visits checked lipschitz origin escapes reaches
termination_by node => node
decreasing_by
  have member := List.getElem_mem inside
  have smaller := List.sizeOf_lt_of_mem member
  simp only [Node.branch.sizeOf_spec]
  omega

/-- A checked node proves its visits, given the assumed ones. -/
theorem Tree.sound_of_checkNode (tree : Tree) (context : tree.checkContext = true)
    (below : (tree.height : ℝ) ≤ BellmanForest.height) {assumed : List (List (ℕ × ℕ))}
    (assumed_sound : ∀ visits ∈ assumed, tree.Sound visits) {node : Node}
    {visits : List (ℕ × ℕ)} (checked : tree.checkNode assumed visits node = true) :
    tree.Sound visits := by
  simp only [Tree.checkContext, Bool.and_eq_true, decide_eq_true_eq, List.all_eq_true] at context
  obtain ⟨⟨positive, placements_valid⟩, exits_match⟩ := context
  intro γ length lipschitz origin escapes reaches
  exact tree.checkNode_sound positive placements_valid exits_match below lipschitz origin escapes
    assumed_sound node visits checked reaches

/-- Checked cuts prove their visits. -/
theorem Tree.sound_of_checkCuts (tree : Tree) (context : tree.checkContext = true)
    (below : (tree.height : ℝ) ≤ BellmanForest.height) :
    ∀ (cuts : List (List (ℕ × ℕ))) (nodes : List Node), tree.checkCuts cuts nodes = true →
      ∀ visits ∈ cuts, tree.Sound visits
  | [], _, _ => by simp
  | _ :: _, [], checked => by simp [Tree.checkCuts] at checked
  | visits :: rest, node :: nodes, checked => by
    simp only [Tree.checkCuts, Bool.and_eq_true] at checked
    intro member inside
    rcases List.mem_cons.mp inside with same | later
    · subst same
      exact tree.sound_of_checkNode context below (assumed := []) (by simp) checked.1
    · exact tree.sound_of_checkCuts context below rest nodes checked.2 member later

/-- Plans escaping every placement are at least `target` long. -/
theorem Tree.target_le_of_sound (tree : Tree) (root : tree.Sound []) :
    (tree.target : ℝ) ≤ bellmanConstant := by
  refine le_csInf ⟨2, by norm_num, escapeLength_two⟩ ?_
  rintro length ⟨nonneg, γ, lipschitz, origin, escapes⟩
  exact root lipschitz origin escapes nonneg

/-- A checked tree proves its target is a lower bound of Bellman's constant. -/
theorem Tree.target_le_bellmanConstant (tree : Tree) (checked : tree.check = true)
    (below : (tree.height : ℝ) ≤ BellmanForest.height) :
    (tree.target : ℝ) ≤ bellmanConstant := by
  simp only [Tree.check, Bool.and_eq_true] at checked
  exact tree.target_le_of_sound
    (tree.sound_of_checkNode checked.1 below (assumed := []) (by simp) checked.2)

/-! ### The rational height -/

/-- Rational height used by the generated trees, just below `tan 80° / 2`. -/
def gibbsHeight : ℚ := 2835640909 / 1000000000

theorem gibbsHeight_le : (gibbsHeight : ℝ) ≤ height := by
  have sine_small : sin10 < 1736481776671 / 10000000000000 := by
    -- `4s³ − 3s + 1/2` vanishes at `sin 10°` and decreases on `[0, 1/2]`.
    have below_angle : sin10 < π / 18 := Real.sin_lt (by positivity)
    have pi_bound := Real.pi_lt_d2
    have cubic := triple_sin
    have positive := sin10_pos
    have small : sin10 < 7 / 40 := by linarith
    obtain ⟨bound, bound_def⟩ : ∃ bound : ℝ, bound = 1736481776671 / 10000000000000 :=
      ⟨_, rfl⟩
    rw [← bound_def]
    have decreasing : 4 * (sin10 ^ 2 + sin10 * bound + bound ^ 2) - 3 < 0 := by
      rw [bound_def]; nlinarith
    have factored : (sin10 - bound) * (4 * (sin10 ^ 2 + sin10 * bound + bound ^ 2) - 3) =
        (4 * sin10 ^ 3 - 3 * sin10) - (4 * bound ^ 3 - 3 * bound) := by ring
    have at_bound : 4 * bound ^ 3 - 3 * bound < -1 / 2 := by rw [bound_def]; norm_num
    by_contra too_big
    push Not at too_big
    have := mul_nonpos_of_nonneg_of_nonpos (sub_nonneg.mpr too_big) decreasing.le
    linarith
  have positive := sin10_pos
  have cosine := two_height_mul
  have unit := pythagoras
  have cosine_pos := cos10_pos
  unfold gibbsHeight
  push_cast
  by_contra too_high
  push Not at too_high
  nlinarith [mul_lt_mul_of_pos_right too_high (mul_pos positive (by norm_num : (0:ℝ) < 2))]

end BellmanForest
