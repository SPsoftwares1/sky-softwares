import DreadFormal

-- These are the security-relevant propositions. Their proof terms must depend
-- only on Lean's standard logical axioms; compiler-only unsafe axioms are
-- tolerated only in generated runtime definitions, never in these theorems.
#print axioms DreadFormal.execution_requires_both_gates
#print axioms DreadFormal.rejected_cannot_execute
#print axioms DreadFormal.verification_requires_both_gates
