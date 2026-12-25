//! The decision model for a workflow that may call `ask` of `codemod/ai`, and
//! how the person running it is asked whether files may be sent to it.
//!
//! Every run gets one: a nested codemod (`codemod("./child")`, or a registry
//! package) shares its parent's, and may call `ask` though the parent does
//! not. Settings that cannot be read fail the run only when the build sees
//! that the workflow (or a local file it imports) may call `ask`
//! ([`codemod_workflow::uses_ask`]); otherwise the run has no decision model
//! and an `ask()` call fails, saying so. Nothing is asked or required before
//! the run: each `ask()`
//! call that runs is checked where it would send files, the provider, host
//! and model it resolves to, before anything is sent
//! ([`codemod_workflow::assess::Consenting`]). `--allow-ai` allows every
//! destination; otherwise the person is asked once per destination, and
//! with nobody to ask the call fails, naming the destination and the flag.
//! The provider and model come from the call, the workflow's `codemod.yaml`,
//! the user config and the environment
//! ([`codemod_workflow::assess::config`]); a nested codemod's calls take its
//! own package's `codemod.yaml` in place of the parent's. A model chosen for
//! this run (`--model`, or the launcher's choice) takes the user config's
//! place: flag, then saved, then environment, then the default.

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
            tell!("");
            tell!(
                "  {} {}",
                style("⚠").yellow().bold(),
                style("AI assessment").yellow().bold(),
            );
            tell!("  {}", style(consent_question(settings)).dim());
            tell!(
                "  {}",
                style("This applies to this destination for the current run only; --allow-ai allows it without asking.")
                    .dim()
            );
            crate::utils::prompt::ask(|| {
                inquire::Confirm::new("Allow it?")
                    .with_default(false)
                    .prompt()
            })
            .unwrap_or(false)
        })
    }

    fn key(&self, settings: &Settings) -> Option<String> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        self.renderer.suspend(|| {
            tell!("");
            tell!(
                "  {}",
                style(format!(
                    "{} is not set. Paste a {} API key to use for this run; it is not saved.",
                    settings.provider.key_var(),
                    settings.provider.display_name()
                ))
                .dim()
            );
            let message = format!("{} API key:", settings.provider.display_name());
            crate::utils::prompt::ask(move || {
                inquire::Password::new(&message)
                    .without_confirmation()
                    .with_display_mode(inquire::PasswordDisplayMode::Masked)
                    .prompt()
            })
            .ok()
            .map(|key| key.trim().to_string())
            .filter(|key| !key.is_empty())
        })
    }
}

/// What the person is asked before `ask()` sends files to `settings`:
/// where they go, and with which key.
pub(crate) fn consent_question(settings: &Settings) -> String {
    format!(
        "ask() from codemod/ai is about to send the contents of files, and of the files they import, to {}, {}.",
        codemod_workflow::assess::describe_destination(settings),
        settings.key_note()
    )
}

/// The decision model for a run of `workflow`. `chosen` is the model picked
/// for this run (`--model`, or in the launcher). Every run gets one, for the
/// codemods it runs may ask though it does not; it fails only when the
/// configuration cannot be read and the workflow itself may call `ask`
/// (otherwise the run gets `None`). Whether files may be sent, and the key,
/// are settled by each `ask()` call that runs.
pub(crate) fn decision_model(
    workflow: &Path,
    chosen: Option<&crate::user_settings::DecisionModel>,
    allow_ai: bool,
) -> Result<Option<Arc<Consenting>>> {
    let env: Env = codemod_workflow::redact::environment().collect();
    let made = Layers::for_workflow(workflow)
        .map_err(anyhow::Error::msg)
        .and_then(|layers| decision_model_with(with_chosen(layers, chosen), allow_ai, env));
    match made {
        Ok(consent) => Ok(Some(consent)),
        Err(error) if codemod_workflow::uses_ask(workflow) => Err(error),
        Err(_) => Ok(None),
    }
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
    let made = Layers::for_workflow(workflow).and_then(|layers| {
        HttpDecisionModels::new(layers, codemod_workflow::redact::environment().collect())
    });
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

    /// A workflow that does not call `ask` still gets a model: a codemod it
    /// runs may. Its settings failing to read do not fail it.
    #[test]
    fn a_workflow_without_assess_gets_a_model_for_the_codemods_it_runs() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("workflow.ts");
        std::fs::write(
            &path,
            "import { step, codemod } from \"codemod/workflow\";\nexport default async function main() { await step(codemod(\"./child\")); }\n",
        )
        .unwrap();
        assert!(decision_model(&path, None, false).unwrap().is_some());
        std::fs::write(
            dir.path().join("codemod.yaml"),
            "name: x\ndecision_model: 3\n",
        )
        .unwrap();
        assert!(decision_model(&path, None, false).unwrap().is_none());
    }

    /// The question names the key that goes with the files, never the key.
    #[test]
    fn the_consent_question_names_the_key_that_is_sent() {
        let dir = tempfile::tempdir().unwrap();
        let question = |env: Env| {
            let models = HttpDecisionModels::new(workflow(dir.path(), None), env).unwrap();
            consent_question(&models.settings(&ModelPreference::default()).unwrap())
        };
        let asked = question(env(&[("TYPESAFE_API_KEY", "secret-1")]));
        assert!(
            asked.contains(
                "System One (api.typesafe.ai, model jev-latest), with the API key in TYPESAFE_API_KEY"
            ),
            "{asked}"
        );
        assert!(!asked.contains("secret-1"), "{asked}");
        let asked = question(env(&[("DECISION_API_KEY", "secret-2")]));
        assert!(asked.contains("in DECISION_API_KEY"), "{asked}");
        let asked = question(env(&[]));
        assert!(asked.contains("none is set"), "{asked}");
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
