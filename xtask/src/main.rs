use std::{fs::File, io::Write, path::Path};

use butterflow_models::Workflow;
use clap::{Parser, Subcommand};
use serde_json::to_writer_pretty;

mod api_diff;
mod grammars;
mod tree_sitter_compress;

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate a JSON schema for the workflow object.
    Schema,
    /// Compress tree-sitter grammar node types to AI-friendly format.
    CompressTreeSitter,
    /// Write the grammar data codemod/ast-edit builds and checks code with.
    Grammars,
    /// Diff the public workflow types (crates/cli/npm/types) between a ref and now.
    ApiDiff {
        /// The ref to compare from.
        #[arg(long, default_value = "codemod-cli@2.0.0")]
        from: String,
        /// The ref to compare to (default: the working tree).
        #[arg(long)]
        to: Option<String>,
        /// Where the JSON list goes (and what --check reads).
        #[arg(long, default_value = "docs/upgrade/2.0-to-2.1-api-diff.json")]
        json: String,
        /// Where the Markdown summary goes.
        #[arg(long, default_value = "docs/upgrade/2.0-to-2.1-api-diff.md")]
        markdown: String,
        /// Fail when a breaking change is missing from the JSON list instead of writing it.
        #[arg(long)]
        check: bool,
    },
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    match args.command {
        Commands::Schema => {
            let schema = schemars::schema_for!(Workflow);
            let Ok(xtask_path) = std::env::var("CARGO_MANIFEST_DIR") else {
                panic!("Cannot find CARGO_MANIFEST_DIR");
            };
            let schema_out_dir = Path::new(&xtask_path).parent().unwrap().join("schemas");

            let json_schema_path = schema_out_dir.join("workflow.json");
            let Ok(mut json_file) = File::create(&json_schema_path) else {
                panic!("Cannot create file: {json_schema_path:?}");
            };
            to_writer_pretty(&mut json_file, &schema).unwrap();
            json_file.write_all(b"\n").unwrap();
        }
        Commands::Grammars => {
            let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
            let out = root.join("crates/codemod-sandbox/src/ast_edit/grammars");
            let types = root.join("crates/cli/npm/types/modules/ast-edit");
            if let Err(e) = grammars::generate(&out, &types) {
                eprintln!("Error writing the grammar data: {e:#}");
                std::process::exit(1);
            }
        }
        Commands::ApiDiff {
            from,
            to,
            json,
            markdown,
            check,
        } => {
            let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
            let options = api_diff::Options {
                from,
                to,
                json,
                markdown: Some(markdown),
                check,
            };
            if let Err(e) = api_diff::run(root, options) {
                eprintln!("{e:#}");
                std::process::exit(1);
            }
        }
        Commands::CompressTreeSitter => {
            if let Err(e) = tree_sitter_compress::compress_tree_sitter_grammar().await {
                eprintln!("Error compressing tree-sitter grammar: {e}");
                std::process::exit(1);
            }
        }
    }
}
