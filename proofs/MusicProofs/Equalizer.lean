-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0
/-! What the equalizer promises.

`src/equalizer/filter.rs` divides by `whole = one + width / height`. Here all numbers are
multiples of the same small part, so `one` is some whole number. A filter of this kind dies
away after the sound, and never swings by itself, exactly when its two numbers `turn` and
`rest` lie in a triangle (E. I. Jury): `-whole < rest < whole` and
`-(whole + rest) < turn < whole + rest`. -/

namespace Equalizer

/-- `turn` is twice the cosine, and `rest` is `one - width`. For every slider, every level and
every rate the two lie in the triangle, as `width` is above zero and the cosine within one. -/
theorem no_slider_swings_by_itself (one width cosine : Int) (some : 0 < width)
    (real : 0 < one) (low : -one < cosine) (high : cosine < one) :
    let whole := one + width
    let rest := one - width
    (0 < whole + rest) ∧ rest < whole ∧
      0 < whole + rest + 2 * cosine ∧ 2 * cosine < whole + rest := by
  intro whole rest
  refine ⟨?_, ?_, ?_, ?_⟩ <;> omega

/-- A slider on its way, in quarters of a decibel: one step nearer, and never past its place. -/
def step (now wanted : Int) : Int := now + max (-1) (min 1 (wanted - now))

/-- How far it still has to go. -/
def way (now wanted : Int) : Nat := (wanted - now).natAbs

theorem each_step_is_one_nearer (now wanted : Int) :
    way (step now wanted) wanted = way now wanted - 1 := by
  unfold way step
  omega

/-- So many steps later. -/
def after : Nat → Int → Int → Int
  | 0, now, _ => now
  | n + 1, now, wanted => after n (step now wanted) wanted

/-- It arrives, and stays there. -/
theorem a_slider_arrives (n : Nat) (now wanted : Int) (enough : way now wanted ≤ n) :
    after n now wanted = wanted := by
  induction n generalizing now with
  | zero => unfold way at enough; simp only [after]; omega
  | succ n more =>
    apply more
    rw [each_step_is_one_nearer]
    omega

/-- No filter goes further than 30 decibels, so the longest way takes 240 steps of 64 frames. -/
theorem no_way_is_longer (now wanted : Int) (one : -120 ≤ now ∧ now ≤ 120)
    (other : -120 ≤ wanted ∧ wanted ≤ 120) : after 240 now wanted = wanted := by
  apply a_slider_arrives
  unfold way
  omega

end Equalizer
