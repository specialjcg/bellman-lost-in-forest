import Mathlib

/-!
# Dual certificates for ordered visits

A plan that must reach half-planes `⟪n k, ·⟫ ≥ c k` in the order
`k = 0, 1, …, K-1` is at least `Σ λ k * c k` long, for any non-negative
multipliers `λ` whose suffix sums `Σ_{j ≥ k} λ j • n j` have norm at most `1`.
This is the weak-duality half of the conic program solved by the Rust branch
and bound; it is what lets a floating-point solver produce exact proofs.
-/

open scoped RealInnerProductSpace
open Finset

namespace BellmanForest

variable {E : Type*} [NormedAddCommGroup E] [InnerProductSpace ℝ E]

/-- Weighted normals still to come from step `k` on, among the first `count`. -/
noncomputable def suffixSum (multiplier : ℕ → ℝ) (normal : ℕ → E) (count step : ℕ) : E :=
  ∑ index ∈ Ico step count, multiplier index • normal index

/-- Abel summation: pairing each weighted normal with its visit point equals
pairing each suffix sum with the step leading to the next visit. -/
theorem abel_pairing (multiplier : ℕ → ℝ) (normal : ℕ → E) (visit : ℕ → E)
    (visit_zero : visit 0 = 0) (count : ℕ) :
    ∑ step ∈ range count, multiplier step * ⟪normal step, visit (step + 1)⟫ =
      ∑ step ∈ range count,
        ⟪suffixSum multiplier normal count step, visit (step + 1) - visit step⟫ := by
  induction count with
  | zero => simp
  | succ count previous =>
    have extend : ∀ step ∈ range count,
        suffixSum multiplier normal (count + 1) step =
          suffixSum multiplier normal count step + multiplier count • normal count := by
      intro step member
      have before : step ≤ count := (mem_range.mp member).le
      simp only [suffixSum]
      rw [sum_Ico_succ_top before]
    have telescope :
        ∑ step ∈ range count, ⟪multiplier count • normal count, visit (step + 1) - visit step⟫ =
          ⟪multiplier count • normal count, visit count⟫ := by
      rw [← inner_sum, sum_range_sub, visit_zero, sub_zero]
    have last :
        suffixSum multiplier normal (count + 1) count = multiplier count • normal count := by
      simp [suffixSum]
    have earlier :
        ∑ step ∈ range count,
            ⟪suffixSum multiplier normal (count + 1) step, visit (step + 1) - visit step⟫ =
          ∑ step ∈ range count,
              ⟪suffixSum multiplier normal count step, visit (step + 1) - visit step⟫ +
            ⟪multiplier count • normal count, visit count⟫ := by
      rw [← telescope, ← sum_add_distrib]
      exact sum_congr rfl fun step member => by rw [extend step member, inner_add_left]
    rw [sum_range_succ, sum_range_succ, previous, last, earlier, inner_sub_right,
      real_inner_smul_left, real_inner_smul_left]
    ring

/-- Weak duality for ordered visits: a dual-feasible certificate bounds the
polygonal length through the visits from below. -/
theorem dual_bound (multiplier : ℕ → ℝ) (normal : ℕ → E) (offset : ℕ → ℝ) (visit : ℕ → E)
    (count : ℕ) (visit_zero : visit 0 = 0)
    (nonneg : ∀ step < count, 0 ≤ multiplier step)
    (reached : ∀ step < count, offset step ≤ ⟪normal step, visit (step + 1)⟫)
    (feasible : ∀ step < count, ‖suffixSum multiplier normal count step‖ ≤ 1) :
    ∑ step ∈ range count, multiplier step * offset step ≤
      ∑ step ∈ range count, ‖visit (step + 1) - visit step‖ := by
  calc ∑ step ∈ range count, multiplier step * offset step
      ≤ ∑ step ∈ range count, multiplier step * ⟪normal step, visit (step + 1)⟫ := by
        refine sum_le_sum fun step member => ?_
        have below := mem_range.mp member
        exact mul_le_mul_of_nonneg_left (reached step below) (nonneg step below)
    _ = ∑ step ∈ range count,
          ⟪suffixSum multiplier normal count step, visit (step + 1) - visit step⟫ :=
        abel_pairing multiplier normal visit visit_zero count
    _ ≤ ∑ step ∈ range count, ‖visit (step + 1) - visit step‖ := by
        refine sum_le_sum fun step member => ?_
        have below := mem_range.mp member
        calc ⟪suffixSum multiplier normal count step, visit (step + 1) - visit step⟫
            ≤ ‖suffixSum multiplier normal count step‖ * ‖visit (step + 1) - visit step‖ :=
              real_inner_le_norm _ _
          _ ≤ 1 * ‖visit (step + 1) - visit step‖ :=
              mul_le_mul_of_nonneg_right (feasible step below) (norm_nonneg _)
          _ = ‖visit (step + 1) - visit step‖ := one_mul _

omit [InnerProductSpace ℝ E] in
/-- A 1-Lipschitz plan read at non-decreasing times covers at least the
polygonal length through the points it passes. -/
theorem polygonal_le_time {plan : ℝ → E} (lipschitz : LipschitzWith 1 plan)
    (time : ℕ → ℝ) (count : ℕ) (ordered : ∀ step < count, time step ≤ time (step + 1)) :
    ∑ step ∈ range count, ‖plan (time (step + 1)) - plan (time step)‖ ≤
      time count - time 0 := by
  calc ∑ step ∈ range count, ‖plan (time (step + 1)) - plan (time step)‖
      ≤ ∑ step ∈ range count, (time (step + 1) - time step) := by
        refine sum_le_sum fun step member => ?_
        have below := mem_range.mp member
        have bound := lipschitz.dist_le_mul (time (step + 1)) (time step)
        rw [dist_eq_norm, NNReal.coe_one, one_mul, Real.dist_eq,
          abs_of_nonneg (sub_nonneg.mpr (ordered step below))] at bound
        exact bound
    _ = time count - time 0 := sum_range_sub time count

/-- A 1-Lipschitz plan from the origin that meets `count` half-planes in order
within time `length` is at least as long as any dual-feasible certificate. -/
theorem certificate_le_length {plan : ℝ → E} (lipschitz : LipschitzWith 1 plan)
    (plan_zero : plan 0 = 0) (length : ℝ) (time : ℕ → ℝ) (count : ℕ)
    (time_zero : time 0 = 0) (ordered : ∀ step < count, time step ≤ time (step + 1))
    (within : time count ≤ length)
    (multiplier : ℕ → ℝ) (normal : ℕ → E) (offset : ℕ → ℝ)
    (nonneg : ∀ step < count, 0 ≤ multiplier step)
    (reached : ∀ step < count, offset step ≤ ⟪normal step, plan (time (step + 1))⟫)
    (feasible : ∀ step < count, ‖suffixSum multiplier normal count step‖ ≤ 1) :
    ∑ step ∈ range count, multiplier step * offset step ≤ length := by
  have from_origin : (fun step => plan (time step)) 0 = 0 := by simp [time_zero, plan_zero]
  calc ∑ step ∈ range count, multiplier step * offset step
      ≤ ∑ step ∈ range count, ‖plan (time (step + 1)) - plan (time step)‖ :=
        dual_bound multiplier normal offset (fun step => plan (time step)) count from_origin
          nonneg reached feasible
    _ ≤ time count - time 0 := polygonal_le_time lipschitz time count ordered
    _ ≤ length := by rw [time_zero, sub_zero]; exact within

end BellmanForest
