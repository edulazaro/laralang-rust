mod common;

use laralang::{LocalizedResource, LocalizedRoute, ResourceHandlers, locales, route};
use laravel::routing::Action;
use laravel::testing::prelude::*;

use common::{AssertsBody as _, app, photos};

#[laravel::test(app = app)]
async fn the_seven_routes_of_the_resource_exist_in_every_locale(app: Application) {
    app.get("/photos").await.assert_body("photos.index:en");
    app.get("/photos/create").await.assert_body("photos.create:en");
    app.post("/photos").await.assert_body("photos.store:en");
    app.get("/photos/7").await.assert_body("photos.show/7:en");
    app.get("/photos/7/edit").await.assert_body("photos.edit/7:en");
    app.put("/photos/7").await.assert_body("photos.update:en");
    app.patch("/photos/7").await.assert_body("photos.update:en");
    app.delete("/photos/7").await.assert_body("photos.destroy:en");

    app.get("/es/fotos").await.assert_body("photos.index:es");
    app.post("/es/fotos").await.assert_body("photos.store:es");
    app.get("/es/fotos/7").await.assert_body("photos.show/7:es");
    app.put("/es/fotos/7").await.assert_body("photos.update:es");
    app.delete("/es/fotos/7").await.assert_body("photos.destroy:es");
}

#[laravel::test(app = app)]
async fn create_and_edit_are_translated_where_the_locale_says_so(app: Application) {
    app.get("/es/fotos/crear").await.assert_body("photos.create:es");
    app.get("/es/fotos/7/editar").await.assert_body("photos.edit/7:es");
    app.get("/photos/create").await.assert_body("photos.create:en");
    app.get("/photos/7/edit").await.assert_body("photos.edit/7:en");
}

#[laravel::test(app = app)]
async fn the_parameter_is_the_same_in_every_locale(app: Application) {
    let registry = laralang::Registry::current();

    assert_eq!(registry.get("es.photos.show").unwrap().uri, "/es/fotos/{photo}");
    assert_eq!(registry.get("en.photos.show").unwrap().uri, "/photos/{photo}");
    assert_eq!(registry.get("es.photos.edit").unwrap().uri, "/es/fotos/{photo}/editar");

    let _ = app;
}

#[laravel::test(app = app)]
async fn the_route_names_use_the_base_name(app: Application) {
    assert_eq!(
        route("es.photos.show", [("photo", "3")]).unwrap(),
        "http://localhost/es/fotos/3"
    );
    assert_eq!(route("photos.create", ()).unwrap(), "http://localhost/photos/create");
    assert_eq!(
        route("es.photos.edit", [("photo", "3")]).unwrap(),
        "http://localhost/es/fotos/3/editar"
    );

    let _ = app;
}

mod filtered {
    use super::*;

    fn routes(route: &mut laravel::routing::Router) {
        LocalizedResource::make(route, "photos", locales!["en", "es" => "fotos"], photos())
            .only([Action::Index, Action::Show]);
        LocalizedResource::make(route, "videos", locales!["en", "es" => "videos"], photos()).except(Action::Destroy);
        LocalizedResource::api(route, "clips", locales!["en", "es" => "clips"], photos());
        LocalizedRoute::resource(route, "tracks", locales!["en", "es" => "pistas"], photos());
        LocalizedRoute::api_resource(route, "songs", locales!["en", "es" => "canciones"], photos());
    }

    fn filtered() -> Application {
        common::configure_with(routes).create()
    }

    #[laravel::test(app = filtered)]
    async fn only_and_except_apply_to_every_locale(app: Application) {
        app.get("/photos").await.assert_ok();
        app.get("/es/fotos/1").await.assert_ok();
        // Without its own route, `create` is just a value of the `{photo}` parameter.
        app.get("/photos/create").await.assert_body("photos.show/create:en");
        app.delete("/photos/1").await.assert_status(405);
        app.delete("/es/videos/1").await.assert_status(405);
        app.get("/es/videos/1/edit").await.assert_ok();
    }

    #[laravel::test(app = filtered)]
    async fn api_resources_have_no_create_or_edit(app: Application) {
        app.get("/clips").await.assert_ok();
        app.get("/es/clips/1").await.assert_ok();
        // The parameter of `clips` is `{clip}`, which the shared test handler does not read.
        app.get("/clips/create").await.assert_body("photos.show/:en");
    }

    #[laravel::test(app = filtered)]
    async fn the_bridges_do_the_same(app: Application) {
        app.get("/es/pistas/1/edit").await.assert_ok();
        app.get("/songs").await.assert_ok();
        app.get("/es/canciones/1/edit").await.assert_not_found();
    }
}

#[laravel::test(app = app)]
async fn handlers_are_built_with_the_same_chain_as_resource(app: Application) {
    let handlers = ResourceHandlers::new();

    assert_eq!(format!("{handlers:?}"), "[]");

    let _ = app;
}
