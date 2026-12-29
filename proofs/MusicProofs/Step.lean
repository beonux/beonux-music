-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! # The next and the previous song

A model of `after` and `before` in `src/queue/step.rs`. -/

namespace MusicProofs

/-- `step::after` -/
def after (at_ length : Nat) (around : Bool) : Option Nat :=
  if at_ < length ∧ length - at_ > 1 then some (at_ + 1)
  else if around ∧ length > 0 then some 0 else none

/-- `step::before` -/
def before (at_ length : Nat) (around : Bool) : Option Nat :=
  if at_ > 0 ∧ at_ < length then some (at_ - 1)
  else if around ∧ length > 0 then some (length - 1) else none

/-- Neither ever leaves the queue. -/
theorem stays {at_ length place : Nat} {around : Bool}
    (h : after at_ length around = some place ∨ before at_ length around = some place) :
    place < length := by
  unfold after before at h
  rcases h with h | h <;> split at h <;> try split at h
  all_goals first | (cases h; done) | (injection h with h; omega)

/-- The music goes `count` songs on. -/
def go (length : Nat) (around : Bool) : Nat → Option Nat
  | 0 => if length > 0 then some 0 else none
  | count + 1 => (go length around count).bind fun at_ => after at_ length around

/-- From the first song on, song after song plays in turn, so each turn comes once. -/
theorem in_turn (length : Nat) (around : Bool) (count : Nat) (h : count < length) :
    go length around count = some count := by
  induction count with
  | zero => simp [go, h]
  | succ count ih => simp [go, ih (by omega), after]; omega

/-- After the last one the music stops, or begins again when it goes around. -/
theorem at_the_end (length : Nat) (around : Bool) (h : length > 0) :
    go length around length = if around then some 0 else none := by
  cases length with
  | zero => omega
  | succ n => simp [go, in_turn (n + 1) around n (by omega), after]

/-- Back is the way back, inside the queue. -/
theorem there_and_back {at_ length : Nat} {around : Bool} (h : at_ < length) :
    (after at_ length around).bind (fun place => before place length around)
      = if at_ + 1 < length ∨ around then some at_ else none := by
  by_cases more : at_ + 1 < length
  · have next : after at_ length around = some (at_ + 1) := by
      unfold after; rw [ite_eq_left (by omega)]
    rw [next, ite_eq_left (.inl more)]
    show before (at_ + 1) length around = _
    unfold before; rw [ite_eq_left (by omega)]; rfl
  · have last : at_ = length - 1 := by omega
    cases around with
    | false =>
      have next : after at_ length false = none := by
        unfold after; rw [ite_eq_right (by omega), ite_eq_right (by simp)]
      rw [next, ite_eq_right (by simp [more])]; rfl
    | true =>
      have next : after at_ length true = some 0 := by
        unfold after; rw [ite_eq_right (by omega), ite_eq_left ⟨rfl, by omega⟩]
      rw [next, ite_eq_left (.inr rfl)]
      show before 0 length true = _
      unfold before; rw [ite_eq_right (by omega), ite_eq_left ⟨rfl, by omega⟩, last]

end MusicProofs
