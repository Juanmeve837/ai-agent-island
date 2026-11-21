//! Lógica pura: snapshot anterior + nuevo -> transiciones y estado de la UI. Sin E/S.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Idle,
    Working,
    Blocked,
    Done,
    #[serde(other)]
    Unknown,
}

impl Status {
    /// Menor = más urgente.
    fn urgency(self) -> u8 {
        match self {
            Status::Blocked => 0,
            Status::Done => 1,
            Status::Working => 2,
            Status::Unknown => 3,
            Status::Idle => 4,
        }
    }
}

#[derive(Deserialize, Clone, Debug)]
pub struct Agent {
    pub pane_id: String,
    #[serde(default)]
    pub agent: Option<String>,
    pub agent_status: Status,
    #[serde(default)]
    pub terminal_title_stripped: Option<String>,
    #[serde(default)]
    pub cwd: Option<String>,
    #[serde(default)]
    pub focused: bool,
}

/// Acepta la respuesta completa de `session.snapshot` / `herdr api snapshot`.
pub fn parse_snapshot(json: &str) -> Result<Vec<Agent>, String> {
    #[derive(Deserialize)]
    struct Resp { result: R }
    #[derive(Deserialize)]
    struct R { snapshot: S }
    #[derive(Deserialize)]
    struct S { #[serde(default)] agents: Vec<Agent> }
    serde_json::from_str::<Resp>(json)
        .map(|r| r.result.snapshot.agents)
        .map_err(|e| e.to_string())
}

#[derive(Serialize, Clone, PartialEq, Debug)]
#[serde(tag = "kind", content = "pane_id", rename_all = "lowercase")]
pub enum Transition {
    Blocked(String),
    Done(String),
}

#[derive(Serialize, Clone, Debug)]
pub struct Row {
    pub pane_id: String,
    pub agent: String,
    pub status: Status,
    pub title: String,
    pub folder: String,
    pub since_ms: u64,
    pub focused: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct Ui {
    pub online: bool,
    pub rows: Vec<Row>,
    pub summary: String,
    /// Hay algún agente blocked: expandida y latiendo en ámbar.
    pub attention: bool,
    pub transitions: Vec<Transition>,
}

#[derive(Default)]
pub struct Model {
    /// pane_id -> (estado, desde cuándo). None = Herdr caído o aún sin datos.
    known: Option<HashMap<String, (Status, u64)>>,
}

fn folder(cwd: &str) -> String {
    cwd.trim_end_matches(['\\', '/'])
        .rsplit(['\\', '/'])
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or(cwd)
        .to_string()
}

fn summary(rows: &[Row]) -> String {
    if rows.is_empty() {
        return "Sin agentes".into();
    }
    if let Some(b) = rows.iter().find(|r| r.status == Status::Blocked) {
        return format!("✋ {}", if b.title.is_empty() { &b.agent } else { &b.title });
    }
    [(Status::Working, "⚙"), (Status::Blocked, "✋"), (Status::Done, "✓"), (Status::Unknown, "?"), (Status::Idle, "○")]
        .iter()
        .filter_map(|(s, icon)| {
            let n = rows.iter().filter(|r| r.status == *s).count();
            (n > 0).then(|| format!("{n} {icon}"))
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

impl Model {
    pub fn update(&mut self, input: Result<Vec<Agent>, String>, now_ms: u64) -> Ui {
        let agents = match input {
            Ok(a) => a,
            Err(_) => {
                self.known = None;
                return Ui { online: false, rows: vec![], summary: "Herdr apagado".into(), attention: false, transitions: vec![] };
            }
        };
        // Tras arrancar o reconectar no hay "antes": nada rebota, el estado se pinta tal cual.
        let prev = self.known.take();
        let mut next = HashMap::new();
        let mut transitions = vec![];
        let mut rows: Vec<Row> = agents
            .into_iter()
            .map(|a| {
                let since = match prev.as_ref().map(|p| p.get(&a.pane_id)) {
                    Some(Some((s, t))) if *s == a.agent_status => *t,
                    Some(_) => {
                        match a.agent_status {
                            Status::Blocked => transitions.push(Transition::Blocked(a.pane_id.clone())),
                            Status::Done => transitions.push(Transition::Done(a.pane_id.clone())),
                            _ => {}
                        }
                        now_ms
                    }
                    None => now_ms,
                };
                next.insert(a.pane_id.clone(), (a.agent_status, since));
                Row {
                    folder: a.cwd.as_deref().map(folder).unwrap_or_default(),
                    title: a.terminal_title_stripped.unwrap_or_default(),
                    agent: a.agent.unwrap_or_else(|| "?".into()),
                    status: a.agent_status,
                    since_ms: since,
                    focused: a.focused,
                    pane_id: a.pane_id,
                }
            })
            .collect();
        rows.sort_by_key(|r| r.status.urgency()); // estable: conserva el orden de Herdr dentro de cada estado
        self.known = Some(next);
        Ui {
            online: true,
            attention: rows.iter().any(|r| r.status == Status::Blocked),
            summary: summary(&rows),
            rows,
            transitions,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(id: &str, s: Status) -> Agent {
        Agent { pane_id: id.into(), agent: Some("claude".into()), agent_status: s, terminal_title_stripped: Some(format!("tarea {id}")), cwd: Some(r"D:\proj\app".into()), focused: false }
    }
    fn up(m: &mut Model, v: Vec<Agent>, t: u64) -> Ui { m.update(Ok(v), t) }
    use Status::*;

    #[test] // 1
    fn parses_example_snapshot() {
        let v = parse_snapshot(include_str!("../fixtures/example_snapshot.json")).unwrap();
        assert!(!v.is_empty());
        let v = parse_snapshot(r#"{"result":{"snapshot":{"agents":[{"pane_id":"w:p","agent_status":"rare_new_state"}]}}}"#).unwrap();
        assert_eq!(v[0].agent_status, Unknown);
        assert!(v[0].agent.is_none());
        assert!(parse_snapshot("{}").is_err());
    }

    #[test] // 2
    fn first_snapshot_counts_without_transitions() {
        let ui = up(&mut Model::default(), vec![a("1", Working), a("2", Working), a("3", Done), a("4", Idle)], 0);
        assert!(ui.transitions.is_empty());
        assert_eq!(ui.summary, "2 ⚙ · 1 ✓ · 1 ○");
    }

    #[test] // 3
    fn working_to_blocked_expands_and_pulses() {
        let mut m = Model::default();
        up(&mut m, vec![a("1", Working)], 0);
        let ui = up(&mut m, vec![a("1", Blocked)], 10);
        assert_eq!(ui.transitions, vec![Transition::Blocked("1".into())]);
        assert!(ui.attention);
    }

    #[test] // 4
    fn staying_blocked_keeps_pulse_without_new_event() {
        let mut m = Model::default();
        up(&mut m, vec![a("1", Working)], 0);
        up(&mut m, vec![a("1", Blocked)], 10);
        let ui = up(&mut m, vec![a("1", Blocked)], 20);
        assert!(ui.transitions.is_empty());
        assert!(ui.attention);
    }

    #[test] // 5
    fn attended_blocked_stops_pulse() {
        let mut m = Model::default();
        up(&mut m, vec![a("1", Blocked), a("2", Blocked)], 0);
        let ui = up(&mut m, vec![a("1", Working), a("2", Blocked)], 10);
        assert!(ui.attention, "queda otro blocked");
        let ui = up(&mut m, vec![a("1", Working), a("2", Idle)], 20);
        assert!(!ui.attention);
        assert!(ui.transitions.is_empty());
    }

    #[test] // 6
    fn working_to_done_bounces_once() {
        let mut m = Model::default();
        up(&mut m, vec![a("1", Working)], 0);
        assert_eq!(up(&mut m, vec![a("1", Done)], 10).transitions, vec![Transition::Done("1".into())]);
        assert!(up(&mut m, vec![a("1", Done)], 20).transitions.is_empty());
    }

    #[test] // 7
    fn done_to_idle_is_quiet() {
        let mut m = Model::default();
        up(&mut m, vec![a("1", Done)], 0);
        let ui = up(&mut m, vec![a("1", Idle)], 10);
        assert!(ui.transitions.is_empty());
        assert!(!ui.attention);
    }

    #[test] // 8
    fn unknown_is_not_done() {
        let mut m = Model::default();
        up(&mut m, vec![a("1", Working), a("2", Working)], 0);
        let ui = up(&mut m, vec![a("1", Unknown), a("2", Working)], 10);
        assert!(ui.transitions.is_empty());
        assert_eq!(ui.summary, "1 ⚙ · 1 ?");
    }

    #[test] // 9
    fn appearing_working_agent_joins_quietly() {
        let mut m = Model::default();
        up(&mut m, vec![a("1", Idle)], 0);
        let ui = up(&mut m, vec![a("1", Idle), a("2", Working)], 10);
        assert!(ui.transitions.is_empty());
        assert_eq!(ui.rows.len(), 2);
    }

    #[test] // 10
    fn appearing_blocked_agent_expands() {
        let mut m = Model::default();
        up(&mut m, vec![], 0);
        let ui = up(&mut m, vec![a("9", Blocked)], 10);
        assert_eq!(ui.transitions, vec![Transition::Blocked("9".into())]);
        assert!(ui.attention);
    }

    #[test] // 11
    fn disappearing_blocked_agent_stops_pulse() {
        let mut m = Model::default();
        up(&mut m, vec![a("1", Blocked), a("2", Working)], 0);
        let ui = up(&mut m, vec![a("2", Working)], 10);
        assert!(!ui.attention);
        assert_eq!(ui.summary, "1 ⚙");
    }

    #[test] // 12
    fn herdr_down_shows_offline() {
        let mut m = Model::default();
        up(&mut m, vec![a("1", Working)], 0);
        let ui = m.update(Err("pipe".into()), 10);
        assert!(!ui.online);
        assert!(ui.rows.is_empty());
        assert_eq!(ui.summary, "Herdr apagado");
    }

    #[test] // 13
    fn reconnect_does_not_bounce_old_done_but_pulses_blocked() {
        let mut m = Model::default();
        up(&mut m, vec![a("1", Working), a("2", Working)], 0);
        m.update(Err("pipe".into()), 10);
        let ui = up(&mut m, vec![a("1", Done), a("2", Blocked)], 20);
        assert!(ui.transitions.is_empty());
        assert!(ui.attention);
    }

    #[test] // 14
    fn time_in_state_kept_until_change() {
        let mut m = Model::default();
        up(&mut m, vec![a("1", Working)], 100);
        assert_eq!(up(&mut m, vec![a("1", Working)], 500).rows[0].since_ms, 100);
        assert_eq!(up(&mut m, vec![a("1", Done)], 900).rows[0].since_ms, 900);
    }

    #[test] // 15
    fn summary_prefers_blocked_title_and_rows_sorted_by_urgency() {
        let ui = up(&mut Model::default(), vec![a("1", Idle), a("2", Working), a("3", Blocked), a("4", Done)], 0);
        assert_eq!(ui.summary, "✋ tarea 3");
        let order: Vec<_> = ui.rows.iter().map(|r| r.pane_id.as_str()).collect();
        assert_eq!(order, ["3", "4", "2", "1"]);
        assert_eq!(ui.rows[0].folder, "app");
        assert_eq!(folder(r"D:\"), "D:");
        assert_eq!(up(&mut Model::default(), vec![], 0).summary, "Sin agentes");
        let mut untitled = a("5", Blocked);
        untitled.terminal_title_stripped = None;
        untitled.agent = Some("opencode".into());
        assert_eq!(up(&mut Model::default(), vec![untitled], 0).summary, "✋ opencode");
    }
}
