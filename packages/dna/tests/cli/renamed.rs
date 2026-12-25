//! A name that DNA gave up is refused, and the refusal says the new one (D144).

use super::Place;
use std::process::Command;

#[test]
fn an_old_command_or_option_is_refused_with_its_new_name() {
    let place = Place::new();
    for (typed, old, new) in [
        (&["instance", "list"][..], "instance", "view"),
        (&["view", "set-up", "chat"], "set-up", "new"),
        (&["view", "add-voice", "Ann"], "add-voice", "add-viewpoint"),
        (&["datum", "show", "x", "--instance", "chat"], "--instance", "--view"),
        (&["datum", "show", "x", "-i", "chat"], "-i", "--view"),
        (&["datum", "show", "x", "--voice", "me"], "--voice", "--viewpoint"),
    ] {
        let told = place.run(typed);
        assert_eq!(told.status, 2, "{typed:?}: {}", told.out);
        assert!(
            told.out.contains(&format!("`{old}` is now `{new}`")),
            "{typed:?}: {}",
            told.out
        );
    }
    assert!(!place.store().exists(), "nothing was sent");
}

#[test]
fn a_request_with_an_old_name_is_refused_with_its_new_name() {
    let place = Place::new();
    place.chat();
    for (request, said) in [
        (r#"{"do":"set-up","name":"x"}"#, "`set-up` is now `new-view`"),
        (r#"{"do":"instances"}"#, "`instances` is now `views`"),
        (r#"{"do":"get","ids":[],"instance":"chat"}"#, "`instance` is now `view`"),
        (
            r#"{"do":"handle","handle":"a","asked":{"voices":"every"}}"#,
            "`voices` is now `viewpoints`",
        ),
        (r#"{"do":"get","ids":["voice"]}"#, "the word is now \\\"viewpoint\\\""),
    ] {
        let told = place.run(&["do", request, "--format", "json"]);
        assert_ne!(told.status, 0, "{request}: {}", told.out);
        assert!(told.err.contains(said), "{request}: {}", told.err);
    }
}

#[test]
fn the_old_variable_is_refused_unless_the_new_one_or_the_option_names_the_view() {
    let place = Place::new();
    place.chat();
    let run = |typed: &[&str], new: bool| {
        let mut command = Command::new(super::DNA);
        Place::set(&mut command, place.folder.path());
        command.env("DNA_INSTANCE", "chat");
        if new {
            command.env("DNA_VIEW", "chat");
        }
        command.arg("--store").arg(place.store()).args(typed);
        Place::told(command)
    };
    for typed in [
        &["datum", "find", "a"][..],
        &["thread"],
        &["answer"],
        &["change", "recent"],
        &["view", "new", "other", "--by", "me"],
    ] {
        let told = run(typed, false);
        assert_eq!(told.status, 2, "{typed:?}: {}", told.out);
        assert!(told.out.contains("DNA_INSTANCE is now DNA_VIEW"), "{}", told.out);
    }
    run(&["datum", "find", "a"], true).done();
    run(&["datum", "find", "a", "--view", "chat"], false).done();
    // These take no view, so they read neither.
    run(&["view", "list"], false).done();
    run(&["store", "show"], false).done();
}
