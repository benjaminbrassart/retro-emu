//! Extensions for the Result type
//!
//! This module is analogous to a subset of the anyhow crate.

use std::{error, fmt};

#[derive(Debug)]
pub struct WithContext<E, C> {
    inner: E,
    context: C,
}

impl<E, C> WithContext<E, C> {
    pub fn new(context: C, inner: E) -> Self {
        Self { context, inner }
    }
}

impl<E, C> fmt::Display for WithContext<E, C>
where
    E: fmt::Display,
    C: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{context}: {err}",
            context = self.context,
            err = self.inner,
        )
    }
}

impl<E, C> error::Error for WithContext<E, C>
where
    E: error::Error + 'static,
    C: fmt::Display + fmt::Debug,
{
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        Some(&self.inner)
    }
}

pub trait WithContextExt<T, E> {
    fn context<C>(self, context: C) -> Result<T, WithContext<E, C>>
    where
        C: fmt::Display;

    fn with_context<C, F>(self, f: F) -> Result<T, WithContext<E, C>>
    where
        C: fmt::Display,
        F: FnOnce() -> C;
}

impl<T, E> WithContextExt<T, E> for Result<T, E> {
    fn context<C>(self, context: C) -> Result<T, WithContext<E, C>>
    where
        C: fmt::Display,
    {
        self.map_err(|err| WithContext::new(context, err))
    }

    fn with_context<C, F>(self, f: F) -> Result<T, WithContext<E, C>>
    where
        C: fmt::Display,
        F: FnOnce() -> C,
    {
        self.map_err(|err| WithContext::new(f(), err))
    }
}
