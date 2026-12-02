#![allow(dead_code)]

use laralang::{
    LaralangConfig, LaralangServiceProvider, LocalizedResource, LocalizedRoute, ResourceHandlers, SetBrowserLocale,
    SetRouteLocale, SetSessionLocale, SetSmartLocale, locales,
};
use laralocale::{LaralocaleServiceProvider, LocaleConfig, get_locale};
use laravel::container::Registrar;
use laravel::foundation::{ApplicationBuilder, ServiceProvider};
use laravel::http::{IntoResponse, Request, Response};
use laravel::routing::Router;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::view::view;

/// Serves the tests' routes: every handler answers with the locale it saw.
pub struct Routes(pub fn(&mut Router));

impl ServiceProvider for Routes {
    fn register(&self, app: &mut Registrar) {
        app.routing().web(self.0);
    }
}

async fn seen(what: &str) -> String {
    format!("{what}:{}", get_locale())
}

async fn home() -> String {
    seen("home").await
}

async fn dashboard() -> String {
    seen("dashboard").await
}

async fn profile() -> String {
    seen("profile").await
}

async fn update_profile() -> String {
    seen("update-profile").await
}

async fn services() -> String {
    seen("services").await
}

async fn about() -> String {
    seen("about").await
}

async fn webhook() -> String {
    seen("webhook").await
}

async fn service(request: Request) -> String {
    format!("service/{}:{}", request.route("slug").unwrap_or_default(), get_locale())
}

async fn index() -> String {
    seen("photos.index").await
}

async fn create() -> String {
    seen("photos.create").await
}

async fn store() -> String {
    seen("photos.store").await
}

async fn show(request: Request) -> String {
    format!(
        "photos.show/{}:{}",
        request.route("photo").unwrap_or_default(),
        get_locale()
    )
}

async fn edit(request: Request) -> String {
    format!(
        "photos.edit/{}:{}",
        request.route("photo").unwrap_or_default(),
        get_locale()
    )
}

async fn update() -> String {
    seen("photos.update").await
}

async fn destroy() -> String {
    seen("photos.destroy").await
}

async fn page() -> laravel::Result<laravel::view::Html> {
    view("t::page", ()).render()
}

async fn service_page(request: Request) -> laravel::Result<laravel::view::Html> {
    let _ = request;

    view("t::page", ()).render()
}

async fn head_page() -> laravel::Result<laravel::view::Html> {
    laralang::merge_alternates()?;

    view("t::head", ()).render()
}

async fn alternates(request: Request) -> laravel::Result<Response> {
    let _ = request;
    let found = laralang::alternates()?;
    let lines: Vec<String> = found.iter().map(|(locale, url)| format!("{locale}={url}")).collect();

    Ok(lines.join("\n").into_response())
}

async fn relative_alternates() -> laravel::Result<Response> {
    let found = laralang::alternates_with((), false)?;
    let lines: Vec<String> = found.iter().map(|(locale, url)| format!("{locale}={url}")).collect();

    Ok(lines.join("\n").into_response())
}

async fn overridden_alternates() -> laravel::Result<Response> {
    let found = laralang::alternates_with([("slug", "custom")], true)?;
    let lines: Vec<String> = found.iter().map(|(locale, url)| format!("{locale}={url}")).collect();

    Ok(lines.join("\n").into_response())
}

async fn urls() -> laravel::Result<String> {
    Ok([
        laralang::route("dashboard", ())?,
        laralang::route("es.dashboard", ())?,
        laralang::route("services.show", [("slug", "hola")])?,
    ]
    .join("\n"))
}

async fn is() -> String {
    [
        laralang::route_is(&["services.is"]),
        laralang::route_is(&["es.services.is"]),
        laralang::route_is(&["fr.services.is"]),
        laralang::route_is(&["services*"]),
        laralang::route_is(&["es.services*"]),
        laralang::route_is(&["dashboard", "services.is"]),
        laralang::route_is(&["dashboard"]),
        laralang::route_is(&["*.services.is"]),
    ]
    .map(|matched| matched.to_string())
    .join(" ")
}

async fn ziggy() -> laravel::http::Json<serde_json::Value> {
    laravel::http::Json(laralang::ziggy())
}

async fn builtin() -> laravel::Result<laravel::view::Html> {
    view("t::builtin", ()).render()
}

async fn plain() -> String {
    seen("plain").await
}

async fn plain_alternates() -> laravel::Result<String> {
    Ok(laralang::alternates()?.len().to_string())
}

/// The routes of the application most tests use.
pub fn routes(route: &mut Router) {
    LocalizedRoute::get(route, "/", locales!["en", "es"], home).name("home");
    LocalizedRoute::get(route, "dashboard", locales!["en", "es" => "panel", "ca"], dashboard).name("dashboard");
    LocalizedRoute::get(
        route,
        "profile",
        locales!["en", "es" => "perfil", "ca" => "perfil-ca"],
        profile,
    )
    .name("profile");
    LocalizedRoute::r#match(
        route,
        &["PUT", "PATCH"],
        "profile",
        locales!["en", "es" => "perfil"],
        update_profile,
    )
    .name("profile.update");
    LocalizedRoute::post(
        route,
        "update-profile",
        locales!["en", "es" => "actualizar-perfil"],
        update_profile,
    )
    .name("update-profile");
    LocalizedRoute::get(
        route,
        "services",
        locales!["en", "es" => "servicios", "ca" => "serveis"],
        services,
    )
    .name("services");
    LocalizedRoute::get(
        route,
        "services/{slug}",
        locales!["en", "es" => "servicios/{slug}", "ca" => "serveis/{slug}"],
        service,
    )
    .name("services.show");
    LocalizedRoute::get(
        route,
        "about",
        locales!["en", "es" => "nosotros", "ca" => "nosaltres"],
        about,
    );
    LocalizedRoute::any(route, "webhook", locales!["en", "es" => "gancho"], webhook).name("webhook");
    LocalizedRoute::get(
        route,
        "page",
        locales!["en", "es" => "pagina", "ca" => "pagina-ca"],
        page,
    )
    .name("page");
    LocalizedRoute::get(route, "head", locales!["en", "es" => "cabecera"], head_page).name("head");
    LocalizedRoute::get(
        route,
        "alternates/{slug}",
        locales!["en", "es" => "alternativas/{slug}", "ca" => "alternatives/{slug}"],
        alternates,
    )
    .name("alternates");
    LocalizedRoute::get(
        route,
        "alternates-relative",
        locales!["en", "es" => "alternativas-relativas"],
        relative_alternates,
    )
    .name("alternates.relative");
    LocalizedRoute::get(
        route,
        "alternates-override",
        locales!["en", "es" => "alternativas-cambiadas"],
        overridden_alternates,
    )
    .name("alternates.override");
    LocalizedRoute::get(
        route,
        "services-page/{slug}",
        locales!["en", "es" => "servicios-pagina/{slug}"],
        service_page,
    )
    .name("services.page");
    LocalizedRoute::get(route, "urls", locales!["en", "es" => "urls-es"], urls).name("urls");
    LocalizedRoute::get(route, "is", locales!["en", "es" => "es-es"], is).name("services.is");
    LocalizedRoute::get(
        route,
        "only-spanish",
        locales!["es" => "solo-espanol", "ca" => "nomes-catala"],
        about,
    )
    .name("only");

    route.prefix("/zone").group(|route| {
        LocalizedRoute::get(route, "inside", locales!["en", "es" => "dentro"], plain).name("inside");
    });

    LocalizedRoute::prefix("admin").group(route, |route| {
        LocalizedRoute::get(route, "dashboard", locales!["en", "ca", "es" => "panel"], dashboard)
            .name("admin.dashboard");
    });

    LocalizedResource::make(
        route,
        "photos",
        locales!["en", "es" => ("fotos", "create" => "crear", "edit" => "editar")],
        photos(),
    );

    route.middleware(SetSessionLocale).group(|route| {
        route.get("/session-locale", plain);
    });
    route.middleware(SetBrowserLocale).group(|route| {
        route.get("/browser-locale", plain);
    });
    route.middleware(SetSmartLocale).group(|route| {
        route.get("/smart-plain", plain);
        LocalizedRoute::get(route, "smart", locales!["en", "es" => "inteligente"], dashboard).name("smart");
    });
    LocalizedRoute::get(route, "ziggy", locales!["en", "es" => "cremallera"], ziggy).name("ziggy");

    // A route of the application's own, which Laralang knows nothing about.
    route.get("/plain", plain);
    route.get("/builtin", builtin);
    route.get("/plain-alternates", plain_alternates);
    route.get("/en/foo", plain).middleware(SetRouteLocale::new());
}

pub fn photos() -> ResourceHandlers {
    ResourceHandlers::new()
        .index(index)
        .create(create)
        .store(store)
        .show(show)
        .edit(edit)
        .update(update)
        .destroy(destroy)
}

/// The application of most tests: English by default, Spanish and Catalan prefixed, the fallback on.
pub fn configure() -> ApplicationBuilder {
    configure_with(routes)
}

/// The same application with other routes.
pub fn configure_with(routes: fn(&mut Router)) -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("APP_URL", "http://localhost")])
        .with_providers(|providers| {
            providers.add(LaralocaleServiceProvider::new());
            providers.add(LaralangServiceProvider::new());
            providers.add(Routes(routes));
        })
        .with_views(|views, _| {
            views.namespace("t", "tests/views");
        })
        .with_config(|config, _| {
            config.section_mut::<LocaleConfig>().supported = ["en", "es", "ca"].map(str::to_owned).to_vec();

            let laralang = config.section_mut::<LaralangConfig>();

            laralang.fallback = true;
            laralang.prefixes.insert("es".to_owned(), "es".to_owned());
        })
}

pub fn app() -> Application {
    configure().create()
}

/// Every language prefixed, the default one included.
pub fn prefixed() -> Application {
    configure()
        .with_config(|config, _| {
            let prefixes = &mut config.section_mut::<LaralangConfig>().prefixes;

            prefixes.insert("en".to_owned(), "en".to_owned());
            prefixes.insert("es".to_owned(), "es".to_owned());
        })
        .create()
}

/// Spanish is the default language, so English is the one that gets a prefix.
pub fn spanish() -> Application {
    configure()
        .with_env("APP_LOCALE", "es")
        .with_config(|config, _| {
            config.section_mut::<LaralangConfig>().prefixes.clear();
        })
        .create()
}

/// A custom prefix for Spanish, and a locale list of its own.
pub fn custom() -> Application {
    configure()
        .with_config(|config, _| {
            let laralang = config.section_mut::<LaralangConfig>();

            laralang.prefixes.insert("es".to_owned(), "espanol".to_owned());
            laralang.locales = ["en", "es"].map(str::to_owned).to_vec();
        })
        .create()
}

/// An application without the fallback.
pub fn plain_fallback() -> Application {
    configure()
        .with_config(|config, _| {
            config.section_mut::<LaralangConfig>().fallback = false;
        })
        .create()
}

/// `assert_see` matches a substring, and a locale such as `en` is a substring of too much.
pub trait AssertsBody {
    fn assert_body(&self, expected: &str) -> &Self;
}

impl AssertsBody for TestResponse {
    fn assert_body(&self, expected: &str) -> &Self {
        self.assert_ok();
        assert_eq!(self.text(), expected);

        self
    }
}
