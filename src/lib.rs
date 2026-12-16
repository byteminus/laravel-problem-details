//! RFC 9457 problem responses for Laravel Rust.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

use laravel::axum::Json;
use laravel::axum::http::{HeaderValue, StatusCode, header};
use laravel::axum::response::{IntoResponse, Response};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use serde::Serialize;
use serde_json::Value;

/// The JSON media type defined by RFC 9457.
pub const PROBLEM_JSON: &str = "application/problem+json";

/// A public, machine-readable explanation of an HTTP error.
///
/// Treat every field as public API data. Application diagnostics should go in
/// logs instead of problem fields.
#[derive(Clone, Debug, Serialize)]
pub struct Problem {
    #[serde(rename = "type")]
    problem_type: String,
    title: String,
    status: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    instance: Option<String>,
    #[serde(flatten)]
    extensions: BTreeMap<String, Value>,
}

impl Problem {
    /// Creates an `about:blank` problem for a 4xx or 5xx status.
    pub fn new(status: StatusCode) -> Result<Self, InvalidStatus> {
        if !(status.is_client_error() || status.is_server_error()) {
            return Err(InvalidStatus(status));
        }

        Ok(Self {
            problem_type: "about:blank".into(),
            title: status.canonical_reason().unwrap_or("HTTP Error").into(),
            status: status.as_u16(),
            detail: None,
            instance: None,
            extensions: BTreeMap::new(),
        })
    }

    /// Specifies the problem type URI reference and its stable title.
    ///
    /// Using `about:blank` restores the title associated with the HTTP status.
    #[must_use]
    pub fn with_type(mut self, uri_reference: impl Into<String>, title: impl Into<String>) -> Self {
        self.problem_type = uri_reference.into();
        self.title = if self.problem_type == "about:blank" {
            self.status_code()
                .canonical_reason()
                .unwrap_or("HTTP Error")
                .into()
        } else {
            title.into()
        };
        self
    }

    /// Adds a client-safe explanation specific to this occurrence.
    #[must_use]
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Adds a URI reference identifying this occurrence.
    #[must_use]
    pub fn with_instance(mut self, uri_reference: impl Into<String>) -> Self {
        self.instance = Some(uri_reference.into());
        self
    }

    /// Adds or replaces an extension without allowing the standard fields to be overwritten.
    pub fn insert_extension(
        &mut self,
        name: impl Into<String>,
        value: Value,
    ) -> Result<Option<Value>, ReservedMember> {
        let name = name.into();
        if matches!(
            name.as_str(),
            "type" | "title" | "status" | "detail" | "instance"
        ) {
            return Err(ReservedMember(name));
        }
        Ok(self.extensions.insert(name, value))
    }

    /// Wraps the problem with its status for Laravel's error handling pipeline.
    ///
    /// Register [`ProblemDetailsProvider`] to render it as problem JSON.
    pub fn into_laravel_error(self) -> laravel::Error {
        laravel::Error::new(self.status, self)
    }

    fn status_code(&self) -> StatusCode {
        StatusCode::from_u16(self.status).expect("Problem stores a valid HTTP status")
    }
}

impl IntoResponse for Problem {
    fn into_response(self) -> Response {
        let mut response = (self.status_code(), Json(self)).into_response();
        response
            .headers_mut()
            .insert(header::CONTENT_TYPE, HeaderValue::from_static(PROBLEM_JSON));
        response
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} {}", self.status, self.title)
    }
}

impl Error for Problem {}

/// An attempt to construct a problem with a status outside the HTTP error classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidStatus(pub StatusCode);

impl fmt::Display for InvalidStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "problem responses require a 4xx or 5xx status, got {}",
            self.0
        )
    }
}

impl Error for InvalidStatus {}

/// An extension name that would shadow a standard RFC 9457 field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReservedMember(pub String);

impl fmt::Display for ReservedMember {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "problem member `{}` is reserved", self.0)
    }
}

impl Error for ReservedMember {}

/// Registers the renderer for explicitly returned [`Problem`] errors.
pub struct ProblemDetailsProvider;

impl ServiceProvider for ProblemDetailsProvider {
    fn register(&self, app: &mut Registrar) {
        app.errors()
            .render(|problem: &Problem, _, _| Some(problem.clone().into_response()));
    }
}
