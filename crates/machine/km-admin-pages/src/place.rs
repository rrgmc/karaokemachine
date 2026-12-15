//! A save comes back to the section it was made in.
//!
//! **A form names its section in its action, as `?at=<id>`, and the redirect that answers the post
//! gains `#<id>`.** The browser then lands on that section rather than at the top of the page,
//! which is what a page with no script can do about the scroll position a reload throws away. One
//! layer over the whole router, so no handler carries it and a new form needs only the query.
//!
//! **Only a fragment, and only an id's characters.** The value reaches a `Location` header, so it is
//! held to lower-case letters, digits and `-`, and it is appended after whatever the handler chose:
//! it cannot change which page the redirect goes to, only where on it the browser looks.

use axum::extract::Request;
use axum::http::{HeaderValue, Method, header};
use axum::middleware::Next;
use axum::response::Response;

/// The middleware: a post that named a section and was answered with a redirect lands on it.
pub async fn keep_place(request: Request, next: Next) -> Response {
    let at = if request.method() == Method::POST {
        section(request.uri().query())
    } else {
        None
    };
    let mut response = next.run(request).await;
    let Some(at) = at else { return response };
    let Some(location) = response
        .headers()
        .get(header::LOCATION)
        .and_then(|value| value.to_str().ok())
    else {
        return response;
    };
    if location.contains('#') {
        return response;
    }
    if let Ok(value) = HeaderValue::from_str(&format!("{location}#{at}")) {
        response.headers_mut().insert(header::LOCATION, value);
    }
    response
}

/// The `at` a query string names, if it is an id this page could carry.
fn section(query: Option<&str>) -> Option<String> {
    form_urlencoded::parse(query?.as_bytes())
        .find(|(key, _)| key == "at")
        .map(|(_, value)| value.into_owned())
        .filter(|value| {
            !value.is_empty()
                && value.len() <= 40
                && value
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
}

#[cfg(test)]
mod tests {
    use super::section;

    #[test]
    fn an_id_is_taken() {
        assert_eq!(section(Some("at=demo")).as_deref(), Some("demo"));
        assert_eq!(
            section(Some("back=problems&at=linked-2")).as_deref(),
            Some("linked-2")
        );
    }

    #[test]
    fn anything_that_is_not_an_id_is_not() {
        for query in [
            None,
            Some(""),
            Some("at="),
            Some("at=Demo"),
            Some("at=a%23b"),
            Some("at=%0d%0aSet-Cookie"),
            Some("at=a/b"),
            Some("back=problems"),
        ] {
            assert_eq!(section(query), None, "{query:?}");
        }
        assert_eq!(section(Some(&format!("at={}", "a".repeat(41)))), None);
    }
}
