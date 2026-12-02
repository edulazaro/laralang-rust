/// One locale of a localized route: its path, and for a resource, its translated segments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocaleDefinition {
    /// The locale.
    pub locale: String,
    /// The translated path, or `None` to reuse the route's own.
    pub uri: Option<String>,
    /// The translated segments of a resource, such as `create` and `edit`.
    pub verbs: Vec<(String, String)>,
}

/// The locales a route is registered for, each with its own path when it has one.
///
/// This is the second parameter of `LocalizedRoute::get()` in PHP, written there as
/// `['en', 'es' => 'panel']`. Build it with the [`locales!`](crate::locales!) macro, which reads the
/// same way:
///
/// ```
/// use laralang::locales;
///
/// let locales = locales!["en", "fr", "es" => "panel"];
/// # let _ = locales;
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Locales(pub(crate) Vec<LocaleDefinition>);

impl Locales {
    /// No locales yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// A locale that reuses the route's own path.
    #[must_use]
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.0.push(LocaleDefinition {
            locale: locale.into(),
            uri: None,
            verbs: Vec::new(),
        });

        self
    }

    /// A locale with a path of its own.
    #[must_use]
    pub fn translate(self, locale: impl Into<String>, uri: impl Into<String>) -> Self {
        self.translate_with(locale, uri, std::iter::empty::<(&str, &str)>())
    }

    /// A locale with a path of its own and translated resource segments, such as
    /// `[("create", "crear"), ("edit", "editar")]`.
    #[must_use]
    pub fn translate_with<V: AsRef<str>, T: AsRef<str>>(
        mut self,
        locale: impl Into<String>,
        uri: impl Into<String>,
        verbs: impl IntoIterator<Item = (V, T)>,
    ) -> Self {
        self.0.push(LocaleDefinition {
            locale: locale.into(),
            uri: Some(uri.into()),
            verbs: verbs
                .into_iter()
                .map(|(verb, translation)| (verb.as_ref().to_owned(), translation.as_ref().to_owned()))
                .collect(),
        });

        self
    }

    /// The locales, in the order they were given.
    pub fn iter(&self) -> impl Iterator<Item = &LocaleDefinition> {
        self.0.iter()
    }
}

impl<const N: usize> From<[&str; N]> for Locales {
    fn from(locales: [&str; N]) -> Self {
        locales.into_iter().fold(Self::new(), Self::locale)
    }
}

impl<const N: usize> From<[(&str, &str); N]> for Locales {
    fn from(locales: [(&str, &str); N]) -> Self {
        locales
            .into_iter()
            .fold(Self::new(), |locales, (locale, uri)| locales.translate(locale, uri))
    }
}

/// Write the locales of a route as PHP does: a bare locale reuses the route's path, and
/// `"es" => "panel"` gives that locale its own.
///
/// ```
/// use laralang::locales;
///
/// let routes = locales!["en", "es" => "panel"];
/// let resources = locales![
///     "en",
///     "es" => ("fotos", "create" => "crear", "edit" => "editar"),
/// ];
/// # let _ = (routes, resources);
/// ```
#[macro_export]
macro_rules! locales {
    (@items $locales:ident;) => {
        $locales
    };
    (@items $locales:ident; $locale:literal => ($uri:expr $(, $verb:literal => $translation:expr)* $(,)?) $(, $($rest:tt)*)?) => {{
        let verbs: ::std::vec::Vec<(&str, ::std::string::String)> =
            ::std::vec![$(($verb, ::std::string::String::from($translation))),*];
        let $locales = $locales.translate_with($locale, $uri, verbs);
        $crate::locales!(@items $locales; $($($rest)*)?)
    }};
    (@items $locales:ident; $locale:literal => $uri:expr $(, $($rest:tt)*)?) => {{
        let $locales = $locales.translate($locale, $uri);
        $crate::locales!(@items $locales; $($($rest)*)?)
    }};
    (@items $locales:ident; $locale:literal $(, $($rest:tt)*)?) => {{
        let $locales = $locales.locale($locale);
        $crate::locales!(@items $locales; $($($rest)*)?)
    }};
    () => {
        $crate::Locales::new()
    };
    ($($items:tt)+) => {{
        let locales = $crate::Locales::new();
        $crate::locales!(@items locales; $($items)+)
    }};
}
