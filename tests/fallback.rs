mod common;

use laravel::testing::prelude::*;

use common::{app, plain_fallback, prefixed};

#[laravel::test(app = app)]
async fn a_path_that_lives_under_another_locale_is_rescued(app: Application) {
    app.get("/servicios")
        .await
        .assert_status(301)
        .assert_redirect_to("http://localhost/es/servicios");
}

#[laravel::test(app = app)]
async fn a_path_with_the_wrong_prefix_is_rescued(app: Application) {
    app.get("/ca/servicios")
        .await
        .assert_status(301)
        .assert_redirect_to("http://localhost/es/servicios");
}

#[laravel::test(app = app)]
async fn a_prefixed_path_of_the_default_locale_is_rescued(app: Application) {
    app.get("/es/services")
        .await
        .assert_status(301)
        .assert_redirect_to("http://localhost/services");
}

#[laravel::test(app = app)]
async fn route_parameters_are_honoured(app: Application) {
    app.get("/servicios/piso-centro")
        .await
        .assert_status(301)
        .assert_redirect_to("http://localhost/es/servicios/piso-centro");
    app.get("/ca/services/piso-centro")
        .await
        .assert_status(301)
        .assert_redirect_to("http://localhost/services/piso-centro");
}

#[laravel::test(app = app)]
async fn the_query_string_travels_untouched(app: Application) {
    app.get("/servicios?utm_source=x&page=2")
        .await
        .assert_redirect_to("http://localhost/es/servicios?utm_source=x&page=2");
}

#[laravel::test(app = app)]
async fn the_default_locale_wins_when_several_match(app: Application) {
    // `services/{slug}` exists as /services/x for the default locale and /ca/serveis/x for Catalan.
    app.get("/es/services/x")
        .await
        .assert_redirect_to("http://localhost/services/x");
}

#[laravel::test(app = app)]
async fn the_configured_order_decides_when_the_default_does_not_match(app: Application) {
    // `nosotros` is the Spanish path of `about`; the Catalan one is `nosaltres`.
    app.get("/nosotros")
        .await
        .assert_redirect_to("http://localhost/es/nosotros");
    app.get("/nosaltres")
        .await
        .assert_redirect_to("http://localhost/ca/nosaltres");
}

#[laravel::test(app = app)]
async fn an_unknown_path_is_still_a_404(app: Application) {
    app.get("/this-does-not-exist").await.assert_not_found();
    app.get("/es/this-does-not-exist").await.assert_not_found();
}

#[laravel::test(app = app)]
async fn a_request_with_a_body_is_left_alone(app: Application) {
    app.post("/servicios").await.assert_not_found();
}

#[laravel::test(app = app)]
async fn permanent_redirects_carry_a_bounded_cache_lifetime(app: Application) {
    app.get("/servicios")
        .await
        .assert_header("cache-control", "max-age=86400");
}

#[laravel::test(app = plain_fallback)]
async fn it_is_only_registered_when_asked_for(app: Application) {
    app.get("/servicios").await.assert_not_found();
}

#[laravel::test(app = prefixed)]
async fn the_root_goes_to_the_language_of_the_visitor(app: Application) {
    app.get("/")
        .header("accept-language", "es-ES,es;q=0.9")
        .await
        .assert_status(302)
        .assert_redirect_to("http://localhost/es")
        .assert_header("vary", "accept-language")
        .assert_header("cache-control", "no-store, private");
}

#[laravel::test(app = prefixed)]
async fn the_root_falls_back_to_the_default_language(app: Application) {
    app.get("/")
        .header("accept-language", "de-DE,de;q=0.9")
        .await
        .assert_status(302)
        .assert_redirect_to("http://localhost/en");
}

#[laravel::test(app = prefixed)]
async fn the_root_honours_a_stored_choice(app: Application) {
    app.get("/")
        .with_session(json!({ "locale": "es" }))
        .header("accept-language", "en-GB,en;q=0.9")
        .await
        .assert_redirect_to("http://localhost/es");
}

#[laravel::test(app = prefixed)]
async fn an_unprefixed_url_is_still_rescued(app: Application) {
    app.get("/nosotros")
        .await
        .assert_status(301)
        .assert_redirect_to("http://localhost/es/nosotros");
    app.get("/about")
        .await
        .assert_status(301)
        .assert_redirect_to("http://localhost/en/about");
}
