use std::collections::BTreeSet;

use rgui_window::{can_transition, transition, ErrorCategory, LifecycleState};

const ALL_STATES: [LifecycleState; 6] = [
    LifecycleState::Starting,
    LifecycleState::Running,
    LifecycleState::CloseRequested,
    LifecycleState::Stopping,
    LifecycleState::Stopped,
    LifecycleState::Failed,
];

fn legal_edges() -> BTreeSet<(LifecycleState, LifecycleState)> {
    [
        (LifecycleState::Starting, LifecycleState::Running),
        (LifecycleState::Starting, LifecycleState::CloseRequested),
        (LifecycleState::Starting, LifecycleState::Failed),
        (LifecycleState::Running, LifecycleState::CloseRequested),
        (LifecycleState::Running, LifecycleState::Failed),
        (LifecycleState::CloseRequested, LifecycleState::Stopping),
        (LifecycleState::CloseRequested, LifecycleState::Failed),
        (LifecycleState::Stopping, LifecycleState::Stopped),
        (LifecycleState::Stopping, LifecycleState::Failed),
    ]
    .into_iter()
    .collect()
}

#[test]
fn transition_table_accepts_exactly_the_specified_edges() {
    let legal = legal_edges();
    for from in ALL_STATES {
        for to in ALL_STATES {
            assert_eq!(
                can_transition(from, to),
                legal.contains(&(from, to)),
                "unexpected transition result for {from:?} -> {to:?}"
            );
            match transition(from, to) {
                Ok(state) => {
                    assert!(legal.contains(&(from, to)));
                    assert_eq!(state, to);
                }
                Err(error) => {
                    assert!(!legal.contains(&(from, to)));
                    assert_eq!(error.category, ErrorCategory::InvalidTransition);
                }
            }
        }
    }
}

#[test]
fn forbidden_shortcuts_never_transition() {
    for (from, to) in [
        (LifecycleState::Running, LifecycleState::Stopping),
        (LifecycleState::Running, LifecycleState::Stopped),
        (LifecycleState::Starting, LifecycleState::Stopping),
        (LifecycleState::Starting, LifecycleState::Stopped),
        (LifecycleState::CloseRequested, LifecycleState::Stopped),
        (LifecycleState::Stopped, LifecycleState::Running),
        (LifecycleState::Stopped, LifecycleState::Stopping),
        (LifecycleState::Failed, LifecycleState::Starting),
    ] {
        assert!(!can_transition(from, to));
        let error = transition(from, to).expect_err("shortcut must be rejected");
        assert_eq!(error.category, ErrorCategory::InvalidTransition);
    }
}

#[test]
fn terminal_states_are_irrevocable() {
    for state in ALL_STATES {
        assert_eq!(
            state.is_terminal(),
            matches!(state, LifecycleState::Stopped | LifecycleState::Failed)
        );
    }
    for terminal in [LifecycleState::Stopped, LifecycleState::Failed] {
        for target in ALL_STATES {
            assert!(!can_transition(terminal, target));
            assert_eq!(
                transition(terminal, target)
                    .expect_err("terminal state must not transition")
                    .category,
                ErrorCategory::InvalidTransition
            );
        }
    }
}
