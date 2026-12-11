module
prelude
public import Trusted.MirSemantics

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics

def word (value : BitVec 64) : Val :=
  .scalar ⟨.isize, false, BitVec.ofNat 128 value.toNat⟩

def modifyRule : String := "rust-path-v1::body_after_modify"

def removeRule : String := "rust-path-v1::stays_after_remove"

def renameRule : String := "rust-path-v1::name_after_rename"

noncomputable def Returns (program : Program) (rule : String) (args : List Val)
    (result : Val) : Prop :=
  ∃ (defId : DefId) (body : Body),
    Trusted.MirSemantics.getElem? program.bodies defId = some body ∧
    body.identity = rule ∧
    SatisfiesPost (entryProgForBody program defId) { args := args }
      (fun outcome => outcome = TerminalOut.returned ⟨result, ⟨[]⟩⟩) ∧
    (¬ Diverges (entryProgForBody program defId) { args := args }) ∧
    Behavior (entryProgForBody program defId) { args := args }
      (TerminalOut.returned ⟨result, ⟨[]⟩⟩)

noncomputable def modifyGivesTheNamedItsNewBody (program : Program) : Prop :=
  ∀ name body newBody : BitVec 64,
    Returns program modifyRule
      [word name, word body, word name, word newBody] (word newBody)

noncomputable def modifyKeepsTheBodyOfEveryOther (program : Program) : Prop :=
  ∀ name body modified newBody : BitVec 64, name ≠ modified →
    Returns program modifyRule
      [word name, word body, word modified, word newBody] (word body)

noncomputable def removeTakesOutTheNamed (program : Program) : Prop :=
  ∀ name : BitVec 64,
    Returns program removeRule [word name, word name] (.bool false)

noncomputable def removeKeepsEveryOther (program : Program) : Prop :=
  ∀ name removed : BitVec 64, name ≠ removed →
    Returns program removeRule [word name, word removed] (.bool true)

noncomputable def renameGivesTheNamedItsNewName (program : Program) : Prop :=
  ∀ source target : BitVec 64,
    Returns program renameRule [word source, word source, word target] (word target)

noncomputable def renameKeepsTheNameOfEveryOther (program : Program) : Prop :=
  ∀ name source target : BitVec 64, name ≠ source →
    Returns program renameRule [word name, word source, word target] (word name)

noncomputable def rules (program : Program) : Prop :=
  modifyGivesTheNamedItsNewBody program ∧
  modifyKeepsTheBodyOfEveryOther program ∧
  removeTakesOutTheNamed program ∧
  removeKeepsEveryOther program ∧
  renameGivesTheNamedItsNewName program ∧
  renameKeepsTheNameOfEveryOther program

noncomputable def specs : Specs := ⟨fun _ _ => True, rules⟩

end Spec

end
