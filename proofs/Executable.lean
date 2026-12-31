import Std
def cap : Nat := 2027
def opening : Int := 1798779600
def transition (now : Int) (n : Nat) (duplicate : Bool) : Nat × Nat :=
  if now < opening then (1,n)
  else if duplicate then (2,n)
  else if n >= cap then (3,n)
  else (0,n+1)
theorem bounded (now : Int) (n : Nat) (d : Bool) (h : n ≤ cap) :
    (transition now n d).2 ≤ cap := by
  unfold transition
  split
  · exact h
  · split
    · exact h
    · split
      · exact h
      · simp
        omega
theorem failure_unchanged (now : Int) (n : Nat) (d : Bool)
    (h : (transition now n d).1 ≠ 0) : (transition now n d).2 = n := by
  by_cases t : now < opening
  · simp [transition, t]
  · by_cases dup : d = true
    · simp [transition, t, dup]
    · by_cases full : n ≥ cap
      · simp [transition, t, dup, full]
      · simp [transition, t, dup, full] at h
def main : IO Unit := do
  for now in [opening-1, opening, opening+1] do
    for n in [0,1,2026,2027] do
      for d in [false,true] do
        let (err,next) := transition now n d
        IO.println s!"{now},{n},{if d then 1 else 0},{err},{next}"
