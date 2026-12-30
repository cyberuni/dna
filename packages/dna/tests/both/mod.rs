//! A store in memory and one in a file, asked the same as a program asks.
#![allow(dead_code)]

use dna::{api, memory::Memory, sqlite::Sqlite, store::Store};
use serde_json::{json, Value};

pub const NOW: i64 = 1_800_000_000_000_000;

pub struct Both {
    _folder: tempfile::TempDir,
    pub stores: Vec<Box<dyn Store>>,
    pub now: i64,
}

impl Both {
    pub fn new() -> Both {
        let folder = tempfile::tempdir().unwrap();
        let file = Sqlite::open(&folder.path().join("a.dna")).unwrap();
        Both {
            _folder: folder,
            stores: vec![Box::new(Memory::default()), Box::new(file)],
            now: NOW,
        }
    }

    /// Asks both, which have to say the same but for the mark of the store.
    pub fn try_ask(&mut self, request: &Value) -> Result<Value, (String, String)> {
        let mut told = vec![];
        for store in &mut self.stores {
            let mark = store.marks().unwrap()[0].1.clone();
            let own = request.to_string().replace("~/", &format!("{mark}/"));
            let request: api::Request = serde_json::from_str(&own).unwrap();
            let answer = api::run(&mut **store, &request, self.now);
            let plain = |text: String| text.replace(&format!("{mark}/"), "~/");
            told.push(match answer {
                Ok(answer) => Ok(serde_json::from_str::<Value>(&plain(answer.to_string())).unwrap()),
                Err(failure) => Err((failure.cause.to_owned(), plain(failure.message))),
            });
            assert_eq!(store.check().unwrap().problems, vec![], "copy#R725: after {request:?}");
        }
        for other in &told[1..] {
            assert_eq!(told[0], *other, "{request}");
        }
        told.remove(0)
    }

    pub fn ask(&mut self, request: Value) -> Value {
        self.try_ask(&request)
            .unwrap_or_else(|refused| panic!("{request}: {refused:?}"))
    }

    pub fn refused(&mut self, request: Value) -> String {
        let before = self.last();
        let (cause, _) = self.try_ask(&request).unwrap_err();
        assert_eq!(self.last(), before, "nothing was recorded: {request}");
        cause
    }

    pub fn last(&mut self) -> Value {
        self.ask(json!({ "do": "recent", "most": 1 }))["changes"][0]["recording"].clone()
    }

    pub fn view(&mut self, name: &str, within: Option<&str>) -> String {
        let made = self.ask(json!({ "do": "new-view", "name": name, "by": "Ada", "include": ["Ada"], "view": within }));
        made["view"].as_str().unwrap().into()
    }

    /// Two views, `main` and `mission`, and Ada, whom both include.
    pub fn two() -> (Both, String, String, String) {
        let mut both = Both::new();
        let main = both.view("main", None);
        let ada = both.last()["by"].as_str().unwrap().to_owned();
        let mission = both.view("mission", Some("main"));
        (both, main, mission, ada)
    }

    pub fn say(&mut self, by: &str, view: Option<&str>) -> Value {
        let datums = json!([{ "content": "a thing" }]);
        self.ask(json!({ "do": "capture", "by": by, "datums": datums, "view": view }))["ids"][0].clone()
    }
}
