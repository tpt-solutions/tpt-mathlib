/-!
Constant scaling: `2a ≤ 2c` from `a ≤ c`. The exporter writes `2 * a` as a
`scale` node with factor 2.
Exported with `lake exe tpt-export Scaled scaled_le` (see README.md).
-/

theorem scaled_le (a c : Int) (h : a ≤ c) : 2 * a ≤ 2 * c := by
  omega
