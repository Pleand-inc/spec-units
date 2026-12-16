module
prelude
public import Trusted.MirSemantics

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics

def NumberAt (memory : CallerMemory) (first : PtrVal) (index number : Nat) : Prop :=
  ∃ (id : AllocId) (allocation : Allocation) (bytes : List UInt8),
    first.allocId = some id ∧
    findAllocation id memory.allocations = some allocation ∧
    initBytes? ((allocation.bytes.drop (first.offsetBytes.toNat + index * 8)).take 8) =
      some bytes ∧
    bytes.length = 8 ∧
    decodeUInt .little bytes = number

def NumbersOfSlice (memory : CallerMemory) (first : PtrVal) (count : Nat)
    (numbers : List Nat) : Prop :=
  numbers.length = count ∧
  ∀ index number, numbers[index]? = some number →
    NumberAt memory first index number

def OnlyReturns (program : Program) (call : Query) (value : Val)
    (memory : CallerMemory) : Prop :=
  WellFormedV2 program call ∧
  ¬ DivergesV2 program call ∧
  BehaviorV2 program call (.returned ⟨value, memory⟩) ∧
  ∀ outcome, BehaviorV2 program call outcome → outcome = .returned ⟨value, memory⟩

def DecideIsRight (program : Program) : Prop :=
  match program.bodies[0]? with
  | none => False
  | some body =>
    ∀ call : Query, ValidEntryArgsV2 body call →
      match call.args with
      | [.slicePtr first count, .scalar name] =>
        ∃ (numbers : List Nat) (answer : Bool),
          NumbersOfSlice call.callerMem first count.toNat numbers ∧
          (answer = true ↔ ∀ number, number ∈ numbers → number ≠ name.bits.toNat) ∧
          OnlyReturns (entryProgForBody program 0) call (.bool answer) call.callerMem
      | _ => False

def specs : SpecsV2 := ⟨fun _ _ => True, DecideIsRight⟩

end Spec

end
