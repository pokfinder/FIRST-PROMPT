import Std
def cap : Nat := 2027
def opening : Nat := 1798779600
def step (now wallet : Nat) (s : List Nat) : List Nat :=
  if now < opening then s else if wallet ∈ s then s else if s.length < cap then wallet :: s else s
theorem cap_preserved (now wallet : Nat) (s : List Nat) (h : s.length ≤ cap) :
    (step now wallet s).length ≤ cap := by
  unfold step
  split
  · exact h
  · split
    · exact h
    · split
      · simp only [List.length_cons]
        omega
      · exact h
theorem early_unchanged (now wallet : Nat) (s : List Nat) (h : now < opening) :
    step now wallet s = s := by simp [step, h]
theorem duplicate_unchanged (now wallet : Nat) (s : List Nat) (h : wallet ∈ s) :
    step now wallet s = s := by
  by_cases t : now < opening <;> simp [step, t, h]
-- Model only. Compilation and refinement to executable program are pending.
