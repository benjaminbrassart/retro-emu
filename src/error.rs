use std::{error, fmt, path};

#[derive(Debug)]
pub struct WithPath<E> {
    path: path::PathBuf,
    inner: E,
}

impl<E> WithPath<E> {
    pub fn new<P>(path: P, inner: E) -> Self
    where
        P: Into<path::PathBuf>,
    {
        Self {
            path: path.into(),
            inner,
        }
    }
}

impl<E> fmt::Display for WithPath<E>
where
    E: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{path}: {err}",
            path = self.path.display(),
            err = self.inner
        )
    }
}

impl<E> error::Error for WithPath<E>
where
    E: error::Error + 'static,
{
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        Some(&self.inner)
    }
}
