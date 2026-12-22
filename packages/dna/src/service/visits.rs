//! Lets a browser in. It gets a session of its own and never the key of the store.

use super::{door::same, server::random};
use std::{
    sync::{Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

/// How long an address that opens the dashboard can be used.
const LASTS: Duration = Duration::from_secs(5 * 60);

#[derive(Default)]
pub struct Visits {
    known: Mutex<Known>,
}

#[derive(Default)]
struct Known {
    /// Each opens the dashboard once.
    tickets: Vec<(String, Instant)>,
    sessions: Vec<String>,
}

impl Visits {
    fn known(&self) -> MutexGuard<'_, Known> {
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn ticket(&self) -> Result<String, getrandom::Error> {
        let ticket = random()?;
        let mut known = self.known();
        known.tickets.retain(|(_, made)| made.elapsed() < LASTS);
        known.tickets.push((ticket.clone(), Instant::now()));
        Ok(ticket)
    }

    /// Takes a ticket for a new session. It cannot be used again.
    pub fn enter(&self, ticket: &str) -> Option<String> {
        let session = random().ok()?;
        let mut known = self.known();
        known.tickets.retain(|(_, made)| made.elapsed() < LASTS);
        let at = known
            .tickets
            .iter()
            .position(|(held, _)| same(held.as_bytes(), ticket.as_bytes()))?;
        known.tickets.remove(at);
        known.sessions.push(session.clone());
        Some(session)
    }

    pub fn has(&self, session: &str) -> bool {
        self.known()
            .sessions
            .iter()
            .any(|held| same(held.as_bytes(), session.as_bytes()))
    }
}
