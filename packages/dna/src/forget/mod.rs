//! What must go leaves DNA without a silent gap.

mod dropping;
mod erasing;

pub use dropping::{plan_drop, DropRefusal, Dropped};
pub use erasing::{plan_erasure, EraseRefusal, Erased, Erasure, Left, Request};

use crate::datum::{Body, Content, Datum, Id, Link, Recording};

/// A record that only DNA writes: which datums went, who asked, when and why.
fn record(role: Id, gone: &[Id], recording: Recording) -> (Vec<Datum>, Recording) {
    let id = Id(recording.id.0 - 1);
    let links = gone.iter().map(|to| Link { role, to: *to }).collect();
    let record = Datum {
        id,
        body: Body::Held(None::<Content>),
        links,
    };
    let itself = crate::capture::as_datum(&recording, [id].into_iter());
    (vec![record, itself], recording)
}
