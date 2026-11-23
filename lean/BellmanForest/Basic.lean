import Mathlib

/-!
# Bellman's lost-in-a-forest problem — the 80-80-20 triangle

A hiker knows the map of the forest but neither where they stand nor which
way they face. They follow a fixed plan, a path `γ` starting at `0`, laid
from an unknown start `p` turned by an unknown unit complex `u`. The plan
escapes when, for every start and every heading, it reaches the edge.

Forest: base `[-1/2, 1/2]` on the real axis, apex `i·h`, `h = tan 80° / 2`,
written as the triangle `0 ≤ y`, `2h|x| + y ≤ h`; the hiker is still lost
while strictly inside.

Gibbs' conjecture: the shortest plan that always escapes has length `2`
(one unit, a 120° turn, one more unit).
-/

open Complex Real

noncomputable section

namespace BellmanForest

/-- Height of the forest: unit base, base angles of 80°. -/
def height : ℝ := Real.tan (80 * π / 180) / 2

/-- The forest, edge included. -/
def forest : Set ℂ := {z | 0 ≤ z.im ∧ 2 * height * |z.re| + z.im ≤ height}

/-- Strictly inside the forest: the hiker has not reached the edge yet. -/
def openForest : Set ℂ := {z | 0 < z.im ∧ 2 * height * |z.re| + z.im < height}

/-- Walking `γ` on `[0, L]` from start `p` with heading `u` always reaches the
edge. -/
def Escapes (γ : ℝ → ℂ) (L : ℝ) : Prop :=
  ∀ p ∈ forest, ∀ u : ℂ, ‖u‖ = 1 →
    ∃ t ∈ Set.Icc 0 L, p + u * γ t ∉ openForest

/-- Some plan of length at most `L` always escapes: a 1-Lipschitz path walked
for time `L` has length at most `L`. -/
def EscapeLength (L : ℝ) : Prop :=
  ∃ γ : ℝ → ℂ, LipschitzWith 1 γ ∧ γ 0 = 0 ∧ Escapes γ L

/-- Length of the shortest plan that always escapes. -/
def bellmanConstant : ℝ := sInf {L | 0 ≤ L ∧ EscapeLength L}

/-! ## Gibbs' path -/

/-- Heading after the 120° left turn. -/
def turn : ℂ := Complex.exp (↑(2 * π / 3) * I)

/-- Rotation by 60°: Gibbs' path ends at `sixth`, one unit from both its
start and its corner. -/
def sixth : ℂ := Complex.exp (↑(π / 3) * I)

/-- Time spent on a unit leg starting at time `0`, after walking for `t`. -/
def leg (t : ℝ) : ℝ := max 0 (min 1 t)

/-- One unit along the real axis, then one unit along `turn`. -/
def gibbsPath (t : ℝ) : ℂ := (leg t : ℂ) + (leg (t - 1) : ℂ) * turn

theorem leg_mono : Monotone leg := fun _ _ h => max_le_max le_rfl (min_le_min le_rfl h)

/-- Both legs together never advance faster than time. -/
theorem legs_le {x y : ℝ} (h : x ≤ y) :
    (leg y - leg x) + (leg (y - 1) - leg (x - 1)) ≤ y - x := by
  unfold leg
  simp only [max_def, min_def]
  split_ifs <;> linarith

theorem norm_turn : ‖turn‖ = 1 := Complex.norm_exp_ofReal_mul_I _

theorem gibbsPath_dist_le {x y : ℝ} (h : x ≤ y) :
    dist (gibbsPath x) (gibbsPath y) ≤ dist x y := by
  have first := leg_mono h
  have second := leg_mono (sub_le_sub_right h 1)
  rw [dist_comm, Complex.dist_eq, Real.dist_eq, abs_of_nonpos (by linarith)]
  calc ‖gibbsPath y - gibbsPath x‖
      = ‖((leg y - leg x : ℝ) : ℂ) + ((leg (y - 1) - leg (x - 1) : ℝ) : ℂ) * turn‖ := by
        unfold gibbsPath; push_cast; ring_nf
    _ ≤ ‖((leg y - leg x : ℝ) : ℂ)‖ + ‖((leg (y - 1) - leg (x - 1) : ℝ) : ℂ) * turn‖ :=
        norm_add_le _ _
    _ = (leg y - leg x) + (leg (y - 1) - leg (x - 1)) := by
        rw [norm_mul, norm_turn, mul_one, Complex.norm_real, Complex.norm_real,
          Real.norm_of_nonneg (by linarith), Real.norm_of_nonneg (by linarith)]
    _ ≤ y - x := legs_le h
    _ = -(x - y) := by ring

theorem gibbsPath_lipschitz : LipschitzWith 1 gibbsPath := by
  refine LipschitzWith.of_dist_le_mul fun x y => ?_
  rw [NNReal.coe_one, one_mul]
  rcases le_total x y with h | h
  · exact gibbsPath_dist_le h
  · rw [dist_comm, dist_comm x]
    exact gibbsPath_dist_le h

theorem one_add_turn : 1 + turn = sixth := by
  have third : 2 * π / 3 = π - π / 3 := by ring
  apply Complex.ext
  · rw [Complex.add_re, Complex.one_re, turn, sixth, Complex.exp_ofReal_mul_I_re,
      Complex.exp_ofReal_mul_I_re, third, Real.cos_pi_sub, Real.cos_pi_div_three]
    norm_num
  · rw [Complex.add_im, Complex.one_im, turn, sixth, Complex.exp_ofReal_mul_I_im,
      Complex.exp_ofReal_mul_I_im, third, Real.sin_pi_sub, zero_add]

theorem gibbsPath_zero : gibbsPath 0 = 0 := by simp [gibbsPath, leg]

theorem gibbsPath_one : gibbsPath 1 = 1 := by simp [gibbsPath, leg]

theorem gibbsPath_two : gibbsPath 2 = sixth := by
  rw [← one_add_turn]
  norm_num [gibbsPath, leg]

/-- Core geometric fact, tight at exactly 80°: no unit equilateral triangle
fits strictly inside the forest. Numerically, base angles of 80.0000002° let
one fit, so the proof needs exact trigonometry of 10°, 20° and 80°. -/
theorem no_unit_equilateral_inside (p u : ℂ) (hu : ‖u‖ = 1) :
    p ∉ openForest ∨ p + u ∉ openForest ∨ p + u * sixth ∉ openForest := by
  sorry

/-- Gibbs' path always escapes: its start, corner and end form a unit
equilateral triangle, which never fits strictly inside. -/
theorem gibbs_escapes : Escapes gibbsPath 2 := by
  intro p _ u hu
  rcases no_unit_equilateral_inside p u hu with outside | outside | outside
  · exact ⟨0, by norm_num, by rwa [gibbsPath_zero, mul_zero, add_zero]⟩
  · exact ⟨1, by norm_num, by rwa [gibbsPath_one, mul_one]⟩
  · exact ⟨2, by norm_num, by rwa [gibbsPath_two]⟩

theorem escapeLength_two : EscapeLength 2 :=
  ⟨gibbsPath, gibbsPath_lipschitz, gibbsPath_zero, gibbs_escapes⟩

theorem bellmanConstant_le_two : bellmanConstant ≤ 2 :=
  csInf_le ⟨0, fun _ hL => hL.1⟩ ⟨by norm_num, escapeLength_two⟩

/-- Gibbs' conjecture. Open. -/
theorem gibbs_conjecture : bellmanConstant = 2 := by
  sorry

end BellmanForest
