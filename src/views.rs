use laravel::view::minijinja::value::{Kwargs, Rest, ValueKind};
use laravel::view::minijinja::{Environment, Error, ErrorKind, State, Value};

use crate::params::Params;
use crate::registry::Registry;
use crate::{alternates, current, url};

fn failure(error: impl std::fmt::Display) -> Error {
    Error::new(ErrorKind::InvalidOperation, error.to_string())
}

/// The route parameters a template gave: a map or a list as the second argument, and the rest as
/// keyword arguments.
fn params(rest: &[Value], kwargs: &Kwargs) -> Result<(Params, bool), Error> {
    let mut params = Params::new();
    let mut absolute = true;

    if let Some(first) = rest.first() {
        match first.kind() {
            ValueKind::Map => {
                for key in first.try_iter().map_err(failure)? {
                    let value = first.get_item(&key).map_err(failure)?;

                    params.set(key.to_string(), value.to_string());
                }
            }
            ValueKind::Seq | ValueKind::Iterable => {
                params
                    .positional
                    .extend(first.try_iter().map_err(failure)?.map(|value| value.to_string()));
            }
            ValueKind::Undefined | ValueKind::None => {}
            _ => params.positional.push(first.to_string()),
        }
    }

    if let Some(flag) = rest.get(1) {
        absolute = flag.is_true();
    }

    for key in kwargs.args() {
        let value: Value = kwargs.get(key)?;

        if key == "absolute" {
            absolute = value.is_true();
        } else {
            params.set(key.to_owned(), value.to_string());
        }
    }

    Ok((params, absolute))
}

pub(crate) fn register(environment: &mut Environment<'static>) {
    let previous = environment
        .globals()
        .find(|(name, _)| *name == "route")
        .map(|(_, value)| value);

    environment.add_function(
        "route",
        move |state: &State, name: Value, rest: Rest<Value>, kwargs: Kwargs| -> Result<Value, Error> {
            if let (Some(registry), Some(label)) = (Registry::try_current(), name.as_str())
                && url::find(&registry, label).is_some()
            {
                let (params, absolute) = params(&rest, &kwargs)?;

                return url::url_in(&registry, label, params, absolute)
                    .map(Value::from)
                    .map_err(failure);
            }

            let Some(previous) = &previous else {
                return Err(failure(format!("the route `{name}` is not defined")));
            };
            let mut arguments = vec![name];

            arguments.extend(rest.iter().cloned());

            if kwargs.args().next().is_some() {
                arguments.push(Value::from(kwargs));
            }

            previous.call(state, &arguments)
        },
    );

    environment.add_function(
        "laralang_alternates",
        |rest: Rest<Value>, kwargs: Kwargs| -> Result<Value, Error> {
            let (params, absolute) = params(&rest, &kwargs)?;
            let found = alternates::alternates_with(params, absolute).map_err(failure)?;

            Ok(Value::from_iter(
                found.into_iter().map(|(locale, url)| (locale, Value::from(url))),
            ))
        },
    );

    environment.add_function("route_is", |patterns: Rest<String>| {
        let patterns: Vec<&str> = patterns.iter().map(String::as_str).collect();

        url::route_is(&patterns) && current::get().is_some()
    });
}
