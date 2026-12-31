use ::axum::{
    handler::Handler,
    routing::{MethodFilter, MethodRouter, on},
};

use super::{IntoHandler, Method, Router, RouterError};

impl<F, Args, S> IntoHandler<MethodRouter<S>, Args> for F
where
    F: Handler<Args, S>,
    Args: 'static,
    S: Clone + Send + Sync + 'static,
{
    fn into_handler(self, method: &Method) -> Result<MethodRouter<S>, RouterError> {
        let filter = MethodFilter::try_from(method.clone())
            .map_err(|_| RouterError::UnsupportedMethod(method.clone()))?;
        Ok(on(filter, self))
    }
}

impl<S> Router<MethodRouter<S>>
where
    S: Clone + Send + Sync + 'static,
{
    pub fn into_axum(self) -> Result<::axum::Router<S>, RouterError> {
        Ok(self
            .into_routes()?
            .into_iter()
            .fold(::axum::Router::new(), |app, route| app.route(&route.info.path, route.handler)))
    }
}