use std::collections::BTreeMap;

/// The words of the page, in each language it speaks.
pub const CATALOGS: [(&str, &str); 2] = [
    ("en", include_str!("../../apps/orpheus/ui/js/texts-en.js")),
    ("fr", include_str!("../../apps/orpheus/ui/js/texts-fr.js")),
];

/// Each key of a catalog, with the values its text waits for.
fn expected_values(catalog: &str) -> BTreeMap<&str, Vec<&str>> {
    catalog
        .lines()
        .filter_map(|line| line.trim().strip_prefix('"')?.split_once("\":"))
        .map(|(key, words)| {
            let mut values: Vec<&str> = words
                .split('{')
                .skip(1)
                .filter_map(|rest| Some(rest.split_once('}')?.0))
                .collect();
            values.sort_unstable();
            (key, values)
        })
        .collect()
}

#[test]
fn says_the_same_things_in_every_language() {
    let [(_, english), others @ ..] = CATALOGS;

    for (language, catalog) in others {
        assert_eq!(
            expected_values(english),
            expected_values(catalog),
            "{language}"
        );
    }
}
