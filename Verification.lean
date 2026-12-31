-- Experimental specification only. Not compiled or linked to deployed code.
import Std
def cap : Nat := 2027
def opening : Nat := 1798779600
def claim (now wallet : Nat) (claimed : List Nat) : List Nat :=
  if now < opening then claimed
  else if wallet ∈ claimed then claimed
  else if claimed.length < cap then wallet :: claimed
  else claimed
theorem early_rejected (now wallet : Nat) (s : List Nat)
    (h : now < opening) : claim now wallet s = s := by
  simp [claim, h]
theorem duplicate_rejected (now wallet : Nat) (s : List Nat)
    (h : wallet ∈ s) : claim now wallet s = s := by
  by_cases t : now < opening <;> simp [claim, t, h]
theorem full_rejected (now wallet : Nat) (s : List Nat)
    (h : ¬ s.length < cap) : claim now wallet s = s := by
  by_cases t : now < opening <;> by_cases w : wallet ∈ s <;> simp [claim, t, w, h]
