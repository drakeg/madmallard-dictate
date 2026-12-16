//! Platform-independent recording lifecycle.
#[derive(Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Idle,
    Recording,
    Transcribing,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    Start,
    Stop,
    Finish,
    Cancel,
}
#[derive(Debug, PartialEq, Eq)]
pub struct InvalidTransition;

impl State {
    pub fn apply(&mut self, event: Event) -> Result<(), InvalidTransition> {
        *self = match (&*self, event) {
            (Self::Idle, Event::Start) => Self::Recording,
            (Self::Recording, Event::Stop) => Self::Transcribing,
            (Self::Transcribing, Event::Finish) | (_, Event::Cancel) => Self::Idle,
            _ => return Err(InvalidTransition),
        };
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_cycle() {
        let mut state = State::default();
        state.apply(Event::Start).unwrap();
        assert_eq!(state, State::Recording);
        state.apply(Event::Stop).unwrap();
        assert_eq!(state, State::Transcribing);
        state.apply(Event::Finish).unwrap();
        assert_eq!(state, State::Idle);
    }
    #[test]
    fn invalid_transition_preserves_state() {
        let mut state = State::default();
        assert_eq!(state.apply(Event::Stop), Err(InvalidTransition));
        assert_eq!(state, State::Idle);
    }
    #[test]
    fn cancellation_resets_state() {
        let mut state = State::Recording;
        state.apply(Event::Cancel).unwrap();
        assert_eq!(state, State::Idle);
        state = State::Transcribing;
        state.apply(Event::Cancel).unwrap();
        assert_eq!(state, State::Idle);
    }
}
