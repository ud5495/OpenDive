//! Capability-aware model selection and fallback.
//!
//! Logical profiles in `config/models.yaml` point at a model key. The router
//! prefers the profile's model, then the default profile's model, then the
//! fallback chain, skipping models that lack a required capability (for
//! example, a vision task never selects a text-only model).

use crate::config::ModelsConfig;
use crate::llm::base::Capability;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    Turn,
    Realtime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    pub profile: String,
    pub model_key: String,
    pub adapter: String,
    pub transport: Transport,
}

pub struct ModelRouter {
    models: ModelsConfig,
}

impl ModelRouter {
    pub fn new(models: ModelsConfig) -> Self {
        Self { models }
    }

    pub fn models(&self) -> &ModelsConfig {
        &self.models
    }

    /// Candidate model keys in priority order, de-duplicated.
    fn candidates(&self, profile: &str) -> Vec<String> {
        let mut keys: Vec<String> = Vec::new();
        let push = |key: &str, keys: &mut Vec<String>| {
            if !key.is_empty() && !keys.iter().any(|k| k == key) {
                keys.push(key.to_string());
            }
        };
        if let Some(p) = self.models.profiles.get(profile) {
            push(&p.model, &mut keys);
        }
        if let Some(p) = self.models.profiles.get(&self.models.default_profile) {
            push(&p.model, &mut keys);
        }
        for key in &self.models.fallback_chain {
            push(key, &mut keys);
        }
        // Any remaining models in deterministic order so a partially edited
        // config still finds a compatible model.
        let mut rest: Vec<&String> = self.models.models.keys().collect();
        rest.sort();
        for key in rest {
            push(key, &mut keys);
        }
        keys
    }

    /// Select a compatible model. Returns `None` if no configured model
    /// satisfies every required capability.
    pub fn select(
        &self,
        profile: &str,
        required: &[Capability],
        prefer_realtime: bool,
    ) -> Option<Selection> {
        for key in self.candidates(profile) {
            let Some(spec) = self.models.models.get(&key) else {
                continue;
            };
            let caps = parse_capabilities(&spec.capabilities);
            if !required.iter().all(|req| caps.contains(req)) {
                continue;
            }
            let supports_realtime =
                caps.contains(&Capability::Realtime) && spec.transport != "turn";
            let transport = if prefer_realtime && supports_realtime {
                Transport::Realtime
            } else {
                Transport::Turn
            };
            return Some(Selection {
                profile: profile.to_string(),
                model_key: key,
                adapter: spec.adapter.clone(),
                transport,
            });
        }
        None
    }

    /// Resolve the provider model ID, expanding `${VAR}` placeholders.
    /// Returns `None` if a referenced environment variable is unset.
    pub fn provider_model(&self, key: &str) -> Option<String> {
        let spec = self.models.models.get(key)?;
        expand_env(&spec.provider_model, |name| std::env::var(name).ok())
    }
}

pub fn parse_capabilities(names: &[String]) -> Vec<Capability> {
    names
        .iter()
        .filter_map(|name| Capability::from_name(name))
        .collect()
}

/// Expand `${VAR}` placeholders using `lookup`. Returns `None` if any
/// placeholder is unclosed or resolves to an unset/empty value.
pub fn expand_env(template: &str, lookup: impl Fn(&str) -> Option<String>) -> Option<String> {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find("${") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let end = after.find('}')?;
        let name = &after[..end];
        let value = lookup(name).filter(|v| !v.is_empty())?;
        out.push_str(&value);
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{ModelSpec, Profile};
    use std::collections::HashMap;

    fn spec(adapter: &str, caps: &[&str], transport: &str) -> ModelSpec {
        ModelSpec {
            adapter: adapter.to_string(),
            provider_model: "${MODEL_ID}".to_string(),
            api_key_env: None,
            base_url: None,
            transport: transport.to_string(),
            capabilities: caps.iter().map(|s| s.to_string()).collect(),
            latency_tier: None,
        }
    }

    fn router() -> ModelRouter {
        let mut models = HashMap::new();
        models.insert(
            "text-only".to_string(),
            spec("openai", &["tools", "streaming"], "auto"),
        );
        models.insert(
            "vision-turn".to_string(),
            spec("anthropic", &["vision", "tools", "streaming"], "turn"),
        );
        models.insert(
            "vision-live".to_string(),
            spec(
                "google",
                &["vision", "tools", "realtime", "native_audio"],
                "auto",
            ),
        );
        let mut profiles = HashMap::new();
        profiles.insert(
            "default".to_string(),
            Profile {
                model: "text-only".to_string(),
            },
        );
        profiles.insert(
            "fastest".to_string(),
            Profile {
                model: "vision-live".to_string(),
            },
        );
        ModelRouter::new(ModelsConfig {
            default_profile: "default".to_string(),
            profiles,
            models,
            fallback_chain: vec!["vision-turn".to_string(), "vision-live".to_string()],
            pricing: HashMap::new(),
        })
    }

    #[test]
    fn skips_incompatible_model_for_vision_tasks() {
        let r = router();
        let sel = r
            .select("default", &[Capability::Vision, Capability::Tools], false)
            .unwrap();
        assert_eq!(sel.model_key, "vision-turn");
        assert_eq!(sel.adapter, "anthropic");
        assert_eq!(sel.transport, Transport::Turn);
    }

    #[test]
    fn prefers_realtime_when_requested_and_available() {
        let r = router();
        let sel = r
            .select("fastest", &[Capability::Vision, Capability::Tools], true)
            .unwrap();
        assert_eq!(sel.model_key, "vision-live");
        assert_eq!(sel.transport, Transport::Realtime);

        let turn_only = r
            .select("default", &[Capability::Vision, Capability::Tools], true)
            .unwrap();
        assert_eq!(turn_only.model_key, "vision-turn");
        assert_eq!(turn_only.transport, Transport::Turn);
    }

    #[test]
    fn returns_none_when_no_model_has_required_capability() {
        let r = ModelRouter::new(ModelsConfig {
            default_profile: "default".to_string(),
            profiles: HashMap::from([(
                "default".to_string(),
                Profile {
                    model: "text-only".to_string(),
                },
            )]),
            models: HashMap::from([(
                "text-only".to_string(),
                spec("openai", &["tools", "streaming"], "auto"),
            )]),
            fallback_chain: Vec::new(),
            pricing: HashMap::new(),
        });
        assert!(r
            .select(
                "default",
                &[Capability::Vision, Capability::NativeAudio],
                false
            )
            .is_none());
        assert!(r.select("default", &[Capability::Tools], false).is_some());
    }

    #[test]
    fn expands_env_placeholders() {
        assert_eq!(
            expand_env("prefix-${A}-${B}", |name| match name {
                "A" => Some("one".to_string()),
                "B" => Some("two".to_string()),
                _ => None,
            }),
            Some("prefix-one-two".to_string())
        );
        assert_eq!(expand_env("${MISSING}", |_| None), None);
        assert_eq!(expand_env("literal", |_| None), Some("literal".to_string()));
        assert_eq!(expand_env("${UNCLOSED", |_| Some("x".to_string())), None);
    }
}
