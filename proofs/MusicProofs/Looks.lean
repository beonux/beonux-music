-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0
/-! What the looks promise.

The wall of lamps changes whole blocks on the beat. Large flashes can harm a person, so WCAG
2.3.1 allows at most three in one second. `src/looks/wall.rs` waits `PAUSE`, which is 34
hundredths of a second, before it changes again. -/

namespace Looks

/-- The shortest time between two blocks, in hundredths of a second. -/
def pause : Nat := 34

/-- The times at which the block changes: each waits for the pause after the one before. -/
def Waits (times : Nat → Nat) : Prop := ∀ n, times n + pause ≤ times (n + 1)

/-- Four changes never fall into one second, wherever the second begins. -/
theorem at_most_three_changes_a_second (times : Nat → Nat) (waits : Waits times)
    (second n : Nat) (first : second ≤ times n) : second + 100 < times (n + 3) := by
  have one : times n + 34 ≤ times (n + 1) := waits n
  have two : times (n + 1) + 34 ≤ times (n + 2) := waits (n + 1)
  have three : times (n + 2) + 34 ≤ times (n + 3) := waits (n + 2)
  omega

/-- What a wall does with the beats of a song: a beat that comes too early changes nothing. -/
def change (last now : Nat) : Nat := if last + pause ≤ now then now else last

/-- So however fast the beats come, two blocks are the pause apart. -/
theorem a_new_block_waits (last now : Nat) (is_new : change last now ≠ last) :
    last + pause ≤ change last now := by
  unfold change at *
  split at is_new
  · rename_i late
    simp [late]
  · exact absurd rfl is_new

/-- The place of a lamp in the grid that all sizes follow is always in that grid. -/
theorem a_lamp_has_a_place (at_ count grid : Nat) (is_lamp : at_ < count) (some : 0 < grid) :
    at_ * grid / count < grid := by
  apply Nat.div_lt_of_lt_mul
  rw [Nat.mul_comm count grid, Nat.mul_comm at_ grid]
  exact Nat.mul_lt_mul_of_pos_left is_lamp some

end Looks
