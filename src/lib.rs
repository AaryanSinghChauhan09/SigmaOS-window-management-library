// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-window-management-library — declarative window placement rules.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleError {
    EmptyId,
    Duplicate(String),
    NotFound(String),
}

impl fmt::Display for RuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyId => write!(f, "rule id must not be empty"),
            Self::Duplicate(id) => write!(f, "duplicate rule: {id}"),
            Self::NotFound(id) => write!(f, "rule not found: {id}"),
        }
    }
}

impl std::error::Error for RuleError {}

/// Where a matched window should go.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Placement {
    pub workspace: Option<u32>,
    pub floating: Option<bool>,
    pub layout: Option<String>,
}

/// A window matching rule: class/title globs -> placement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindowRule {
    pub id: String,
    /// Substring match on window class (e.g. "firefox").
    pub class_match: String,
    /// Optional substring match on title.
    pub title_match: Option<String>,
    pub placement: Placement,
    /// Higher priority wins when multiple rules match.
    pub priority: i32,
}

impl WindowRule {
    pub fn new(id: impl Into<String>, class_match: impl Into<String>) -> Result<Self, RuleError> {
        let id = id.into();
        if id.trim().is_empty() {
            return Err(RuleError::EmptyId);
        }
        Ok(Self {
            id,
            class_match: class_match.into(),
            title_match: None,
            placement: Placement {
                workspace: None,
                floating: None,
                layout: None,
            },
            priority: 0,
        })
    }

    /// Does this rule match a window with the given class/title?
    pub fn matches(&self, class: &str, title: &str) -> bool {
        if !class
            .to_lowercase()
            .contains(&self.class_match.to_lowercase())
        {
            return false;
        }
        match &self.title_match {
            Some(t) => title.to_lowercase().contains(&t.to_lowercase()),
            None => true,
        }
    }
}

/// Ordered rule engine: first match by descending priority wins.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct RuleEngine {
    rules: BTreeMap<String, WindowRule>,
}

impl RuleEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, rule: WindowRule) -> Result<(), RuleError> {
        if self.rules.contains_key(&rule.id) {
            return Err(RuleError::Duplicate(rule.id));
        }
        self.rules.insert(rule.id.clone(), rule);
        Ok(())
    }

    pub fn get(&self, id: &str) -> Result<&WindowRule, RuleError> {
        self.rules
            .get(id)
            .ok_or_else(|| RuleError::NotFound(id.to_string()))
    }

    pub fn remove(&mut self, id: &str) -> Result<WindowRule, RuleError> {
        self.rules
            .remove(id)
            .ok_or_else(|| RuleError::NotFound(id.to_string()))
    }

    /// Best matching rule for a window, or None.
    pub fn match_window(&self, class: &str, title: &str) -> Option<&WindowRule> {
        self.rules
            .values()
            .filter(|r| r.matches(class, title))
            .max_by_key(|r| r.priority)
    }

    pub fn ids(&self) -> Vec<&str> {
        self.rules.keys().map(String::as_str).collect()
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_match_by_class_aaa() {
        let mut e = RuleEngine::new();
        let mut r = WindowRule::new("firefox-ws2", "firefox").unwrap();
        r.placement.workspace = Some(2);
        e.add(r).unwrap();
        let m = e.match_window("firefox", "GitHub").unwrap();
        assert_eq!(m.id, "firefox-ws2");
        assert_eq!(m.placement.workspace, Some(2));
    }

    #[test]
    fn test_title_match_aaa() {
        let mut e = RuleEngine::new();
        let mut r = WindowRule::new("docs", "libreoffice").unwrap();
        r.title_match = Some("untitled".into());
        e.add(r).unwrap();
        assert!(e.match_window("libreoffice", "Untitled 1").is_some());
        assert!(e.match_window("libreoffice", "budget.ods").is_none());
    }

    #[test]
    fn test_priority_wins_aaa() {
        let mut e = RuleEngine::new();
        let low = WindowRule::new("low", "term").unwrap();
        let mut high = WindowRule::new("high", "terminal").unwrap();
        high.priority = 10;
        high.placement.floating = Some(true);
        e.add(low).unwrap();
        e.add(high).unwrap();
        let m = e.match_window("xfce4-terminal", "bash").unwrap();
        assert_eq!(m.id, "high");
    }

    #[test]
    fn test_no_match_aaa() {
        let e = RuleEngine::new();
        assert!(e.match_window("firefox", "x").is_none());
    }

    #[test]
    fn test_duplicate_and_notfound_aaa() {
        let mut e = RuleEngine::new();
        let r = WindowRule::new("a", "x").unwrap();
        e.add(r.clone()).unwrap();
        assert_eq!(e.add(r).unwrap_err(), RuleError::Duplicate("a".into()));
        assert_eq!(
            e.remove("zzz").unwrap_err(),
            RuleError::NotFound("zzz".into())
        );
    }
}
