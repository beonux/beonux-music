-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! # The lines of a playlist

A model of `Playlist::shift` in `src/playlist/mod.rs`: a line is taken out and
put in at another place. -/

namespace MusicProofs

variable {α : Type}

/-- `Playlist::shift` -/
def shift (lines : List α) (start goal : Nat) : List α :=
  if h : start < lines.length ∧ goal < lines.length then
    (lines.eraseIdx start).insertIdx goal lines[start]
  else lines

theorem line_and_others {lines : List α} {place : Nat} (h : place < lines.length) :
    (lines[place] :: lines.eraseIdx place).Perm lines := by
  induction lines generalizing place with
  | nil => simp at h
  | cons first others ih =>
    cases place with
    | zero => simp
    | succ place =>
      have h : place < others.length := by simpa using h
      simpa using (List.Perm.swap first others[place] _).trans ((ih h).cons first)

/-- No line is lost and none comes twice. -/
theorem shift_keeps_all (lines : List α) (start goal : Nat) :
    (shift lines start goal).Perm lines := by
  unfold shift
  split
  · next h =>
    have room : goal ≤ (lines.eraseIdx start).length := by
      rw [List.length_eraseIdx_of_lt h.1]; omega
    exact (List.perm_insertIdx _ _ room).trans (line_and_others h.1)
  · exact List.Perm.refl _

/-- The line stands where the person put it. -/
theorem shift_arrives {lines : List α} {start goal : Nat} (h : start < lines.length)
    (g : goal < lines.length) : (shift lines start goal)[goal]? = some lines[start] := by
  have room : goal ≤ (lines.eraseIdx start).length := by
    rw [List.length_eraseIdx_of_lt h]; omega
  simp [shift, h, g, List.getElem?_insertIdx_self, room]

/-- The others keep their order. -/
theorem shift_keeps_order {lines : List α} {start goal : Nat} (h : start < lines.length)
    (g : goal < lines.length) :
    (shift lines start goal).eraseIdx goal = lines.eraseIdx start := by
  simp [shift, h, g, List.eraseIdx_insertIdx_self]

end MusicProofs
