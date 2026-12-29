-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! # How large a cover is drawn

A model of `fit` in `src/reader/fit.rs`, with numbers that have no end. In Rust the largest
product is that of two numbers of 32 bits, which 64 bits hold. -/

namespace MusicProofs

/-- `shrunk` in `fit`, for a side of the picture and its longest side. -/
def shrunk (points side longest : Nat) : Nat := max ((points * side + longest / 2) / longest) 1

/-- `reader::fit` -/
def fit (width height side : Nat) : Nat × Nat :=
  if max width height ≤ side then (width, height)
  else (shrunk width side (max width height), shrunk height side (max width height))

theorem shrunk_le (points side longest : Nat) (h : points ≤ longest) (hs : 0 < side)
    (hl : 0 < longest) : shrunk points side longest ≤ side := by
  have product : points * side ≤ side * longest := by
    rw [Nat.mul_comm side longest]; exact Nat.mul_le_mul_right side h
  have : (points * side + longest / 2) / longest < side + 1 := by
    rw [Nat.div_lt_iff_lt_mul hl, Nat.add_mul]
    omega
  unfold shrunk
  omega

/-- No side is longer than was asked for, so the cover fits its place in the hand-over. -/
theorem a_cover_fits (width height side : Nat) (hs : 0 < side) :
    (fit width height side).1 ≤ side ∧ (fit width height side).2 ≤ side := by
  unfold fit
  split
  · constructor <;> simp only <;> omega
  · exact ⟨shrunk_le _ _ _ (by omega) hs (by omega), shrunk_le _ _ _ (by omega) hs (by omega)⟩

/-- No side becomes nothing. -/
theorem a_cover_stays (width height side : Nat) (hw : 0 < width) (hh : 0 < height) :
    0 < (fit width height side).1 ∧ 0 < (fit width height side).2 := by
  unfold fit
  split
  · exact ⟨hw, hh⟩
  · constructor <;> simp only [shrunk] <;> omega

/-- A small cover is not made larger. -/
theorem a_small_cover_is_kept (width height side : Nat) (h : max width height ≤ side) :
    fit width height side = (width, height) := by
  simp [fit, h]

/-- The longest side becomes exactly as long as was asked for. -/
theorem the_longest_side_is_used (side longest : Nat) (hs : 0 < side) (hl : 0 < longest) :
    shrunk longest side longest = side := by
  have : (longest * side + longest / 2) / longest = side := by
    rw [Nat.mul_add_div hl, Nat.div_eq_of_lt (by omega)]; rfl
  unfold shrunk
  omega

/-- The shape stays: each side is off by at most half a point, unless it would be nothing. -/
theorem the_shape_stays (points side longest : Nat) (hl : 0 < longest)
    (h : 1 < shrunk points side longest) :
    2 * (shrunk points side longest * longest) ≤ 2 * (points * side) + longest ∧
      2 * (points * side) ≤ 2 * (shrunk points side longest * longest) + longest := by
  have same : shrunk points side longest = (points * side + longest / 2) / longest := by
    unfold shrunk at h ⊢; omega
  rw [same]
  have parts := Nat.div_add_mod (points * side + longest / 2) longest
  have rest := Nat.mod_lt (points * side + longest / 2) hl
  rw [Nat.mul_comm] at parts
  omega

end MusicProofs
