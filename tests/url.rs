mod common;

use laralang::{Params, has, route, route_with};
use laralocale::with_locale;
use laravel::testing::prelude::*;

use common::{AssertsBody as _, app, prefixed};

#[laravel::test(app = app)]
async fn a_route_name_with_its_locale_targets_that_language(app: Application) {
    assert_eq!(route("en.dashboard", ()).unwrap(), "http://localhost/dashboard");
    assert_eq!(route("es.dashboard", ()).unwrap(), "http://localhost/es/panel");
    assert_eq!(route("ca.profile", ()).unwrap(), "http://localhost/ca/perfil-ca");

    let _ = app;
}

#[laravel::test(app = app)]
async fn a_route_name_without_a_locale_resolves_to_the_current_one(app: Application) {
    assert_eq!(route("dashboard", ()).unwrap(), "http://localhost/dashboard");

    with_locale("es", async {
        assert_eq!(route("dashboard", ()).unwrap(), "http://localhost/es/panel");
        assert_eq!(
            route("update-profile", ()).unwrap(),
            "http://localhost/es/actualizar-perfil"
        );
    })
    .await;

    with_locale("ca", async {
        assert_eq!(route("services", ()).unwrap(), "http://localhost/ca/serveis");
    })
    .await;

    let _ = app;
}

#[laravel::test(app = app)]
async fn an_explicit_locale_wins_over_the_current_one(app: Application) {
    with_locale("es", async {
        assert_eq!(route("en.dashboard", ()).unwrap(), "http://localhost/dashboard");
    })
    .await;

    let _ = app;
}

#[laravel::test(app = app)]
async fn parameters_fill_the_uri(app: Application) {
    assert_eq!(
        route("es.services.show", [("slug", "hola")]).unwrap(),
        "http://localhost/es/servicios/hola"
    );
    assert_eq!(
        route("ca.services.show", Params::new().with("slug", "bon dia")).unwrap(),
        "http://localhost/ca/serveis/bon%20dia"
    );
    assert_eq!(
        route("services.show", Params::positional(["primero"])).unwrap(),
        "http://localhost/services/primero"
    );

    let _ = app;
}

#[laravel::test(app = app)]
async fn parameters_the_uri_does_not_name_become_the_query_string(app: Application) {
    assert_eq!(
        route("es.services", [("page", "2"), ("q", "a b")]).unwrap(),
        "http://localhost/es/servicios?page=2&q=a%20b"
    );

    let _ = app;
}

#[laravel::test(app = app)]
async fn a_relative_url_is_a_path(app: Application) {
    assert_eq!(route_with("es.services", (), false).unwrap(), "/es/servicios");
    assert_eq!(route_with("dashboard", (), false).unwrap(), "/dashboard");

    let _ = app;
}

#[laravel::test(app = app)]
async fn a_missing_parameter_is_an_error(app: Application) {
    let error = route("es.services.show", ()).unwrap_err();

    assert!(error.to_string().contains("slug"), "{error}");

    let _ = app;
}

#[laravel::test(app = app)]
async fn an_unknown_route_is_an_error(app: Application) {
    let error = route("nope", ()).unwrap_err();

    assert!(error.to_string().contains("nope"), "{error}");
    assert!(route("fr.dashboard", ()).is_err());

    let _ = app;
}

#[laravel::test(app = app)]
async fn has_looks_at_the_current_locale_for_unprefixed_names(app: Application) {
    assert!(has("dashboard"));
    assert!(has("es.dashboard"));
    assert!(!has("fr.dashboard"));
    assert!(!has("only"));

    with_locale("es", async {
        assert!(has("only"));
    })
    .await;

    let _ = app;
}

#[laravel::test(app = prefixed)]
async fn urls_follow_the_prefix_of_every_language(app: Application) {
    assert_eq!(route("dashboard", ()).unwrap(), "http://localhost/en/dashboard");
    assert_eq!(route("es.dashboard", ()).unwrap(), "http://localhost/es/panel");

    let _ = app;
}

#[laravel::test(app = app)]
async fn the_urls_built_in_a_request_follow_its_locale(app: Application) {
    app.get("/es/urls-es")
        .await
        .assert_body("http://localhost/es/panel\nhttp://localhost/es/panel\nhttp://localhost/es/servicios/hola");
    app.get("/urls")
        .await
        .assert_body("http://localhost/dashboard\nhttp://localhost/es/panel\nhttp://localhost/services/hola");
}

#[laravel::test(app = app)]
async fn route_is_ignores_the_locale_of_the_route(app: Application) {
    app.get("/is")
        .await
        .assert_body("true false false true false true false true");
    app.get("/es/es-es")
        .await
        .assert_body("true true false true true true false true");
}

#[laravel::test(app = app)]
async fn route_is_is_false_outside_a_localized_route(app: Application) {
    assert!(!laralang::route_is(&["dashboard"]));

    let _ = app;
}
