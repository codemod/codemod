//! Time and serialize the first two direct callers queries against a real checkout.
use language_core::{ByteRange, CallGraphDirection, CallGraphOptions, SemanticProvider};
use language_rust::RaSemanticProvider;
use std::path::PathBuf;
use std::time::Instant;

struct Diagnostics;

impl log::Log for Diagnostics {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.target().starts_with("language_rust")
    }

    fn log(&self, record: &log::Record<'_>) {
        if self.enabled(record.metadata()) {
            eprintln!("{}", record.args());
        }
    }

    fn flush(&self) {}
}

fn main() {
    if std::env::var_os("CALLERS_PERF_DEBUG").is_some() {
        log::set_logger(&Diagnostics).unwrap();
        log::set_max_level(log::LevelFilter::Debug);
    }
    let mut args = std::env::args().skip(1);
    let root = PathBuf::from(args.next().expect("checkout path"))
        .canonicalize()
        .unwrap();
    let file = root.join(args.next().expect("relative file path"));
    let source = std::fs::read_to_string(&file).unwrap();
    let provider = RaSemanticProvider::workspace_scope(root);
    for name in args {
        let offset = source
            .find(&format!("fn {name}"))
            .expect("function declaration")
            + 3;
        let start = Instant::now();
        let answer = provider
            .get_call_graph(
                &file,
                ByteRange::new(offset as u32, (offset + name.len()) as u32),
                CallGraphOptions {
                    direction: CallGraphDirection::Callers,
                    ..Default::default()
                },
            )
            .unwrap();
        let elapsed = start.elapsed();
        println!("{}", serde_json::to_string(&answer).unwrap());
        eprintln!(
            "{} {:.3}s; {} result entries",
            name,
            elapsed.as_secs_f64(),
            answer
                .files
                .iter()
                .map(|file| file.entries.len())
                .sum::<usize>()
        );
    }
}
