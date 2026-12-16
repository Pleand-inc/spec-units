module
prelude
import Init.ByCases
import Init.Omega
import Init.Data.List.Lemmas
import Init.Data.List.Nat.TakeDrop
import Init.Data.List.TakeDrop
import Init.Data.BitVec.Lemmas
import Init.Data.BitVec.Bootstrap
import Spec
public import Expected
import Anneal.MirWp.LeBytesBridge
import Anneal.MirWp.Scalars
import Anneal.MirWp.V2Memory
import Anneal.MirWp.V2ReturnMem
import Anneal.MirWp.V2StepShield

namespace Proof

open Trusted.MirAst Trusted.MirSemantics Anneal.MirWp Anneal.MirWp.LeBytesBridge

abbrev u64 : MirTy := .int .i64 false
abbrev usize : MirTy := .int .isize false

abbrev word (x : Nat) : Val := .scalar ⟨.i64, false, BitVec.ofNat 128 x⟩
abbrev size (k : Nat) : Val := .scalar ⟨.isize, false, BitVec.ofNat 128 k⟩

theorem bits_toNat {x : Nat} (h : x < 2 ^ 64) : (BitVec.ofNat 128 x).toNat = x :=
  Nat.mod_eq_of_lt (Nat.lt_trans h (by decide))

theorem bits_small {w : IntWidth} (hw : intWidthModulus w = 2 ^ 64) {x : Nat}
    (h : x < 2 ^ 64) : (BitVec.ofNat 128 x).toNat < intWidthModulus w := by
  rw [bits_toNat h, hw]; exact h

theorem check_size {x : Nat} (h : x < 2 ^ 64) : checkValV2 (size x) usize = true :=
  checkVal_scalar_of_toNat_lt (w := .isize) (s := false) (bits_small rfl h)

theorem check_word {x : Nat} (h : x < 2 ^ 64) : checkValV2 (word x) u64 = true :=
  checkVal_scalar_of_toNat_lt (w := .i64) (s := false) (bits_small rfl h)

theorem decode_int {w : IntWidth} (hw : intWidthModulus w = 2 ^ 64) {x : Nat}
    (h : x < 2 ^ 64) :
    decodeScalar ⟨w, false, BitVec.ofNat 128 x⟩ = Int.ofNat x := by
  rw [decodeScalar_unsigned_of_lt (bits_small hw h), bits_toNat h]

theorem size_less {k n : Nat} (hk : k < 2 ^ 64) (hn : n < 2 ^ 64) :
    evalBinOp .lt (size k) (size n) = .ok (.bool (decide (k < n))) := by
  rw [(evalBinOp_cmp_eq .isize false _ _).2.2.1, decode_int rfl hk, decode_int rfl hn]
  simp

theorem word_equal {x y : Nat} (hx : x < 2 ^ 64) (hy : y < 2 ^ 64) :
    evalBinOp .eq (word x) (word y) = .ok (.bool (decide (x = y))) := by
  rw [(evalBinOp_cmp_eq .i64 false _ _).1, decode_int rfl hx, decode_int rfl hy]
  by_cases h : x = y
  · simp [h]
  · simp [h]
    omega

theorem size_next {k : Nat} (hk : k + 1 < 2 ^ 64) :
    evalBinOp .add (size k) (size 1) = .ok (size (k + 1)) := by
  have hk' : k < 2 ^ 64 := by omega
  rw [evalBinOp_add_unsigned_eq .isize (bits_small rfl hk') (bits_small rfl (by decide)),
    bits_toNat hk', bits_toNat (by decide)]
  exact congrArg (fun x => Except.ok (size x)) (Nat.mod_eq_of_lt hk)

theorem size_trunc {n : Nat} (hn : n < 2 ^ 64) :
    truncateBits .isize (BitVec.ofNat 128 n) = BitVec.ofNat 128 n :=
  truncateBits_of_toNat_lt (bits_small rfl hn)

theorem compute {bl : List MirTy} {l l1 l2 : List LocalSlot} {m m1 m2 : MemoryState}
    {ty : MirTy} {op : BinOp} {lhs rhs : Operand} {a b r : Val} {vt : List VTableDesc}
    (hOp : op = .lt ∨ op = .eq ∨ op = .add)
    (hl : evalPrimitiveOperandV2 bl l m lhs = .ok (a, l1, m1))
    (hr : evalPrimitiveOperandV2 bl l1 m1 rhs = .ok (b, l2, m2))
    (h : evalBinOp op a b = .ok r) :
    evalRvalueV2 bl l m ty (.binaryOp op lhs rhs) vt = .ok (r, l2, m2) := by
  rcases hOp with rfl | rfl | rfl <;>
  · unfold evalRvalueV2
    dsimp only
    rw [hl]
    dsimp only
    rw [hr]
    dsimp only
    rw [h]

noncomputable abbrev prog : Program := entryProgForBody Captured.program 0

structure Call where
  memory : CallerMemory
  first : PtrVal
  length : UInt64
  name : Nat
  nameSmall : name < 2 ^ 64

abbrev Call.slice (c : Call) : Val := .slicePtr c.first c.length
abbrev Call.count (c : Call) : Nat := c.length.toNat

theorem Call.small (c : Call) : c.count < 2 ^ 64 := c.length.toBitVec.isLt

structure Valid (c : Call) (m : MemoryState) : Prop where
  entry : m = entryMemoryWithCaller c.memory
  caller : validCallerMemory c.memory = true
  width : IntWidth.beq c.first.width .isize = true
  slice : refValidInMem m .shared (.slice u64) c.slice = .ok ()

abbrev at_ (c : Call) (m : MemoryState) (b i : Nat) (l : List LocalSlot) : State :=
  stateV2 (frameV2 0 b i l) c.memory m

abbrev held (v : Val) : LocalSlot := .immediate (some v)
abbrev empty : LocalSlot := .immediate none

abbrev head (c : Call) (k : Nat) (o : Option Val) : List LocalSlot :=
  [empty, held c.slice, held (word c.name), held (size k), held .unit, held .unit,
    .dead, .dead, .dead, .dead, .dead, .dead, .dead, .dead, .immediate o, empty,
    .dead, empty, empty, .dead, empty]

abbrev Ends (c : Call) (answer : Bool) (s : State) : Prop :=
  RunsV2 prog (fun o => o = .returned ⟨.bool answer, c.memory⟩) s

local macro "live" : tactic => `(tactic|
  refine runsV2_step (evalStepV2_storageLive rfl rfl rfl rfl rfl rfl rfl) ?_)
local macro "dead" : tactic => `(tactic|
  refine runsV2_step (evalStepV2_storageDead rfl rfl rfl rfl rfl rfl rfl) ?_)
local macro "set" rv:term ", " ok:term : tactic => `(tactic|
  refine runsV2_step (evalStepV2_assign_local rfl rfl rfl rfl $rv
    (writePlaceDestV2_immediate_ok $ok rfl rfl)) ?_)
local macro "jump" : tactic => `(tactic|
  refine runsV2_step ((evalStepV2_term rfl rfl rfl rfl).trans rfl) ?_)

theorem store {bl : List MirTy} {l l' : List LocalSlot} {m : MemoryState} {i : LocalId}
    {ty : MirTy} {v : Val} {old : Option Val} (hCheck : checkValV2 v ty = true)
    (hDest : resolvePlaceDestV2 bl l m ⟨i, []⟩ ty = .ok (.local i))
    (hSlot : Trusted.MirSemantics.getElem? l i = some (.immediate old))
    (hSet : setElem? l i (held v) = some l') :
    writePlaceV2 bl l m ⟨i, []⟩ ty v = .ok (l', m) := by
  unfold writePlaceV2
  rw [hDest]
  exact writePlaceDestV2_immediate_ok hCheck hSlot hSet

theorem returns {c : Call} {m : MemoryState} (hv : Valid c m) {l : List LocalSlot}
    {answer : Bool}
    (hSlot : Trusted.MirSemantics.getElem? l 0 = some (held (.bool answer))) :
    Ends c answer (at_ c m 8 0 l) := by
  cases hv.entry
  exact runsV2_done (evalStepV2_return_entry_ok hv.caller rfl rfl rfl rfl rfl rfl rfl hSlot
    rfl rfl rfl) rfl

theorem used_read {l : List LocalSlot} {m : MemoryState} {p : Place} {x : Nat}
    (h : readPlaceV2 Captured.body_0.locals l m false p = .ok (u64, some (word x), l, m)) :
    evalRvalueV2 Captured.body_0.locals l m u64 (.use (.copy p)) Captured.body_0.vtables =
      .ok (word x, l, m) := by
  unfold evalRvalueV2 evalOperandToSlotV2
  dsimp only
  rw [h]
  rfl

theorem length_read {c : Call} {m : MemoryState} (hv : Valid c m) {l : List LocalSlot}
    (hSlot : Trusted.MirSemantics.getElem? l 1 = some (held c.slice)) :
    evalRvalueV2 Captured.body_0.locals l m usize (.unaryOp .ptrMetadata (.copy ⟨1, []⟩))
      Captured.body_0.vtables = .ok (size c.count, l, m) := by
  have hRead : evalOperandToSlotV2 Captured.body_0.locals l m (.copy ⟨1, []⟩) =
      .ok (.ref .shared (.slice u64), some c.slice, l, m) := by
    unfold evalOperandToSlotV2 readPlaceV2
    dsimp only
    rw [hSlot]
    rfl
  unfold evalRvalueV2
  dsimp only
  rw [hRead]
  change (match refValidInMem m .shared (.slice u64) c.slice with
    | .error k => Except.error k
    | .ok () => Except.ok (Val.scalar ⟨.isize, false,
        truncateBits .isize (BitVec.ofNat 128 c.length.toNat)⟩, l, m)) = _
  rw [hv.slice, size_trunc c.small]

theorem reaches_test {c : Call} {m : MemoryState} (hv : Valid c m) {k : Nat} {o : Option Val}
    {answer less : Bool} (hk : k < 2 ^ 64)
    (hLess : evalBinOp .lt (size k) (size c.count) = .ok (.bool less))
    (hRest : Ends c answer (at_ c m 2 2
      [empty, held c.slice, held (word c.name), held (size k), held .unit, held .unit,
        held (.bool less), empty, empty, .dead, .dead, .dead, .dead, .dead, .immediate o, empty,
        .dead, empty, empty, .dead, empty])) :
    Ends c answer (at_ c m 1 0 (head c k o)) := by
  live
  live
  set rfl, check_size hk
  live
  live
  set (evalRvalueV2_ref_deref_ok rfl rfl rfl hv.slice), hv.width
  have hLen : execCoreCallWithMemOutcome m .sliceLen
      [(.ref .shared (.slice u64), c.slice)] usize = .ok (size c.count) m := by
    have hOp : execCoreCallOp m .sliceLen
        [(.ref .shared (.slice u64), c.slice)] usize = .ok (size c.count) := by
      change (match refValidInMem m .shared (.slice u64) c.slice with
        | .error k => Except.error k
        | .ok () => Except.ok (Val.scalar ⟨.isize, false,
            truncateBits .isize (BitVec.ofNat 128 c.length.toNat)⟩)) = _
      rw [hv.slice, size_trunc c.small]
    change (match execCoreCallOp m .sliceLen
        [(.ref .shared (.slice u64), c.slice)] usize with
      | .ok v => CoreCallOutcome.ok v m
      | .error k => CoreCallOutcome.fault k) = _
    rw [hOp]
  refine runsV2_step (evalStepV2_coreCall_contract_ok (callers := []) rfl rfl rfl rfl rfl rfl rfl rfl hLen
    (store (check_size c.small) rfl rfl rfl)) ?_
  dead
  set (compute (.inl rfl) rfl rfl hLess), rfl
  exact hRest

structure Holds (c : Call) (k x : Nat) : Prop where
  inside : k < c.count
  small : x < 2 ^ 64
  read : ∀ {m : MemoryState} {l : List LocalSlot}, Valid c m →
    Trusted.MirSemantics.getElem? l 1 = some (held c.slice) →
    Trusted.MirSemantics.getElem? l 13 = some (held (size k)) →
    readPlaceV2 Captured.body_0.locals l m false ⟨1, [.deref, .index 13]⟩ =
      .ok (u64, some (word x), l, m)

theorem compares {c : Call} {m : MemoryState} (hv : Valid c m) {k x : Nat} {o : Option Val}
    (hx : Holds c k x) {answer : Bool}
    (hFound : x = c.name → answer = false)
    (hNext : x ≠ c.name → Ends c answer (at_ c m 1 0 (head c (k + 1) (some (size c.count))))) :
    Ends c answer (at_ c m 1 0 (head c k o)) := by
  have hk : k < 2 ^ 64 := Nat.lt_trans hx.inside c.small
  have hLess : evalBinOp .lt (size k) (size c.count) = .ok (.bool true) := by
    rw [size_less hk c.small, decide_eq_true hx.inside]
  refine reaches_test hv hk hLess ?_
  jump
  dead
  dead
  live
  live
  live
  live
  set rfl, check_size hk
  set (length_read hv rfl), check_size c.small
  set (compute (.inl rfl) rfl rfl hLess), rfl
  jump
  set (used_read (hx.read hv rfl rfl)), check_word hx.small
  live
  set rfl, check_word c.nameSmall
  set (compute (.inr (.inl rfl)) rfl rfl (word_equal hx.small c.nameSmall)), rfl
  by_cases h : x = c.name
  · rw [decide_eq_true h]
    cases hFound h
    jump
    dead
    dead
    dead
    set rfl, rfl
    dead
    dead
    dead
    dead
    dead
    jump
    exact returns hv rfl
  · rw [decide_eq_false h]
    jump
    dead
    dead
    dead
    set rfl, rfl
    dead
    dead
    set (compute (.inr (.inr rfl)) rfl rfl (size_next (Nat.lt_of_le_of_lt hx.inside c.small))),
      check_size (Nat.lt_of_le_of_lt hx.inside c.small)
    set rfl, rfl
    dead
    jump
    exact hNext h

theorem finishes {c : Call} {m : MemoryState} (hv : Valid c m) {o : Option Val} :
    Ends c true (at_ c m 1 0 (head c c.count o)) := by
  have hLess : evalBinOp .lt (size c.count) (size c.count) = .ok (.bool false) := by
    rw [size_less c.small c.small, decide_eq_false (Nat.lt_irrefl _)]
  refine reaches_test hv c.small hLess ?_
  jump
  dead
  dead
  live
  set rfl, rfl
  dead
  dead
  dead
  set rfl, rfl
  dead
  jump
  exact returns hv rfl

noncomputable def absent (name : Nat) : List Nat → Bool
  | [] => true
  | x :: rest => !decide (x = name) && absent name rest

theorem walks {c : Call} {m : MemoryState} (hv : Valid c m) :
    ∀ (rest : List Nat) (k : Nat) (o : Option Val), k + rest.length = c.count →
      (∀ i x, rest[i]? = some x → Holds c (k + i) x) →
      Ends c (absent c.name rest) (at_ c m 1 0 (head c k o))
  | [], k, o, hLen, _ => by
    cases (show k = c.count from hLen)
    exact finishes hv
  | x :: rest, k, o, hLen, hHolds => by
    refine compares hv (hHolds 0 x rfl) ?_ ?_
    · intro h
      simp [absent, h]
    · intro h
      rw [show absent c.name (x :: rest) = absent c.name rest by simp [absent, h]]
      refine walks hv rest (k + 1) _ (by simp at hLen; omega) ?_
      intro i y hy
      rw [show k + 1 + i = k + (i + 1) by omega]
      exact hHolds (i + 1) y hy

theorem borrowed {m : MemoryState} {p : PtrVal} {length : UInt64}
    (h : refValidInMem m .shared (.slice u64) (.slicePtr p length) = .ok ())
    (hPos : 0 < length.toNat) :
    ∃ id a, p.allocId = some id ∧ findAllocation id m.allocations = some a ∧
      a.live = true ∧ p.offsetBytes.toNat + length.toNat * 8 ≤ a.bytes.length ∧
      isAligned a p.offsetBytes.toNat 3 = true ∧
      isSliceAllInit ((a.bytes.drop p.offsetBytes.toNat).take (length.toNat * 8)) = true := by
  change (match sliceFromRawPartsCheck m false 8 3 p length with
    | .error k => Except.error k
    | .ok _ => Except.ok ()) = _ at h
  unfold sliceFromRawPartsCheck sliceRefRawCheck at h
  dsimp only at h
  by_cases hFits : Nat.blt (length.toNat * 8) isizeMaxBytes = true
  · cases hId : p.allocId with
    | none => simp [hId, hFits, hPos] at h
    | some id =>
      cases hFind : findAllocation id m.allocations with
      | none => simp [hId, hFits, hFind] at h
      | some a =>
        simp only [hId, hFits, hFind] at h
        cases hLive : a.live <;> cases hIn : isInBounds a p.offsetBytes.toNat (length.toNat * 8) <;>
          cases hAlign : isAligned a p.offsetBytes.toNat 3 <;>
          cases hInit : isSliceAllInit ((a.bytes.drop p.offsetBytes.toNat).take (length.toNat * 8)) <;>
          simp [hLive, hIn, hAlign, hInit] at h
        exact ⟨id, a, rfl, hFind, hLive, Nat.le_of_ble_eq_true hIn, hAlign, hInit⟩
  · simp [hFits] at h

theorem initialized : ∀ {bytes : List AllocByte}, isSliceAllInit bytes = true →
    ∃ raw, initBytes? bytes = some raw
  | [], _ => ⟨[], rfl⟩
  | .uninit :: _, h => nomatch h
  | .init b _ :: rest, h => by
    obtain ⟨raw, hRaw⟩ := initialized (bytes := rest) h
    exact ⟨b :: raw, by unfold initBytes?; rw [hRaw]⟩

theorem initialized_part {bytes : List AllocByte} (h : isSliceAllInit bytes = true) :
    (∀ n, isSliceAllInit (bytes.take n) = true) ∧ ∀ n, isSliceAllInit (bytes.drop n) = true := by
  induction bytes with
  | nil => exact ⟨fun n => by simp [isSliceAllInit], fun n => by simp [isSliceAllInit]⟩
  | cons b rest ih =>
    cases b with
    | uninit => nomatch h
    | init x prov =>
      have hRest := ih h
      refine ⟨fun n => ?_, fun n => ?_⟩
      · cases n with
        | zero => rfl
        | succ n => exact hRest.1 n
      · cases n with
        | zero => exact h
        | succ n => exact hRest.2 n

theorem index_read {l : List LocalSlot} {m : MemoryState} {k : Nat} (hk : k < 2 ^ 64)
    (hSlot : Trusted.MirSemantics.getElem? l 13 = some (held (size k))) :
    resolveIndexProjsV2 Captured.body_0.locals l m [.index 13] =
      .ok [.constantIndex k (k + 1) false] := by
  have hIndex : readIndexLocalV2 Captured.body_0.locals l m 13 = .ok k := by
    unfold readIndexLocalV2
    rw [hSlot]
    exact congrArg Except.ok (bits_toNat hk)
  unfold resolveIndexProjsV2
  rw [hIndex]
  rfl

theorem element_address {m : MemoryState} {p : PtrVal} {id : AllocId} {a : Allocation}
    {n k : Nat} (hId : p.allocId = some id) (hFind : findAllocation id m.allocations = some a)
    (hLive : a.live = true) (hIn : isInBounds a (p.offsetBytes.toNat + k * 8) 8 = true)
    (hAlign : isAligned a (p.offsetBytes.toNat + k * 8) 3 = true) (hk : k < n) :
    sliceElemAddrV2 m u64 p n [.constantIndex k (k + 1) false] =
      .ok (u64, id, p.offsetBytes.toNat + k * 8) := by
  have hOffset : constantIndexOffset n k (k + 1) false = .ok k := by
    unfold constantIndexOffset
    simp [Nat.blt, Nat.ble_eq_true_of_le hk]
  have hLayout : layoutOfTyV2 u64 = some ⟨8, 3⟩ := rfl
  have hLeaf : projectMemoryLayoutV2 u64 [] = .ok (u64, 0) := rfl
  unfold sliceElemAddrV2
  simp [hLayout, hOffset, hLeaf, hId, hFind, hLive, hIn, hAlign]

theorem element {c : Call} (hv : Valid c (entryMemoryWithCaller c.memory)) {k : Nat}
    (hk : k < c.count) : ∃ x, Spec.NumberAt c.memory c.first k x ∧ Holds c k x := by
  obtain ⟨id, a, hId, hFind, hLive, hIn, hAlign, hInit⟩ :=
    borrowed hv.slice (Nat.lt_of_le_of_lt (Nat.zero_le k) hk)
  have hk64 : k < 2 ^ 64 := Nat.lt_trans hk c.small
  have hEnd : c.first.offsetBytes.toNat + c.count * 8 ≤ a.bytes.length := hIn
  have hBytes : (a.bytes.drop (c.first.offsetBytes.toNat + k * 8)).take 8 =
      (((a.bytes.drop c.first.offsetBytes.toNat).take (c.count * 8)).drop (k * 8)).take 8 := by
    rw [List.drop_take, List.take_take, List.drop_drop, Nat.min_eq_left (by omega)]
  obtain ⟨raw, hRaw⟩ := initialized
    ((initialized_part ((initialized_part hInit).2 (k * 8))).1 8)
  rw [← hBytes] at hRaw
  have hLength : ((a.bytes.drop (c.first.offsetBytes.toNat + k * 8)).take 8).length = 8 := by
    rw [List.length_take, List.length_drop]
    omega
  have hRawLength : raw.length = 8 := (initBytes?_length hRaw).trans hLength
  have hSmall : decodeUInt .little raw < 2 ^ 64 := by
    have h := decodeUInt_lt .little raw
    rw [hRawLength] at h
    exact h
  refine ⟨decodeUInt .little raw, ⟨id, a, raw, hId, hFind, hRaw, hRawLength, rfl⟩,
    hk, hSmall, ?_⟩
  intro m l hValid hSlice hIndex
  cases hValid.entry
  have hInElement : isInBounds a (c.first.offsetBytes.toNat + k * 8) 8 = true :=
    Nat.ble_eq_true_of_le (by omega)
  have hAlignElement : isAligned a (c.first.offsetBytes.toNat + k * 8) 3 = true := by
    unfold isAligned at hAlign ⊢
    simp only [Bool.and_eq_true] at hAlign ⊢
    refine ⟨hAlign.1, ?_⟩
    have hBase : c.first.offsetBytes.toNat % 8 = 0 := Nat.eq_of_beq_eq_true hAlign.2
    exact Anneal.InitLemmas.nat_beq_iff _ _ |>.mpr
      (show (c.first.offsetBytes.toNat + k * 8) % 8 = 0 by omega)
  have hLoad : loadIndirectV2 (entryMemoryWithCaller c.memory) u64
      ⟨id, c.first.offsetBytes.toNat + k * 8⟩ = .ok (some (word (decodeUInt .little raw))) := by
    unfold loadIndirectV2
    rw [show layoutOfTyV2 u64 = some ⟨8, 3⟩ from rfl]
    dsimp only
    rw [readBytes_ok_of_alloc (m := entryMemoryWithCaller c.memory) hFind hLive hInElement
      hAlignElement]
    exact (decodeVal_int_of_initBytes? .little .i64 false hLength hRaw).1
  unfold readPlaceV2
  dsimp only
  rw [hSlice, index_read hk64 hIndex]
  change readDerefSliceV2 l (entryMemoryWithCaller c.memory) (.slice u64) (held c.slice)
    [.constantIndex k (k + 1) false] = _
  unfold readDerefSliceV2
  dsimp only
  rw [element_address hId hFind hLive hInElement hAlignElement hk]
  dsimp only
  rw [hLoad]

theorem collect {P : Nat → Nat → Prop} : ∀ {n : Nat}, (∀ i, i < n → ∃ x, P i x) →
    ∃ xs : List Nat, xs.length = n ∧ ∀ i x, xs[i]? = some x → P i x
  | 0, _ => ⟨[], rfl, fun _ _ h => by simp at h⟩
  | n + 1, h => by
    obtain ⟨x, hx⟩ := h 0 (Nat.succ_pos n)
    obtain ⟨xs, hLength, hAll⟩ := collect (P := fun i x => P (i + 1) x)
      (fun i hi => h (i + 1) (Nat.succ_lt_succ hi))
    refine ⟨x :: xs, congrArg Nat.succ hLength, fun i y hy => ?_⟩
    cases i with
    | zero => cases hy; exact hx
    | succ i => exact hAll i y hy

theorem absent_iff {name : Nat} : ∀ {numbers : List Nat},
    absent name numbers = true ↔ ∀ x, x ∈ numbers → x ≠ name
  | [] => by simp [absent]
  | x :: rest => by simp [absent, absent_iff (numbers := rest)]

theorem slice_argument {v : Val} (h : checkValV2 v (.ref .shared (.slice u64)) = true) :
    ∃ first length, v = .slicePtr first length := by
  cases v with
  | slicePtr first length => exact ⟨first, length, rfl⟩
  | boxPtr _ length | optionVal length => cases length <;> cases h
  | _ => cases h

theorem word_argument {v : Val} (h : checkValV2 v u64 = true) :
    ∃ x, x < 2 ^ 64 ∧ v = word x := by
  obtain ⟨bits, hv, hTrunc⟩ := checkVal_int_iff.mp (show checkVal v u64 = true by
    cases v with
    | scalar _ => exact h
    | boxPtr _ length | optionVal length => cases length <;> cases h
    | _ => cases h)
  refine ⟨bits.toNat, ?_, ?_⟩
  · rw [← hTrunc, toNat_truncateBits]
    exact Nat.mod_lt _ (by decide)
  · rw [hv, word, BitVec.ofNat_toNat, BitVec.setWidth_eq]

theorem arguments {call : Query} (hValid : ValidEntryArgsV2 Captured.body_0 call) :
    ∃ c : Call, call = ⟨[c.slice, word c.name], c.memory⟩ ∧
      Valid c (entryMemoryWithCaller c.memory) := by
  obtain ⟨hMemory, hArgs, hRefs, _⟩ := hValid
  obtain ⟨args, memory⟩ := call
  match args with
  | [] => nomatch hArgs
  | [a] =>
    change (checkValV2 a _ && false) = true at hArgs
    simp at hArgs
  | a :: b :: d :: rest =>
    change (checkValV2 a _ && (checkValV2 b _ && false)) = true at hArgs
    simp at hArgs
  | [a, b] =>
    change (checkValV2 a (.ref .shared (.slice u64)) &&
      (checkValV2 b u64 && true)) = true at hArgs
    change (refsValidInMem (entryMemoryWithCaller memory) (.ref .shared (.slice u64)) a &&
      _) = true at hRefs
    simp only [Bool.and_eq_true] at hArgs hRefs
    obtain ⟨first, length, rfl⟩ := slice_argument hArgs.1
    obtain ⟨name, hSmall, rfl⟩ := word_argument hArgs.2.1
    refine ⟨⟨memory, first, length, name, hSmall⟩, rfl, rfl, hMemory, hArgs.1, ?_⟩
    have h := hRefs.1
    change (match refValidInMem (entryMemoryWithCaller memory) .shared (.slice u64)
        (.slicePtr first length) with
      | .ok () => true
      | .error _ => false) = true at h
    dsimp only
    split at h
    · assumption
    · nomatch h

theorem starts {c : Call} (hValid : ValidEntryArgsV2 Captured.body_0
      ⟨[c.slice, word c.name], c.memory⟩) :
    initStateV2 prog ⟨[c.slice, word c.name], c.memory⟩ =
      .ok (at_ c (entryMemoryWithCaller c.memory) 0 0
        [empty, held c.slice, held (word c.name), .dead, .dead, held .unit,
          .dead, .dead, .dead, .dead, .dead, .dead, .dead, .dead, empty, empty,
          .dead, empty, empty, .dead, empty]) :=
  BodyCtx.initStateV2_ok_frameV2 ⟨Captured.program, 0, Captured.body_0⟩ rfl rfl hValid

theorem decide_is_right {call : Query} (hValid : ValidEntryArgsV2 Captured.body_0 call) :
    ∃ c : Call, call = ⟨[c.slice, word c.name], c.memory⟩ ∧
      ∃ (numbers : List Nat) (answer : Bool),
        Spec.NumbersOfSlice c.memory c.first c.count numbers ∧
        (answer = true ↔ ∀ number, number ∈ numbers → number ≠ c.name) ∧
        Spec.OnlyReturns prog call (.bool answer) c.memory := by
  obtain ⟨c, rfl, hv⟩ := arguments hValid
  obtain ⟨numbers, hCount, hNumbers⟩ := collect (fun i hi => element hv (k := i) hi)
  refine ⟨c, rfl, numbers, absent c.name numbers,
    ⟨hCount, fun i x h => (hNumbers i x h).1⟩, absent_iff, ?_⟩
  have hRuns : Ends c (absent c.name numbers) (at_ c (entryMemoryWithCaller c.memory) 0 0
      [empty, held c.slice, held (word c.name), .dead, .dead, held .unit,
        .dead, .dead, .dead, .dead, .dead, .dead, .dead, .dead, empty, empty,
        .dead, empty, empty, .dead, empty]) := by
    live
    set rfl, rfl
    live
    jump
    refine walks hv numbers 0 none (by rw [hCount, Nat.zero_add]) ?_
    intro i x h
    rw [Nat.zero_add]
    exact (hNumbers i x h).2
  obtain ⟨_, hExec⟩ := execProgV2_of_runsV2 (starts hValid) hRuns
  obtain ⟨hWell, hReturns, hEnds, hOnly⟩ := spec_and_behaviorV2_of_exec_eq hExec
  exact ⟨hWell, hEnds, hReturns, (hOnly (fun o => o = _) rfl).2⟩

public theorem verify : Expected.claim := by
  refine ⟨rfl, rfl, rfl, rfl, rfl, rfl, ?_, ?_⟩
  · intro defId body hFound
    cases defId with
    | zero =>
      cases hFound
      refine ⟨rfl, rfl, fun call hValid _ => ?_⟩
      obtain ⟨_, _, _, _, _, _, hOnly⟩ := decide_is_right hValid
      exact hOnly.1
    | succ _ => cases hFound
  · intro call hValid
    obtain ⟨c, rfl, numbers, answer, hNumbers, hAnswer, hOnly⟩ := decide_is_right hValid
    dsimp only
    rw [bits_toNat c.nameSmall]
    exact ⟨numbers, answer, hNumbers, hAnswer, hOnly⟩

end Proof
