//! OpenAI adapter — Chat Completions `TurnSession` with text, JPEG images,
//! function tools and usage mapping. Works against OpenAI or any
//! OpenAI-compatible endpoint via `OPENAI_BASE_URL` / [`OpenAiAdapter::with_base_url`].
//!
//! Streaming (SSE deltas) and realtime WebSocket sessions land in a later phase;
//! the request returns fully assembled text and tool calls.

use crate::llm::base::{Capability, ContentPart, Message, Role, ToolCall, ToolSpec, Usage};
use crate::llm::{LlmError, ModelAdapter, TurnRequest, TurnResponse, TurnSession};
use async_trait::async_trait;
use base64::Engine as _;
use reqwest::Client;
use serde_json::{json, Value};
use std::time::Duration;

const DEFAULT_BASE_URL: &str = "https://api.openai.com/v1";
const DEFAULT_API_KEY_ENV: &str = "OPENAI_API_KEY";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Clone)]
pub struct OpenAiAdapter {
    base_url: String,
    api_key: Option<String>,
    api_key_env: String,
    client: Client,
}

impl OpenAiAdapter {
    pub fn new() -> Self {
        let base_url = std::env::var("OPENAI_BASE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_BASE_URL.to_string());
        Self::with_base_url(base_url)
    }

    /// Point at a custom OpenAI-compatible base URL (e.g. vLLM or a mock server).
    pub fn with_base_url(base_url: impl Into<String>) -> Self {
        let base_url = base_url.into().trim_end_matches('/').to_string();
        let client = Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .build()
            .unwrap_or_else(|_| Client::new());
        Self {
            base_url,
            api_key: None,
            api_key_env: DEFAULT_API_KEY_ENV.to_string(),
            client,
        }
    }

    /// Use an explicit API key instead of reading the environment.
    pub fn with_api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    /// Require that no API key is sent (used by tests for missing-key errors).
    pub fn without_api_key(mut self) -> Self {
        self.api_key = Some(String::new());
        self
    }

    fn endpoint(&self) -> String {
        format!("{}/chat/completions", self.base_url)
    }

    fn resolve_api_key(&self) -> Result<String, LlmError> {
        if let Some(key) = &self.api_key {
            if key.trim().is_empty() {
                return Err(LlmError::MissingKey(self.api_key_env.clone()));
            }
            return Ok(key.clone());
        }
        match std::env::var(&self.api_key_env) {
            Ok(key) if !key.trim().is_empty() => Ok(key),
            _ => Err(LlmError::MissingKey(self.api_key_env.clone())),
        }
    }
}

impl Default for OpenAiAdapter {
    fn default() -> Self {
        Self::new()
    }
}

pub struct OpenAiTurnSession {
    adapter: OpenAiAdapter,
    model: String,
}

#[async_trait]
impl TurnSession for OpenAiTurnSession {
    async fn plan(&mut self, request: TurnRequest) -> Result<TurnResponse, LlmError> {
        let model = if request.model.trim().is_empty() {
            self.model.clone()
        } else {
            request.model.clone()
        };
        if model.trim().is_empty() {
            return Err(LlmError::Provider("model must not be empty".to_string()));
        }
        let api_key = self.adapter.resolve_api_key()?;
        let body = build_chat_request(&model, &request);

        let response = self
            .adapter
            .client
            .post(self.adapter.endpoint())
            .bearer_auth(api_key)
            .json(&body)
            .send()
            .await
            .map_err(|e| LlmError::Provider(format!("OpenAI request failed: {e}")))?;

        let status = response.status();
        let text = response
            .text()
            .await
            .map_err(|e| LlmError::Provider(format!("OpenAI response read failed: {e}")))?;
        if !status.is_success() {
            return Err(LlmError::Provider(format!(
                "OpenAI HTTP {}: {}",
                status.as_u16(),
                truncate(&text, 300)
            )));
        }
        let value: Value = serde_json::from_str(&text)
            .map_err(|e| LlmError::Provider(format!("invalid OpenAI response JSON: {e}")))?;
        parse_chat_response(&value)
    }
}

impl ModelAdapter for OpenAiAdapter {
    fn name(&self) -> &'static str {
        "openai"
    }

    fn capabilities(&self) -> Vec<Capability> {
        vec![Capability::Vision, Capability::Tools, Capability::Streaming]
    }

    fn open_turn(&self, model: &str) -> Result<Box<dyn TurnSession>, LlmError> {
        if model.trim().is_empty() {
            return Err(LlmError::Provider("model must not be empty".to_string()));
        }
        Ok(Box::new(OpenAiTurnSession {
            adapter: self.clone(),
            model: model.to_string(),
        }))
    }
}

/// Build the Chat Completions request body from a normalized turn request.
pub fn build_chat_request(model: &str, request: &TurnRequest) -> Value {
    let mut messages: Vec<Value> = Vec::new();
    if !request.system.trim().is_empty() {
        messages.push(json!({"role": "system", "content": request.system}));
    }
    for message in &request.messages {
        messages.push(message_to_json(message));
    }

    let mut body = json!({
        "model": model,
        "messages": messages,
    });
    if let Some(max_tokens) = request.max_output_tokens {
        body["max_tokens"] = json!(max_tokens);
    }
    if !request.tools.is_empty() {
        body["tools"] = Value::Array(request.tools.iter().map(tool_to_json).collect());
        body["tool_choice"] = json!("auto");
    }
    body
}

fn message_to_json(message: &Message) -> Value {
    match message.role {
        Role::Assistant => {
            let text = join_text(&message.content);
            let mut obj = json!({
                "role": "assistant",
                "content": if text.is_empty() { Value::Null } else { json!(text) },
            });
            if !message.tool_calls.is_empty() {
                let calls: Vec<Value> = message
                    .tool_calls
                    .iter()
                    .map(|call| {
                        json!({
                            "id": call.id,
                            "type": "function",
                            "function": {
                                "name": call.name,
                                "arguments": serde_json::to_string(&call.arguments)
                                    .unwrap_or_else(|_| "{}".to_string()),
                            }
                        })
                    })
                    .collect();
                obj["tool_calls"] = Value::Array(calls);
            }
            obj
        }
        Role::Tool => {
            let mut obj = json!({
                "role": "tool",
                "content": join_text(&message.content),
            });
            if let Some(id) = &message.tool_call_id {
                obj["tool_call_id"] = json!(id);
            }
            obj
        }
        Role::System | Role::User => {
            let role = if message.role == Role::System {
                "system"
            } else {
                "user"
            };
            let has_image = message
                .content
                .iter()
                .any(|part| matches!(part, ContentPart::Image(_)));
            if !has_image {
                return json!({"role": role, "content": join_text(&message.content)});
            }
            let mut parts: Vec<Value> = Vec::new();
            for part in &message.content {
                match part {
                    ContentPart::Text(text) => {
                        parts.push(json!({"type": "text", "text": text}));
                    }
                    ContentPart::Image(image) => {
                        let data = base64::engine::general_purpose::STANDARD.encode(&image.data);
                        parts.push(json!({
                            "type": "image_url",
                            "image_url": {"url": format!("data:{};base64,{}", image.mime, data)},
                        }));
                    }
                }
            }
            json!({"role": role, "content": parts})
        }
    }
}

fn tool_to_json(tool: &ToolSpec) -> Value {
    json!({
        "type": "function",
        "function": {
            "name": tool.name,
            "description": tool.description,
            "parameters": tool.parameters,
        }
    })
}

fn join_text(content: &[ContentPart]) -> String {
    content
        .iter()
        .filter_map(|part| match part {
            ContentPart::Text(text) => Some(text.as_str()),
            ContentPart::Image(_) => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Parse a Chat Completions response into the normalized turn response.
pub fn parse_chat_response(value: &Value) -> Result<TurnResponse, LlmError> {
    let choice = value
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|choices| choices.first())
        .ok_or_else(|| LlmError::Provider("OpenAI response has no choices".to_string()))?;
    let message = choice
        .get("message")
        .ok_or_else(|| LlmError::Provider("OpenAI response choice has no message".to_string()))?;

    let text = match message.get("content") {
        Some(Value::String(text)) if !text.is_empty() => Some(text.clone()),
        Some(Value::Array(parts)) => {
            let joined = parts
                .iter()
                .filter_map(|part| part.get("text").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("");
            if joined.is_empty() {
                None
            } else {
                Some(joined)
            }
        }
        _ => None,
    };

    let mut tool_calls = Vec::new();
    if let Some(calls) = message.get("tool_calls").and_then(Value::as_array) {
        for call in calls {
            let id = call
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let function = call.get("function").ok_or_else(|| {
                LlmError::Provider("OpenAI tool call is missing function".to_string())
            })?;
            let name = function
                .get("name")
                .and_then(Value::as_str)
                .filter(|name| !name.is_empty())
                .ok_or_else(|| {
                    LlmError::Provider("OpenAI tool call is missing function name".to_string())
                })?
                .to_string();
            let raw_arguments = function
                .get("arguments")
                .and_then(Value::as_str)
                .unwrap_or("{}");
            let arguments = if raw_arguments.trim().is_empty() {
                json!({})
            } else {
                serde_json::from_str(raw_arguments).map_err(|e| {
                    LlmError::Provider(format!("invalid arguments for tool '{name}': {e}"))
                })?
            };
            tool_calls.push(ToolCall {
                id,
                name,
                arguments,
            });
        }
    }

    let usage_value = value.get("usage").cloned().unwrap_or(Value::Null);
    let usage = Usage {
        input_tokens: usage_value
            .get("prompt_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0) as u32,
        output_tokens: usage_value
            .get("completion_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0) as u32,
        image_tokens: usage_value
            .get("prompt_tokens_details")
            .and_then(|details| details.get("image_tokens"))
            .and_then(Value::as_u64)
            .unwrap_or(0) as u32,
        cost_usd: 0.0,
    };

    Ok(TurnResponse {
        text,
        tool_calls,
        usage,
    })
}

fn truncate(text: &str, max_chars: usize) -> String {
    let mut out: String = text.chars().take(max_chars).collect();
    if text.chars().count() > max_chars {
        out.push('…');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::base::ToolSpec;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    fn sample_request() -> TurnRequest {
        TurnRequest {
            model: "gpt-test".to_string(),
            system: "You are OpenDive.".to_string(),
            messages: vec![
                Message::user("what is on screen?").with_jpeg(vec![0xFF, 0xD8, 0xFF, 0xD9]),
                Message::assistant_tool_calls(
                    None,
                    vec![ToolCall {
                        id: "call_1".to_string(),
                        name: "click".to_string(),
                        arguments: json!({"x": 10, "y": 20}),
                    }],
                ),
                Message::tool_result("call_1", "ok"),
            ],
            tools: vec![ToolSpec {
                name: "click".to_string(),
                description: "Click at canonical coordinates".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {"x": {"type": "integer"}, "y": {"type": "integer"}},
                    "required": ["x", "y"]
                }),
                mutates_ui: true,
            }],
            max_output_tokens: Some(512),
        }
    }

    #[test]
    fn builds_chat_request_with_images_tools_and_tool_messages() {
        let body = build_chat_request("gpt-test", &sample_request());
        assert_eq!(body["model"], "gpt-test");
        assert_eq!(body["max_tokens"], 512);
        assert_eq!(body["tool_choice"], "auto");
        let tools = body["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0]["type"], "function");
        assert_eq!(tools[0]["function"]["name"], "click");

        let messages = body["messages"].as_array().unwrap();
        assert_eq!(messages.len(), 4);
        assert_eq!(messages[0]["role"], "system");
        assert_eq!(messages[0]["content"], "You are OpenDive.");

        assert_eq!(messages[1]["role"], "user");
        let parts = messages[1]["content"].as_array().unwrap();
        assert_eq!(
            parts[0],
            json!({"type": "text", "text": "what is on screen?"})
        );
        assert_eq!(parts[1]["type"], "image_url");
        assert_eq!(
            parts[1]["image_url"]["url"],
            "data:image/jpeg;base64,/9j/2Q=="
        );

        assert_eq!(messages[2]["role"], "assistant");
        assert_eq!(messages[2]["content"], Value::Null);
        assert_eq!(messages[2]["tool_calls"][0]["id"], "call_1");
        assert_eq!(
            messages[2]["tool_calls"][0]["function"]["arguments"],
            "{\"x\":10,\"y\":20}"
        );

        assert_eq!(messages[3]["role"], "tool");
        assert_eq!(messages[3]["tool_call_id"], "call_1");
        assert_eq!(messages[3]["content"], "ok");
    }

    #[test]
    fn omits_optional_fields_for_plain_text_requests() {
        let request = TurnRequest {
            model: "gpt-test".to_string(),
            system: String::new(),
            messages: vec![Message::assistant("hi there")],
            tools: Vec::new(),
            max_output_tokens: None,
        };
        let body = build_chat_request("gpt-test", &request);
        assert!(body.get("max_tokens").is_none());
        assert!(body.get("tools").is_none());
        let messages = body["messages"].as_array().unwrap();
        assert_eq!(messages.len(), 1);
        assert_eq!(
            messages[0],
            json!({"role": "assistant", "content": "hi there"})
        );
    }

    #[test]
    fn parses_text_tool_calls_and_usage() {
        let value = json!({
            "choices": [{
                "message": {
                    "role": "assistant",
                    "content": "working",
                    "tool_calls": [
                        {
                            "id": "call_1",
                            "type": "function",
                            "function": {"name": "click", "arguments": "{\"x\":10,\"y\":20}"}
                        },
                        {
                            "id": "call_2",
                            "type": "function",
                            "function": {"name": "done", "arguments": ""}
                        }
                    ]
                }
            }],
            "usage": {
                "prompt_tokens": 100,
                "completion_tokens": 20,
                "prompt_tokens_details": {"image_tokens": 25}
            }
        });
        let response = parse_chat_response(&value).unwrap();
        assert_eq!(response.text.as_deref(), Some("working"));
        assert_eq!(response.tool_calls.len(), 2);
        assert_eq!(response.tool_calls[0].id, "call_1");
        assert_eq!(response.tool_calls[0].name, "click");
        assert_eq!(response.tool_calls[0].arguments, json!({"x": 10, "y": 20}));
        assert_eq!(response.tool_calls[1].name, "done");
        assert_eq!(response.tool_calls[1].arguments, json!({}));
        assert_eq!(response.usage.input_tokens, 100);
        assert_eq!(response.usage.output_tokens, 20);
        assert_eq!(response.usage.image_tokens, 25);
    }

    #[test]
    fn rejects_malformed_responses() {
        assert!(parse_chat_response(&json!({})).is_err());
        assert!(parse_chat_response(&json!({"choices": []})).is_err());
        let bad_args = json!({
            "choices": [{
                "message": {
                    "tool_calls": [{
                        "id": "call_1",
                        "type": "function",
                        "function": {"name": "click", "arguments": "{not json"}
                    }]
                }
            }]
        });
        let error = parse_chat_response(&bad_args).unwrap_err().to_string();
        assert!(error.contains("invalid arguments for tool 'click'"));
    }

    #[tokio::test]
    async fn reports_missing_api_key() {
        let adapter = OpenAiAdapter::with_base_url("http://127.0.0.1:1").without_api_key();
        let mut session = adapter.open_turn("gpt-test").unwrap();
        let error = session.plan(sample_request()).await.unwrap_err();
        assert!(matches!(error, LlmError::MissingKey(_)));
    }

    #[tokio::test]
    async fn sends_request_and_parses_server_response() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buf = vec![0u8; 65536];
            let mut total = 0;
            let request_text = loop {
                let n = socket.read(&mut buf[total..]).await.unwrap();
                if n == 0 {
                    break String::from_utf8_lossy(&buf[..total]).into_owned();
                }
                total += n;
                let text = String::from_utf8_lossy(&buf[..total]);
                if let Some(head_end) = text.find("\r\n\r\n") {
                    let content_length = text[..head_end]
                        .lines()
                        .find_map(|line| {
                            let lower = line.to_ascii_lowercase();
                            lower
                                .strip_prefix("content-length:")
                                .and_then(|value| value.trim().parse::<usize>().ok())
                        })
                        .unwrap_or(0);
                    if total >= head_end + 4 + content_length {
                        break text.into_owned();
                    }
                }
            };
            let body = json!({
                "choices": [{"message": {"role": "assistant", "content": "hello from mock"}}],
                "usage": {"prompt_tokens": 5, "completion_tokens": 3}
            })
            .to_string();
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            socket.write_all(response.as_bytes()).await.unwrap();
            socket.shutdown().await.unwrap();
            request_text
        });

        let adapter =
            OpenAiAdapter::with_base_url(format!("http://{addr}/v1")).with_api_key("test-key");
        let mut session = adapter.open_turn("gpt-test").unwrap();
        let response = session.plan(sample_request()).await.unwrap();
        let request_text = server.await.unwrap();

        assert_eq!(response.text.as_deref(), Some("hello from mock"));
        assert_eq!(response.usage.input_tokens, 5);
        assert_eq!(response.usage.output_tokens, 3);
        assert!(request_text.starts_with("POST /v1/chat/completions HTTP/1.1"));
        let lower = request_text.to_ascii_lowercase();
        assert!(lower.contains("authorization: bearer test-key"));
        assert!(request_text.contains("\"model\":\"gpt-test\""));
        assert!(request_text.contains("data:image/jpeg;base64,/9j/2Q=="));
    }
}
