//! `--demo`: fictional agents following a ~16 s script, fed through the same logic as real Herdr data.
//! Used for the README GIF and to try the island without Herdr.
use crate::island::{Agent, Status};
use Status::*;

fn agent(id: &str, kind: &str, title: &str, s: Status) -> Agent {
    Agent {
        pane_id: format!("demo:{id}"),
        agent: Some(kind.into()),
        agent_status: s,
        terminal_title_stripped: Some(title.into()),
        cwd: Some(format!(r"C:\code\{id}")),
        focused: false,
    }
}

fn agents(claude: Status, codex: Status, copilot: Status, opencode: Status) -> Vec<Agent> {
    vec![
        agent("auth", "claude", "Refactor auth module", claude),
        agent("tests", "codex", "Write unit tests", codex),
        agent("web", "copilot", "Fix CSS layout", copilot),
        agent("docs", "opencode", "Update docs", opencode),
    ]
}

/// (milliseconds from the start of the loop, agents at that moment)
pub fn script() -> Vec<(u64, Vec<Agent>)> {
    vec![
        (0, agents(Working, Working, Working, Idle)),
        (6_000, agents(Blocked, Working, Working, Idle)), // the island pops open, Claude opens its eyes
        (9_000, agents(Working, Working, Working, Idle)), // answered
        (11_000, agents(Working, Done, Working, Idle)),   // green bounce
        (14_000, agents(Working, Idle, Idle, Idle)),
    ]
}

pub const LOOP_MS: u64 = 16_000;

#[cfg(test)]
mod tests {
    use crate::island::{Model, Transition};

    #[test]
    fn script_shows_blocked_and_done_and_loops_cleanly() {
        let mut m = Model::default();
        let mut seen = vec![];
        for round in 0..2 {
            for (t, a) in super::script() {
                seen.extend(m.update(Ok(a), round * super::LOOP_MS + t).transitions);
            }
        }
        assert_eq!(seen.iter().filter(|t| matches!(t, Transition::Blocked(_))).count(), 2);
        assert_eq!(seen.iter().filter(|t| matches!(t, Transition::Done(_))).count(), 2);
        assert!(super::script().windows(2).all(|w| w[0].0 < w[1].0 && w[1].0 < super::LOOP_MS));
    }
}
