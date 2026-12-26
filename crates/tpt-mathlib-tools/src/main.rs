//! `tpt-mathlib` command-line interface.
//!
//! ```text
//! tpt-mathlib search    <export.json> <query words...> [--limit N]
//! tpt-mathlib formalize <file.tex|file.py> [--kind latex|docstring] [-o export.json]
//! tpt-mathlib check   <export.json> [--threads N] [--sequential]
//! tpt-mathlib graph   <export.json> (--dot | --json | --order | --cycles | --deps NAME | --dependents NAME)
//! tpt-mathlib codegen <export.json> <theorem> [--fail-closed] [--wrapper PATH [--returns TYPE]]
//! ```
//!
//! Exit status: 0 on success, 1 when a check or command fails, 2 for usage errors.

use std::process::ExitCode;
use tpt_mathlib_agent::static_agent::to_export;
use tpt_mathlib_agent::{parse_docstring, parse_latex};
use tpt_mathlib_core::{parse_export, to_json_pretty, Export};
use tpt_mathlib_ffi::{emit_checked_wrapper, emit_stub, ContractChecks, WrapperTarget};
use tpt_mathlib_smt::verify_theorem;
use tpt_mathlib_tools::{check_all, check_all_sequential, CheckReport, DepGraph, TheoremIndex};

const USAGE: &str = "usage:
  tpt-mathlib search    <export.json> <query words...> [--limit N]
  tpt-mathlib formalize <file.tex|file.py> [--kind latex|docstring] [-o export.json]
  tpt-mathlib check   <export.json> [--threads N] [--sequential] [--format text|json]
  tpt-mathlib graph   <export.json> (--dot | --json | --order | --cycles | --deps NAME | --dependents NAME)
  tpt-mathlib codegen <export.json> <theorem> [--fail-closed] [--wrapper PATH[:RET] | --wrapper PATH --returns TYPE]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(Problem::Usage(msg)) => {
            eprintln!("error: {msg}\n\n{USAGE}");
            ExitCode::from(2)
        }
        Err(Problem::Failed(msg)) => {
            eprintln!("error: {msg}");
            ExitCode::from(1)
        }
    }
}

#[derive(Debug)]
enum Problem {
    Usage(String),
    Failed(String),
}

type Res = Result<ExitCode, Problem>;

fn run(args: &[String]) -> Res {
    let (cmd, rest) = args
        .split_first()
        .ok_or_else(|| Problem::Usage("no command given".into()))?;
    match cmd.as_str() {
        "search" => cmd_search(rest),
        "formalize" => cmd_formalize(rest),
        "check" => cmd_check(rest),
        "graph" => cmd_graph(rest),
        "codegen" => cmd_codegen(rest),
        "help" | "--help" | "-h" => {
            println!("{USAGE}");
            Ok(ExitCode::SUCCESS)
        }
        other => Err(Problem::Usage(format!("unknown command {other:?}"))),
    }
}

fn load(path: Option<&String>) -> Result<Export, Problem> {
    let path = path.ok_or_else(|| Problem::Usage("missing <export.json>".into()))?;
    let src = std::fs::read_to_string(path)
        .map_err(|e| Problem::Failed(format!("cannot read {path}: {e}")))?;
    parse_export(&src).map_err(|e| Problem::Failed(format!("{path}: {e}")))
}

/// Pull `--flag VALUE` out of `args`, returning the value.
fn take_value(args: &mut Vec<String>, flag: &str) -> Result<Option<String>, Problem> {
    match args.iter().position(|a| a == flag) {
        None => Ok(None),
        Some(i) => {
            if i + 1 >= args.len() {
                return Err(Problem::Usage(format!("{flag} needs a value")));
            }
            let v = args.remove(i + 1);
            args.remove(i);
            Ok(Some(v))
        }
    }
}

fn take_switch(args: &mut Vec<String>, flag: &str) -> bool {
    match args.iter().position(|a| a == flag) {
        Some(i) => {
            args.remove(i);
            true
        }
        None => false,
    }
}

fn parse_usize(s: &str, flag: &str) -> Result<usize, Problem> {
    s.parse()
        .map_err(|_| Problem::Usage(format!("{flag} expects a number, got {s:?}")))
}

fn cmd_search(args: &[String]) -> Res {
    let mut args = args.to_vec();
    let limit = match take_value(&mut args, "--limit")? {
        Some(v) => parse_usize(&v, "--limit")?,
        None => 10,
    };
    let export = load(args.first())?;
    let query = args[1..].join(" ");
    if query.trim().is_empty() {
        return Err(Problem::Usage("search needs query words".into()));
    }
    let index = TheoremIndex::build(&export);
    let hits = index.search(&query, limit);
    if hits.is_empty() {
        println!("no matches");
    }
    for h in hits {
        println!("{:.3}  {}  {}", h.score, h.name, h.statement);
    }
    Ok(ExitCode::SUCCESS)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutputFormat {
    Text,
    Json,
}

/// Pull `--format text|json` out of `args`; text is the default.
fn output_format(args: &mut Vec<String>) -> Result<OutputFormat, Problem> {
    match take_value(args, "--format")?.as_deref() {
        None | Some("text") => Ok(OutputFormat::Text),
        Some("json") => Ok(OutputFormat::Json),
        Some(other) => Err(Problem::Usage(format!(
            "--format expects text or json, got {other:?}"
        ))),
    }
}

/// The machine-readable check report: one entry per theorem, plus totals.
fn check_report_json(reports: &[CheckReport]) -> serde_json::Value {
    let theorems: Vec<serde_json::Value> = reports
        .iter()
        .map(|r| match &r.result {
            Ok(certificates) => serde_json::json!({
                "name": r.name,
                "ok": true,
                "certificates": certificates,
                "error": null,
            }),
            Err(e) => serde_json::json!({
                "name": r.name,
                "ok": false,
                "certificates": 0,
                "error": e,
            }),
        })
        .collect();
    let failed = reports.iter().filter(|r| !r.is_ok()).count();
    serde_json::json!({
        "checked": reports.len(),
        "failed": failed,
        "theorems": theorems,
    })
}

/// Input syntax for `formalize`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SourceKind {
    Latex,
    Docstring,
}

/// Pick the source syntax from `--kind` or, failing that, the file extension
/// (`.tex` is LaTeX, anything else is docstring-style text).
fn source_kind(kind: Option<&str>, path: &str) -> Result<SourceKind, Problem> {
    match kind {
        Some("latex") => Ok(SourceKind::Latex),
        Some("docstring") => Ok(SourceKind::Docstring),
        Some(other) => Err(Problem::Usage(format!(
            "--kind expects latex or docstring, got {other:?}"
        ))),
        None if path.ends_with(".tex") => Ok(SourceKind::Latex),
        None => Ok(SourceKind::Docstring),
    }
}

/// Turn informal source text into a core-IR export. Each theorem is checked
/// for syntax only; nothing is proved here, that is `check`'s job.
fn formalize_source(kind: SourceKind, src: &str) -> Result<Export, Problem> {
    let theorems = match kind {
        SourceKind::Latex => parse_latex(src).map_err(|e| Problem::Failed(e.to_string()))?,
        SourceKind::Docstring => {
            vec![parse_docstring(src).map_err(|e| Problem::Failed(e.to_string()))?]
        }
    };
    Ok(to_export(theorems))
}

fn cmd_formalize(args: &[String]) -> Res {
    let mut args = args.to_vec();
    let kind = take_value(&mut args, "--kind")?;
    let out = take_value(&mut args, "-o")?;
    let path = args
        .first()
        .ok_or_else(|| Problem::Usage("formalize needs an input file".into()))?;
    let kind = source_kind(kind.as_deref(), path)?;
    let src = std::fs::read_to_string(path)
        .map_err(|e| Problem::Failed(format!("cannot read {path}: {e}")))?;
    let export = formalize_source(kind, &src)?;
    let json = to_json_pretty(&export).map_err(|e| Problem::Failed(e.to_string()))?;
    match out {
        Some(dest) => {
            std::fs::write(&dest, format!("{json}\n"))
                .map_err(|e| Problem::Failed(format!("cannot write {dest}: {e}")))?;
            println!("wrote {} theorem(s) to {dest}", export.theorems.len());
        }
        None => println!("{json}"),
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_check(args: &[String]) -> Res {
    let mut args = args.to_vec();
    let threads = match take_value(&mut args, "--threads")? {
        Some(v) => parse_usize(&v, "--threads")?,
        None => 0,
    };
    let sequential = take_switch(&mut args, "--sequential");
    let format = output_format(&mut args)?;
    let export = load(args.first())?;

    let reports = if sequential {
        check_all_sequential(&export)
    } else {
        check_all(&export, threads).map_err(Problem::Failed)?
    };
    let failures = reports.iter().filter(|r| !r.is_ok()).count();
    match format {
        OutputFormat::Text => {
            for r in &reports {
                match &r.result {
                    Ok(n) => println!("ok    {} ({n} certificate(s))", r.name),
                    Err(e) => println!("FAIL  {}: {e}", r.name),
                }
            }
            println!("{} checked, {failures} failed", reports.len());
        }
        OutputFormat::Json => {
            println!("{}", check_report_json(&reports));
        }
    }
    Ok(if failures == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn cmd_graph(args: &[String]) -> Res {
    let mut args = args.to_vec();
    let deps = take_value(&mut args, "--deps")?;
    let dependents = take_value(&mut args, "--dependents")?;
    let dot = take_switch(&mut args, "--dot");
    let json = take_switch(&mut args, "--json");
    let order = take_switch(&mut args, "--order");
    let cycles = take_switch(&mut args, "--cycles");
    let export = load(args.first())?;
    let graph = DepGraph::build(&export).map_err(|e| Problem::Failed(e.to_string()))?;

    if dot {
        print!("{}", graph.to_dot());
    } else if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&graph.to_json())
                .map_err(|e| Problem::Failed(e.to_string()))?
        );
    } else if order {
        let order = graph
            .build_order()
            .map_err(|e| Problem::Failed(e.to_string()))?;
        for name in order {
            println!("{name}");
        }
    } else if cycles {
        let found = graph.cycles();
        if found.is_empty() {
            println!("no cycles");
        }
        for c in &found {
            println!("cycle: {}", c.join(" -> "));
        }
        return Ok(if found.is_empty() {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(1)
        });
    } else if let Some(name) = deps {
        print_set(graph.dependencies_of(&name), &name)?;
    } else if let Some(name) = dependents {
        print_set(graph.dependents_of(&name), &name)?;
    } else {
        return Err(Problem::Usage(
            "graph needs one of --dot, --json, --order, --cycles, --deps, --dependents".into(),
        ));
    }
    Ok(ExitCode::SUCCESS)
}

fn print_set(set: Option<std::collections::BTreeSet<String>>, name: &str) -> Result<(), Problem> {
    let set = set.ok_or_else(|| Problem::Failed(format!("no theorem named {name:?}")))?;
    for n in set {
        println!("{n}");
    }
    Ok(())
}

/// Split a `--wrapper` spec into the call path and an optional return type.
///
/// The return type is separated by a single `:` that is not part of a `::`
/// path separator, so `tpt_math::linalg::dot:f64` gives the path
/// `tpt_math::linalg::dot` and the return type `f64`.
fn split_wrapper(spec: &str) -> (String, Option<String>) {
    let bytes = spec.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        let part_of_path =
            (i > 0 && bytes[i - 1] == b':') || (i + 1 < bytes.len() && bytes[i + 1] == b':');
        if b == b':' && !part_of_path {
            return (spec[..i].to_string(), Some(spec[i + 1..].to_string()));
        }
    }
    (spec.to_string(), None)
}

fn cmd_codegen(args: &[String]) -> Res {
    let mut args = args.to_vec();
    let wrapper = take_value(&mut args, "--wrapper")?;
    let returns = take_value(&mut args, "--returns")?;
    let fail_closed = take_switch(&mut args, "--fail-closed");
    let export = load(args.first())?;
    let name = args
        .get(1)
        .ok_or_else(|| Problem::Usage("codegen needs a theorem name".into()))?;
    let theorem = export
        .theorem(name)
        .ok_or_else(|| Problem::Failed(format!("no theorem named {name:?}")))?;
    let verified = verify_theorem(theorem).map_err(|e| Problem::Failed(e.to_string()))?;

    let checks = if fail_closed {
        ContractChecks::FailClosed
    } else {
        ContractChecks::DebugAssert
    };
    if returns.is_some() && wrapper.is_none() {
        return Err(Problem::Usage("--returns needs --wrapper".into()));
    }
    let code = match wrapper {
        None => emit_stub(&verified, checks),
        Some(spec) => {
            let (path, inline_return) = split_wrapper(&spec);
            if inline_return.is_some() && returns.is_some() {
                return Err(Problem::Usage(
                    "give the return type either as PATH:RET or with --returns, not both".into(),
                ));
            }
            let return_type = returns.or(inline_return);
            emit_checked_wrapper(&verified, &WrapperTarget { path, return_type }, checks)
        }
    }
    .map_err(|e| Problem::Failed(e.to_string()))?;
    print!("{code}");
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_without_return_type() {
        assert_eq!(
            split_wrapper("tpt_math::linalg::dot"),
            ("tpt_math::linalg::dot".into(), None)
        );
    }

    #[test]
    fn colon_separates_return_type_from_module_path() {
        assert_eq!(
            split_wrapper("tpt_math::linalg::dot:f64"),
            ("tpt_math::linalg::dot".into(), Some("f64".into()))
        );
    }

    #[test]
    fn return_type_may_contain_path_separators() {
        assert_eq!(
            split_wrapper("tpt_math::dot:std::io::Result<f64>"),
            ("tpt_math::dot".into(), Some("std::io::Result<f64>".into()))
        );
    }

    #[test]
    fn bare_name_has_no_path_separators() {
        assert_eq!(split_wrapper("dot:f64"), ("dot".into(), Some("f64".into())));
    }

    #[test]
    fn source_kind_follows_extension_unless_overridden() {
        assert_eq!(source_kind(None, "a/b.tex").unwrap(), SourceKind::Latex);
        assert_eq!(source_kind(None, "a/b.py").unwrap(), SourceKind::Docstring);
        assert_eq!(
            source_kind(Some("latex"), "b.py").unwrap(),
            SourceKind::Latex
        );
        assert!(source_kind(Some("markdown"), "b.md").is_err());
    }

    #[test]
    fn formalize_reads_a_docstring_example() {
        let src = "\"\"\"\nname: my_bound\nrequires: x <= 10\nensures: x + 1 <= 11\n\"\"\"\n";
        let export = formalize_source(SourceKind::Docstring, src).unwrap();
        assert_eq!(export.theorems.len(), 1);
        assert_eq!(export.theorems[0].name, "my_bound");
    }

    #[test]
    fn check_json_reports_counts_and_errors() {
        let reports = vec![
            CheckReport {
                name: "ok_one".into(),
                result: Ok(2),
            },
            CheckReport {
                name: "bad_one".into(),
                result: Err("not entailed".into()),
            },
        ];
        let v = check_report_json(&reports);
        assert_eq!(v["checked"], 2);
        assert_eq!(v["failed"], 1);
        assert_eq!(v["theorems"][0]["ok"], true);
        assert_eq!(v["theorems"][0]["certificates"], 2);
        assert_eq!(v["theorems"][1]["error"], "not entailed");
    }
}
