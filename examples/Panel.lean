namespace StatusPanel

inductive PanelError where
  | unknown (position : Nat) (token : String)
  | underflow (position : Nat)
  | full (position : Nat)
  deriving Repr, DecidableEq

abbrev Panel := StateT Nat (Except PanelError)

def failAt (err : PanelError) : Panel Unit :=
  fun _ => .error err

def step (position : Nat) (token : String) : Panel Unit := do
  let current ← get
  if token == "inc" then
    if current < 9 then set (current + 1)
    else failAt (.full position)
  else if token == "dec" then
    if current == 0 then failAt (.underflow position)
    else set (current - 1)
  else if token == "reset" then
    set 0
  else
    failAt (.unknown position token)

def commands (position : Nat) (tokens : List String) : Panel Unit :=
  match tokens with
  | [] => pure ()
  | token :: rest => do
    step position token
    commands (position + 1) rest

-- Except wraps the success pair: there is no state result on failure.
-- Run from zero; the first command has position one.
def runPanel (tokens : List String) : Except PanelError Nat :=
  match (commands 1 tokens).run 0 with
  | .ok (_, value) => .ok value
  | .error err => .error err

example : runPanel [] = .ok 0 := by rfl
example : runPanel ["inc", "inc", "dec"] = .ok 1 := by rfl
example : runPanel ["inc", "reset", "dec", "inc"] = .error (.underflow 3) := by rfl
example : runPanel ["inc", "?", "reset"] = .error (.unknown 2 "?") := by rfl
example : runPanel (List.replicate 10 "inc") = .error (.full 10) := by rfl
example : runPanel (List.replicate 9 "inc" ++ ["reset"]) = .ok 0 := by rfl

def report (result : Except PanelError Nat) : String :=
  match result with
  | .ok n => s!"ok: {n}"
  | .error (.underflow pos) => s!"error {pos}: underflow"
  | .error (.full pos) => s!"error {pos}: full"
  | .error (.unknown pos token) => s!"error {pos}: unknown {token}"

end StatusPanel

def main : IO Unit := do
  for tokens in [["inc", "inc", "dec"], ["inc", "reset", "dec", "inc"],
                 ["inc", "?", "reset"], List.replicate 10 "inc"] do
    IO.println (StatusPanel.report (StatusPanel.runPanel tokens))
