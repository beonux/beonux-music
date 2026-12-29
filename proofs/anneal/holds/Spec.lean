-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0

module
prelude
public import Trusted.MirSemantics

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics

/-- `id` is the number Anneal gave the function called `name`. -/
def Named (program : Program) (name : String) (id : Nat) : Prop :=
  ∃ body, Trusted.MirSemantics.getElem? program.bodies id = some body ∧
    body.identity = name

/-- Given `args`, function `id` returns `result`. -/
def Returns (program : Program) (id : Nat) (args : List Val) (result : Val) : Prop :=
  Behavior (entryProgForBody program id) { args := args }
    (.returned ⟨result, ⟨[]⟩⟩)

/-- A `usize` holding `n`. -/
def number (n : Nat) : Val := .scalar ⟨.isize, false, BitVec.ofNat 128 n⟩

/-- For all two numbers, `holds` answers yes exactly when the bytes that are
asked for are left, so that no read goes past the end. -/
def tells (program : Program) : Prop :=
  ∃ id, Named program "rust-path-v1::holds" id ∧
    ∀ left asked : Nat, left < 2 ^ 64 → asked < 2 ^ 64 →
      ∃ yes : Bool, Returns program id [number left, number asked] (.bool yes) ∧
        (yes = true ↔ asked ≤ left)

/-- What Anneal must establish. Nothing is asked of callers for safety. -/
def specs : Specs := ⟨fun _ _ => True, tells⟩

end Spec

end
