import Lake
open Lake DSL

-- Toolchain is pinned in `lean-toolchain` (Lean v4.36.0).
-- No Mathlib dependency yet: the Mathlib pin is an open question in todo.md.
package «tpt-mathlib-lean» where
  leanOptions := #[⟨`autoImplicit, false⟩]

@[default_target]
lean_lib Spine where
  roots := #[`Spine, `Scaled, `NonLinear]

lean_exe «tpt-export» where
  root := `ExportMain
