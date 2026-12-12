use serde_json::{Value, json};

use super::error::LlmError;
use super::resolver;
use super::types::{ChatRequest, ProviderId, ProviderSettings, ResolvedModel};

#[derive(Clone, Debug)]
pub(crate) struct LlmRequest {
    pub(crate) model: ResolvedModel,
    pub(crate) messages: Vec<Value>,
    pub(crate) tools: Vec<Value>,
    pub(crate) timeout: std::time::Duration,
}

impl LlmRequest {
    pub(crate) fn from_chat(
        settings: &ProviderSettings,
        request: &ChatRequest,
    ) -> Result<Self, LlmError> {
        let mut model = resolver::resolve_request_model(settings, request)?;
        if model.model.capabilities.reasoning {
            model.request.generation.reasoning_effort = Some(request.reasoning_effort.clone());
        } else {
            model.request.generation.reasoning_effort = None;
        }
        if request.max_output_tokens.is_some() {
            model.request.generation.max_output_tokens = request.max_output_tokens;
        }
        Ok(Self {
            messages: messages_for_provider(
                &request.messages,
                model_is_deepseek(&model),
                !request.tools.is_empty() && model.model.capabilities.tools,
            ),
            model,
            tools: request.tools.clone(),
            timeout: settings.request_timeout,
        })
    }
}

fn model_is_deepseek(model: &ResolvedModel) -> bool {
    model.provider.id.as_str() == ProviderId::DEEPSEEK
}

fn messages_for_provider(messages: &[Value], is_deepseek: bool, has_tools: bool) -> Vec<Value> {
    let mut messages = messages.to_vec();
    if !(is_deepseek && has_tools) {
        for message in &mut messages {
            if let Some(object) = message.as_object_mut() {
                object.remove("reasoning_content");
            }
        }
    }
    messages
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deepseek_reasoning_does_not_cross_providers_or_tool_free_requests() {
        let messages = vec![json!({
            "role": "assistant", "content": "ok", "reasoning_content": "  wire fixture  "
        })];
        assert_eq!(messages_for_provider(&messages, true, true), messages);
        for (is_deepseek, has_tools) in [(false, true), (true, false), (false, false)] {
            let request = messages_for_provider(&messages, is_deepseek, has_tools);
            assert!(request[0].get("reasoning_content").is_none());
            assert_eq!(request[0]["content"], "ok");
        }
    }
}

pub(crate) fn build_messages(
    system_prompt: &str,
    history: &[Value],
    user_message: &str,
    user_images: &[super::super::images::ChatImage],
) -> Vec<Value> {
    let mut messages = vec![json!({ "role": "system", "content": system_prompt })];
    messages.extend(history.iter().cloned());
    messages.push(json!({
        "role": "user",
        "content": super::super::images::user_content_value(user_message, user_images)
    }));
    messages
}
