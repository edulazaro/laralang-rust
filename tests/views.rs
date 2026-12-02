mod common;

use laravel::testing::prelude::*;

use common::app;

#[laravel::test(app = app)]
async fn the_route_function_builds_urls_in_the_language_of_the_request(app: Application) {
    let page = app.get("/es/pagina").await;

    page.assert_ok();
    page.assert_see("dashboard=http://localhost/es/panel");
    page.assert_see("spanish=http://localhost/es/panel");
    page.assert_see("post=http://localhost/es/servicios/hola");

    let page = app.get("/page").await;

    page.assert_see("dashboard=http://localhost/dashboard");
    page.assert_see("spanish=http://localhost/es/panel");
    page.assert_see("post=http://localhost/services/hola");
}

#[laravel::test(app = app)]
async fn the_route_function_takes_a_map_a_value_or_keywords(app: Application) {
    let page = app.get("/es/pagina").await;

    page.assert_see("mapped=http://localhost/es/servicios/mapa");
    page.assert_see("positional=http://localhost/es/servicios/pos");
    page.assert_see("query=http://localhost/es/servicios?page=2");
}

#[laravel::test(app = app)]
async fn the_third_argument_makes_the_url_relative(app: Application) {
    app.get("/es/pagina").await.assert_see("relative=/es/servicios\n");
}

#[laravel::test(app = app)]
async fn laralang_alternates_lists_every_locale(app: Application) {
    let page = app.get("/ca/pagina-ca").await;

    page.assert_see(r#"<link rel="alternate" hreflang="en" href="http://localhost/page">"#);
    page.assert_see(r#"<link rel="alternate" hreflang="es" href="http://localhost/es/pagina">"#);
    page.assert_see(r#"<link rel="alternate" hreflang="ca" href="http://localhost/ca/pagina-ca">"#);
    page.assert_see(r#"<html lang="ca">"#);
}

#[laravel::test(app = app)]
async fn route_is_works_in_views(app: Application) {
    app.get("/es/pagina").await.assert_see("is=true/false");
}

#[laravel::test(app = app)]
async fn the_frameworks_own_route_function_still_works(app: Application) {
    app.get("/builtin").await.assert_see("http://localhost/builtin|");
}
