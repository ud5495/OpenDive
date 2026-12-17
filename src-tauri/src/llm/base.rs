//! Shared normalized message, tool and usage types for model adapters.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    Vision,
    Tools,
    Streaming,
    Realtime,
    NativeAudio,
}

impl Capability {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "vision" => Some(Capability::Vision),
            "tools" => Some(Capability::Tools),
            "streaming" => Some(Capability::Streaming),
            "realtime" => Some(Capability::Realtime),
            "native_audio" => Some(Capability::NativeAudio),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Capability::Vision => "vision",
            Capability::Tools => "tools",
            Capability::Streaming => "streaming",
            Capability::Realtime => "realtime",
            Capability::NativeAudio => "native_audio",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImagePart {
    pub mime: String,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ContentPart {
    Text(String),
    Image(ImagePart),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub role: Role,
    pub content: Vec<ContentPart>,
    /// Set on [`Role::Tool`] messages to correlate with a [`ToolCall`] id.
    pub tool_call_id: Option<String>,
    /// Tool calls requested by an assistant message.
    pub tool_calls: Vec<ToolCall>,
}

impl Message {
    pub fn text(role: Role, text: impl Into<String>) -> Self {
        Self {
            role,
            content: vec![ContentPart::Text(text.into())],
            tool_call_id: None,
            tool_calls: Vec::new(),
        }
    }

    pub fn system(text: impl Into<String>) -> Self {
        Self::text(Role::System, text)
    }

    pub fn user(text: impl Into<String>) -> Self {
        Self::text(Role::User, text)
    }

    pub fn assistant(text: impl Into<String>) -> Self {
        Self::text(Role::Assistant, text)
    }

    /// Result of a tool call, returned to the model as a `tool` message.
    pub fn tool_result(tool_call_id: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            role: Role::Tool,
            content: vec![ContentPart::Text(content.into())],
            tool_call_id: Some(tool_call_id.into()),
            tool_calls: Vec::new(),
        }
    }

    /// Assistant message carrying tool calls (with optional accompanying text).
    pub fn assistant_tool_calls(text: Option<&str>, tool_calls: Vec<ToolCall>) -> Self {
        let mut content = Vec::new();
        if let Some(text) = text {
            content.push(ContentPart::Text(text.to_string()));
        }
        Self {
            role: Role::Assistant,
            content,
            tool_call_id: None,
            tool_calls,
        }
    }

    pub fn with_jpeg(mut self, jpeg: Vec<u8>) -> Self {
        self.content.push(ContentPart::Image(ImagePart {
            mime: "image/jpeg".to_string(),
            data: jpeg,
        }));
        self
    }
}

/// A fully assembled tool call. Partial JSON is never wrapped in this type.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    pub parameters: Value,
    pub mutates_ui: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Usage {
    pub input_tokens: u32,
    pub output_tokens: u32,
    pub image_tokens: u32,
    pub cost_usd: f64,
}

impl Usage {
    pub fn total_tokens(&self) -> u32 {
        self.input_tokens
            .saturating_add(self.output_tokens)
            .saturating_add(self.image_tokens)
    }

    pub fn add(&mut self, other: &Usage) {
        self.input_tokens = self.input_tokens.saturating_add(other.input_tokens);
        self.output_tokens = self.output_tokens.saturating_add(other.output_tokens);
        self.image_tokens = self.image_tokens.saturating_add(other.image_tokens);
        self.cost_usd += other.cost_usd;
    }
}

/// Normalized tool schema (see `docs/api/tools.md`). Provider adapters map
/// this to their native function/tool-calling format.
pub fn tool_catalog() -> Value {
    json!({
        "tools": [
            {"name": "click", "params": {"x": "int", "y": "int", "button": "left|right|middle", "count": "1|2"}, "mutates_ui": true},
            {"name": "click_element", "params": {"role": "string", "name": "string", "window": "string", "index": "int?"}, "mutates_ui": true},
            {"name": "drag", "params": {"from_x": "int", "from_y": "int", "to_x": "int", "to_y": "int", "duration_ms": "int?"}, "mutates_ui": true},
            {"name": "type", "params": {"text": "string"}, "mutates_ui": true},
            {"name": "key", "params": {"combo": "string"}, "mutates_ui": true},
            {"name": "scroll", "params": {"x": "int", "y": "int", "dy": "int", "dx": "int?"}, "mutates_ui": true},
            {"name": "scroll_element", "params": {"role": "string", "name": "string", "window": "string"}, "mutates_ui": true},
            {"name": "launch_app", "params": {"app": "string", "args": "[string]?"}, "mutates_ui": true},
            {"name": "shell", "params": {"command": "string", "shell": "powershell|bash|zsh", "timeout_ms": "int?"}, "mutates_ui": false},
            {"name": "browser", "params": {"action": "goto|click|read|fill|wait", "url": "string?", "selector": "string?", "value": "string?", "timeout_ms": "int?"}, "mutates_ui": true},
            {"name": "uia", "params": {"action": "list_windows|find|invoke|read|set_text|focus", "window": "string?", "role": "string?", "name": "string?", "element_id": "string?", "text": "string?"}, "mutates_ui": true},
            {"name": "file", "params": {"action": "move|copy|delete|rename", "src": "string", "dst": "string?"}, "mutates_ui": false},
            {"name": "clipboard", "params": {"action": "read|write", "text": "string?"}, "mutates_ui": false},
            {"name": "wait", "params": {"ms": "int"}, "mutates_ui": false},
            {"name": "wait_until", "params": {"condition": "element|window_title|text", "role": "string?", "name": "string?", "window": "string?", "value": "string?", "timeout_ms": "int?"}, "mutates_ui": false},
            {"name": "ocr", "params": {"x": "int", "y": "int", "w": "int", "h": "int"}, "mutates_ui": false},
            {"name": "ask_user", "params": {"question": "string"}, "mutates_ui": false},
            {"name": "done", "params": {"summary": "string"}, "mutates_ui": false}
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_covers_documented_tools_and_flags() {
        let catalog = tool_catalog();
        let tools = catalog["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 18);
        let find = |name: &str| tools.iter().find(|t| t["name"] == name).unwrap();
        assert_eq!(find("click")["mutates_ui"], true);
        assert_eq!(find("shell")["mutates_ui"], false);
        assert_eq!(find("done")["mutates_ui"], false);
        assert_eq!(find("click")["params"]["button"], "left|right|middle");
    }

    #[test]
    fn capability_names_round_trip() {
        for cap in [
            Capability::Vision,
            Capability::Tools,
            Capability::Streaming,
            Capability::Realtime,
            Capability::NativeAudio,
        ] {
            assert_eq!(Capability::from_name(cap.as_str()), Some(cap));
        }
        assert_eq!(Capability::from_name("telepathy"), None);
    }

    #[test]
    fn message_helpers_and_usage() {
        let msg = Message::user("look").with_jpeg(vec![1, 2, 3]);
        assert_eq!(msg.role, Role::User);
        assert_eq!(msg.content.len(), 2);
        let mut total = Usage::default();
        total.add(&Usage {
            input_tokens: 10,
            output_tokens: 5,
            image_tokens: 3,
            cost_usd: 0.01,
        });
        assert_eq!(total.total_tokens(), 18);
        assert!((total.cost_usd - 0.01).abs() < f64::EPSILON);
    }
}
