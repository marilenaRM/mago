#![allow(clippy::unwrap_used)]

use std::borrow::Cow;
use std::fmt::Write;
use std::sync::Arc;

use indoc::indoc;

use mago_database::file::File;
use mago_duplicates::FileTokens;
use mago_duplicates::find_duplicates;
use mago_duplicates::settings::Settings;
use mago_syntax::settings::LexerSettings;

const SMALL: Settings = Settings { min_lines: 3, min_tokens: 8, fuzzy: false };

const TOTAL: &str = indoc! {"
    $total = 0;
    foreach ($items as $item) {
        $total += $item->getPrice() * $item->getQuantity();
    }
    return round($total, 2);
"};

/// Each duplicate as the `file:first line-last line` of its copies.
fn find(sources: &[&str], settings: Settings) -> Vec<Vec<String>> {
    let files: Vec<Arc<File>> = sources
        .iter()
        .enumerate()
        .map(|(index, code)| {
            let name = format!("{index}.php").into_bytes();

            Arc::new(File::ephemeral(Cow::Owned(name), Cow::Owned(format!("<?php\n{code}").into_bytes())))
        })
        .collect();
    let tokens: Vec<FileTokens> = files
        .iter()
        .map(|file| {
            let (tokens, error) = FileTokens::read(Arc::clone(file), LexerSettings::default(), &settings);
            assert!(error.is_none(), "{error:?}");

            tokens
        })
        .collect();

    find_duplicates(&tokens, &settings)
        .into_iter()
        .map(|duplicate| {
            assert_eq!(duplicate.copies.len(), duplicate.locations.len(), "{duplicate:?}");

            duplicate.locations.into_iter().map(|location| location.replace(".php", "")).collect()
        })
        .collect()
}

#[test]
fn reports_every_copy_once() {
    let first = format!("function a($items) {{\n{TOTAL}}}\n");
    let second = format!("function b($items, $more) {{\n{TOTAL}}}\n");
    let third = format!("echo 1;\n{TOTAL}");

    assert_eq!(find(&[&first, &second, &third], SMALL), [["0:3-7", "1:3-7", "2:3-7"]]);
}

#[test]
fn finds_a_copy_in_the_same_file() {
    assert_eq!(find(&[&format!("{TOTAL}echo 'other';\n{TOTAL}")], SMALL), [["0:2-6", "0:8-12"]]);
}

#[test]
fn ignores_comments_and_formatting() {
    let other = "$total = 0; // Nothing yet.\nforeach ($items as $item)\n{\n\n/* Tax */ $total += $item->getPrice()\n* $item->getQuantity(); }\nreturn round($total, 2);";

    assert_eq!(find(&[TOTAL, other], SMALL), [["0:2-6", "1:2-8"]]);
}

#[test]
fn compares_punctuation() {
    let first = "f($a, $b,\n$c, $d,\n$e, $g,\n$h, $i);";
    let second = "f($a, $b,\n$c, $d,\n$e, $g,\n[$h, $i]);";

    assert_eq!(find(&[first, first], SMALL).len(), 1);
    assert!(find(&[first, second], SMALL).is_empty());
}

#[test]
fn compares_variable_names_unless_fuzzy() {
    let renamed = TOTAL.replace("$total", "$sum").replace("$item", "$line");

    assert!(find(&[TOTAL, &renamed], SMALL).is_empty());
    assert_eq!(find(&[TOTAL, &renamed], Settings { fuzzy: true, ..SMALL }), [["0:2-6", "1:2-6"]]);
    // Only the names of variables may differ.
    let other_method = renamed.replace("getPrice", "getCost");
    assert!(find(&[TOTAL, &other_method], Settings { fuzzy: true, min_tokens: 14, ..SMALL }).is_empty());
}

#[test]
fn leaves_out_what_is_too_short() {
    // $total = 0; foreach $items as $item; $total += $item -> getPrice; $item -> getQuantity; return round $total 2
    for (settings, count) in [
        (Settings { min_tokens: 18, ..SMALL }, 1),
        (Settings { min_tokens: 19, ..SMALL }, 0),
        (Settings { min_lines: 5, ..SMALL }, 1),
        (Settings { min_lines: 6, ..SMALL }, 0),
    ] {
        assert_eq!(find(&[TOTAL, TOTAL], settings).len(), count, "{settings:?}");
    }
}

#[test]
fn keeps_a_copy_whole_when_a_part_of_it_is_elsewhere() {
    let part = TOTAL.split_once('\n').unwrap().1;
    let whole = format!("$a = 1;\n$b = 2;\n{TOTAL}");

    let duplicates = find(&[part, &whole, &whole], SMALL);
    assert!(duplicates.contains(&vec!["1:2-8".to_string(), "2:2-8".to_string()]), "{duplicates:?}");
    assert!(duplicates.contains(&vec!["0:2-5".to_string(), "1:5-8".to_string()]), "{duplicates:?}");
}

#[test]
fn copies_in_a_row_do_not_overlap() {
    assert_eq!(find(&[&TOTAL.repeat(4)], SMALL), [["0:2-6", "0:7-11", "0:12-16", "0:17-21"]]);
    // Shorter than the limit: the copies are made of several rows.
    assert_eq!(find(&[&"f($a, 1);\n".repeat(12)], SMALL), [["0:2-4", "0:5-7", "0:8-10", "0:11-13"]]);
}

#[test]
fn rows_of_a_table_are_duplicates_only_when_they_are_the_same() {
    let mut table = String::from("return [\n");
    for row in 0..50 {
        writeln!(table, "['id' => {row}, 'name' => 'n{row}', 'active' => true],").unwrap();
    }

    assert!(find(&[&table], SMALL).is_empty());
}

#[test]
fn accepts_empty_files_and_limits_of_zero() {
    assert!(find(&["", TOTAL, "echo"], SMALL).is_empty());
    assert!(!find(&[TOTAL, TOTAL], Settings { min_lines: 0, min_tokens: 0, fuzzy: false }).is_empty());
}

#[test]
fn reads_a_file_up_to_its_syntax_error() {
    let file = Arc::new(File::ephemeral(Cow::Borrowed(b"a.php"), Cow::Borrowed(b"<?php $a = \x01; $b = 1;")));
    let (_, error) = FileTokens::read(file, LexerSettings::default(), &SMALL);

    assert!(error.is_some());
}
