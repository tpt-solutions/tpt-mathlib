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
    finish(v, prelude(checks), tokens)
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
    v.theorem()
        .variables()
        .iter()
        .map(|n| {
            let id = ident(n)?;
            Ok(quote!(#id: i64))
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
    props
        .iter()
        .map(|p| {
            let cond = prop_tokens(p)?;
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

fn prop_tokens(p: &Prop) -> Result<TokenStream, EmitError> {
    let l = expr_tokens(&p.lhs)?;
    let r = expr_tokens(&p.rhs)?;
    Ok(match p.rel {
        Rel::Le => quote!(#l <= #r),
        Rel::Lt => quote!(#l < #r),
        Rel::Eq => quote!(#l == #r),
    })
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
