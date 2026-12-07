//! `toon-lab` — experimental format-lab benchmark CLI (F13).
//!
//! Runs the benchmark corpus through the `nexus-context` entry points under a
//! baseline (all toggles OFF), each wired single-pattern-ON, and all-ON, then
//! writes three artifacts to the current directory (or `--out DIR`):
//!
//! - `lab-report.json` — machine-readable report with absolute + % deltas.
//! - `lab-report.md` — human-readable Markdown table.
//! - `lab-metrics.prom` — Prometheus text exposition of every configuration.
//!
//! Toggles default to all-OFF; pass `--toggles A7,B1` to additionally measure a
//! specific subset, or set `NEXUS_LAB_TOGGLES`. This binary is offline and
//! deterministic; it needs no network, broker or Chrome.
//!
//! The counting global allocator and the `unsafe impl GlobalAlloc` it requires
//! live in the library's [`nexus_context::lab::alloc`] module (which carries
//! `#![forbid(unsafe_code)]` at the crate root and a single audited `unsafe`
//! block); this binary itself contains no `unsafe`.

use std::alloc::{GlobalAlloc, Layout, System};
use std::path::PathBuf;
use std::process::ExitCode;

use nexus_context::lab::{build_report, default_corpus, LabRegistry, PatternId, ToggleConfig};

/// A global allocator that forwards to the system allocator and records every
/// allocation through the library's safe [`CountingAllocator`] counters.
struct LabAllocator {
    inner: System,
    counters: nexus_context::lab::CountingAllocator,
}

// SAFETY: allocation is forwarded unchanged to `System`, which is a valid global
// allocator; the only added work is relaxed-atomic counter updates. The layout
// and pointer contracts are identical to `System`'s.
unsafe impl GlobalAlloc for LabAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { self.inner.alloc(layout) };
        if !ptr.is_null() {
            self.counters.on_alloc(layout.size());
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { self.inner.dealloc(ptr, layout) };
        self.counters.on_dealloc(layout.size());
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new_ptr = unsafe { self.inner.realloc(ptr, layout, new_size) };
        if !new_ptr.is_null() {
            self.counters.on_realloc(layout.size(), new_size);
        }
        new_ptr
    }
}

/// The process global allocator, so the harness can report allocation bytes.
#[global_allocator]
static GLOBAL: LabAllocator = LabAllocator {
    inner: System,
    counters: nexus_context::lab::CountingAllocator::new(),
};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut out_dir = PathBuf::from(".");
    let mut extra: Option<ToggleConfig> = None;
    let mut files: Vec<PathBuf> = Vec::new();

    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--out" => {
                if let Some(value) = args.get(index + 1) {
                    out_dir = PathBuf::from(value);
                    index += 1;
                }
            }
            "--file" => {
                if let Some(value) = args.get(index + 1) {
                    files.push(PathBuf::from(value));
                    index += 1;
                }
            }
            "--toggles" => {
                if let Some(value) = args.get(index + 1) {
                    extra = Some(ToggleConfig::parse(value));
                    index += 1;
                }
            }
            "--help" | "-h" => {
                print_help();
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("toon-lab: unknown argument '{other}'");
                print_help();
                return ExitCode::FAILURE;
            }
        }
        index += 1;
    }

    match execute(&out_dir, extra, &files) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("toon-lab: {error}");
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    println!(
        "toon-lab — experimental format-lab benchmark harness (F13)\n\
         \n\
         USAGE:\n    toon-lab [--out DIR] [--toggles A7,B1,...]\n\
         \n\
         Writes lab-report.json, lab-report.md and lab-metrics.prom to DIR (default .).\n\
         Toggles default to all-OFF; NEXUS_LAB_TOGGLES is also honored."
    );
}

fn execute(
    out_dir: &std::path::Path,
    extra: Option<ToggleConfig>,
    files: &[PathBuf],
) -> Result<(), String> {
    // Install the allocation probe so the runner can read net live bytes.
    nexus_context::lab::runner::set_alloc_probe(|| GLOBAL.counters.live_bytes());

    let corpus = if files.is_empty() {
        default_corpus()
    } else {
        nexus_context::lab::corpus::load_corpus_files(files)?
    };

    // Core report: baseline + each wired single pattern + all-on.
    let report = build_report(&corpus);

    // Prometheus registry: record the core rows.
    let lab = LabRegistry::new().map_err(|error| error.to_string())?;
    for row in &report.rows {
        lab.record(&row.label, &row.metrics);
    }

    // Optionally measure an explicit extra subset and record it too.
    if let Some(config) = extra {
        let metrics = nexus_context::lab::run(&corpus, config);
        let label = describe(&config);
        lab.record(&label, &metrics);
    }

    let prom = lab.encode().map_err(|error| error.to_string())?;

    std::fs::create_dir_all(out_dir)
        .map_err(|error| format!("cannot create {}: {error}", out_dir.display()))?;
    std::fs::write(out_dir.join("lab-report.json"), &report.json)
        .map_err(|error| format!("cannot write lab-report.json: {error}"))?;
    std::fs::write(out_dir.join("lab-report.md"), &report.markdown)
        .map_err(|error| format!("cannot write lab-report.md: {error}"))?;
    std::fs::write(out_dir.join("lab-metrics.prom"), &prom)
        .map_err(|error| format!("cannot write lab-metrics.prom: {error}"))?;

    println!("toon-lab: wrote report to {}", out_dir.display());
    Ok(())
}

fn describe(config: &ToggleConfig) -> String {
    let on: Vec<&str> = PatternId::ALL
        .into_iter()
        .filter(|id| config.is_on(*id))
        .map(PatternId::code)
        .collect();
    if on.is_empty() {
        "extra:none".to_owned()
    } else {
        format!("extra:{}", on.join("+"))
    }
}
