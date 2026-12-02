mod common;

use laravel::testing::prelude::*;

use common::{AssertsBody as _, app};

#[laravel::test(app = app)]
async fn the_session_middleware_reads_only_the_session(app: Application) {
    app.get("/session-locale")
        .header("accept-language", "es")
        .await
        .assert_body("plain:en");
    app.get("/session-locale?locale=ca").await.assert_body("plain:en");
    app.get("/session-locale")
        .with_session(json!({ "locale": "es" }))
        .await
        .assert_body("plain:es");
}

#[laravel::test(app = app)]
async fn the_session_middleware_ignores_a_locale_that_is_not_configured(app: Application) {
    app.get("/session-locale")
        .with_session(json!({ "locale": "fr" }))
        .await
        .assert_body("plain:en");
}

#[laravel::test(app = app)]
async fn the_browser_middleware_reads_the_browser_once_and_stores_it(app: Application) {
    app.get("/browser-locale")
        .header("accept-language", "es-ES,es;q=0.9")
        .await
        .assert_body("plain:es")
        .assert_session_has("locale", "es");
}

#[laravel::test(app = app)]
async fn the_browser_middleware_prefers_what_is_stored(app: Application) {
    app.get("/browser-locale")
        .with_session(json!({ "locale": "ca" }))
        .header("accept-language", "es")
        .await
        .assert_body("plain:ca");
}

#[laravel::test(app = app)]
async fn the_browser_middleware_falls_back_to_the_default(app: Application) {
    app.get("/browser-locale")
        .header("accept-language", "de")
        .await
        .assert_body("plain:en");
}

#[laravel::test(app = app)]
async fn the_smart_middleware_prefers_the_prefix_then_the_browser(app: Application) {
    app.get("/es/inteligente")
        .header("accept-language", "ca")
        .await
        .assert_body("dashboard:es");
    app.get("/smart-plain")
        .header("accept-language", "ca")
        .await
        .assert_body("plain:ca");
}

#[laravel::test(app = app)]
async fn stacking_the_middleware_does_not_redirect_twice(app: Application) {
    // `smart` has the group's middleware and its own, and the page still answers once.
    app.get("/smart").await.assert_body("dashboard:en");
    app.get("/es/inteligente").await.assert_ok();
}
