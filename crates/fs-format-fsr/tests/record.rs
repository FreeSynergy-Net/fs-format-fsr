//! Pattern: none (test). The reader of the self-record: closed keys, bounded values, a missing key is "not listed", faults are all listed.

use fs_format_fsr::{MAX_DESCRIPTION, MAX_TEXT, MAX_TITLE, Record, parse};

const MIN: &str = "format = \"fsr/1\"\nname = \"fs-a\"\ndisplay = \"a\"\n";

#[test]
fn a_minimal_record_parses_and_the_catalog_keys_are_not_listed() {
    assert_eq!(
        parse(MIN),
        Ok(Record {
            format: "fsr/1".into(),
            name: "fs-a".into(),
            display: "a".into(),
            kind: None,
            title: None,
            icon: None,
            description: None,
        })
    );
}

#[test]
fn a_full_record_parses() {
    let text = format!(
        "{MIN}kind = \"format\"\ntitle = \"The A module\"\nicon = \"folder-open\"\ndescription = \"Does a.\"\n"
    );
    let r = parse(&text).unwrap();
    assert_eq!(r.kind.as_deref(), Some("format"));
    assert_eq!(r.icon.as_deref(), Some("folder-open"));
}

#[test]
fn an_unknown_key_and_a_wrong_format_are_refused() {
    assert!(parse(&format!("{MIN}relax = true\n")).is_err());
    assert!(parse(&MIN.replace("fsr/1", "fsr/2")).is_err());
    assert!(parse("name = \"fs-a\"\ndisplay = \"a\"\n").is_err());
}

#[test]
fn names_kind_icon_and_texts_are_bounded() {
    for bad in [
        MIN.replace("fs-a", "Fs A"),
        MIN.replace("display = \"a\"", "display = \"fs-a\""),
        MIN.replace("display = \"a\"", "display = \"\""),
        format!("{MIN}kind = \"thing\"\n"),
        format!("{MIN}kind = \"format\"\nicon = \"Big Icon\"\n"),
        format!(
            "{MIN}kind = \"tool\"\ntitle = \"{}\"\n",
            "x".repeat(MAX_TITLE + 1)
        ),
        format!("{MIN}kind = \"tool\"\ntitle = \"   \"\n"),
        format!(
            "{MIN}kind = \"tool\"\ndescription = \"{}\"\n",
            "x".repeat(MAX_DESCRIPTION + 1)
        ),
        format!("{MIN}kind = \"tool\"\ndescription = \"a\\u0007b\"\n"),
    ] {
        assert!(parse(&bad).is_err(), "{bad}");
    }
}

#[test]
fn every_fault_is_listed_not_only_the_first() {
    let faults = parse("format = \"x\"\nname = \"A\"\ndisplay = \"fs-b\"\n").unwrap_err();
    assert_eq!(faults.len(), 3, "{faults:?}");
}

#[test]
fn a_program_or_module_repo_states_no_catalog_key_and_a_key_needs_its_kind() {
    for kind in ["program", "module"] {
        for key in ["title = \"T\"", "icon = \"i\"", "description = \"D\""] {
            let text = format!("{MIN}kind = \"{kind}\"\n{key}\n");
            assert!(parse(&text).is_err(), "{kind} {key}");
        }
        // the kind alone is fine: the catalog reads the rest from the description file
        assert!(parse(&format!("{MIN}kind = \"{kind}\"\n")).is_ok());
    }
    // a catalog key without a kind is refused (stricter: nobody knows whether a description file exists)
    assert!(parse(&format!("{MIN}title = \"T\"\n")).is_err());
}

#[test]
fn invisible_format_characters_are_refused_in_title_and_description_and_a_title_is_one_line() {
    for bad in [
        "\u{202E}", "\u{200B}", "\u{200F}", "\u{FEFF}", "\u{2066}", "\u{00AD}",
    ] {
        for key in ["title", "description"] {
            let text = format!("{MIN}kind = \"tool\"\n{key} = \"a{bad}b\"\n");
            assert!(parse(&text).is_err(), "{key} {bad:?}");
        }
    }
    assert!(parse(&format!("{MIN}kind = \"tool\"\ntitle = \"a\\nb\"\n")).is_err());
    assert!(parse(&format!("{MIN}kind = \"tool\"\ndescription = \"a\\nb\"\n")).is_ok());
}

#[test]
fn a_parse_error_is_one_line() {
    let faults = parse("format = \n\nname =").unwrap_err();
    assert_eq!(faults.len(), 1);
    assert!(!faults[0].contains('\n'), "{faults:?}");
}

#[test]
fn the_whole_text_is_bounded_before_it_is_parsed() {
    let long = format!("{MIN}# {}\n", "x".repeat(MAX_TEXT));
    let faults = parse(&long).unwrap_err();
    assert_eq!(faults.len(), 1, "{faults:?}");
    assert!(faults[0].contains("longer than"), "{faults:?}");
    assert!(parse(&format!("{MIN}# {}\n", "x".repeat(100))).is_ok());
}

#[test]
fn this_repo_carries_its_own_record_and_it_parses() {
    // in the repo the record stands two folders above the crate; a packaged crate has no workspace around it and has nothing to read
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if !root.join("Cargo.toml").is_file() {
        return;
    }
    let text =
        std::fs::read_to_string(root.join(".fs/repo.toml")).expect("the record of this repo");
    let r = parse(&text).expect("the record of this repo parses");
    assert_eq!(r.name, "fs-format-fsr");
    assert_eq!(r.kind.as_deref(), Some("format"));
}
