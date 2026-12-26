//! Rust code generation from a [`VerifiedTheorem`].
//!
//! Two shapes are produced:
//!
//! * [`emit_stub`]: `pub fn NAME(vars...)` with the contract checks around an
//!   empty body. A place to write the implementation.
//! * [`emit_checked_wrapper`]: `pub fn checked_NAME(vars...) -> Result<R,
//!   ContractViolation>` that checks `requires`, calls a target function, and
//!   then checks `ensures` over the inputs.
//!
//! Contract checks are configured with [`ContractChecks`]:
//!
//! * `DebugAssert` uses `debug_assert!`. It is compiled out of release builds,
//!   so it fails *open* there.
//! * `FailClosed` always checks and returns `Err(ContractViolation)`. It is
//!   present in every build profile.
//!
//! All arithmetic in the checks is done in `i128`, so `i64` inputs cannot
//! overflow the check expressions.
//!
//! Generated code contains no `unsafe` (enforced by a test).

use proc_macro2::{Literal, TokenStream};
use quote::{format_ident, quote};
use std::fmt;
use tpt_mathlib_core::{Expr, Prop, Rel};
use tpt_mathlib_smt::VerifiedTheorem;

/// How contract clauses are checked in the generated code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ContractChecks {
    /// `debug_assert!`: removed in release builds (fails open there).
    #[default]
    DebugAssert,
    /// Always checked; a violation returns `Err(ContractViolation)`. Fails
    /// closed in every build profile.
    FailClosed,
}

/// The function a checked wrapper calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrapperTarget {
    /// Path to the target function, e.g. `tpt_math::linear::add`.
    pub path: String,
    /// Return type of the target, e.g. `i64`. `None` means `()`.
    pub return_type: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmitError {
    /// A theorem variable cannot be a Rust identifier.
    InvalidIdentifier { name: String },
    /// The wrapper target path or return type does not parse as Rust.
    InvalidTarget { text: String },
    /// Generated code could not be parsed back. This is a generator bug.
    Unparseable { message: String },
    /// The `f64` wrapper needs `FailClosed`: it rejects non-finite inputs by
    /// returning an error, which `DebugAssert` does not do.
    RequiresFailClosed,
}

impl fmt::Display for EmitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EmitError::InvalidIdentifier { name } => {
                write!(f, "{name:?} is not a valid Rust identifier")
            }
            EmitError::InvalidTarget { text } => write!(f, "cannot parse target {text:?}"),
            EmitError::Unparseable { message } => {
                write!(f, "generated code does not parse: {message}")
            }
            EmitError::RequiresFailClosed => {
                write!(f, "the f64 wrapper requires ContractChecks::FailClosed")
            }
        }
    }
}

impl std::error::Error for EmitError {}

/// Emit a function stub for a verified theorem.
pub fn emit_stub(v: &VerifiedTheorem, checks: ContractChecks) -> Result<String, EmitError> {
    let t = v.theorem();
    let params = params_of(v)?;
    let name = ident(&t.name)?;
    let pre = check_items(&t.contract.requires, checks, "requires")?;
    let post = check_items(&t.contract.ensures, checks, "ensures")?;

    let tokens = match checks {
        ContractChecks::DebugAssert => quote! {
            #[allow(unused_variables)]
            pub fn #name(#(#params),*) {
                #(#pre)*
                // Implementation pending: this stub only checks the contract.
                #(#post)*
            }
        },
        ContractChecks::FailClosed => quote! {
            #[allow(unused_variables)]
            pub fn #name(#(#params),*) -> Result<(), ContractViolation> {
                #(#pre)*
                // Implementation pending: this stub only checks the contract.
                #(#post)*
                Ok(())
            }
        },
    };
    finish(v, prelude(checks), tokens)
}

/// Emit `checked_NAME`, which checks `requires`, calls `target`, then checks
/// `ensures` over the inputs.
pub fn emit_checked_wrapper(
    v: &VerifiedTheorem,
    target: &WrapperTarget,
    checks: ContractChecks,
) -> Result<String, EmitError> {
    emit_wrapper(v, target, checks, ArgMode::I64)
}

/// Like [`emit_checked_wrapper`], but the target receives each variable as an
/// exact `tpt_math_exact::BigRational` instead of an `i64`.
///
/// The contract is still checked over the `i64` inputs in `i128`, and each
/// input is converted to a rational without rounding. The target therefore
/// computes on the same values the contract was proven about. The generated
/// code refers to the `tpt_math_exact` crate by path, so the crate must be a
/// dependency of the project that includes it.
pub fn emit_exact_checked_wrapper(
    v: &VerifiedTheorem,
    target: &WrapperTarget,
    checks: ContractChecks,
) -> Result<String, EmitError> {
    emit_wrapper(v, target, checks, ArgMode::ExactRational)
}

/// Emit `checked_NAME` for a target that takes `f64` arguments.
///
/// The policy has two parts.
///
/// * **Inputs are checked exactly.** Each `f64` is converted to its exact
///   rational value (every finite `f64` is a dyadic rational, so the conversion
///   is lossless). The `requires` and `ensures` clauses are evaluated over those
///   rationals. A proof over ℚ therefore applies to the values the target
///   receives, with no rounding in the check.
/// * **Non-finite inputs fail closed.** NaN and infinities have no rational
///   value, so the wrapper returns `ContractViolation` for them before the target
///   is called.
///
/// The wrapper does not check the target's `f64` result. Rounding in the
/// target's own arithmetic is outside the contract. A bound on that rounding
/// would need the contract to talk about the result, which the IR cannot yet do.
pub fn emit_f64_checked_wrapper(
    v: &VerifiedTheorem,
    target: &WrapperTarget,
    checks: ContractChecks,
) -> Result<String, EmitError> {
    if checks != ContractChecks::FailClosed {
        return Err(EmitError::RequiresFailClosed);
    }
    let t = v.theorem();
    let params = params_of_type(v, quote!(f64))?;
    let mut binds = Vec::new();
    let mut args = Vec::new();
    for n in t.variables() {
        let id = ident(&n)?;
        let exact = exact_ident(&n)?;
        let clause = Literal::string(&format!("input is not finite: {n}"));
        binds.push(quote! {
            let #exact = ::tpt_math_exact::BigRational::from_float(#id)
                .ok_or(ContractViolation { clause: #clause })?;
        });
        args.push(quote!(#id));
    }
    let name = format_ident!("checked_{}", ident(&t.name)?);
    let target_path: syn::Path =
        syn::parse_str(&target.path).map_err(|_| EmitError::InvalidTarget {
            text: target.path.clone(),
        })?;
    let ret = return_type_tokens(target)?;
    let pre = check_items_in(&t.contract.requires, checks, "requires", Arith::Rational)?;
    let post = check_items_in(&t.contract.ensures, checks, "ensures", Arith::Rational)?;

    let tokens = quote! {
        #[allow(unused_variables)]
        pub fn #name(#(#params),*) -> Result<#ret, ContractViolation> {
            #(#binds)*
            #(#pre)*
            let out: #ret = #target_path(#(#args),*);
            #(#post)*
            Ok(out)
        }
    };
    // Wrappers always return `Result<_, ContractViolation>`, so the type is always
    // emitted. `DebugAssert` still uses `debug_assert!`, so it never returns Err.
    finish(v, prelude(ContractChecks::FailClosed), tokens)
}

/// How clause arithmetic is evaluated in the generated code.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Arith {
    /// `i64` inputs, with the clauses computed in `i128`.
    I128,
    /// Exact rationals, for inputs converted from `f64`.
    Rational,
}

/// The return type tokens for a target, `()` when none is given.
fn return_type_tokens(target: &WrapperTarget) -> Result<TokenStream, EmitError> {
    match &target.return_type {
        Some(ty) => {
            let parsed: syn::Type =
                syn::parse_str(ty).map_err(|_| EmitError::InvalidTarget { text: ty.clone() })?;
            Ok(quote!(#parsed))
        }
        None => Ok(quote!(())),
    }
}

/// The name of the exact rational bound to variable `name` in an `f64` wrapper.
fn exact_ident(name: &str) -> Result<syn::Ident, EmitError> {
    ident(&format!("__exact_{name}"))
}

/// How each theorem variable is passed to the target.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ArgMode {
    /// The `i64` value, unchanged.
    I64,
    /// `tpt_math_exact::BigRational::from_integer(BigInt::from(x))`.
    ExactRational,
}

fn emit_wrapper(
    v: &VerifiedTheorem,
    target: &WrapperTarget,
    checks: ContractChecks,
    mode: ArgMode,
) -> Result<String, EmitError> {
    let t = v.theorem();
    let params = params_of(v)?;
    let args: Vec<TokenStream> = t
        .variables()
        .iter()
        .map(|n| {
            let id = ident(n)?;
            Ok(match mode {
                ArgMode::I64 => quote!(#id),
                ArgMode::ExactRational => quote! {
                    ::tpt_math_exact::BigRational::from_integer(
                        ::tpt_math_exact::BigInt::from(#id)
                    )
                },
            })
        })
        .collect::<Result<_, EmitError>>()?;
    let name = format_ident!("checked_{}", ident(&t.name)?);
    let target_path: syn::Path =
        syn::parse_str(&target.path).map_err(|_| EmitError::InvalidTarget {
            text: target.path.clone(),
        })?;
    let ret: TokenStream = match &target.return_type {
        Some(ty) => {
            let parsed: syn::Type =
                syn::parse_str(ty).map_err(|_| EmitError::InvalidTarget { text: ty.clone() })?;
            quote!(#parsed)
        }
        None => quote!(()),
    };
    let pre = check_items(&t.contract.requires, checks, "requires")?;
    let post = check_items(&t.contract.ensures, checks, "ensures")?;

    let tokens = quote! {
        pub fn #name(#(#params),*) -> Result<#ret, ContractViolation> {
            #(#pre)*
            let out: #ret = #target_path(#(#args),*);
            #(#post)*
            Ok(out)
        }
    };
    // Wrappers always return `Result<_, ContractViolation>`, so the type is always
    // emitted. `DebugAssert` still uses `debug_assert!`, so it never returns Err.
    finish(v, prelude(ContractChecks::FailClosed), tokens)
}

/// The `ContractViolation` type, emitted into the file when checks fail closed.
fn prelude(checks: ContractChecks) -> TokenStream {
    match checks {
        ContractChecks::DebugAssert => TokenStream::new(),
        ContractChecks::FailClosed => quote! {
            /// A contract clause did not hold. `clause` is the clause text.
            #[derive(Debug, Clone, Copy, PartialEq, Eq)]
            pub struct ContractViolation {
                pub clause: &'static str,
            }

            impl std::fmt::Display for ContractViolation {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    write!(f, "contract violated: {}", self.clause)
                }
            }

            impl std::error::Error for ContractViolation {}
        },
    }
}

fn finish(
    v: &VerifiedTheorem,
    prelude: TokenStream,
    body: TokenStream,
) -> Result<String, EmitError> {
    let header = format!(
        "// Generated by tpt-mathlib-ffi from verified theorem `{}`. Do not edit by hand.\n\n",
        v.theorem().name
    );
    let file: syn::File =
        syn::parse2(quote! { #prelude #body }).map_err(|e| EmitError::Unparseable {
            message: e.to_string(),
        })?;
    Ok(format!("{header}{}", prettyplease::unparse(&file)))
}

/// Parameters `name: i64` for every variable, in sorted order.
fn params_of(v: &VerifiedTheorem) -> Result<Vec<TokenStream>, EmitError> {
    params_of_type(v, quote!(i64))
}

/// Parameters `name: ty` for every variable, in sorted order.
fn params_of_type(v: &VerifiedTheorem, ty: TokenStream) -> Result<Vec<TokenStream>, EmitError> {
    v.theorem()
        .variables()
        .iter()
        .map(|n| {
            let id = ident(n)?;
            Ok(quote!(#id: #ty))
        })
        .collect()
}

fn ident(name: &str) -> Result<syn::Ident, EmitError> {
    syn::parse_str::<syn::Ident>(name).map_err(|_| EmitError::InvalidIdentifier {
        name: name.to_string(),
    })
}

fn check_items(
    props: &[Prop],
    checks: ContractChecks,
    kind: &str,
) -> Result<Vec<TokenStream>, EmitError> {
    check_items_in(props, checks, kind, Arith::I128)
}

fn check_items_in(
    props: &[Prop],
    checks: ContractChecks,
    kind: &str,
    arith: Arith,
) -> Result<Vec<TokenStream>, EmitError> {
    props
        .iter()
        .map(|p| {
            let cond = prop_tokens_in(p, arith)?;
            let text = format!("{kind}: {p}");
            let lit = Literal::string(&text);
            Ok(match checks {
                ContractChecks::DebugAssert => quote! {
                    debug_assert!(#cond, #lit);
                },
                ContractChecks::FailClosed => quote! {
                    if !(#cond) {
                        return Err(ContractViolation { clause: #lit });
                    }
                },
            })
        })
        .collect()
}

/// Expression tokens evaluated in `i128`, so no `i64` overflow is possible.
fn expr_tokens(e: &Expr) -> Result<TokenStream, EmitError> {
    Ok(match e {
        Expr::Var { name } => {
            let id = ident(name)?;
            quote!((#id as i128))
        }
        Expr::Int { value } => {
            let lit = Literal::i128_suffixed(i128::from(*value));
            quote!((#lit))
        }
        Expr::Add { lhs, rhs } => {
            let (l, r) = (expr_tokens(lhs)?, expr_tokens(rhs)?);
            quote!((#l + #r))
        }
        Expr::Sub { lhs, rhs } => {
            let (l, r) = (expr_tokens(lhs)?, expr_tokens(rhs)?);
            quote!((#l - #r))
        }
        Expr::Neg { arg } => {
            let a = expr_tokens(arg)?;
            quote!((-#a))
        }
        Expr::Scale { factor, arg } => {
            let lit = Literal::i128_suffixed(i128::from(*factor));
            let a = expr_tokens(arg)?;
            quote!((#lit * #a))
        }
    })
}

/// A clause over `Arith` values.
fn prop_tokens_in(p: &Prop, arith: Arith) -> Result<TokenStream, EmitError> {
    let (l, r) = match arith {
        Arith::I128 => (expr_tokens(&p.lhs)?, expr_tokens(&p.rhs)?),
        Arith::Rational => (rational_tokens(&p.lhs)?, rational_tokens(&p.rhs)?),
    };
    Ok(match p.rel {
        Rel::Le => quote!(#l <= #r),
        Rel::Lt => quote!(#l < #r),
        Rel::Eq => quote!(#l == #r),
    })
}

/// Expression tokens over exact rationals. Each variable is the rational bound
/// by `finish_f64_bindings`, cloned so the expression owns its value.
fn rational_tokens(e: &Expr) -> Result<TokenStream, EmitError> {
    Ok(match e {
        Expr::Var { name } => {
            let q = exact_ident(name)?;
            quote!(#q.clone())
        }
        Expr::Int { value } => {
            let lit = Literal::i64_suffixed(*value);
            quote! {
                ::tpt_math_exact::BigRational::from_integer(
                    ::tpt_math_exact::BigInt::from(#lit)
                )
            }
        }
        Expr::Add { lhs, rhs } => {
            let (l, r) = (rational_tokens(lhs)?, rational_tokens(rhs)?);
            quote!((#l + #r))
        }
        Expr::Sub { lhs, rhs } => {
            let (l, r) = (rational_tokens(lhs)?, rational_tokens(rhs)?);
            quote!((#l - #r))
        }
        Expr::Neg { arg } => {
            let a = rational_tokens(arg)?;
            quote!((-#a))
        }
        Expr::Scale { factor, arg } => {
            let lit = Literal::i64_suffixed(*factor);
            let a = rational_tokens(arg)?;
            quote! {
                (::tpt_math_exact::BigRational::from_integer(
                    ::tpt_math_exact::BigInt::from(#lit)
                ) * #a)
            }
        }
    })
}
