-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! # The order of the queue

A model of `src/queue/mod.rs`. The queue has a list of songs and an order in
which they play. The order names places in the list of songs. -/

namespace MusicProofs

/-- `step::made_room` -/
def madeRoom (new place : Nat) : Nat := if place ≥ new then place + 1 else place

/-- `step::closed_up` -/
def closedUp (gone place : Nat) : Nat := if place > gone then place - 1 else place

/-- The order names every one of `n` songs, and none twice. -/
def Whole (n : Nat) (order : List Nat) : Prop :=
  order.Nodup ∧ ∀ place, place ∈ order ↔ place < n

/-- A new queue is whole. -/
theorem whole_new (n : Nat) : Whole n (List.range n) :=
  ⟨List.nodup_range, fun _ => List.mem_range⟩

theorem nodup_map {f : Nat → Nat} {l : List Nat}
    (apart : ∀ a ∈ l, ∀ b ∈ l, f a = f b → a = b) (h : l.Nodup) : (l.map f).Nodup := by
  induction l with
  | nil => simp
  | cons x l ih =>
    rw [List.nodup_cons] at h
    rw [List.map_cons, List.nodup_cons]
    refine ⟨?_, ih (fun a ha b hb => apart a (by simp [ha]) b (by simp [hb])) h.2⟩
    intro hx
    obtain ⟨y, hy, e⟩ := List.mem_map.mp hx
    exact h.1 (apart y (by simp [hy]) x (by simp) e ▸ hy)

/-- After a song came in at the place `new`, whatever its turn, the queue is
whole. `before` plays before it and `later` after it. -/
theorem whole_insert {n new : Nat} {before later : List Nat} (fits : new ≤ n)
    (h : Whole n (before ++ later)) :
    Whole (n + 1) (before.map (madeRoom new) ++ new :: later.map (madeRoom new)) := by
  obtain ⟨once, all⟩ := h
  have moved : ((before ++ later).map (madeRoom new)).Nodup :=
    nodup_map (fun a _ b _ e => by unfold madeRoom at e; split at e <;> split at e <;> omega) once
  have never : ∀ place, madeRoom new place ≠ new := by
    intro place e; unfold madeRoom at e; split at e <;> omega
  constructor
  · rw [List.map_append] at moved
    rw [List.nodup_append] at moved ⊢
    refine ⟨moved.1, ?_, ?_⟩
    · rw [List.nodup_cons]
      exact ⟨fun hx => (List.mem_map.mp hx).elim fun y hy => never y hy.2, moved.2.1⟩
    · intro a ha b hb e
      rcases List.mem_cons.mp hb with rfl | hb
      · obtain ⟨y, _, hy⟩ := List.mem_map.mp ha
        exact never y (hy.trans e)
      · exact moved.2.2 a ha b hb e
  · intro place
    have here : place ∈ before.map (madeRoom new) ++ new :: later.map (madeRoom new) ↔
        place = new ∨ ∃ old, old ∈ before ++ later ∧ madeRoom new old = place := by
      simp only [List.mem_append, List.mem_cons, List.mem_map]
      constructor
      · rintro (⟨y, h, e⟩ | h | ⟨y, h, e⟩)
        · exact .inr ⟨y, .inl h, e⟩
        · exact .inl h
        · exact .inr ⟨y, .inr h, e⟩
      · rintro (h | ⟨y, h | h, e⟩)
        · exact .inr (.inl h)
        · exact .inl ⟨y, h, e⟩
        · exact .inr (.inr ⟨y, h, e⟩)
    rw [here]
    constructor
    · rintro (rfl | ⟨old, h, rfl⟩)
      · omega
      · have := (all old).mp h
        unfold madeRoom; split <;> omega
    · intro small
      by_cases e : place = new
      · exact .inl e
      · by_cases big : place > new
        · exact .inr ⟨place - 1, (all _).mpr (by omega), by unfold madeRoom; split <;> omega⟩
        · exact .inr ⟨place, (all _).mpr (by omega), by unfold madeRoom; split <;> omega⟩

/-- After the song at the place `gone` was taken out, the queue is whole. -/
theorem whole_remove {n gone : Nat} {before later : List Nat}
    (h : Whole (n + 1) (before ++ gone :: later)) :
    Whole n ((before ++ later).map (closedUp gone)) := by
  obtain ⟨once, all⟩ := h
  have parts : (before ++ later).Nodup ∧ gone ∉ before ++ later := by
    rw [List.nodup_append, List.nodup_cons] at once
    refine ⟨?_, ?_⟩
    · rw [List.nodup_append]
      exact ⟨once.1, once.2.1.2, fun a ha b hb => once.2.2 a ha b (by simp [hb])⟩
    · rw [List.mem_append]
      rintro (h | h)
      · exact once.2.2 gone h gone (by simp) rfl
      · exact once.2.1.1 h
  have member : ∀ place, place ∈ before ++ later ↔ place < n + 1 ∧ place ≠ gone := by
    intro place
    have := all place
    simp only [List.mem_append, List.mem_cons] at this ⊢
    constructor
    · intro h
      refine ⟨this.mp (h.elim .inl (fun h => .inr (.inr h))), ?_⟩
      rintro rfl
      exact parts.2 (List.mem_append.mpr h)
    · rintro ⟨h, ne⟩
      rcases this.mpr h with h | h | h
      · exact .inl h
      · exact absurd h ne
      · exact .inr h
  constructor
  · apply nodup_map _ parts.1
    intro a ha b hb e
    have := (member a).mp ha
    have := (member b).mp hb
    unfold closedUp at e; split at e <;> split at e <;> omega
  · intro place
    have there := (all gone).mp (by simp)
    rw [List.mem_map]
    constructor
    · rintro ⟨old, h, rfl⟩
      have := (member old).mp h
      unfold closedUp; split <;> omega
    · intro small
      by_cases big : place ≥ gone
      · exact ⟨place + 1, (member _).mpr (by omega), by unfold closedUp; split <;> omega⟩
      · exact ⟨place, (member _).mpr (by omega), by unfold closedUp; split <;> omega⟩

/-- Two places of the order change their turns. Shuffle does nothing else. -/
inductive Swapped : List Nat → List Nat → Prop
  | none (order) : Swapped order order
  | two (a b c : List Nat) (x y : Nat) {order : List Nat} :
      Swapped order (a ++ x :: (b ++ y :: c)) → Swapped order (a ++ y :: (b ++ x :: c))

/-- However often turns are changed, the queue stays whole: shuffle plays every
song, and none twice. -/
theorem whole_shuffle {n : Nat} {order mixed : List Nat} (h : Whole n order)
    (s : Swapped order mixed) : Whole n mixed := by
  induction s with
  | none => exact h
  | two a b c x y _ ih =>
    obtain ⟨once, all⟩ := ih h
    constructor
    · simp only [List.nodup_append, List.nodup_cons, List.mem_append, List.mem_cons] at once ⊢
      grind
    · intro place
      rw [← all place]
      simp only [List.mem_append, List.mem_cons]
      grind

/-- After a song came in at `new`, every other place still names its song. -/
theorem same_song_insert {α : Type} (first rest : List α) (song : α) (place : Nat) :
    (first ++ song :: rest)[madeRoom first.length place]? = (first ++ rest)[place]? := by
  unfold madeRoom
  split
  · rw [List.getElem?_append_right (by omega), List.getElem?_append_right (by omega)]
    have : place + 1 - first.length = (place - first.length) + 1 := by omega
    rw [this, List.getElem?_cons_succ]
  · rw [List.getElem?_append_left (by omega), List.getElem?_append_left (by omega)]

/-- After a song was taken out, every other place still names its song. -/
theorem same_song_remove {α : Type} (first rest : List α) (song : α) (place : Nat)
    (other : place ≠ first.length) :
    (first ++ rest)[closedUp first.length place]? = (first ++ song :: rest)[place]? := by
  unfold closedUp
  split
  · rw [List.getElem?_append_right (by omega), List.getElem?_append_right (by omega)]
    have : place - first.length = (place - 1 - first.length) + 1 := by omega
    rw [this, List.getElem?_cons_succ]
  · rw [List.getElem?_append_left (by omega), List.getElem?_append_left (by omega)]

end MusicProofs
