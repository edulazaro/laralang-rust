mod common;

use laralang::LocalePrefixes;
use laravel::testing::prelude::*;

use common::{app, custom, prefixed, spanish};

#[laravel::test(app = app)]
async fn a_value_is_the_literal_prefix_and_the_default_has_none(app: Application) {
    assert_eq!(LocalePrefixes::get("es"), "es");
    assert_eq!(LocalePrefixes::get("en"), "");

    let _ = app;
}

#[laravel::test(app = app)]
async fn without_a_value_the_locale_code_is_used(app: Application) {
    assert_eq!(LocalePrefixes::get("ca"), "ca");
    assert_eq!(LocalePrefixes::get("fr"), "fr");

    let _ = app;
}

#[laravel::test(app = custom)]
async fn a_prefix_is_literal(app: Application) {
    assert_eq!(LocalePrefixes::get("es"), "espanol");
    assert_eq!(
        LocalePrefixes::all(),
        [
            ("en".to_owned(), String::new()),
            ("es".to_owned(), "espanol".to_owned())
        ]
    );

    let _ = app;
}

#[laravel::test(app = prefixed)]
async fn the_default_locale_can_carry_a_prefix(app: Application) {
    assert_eq!(LocalePrefixes::get("en"), "en");

    let _ = app;
}

#[laravel::test(app = spanish)]
async fn the_default_locale_is_the_one_in_laralocales_configuration(app: Application) {
    assert_eq!(LocalePrefixes::get("es"), "");
    assert_eq!(LocalePrefixes::get("en"), "en");

    let _ = app;
}

#[laravel::test(app = app)]
async fn the_redirect_lifetime_defaults_to_a_day(app: Application) {
    assert_eq!(LocalePrefixes::redirect_max_age(), 86_400);

    let _ = app;
}

mod empty_string {
    use super::*;

    fn empty() -> Application {
        common::configure()
            .with_config(|config, _| {
                let laralang = config.section_mut::<laralang::LaralangConfig>();

                laralang.prefixes.insert("en".to_owned(), String::new());
                laralang.prefixes.insert("ca".to_owned(), String::new());
                laralang.redirect_max_age = 3600;
            })
            .create()
    }

    #[laravel::test(app = empty)]
    async fn an_empty_string_counts_as_no_value(app: Application) {
        assert_eq!(LocalePrefixes::get("en"), "");
        assert_eq!(LocalePrefixes::get("ca"), "ca");
        assert_eq!(LocalePrefixes::redirect_max_age(), 3600);

        let _ = app;
    }

    #[laravel::test(app = empty)]
    async fn the_lifetime_of_the_redirects_follows_the_configuration(app: Application) {
        app.get("/servicios")
            .await
            .assert_header("cache-control", "max-age=3600");
    }
}
