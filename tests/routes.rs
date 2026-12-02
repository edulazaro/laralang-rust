mod common;

use laravel::testing::prelude::*;

use common::{AssertsBody as _, app, custom, prefixed, spanish};

#[laravel::test(app = app)]
async fn the_default_locale_has_no_prefix(app: Application) {
    app.get("/dashboard").await.assert_body("dashboard:en");
    app.get("/profile").await.assert_body("profile:en");
}

#[laravel::test(app = app)]
async fn the_other_locales_are_prefixed_with_their_code_and_translated(app: Application) {
    app.get("/es/panel").await.assert_body("dashboard:es");
    app.get("/es/perfil").await.assert_body("profile:es");
    app.get("/ca/perfil-ca").await.assert_body("profile:ca");
}

#[laravel::test(app = app)]
async fn a_locale_without_a_translation_reuses_the_base_uri(app: Application) {
    app.get("/ca/about").await.assert_redirect_to("http://localhost/about");
    app.get("/es/nosotros").await.assert_body("about:es");
    app.get("/nosotros")
        .await
        .assert_redirect_to("http://localhost/es/nosotros");
}

#[laravel::test(app = app)]
async fn the_root_is_localized(app: Application) {
    app.get("/").await.assert_body("home:en");
    app.get("/es").await.assert_body("home:es");
}

#[laravel::test(app = app)]
async fn the_router_wrong_locale_is_not_served(app: Application) {
    app.get("/es/dashboard")
        .await
        .assert_redirect_to("http://localhost/dashboard");
    app.get("/panel").await.assert_redirect_to("http://localhost/es/panel");
}

#[laravel::test(app = app)]
async fn one_route_per_verb_and_locale(app: Application) {
    app.post("/update-profile").await.assert_body("update-profile:en");
    app.post("/es/actualizar-perfil").await.assert_body("update-profile:es");
    app.put("/profile").await.assert_body("update-profile:en");
    app.patch("/es/perfil").await.assert_body("update-profile:es");
    app.get("/update-profile").await.assert_status(405);
}

#[laravel::test(app = app)]
async fn any_answers_every_verb_in_every_locale(app: Application) {
    app.get("/webhook").await.assert_body("webhook:en");
    app.post("/webhook").await.assert_body("webhook:en");
    app.delete("/es/gancho").await.assert_body("webhook:es");
}

#[laravel::test(app = app)]
async fn parameters_travel_in_every_locale(app: Application) {
    app.get("/services/hola").await.assert_body("service/hola:en");
    app.get("/es/servicios/hola").await.assert_body("service/hola:es");
    app.get("/ca/serveis/hola").await.assert_body("service/hola:ca");
}

#[laravel::test(app = app)]
async fn the_group_prefix_goes_after_the_locale(app: Application) {
    app.get("/admin/dashboard").await.assert_body("dashboard:en");
    app.get("/ca/admin/dashboard").await.assert_body("dashboard:ca");
    app.get("/es/admin/panel").await.assert_body("dashboard:es");
    app.get("/admin/es/panel").await.assert_not_found();
}

#[laravel::test(app = app)]
async fn the_registry_records_each_route_with_its_uri(app: Application) {
    let registry = laralang::Registry::current();
    let uri = |name: &str| registry.get(name).map(|entry| entry.uri.clone());

    assert_eq!(uri("en.dashboard").as_deref(), Some("/dashboard"));
    assert_eq!(uri("es.dashboard").as_deref(), Some("/es/panel"));
    assert_eq!(uri("es.admin.dashboard").as_deref(), Some("/es/admin/panel"));
    assert_eq!(uri("ca.admin.dashboard").as_deref(), Some("/ca/admin/dashboard"));
    assert_eq!(uri("es.services.show").as_deref(), Some("/es/servicios/{slug}"));
    assert_eq!(uri("fr.dashboard"), None);

    let _ = app;
}

#[laravel::test(app = app)]
async fn a_route_declared_in_a_subset_of_locales_has_no_other(app: Application) {
    app.get("/es/solo-espanol").await.assert_body("about:es");
    app.get("/ca/nomes-catala").await.assert_body("about:ca");
    app.get("/solo-espanol")
        .await
        .assert_redirect_to("http://localhost/es/solo-espanol");
}

#[laravel::test(app = app)]
async fn plain_routes_keep_working(app: Application) {
    app.get("/plain").await.assert_body("plain:en");
}

#[laravel::test(app = prefixed)]
async fn every_language_can_be_prefixed(app: Application) {
    app.get("/en/dashboard").await.assert_body("dashboard:en");
    app.get("/es/panel").await.assert_body("dashboard:es");
    app.get("/dashboard")
        .await
        .assert_redirect_to("http://localhost/en/dashboard");
}

#[laravel::test(app = spanish)]
async fn the_default_locale_is_the_one_of_the_configuration(app: Application) {
    // Spanish is the default now, so it lives at the root and English is the one prefixed.
    app.get("/dashboard")
        .await
        .assert_redirect_to("http://localhost/en/dashboard");
    app.get("/panel").await.assert_body("dashboard:es");
    app.get("/en/dashboard").await.assert_body("dashboard:en");
}

#[laravel::test(app = custom)]
async fn a_prefix_in_the_configuration_is_used_literally(app: Application) {
    app.get("/espanol/panel").await.assert_body("dashboard:es");
    app.get("/es/panel").await.assert_not_found();
}

#[laravel::test(app = app)]
async fn a_router_prefix_goes_first_and_the_registry_knows_it(app: Application) {
    // `Router::prefix` cannot put its prefix after the locale's, but the URLs stay right.
    app.get("/zone/inside").await.assert_body("plain:en");
    app.get("/zone/es/dentro").await.assert_body("plain:es");
    assert_eq!(
        laralang::route("es.inside", ()).unwrap(),
        "http://localhost/zone/es/dentro"
    );
    assert_eq!(laralang::route("inside", ()).unwrap(), "http://localhost/zone/inside");
}
