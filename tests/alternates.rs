mod common;

use laravel::testing::prelude::*;

use common::{AssertsBody as _, app};

#[laravel::test(app = app)]
async fn the_page_is_listed_in_every_locale_in_the_configured_order(app: Application) {
    app.get("/es/alternativas/hola").await.assert_body(
        "en=http://localhost/alternates/hola\nes=http://localhost/es/alternativas/hola\nca=http://localhost/ca/alternatives/hola",
    );
}

#[laravel::test(app = app)]
async fn the_same_list_comes_from_any_locale(app: Application) {
    app.get("/ca/alternatives/hola").await.assert_body(
        "en=http://localhost/alternates/hola\nes=http://localhost/es/alternativas/hola\nca=http://localhost/ca/alternatives/hola",
    );
    app.get("/alternates/hola").await.assert_body(
        "en=http://localhost/alternates/hola\nes=http://localhost/es/alternativas/hola\nca=http://localhost/ca/alternatives/hola",
    );
}

#[laravel::test(app = app)]
async fn a_locale_without_the_route_is_left_out(app: Application) {
    app.get("/es/alternativas-relativas")
        .await
        .assert_body("en=/alternates-relative\nes=/es/alternativas-relativas");
}

#[laravel::test(app = app)]
async fn urls_can_be_relative(app: Application) {
    app.get("/alternates-relative")
        .await
        .assert_body("en=/alternates-relative\nes=/es/alternativas-relativas");
}

#[laravel::test(app = app)]
async fn parameters_can_be_overridden(app: Application) {
    // The route has no parameter, so the override becomes the query string of every locale.
    app.get("/es/alternativas-cambiadas")
        .await
        .assert_body("en=http://localhost/alternates-override?slug=custom\nes=http://localhost/es/alternativas-cambiadas?slug=custom");
}

#[laravel::test(app = app)]
async fn a_route_that_laralang_did_not_register_has_none(app: Application) {
    app.get("/plain-alternates").await.assert_body("0");
}

#[laravel::test(app = app)]
async fn outside_a_request_there_are_none(app: Application) {
    assert!(laralang::alternates().unwrap().is_empty());

    let _ = app;
}

#[laravel::test(app = app)]
async fn the_hreflang_links_are_built_with_the_head(app: Application) {
    let response = app.get("/es/cabecera").await;

    response.assert_ok();
    response.assert_see(r#"<link rel="alternate" href="http://localhost/head" hreflang="en">"#);
    response.assert_see(r#"<link rel="alternate" href="http://localhost/es/cabecera" hreflang="es">"#);
}
