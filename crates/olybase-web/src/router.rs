mod axum;

use std::collections::HashSet;
pub use http::Method;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum RouterError {
    #[error("method {0} is not supported by the target framework")]
    UnsupportedMethod(Method),
    #[error("duplicate route: {method} {path}")]
    DuplicateRoute {
        method: Method,
        path: String,
    },
    #[error("route path must start with '/': {0:?}")]
    InvalidPath(String),
}

pub trait IntoHandler<H, Args> {
    fn into_handler(self, method: &Method) -> Result<H, RouterError>;
}

#[derive(Debug, Clone)]
pub struct RouteInfo {
    pub path: String,
    pub method: Method,
    pub handler_name: &'static str,
}

#[derive(Debug, Clone)]
pub struct Route<H> {
    pub info: RouteInfo,
    pub handler: H,
}


#[derive(Debug, Clone)]
#[must_use]
pub struct Router<H> {
    routes: Vec<Route<H>>,
    error: Option<RouterError>,
}

impl<H> Default for Router<H> {
    fn default() -> Self {
        Self { routes: Vec::new(), error: None }
    }
}

impl<H> Router<H> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add<F, Args>(
        mut self,
        method: Method,
        path: &str,
        handler_name: &'static str,
        handler: F,
    ) -> Self
    where
        F: IntoHandler<H, Args>,
    {
        match handler.into_handler(&method) {
            Ok(handler) => self.routes.push(Route {
                info: RouteInfo { path: path.to_owned(), method, handler_name },
                handler,
            }),
            Err(error) => self.error = self.error.or(Some(error)),
        }
        self
    }

    pub fn merge(mut self, other: Self) -> Self {
        self.routes.extend(other.routes);
        self.error = self.error.or(other.error);
        self
    }

    pub fn routes(&self) -> impl Iterator<Item = &RouteInfo> {
        self.routes.iter().map(|r| &r.info)
    }

    pub fn into_routes(self) -> Result<Vec<Route<H>>, RouterError> {
        if let Some(error) = self.error {
            return Err(error);
        }
        let mut seen = HashSet::new();
        for RouteInfo { path, method, .. } in self.routes() {
            if !path.starts_with('/') {
                return Err(RouterError::InvalidPath(path.clone()));
            }
            if !seen.insert((method, path)) {
                return Err(RouterError::DuplicateRoute {
                    method: method.clone(),
                    path: path.clone(),
                });
            }
        }
        Ok(self.routes)
    }
}