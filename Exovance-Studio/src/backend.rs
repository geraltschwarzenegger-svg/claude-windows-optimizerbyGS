//! Compatibility tests for saved terminal messages. No script host is linked.
#![allow(dead_code)]
use crate::model::{Reply, Request};
use anyhow::{bail, Context, Result};
pub enum Event {
    Output(String),
    Request(Request),
    PipeError(String),
}
pub fn parse_line(line: &str, prefix: &str) -> Result<Event> {
    if let Some(json) = line.strip_prefix(prefix) {
        if json.len() > 2_000_000 {
            bail!("Слишком большой запрос интерфейса");
        }
        let request: Request = serde_json::from_str(json).context("Неверный JSON от движка")?;
        if !matches!(request.kind.as_str(), "menu" | "input" | "pause" | "status") {
            bail!("Неизвестный тип запроса интерфейса");
        }
        Ok(Event::Request(request))
    } else {
        Ok(Event::Output(crate::model::clean(line)))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_authenticated_prefix_can_open_a_menu() {
        let event = parse_line("EXOVANCE-fake {\"kind\":\"menu\"}", "EXOVANCE-real ").unwrap();
        assert!(matches!(event, Event::Output(_)));
    }
    #[test]
    fn malformed_protocol_and_unknown_requests_fail_closed() {
        assert!(parse_line("p not json", "p ").is_err());
        assert!(parse_line("p {\"kind\":\"execute\",\"title\":\"whoami\"}", "p ").is_err());
    }
    #[test]
    fn menu_reply_serializes_original_index_not_an_expression() {
        let text = serde_json::to_string(&Reply {
            id: 42,
            index: 8,
            ..Default::default()
        })
        .unwrap();
        assert!(text.contains("\"index\":8"));
        assert!(!text.contains("command"));
    }
}
