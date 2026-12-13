module
prelude
public import Trusted.MirSemantics

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics

def word (value : BitVec 64) : Val :=
  .scalar ⟨.isize, false, BitVec.ofNat 128 value.toNat⟩

def modifiedRule : String := "rust-path-v1::is_the_modified"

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

noncomputable def theNamedIsTheModified (program : Program) : Prop :=
  ∀ name : BitVec 64,
    Returns program modifiedRule [word name, word name] (.bool true)

noncomputable def noOtherIsTheModified (program : Program) : Prop :=
  ∀ name modified : BitVec 64, name ≠ modified →
    Returns program modifiedRule [word name, word modified] (.bool false)

noncomputable def modifyGivesTheModifiedItsNewBody (program : Program) : Prop :=
  ∀ body newBody : BitVec 64,
    Returns program modifyRule [.bool true, word body, word newBody] (word newBody)

noncomputable def modifyKeepsTheBodyOfEveryOther (program : Program) : Prop :=
  ∀ body newBody : BitVec 64,
    Returns program modifyRule [.bool false, word body, word newBody] (word body)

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
  theNamedIsTheModified program ∧
  noOtherIsTheModified program ∧
  modifyGivesTheModifiedItsNewBody program ∧
  modifyKeepsTheBodyOfEveryOther program ∧
  removeTakesOutTheNamed program ∧
  removeKeepsEveryOther program ∧
  renameGivesTheNamedItsNewName program ∧
  renameKeepsTheNameOfEveryOther program

noncomputable def specs : Specs := ⟨fun _ _ => True, rules⟩

end Spec

end
