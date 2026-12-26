import Lean

/-!
`tpt-export MODULE DECL` prints the JSON export (schema version 1) of a theorem
declared in `MODULE`, in the linear-integer-arithmetic fragment.

A numeral may multiply a term (`2 * a`), which exports as a `scale` node. Anything
else outside that fragment (a product of two non-constant terms, other types,
function application, `∧`, …) makes the export fail with an error. It never
emits a partial contract.
-/
open Lean Meta

/-- Map a relation application to (relation name, lhs, rhs). `≥` and `>` are
flipped so that only `le`, `lt`, `eq` reach the output. -/
def relOf (fn : Name) (args : Array Expr) : Option (String × Expr × Expr) :=
  match fn, args.size with
  | ``LE.le, 4 => some ("le", args[2]!, args[3]!)
  | ``LT.lt, 4 => some ("lt", args[2]!, args[3]!)
  | ``GE.ge, 4 => some ("le", args[3]!, args[2]!)
  | ``GT.gt, 4 => some ("lt", args[3]!, args[2]!)
  | ``Eq, 3 => some ("eq", args[1]!, args[2]!)
  | _, _ => none

/-- A closed integer numeral, possibly negated, e.g. `3` or `-3`. -/
partial def numeral? (e : Expr) : Option Int :=
  let (fn, args) := e.getAppFnArgs
  match fn, args.size with
  | ``OfNat.ofNat, 3 => args[1]!.rawNatLit?.map (fun n => (n : Int))
  | ``Neg.neg, 3 => (numeral? args[2]!).map (fun n => -n)
  | _, _ => none

/-- Convert an `Int` expression to the tpt-mathlib expression JSON. -/
partial def exprJson (e : Expr) : MetaM Json := do
  let e ← instantiateMVars e
  if let .fvar id := e then
    let decl ← id.getDecl
    return Json.mkObj [("kind", "var"), ("name", toJson decl.userName.toString)]
  let (fn, args) := e.getAppFnArgs
  match fn, args.size with
  | ``HAdd.hAdd, 6 => do
    return Json.mkObj [("kind", "add"), ("lhs", ← exprJson args[4]!), ("rhs", ← exprJson args[5]!)]
  | ``HSub.hSub, 6 => do
    return Json.mkObj [("kind", "sub"), ("lhs", ← exprJson args[4]!), ("rhs", ← exprJson args[5]!)]
  | ``Neg.neg, 3 => do
    return Json.mkObj [("kind", "neg"), ("arg", ← exprJson args[2]!)]
  | ``HMul.hMul, 6 => do
    -- Only a numeral may multiply a term, so the result stays linear.
    match numeral? args[4]!, numeral? args[5]! with
    | some k, _ => return Json.mkObj [("kind", "scale"), ("factor", toJson k), ("arg", ← exprJson args[5]!)]
    | none, some k => return Json.mkObj [("kind", "scale"), ("factor", toJson k), ("arg", ← exprJson args[4]!)]
    | none, none => throwError "product of two non-constant terms (outside linear integer arithmetic): {e}"
  | ``OfNat.ofNat, 3 =>
    match args[1]!.rawNatLit? with
    | some n => return Json.mkObj [("kind", "int"), ("value", toJson (n : Int))]
    | none => throwError "unsupported numeral in {e}"
  | _, _ => throwError "unsupported expression (outside linear integer arithmetic): {e}"

/-- Convert a proposition to the tpt-mathlib proposition JSON. -/
def propJson (t : Expr) : MetaM Json := do
  let t ← instantiateMVars t
  let (fn, args) := t.getAppFnArgs
  match relOf fn args with
  | some (rel, l, r) =>
    return Json.mkObj [("lhs", ← exprJson l), ("rel", toJson rel), ("rhs", ← exprJson r)]
  | none => throwError "unsupported proposition (outside the spine fragment): {t}"

/-- Render an `Int` expression as readable text, e.g. `a + b`. -/
partial def renderExpr (e : Expr) : MetaM String := do
  let e ← instantiateMVars e
  if let .fvar id := e then
    return (← id.getDecl).userName.toString
  let (fn, args) := e.getAppFnArgs
  let operand (x : Expr) : MetaM String := do
    let s ← renderExpr x
    let (f, _) := (← instantiateMVars x).getAppFnArgs
    return if f == ``HAdd.hAdd || f == ``HSub.hSub then s!"({s})" else s
  match fn, args.size with
  | ``HAdd.hAdd, 6 => return s!"{← operand args[4]!} + {← operand args[5]!}"
  | ``HSub.hSub, 6 => return s!"{← operand args[4]!} - {← operand args[5]!}"
  | ``Neg.neg, 3 => return s!"-{← operand args[2]!}"
  | ``HMul.hMul, 6 => return s!"{← operand args[4]!} * {← operand args[5]!}"
  | ``OfNat.ofNat, 3 =>
    match args[1]!.rawNatLit? with
    | some n => return toString n
    | none => throwError "unsupported numeral in {e}"
  | _, _ => throwError "unsupported expression (outside linear integer arithmetic): {e}"

/-- Render a proposition, e.g. `a + b ≤ c + d`. -/
def renderProp (t : Expr) : MetaM String := do
  let t ← instantiateMVars t
  let (fn, args) := t.getAppFnArgs
  match relOf fn args with
  | some (rel, l, r) =>
    let sym := match rel with | "le" => "≤" | "lt" => "<" | _ => "="
    return s!"{← renderExpr l} {sym} {← renderExpr r}"
  | none => throwError "unsupported proposition (outside the spine fragment): {t}"

/-- Export one declaration whose type is `∀ vars, hyps → concl`. -/
def exportDecl (ci : ConstantInfo) : MetaM Json := do
  forallTelescope ci.type fun xs body => do
    let mut requires : Array Json := #[]
    for x in xs do
      let d ← x.fvarId!.getDecl
      if ← isProp d.type then
        requires := requires.push (← propJson d.type)
      else if !d.type.isConstOf ``Int then
        throwError "variable {d.userName} has type {d.type}; only Int is supported"
    let ensures ← propJson body
    let statement ← renderProp body
    let thm := Json.mkObj [
      ("name", toJson ci.name.toString),
      ("statement", toJson statement),
      ("tags", Json.arr #[]),
      ("depends_on", Json.arr #[]),
      ("contract", Json.mkObj [
        ("requires", Json.arr requires),
        ("ensures", Json.arr #[ensures])])]
    return Json.mkObj [
      ("schema_version", toJson (1 : Nat)),
      ("theorems", Json.arr #[thm]),
      ("definitions", Json.arr #[])]

unsafe def main (args : List String) : IO UInt32 := do
  match args with
  | [modName, declName] =>
    initSearchPath (← findSysroot)
    let env ← importModules #[{ module := modName.toName }] {} 0
    let some ci := env.find? declName.toName
      | IO.eprintln s!"no declaration named {declName} in module {modName}"; return 1
    let coreCtx : Core.Context := { fileName := "<tpt-export>", fileMap := default }
    let (json, _, _) ← (exportDecl ci).toIO coreCtx { env := env }
    IO.println json.pretty
    return 0
  | _ =>
    IO.eprintln "usage: tpt-export MODULE DECL"
    return 2
