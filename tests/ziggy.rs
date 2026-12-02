mod common;

use laravel::testing::prelude::*;
use serde_json::Value;

use common::app;

async fn payload(app: &Application, path: &str) -> Value {
    serde_json::from_str(&app.get(path).await.text()).expect("a JSON payload")
}

#[laravel::test(app = app)]
async fn every_route_is_exposed_under_its_full_name(app: Application) {
    let payload = payload(&app, "/ziggy").await;

    assert_eq!(payload["routes"]["en.dashboard"]["uri"], "dashboard");
    assert_eq!(payload["routes"]["es.dashboard"]["uri"], "es/panel");
    assert_eq!(payload["routes"]["es.services.show"]["uri"], "es/servicios/{slug}");
    assert_eq!(payload["routes"]["es.services.show"]["parameters"][0], "slug");
    assert_eq!(payload["routes"]["en.dashboard"]["methods"][0], "GET");
    assert_eq!(payload["routes"]["en.dashboard"]["methods"][1], "HEAD");
    assert_eq!(payload["url"], "http://localhost");
}

#[laravel::test(app = app)]
async fn the_routes_of_the_current_locale_are_also_exposed_unprefixed(app: Application) {
    let spanish = payload(&app, "/es/cremallera").await;

    assert_eq!(spanish["routes"]["dashboard"]["uri"], "es/panel");
    assert_eq!(spanish["routes"]["es.dashboard"]["uri"], "es/panel");
    assert_eq!(spanish["locale"], "es");

    let english = payload(&app, "/ziggy").await;

    assert_eq!(english["routes"]["dashboard"]["uri"], "dashboard");
}

#[laravel::test(app = app)]
async fn a_name_that_exists_is_not_replaced_by_an_alias(app: Application) {
    let payload = payload(&app, "/es/cremallera").await;

    // `es.services` and `es.services.show` are different names, and the alias `services` is not
    // `services.show`.
    assert_eq!(payload["routes"]["services"]["uri"], "es/servicios");
    assert_eq!(payload["routes"]["services.show"]["uri"], "es/servicios/{slug}");
}
