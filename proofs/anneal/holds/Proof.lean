-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0

module
prelude
public import Expected
import Anneal.MirWp
import Anneal.MirSymExec
import Init.Data.BitVec.Bootstrap
import Init.Data.BitVec.Lemmas
import Init.Omega
import Init.SimpLemmas
import Init.Tactics

namespace Proof

open Trusted.MirAst Trusted.MirSemantics
open Anneal.MirWp Anneal.MirTotal Anneal.MirSymExec Spec

/-! ## What the compiled function computes -/

noncomputable def v (id : Nat) : SymScalar := .var id .isize false
noncomputable def answer : SymBool := .cmp .le (v 1) (v 0)
noncomputable def vars : List SymVal := [.scalar (v 0), .scalar (v 1)]

theorem run :
    symRunSteps Captured.body_0 80 (symEntry Captured.body_0 vars) = .ret (.bool answer) := rfl

/-! ## What that is worth -/

theorem toNat_small {n : Nat} (h : n < 18446744073709551616) : (BitVec.ofNat 128 n).toNat = n := by
  rw [BitVec.toNat_ofNat]; exact Nat.mod_eq_of_lt (Nat.lt_trans h (by decide))

theorem fits {n : Nat} (h : n < 18446744073709551616) :
    checkVal (number n) (.int .isize false) = true := by
  have := checkVal_scalar_truncateBits .isize false (BitVec.ofNat 128 n)
  rw [truncateBits_of_toNat_lt (by rw [toNat_small h]; exact h)] at this
  exact this

theorem decode {n : Nat} (h : n < 18446744073709551616) :
    decodeScalar ⟨.isize, false, BitVec.ofNat 128 n⟩ = Int.ofNat n := by
  rw [decodeScalar_unsigned_of_lt (by rw [toNat_small h]; exact h), toNat_small h]

/-- The two numbers, by the place of their argument. -/
noncomputable def envOf (a b : Nat) : SymEnv := fun id =>
  match id with
  | 0 => number a
  | _ => number b

theorem v_eval {env : SymEnv} {id n : Nat} (at_id : env id = number n)
    (h : n < 18446744073709551616) : (v id).eval env = ⟨.isize, false, BitVec.ofNat 128 n⟩ := by
  have e := symScalar_var_eval (env := env) (id := id) (w := .isize) (s := false)
    (by rw [at_id]; exact fits h)
  rw [at_id] at e
  exact Val.scalar.inj e

theorem answer_eval {a b : Nat} (ha : a < 18446744073709551616) (hb : b < 18446744073709551616) :
    answer.eval (envOf a b) = decide (b ≤ a) := by
  rw [answer, SymBool.eval, v_eval (env := envOf a b) (id := 1) (n := b) rfl hb,
    v_eval (env := envOf a b) (id := 0) (n := a) rfl ha, evalBinOpComp_eq,
    (evalBinOp_cmp_eq _ _ _ _).2.2.2.1, decode hb, decode ha]
  exact decide_eq_decide.mpr Int.ofNat_le

/-! ## The claim -/

theorem all : tells Captured.program := by
  refine ⟨0, ⟨_, rfl, by decide⟩, fun a b ha hb => ⟨answer.eval (envOf a b), ?_, ?_⟩⟩
  · have e : vars.map (SymVal.eval (envOf a b)) = [number a, number b] := by
      dsimp only [vars, List.map, SymVal.eval]
      rw [v_eval (env := envOf a b) (id := 0) (n := a) rfl ha,
        v_eval (env := envOf a b) (id := 1) (n := b) rfl hb]; rfl
    have ok : ValidEntryArgs Captured.body_0 (vars.map (SymVal.eval (envOf a b))) := by
      rw [e]
      exact checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, fits ha,
        checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, fits hb, rfl⟩⟩
    have r := (symRunSteps_entry_behavior (p := Captured.program) (defId := 0)
      rfl rfl (envOf a b) ok run).2.2.1
    rw [e] at r
    exact r
  · rw [answer_eval ha hb, decide_eq_true_eq]

/-! ## No input at all makes it panic or run for ever -/

theorem safe : BodyVerified Captured.program 0 Captured.body_0 (fun _ => True) := by
  refine symRun_bodyVerified rfl rfl (symRunSteps_ret_symRun run) ?_
  intro xs valid _
  obtain ⟨a, _, rfl, ha, r⟩ := checkArgsMatch_cons_iff.mp valid
  obtain ⟨b, _, rfl, hb, r⟩ := checkArgsMatch_cons_iff.mp r
  cases checkArgsMatch_nil_iff.mp r
  let env : SymEnv := fun id => match id with | 0 => a | _ => b
  refine ⟨env, ?_⟩
  dsimp only [vars, List.map, SymVal.eval, v]
  rw [symScalar_var_eval (env := env) (id := 0) ha, symScalar_var_eval (env := env) (id := 1) hb]
  rfl

public theorem verify : Expected.claim := by
  refine ⟨rfl, rfl, rfl, rfl, rfl, rfl, ?_, all⟩
  intro id body found
  match id with
  | 0 =>
    have same : Captured.body_0 = body := Option.some.inj found
    subst body
    exact safe
  | _ + 1 => cases found

end Proof
