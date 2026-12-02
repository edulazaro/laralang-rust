mod common;

use laravel::testing::prelude::*;

use common::{AssertsBody as _, app};

#[laravel::test(app = app)]
async fn the_locale_of_the_url_is_the_one_the_handler_sees(app: Application) {
    app.get("/es/servicios").await.assert_body("services:es");
    app.get("/ca/serveis").await.assert_body("services:ca");
    app.get("/services").await.assert_body("services:en");
}

#[laravel::test(app = app)]
async fn the_url_wins_over_what_the_browser_asks_for(app: Application) {
    app.get("/es/servicios")
        .header("accept-language", "ca,en;q=0.5")
        .await
        .assert_body("services:es");
    app.get("/services")
        .header("accept-language", "es")
        .await
        .assert_body("services:en");
}

#[laravel::test(app = app)]
async fn the_url_wins_over_the_query_string_and_the_cookie(app: Application) {
    app.get("/es/servicios?locale=ca").await.assert_body("services:es");
    app.get("/es/servicios")
        .cookie("locale", "ca")
        .await
        .assert_body("services:es");
}

#[laravel::test(app = app)]
async fn the_locale_is_stored_in_the_session(app: Application) {
    app.get("/es/servicios").await.assert_session_has("locale", "es");
    app.get("/ca/serveis").await.assert_session_has("locale", "ca");
}

#[laravel::test(app = app)]
async fn a_plain_page_remembers_the_choice_through_laralocale(app: Application) {
    app.get("/plain")
        .with_session(json!({ "locale": "ca" }))
        .await
        .assert_body("plain:ca");
}

#[laravel::test(app = app)]
async fn the_default_locale_prefix_is_redirected_away(app: Application) {
    app.get("/en/foo")
        .await
        .assert_status(301)
        .assert_redirect_to("http://localhost/foo")
        .assert_header("cache-control", "max-age=86400");
}

#[laravel::test(app = app)]
async fn the_redirect_keeps_the_query_string(app: Application) {
    app.get("/en/foo?a=1&b=2")
        .await
        .assert_status(301)
        .assert_redirect_to("http://localhost/foo?a=1&b=2");
}

#[laravel::test(app = app)]
async fn requests_do_not_see_each_others_locale(app: Application) {
    let (spanish, english, catalan) =
        tokio::join!(app.get("/es/servicios"), app.get("/services"), app.get("/ca/serveis"),);

    spanish.assert_body("services:es");
    english.assert_body("services:en");
    catalan.assert_body("services:ca");
}
