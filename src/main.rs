use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use colored::*;
use regex::Regex;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Bitscan — static analysis & resource-awareness checker for Soroban contracts.
///
/// Focus areas:
/// - Common authorization mistakes
/// - Missing require_auth
/// - Unbounded loops / storage growth risks
/// - Agent-policy patterns (caps, allowlists, pause)
/// - Basic resource & complexity heuristics
#[derive(Parser)]
#[command(name = "bitscan")]
#[command(about = "Soroban contract static analyzer focused on safety and agent policies", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scan a contract source directory or single .rs file
    Scan {
        /// Path to contract source (file or directory)
        path: PathBuf,
        /// Output as JSON
        #[arg(long)]
        json: bool,
        /// Minimum severity to report (info, warning, high)
        #[arg(long, default_value = "info")]
        min_severity: String,
    },
    /// Print version
    Version,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Severity {
    Info,
    Warning,
    High,
}

#[derive(Debug, Clone, Serialize)]
struct Finding {
    severity: Severity,
    rule: String,
    message: String,
    file: String,
    line: Option<usize>,
    suggestion: Option<String>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Version => {
            println!("bitscan {}", env!("CARGO_PKG_VERSION"));
        }
        Commands::Scan {
            path,
            json,
            min_severity,
        } => {
            let findings = scan_path(&path)?;
            let min = parse_severity(&min_severity);
            let filtered: Vec<_> = findings
                .into_iter()
                .filter(|f| severity_rank(&f.severity) >= severity_rank(&min))
                .collect();

            if json {
                println!("{}", serde_json::to_string_pretty(&filtered)?);
            } else {
                print_human(&filtered);
            }
        }
    }

    Ok(())
}

fn parse_severity(s: &str) -> Severity {
    match s.to_lowercase().as_str() {
        "high" => Severity::High,
        "warning" | "warn" => Severity::Warning,
        _ => Severity::Info,
    }
}

fn severity_rank(s: &Severity) -> u8 {
    match s {
        Severity::Info => 0,
        Severity::Warning => 1,
        Severity::High => 2,
    }
}

fn scan_path(path: &Path) -> Result<Vec<Finding>> {
    let mut findings = Vec::new();

    if path.is_file() {
        if path.extension().map(|e| e == "rs").unwrap_or(false) {
            findings.extend(scan_file(path)?);
        }
    } else {
        for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
            let p = entry.path();
            if p.is_file() && p.extension().map(|e| e == "rs").unwrap_or(false) {
                findings.extend(scan_file(p)?);
            }
        }
    }

    Ok(findings)
}

fn scan_file(path: &Path) -> Result<Vec<Finding>> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("failed to read {}", path.display()))?;
    let file_name = path.display().to_string();
    let mut findings = Vec::new();

    let lines: Vec<&str> = content.lines().collect();

    // Rule: public functions that take Address but never call require_auth
    let re_pub_fn = Regex::new(r"pub\s+fn\s+(\w+)\s*\([^)]*Address").unwrap();
    let re_require_auth = Regex::new(r"\.require_auth\s*\(").unwrap();

    for (idx, line) in lines.iter().enumerate() {
        if let Some(caps) = re_pub_fn.captures(line) {
            let fn_name = caps.get(1).map(|m| m.as_str()).unwrap_or("unknown");
            // Look ahead a reasonable window for require_auth
            let window = lines
                .iter()
                .skip(idx)
                .take(40)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n");
            if !re_require_auth.is_match(&window) {
                findings.push(Finding {
                    severity: Severity::High,
                    rule: "missing-require-auth".into(),
                    message: format!(
                        "Public function `{}` accepts Address but no require_auth() found in body window",
                        fn_name
                    ),
                    file: file_name.clone(),
                    line: Some(idx + 1),
                    suggestion: Some(
                        "Call address.require_auth() early in the function for every Address that should authorize the action.".into(),
                    ),
                });
            }
        }
    }

    // Rule: storage().persistent() or temporary() without obvious bounds / TTL thinking
    let re_persistent = Regex::new(r"storage\(\)\.persistent\(\)").unwrap();
    for (idx, line) in lines.iter().enumerate() {
        if re_persistent.is_match(line) {
            findings.push(Finding {
                severity: Severity::Info,
                rule: "persistent-storage".into(),
                message: "Persistent storage write detected. Ensure keys are bounded and TTL is managed.".into(),
                file: file_name.clone(),
                line: Some(idx + 1),
                suggestion: Some(
                    "Prefer instance storage for global config; use persistent only when data must survive and is keyed by user/id.".into(),
                ),
            });
        }
    }

    // Rule: presence of agent-policy patterns (positive signal)
    let has_pause = content.contains("Paused") || content.contains("set_paused") || content.contains("is_paused");
    let has_cap = content.contains("per_tx")
        || content.contains("daily_cap")
        || content.contains("PerTxCap")
        || content.contains("DailyCap");
    let has_allowlist = content.contains("AllowedTargets") || content.contains("allowlist");

    if has_pause || has_cap || has_allowlist {
        findings.push(Finding {
            severity: Severity::Info,
            rule: "agent-policy-patterns".into(),
            message: format!(
                "Detected agent-policy patterns (pause={}, caps={}, allowlist={}). Good.",
                has_pause, has_cap, has_allowlist
            ),
            file: file_name.clone(),
            line: None,
            suggestion: None,
        });
    } else if content.contains("token::Client") || content.contains(".transfer(") {
        findings.push(Finding {
            severity: Severity::Warning,
            rule: "no-agent-policy".into(),
            message: "Contract moves tokens but no obvious spend caps / pause / allowlist patterns found.".into(),
            file: file_name.clone(),
            line: None,
            suggestion: Some(
                "If this contract can be driven by an autonomous agent, consider adding per-tx and daily caps plus a guardian pause.".into(),
            ),
        });
    }

    // Rule: panic! / unwrap in contract code (rough heuristic)
    let re_unwrap = Regex::new(r"\.unwrap\(\)|\.expect\(").unwrap();
    for (idx, line) in lines.iter().enumerate() {
        if re_unwrap.is_match(line) && !line.trim_start().starts_with("//") {
            findings.push(Finding {
                severity: Severity::Warning,
                rule: "unwrap-or-expect".into(),
                message: "unwrap/expect found. Prefer Result + contracterror for recoverable failures.".into(),
                file: file_name.clone(),
                line: Some(idx + 1),
                suggestion: Some("Use panic_with_error! with a typed Error enum for expected failure paths.".into()),
            });
        }
    }

    // Rule: unbounded loop heuristic
    let re_loop = Regex::new(r"\bfor\b.+\bin\b").unwrap();
    for (idx, line) in lines.iter().enumerate() {
        if re_loop.is_match(line) {
            findings.push(Finding {
                severity: Severity::Info,
                rule: "loop-detected".into(),
                message: "Loop detected. Ensure iteration is bounded by a constant or user-controlled but capped size.".into(),
                file: file_name.clone(),
                line: Some(idx + 1),
                suggestion: Some(
                    "Soroban has strict instruction and memory limits. Unbounded or large loops will fail at runtime.".into(),
                ),
            });
        }
    }

    Ok(findings)
}

fn print_human(findings: &[Finding]) {
    if findings.is_empty() {
        println!("{}", "No findings.".green());
        return;
    }

    let mut high = 0;
    let mut warn = 0;
    let mut info = 0;

    for f in findings {
        let (tag, color_fn): (&str, fn(&str) -> ColoredString) = match f.severity {
            Severity::High => {
                high += 1;
                ("HIGH", |s| s.red().bold())
            }
            Severity::Warning => {
                warn += 1;
                ("WARN", |s| s.yellow().bold())
            }
            Severity::Info => {
                info += 1;
                ("INFO", |s| s.blue())
            }
        };

        println!(
            "{} [{}] {}",
            color_fn(tag),
            f.rule,
            f.message
        );
        if let Some(line) = f.line {
            println!("    --> {}:{}", f.file, line);
        } else {
            println!("    --> {}", f.file);
        }
        if let Some(sug) = &f.suggestion {
            println!("    suggestion: {}", sug.dimmed());
        }
        println!();
    }

    println!(
        "Summary: {} high, {} warning, {} info",
        high.to_string().red(),
        warn.to_string().yellow(),
        info.to_string().blue()
    );
}
