//! `tpt-mathlib` command-line interface.
//!
//! ```text
//! tpt-mathlib search  <export.json> <query words...> [--limit N]
//! tpt-mathlib check   <export.json> [--threads N] [--sequential]
//! tpt-mathlib graph   <export.json> (--dot | --json | --order | --cycles | --deps NAME | --dependents NAME)
//! tpt-mathlib codegen <export.json> <theorem> [--fail-closed] [--wrapper PATH[:RET]]
//! ```
//!
//! Exit status: 0 on success, 1 when a check or command fails, 2 for usage errors.

use std::process::ExitCode;
use tpt_mathlib_core::{parse_export, Export};
use tpt_mathlib_ffi::{emit_checked_wrapper, emit_stub, ContractChecks, WrapperTarget};
use tpt_mathlib_smt::verify_theorem;
use tpt_mathlib_tools::{check_all, check_all_sequential, DepGraph, TheoremIndex};

const USAGE: &str = "usage:
  tpt-mathlib search  <export.json> <query words...> [--limit N]
  tpt-mathlib check   <export.json> [--threads N] [--sequential]
  tpt-mathlib graph   <export.json> (--dot | --json | --order | --cycles | --deps NAME | --dependents NAME)
  tpt-mathlib codegen <export.json> <theorem> [--fail-closed] [--wrapper PATH[:RET]]";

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

fn cmd_check(args: &[String]) -> Res {
    let mut args = args.to_vec();
    let threads = match take_value(&mut args, "--threads")? {
        Some(v) => parse_usize(&v, "--threads")?,
        None => 0,
    };
    let sequential = take_switch(&mut args, "--sequential");
    let export = load(args.first())?;

    let reports = if sequential {
        check_all_sequential(&export)
    } else {
        check_all(&export, threads).map_err(Problem::Failed)?
    };
    let mut failures = 0;
    for r in &reports {
        match &r.result {
            Ok(n) => println!("ok    {} ({n} certificate(s))", r.name),
            Err(e) => {
                failures += 1;
                println!("FAIL  {}: {e}", r.name);
            }
        }
    }
    println!("{} checked, {failures} failed", reports.len());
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

fn cmd_codegen(args: &[String]) -> Res {
    let mut args = args.to_vec();
    let wrapper = take_value(&mut args, "--wrapper")?;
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
    let code = match wrapper {
        None => emit_stub(&verified, checks),
        Some(spec) => {
            let (path, return_type) = match spec.split_once(':') {
                Some((p, r)) => (p.to_string(), Some(r.to_string())),
                None => (spec, None),
            };
            emit_checked_wrapper(&verified, &WrapperTarget { path, return_type }, checks)
        }
    }
    .map_err(|e| Problem::Failed(e.to_string()))?;
    print!("{code}");
    Ok(ExitCode::SUCCESS)
}
