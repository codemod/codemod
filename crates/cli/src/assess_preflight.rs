//! The decision model for a workflow that may call `ask` of `codemod/ai`, and
//! how the person running it is asked whether files may be sent to it.
//!
//! The build knows statically whether the workflow (or a local file it
//! imports) may call `ask` ([`codemod_workflow::uses_ask`]). Importing only
//! `agent` or the question builders of `codemod/ai` does not count: those
//! send no files. Nothing is asked or required before the run: each `ask()`
//! call that runs is checked where it would send files, the provider, host
//! and model it resolves to, before anything is sent
//! ([`codemod_workflow::assess::Consenting`]). `--allow-ai` allows every
//! destination; otherwise the person is asked once per destination, and
//! with nobody to ask the call fails, naming the destination and the flag.
//! The provider and model come from the call, the workflow's `codemod.yaml`,
//! the user config and the environment
//! ([`codemod_workflow::assess::config`]). A model chosen for this run
//! (`--model`, or the launcher's choice) takes the user config's place:
//! flag, then saved, then environment, then the default.

use std::path::Path;
use std::sync::{Arc, Mutex};

use anyhow::Result;
use codemod_workflow::assess::config::{Env, Layers};
use codemod_workflow::assess::{
    ConsentPrompts, Consenting, DecisionModel, HttpDecisionModels, ModelPreference, Settings,
};
use console::style;

use crate::workflow_exec::Renderer;

/// Asks in the terminal, with the run's progress output out of the way, one
/// question at a time with the run's other questions.
pub(crate) struct TerminalPrompts {
    pub renderer: Arc<Renderer>,
    pub lock: Arc<Mutex<()>>,
}

impl ConsentPrompts for TerminalPrompts {
    fn allow(&self, settings: &Settings) -> bool {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        self.renderer.suspend(|| {
            eprintln!();
            eprintln!(
                "  {} {}",
                style("⚠").yellow().bold(),
                style("AI assessment").yellow().bold(),
            );
            eprintln!(
                "  {}",
                style(format!(
                    "ask() from codemod/ai is about to send the contents of files, and of the files they import, to {}.",
                    codemod_workflow::assess::describe_destination(settings)
                ))
                .dim()
            );
            eprintln!(
                "  {}",
                style("This applies to this destination for the current run only; --allow-ai allows it without asking.")
                    .dim()
            );
            inquire::Confirm::new("Allow it?")
                .with_default(false)
                .prompt()
                .unwrap_or(false)
        })
    }

    fn key(&self, settings: &Settings) -> Option<String> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        self.renderer.suspend(|| {
            eprintln!();
            eprintln!(
                "  {}",
                style(format!(
                    "{} is not set. Paste a {} API key to use for this run; it is not saved.",
                    settings.provider.key_var(),
                    settings.provider.display_name()
                ))
                .dim()
            );
            inquire::Password::new(&format!("{} API key:", settings.provider.display_name()))
                .without_confirmation()
                .with_display_mode(inquire::PasswordDisplayMode::Masked)
                .prompt()
                .ok()
                .map(|key| key.trim().to_string())
                .filter(|key| !key.is_empty())
        })
    }
}

/// The decision model for a run of `workflow`: `None` when it does not
/// call `ask` of `codemod/ai`. `chosen` is the model picked for this run
/// (`--model`, or in the launcher). Fails only when the configuration
/// cannot be read; whether files may be sent, and the key, are settled by
/// each `ask()` call that runs.
pub(crate) fn decision_model(
    workflow: &Path,
    chosen: Option<&crate::user_settings::DecisionModel>,
    allow_ai: bool,
) -> Result<Option<Arc<Consenting>>> {
    if !codemod_workflow::uses_ask(workflow) {
        return Ok(None);
    }
    let env: Env = std::env::vars().collect();
    let layers = Layers::for_workflow(workflow).map_err(anyhow::Error::msg)?;
    decision_model_with(with_chosen(layers, chosen), allow_ai, env).map(Some)
}

/// `layers` with the model chosen for this run in the user config's place:
/// it comes before the saved one and the environment, and after what the
/// call or the workflow's `codemod.yaml` names.
fn with_chosen(mut layers: Layers, chosen: Option<&crate::user_settings::DecisionModel>) -> Layers {
    if let Some(chosen) = chosen {
        layers.user = ModelPreference {
            provider: Some(chosen.provider.clone()),
            model: Some(chosen.model.clone()),
        };
    }
    layers
}

/// The decision model for a test run of `workflow` (`codemod/testing`):
/// nobody is asked, and a call without a key fails with what to set.
pub(crate) fn test_decision_model(workflow: &Path) -> Option<Arc<dyn DecisionModel>> {
    if !codemod_workflow::uses_ask(workflow) {
        return None;
    }
    let made = Layers::for_workflow(workflow)
        .and_then(|layers| HttpDecisionModels::new(layers, std::env::vars().collect()));
    Some(match made {
        Ok(models) => Arc::new(models),
        Err(error) => Arc::new(codemod_workflow::assess::Unavailable(error)),
    })
}

fn decision_model_with(layers: Layers, allow_ai: bool, env: Env) -> Result<Arc<Consenting>> {
    let models = HttpDecisionModels::new(layers, env).map_err(anyhow::Error::msg)?;
    Ok(Arc::new(Consenting::new(models, allow_ai)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The layers of a package with this `codemod.yaml`, and no user config.
    fn workflow(dir: &Path, yaml: Option<&str>) -> Layers {
        if let Some(yaml) = yaml {
            std::fs::write(dir.join("codemod.yaml"), yaml).unwrap();
        }
        Layers::load(dir, None).unwrap()
    }

    fn env(pairs: &[(&str, &str)]) -> Env {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    /// Why the run's first `ask()` call, naming nothing, would not be sent,
    /// with nobody to ask.
    fn refused(layers: Layers, allow_ai: bool, env: Env) -> String {
        decision_model_with(layers, allow_ai, env)
            .unwrap()
            .authorize(&ModelPreference::default())
            .err()
            .unwrap()
    }

    #[test]
    fn a_workflow_without_assess_needs_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("workflow.ts");
        std::fs::write(&path, "export default async function main() {}\n").unwrap();
        assert!(decision_model(&path, None, false).unwrap().is_none());
    }

    /// A workflow whose `ask()` a parameter turns off starts without the
    /// flag or a key: they are needed by the first call that runs.
    #[test]
    fn nothing_is_needed_before_an_ask_call_runs() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("workflow.ts");
        std::fs::write(
            &path,
            "import { step, forEachFile } from \"codemod/workflow\";\nimport { ask, yesNo } from \"codemod/ai\";\nexport default async function main({ params }) {\n  if (params.ai) await step(forEachFile(\"*.ts\", (file) => ask(file, { ok: yesNo(\"ok?\") })));\n}\n",
        )
        .unwrap();
        assert!(decision_model(&path, None, false).unwrap().is_some());
    }

    #[test]
    fn without_a_terminal_a_call_fails_naming_the_flag_and_then_the_key_variable() {
        let dir = tempfile::tempdir().unwrap();
        let layers = workflow(dir.path(), None);
        let error = refused(layers.clone(), false, env(&[]));
        assert!(error.contains("--allow-ai"), "{error}");
        assert!(
            error.contains("System One (api.typesafe.ai, model jev-latest)"),
            "{error}"
        );
        let error = refused(layers.clone(), true, env(&[]));
        assert!(
            error.contains("set TYPESAFE_API_KEY (or DECISION_API_KEY)"),
            "{error}"
        );
        assert!(
            decision_model_with(layers, true, env(&[("TYPESAFE_API_KEY", "k")]))
                .unwrap()
                .authorize(&ModelPreference::default())
                .is_ok()
        );
    }

    #[test]
    fn the_workflows_provider_decides_which_key_is_needed() {
        let dir = tempfile::tempdir().unwrap();
        let layers = workflow(
            dir.path(),
            Some("name: x\ndecision_model:\n  provider: openai\n"),
        );
        let error = refused(layers, true, env(&[("TYPESAFE_API_KEY", "k")]));
        assert!(
            error.contains("OpenAI Decisions (api.openai.com, model gpt-6-luna)"),
            "{error}"
        );
        assert!(error.contains("set OPENAI_API_KEY"), "{error}");
    }

    #[test]
    fn a_chosen_model_comes_before_the_saved_one_and_the_environment() {
        use crate::user_settings::DecisionModel as Chosen;
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("config.json");
        std::fs::write(
            &config,
            r#"{ "decisionModel": { "provider": "systemone", "model": "jev-saved" } }"#,
        )
        .unwrap();
        let layers = Layers::load(dir.path(), Some(&config)).unwrap();
        let env = env(&[
            ("DECISION_PROVIDER", "systemone"),
            ("DECISION_MODEL", "jev-env"),
        ]);
        // What the run asks, as the missing-key message names it.
        let asks = |layers: Layers| refused(layers, true, env.clone());

        let saved = asks(with_chosen(layers.clone(), None));
        assert!(
            saved.contains("System One (api.typesafe.ai, model jev-saved)"),
            "{saved}"
        );

        let flag = Chosen::parse("openai/gpt-flag").unwrap();
        let chosen = asks(with_chosen(layers.clone(), Some(&flag)));
        assert!(
            chosen.contains("OpenAI Decisions (api.openai.com, model gpt-flag)"),
            "{chosen}"
        );
        assert!(chosen.contains("set OPENAI_API_KEY"), "{chosen}");
        assert!(chosen.contains("--model"), "{chosen}");

        // A bare model is System One's.
        let bare = Chosen::parse("jev-flag").unwrap();
        let chosen = asks(with_chosen(layers, Some(&bare)));
        assert!(
            chosen.contains("System One (api.typesafe.ai, model jev-flag)"),
            "{chosen}"
        );

        // The workflow's codemod.yaml still comes first.
        let pinned = workflow(
            dir.path(),
            Some("name: x\ndecision_model:\n  model: jev-pinned\n"),
        );
        let chosen = asks(with_chosen(pinned, Some(&bare)));
        assert!(chosen.contains("model jev-pinned"), "{chosen}");
    }
}
