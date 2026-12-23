use std::borrow::Cow;
use cookie::{Cookie, CookieBuilder, SameSite};
use http::{header, HeaderMap};

pub fn get_cookie<'a>(headers: &'a HeaderMap, name: &str) -> Option<Cookie<'a>> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|s| Cookie::split_parse(s))
        .filter_map(Result::ok)
        .find(|c| c.name() == name)
}

pub fn secure_cookie(
    name: &'static str,
    value: String,
    path: impl Into<Cow<'static, str>>,
    same_site: SameSite,
) -> CookieBuilder<'static> {
    Cookie::build((name, value))
        .path(path)
        .http_only(true)
        .secure(true)
        .same_site(same_site)
}