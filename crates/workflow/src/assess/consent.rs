//! Whether an `ask()` call may send files where it would send them.
//!
//! Each call is sent to the provider, host and model it resolves to (its own
//! options, the workflow's `codemod.yaml`, the user config, the
//! environment: [`super::config::resolve`]). [`Consenting`] resolves that
//! destination first, and sends only to it, once sending files there is
//! allowed and there is a key for it: by `--allow-ai` (every destination),
//! else by the person, asked once per destination. Nothing is asked or
//! needed before an `ask()` call runs, so a workflow whose `ask()` a
//! parameter turns off needs neither. With nobody to ask, a call fails,
//! naming the destination and the flag or key it needs, before anything is
//! sent.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, RwLock};

use super::config::{ModelPreference, Provider, Settings};
use super::{DecisionModel, DecisionRequest, DecisionResponse, HttpDecisionModels};

/// How the person running the workflow is asked. Implemented by the CLI.
pub trait ConsentPrompts: Send + Sync {
    /// May the run send files to `settings`' provider, host and model?
    fn allow(&self, settings: &Settings) -> bool;
    /// A key for `settings`' provider, for this run; `None` to stop.
    fn key(&self, settings: &Settings) -> Option<String>;
}

/// Where a call's files go.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Destination {
    provider: Provider,
    host: String,
    model: String,
}

#[derive(Default)]
struct State {
    allowed: HashSet<Destination>,
    refused: HashSet<Destination>,
    /// Keys given for this run, by provider.
    keys: HashMap<Provider, String>,
    /// Providers the person gave no key for.
    keyless: HashSet<Provider>,
}

/// The decision models of a run that checks each call's destination before
/// sending it anything.
pub struct Consenting {
    models: HttpDecisionModels,
    /// `--allow-ai`: every destination is allowed.
    allow_all: bool,
    /// Asks the person; `None` while nobody can be asked.
    prompts: RwLock<Option<Arc<dyn ConsentPrompts>>>,
    /// Held while asking, so one question is asked at a time and calls to
    /// the same destination wait for its answer.
    state: Mutex<State>,
}

/// `System One (api.typesafe.ai, model jev-latest)`.
pub fn describe(settings: &Settings) -> String {
    format!(
        "{} ({}, model {})",
        settings.provider.display_name(),
        settings.host(),
        settings.model
    )
}

impl Consenting {
    pub fn new(models: HttpDecisionModels, allow_all: bool) -> Self {
        Self {
            models,
            allow_all,
            prompts: RwLock::new(None),
            state: Mutex::new(State::default()),
        }
    }

    /// Ask the person through `prompts` from now on.
    pub fn set_prompts(&self, prompts: Arc<dyn ConsentPrompts>) {
        *self.prompts.write().unwrap_or_else(|e| e.into_inner()) = Some(prompts);
    }

    fn prompts(&self) -> Option<Arc<dyn ConsentPrompts>> {
        self.prompts
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// The settings a call naming `call` is sent with, once sending files
    /// there is allowed and there is a key; else why not.
    pub fn authorize(&self, call: &ModelPreference) -> Result<Settings, String> {
        self.authorize_for(call, None)
    }

    /// As [`Self::authorize`], for a call from a nested codemod whose own
    /// `codemod.yaml` chose `workflow`.
    pub fn authorize_for(
        &self,
        call: &ModelPreference,
        workflow: Option<&ModelPreference>,
    ) -> Result<Settings, String> {
        let mut settings = self.models.settings_for(call, workflow)?;
        let destination = Destination {
            provider: settings.provider,
            host: settings.host(),
            model: settings.model.clone(),
        };
        let shown = describe(&settings);
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if settings.api_key.is_none() {
            settings.api_key = state.keys.get(&settings.provider).cloned();
        }
        let prompts = self.prompts();
        if !self.allow_all && !state.allowed.contains(&destination) {
            let refused = format!(
                "ask() from codemod/ai was not allowed to send files to {shown}; nothing was sent"
            );
            if state.refused.contains(&destination) {
                return Err(refused);
            }
            let Some(prompts) = &prompts else {
                return Err(format!(
                    "ask() from codemod/ai sends the contents of files to {shown}, and this run was not allowed to: run it with --allow-ai to allow that. Nothing was sent"
                ));
            };
            if !prompts.allow(&settings) {
                state.refused.insert(destination);
                return Err(refused);
            }
            state.allowed.insert(destination);
        }
        if settings.api_key.is_none() {
            let config = super::config::user_config_path()
                .map(|path| format!(" or \"decisionModel\" in {}", path.display()))
                .unwrap_or_default();
            let missing = format!(
                "ask() from codemod/ai asks {shown}, and no API key is set: set {}, or choose another provider with --model, DECISION_PROVIDER{config}. Nothing was sent",
                settings.key_vars()
            );
            let given = match &prompts {
                Some(prompts) if !state.keyless.contains(&settings.provider) => {
                    prompts.key(&settings)
                }
                _ => None,
            };
            match given {
                Some(key) => {
                    state.keys.insert(settings.provider, key.clone());
                    settings.api_key = Some(key);
                }
                None => {
                    if prompts.is_some() {
                        state.keyless.insert(settings.provider);
                    }
                    return Err(missing);
                }
            }
        }
        Ok(settings)
    }
}

impl DecisionModel for Consenting {
    fn decide(
        &self,
        request: &DecisionRequest,
        cancel: &AtomicBool,
    ) -> Result<DecisionResponse, String> {
        let settings = self.authorize_for(
            &ModelPreference {
                provider: request.provider.clone(),
                model: request.model.clone(),
            },
            request.workflow.as_ref(),
        )?;
        // Sent to exactly what was allowed, not resolved again.
        self.models.send(&settings, request, cancel)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicU32;
    use std::time::Duration;

    use serde_json::json;

    use super::*;
    use crate::assess::config::{Env, Layers};
    use crate::assess::http::tests::{fake, Fake};
    use crate::assess::DecisionQuestion;

    /// Answers as scripted, counting the questions, and keeps which
    /// destinations it was asked about.
    struct Scripted {
        allow: bool,
        key: Option<&'static str>,
        asked: AtomicU32,
        about: Mutex<Vec<String>>,
    }

    impl ConsentPrompts for Scripted {
        fn allow(&self, settings: &Settings) -> bool {
            self.asked.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            self.about.lock().unwrap().push(describe(settings));
            self.allow
        }
        fn key(&self, _: &Settings) -> Option<String> {
            self.asked.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            self.key.map(str::to_string)
        }
    }

    fn scripted(allow: bool, key: Option<&'static str>) -> Arc<Scripted> {
        Arc::new(Scripted {
            allow,
            key,
            asked: AtomicU32::new(0),
            about: Mutex::new(Vec::new()),
        })
    }

    fn systemone_answer() -> (u16, &'static str, String) {
        let body = json!({
            "model": "jev-1",
            "answers": { "ok": { "type": "noul", "noul": 0.9 } },
            "usage": { "input_tokens": 1, "output_tokens": 1 },
        });
        (200, "", body.to_string())
    }

    fn openai_answer() -> (u16, &'static str, String) {
        let body = json!({
            "model": "gpt-1",
            "answers": [{ "type": "predicate", "name": "ok", "probability": 0.9 }],
            "usage": { "input_tokens": 1, "output_tokens": 1 },
        });
        (200, "", body.to_string())
    }

    /// System One and OpenAI both configured, each at its own fake server;
    /// `keys`: which have a key in the environment.
    fn two_providers(keys: bool) -> (Fake, Fake, HttpDecisionModels) {
        let systemone = fake(vec![systemone_answer(), systemone_answer()]);
        let openai = fake(vec![openai_answer(), openai_answer()]);
        let mut env: Env = [
            ("TYPESAFE_BASE_URL", systemone.url.as_str()),
            ("OPENAI_BASE_URL", openai.url.as_str()),
        ]
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
        if keys {
            env.insert("TYPESAFE_API_KEY".into(), "k1".into());
            env.insert("OPENAI_API_KEY".into(), "k2".into());
        }
        let models = HttpDecisionModels::new(Layers::default(), env).unwrap();
        (systemone, openai, models)
    }

    fn request(provider: Option<&str>) -> DecisionRequest {
        DecisionRequest {
            provider: provider.map(str::to_string),
            model: None,
            workflow: None,
            state: "File: a.ts\nSECRET-FILE-TEXT".into(),
            questions: vec![(
                "ok".to_string(),
                DecisionQuestion::YesNo {
                    instructions: "Fine?".into(),
                    yes: None,
                    no: None,
                },
            )],
            timeout: Duration::from_secs(5),
        }
    }

    fn sent(server: &Fake) -> usize {
        server.seen.lock().unwrap().len()
    }

    /// What the person is asked about is where the files then go, and a
    /// call to another provider is asked about again before it is sent.
    #[test]
    fn the_destination_asked_about_is_the_one_that_receives_the_files() {
        let (systemone, openai, models) = two_providers(true);
        let consenting = Consenting::new(models, false);
        let prompts = scripted(true, None);
        consenting.set_prompts(prompts.clone());
        let cancel = AtomicBool::new(false);

        let answered = consenting.decide(&request(None), &cancel).unwrap();
        assert_eq!(answered.provider, "systemone");
        assert_eq!(sent(&systemone), 1);
        assert_eq!(sent(&openai), 0);
        assert_eq!(
            prompts.about.lock().unwrap().as_slice(),
            ["System One (127.0.0.1, model jev-latest)"]
        );

        // The call names OpenAI: asked about OpenAI, then sent there.
        let answered = consenting
            .decide(&request(Some("openai")), &cancel)
            .unwrap();
        assert_eq!(answered.provider, "openai");
        assert_eq!(sent(&openai), 1);
        assert_eq!(sent(&systemone), 1);
        let about = prompts.about.lock().unwrap().clone();
        assert_eq!(about.len(), 2);
        assert!(
            about[1].starts_with("OpenAI Decisions (127.0.0.1, model "),
            "{about:?}"
        );

        // Each destination is asked about once.
        consenting.decide(&request(None), &cancel).unwrap();
        assert_eq!(prompts.asked.load(std::sync::atomic::Ordering::SeqCst), 2);
        assert_eq!(sent(&systemone), 2);
    }

    /// A destination nobody allowed is never sent anything: not when the
    /// person said no to it (another one was allowed), and not with nobody
    /// to ask, which fails naming the destination and the flag.
    #[test]
    fn a_destination_that_was_not_allowed_is_never_sent_anything() {
        let (systemone, openai, models) = two_providers(true);
        let consenting = Consenting::new(models, false);
        let cancel = AtomicBool::new(false);
        let error = consenting
            .decide(&request(Some("openai")), &cancel)
            .err()
            .unwrap();
        assert!(
            error.contains("OpenAI Decisions (") && error.contains("--allow-ai"),
            "{error}"
        );

        struct OnlySystemOne;
        impl ConsentPrompts for OnlySystemOne {
            fn allow(&self, settings: &Settings) -> bool {
                settings.provider == Provider::SystemOne
            }
            fn key(&self, _: &Settings) -> Option<String> {
                None
            }
        }
        consenting.set_prompts(Arc::new(OnlySystemOne));
        consenting.decide(&request(None), &cancel).unwrap();
        let error = consenting
            .decide(&request(Some("openai")), &cancel)
            .err()
            .unwrap();
        assert!(
            error.contains("not allowed") && error.contains("OpenAI Decisions"),
            "{error}"
        );
        assert_eq!(sent(&openai), 0, "nothing reached OpenAI");
        assert_eq!(sent(&systemone), 1);
    }

    /// `--allow-ai` allows every destination; a missing key still stops a
    /// call before it is sent, naming the variable, and one given when asked
    /// is used.
    #[test]
    fn allow_ai_allows_every_destination_and_a_key_is_needed_for_each() {
        let (systemone, openai, models) = two_providers(false);
        let consenting = Consenting::new(models, true);
        let cancel = AtomicBool::new(false);
        let error = consenting.decide(&request(None), &cancel).err().unwrap();
        assert!(error.contains("TYPESAFE_API_KEY"), "{error}");
        let prompts = scripted(false, Some("given"));
        consenting.set_prompts(prompts.clone());
        consenting.decide(&request(None), &cancel).unwrap();
        consenting
            .decide(&request(Some("openai")), &cancel)
            .unwrap();
        assert_eq!(sent(&systemone), 1);
        assert_eq!(sent(&openai), 1);
        assert!(systemone.seen.lock().unwrap()[0].0.contains("Bearer given"));
        assert_eq!(
            prompts.asked.load(std::sync::atomic::Ordering::SeqCst),
            2,
            "a key per provider, never permission"
        );
    }
}
