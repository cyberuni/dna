//! What an answer was derived from, and when that was read.

use crate::{
    ask::{moment, Moment, Network, Reader, Refusal},
    datum::{vocabulary as v, Content, Datum, Id},
};

pub struct Sources {
    /// The answer that names them: the asked one, or one that it replaced (R815).
    pub named_by: Id,
    pub all: Vec<Id>,
    /// The recordings of the asked answer and of those between it and the one that names the sources.
    pub captures: Vec<Id>,
}

/// `None` when it is no kept answer (K38).
pub fn sources<N: Network + ?Sized>(reader: &Reader<'_, N>, answer: Id) -> Result<Option<Sources>, Refusal> {
    let mut captures = vec![];
    let mut at = answer;
    loop {
        let datum = reader.held(at)?;
        captures.extend(reader.recording(at)?.map(|recording| recording.id));
        let mut all: Vec<Id> = datum.all(v::DERIVED_FROM).collect();
        if !all.is_empty() {
            all.sort_unstable();
            all.dedup();
            return Ok(Some(Sources {
                named_by: at,
                all,
                captures,
            }));
        }
        match datum.one(v::REPLACES) {
            Some(replaced) => at = replaced,
            None => return Ok(None),
        }
    }
}

/// Whether it is a kept answer (K38).
pub fn is_kept<N: Network + ?Sized>(reader: &Reader<'_, N>, id: Id) -> Result<bool, Refusal> {
    Ok(sources(reader, id)?.is_some())
}

/// What a kept answer was worked out from, and nothing for any other datum.
pub fn sources_of<N: Network + ?Sized>(reader: &Reader<'_, N>, id: Id) -> Result<Vec<Id>, Refusal> {
    Ok(sources(reader, id)?.map_or(vec![], |sources| sources.all))
}

/// When a source was read (K40).
pub struct Read {
    pub moment: Moment,
    /// The answer or the reading names it. Otherwise it is the capture of the answer.
    pub is_named: bool,
}

/// `None` when what is named is no moment, or is later than the capture.
pub fn read_at<N: Network + ?Sized>(
    reader: &Reader<'_, N>,
    named_by: Id,
    reading: Option<&Datum>,
) -> Result<Option<Read>, Refusal> {
    let Some(captured) = reader.recording(named_by)? else {
        return Ok(None);
    };
    let own = reader.held(named_by)?.one(v::SEEN_AT);
    let Some(named) = reading.and_then(|reading| reading.one(v::SEEN_AT)).or(own) else {
        let moment = Moment {
            cut: captured.id,
            present: captured.at,
        };
        return Ok(Some(Read {
            moment,
            is_named: false,
        }));
    };
    let point = reader.recording(named)?.filter(|recording| recording.id == named);
    let moment = match point {
        Some(point) => Moment {
            cut: point.id,
            present: point.at,
        },
        None => {
            let at = match reader.held(named)?.content() {
                Some(Content::Text(text)) => moment::parse(text),
                _ => None,
            };
            let Some(present) = at else { return Ok(None) };
            let cut = reader
                .network()
                .last_until(present)?
                .map_or(Id::BEFORE_MINTED, |last| last.id);
            Moment { cut, present }
        }
    };
    let is_past = moment.cut <= captured.id && moment.present <= captured.at;
    Ok(is_past.then_some(Read { moment, is_named: true }))
}
