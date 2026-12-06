import Mathlib

namespace DreadFormal

inductive Phase where
  | idle
  | proposed
  | verified
  | executed
  | rejected
  deriving DecidableEq, Repr

def transition (current next : Phase) (proofVerified safetyChecked : Bool) : Option Phase :=
  match current, next with
  | .idle, .proposed => some .proposed
  | .proposed, .verified =>
      if proofVerified && safetyChecked then some .verified else none
  | .proposed, .rejected => some .rejected
  | .verified, .executed =>
      if proofVerified && safetyChecked then some .executed else none
  | _, _ => none

theorem execution_requires_both_gates
    (current : Phase) (proofVerified safetyChecked : Bool)
    (result : transition current .executed proofVerified safetyChecked = some .executed) :
    proofVerified = true /\ safetyChecked = true := by
  cases current <;> cases proofVerified <;> cases safetyChecked <;> simp [transition] at result ⊢

theorem rejected_cannot_execute
    (proofVerified safetyChecked : Bool) :
    transition .rejected .executed proofVerified safetyChecked = none := by
  rfl

theorem verification_requires_both_gates
    (proofVerified safetyChecked : Bool)
    (result : transition .proposed .verified proofVerified safetyChecked = some .verified) :
    proofVerified = true /\ safetyChecked = true := by
  simp [transition] at result
  exact result

end DreadFormal
