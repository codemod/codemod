//! What a run says about the parameters its workflow declares and the
//! command left out: their names, what they are for, and how to pass them.
//! People read it; so do coding agents, which cannot see the setup screen.

use std::collections::HashMap;
use std::path::Path;

use codemod_workflow::params::DeclaredParam;
use console::style;
use serde_json::Value;

/// The declared parameters a run was not given.
pub(crate) struct ParamHints {
    unset: Vec<DeclaredParam>,
    /// The command that was run, with a parameter added.
    example: String,
}

impl ParamHints {
    /// `None` when every declared parameter was given, or none is declared.
    /// `package` is the one being run, for a run started from a prompt.
    pub(crate) fn new(
        workflow: &Path,
        given: &HashMap<String, Value>,
        package: Option<&str>,
    ) -> Option<Self> {
        Self::from_declared(
            codemod_workflow::params::workflow_params(workflow),
            given,
            &crate::approval_refusal::this_launcher(),
            &crate::approval_refusal::this_args(package),
        )
    }

    fn from_declared(
        declared: Vec<DeclaredParam>,
        given: &HashMap<String, Value>,
        launcher: &str,
        args: &[String],
    ) -> Option<Self> {
        let secrets: Vec<String> = declared
            .iter()
            .filter(|param| param.secret)
            .map(|param| param.name.clone())
            .collect();
        let mut unset: Vec<DeclaredParam> = declared
            .into_iter()
            .filter(|param| !given.contains_key(&param.name))
            .collect();
        // The ones the workflow needs come first.
        unset.sort_by_key(|param| !needed(param));
        let shown = unset.iter().filter(|param| needed(param)).count().max(1);
        let params: Vec<String> = unset
            .iter()
            .take(shown)
            .map(|param| format!("{}=<value>", param.name))
            .collect();
        if params.is_empty() {
            return None;
        }
        Some(Self {
            example: crate::approval_refusal::with_params_command(
                launcher, args, &params, &secrets,
            ),
            unset,
        })
    }

    /// `args` with a `--param <name>=<value>` for each parameter the workflow
    /// needs and was not given, so that one command fixes everything.
    pub(crate) fn add_needed(&self, args: &mut Vec<String>) {
        let at = args
            .iter()
            .position(|arg| arg == "--")
            .unwrap_or(args.len());
        let added = self
            .unset
            .iter()
            .filter(|param| needed(param))
            .flat_map(|param| ["--param".to_string(), format!("{}=<value>", param.name)]);
        args.splice(at..at, added);
    }

    /// Before the run: every parameter that was not given.
    pub(crate) fn before_run(&self) -> String {
        let heading = if self.unset.iter().any(needed) {
            format!(
                "{} This codemod needs parameters that were not given:",
                style("!").yellow().bold()
            )
        } else {
            "This codemod has optional parameters that were not given:".to_string()
        };
        self.render(&heading, self.unset.iter())
    }

    /// After a failed run: the parameters it needed, a likely reason.
    pub(crate) fn after_failure(&self) -> Option<String> {
        self.unset.iter().any(needed).then(|| {
            self.render(
                "The run may have failed because it needs parameters that were not given:",
                self.unset.iter().filter(|param| needed(param)),
            )
        })
    }

    fn render<'a>(&self, heading: &str, params: impl Iterator<Item = &'a DeclaredParam>) -> String {
        let lines: Vec<String> = params.map(describe).collect();
        format!(
            "{heading}\n\n{}\n\n  Pass them with --param, for example:\n\n    {}\n",
            lines.join("\n"),
            style(&self.example).bold()
        )
    }
}

/// Declared without `?` and without a default.
fn needed(param: &DeclaredParam) -> bool {
    !param.optional && param.default.is_none()
}

/// `  fix (boolean, default: false)  Apply the changes.`
fn describe(param: &DeclaredParam) -> String {
    // A type can span lines in the source.
    let mut facts = vec![param
        .type_text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")];
    if needed(param) {
        facts.push("required".into());
    }
    if let Some(default) = param.default.as_ref().filter(|_| !param.secret) {
        facts.push(format!("default: {default}"));
    }
    facts.retain(|fact| !fact.is_empty());
    let mut line = format!("  {} ({})", style(&param.name).bold(), facts.join(", "));
    if let Some(description) = &param.description {
        line.push_str("  ");
        line.push_str(&description.split_whitespace().collect::<Vec<_>>().join(" "));
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn hints(source: &str, given: &[(&str, Value)], args: &[&str]) -> Option<ParamHints> {
        console::set_colors_enabled(false);
        ParamHints::from_declared(
            codemod_workflow::params::declared_params(source),
            &given
                .iter()
                .map(|(name, value)| (name.to_string(), value.clone()))
                .collect(),
            "codemod",
            &args.iter().map(|arg| arg.to_string()).collect::<Vec<_>>(),
        )
    }

    const REQUIRED: &str = "interface Params {
  /** Apply the changes.
   * @default false */
  fix?: boolean;
  /** Which version to move to. */
  version: string;
}
export default async function main({ params }: WorkflowContext<Params>) {}";

    #[test]
    fn a_run_names_the_parameters_it_was_not_given_and_the_command() {
        let hints = hints(REQUIRED, &[], &["pkg", "--approve=shell"]).unwrap();
        assert_eq!(
            hints.before_run(),
            "! This codemod needs parameters that were not given:

  version (string, required)  Which version to move to.
  fix (boolean, default: false)  Apply the changes.

  Pass them with --param, for example:

    codemod pkg --approve=shell --param 'version=<value>'
"
        );
        let after = hints.after_failure().unwrap();
        assert!(
            after.contains("version (string") && !after.contains("fix ("),
            "{after}"
        );
    }

    #[test]
    fn a_refused_runs_command_also_has_the_parameters_it_needs() {
        let mut args: Vec<String> = ["run", "--", "pkg"].map(String::from).to_vec();
        hints(REQUIRED, &[], &[]).unwrap().add_needed(&mut args);
        assert_eq!(args, ["run", "--param", "version=<value>", "--", "pkg"]);
    }

    #[test]
    fn optional_parameters_are_offered_and_not_blamed_for_a_failure() {
        let hints = hints(REQUIRED, &[("version", json!("2"))], &["pkg"]).unwrap();
        assert!(hints
            .before_run()
            .starts_with("This codemod has optional parameters"));
        assert!(hints.after_failure().is_none());
    }

    #[test]
    fn nothing_is_said_when_nothing_was_left_out() {
        let given = [("version", json!("2")), ("fix", json!(true))];
        assert!(hints(REQUIRED, &given, &["pkg"]).is_none());
        assert!(hints("export default async function main() {}", &[], &["pkg"]).is_none());
    }

    #[test]
    fn a_secret_value_is_never_printed() {
        let source = "interface Params {
  /** @secret
   * @default hunter2 */
  token?: string;
  dir: string;
}
export default async function main({ params }: WorkflowContext<Params>) {}";
        let unset = hints(source, &[], &["pkg"]).unwrap().before_run();
        assert!(!unset.contains("hunter2"), "{unset}");
        let given = hints(
            source,
            &[("token", json!("abc123"))],
            &["pkg", "--param", "token=abc123"],
        )
        .unwrap()
        .before_run();
        assert!(!given.contains("abc123"), "{given}");
    }
}
