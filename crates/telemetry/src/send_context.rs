use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;

use crate::send_event::{
    install_panic_hook, BaseEvent, PartialTelemetrySenderOptions, TelemetryError, TelemetrySender,
};

/// Adds the same properties to every event, panics included: what is true of
/// the whole invocation, such as the coding agent it runs in. A property the
/// event sets itself wins.
#[derive(Clone)]
pub struct ContextSender {
    inner: Arc<dyn TelemetrySender>,
    properties: HashMap<String, String>,
}

impl ContextSender {
    pub fn new(inner: Arc<dyn TelemetrySender>, properties: HashMap<String, String>) -> Self {
        Self { inner, properties }
    }
}

#[async_trait]
impl TelemetrySender for ContextSender {
    async fn send_event(
        &self,
        event: BaseEvent,
        options_override: Option<PartialTelemetrySenderOptions>,
    ) {
        let _ = self.try_send_event(event, options_override).await;
    }

    async fn try_send_event(
        &self,
        event: BaseEvent,
        options_override: Option<PartialTelemetrySenderOptions>,
    ) -> Result<(), TelemetryError> {
        let mut properties = self.properties.clone();
        properties.extend(event.properties);
        let event = BaseEvent {
            kind: event.kind,
            properties,
        };
        self.inner.try_send_event(event, options_override).await
    }

    async fn initialize_panic_telemetry(&self) {
        install_panic_hook(self.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::send_event::test_support::{posthog_test_sender, request_json};

    #[tokio::test]
    async fn every_event_carries_the_context_and_keeps_its_own_properties() {
        let (posthog, server) = posthog_test_sender(vec!["200 OK"], "installation-123").await;
        let sender = ContextSender::new(
            Arc::new(posthog),
            HashMap::from([
                ("agent".to_string(), "claude-code".to_string()),
                ("os".to_string(), "context".to_string()),
            ]),
        );

        sender
            .try_send_event(
                BaseEvent {
                    kind: "codemodRunStarted".to_string(),
                    properties: HashMap::from([("os".to_string(), "event".to_string())]),
                },
                None,
            )
            .await
            .expect("event should be accepted");

        let requests = server.finish().await;
        let properties = &request_json(&requests[0])["batch"][0]["properties"];
        assert_eq!(properties["agent"], "claude-code");
        assert_eq!(properties["os"], "event");
    }
}
