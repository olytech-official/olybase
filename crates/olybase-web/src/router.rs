pub use http::Method;

#[derive(Debug, Clone)]
pub struct RouteInfo {
    pub path: String,
    pub method: Method,
    pub handler_name: &'static str,
}

pub struct InnerRouter<H> {
    pub info: RouteInfo,
    pub handler: H,
}

pub struct Router<H = ()> {
    routes: Vec<InnerRouter<H>>,
}

impl<H: Clone + Send + Sync + 'static> Router<H> {
    #[must_use]
    pub fn new() -> Self {
        Self { routes: Vec::new() }
    }

    #[must_use]
    pub fn add(
        mut self,
        method: Method,
        path: &str,
        handler_name: &'static str,
        handler: H,
    ) -> Self {
        self.routes.push(InnerRouter {
            info: RouteInfo { path: path.to_string(), method, handler_name },
            handler,
        });
        self
    }

    pub fn merge(mut self, other: Self) -> Self {
        self.routes.extend(other.routes);
        self
    }

    pub fn routes(&self) -> impl Iterator<Item = &RouteInfo> {
        self.routes.iter().map(|r| &r.info)
    }

    pub fn into_routes(self) -> Vec<InnerRouter<H>> {
        self.routes
    }
}