-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! A model of `src/index/store.rs`: after a stop at any moment of a writing, the app
finds the index from before it or the new one, never half of one.

What it takes from the system: a file whose writing was cut short is noticed as damaged
(the checksum), `sync_all` returns only when the disk has the file, and the disk keeps the
order of two changes of names. -/

namespace Music

/-- What is in a file: a whole index, known by a number, or something else. -/
inductive Content where
  | whole (index : Nat)
  | damaged
deriving DecidableEq

/-- The three names in the folder. -/
structure Folder where
  now : Option Content
  before : Option Content
  next : Option Content

/-- What the app finds: the last index, or the one before it. -/
def found (folder : Folder) : Option Nat :=
  match folder.now, folder.before with
  | some (.whole index), _ => some index
  | _, some (.whole index) => some index
  | _, _ => none

/-- `Store::open` has put a damaged index aside. -/
def Tidy (folder : Folder) : Prop := folder.now ≠ some .damaged

/-- The new file has grown to any part of itself. -/
def growing (part : Content) (folder : Folder) : Folder := { folder with next := some part }

/-- The last index gets the name of the one before, if there is one. -/
def moved (folder : Folder) : Folder :=
  { folder with now := none, before := folder.now.or folder.before }

/-- The new file gets the name of the last index. -/
def named (folder : Folder) : Folder := { folder with now := folder.next, next := none }

/-- The folder after a whole writing. -/
def written (new : Nat) (folder : Folder) : Folder := named (moved (growing (.whole new) folder))

/-- Every folder that a stop during a writing can leave. -/
inductive Moment (new : Nat) (folder : Folder) : Folder → Prop
  | start : Moment new folder folder
  | partly (part : Content) : Moment new folder (growing part folder)
  | between : Moment new folder (moved (growing (.whole new) folder))
  | finish : Moment new folder (written new folder)

/-- A whole writing is found. -/
theorem found_written (new : Nat) (folder : Folder) : found (written new folder) = some new := rfl

/-- After a stop at any moment the old index or the new one is found. The first time, when
there was none, there is still none or the new one. -/
theorem old_or_new {new : Nat} {folder left : Folder} (tidy : Tidy folder)
    (moment : Moment new folder left) : found left = found folder ∨ found left = some new := by
  cases moment with
  | start => exact .inl rfl
  | partly part => exact .inl rfl
  | finish => exact .inr rfl
  | between =>
    left
    obtain ⟨now, before, next⟩ := folder
    match now, before with
    | some (.whole _), _ => rfl
    | none, some (.whole _) => rfl
    | none, some .damaged => rfl
    | none, none => rfl
    | some .damaged, _ => exact absurd rfl tidy

/-- A folder is as ready for the next writing after a stop as it was before. -/
theorem tidy_after {new : Nat} {folder left : Folder} (tidy : Tidy folder)
    (moment : Moment new folder left) : Tidy left := by
  cases moment with
  | start => exact tidy
  | partly part => exact tidy
  | between => exact fun h => nomatch h
  | finish => exact fun h => nomatch h

/-- The index from before stays beside the new one, so damage to the new one is not the end
of the playlists. -/
theorem before_is_kept {new old : Nat} {folder : Folder} (known : folder.now = some (.whole old)) :
    found { written new folder with now := none } = some old := by
  simp [written, named, moved, growing, found, known]

/-- Without the step that puts damage aside, one writing would lose the good index: the
condition `Tidy` is needed. -/
theorem damage_must_go_aside : ∃ (new : Nat) (folder left : Folder), Moment new folder left ∧
    found folder ≠ none ∧ found left = none :=
  ⟨1, ⟨some .damaged, some (.whole 0), none⟩, _, .between, by decide, by decide⟩

end Music
