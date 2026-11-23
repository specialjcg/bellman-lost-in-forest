import Mathlib

/-!
# Bellman's lost-in-a-forest problem — the 80-80-20 triangle

A hiker knows the map of the forest but neither where they stand nor which
way they face. They follow a fixed plan, a path `γ` starting at `0`, laid
from an unknown start `p` turned by an unknown unit complex `u`. The plan
escapes when, for every start and every heading, it reaches the edge.

Forest: base `[-1/2, 1/2]` on the real axis, apex `i·h`, `h = tan 80° / 2`.

Gibbs' conjecture: the shortest plan that always escapes has length `2`
(one unit, a 120° turn, one more unit).
-/

open Complex Real

noncomputable section

namespace BellmanForest

/-- Height of the forest: unit base, base angles of 80°. -/
def height : ℝ := Real.tan (80 * π / 180) / 2

def apex : ℂ := ⟨0, height⟩

def forest : Set ℂ := convexHull ℝ {((-1 / 2 : ℝ) : ℂ), ((1 / 2 : ℝ) : ℂ), apex}

/-- Walking `γ` on `[0, L]` from start `p` with heading `u` always reaches the
edge (leaves the interior). -/
def Escapes (γ : ℝ → ℂ) (L : ℝ) : Prop :=
  ∀ p ∈ forest, ∀ u : ℂ, ‖u‖ = 1 →
    ∃ t ∈ Set.Icc 0 L, p + u * γ t ∉ interior forest

/-- Some plan of length at most `L` always escapes: a 1-Lipschitz path walked
for time `L` has length at most `L`. -/
def EscapeLength (L : ℝ) : Prop :=
  ∃ γ : ℝ → ℂ, LipschitzWith 1 γ ∧ γ 0 = 0 ∧ Escapes γ L

/-- Length of the shortest plan that always escapes. -/
def bellmanConstant : ℝ := sInf {L | 0 ≤ L ∧ EscapeLength L}

/-! ## Gibbs' path -/

/-- Heading after the 120° left turn. -/
def turn : ℂ := Complex.exp (↑(2 * π / 3) * I)

/-- One unit along the real axis, then one unit along `turn`. -/
def gibbsPath (t : ℝ) : ℂ :=
  ((Set.projIcc (0 : ℝ) 1 zero_le_one t : ℝ) : ℂ) +
    ((Set.projIcc (0 : ℝ) 1 zero_le_one (t - 1) : ℝ) : ℂ) * turn

/-- The two vertices of the equilateral triangle traced by Gibbs' path, beside
its start `0`. -/
def sixth : ℂ := Complex.exp (↑(π / 3) * I)

/-- Core geometric fact, tight at exactly 80°: no unit equilateral triangle
fits strictly inside the forest. Numerically, base angles of 80.0000002° let
one fit. -/
theorem no_unit_equilateral_inside (p u : ℂ) (hu : ‖u‖ = 1) :
    p ∉ interior forest ∨ p + u ∉ interior forest ∨ p + u * sixth ∉ interior forest := by
  sorry

/-- Gibbs' path always escapes. -/
theorem gibbs_escapes : Escapes gibbsPath 2 := by
  sorry

theorem gibbsPath_lipschitz : LipschitzWith 1 gibbsPath := by
  sorry

theorem escapeLength_two : EscapeLength 2 :=
  ⟨gibbsPath, gibbsPath_lipschitz, by simp [gibbsPath], gibbs_escapes⟩

theorem bellmanConstant_le_two : bellmanConstant ≤ 2 :=
  csInf_le ⟨0, fun _ hL => hL.1⟩ ⟨by norm_num, escapeLength_two⟩

/-- Gibbs' conjecture. Open. -/
theorem gibbs_conjecture : bellmanConstant = 2 := by
  sorry

end BellmanForest
