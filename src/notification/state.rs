#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum CloseReason {
    UserDismissed,
    DurationExpired,
    Programmatic,
    ApplicationShutdown,
    Replaced,
}

#[derive(PartialEq, Eq)]
pub enum StateError {
    InvalidTransition { from: State, to: State },
}

impl std::fmt::Display for StateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StateError::InvalidTransition { from, to } => {
                write!(f, "Invalid notification state transition {from} to {to}")
            }
        }
    }
}

impl std::fmt::Debug for StateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StateError::InvalidTransition { from, to } => {
                write!(
                    f,
                    "Invalid notification state transition {from:?} to {to:?}"
                )
            }
        }
    }
}

impl std::error::Error for StateError {}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
pub enum State {
    #[default]
    Pending,
    Showing,
    Visible,
    Closing {
        reason: CloseReason,
    },
    Closed {
        reason: CloseReason,
    },
    Cancelled,
    Failed,
}

impl std::fmt::Display for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Pending => f.write_str("pending"),
            Self::Showing => f.write_str("showing"),
            Self::Visible => f.write_str("visible"),
            Self::Closing { .. } => f.write_str("closing"),
            Self::Closed { .. } => f.write_str("closed"),
            Self::Cancelled => f.write_str("cancelled"),
            Self::Failed => f.write_str("failed"),
        }
    }
}

impl State {
    pub fn is_pending(&self) -> bool {
        matches!(self, Self::Pending)
    }

    pub fn is_showing(&self) -> bool {
        matches!(self, Self::Showing)
    }

    pub fn is_visible(&self) -> bool {
        matches!(self, Self::Visible)
    }

    pub fn is_closing(&self) -> bool {
        matches!(self, Self::Closing { .. })
    }

    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Cancelled | Self::Failed | Self::Closed { .. })
    }

    pub fn close_reason(&self) -> Option<CloseReason> {
        match self {
            Self::Closing { reason } | Self::Closed { reason } => Some(*reason),
            _ => None,
        }
    }

    pub fn transition_to(&mut self, target: State) -> Result<(), StateError> {
        if !self.can_transition_to(target) {
            return Err(StateError::InvalidTransition {
                from: *self,
                to: target,
            });
        }

        *self = target;

        Ok(())
    }
}

impl State {
    pub fn can_transition_to(&self, target: State) -> bool {
        match (self, target) {
            (Self::Pending, Self::Showing | Self::Cancelled) => true,
            (Self::Showing, Self::Visible | Self::Closing { .. } | Self::Failed) => true,
            (Self::Visible, Self::Closing { .. }) => true,
            (Self::Closing { reason: current }, Self::Closed { reason: next }) => *current == next,
            _ => false,
        }
    }
}

#[cfg(test)]
mod test {
    use std::error::Error;

    use super::*;

    #[test]
    fn default_state_is_pending() {
        let state = State::default();

        assert!(matches!(state, State::Pending));
    }

    #[test]
    fn pending_state_is_recognized() {
        let state = State::Pending;

        assert!(state.is_pending());
    }

    #[test]
    fn showing_state_is_recognized() {
        let state = State::Showing;

        assert!(state.is_showing());
    }

    #[test]
    fn visible_state_is_recognized() {
        let state = State::Visible;

        assert!(state.is_visible());
    }

    #[test]
    fn closing_state_is_recognized() {
        let state = State::Closing {
            reason: CloseReason::ApplicationShutdown,
        };

        assert!(state.is_closing());
    }

    #[test]
    fn terminal_states_are_recognized() {
        let state_1 = State::Closed {
            reason: CloseReason::ApplicationShutdown,
        };
        let state_2 = State::Cancelled;
        let state_3 = State::Failed;

        assert!(state_1.is_terminal());
        assert!(state_2.is_terminal());
        assert!(state_3.is_terminal());
    }

    #[test]
    fn non_terminal_states_are_recognized() {
        let states = [
            State::Pending,
            State::Showing,
            State::Visible,
            State::Closing {
                reason: CloseReason::ApplicationShutdown,
            },
        ];

        for state in states {
            assert!(!state.is_terminal());
        }
    }

    #[test]
    fn closing_state_preserves_close_reason() {
        let state = State::Closing {
            reason: CloseReason::ApplicationShutdown,
        };

        assert_eq!(
            state.close_reason().unwrap(),
            CloseReason::ApplicationShutdown
        );
    }

    #[test]
    fn closed_state_preserves_close_reason() {
        let state = State::Closed {
            reason: CloseReason::ApplicationShutdown,
        };

        assert_eq!(state.close_reason(), Some(CloseReason::ApplicationShutdown));
    }

    #[test]
    fn states_without_close_reason_return_none() {
        let states = [
            State::Pending,
            State::Showing,
            State::Visible,
            State::Cancelled,
            State::Failed,
        ];

        for state in states {
            assert!(state.close_reason().is_none());
        }
    }

    #[test]
    fn pending_can_transition_to_showing() {
        assert!(State::Pending.can_transition_to(State::Showing));
    }

    #[test]
    fn pending_can_transition_to_cancelled() {
        assert!(State::Pending.can_transition_to(State::Cancelled));
    }

    #[test]
    fn showing_can_transition_to_visible() {
        assert!(State::Showing.can_transition_to(State::Visible));
    }

    #[test]
    fn showing_can_transition_to_closing() {
        assert!(State::Showing.can_transition_to(State::Closing {
            reason: CloseReason::ApplicationShutdown
        }));
    }

    #[test]
    fn showing_can_transition_to_failed() {
        assert!(State::Showing.can_transition_to(State::Failed));
    }

    #[test]
    fn visible_can_transition_to_closing() {
        assert!(State::Visible.can_transition_to(State::Closing {
            reason: CloseReason::ApplicationShutdown
        }));
    }

    #[test]
    fn closing_can_transition_to_closed() {
        assert!(
            State::Closing {
                reason: CloseReason::ApplicationShutdown
            }
            .can_transition_to(State::Closed {
                reason: CloseReason::ApplicationShutdown
            })
        );
    }

    #[test]
    fn state_cannot_transition_to_itself() {
        let states = [
            State::Pending,
            State::Showing,
            State::Visible,
            State::Closing {
                reason: CloseReason::ApplicationShutdown,
            },
            State::Closed {
                reason: CloseReason::ApplicationShutdown,
            },
            State::Cancelled,
            State::Failed,
        ];

        for state in states {
            assert!(!state.can_transition_to(state));
        }
    }

    #[test]
    fn backward_transitions_are_rejected() {
        assert!(!State::Visible.can_transition_to(State::Showing));

        assert!(
            !State::Closed {
                reason: CloseReason::ApplicationShutdown
            }
            .can_transition_to(State::Closing {
                reason: CloseReason::ApplicationShutdown
            })
        );
    }

    #[test]
    fn terminal_states_cannot_transition() {
        let terminal_states = [
            State::Failed,
            State::Closed {
                reason: CloseReason::ApplicationShutdown,
            },
            State::Cancelled,
        ];

        let all_states = [
            State::Pending,
            State::Showing,
            State::Visible,
            State::Closing {
                reason: CloseReason::ApplicationShutdown,
            },
            State::Closed {
                reason: CloseReason::ApplicationShutdown,
            },
            State::Cancelled,
            State::Failed,
        ];

        for t_state in terminal_states {
            for a_state in all_states {
                assert!(!t_state.can_transition_to(a_state));
            }
        }
    }

    #[test]
    fn skipping_states_is_rejected() {
        assert!(!State::Pending.can_transition_to(State::Visible));
        assert!(!State::Pending.can_transition_to(State::Closing {
            reason: CloseReason::ApplicationShutdown
        }));
        assert!(!State::Visible.can_transition_to(State::Closed {
            reason: CloseReason::ApplicationShutdown
        }));
        assert!(!State::Showing.can_transition_to(State::Closed {
            reason: CloseReason::ApplicationShutdown
        }));
    }

    #[test]
    fn transition_cannot_change_close_reason() {
        assert!(
            !State::Closing {
                reason: CloseReason::ApplicationShutdown
            }
            .can_transition_to(State::Closed {
                reason: CloseReason::Programmatic
            })
        );
    }

    #[test]
    fn valid_transition_updates_state() {
        let mut state = State::Pending;

        assert!(state.transition_to(State::Showing).is_ok());

        assert!(state.is_showing());
    }

    #[test]
    fn invalid_transition_returns_error() {
        let mut state = State::Failed;
        let target_state = State::Showing;

        assert_eq!(
            state.transition_to(target_state).unwrap_err(),
            StateError::InvalidTransition {
                from: state,
                to: target_state
            }
        );
    }

    #[test]
    fn invalid_transition_preserves_state() {
        let mut state = State::Pending;
        let target_state = State::Visible;

        assert_eq!(
            state.transition_to(target_state).unwrap_err(),
            StateError::InvalidTransition {
                from: state,
                to: target_state
            }
        );

        assert!(state.is_pending());
    }

    #[test]
    fn state_error_is_formatted_correctly() {
        let from = State::Pending;
        let to = State::Visible;

        let message = StateError::InvalidTransition { from, to }.to_string();

        assert_eq!(
            message,
            format!("Invalid notification state transition {from} to {to}")
        );
    }

    #[test]
    fn state_error_debug_preserves_close_reasons() {
        let from = State::Closed {
            reason: CloseReason::ApplicationShutdown,
        };
        let to = State::Closing {
            reason: CloseReason::Programmatic,
        };

        let error = StateError::InvalidTransition { from, to };

        let message = format!("{error:?}");

        assert!(message.contains("ApplicationShutdown"));
        assert!(message.contains("Programmatic"));
    }

    #[test]
    fn state_error_has_no_source() {
        assert!(
            StateError::InvalidTransition {
                from: State::Cancelled,
                to: State::Failed
            }
            .source()
            .is_none()
        );
    }
}
