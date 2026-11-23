import Mathlib

/-!
# Dual certificates for half-planes met in order

A plan must reach the half-planes `c_k ≤ n_k · q` in the order `k = 1, …, K`.
Non-negative multipliers `λ_k` whose suffix sums `S_k = Σ_{j ≥ k} λ_j n_j` all
stay in the unit disc prove that the plan is at least `Σ λ_k c_k` long.

The proof is a single induction from the first visit: reaching `q_1` from
`q_0` costs at least `S_1 · (q_1 − q_0)`, since `‖S_1‖ ≤ 1`, and what
remains is the same statement one visit shorter.

Everything is integer so the kernel checks certificates fast: half-planes
have integer coefficients and multipliers are natural numbers over a common
`scale`, `λ_k = m_k / scale`.
-/

namespace BellmanForest

/-- Half-plane `offset ≤ nx·x + ny·y` with integer coefficients. -/
structure IntPlane where
  nx : ℤ
  ny : ℤ
  offset : ℤ

def IntPlane.Holds (plane : IntPlane) (point : ℂ) : Prop :=
  (plane.offset : ℝ) ≤ plane.nx * point.re + plane.ny * point.im

/-- The visits are met in order, the first after `start`, the last by `length`. -/
def Reaches {α : Type*} (meets : α → ℝ → Prop) (start length : ℝ) : List α → Prop
  | [] => start ≤ length
  | visit :: rest => ∃ time, start ≤ time ∧ meets visit time ∧ Reaches meets time length rest

/-- Folds a certificate from the last visit back to the first: the suffix
sum `(sx, sy)` of `m·n` and the value `Σ m·c`; `none` when a suffix sum
leaves the disc of radius `scale` or the lengths differ. -/
def certFold (scale : ℤ) : List IntPlane → List ℕ → Option (ℤ × ℤ × ℤ)
  | [], [] => some (0, 0, 0)
  | plane :: planes, multiplier :: multipliers =>
    match certFold scale planes multipliers with
    | some (sx, sy, value) =>
      if (sx + multiplier * plane.nx) * (sx + multiplier * plane.nx) +
          (sy + multiplier * plane.ny) * (sy + multiplier * plane.ny) ≤ scale * scale then
        some (sx + multiplier * plane.nx, sy + multiplier * plane.ny,
          value + multiplier * plane.offset)
      else none
    | none => none
  | _, _ => none

/-- The multipliers, over `scale`, prove that meeting `planes` in order
costs `target`. -/
def certifies (scale : ℕ) (planes : List IntPlane) (multipliers : List ℕ) (target : ℚ) : Bool :=
  match certFold scale planes multipliers with
  | some (_, _, value) => decide (0 < scale ∧ target.num * scale ≤ target.den * value)
  | none => false

/-- A vector of the disc of radius `scale` pairs with `z` to at most
`scale · ‖z‖`. -/
theorem pairing_le_norm {sx sy scale : ℝ} (nonneg : 0 ≤ scale)
    (inside : sx * sx + sy * sy ≤ scale * scale) (z : ℂ) :
    sx * z.re + sy * z.im ≤ scale * ‖z‖ := by
  have norm_sq : ‖z‖ ^ 2 = z.re * z.re + z.im * z.im := by
    rw [Complex.sq_norm, Complex.normSq_apply]
  have bound_nonneg : 0 ≤ scale * ‖z‖ := mul_nonneg nonneg (norm_nonneg z)
  have squares : (sx * z.re + sy * z.im) ^ 2 ≤ (scale * ‖z‖) ^ 2 := by
    nlinarith [sq_nonneg (sx * z.im - sy * z.re), mul_self_nonneg z.re, mul_self_nonneg z.im,
      mul_le_mul_of_nonneg_right inside (add_nonneg (mul_self_nonneg z.re) (mul_self_nonneg z.im))]
  exact (abs_le_of_sq_le_sq squares bound_nonneg).trans' (le_abs_self _)

/-- What the visits still owe, seen from time `start`: the certificate value
is at most the pairing of the suffix sum with the current point plus
`scale` times the time left. -/
theorem certFold_le {γ : ℝ → ℂ} (lipschitz : LipschitzWith 1 γ) {scale : ℤ}
    (nonneg : 0 ≤ scale) :
    ∀ (planes : List IntPlane) (multipliers : List ℕ) (sx sy value : ℤ) (start length : ℝ),
      certFold scale planes multipliers = some (sx, sy, value) →
      Reaches (fun plane time => plane.Holds (γ time)) start length planes →
      (value : ℝ) ≤ sx * (γ start).re + sy * (γ start).im + scale * (length - start) := by
  have scale_nonneg : (0 : ℝ) ≤ scale := by exact_mod_cast nonneg
  intro planes
  induction planes with
  | nil =>
    intro multipliers sx sy value start length folded reaches
    cases multipliers with
    | nil =>
      simp only [certFold, Option.some.injEq, Prod.mk.injEq] at folded
      obtain ⟨rfl, rfl, rfl⟩ := folded
      simp only [Reaches] at reaches
      push_cast
      nlinarith
    | cons _ _ => simp [certFold] at folded
  | cons plane planes previous =>
    intro multipliers sx sy value start length folded reaches
    cases multipliers with
    | nil => simp [certFold] at folded
    | cons multiplier multipliers =>
      simp only [certFold] at folded
      cases rest : certFold scale planes multipliers with
      | none => simp [rest] at folded
      | some suffix =>
        obtain ⟨sx₀, sy₀, value₀⟩ := suffix
        simp only [rest] at folded
        split_ifs at folded with inside
        simp only [Option.some.injEq, Prod.mk.injEq] at folded
        obtain ⟨rfl, rfl, rfl⟩ := folded
        obtain ⟨time, after, meets, onwards⟩ := reaches
        have owed := previous multipliers sx₀ sy₀ value₀ time length rest onwards
        have reached : ((multiplier : ℤ) : ℝ) * plane.offset ≤
            ((multiplier : ℤ) : ℝ) * (plane.nx * (γ time).re + plane.ny * (γ time).im) :=
          mul_le_mul_of_nonneg_left meets (by positivity)
        have inside_real :
            ((sx₀ + multiplier * plane.nx : ℤ) : ℝ) * ((sx₀ + multiplier * plane.nx : ℤ) : ℝ) +
              ((sy₀ + multiplier * plane.ny : ℤ) : ℝ) * ((sy₀ + multiplier * plane.ny : ℤ) : ℝ) ≤
              (scale : ℝ) * scale := by
          exact_mod_cast inside
        have step := pairing_le_norm scale_nonneg inside_real (γ time - γ start)
        have travel : ‖γ time - γ start‖ ≤ time - start := by
          have bound := lipschitz.dist_le_mul time start
          rwa [dist_eq_norm, NNReal.coe_one, one_mul, Real.dist_eq, abs_of_nonneg (by linarith)]
            at bound
        have paid := mul_le_mul_of_nonneg_left travel scale_nonneg
        simp only [Complex.sub_re, Complex.sub_im] at step
        push_cast at step reached ⊢
        nlinarith

/-- A certified sequence of half-planes met in order from the origin within
`length` forces `target ≤ length`. -/
theorem certifies_le {γ : ℝ → ℂ} (lipschitz : LipschitzWith 1 γ) (origin : γ 0 = 0)
    {scale : ℕ} {planes : List IntPlane} {multipliers : List ℕ} {target : ℚ} {length : ℝ}
    (certified : certifies scale planes multipliers target = true)
    (reaches : Reaches (fun plane time => plane.Holds (γ time)) 0 length planes) :
    (target : ℝ) ≤ length := by
  unfold certifies at certified
  cases folded : certFold scale planes multipliers with
  | none => simp [folded] at certified
  | some result =>
    obtain ⟨sx, sy, value⟩ := result
    simp only [folded, decide_eq_true_eq] at certified
    obtain ⟨positive, reached⟩ := certified
    have owed := certFold_le lipschitz (Int.natCast_nonneg scale) planes multipliers sx sy value
      0 length folded reaches
    rw [origin] at owed
    simp only [Complex.zero_re, Complex.zero_im, mul_zero, add_zero, sub_zero, zero_add] at owed
    have scale_pos : (0 : ℝ) < scale := by exact_mod_cast positive
    have den_pos : (0 : ℝ) < target.den := by exact_mod_cast target.den_pos
    have reached_real : (target.num : ℝ) * scale ≤ target.den * value := by exact_mod_cast reached
    have target_eq : (target : ℝ) = target.num / target.den := by
      exact_mod_cast (Rat.num_div_den target).symm
    rw [target_eq, div_le_iff₀ den_pos]
    have : (target.num : ℝ) * scale ≤ target.den * (scale * length) := by
      calc (target.num : ℝ) * scale ≤ target.den * value := reached_real
        _ ≤ target.den * (scale * length) := by
          exact mul_le_mul_of_nonneg_left (by push_cast at owed ⊢; linarith) den_pos.le
    nlinarith

end BellmanForest
