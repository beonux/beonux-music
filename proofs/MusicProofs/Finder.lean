-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! # What becomes of a file that was found

A model of `verdict` in `src/finder/rule.rs`, and of `is_gone` in `src/finder/mod.rs`. -/

namespace MusicProofs

/-- `rule::Verdict`; `return` is a word of Lean. -/
inductive Verdict | keep | back | pass | read
  deriving DecidableEq

/-- `rule::verdict`. A song has: it was here, its file is the same. -/
def verdict (song : Option (Bool × Bool)) (isPassed : Bool) : Verdict :=
  match song with
  | some (true, true) => .keep
  | some (true, false) => .read
  | some (false, same) => if isPassed then .pass else if same then .back else .read
  | none => if isPassed then .pass else .read

/-- Old tags are used only for a file that is still the same. -/
theorem old_tags_need_the_same_file (song : Option (Bool × Bool)) (isPassed : Bool)
    (h : verdict song isPassed = .keep ∨ verdict song isPassed = .back) :
    ∃ here, song = some (here, true) := by
  rcases song with _ | ⟨_ | _, _ | _⟩ <;> cases isPassed <;> simp_all [verdict]

/-- A file without a song is read, unless it was passed over before. -/
theorem no_file_is_forgotten (isPassed : Bool) :
    verdict none isPassed = .read ∨ isPassed = true := by
  cases isPassed <;> simp [verdict]

/-- A file that changed under a song that was there is always read. -/
theorem a_change_is_read (isPassed : Bool) : verdict (some (true, false)) isPassed = .read := rfl

/-- `Found::is_unsure`, for a place that was looked for. -/
def isUnsure (has cut shut : Bool) : Bool := !has && (cut || shut)

/-- `Found::is_gone` -/
def isGone (has cut shut : Bool) : Bool := !has && !isUnsure has cut shut

/-- A song goes only when its file was not found, everything was looked at, and the way to it
was open. -/
theorem gone_is_certain (has cut shut : Bool) :
    isGone has cut shut = true ↔ has = false ∧ cut = false ∧ shut = false := by
  cases has <;> cases cut <;> cases shut <;> simp [isGone, isUnsure]

/-- Found, unsure or gone: each place is exactly one of them. -/
theorem one_of_three (has cut shut : Bool) :
    has.toNat + (isUnsure has cut shut).toNat + (isGone has cut shut).toNat = 1 := by
  cases has <;> cases cut <;> cases shut <;> rfl

end MusicProofs
