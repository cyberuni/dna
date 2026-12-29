//! The one rule for `DNA_VIEW` (reach#R883). A command that would use the view it names is refused when the store does not
//! hold that view, or when it is removed. A command that would not use it is done, and says so.

use super::{
    names::{is_identity, Names},
    remove::view_of,
    run::Stop,
    views::cause,
    ChangeDo, DatumDo, StoreDo, ViewDo, What,
};
use crate::service::Client;
use serde_json::Value;

/// What sets it aside, which is offered before every other step (reach#R583).
pub const UNSET: &str = "unset DNA_VIEW";

/// What a command does with it.
#[derive(Clone, Copy, PartialEq)]
enum Use {
    /// It does not look at it, and says nothing of it.
    Ignored,
    /// It does not use it, and says when it is wrong.
    Told,
    /// It names a view itself.
    Other,
    Used,
}

/// `DNA_VIEW` as it is set for one command.
pub struct Setting {
    client: Client,
    named: String,
    does: Use,
}

fn is_of_a_view(refused: &Value) -> bool {
    ["not-a-view", "removed-view"]
        .iter()
        .any(|cause| refused["cause"] == *cause)
}

pub fn named() -> Option<String> {
    std::env::var("DNA_VIEW").ok().filter(|named| !named.is_empty())
}

impl Setting {
    pub fn of(client: &Client, what: Option<&What>, names_a_view: bool) -> Option<Self> {
        let named = named()?;
        let does = does(client, what, names_a_view, &named);
        (does != Use::Ignored).then(|| Setting {
            client: client.clone(),
            named,
            does,
        })
    }

    /// It, only when no view can be used by it: for what was not understood, before anything else is known.
    pub fn if_wrong(client: &Client) -> Option<Self> {
        let setting = Setting {
            client: client.clone(),
            named: named()?,
            does: Use::Told,
        };
        setting.is_wrong().then_some(setting)
    }

    /// Why no view can be used by it, if so: as the refusal of a command that names this view.
    fn wrong(&self) -> Result<Option<Value>, Stop> {
        match Names::new(&self.client, Some(&self.named)).view_entry() {
            Err(Stop::Refused(refused) | Stop::Offered(refused, _)) if is_of_a_view(&refused) => Ok(Some(refused)),
            Err(stop) => Err(stop),
            Ok(_) => Ok(None),
        }
    }

    pub fn is_wrong(&self) -> bool {
        matches!(self.wrong(), Ok(Some(_)))
    }

    /// The same after a command was refused. When its store could not be asked, it is not asked again.
    pub fn is_wrong_after(&self, stop: &Stop) -> bool {
        const NOT_ASKED: [&str; 10] = [
            "dna-too-old",
            "in-use",
            "newer-store",
            "not-reached",
            "not-understood",
            "program-too-old",
            "result-not-known",
            "store-gone",
            "store-moved",
            "trouble",
        ];
        let can_be_asked = match stop {
            Stop::Misread(..) => true,
            Stop::NotUnderstood(_) => false,
            _ => !NOT_ASKED.contains(&cause(stop)),
        };
        can_be_asked && self.is_wrong()
    }

    /// Refuses a command that would use it.
    pub fn check(&self) -> Result<(), Stop> {
        if self.does != Use::Used {
            return Ok(());
        }
        let Some(mut refused) = self.wrong()? else {
            return Ok(());
        };
        let said = match refused["message"].as_str().unwrap_or_default() {
            said if refused["cause"] == "removed-view" && !said.contains("erased") => {
                format!("the view {:?} was removed", self.named)
            }
            said => said.to_owned(),
        };
        refused["message"] = format!("{said}, and DNA_VIEW names it as the view to use").into();
        Err(refused.into())
    }

    /// What an answer says of it when it is wrong, and nothing when the command names a view itself.
    pub fn note(&self) -> Option<String> {
        let wrong = self.wrong().ok()??;
        let is = match wrong["cause"] == "removed-view" {
            true => "a view that was removed",
            false => "which is no view of this store",
        };
        Some(match self.does {
            Use::Told => format!("DNA_VIEW names {:?}, {is}", self.named),
            _ => String::new(),
        })
    }
}

fn does(client: &Client, what: Option<&What>, names_a_view: bool, named: &str) -> Use {
    let own = match what {
        None | Some(What::Init(_)) => Use::Told,
        Some(What::View { what }) => match what {
            // Somebody can name the new view there before it is made.
            Some(ViewDo::Add(add)) if !names_a_view && !add.is_called(named) => Use::Used,
            _ => Use::Told,
        },
        Some(What::Store {
            what: None | Some(StoreDo::Show | StoreDo::Check | StoreDo::Copy { .. }),
        }) => Use::Told,
        Some(What::Datum {
            what: Some(DatumDo::Remove(remove)),
            ..
        }) if !names_a_view
            && remove.datum().is_some_and(is_identity)
            && matches!(
                view_of(&Names::new(client, None), remove.datum().unwrap_or_default()),
                Ok(Some(_))
            ) =>
        {
            Use::Told
        }
        Some(
            What::Datum { .. }
            | What::Fact { .. }
            | What::Set { .. }
            | What::Alias { .. }
            | What::Inbox(_)
            | What::Change {
                what: None | Some(ChangeDo::List { .. } | ChangeDo::Recent { .. }),
            },
        ) => Use::Used,
        _ => Use::Ignored,
    };
    match own {
        Use::Told | Use::Used if names_a_view => Use::Other,
        own => own,
    }
}
