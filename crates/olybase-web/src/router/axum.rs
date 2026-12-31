use std::any::type_name;

#[cfg(feature = "openapi")]
use aide::{
    axum::{
        ApiRouter,
        routing::{self, ApiMethodRouter},
    },
    operation::{OperationHandler, OperationInput, OperationOutput},
    transform::TransformOperation,
};
use axum::handler::Handler;
#[cfg(not(feature = "openapi"))]
use axum::routing::{self, MethodRouter};
use http::Method;

use super::Router;

#[cfg(feature = "openapi")]
pub type AxumHandler<S> = ApiMethodRouter<S>;
#[cfg(not(feature = "openapi"))]
pub type AxumHandler<S> = MethodRouter<S>;

pub type AxumRouter<S = ()> = Router<AxumHandler<S>>;

#[cfg(feature = "openapi")]
macro_rules! methods {
    ($($name:ident, $name_with:ident => $method:ident;)*) => {$(
        pub fn $name<H, I, O, T>(self, path: &str, handler: H) -> Self
        where
            H: Handler<T, S> + OperationHandler<I, O>,
            I: OperationInput,
            O: OperationOutput,
            T: 'static,
        {
            self.$name_with(path, handler, |op| op)
        }

        pub fn $name_with<H, I, O, T, F>(self, path: &str, handler: H, docs: F) -> Self
        where
            H: Handler<T, S> + OperationHandler<I, O>,
            I: OperationInput,
            O: OperationOutput,
            T: 'static,
            F: FnOnce(TransformOperation) -> TransformOperation,
        {
            let handler = routing::$name_with(handler, docs);
            self.add(Method::$method, path, type_name::<H>(), handler)
        }
    )*};
}

#[cfg(not(feature = "openapi"))]
macro_rules! methods {
    ($($name:ident, $name_with:ident => $method:ident;)*) => {$(
        pub fn $name<H, T>(self, path: &str, handler: H) -> Self
        where
            H: Handler<T, S>,
            T: 'static,
        {
            self.add(Method::$method, path, type_name::<H>(), routing::$name(handler))
        }
    )*};
}

impl<S: Clone + Send + Sync + 'static> Router<AxumHandler<S>> {
    methods! {
        get, get_with => GET;
        post, post_with => POST;
        put, put_with => PUT;
        patch, patch_with => PATCH;
        delete, delete_with => DELETE;
    }

    #[cfg_attr(not(feature = "openapi"), allow(clippy::useless_conversion))]
    pub fn to_axum_router(self) -> axum::Router<S> {
        self.into_routes()
            .into_iter()
            .fold(axum::Router::new(), |router, r| {
                router.route(&r.info.path, r.handler.into())
            })
    }

    #[cfg(feature = "openapi")]
    pub fn to_aide_router(self) -> ApiRouter<S> {
        self.into_routes()
            .into_iter()
            .fold(ApiRouter::new(), |router, r| {
                router.api_route(&r.info.path, r.handler)
            })
    }
}

impl<S: Clone + Send + Sync + 'static> From<Router<AxumHandler<S>>> for axum::Router<S> {
    fn from(router: Router<AxumHandler<S>>) -> Self {
        router.to_axum_router()
    }
}