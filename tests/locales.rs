use laralang::{Locales, locales};

#[test]
fn a_bare_locale_reuses_the_path_and_a_pair_translates_it() {
    let locales = locales!["en", "fr", "es" => "panel"];
    let found: Vec<_> = locales
        .iter()
        .map(|definition| (definition.locale.as_str(), definition.uri.as_deref()))
        .collect();

    assert_eq!(found, [("en", None), ("fr", None), ("es", Some("panel"))]);
}

#[test]
fn a_resource_locale_carries_its_translated_segments() {
    let locales = locales!["en", "es" => ("fotos", "create" => "crear", "edit" => "editar"), "ca" => ("fotos")];
    let spanish = locales.iter().nth(1).expect("the second locale");

    assert_eq!(spanish.uri.as_deref(), Some("fotos"));
    assert_eq!(
        spanish.verbs,
        [
            ("create".to_owned(), "crear".to_owned()),
            ("edit".to_owned(), "editar".to_owned())
        ]
    );
    assert!(locales.iter().nth(2).expect("the third locale").verbs.is_empty());
}

#[test]
fn the_order_is_the_one_written() {
    let locales = locales!["ca", "en", "es" => "x", "fr"];

    assert_eq!(
        locales
            .iter()
            .map(|definition| definition.locale.as_str())
            .collect::<Vec<_>>(),
        ["ca", "en", "es", "fr"]
    );
}

#[test]
fn trailing_commas_and_the_empty_list_are_accepted() {
    assert_eq!(locales!["en", "es" => "x",].iter().count(), 2);
    assert_eq!(locales![].iter().count(), 0);
}

#[test]
fn arrays_convert_to_locales() {
    assert_eq!(Locales::from(["en", "es"]), locales!["en", "es"]);
    assert_eq!(
        Locales::from([("en", "a"), ("es", "b")]),
        locales!["en" => "a", "es" => "b"]
    );
}
