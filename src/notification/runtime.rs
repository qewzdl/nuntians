use crate::notification::StateError;

use super::State;

#[derive(Default, Debug)]
pub struct Runtime {
    state: State,
}

impl Runtime {
    pub fn new() -> Self {
        Self {
            state: State::default(),
        }
    }

    pub fn state(&self) -> State {
        self.state
    }

    pub fn transition_state_to(&mut self, target: State) -> Result<(), StateError> {
        self.state.transition_to(target)
    }
}

#[cfg(test)]
mod test {
    use crate::notification::CloseReason;

    use super::*;

    #[test]
    fn runtime_initial_state_is_pending() {
        let runtime = Runtime::new();

        assert_eq!(runtime.state(), State::Pending);
    }

    #[test]
    fn valid_transition_updates_runtime_state() {
        let mut runtime = Runtime::new();
        let target = State::Showing;

        runtime.transition_state_to(target).unwrap();

        assert_eq!(runtime.state(), target);
    }

    #[test]
    fn invalid_transition_returns_error() {
        let mut runtime = Runtime::new();
        let current = runtime.state();
        let target = State::Visible;

        assert_eq!(
            runtime.transition_state_to(target).unwrap_err(),
            StateError::InvalidTransition {
                from: current,
                to: target
            }
        );
    }

    #[test]
    fn invalid_transition_preserves_runtime_state() {
        let mut runtime = Runtime::new();
        let current = runtime.state();
        let target = State::Visible;

        assert_eq!(
            runtime.transition_state_to(target).unwrap_err(),
            StateError::InvalidTransition {
                from: current,
                to: target
            }
        );

        assert_eq!(runtime.state(), current);
    }

    #[test]
    fn runtime_can_complete_lifecycle() {
        let mut runtime = Runtime::new();
        let reason = CloseReason::UserDismissed;

        assert_eq!(runtime.state(), State::Pending);

        let lifecycle = [
            State::Showing,
            State::Visible,
            State::Closing { reason },
            State::Closed { reason },
        ];

        for target in lifecycle {
            assert!(runtime.transition_state_to(target).is_ok());

            assert_eq!(runtime.state(), target);
        }
    }

    #[test]
    fn runtime_can_be_cancelled() {
        let mut runtime = Runtime::new();
        let target = State::Cancelled;

        runtime.transition_state_to(target).unwrap();

        assert_eq!(runtime.state(), target);
    }

    #[test]
    fn runtime_can_fail() {
        let mut runtime = Runtime::new();

        runtime.transition_state_to(State::Showing).unwrap();

        let target = State::Failed;

        runtime.transition_state_to(target).unwrap();

        assert_eq!(runtime.state(), target);
    }

    #[test]
    fn runtime_preserves_close_reason() {
        let mut runtime = Runtime::new();
        let reason = CloseReason::UserDismissed;

        assert_eq!(runtime.state(), State::Pending);

        let lifecycle = [
            State::Showing,
            State::Visible,
            State::Closing { reason },
            State::Closed { reason },
        ];

        for target in lifecycle {
            runtime.transition_state_to(target).unwrap();
        }

        assert_eq!(runtime.state().close_reason().unwrap(), reason);
    }
}
