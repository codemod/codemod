use similar::{ChangeTag, TextDiff};
use std::path::Path;

/// Configuration for diff generation
#[derive(Clone, Debug)]
pub struct DiffConfig {
    /// Number of context lines to show around changes (default: 3)
    pub context_lines: usize,
    /// Whether to output colored diff (respects NO_COLOR env)
    pub color: bool,
    /// Maximum lines per file diff (0 = unlimited, default: 500)
    pub max_lines_per_file: usize,
}

impl Default for DiffConfig {
    fn default() -> Self {
        Self {
            context_lines: 3,
            color: std::env::var("NO_COLOR").is_err(),
            max_lines_per_file: 500,
        }
    }
}

impl DiffConfig {
    /// Create a DiffConfig with explicit color control.
    ///
    /// Color is disabled if `no_color` is true OR if the `NO_COLOR` env var is set.
    pub fn with_color_control(no_color: bool) -> Self {
        Self {
            color: !no_color && std::env::var("NO_COLOR").is_err(),
            ..Self::default()
        }
    }
}

/// Result of generating a diff for a file
#[derive(Clone, Debug)]
pub struct FileDiff {
    /// Path to the file
    pub path: String,
    /// The unified diff text
    pub diff_text: String,
    /// Number of lines added
    pub additions: usize,
    /// Number of lines deleted
    pub deletions: usize,
    /// Step identifier that produced the change
    pub step_id: Option<String>,
    /// Human-readable step name that produced the change
    pub step_name: Option<String>,
    /// Parent step identifier used for report grouping
    pub parent_step_id: Option<String>,
    /// Parent step name used for report grouping
    pub parent_step_name: Option<String>,
    /// Never share this diff's text: a revision of the file holds a private
    /// key (a hunk can show key lines without the BEGIN or END line that
    /// gives them away), or the file was renamed from or to a path that
    /// may hold secrets. Its path and counts are still shared.
    pub sensitive: bool,
}

/// Whether `text` holds a private key block (`-----BEGIN ... PRIVATE KEY-----`).
pub fn contains_private_key(text: &str) -> bool {
    text.match_indices("-----BEGIN").any(|(at, _)| {
        // The label: the rest of the line, at most a header's length.
        let rest = &text[at..];
        let end = rest
            .char_indices()
            .take_while(|(i, c)| *i < 80 && *c != '\n')
            .last()
            .map_or(0, |(i, c)| i + c.len_utf8());
        rest[..end].contains("PRIVATE KEY")
    })
}

/// Optional workflow metadata associated with a generated diff.
#[derive(Clone, Debug, Default)]
pub struct DiffMetadata {
    pub step_id: Option<String>,
    pub step_name: Option<String>,
    pub parent_step_id: Option<String>,
    pub parent_step_name: Option<String>,
}

impl FileDiff {
    /// Print the diff to stdout with standard formatting.
    ///
    /// Output format:
    /// ```text
    /// ============================================================
    /// File: /path/to/file.rs
    /// ============================================================
    /// --- [before] /path/to/file.rs
    /// +++ [after]  /path/to/file.rs
    /// @@ ... @@
    /// ...diff content...
    /// +N additions, -M deletions
    /// ```
    pub fn print(&self) {
        println!("\n{}", "=".repeat(60));
        println!("File: {}", self.path);
        println!("{}", "=".repeat(60));
        print!("{}", self.diff_text);
        println!(
            "+{} additions, -{} deletions",
            self.additions, self.deletions
        );
    }
}

/// Generate a unified diff between original and modified content
pub fn generate_unified_diff(
    file_path: &Path,
    original: &str,
    modified: &str,
    config: &DiffConfig,
    metadata: DiffMetadata,
) -> FileDiff {
    let diff = TextDiff::from_lines(original, modified);
    let path_str = file_path.display().to_string();

    let mut diff_text = String::new();
    let mut additions = 0;
    let mut deletions = 0;
    let mut line_count = 0;

    // Build unified diff header
    let header_a = format!("--- [before] {}", path_str);
    let header_b = format!("+++ [after]  {}", path_str);

    if config.color {
        diff_text.push_str(&format!("\x1b[1m{}\x1b[0m\n", header_a));
        diff_text.push_str(&format!("\x1b[1m{}\x1b[0m\n", header_b));
    } else {
        diff_text.push_str(&format!("{}\n", header_a));
        diff_text.push_str(&format!("{}\n", header_b));
    }

    // Generate unified diff with context
    for hunk in diff
        .unified_diff()
        .context_radius(config.context_lines)
        .iter_hunks()
    {
        // Add hunk header
        let hunk_header = hunk.header().to_string();
        if config.color {
            diff_text.push_str(&format!("\x1b[36m{}\x1b[0m\n", hunk_header));
        } else {
            diff_text.push_str(&hunk_header);
            diff_text.push('\n');
        }

        for change in hunk.iter_changes() {
            if config.max_lines_per_file > 0 && line_count >= config.max_lines_per_file {
                diff_text.push_str("\n... (diff truncated)\n");
                break;
            }

            let sign = match change.tag() {
                ChangeTag::Delete => {
                    deletions += 1;
                    "-"
                }
                ChangeTag::Insert => {
                    additions += 1;
                    "+"
                }
                ChangeTag::Equal => " ",
            };

            let line = change.to_string_lossy();
            let line_output = format!("{}{}", sign, line);

            if config.color {
                let colored_line = match change.tag() {
                    ChangeTag::Delete => format!("\x1b[31m{}\x1b[0m", line_output),
                    ChangeTag::Insert => format!("\x1b[32m{}\x1b[0m", line_output),
                    ChangeTag::Equal => line_output,
                };
                diff_text.push_str(&colored_line);
            } else {
                diff_text.push_str(&line_output);
            }

            // Add newline if the line doesn't end with one
            if !line.ends_with('\n') {
                diff_text.push('\n');
            }

            line_count += 1;
        }
    }

    FileDiff {
        path: path_str,
        diff_text,
        additions,
        deletions,
        step_id: metadata.step_id,
        step_name: metadata.step_name,
        parent_step_id: metadata.parent_step_id,
        parent_step_name: metadata.parent_step_name,
        sensitive: contains_private_key(original) || contains_private_key(modified),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn each_hunk_header_is_a_line_of_its_own() {
        let config = DiffConfig {
            color: false,
            ..Default::default()
        };
        let result = generate_unified_diff(
            &PathBuf::from("a.js"),
            "console.log(1);\n",
            "logger.info(1);\n",
            &config,
            DiffMetadata::default(),
        );
        assert_eq!(
            result.diff_text,
            "--- [before] a.js\n+++ [after]  a.js\n@@ -1 +1 @@\n-console.log(1);\n+logger.info(1);\n"
        );
    }

    #[test]
    fn test_generate_unified_diff_basic() {
        let original = "line1\nline2\nline3\n";
        let modified = "line1\nmodified\nline3\n";
        let path = PathBuf::from("test.txt");
        let config = DiffConfig {
            color: false,
            ..Default::default()
        };

        let result =
            generate_unified_diff(&path, original, modified, &config, DiffMetadata::default());

        assert_eq!(result.additions, 1);
        assert_eq!(result.deletions, 1);
        assert!(result.diff_text.contains("-line2"));
        assert!(result.diff_text.contains("+modified"));
    }

    #[test]
    fn test_generate_unified_diff_additions_only() {
        let original = "line1\nline2\n";
        let modified = "line1\nline2\nline3\n";
        let path = PathBuf::from("test.txt");
        let config = DiffConfig {
            color: false,
            ..Default::default()
        };

        let result =
            generate_unified_diff(&path, original, modified, &config, DiffMetadata::default());

        assert_eq!(result.additions, 1);
        assert_eq!(result.deletions, 0);
        assert!(result.diff_text.contains("+line3"));
    }

    #[test]
    fn test_generate_unified_diff_deletions_only() {
        let original = "line1\nline2\nline3\n";
        let modified = "line1\nline2\n";
        let path = PathBuf::from("test.txt");
        let config = DiffConfig {
            color: false,
            ..Default::default()
        };

        let result =
            generate_unified_diff(&path, original, modified, &config, DiffMetadata::default());

        assert_eq!(result.additions, 0);
        assert_eq!(result.deletions, 1);
        assert!(result.diff_text.contains("-line3"));
    }

    #[test]
    fn test_generate_unified_diff_no_changes() {
        let original = "line1\nline2\n";
        let modified = "line1\nline2\n";
        let path = PathBuf::from("test.txt");
        let config = DiffConfig {
            color: false,
            ..Default::default()
        };

        let result =
            generate_unified_diff(&path, original, modified, &config, DiffMetadata::default());

        assert_eq!(result.additions, 0);
        assert_eq!(result.deletions, 0);
    }

    #[test]
    fn test_generate_unified_diff_preserves_metadata() {
        let original = "line1\n";
        let modified = "line2\n";
        let path = PathBuf::from("test.txt");
        let config = DiffConfig {
            color: false,
            ..Default::default()
        };

        let result = generate_unified_diff(
            &path,
            original,
            modified,
            &config,
            DiffMetadata {
                step_id: Some("step-1".to_string()),
                step_name: Some("Step 1".to_string()),
                parent_step_id: Some("parent-1".to_string()),
                parent_step_name: Some("Parent Step".to_string()),
            },
        );

        assert_eq!(result.step_id.as_deref(), Some("step-1"));
        assert_eq!(result.step_name.as_deref(), Some("Step 1"));
        assert_eq!(result.parent_step_id.as_deref(), Some("parent-1"));
        assert_eq!(result.parent_step_name.as_deref(), Some("Parent Step"));
    }

    #[test]
    fn test_generate_unified_diff_with_color() {
        let original = "line1\n";
        let modified = "line2\n";
        let path = PathBuf::from("test.txt");
        let config = DiffConfig {
            color: true,
            ..Default::default()
        };

        let result =
            generate_unified_diff(&path, original, modified, &config, DiffMetadata::default());

        // Check that ANSI color codes are present
        assert!(result.diff_text.contains("\x1b[31m")); // Red for deletions
        assert!(result.diff_text.contains("\x1b[32m")); // Green for additions
    }

    #[test]
    fn test_generate_unified_diff_truncation() {
        let original = (0..1000)
            .map(|i| format!("line{}\n", i))
            .collect::<String>();
        let modified = (0..1000)
            .map(|i| format!("modified{}\n", i))
            .collect::<String>();
        let path = PathBuf::from("test.txt");
        let config = DiffConfig {
            color: false,
            max_lines_per_file: 10,
            ..Default::default()
        };

        let result = generate_unified_diff(
            &path,
            &original,
            &modified,
            &config,
            DiffMetadata::default(),
        );

        assert!(result.diff_text.contains("(diff truncated)"));
    }
}
