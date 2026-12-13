module
prelude
public import Expected
import Anneal.MirSymExec
import Anneal.MirWp.MarkerCrate
import Anneal.AiPcc.MirBridge

namespace Proof
open Trusted.MirAst Trusted.MirSemantics Anneal.MirWp Anneal.MirSymExec Anneal.MirWp.MarkerCrate

def v (i : Nat) : SymVal := .scalar (.var i .isize false)

def flag (i : Nat) : SymVal := .bool (.var i)

def pick : List Val → SymEnv
  | [], _ => .unit
  | first :: _, 0 => first
  | _ :: rest, index + 1 => pick rest index

def usize : MirTy := .int .isize false

theorem word_toNat (x : BitVec 64) : (BitVec.ofNat 128 x.toNat).toNat = x.toNat :=
  Anneal.InitLemmas.bv_toNat_ofNat_of_lt (Nat.lt_trans x.isLt (by decide))

theorem trunc (x : BitVec 64) :
    Anneal.MirTotal.truncateBitsComp .isize (BitVec.ofNat 128 x.toNat) =
      BitVec.ofNat 128 x.toNat :=
  truncateBitsComp_bitVec_of_lt x (by decide)

theorem eval_word {env : SymEnv} {i : Nat} {x : BitVec 64} (h : env i = Spec.word x) :
    SymVal.eval env (v i) = Spec.word x := by
  dsimp only [v, SymVal.eval, SymScalar.eval]
  rw [h]
  dsimp only [Spec.word]
  rw [trunc]

theorem eval_flag {env : SymEnv} {i : Nat} {given : Bool} (h : env i = .bool given) :
    SymVal.eval env (flag i) = .bool given := by
  dsimp only [flag, SymVal.eval, SymBool.eval]
  rw [h]

theorem decode_word (x : BitVec 64) :
    decodeScalar ⟨.isize, false, BitVec.ofNat 128 x.toNat⟩ = Int.ofNat x.toNat := by
  have bound : (BitVec.ofNat 128 x.toNat).toNat < intWidthModulus .isize := by
    rw [word_toNat]
    exact x.isLt
  rw [decodeScalar_unsigned_of_lt bound, word_toNat]

theorem check_word (x : BitVec 64) :
    checkVal (Spec.word x) (.int .isize false) = true := by
  have bound : (BitVec.ofNat 128 x.toNat).toNat <
      Anneal.AiPcc.modPow2 (Anneal.MirTotal.bitWidthComp .isize) := by
    rw [word_toNat]
    exact x.isLt
  exact Anneal.AiPcc.checkVal_uint_of_lt bound

theorem scalar_of_check {val : Val} (h : checkVal val (.int .isize false) = true) :
    ∃ sv, val = .scalar sv ∧ sv.width = .isize ∧ sv.signed = false ∧ sv.wf = true := by
  cases val with
  | scalar sv =>
    dsimp only [checkVal, Val.ty?] at h
    cases hWf : sv.wf with
    | false => rw [hWf] at h; cases h
    | true =>
      rw [hWf] at h
      cases sv with
      | mk w s b =>
        cases w <;> cases s <;> first | exact ⟨_, rfl, rfl, rfl, hWf⟩ | cases h
  | optionVal o => cases o <;> cases h
  | boxPtr _ o => cases o <;> cases h
  | enumVal ety variant =>
    dsimp only [checkVal, Val.ty?] at h
    cases hAdmitted : (enumAdmitted ety && Nat.blt variant ety.discriminants.length) with
    | false => rw [hAdmitted] at h; cases h
    | true => rw [hAdmitted] at h; cases h
  | tuple fields =>
    cases fields with
    | nil => cases h
    | cons first rest =>
      cases first with
      | scalar sv =>
        cases rest with
        | nil => cases h
        | cons second more =>
          cases second with
          | bool given =>
            cases more with
            | nil =>
              dsimp only [checkVal, Val.ty?] at h
              cases hWf : sv.wf with
              | false => rw [hWf] at h; cases h
              | true => rw [hWf] at h; cases h
            | cons _ _ => cases h
          | scalar _ | optionVal _ | boxPtr _ _ | char _ | ordering _ | unit | enumVal _ _
          | ptr _ | slicePtr _ _ | tuple _ | array _ | rangeTo _ | rangeFrom _
          | range _ _ | vec _ _ _ | adtVal _ _ | dynPtr _ _ | dynMeta _
          | bytes _ => cases h
      | bool _ | optionVal _ | boxPtr _ _ | char _ | ordering _ | unit | enumVal _ _
      | ptr _ | slicePtr _ _ | tuple _ | array _ | rangeTo _ | rangeFrom _
      | range _ _ | vec _ _ _ | adtVal _ _ | dynPtr _ _ | dynMeta _
      | bytes _ => cases h
  | bool _ | char _ | ordering _ | unit | ptr _
  | slicePtr _ _ | array _ | rangeTo _ | rangeFrom _
  | range _ _ | vec _ _ _ | adtVal _ _ | dynPtr _ _ | dynMeta _
  | bytes _ => cases h

theorem eval_scalar {env : SymEnv} {i : Nat} {sv : ScalarVal} (h : env i = .scalar sv)
    (hWidth : sv.width = .isize) (hSigned : sv.signed = false) (hWf : sv.wf = true) :
    SymVal.eval env (v i) = .scalar sv := by
  dsimp only [v, SymVal.eval, SymScalar.eval]
  rw [h]
  cases sv with
  | mk w s b =>
    dsimp only at hWidth hSigned
    subst hWidth
    subst hSigned
    dsimp only
    have kept : truncateBits .isize b = b := eq_of_beq hWf
    rw [Anneal.MirTotal.truncateBitsComp_eq, kept]

theorem peel {args : List Val} {tys : List MirTy}
    (h : checkArgsMatch args (usize :: tys) = true) :
    ∃ sv rest, args = .scalar sv :: rest ∧ sv.width = .isize ∧ sv.signed = false ∧
      sv.wf = true ∧ checkArgsMatch rest tys = true := by
  let ⟨val, rest, hArgs, hVal, hRest⟩ := checkArgsMatch_cons_iff.mp h
  let ⟨sv, hScalar, hWidth, hSigned, hWf⟩ := scalar_of_check hVal
  subst hScalar
  exact ⟨sv, rest, hArgs, hWidth, hSigned, hWf, hRest⟩

theorem peel_flag {args : List Val} {tys : List MirTy}
    (h : checkArgsMatch args (MirTy.bool :: tys) = true) :
    ∃ given rest, args = .bool given :: rest ∧ checkArgsMatch rest tys = true := by
  let ⟨val, rest, hArgs, hVal, hRest⟩ := checkArgsMatch_cons_iff.mp h
  let ⟨given, hGiven⟩ := checkVal_bool_iff.mp hVal
  subst hGiven
  exact ⟨given, rest, hArgs, hRest⟩

theorem cover2 {args : List Val} (h : checkArgsMatch args [usize, usize] = true) :
    ∃ env : SymEnv, [v 0, v 1].map (SymVal.eval env) = args := by
  let ⟨s0, r0, e0, w0, g0, f0, h0⟩ := peel h
  let ⟨s1, r1, e1, w1, g1, f1, h1⟩ := peel h0
  have e2 := checkArgsMatch_nil_iff.mp h1
  subst e2
  subst e1
  subst e0
  refine ⟨pick [.scalar s0, .scalar s1], ?_⟩
  dsimp only [List.map]
  rw [eval_scalar (i := 0) rfl w0 g0 f0, eval_scalar (i := 1) rfl w1 g1 f1]

theorem cover3 {args : List Val} (h : checkArgsMatch args [usize, usize, usize] = true) :
    ∃ env : SymEnv, [v 0, v 1, v 2].map (SymVal.eval env) = args := by
  let ⟨s0, r0, e0, w0, g0, f0, h0⟩ := peel h
  let ⟨s1, r1, e1, w1, g1, f1, h1⟩ := peel h0
  let ⟨s2, r2, e2, w2, g2, f2, h2⟩ := peel h1
  have e3 := checkArgsMatch_nil_iff.mp h2
  subst e3
  subst e2
  subst e1
  subst e0
  refine ⟨pick [.scalar s0, .scalar s1, .scalar s2], ?_⟩
  dsimp only [List.map]
  rw [eval_scalar (i := 0) rfl w0 g0 f0, eval_scalar (i := 1) rfl w1 g1 f1,
    eval_scalar (i := 2) rfl w2 g2 f2]

theorem cover_flag {args : List Val}
    (h : checkArgsMatch args [MirTy.bool, usize, usize] = true) :
    ∃ env : SymEnv, [flag 0, v 1, v 2].map (SymVal.eval env) = args := by
  let ⟨given, r0, e0, h0⟩ := peel_flag h
  let ⟨s1, r1, e1, w1, g1, f1, h1⟩ := peel h0
  let ⟨s2, r2, e2, w2, g2, f2, h2⟩ := peel h1
  have e3 := checkArgsMatch_nil_iff.mp h2
  subst e3
  subst e2
  subst e1
  subst e0
  refine ⟨pick [.bool given, .scalar s1, .scalar s2], ?_⟩
  dsimp only [List.map]
  rw [eval_flag (i := 0) rfl, eval_scalar (i := 1) rfl w1 g1 f1,
    eval_scalar (i := 2) rfl w2 g2 f2]

theorem eq_eval {env : SymEnv} {i j : Nat} {x y : BitVec 64}
    (hi : env i = Spec.word x) (hj : env j = Spec.word y) :
    SymBool.eval env (.cmp .eq (.var i .isize false) (.var j .isize false)) =
      (Int.ofNat x.toNat == Int.ofNat y.toNat) := by
  dsimp only [SymBool.eval, SymScalar.eval]
  rw [hi, hj]
  dsimp only [Spec.word]
  rw [trunc, trunc, Anneal.MirTotal.evalBinOpComp_eq, (evalBinOp_cmp_eq _ _ _ _).1]
  dsimp only
  rw [decode_word, decode_word]

theorem ne_eval {env : SymEnv} {i j : Nat} {x y : BitVec 64}
    (hi : env i = Spec.word x) (hj : env j = Spec.word y) :
    SymBool.eval env (.cmp .ne (.var i .isize false) (.var j .isize false)) =
      (Int.ofNat x.toNat != Int.ofNat y.toNat) := by
  dsimp only [SymBool.eval, SymScalar.eval]
  rw [hi, hj]
  dsimp only [Spec.word]
  rw [trunc, trunc, Anneal.MirTotal.evalBinOpComp_eq, (evalBinOp_cmp_eq _ _ _ _).2.1]
  dsimp only
  rw [decode_word, decode_word]

theorem same_word (x : BitVec 64) : (Int.ofNat x.toNat == Int.ofNat x.toNat) = true :=
  beq_self_eq_true _

theorem other_word {x y : BitVec 64} (h : x ≠ y) :
    (Int.ofNat x.toNat == Int.ofNat y.toNat) = false := by
  cases hEq : (Int.ofNat x.toNat == Int.ofNat y.toNat) with
  | false => rfl
  | true =>
    have hInt : Int.ofNat x.toNat = Int.ofNat y.toNat := eq_of_beq hEq
    have hNat : x.toNat = y.toNat := Int.ofNat.inj hInt
    exact absurd (bitVec_eq_of_toNat_eq hNat) h

theorem unset_of_not {given : Bool} (h : (!given) = true) : given = false := by
  cases given with
  | false => rfl
  | true => cases h

theorem paths0 :
    symRunPaths Captured.body_0 16 (.lit true)
      (symEntry Captured.body_0 [v 0, v 1]) =
      some [(.lit true, .bool (.cmp .eq (.var 0 .isize false) (.var 1 .isize false)))] := rfl

theorem paths1 :
    symRunPaths Captured.body_1 16 (.lit true)
      (symEntry Captured.body_1 [flag 0, v 1, v 2]) =
      some [(.var 0, v 2), (.not (.var 0), v 1)] := rfl

theorem paths2 :
    symRunPaths Captured.body_2 16 (.lit true)
      (symEntry Captured.body_2 [v 0, v 1]) =
      some [(.lit true, .bool (.cmp .ne (.var 0 .isize false) (.var 1 .isize false)))] := rfl

theorem paths3 :
    symRunPaths Captured.body_3 16 (.lit true)
      (symEntry Captured.body_3 [v 0, v 1, v 2]) =
      some [(.cmp .eq (.var 0 .isize false) (.var 1 .isize false), v 2),
            (.not (.cmp .eq (.var 0 .isize false) (.var 1 .isize false)), v 0)] := rfl

theorem verified0 :
    BodyVerified Captured.program 0 Captured.body_0 (fun _ => True) :=
  bodyVerified_of_symRunPaths rfl rfl paths0 (fun _ valid _ => cover2 valid)

theorem verified1 :
    BodyVerified Captured.program 1 Captured.body_1 (fun _ => True) :=
  bodyVerified_of_symRunPaths rfl rfl paths1 (fun _ valid _ => cover_flag valid)

theorem verified2 :
    BodyVerified Captured.program 2 Captured.body_2 (fun _ => True) :=
  bodyVerified_of_symRunPaths rfl rfl paths2 (fun _ valid _ => cover2 valid)

theorem verified3 :
    BodyVerified Captured.program 3 Captured.body_3 (fun _ => True) :=
  bodyVerified_of_symRunPaths rfl rfl paths3 (fun _ valid _ => cover3 valid)

theorem valid0 (a b : BitVec 64) :
    ValidEntryArgs Captured.body_0 [Spec.word a, Spec.word b] :=
  checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, check_word a,
    checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, check_word b, rfl⟩⟩

theorem valid1 (given : Bool) (a b : BitVec 64) :
    ValidEntryArgs Captured.body_1 [.bool given, Spec.word a, Spec.word b] :=
  checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, checkVal_bool_iff.mpr ⟨given, rfl⟩,
    checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, check_word a,
      checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, check_word b, rfl⟩⟩⟩

theorem valid2 (a b : BitVec 64) :
    ValidEntryArgs Captured.body_2 [Spec.word a, Spec.word b] :=
  checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, check_word a,
    checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, check_word b, rfl⟩⟩

theorem valid3 (a b c : BitVec 64) :
    ValidEntryArgs Captured.body_3 [Spec.word a, Spec.word b, Spec.word c] :=
  checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, check_word a,
    checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, check_word b,
      checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, check_word c, rfl⟩⟩⟩

theorem run0 (a b : BitVec 64) :
    Executes Captured.body_0
      (mkState 0 0 (initLocalsLoop Captured.body_0
        [Spec.word a, Spec.word b] 0 Captured.body_0.locals))
      (.bool (Int.ofNat a.toNat == Int.ofNat b.toNat)) := by
  let env := pick [Spec.word a, Spec.word b]
  have hArgs : [v 0, v 1].map (SymVal.eval env) = [Spec.word a, Spec.word b] := by
    dsimp only [List.map]
    rw [eval_word (env := env) (i := 0) rfl, eval_word (env := env) (i := 1) rfl]
  let ⟨res, hMem, hCond, hExec⟩ := symRunPaths_sound rfl paths0 env rfl
  rw [symEntry_toState, hArgs] at hExec
  cases hMem with
  | head _ =>
    dsimp only [SymVal.eval] at hExec
    rw [eq_eval (env := env) (i := 0) (j := 1) rfl rfl] at hExec
    exact hExec
  | tail _ hNil => cases hNil

theorem run1_set (a b : BitVec 64) :
    Executes Captured.body_1
      (mkState 0 0 (initLocalsLoop Captured.body_1
        [.bool true, Spec.word a, Spec.word b] 0 Captured.body_1.locals))
      (Spec.word b) := by
  let env := pick [.bool true, Spec.word a, Spec.word b]
  have hArgs : [flag 0, v 1, v 2].map (SymVal.eval env) =
      [.bool true, Spec.word a, Spec.word b] := by
    dsimp only [List.map]
    rw [eval_flag (env := env) (i := 0) rfl, eval_word (env := env) (i := 1) rfl,
      eval_word (env := env) (i := 2) rfl]
  let ⟨res, hMem, hCond, hExec⟩ := symRunPaths_sound rfl paths1 env rfl
  rw [symEntry_toState, hArgs] at hExec
  cases hMem with
  | head _ =>
    rw [eval_word (env := env) (i := 2) rfl] at hExec
    exact hExec
  | tail _ hTail =>
    cases hTail with
    | head _ => cases hCond
    | tail _ hNil => cases hNil

theorem run1_unset (a b : BitVec 64) :
    Executes Captured.body_1
      (mkState 0 0 (initLocalsLoop Captured.body_1
        [.bool false, Spec.word a, Spec.word b] 0 Captured.body_1.locals))
      (Spec.word a) := by
  let env := pick [.bool false, Spec.word a, Spec.word b]
  have hArgs : [flag 0, v 1, v 2].map (SymVal.eval env) =
      [.bool false, Spec.word a, Spec.word b] := by
    dsimp only [List.map]
    rw [eval_flag (env := env) (i := 0) rfl, eval_word (env := env) (i := 1) rfl,
      eval_word (env := env) (i := 2) rfl]
  let ⟨res, hMem, hCond, hExec⟩ := symRunPaths_sound rfl paths1 env rfl
  rw [symEntry_toState, hArgs] at hExec
  cases hMem with
  | head _ => cases hCond
  | tail _ hTail =>
    cases hTail with
    | head _ =>
      rw [eval_word (env := env) (i := 1) rfl] at hExec
      exact hExec
    | tail _ hNil => cases hNil

theorem run2 (a b : BitVec 64) :
    Executes Captured.body_2
      (mkState 0 0 (initLocalsLoop Captured.body_2
        [Spec.word a, Spec.word b] 0 Captured.body_2.locals))
      (.bool (Int.ofNat a.toNat != Int.ofNat b.toNat)) := by
  let env := pick [Spec.word a, Spec.word b]
  have hArgs : [v 0, v 1].map (SymVal.eval env) = [Spec.word a, Spec.word b] := by
    dsimp only [List.map]
    rw [eval_word (env := env) (i := 0) rfl, eval_word (env := env) (i := 1) rfl]
  let ⟨res, hMem, hCond, hExec⟩ := symRunPaths_sound rfl paths2 env rfl
  rw [symEntry_toState, hArgs] at hExec
  cases hMem with
  | head _ =>
    dsimp only [SymVal.eval] at hExec
    rw [ne_eval (env := env) (i := 0) (j := 1) rfl rfl] at hExec
    exact hExec
  | tail _ hNil => cases hNil

theorem run3 (a b c : BitVec 64) :
    Executes Captured.body_3
      (mkState 0 0 (initLocalsLoop Captured.body_3
        [Spec.word a, Spec.word b, Spec.word c] 0 Captured.body_3.locals))
      (match Int.ofNat a.toNat == Int.ofNat b.toNat with
        | true => Spec.word c
        | false => Spec.word a) := by
  let env := pick [Spec.word a, Spec.word b, Spec.word c]
  have hArgs : [v 0, v 1, v 2].map (SymVal.eval env) =
      [Spec.word a, Spec.word b, Spec.word c] := by
    dsimp only [List.map]
    rw [eval_word (env := env) (i := 0) rfl, eval_word (env := env) (i := 1) rfl,
      eval_word (env := env) (i := 2) rfl]
  let ⟨res, hMem, hCond, hExec⟩ := symRunPaths_sound rfl paths3 env rfl
  rw [symEntry_toState, hArgs] at hExec
  cases hMem with
  | head _ =>
    rw [eq_eval (env := env) (i := 0) (j := 1) rfl rfl] at hCond
    rw [eval_word (env := env) (i := 2) rfl] at hExec
    rw [hCond]
    exact hExec
  | tail _ hTail =>
    cases hTail with
    | head _ =>
      change (!SymBool.eval env
        (.cmp .eq (.var 0 .isize false) (.var 1 .isize false))) = true at hCond
      rw [eq_eval (env := env) (i := 0) (j := 1) rfl rfl] at hCond
      rw [eval_word (env := env) (i := 0) rfl] at hExec
      cases hEq : (Int.ofNat a.toNat == Int.ofNat b.toNat) with
      | true => rw [hEq] at hCond; cases hCond
      | false => exact hExec
    | tail _ hNil => cases hNil

theorem modified_named : Spec.theNamedIsTheModified Captured.program := by
  intro name
  have run := run0 name name
  rw [same_word] at run
  exact ⟨0, Captured.body_0, rfl, rfl, total_of_executes rfl rfl (valid0 _ _) run⟩

theorem modified_other : Spec.noOtherIsTheModified Captured.program := by
  intro name modified differs
  have run := run0 name modified
  rw [other_word differs] at run
  exact ⟨0, Captured.body_0, rfl, rfl, total_of_executes rfl rfl (valid0 _ _) run⟩

theorem modify_named : Spec.modifyGivesTheModifiedItsNewBody Captured.program := by
  intro body newBody
  exact ⟨1, Captured.body_1, rfl, rfl,
    total_of_executes rfl rfl (valid1 _ _ _) (run1_set body newBody)⟩

theorem modify_other : Spec.modifyKeepsTheBodyOfEveryOther Captured.program := by
  intro body newBody
  exact ⟨1, Captured.body_1, rfl, rfl,
    total_of_executes rfl rfl (valid1 _ _ _) (run1_unset body newBody)⟩

theorem remove_named : Spec.removeTakesOutTheNamed Captured.program := by
  intro name
  have run := run2 name name
  dsimp only [bne] at run
  rw [same_word] at run
  exact ⟨2, Captured.body_2, rfl, rfl, total_of_executes rfl rfl (valid2 _ _) run⟩

theorem remove_other : Spec.removeKeepsEveryOther Captured.program := by
  intro name removed differs
  have run := run2 name removed
  dsimp only [bne] at run
  rw [other_word differs] at run
  exact ⟨2, Captured.body_2, rfl, rfl, total_of_executes rfl rfl (valid2 _ _) run⟩

theorem rename_named : Spec.renameGivesTheNamedItsNewName Captured.program := by
  intro source target
  have run := run3 source source target
  rw [same_word] at run
  exact ⟨3, Captured.body_3, rfl, rfl, total_of_executes rfl rfl (valid3 _ _ _) run⟩

theorem rename_other : Spec.renameKeepsTheNameOfEveryOther Captured.program := by
  intro name source target differs
  have run := run3 name source target
  rw [other_word differs] at run
  exact ⟨3, Captured.body_3, rfl, rfl, total_of_executes rfl rfl (valid3 _ _ _) run⟩

public theorem verify : Expected.claim := by
  refine ⟨rfl, rfl, rfl, rfl, rfl, rfl, ?_,
    modified_named, modified_other, modify_named, modify_other,
    remove_named, remove_other, rename_named, rename_other⟩
  intro id body found
  cases id with
  | zero =>
    have same : Captured.body_0 = body := Option.some.inj found
    subst same
    exact verified0
  | succ id =>
    cases id with
    | zero =>
      have same : Captured.body_1 = body := Option.some.inj found
      subst same
      exact verified1
    | succ id =>
      cases id with
      | zero =>
        have same : Captured.body_2 = body := Option.some.inj found
        subst same
        exact verified2
      | succ id =>
        cases id with
        | zero =>
          have same : Captured.body_3 = body := Option.some.inj found
          subst same
          exact verified3
        | succ id => cases found

end Proof
