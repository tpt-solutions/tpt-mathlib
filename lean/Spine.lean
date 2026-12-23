/-!
Phase 1 spine example: `a + b ≤ c + d` from `a ≤ c` and `b ≤ d`.
Exported with `lake exe tpt-export Spine add_le_add` (see README.md).
-/

theorem add_le_add (a b c d : Int) (h1 : a ≤ c) (h2 : b ≤ d) : a + b ≤ c + d := by
  omega
