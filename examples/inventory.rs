use std::process::ExitCode;

use laravel::Application;
use laravel::axum::http::StatusCode;
use laravel::prelude::Router;
use laravel_problem_details::{Problem, ProblemDetailsProvider};

async fn inventory() -> laravel::Result<&'static str> {
    Err(Problem::new(StatusCode::CONFLICT)?
        .with_type(
            "https://example.com/problems/item-reserved",
            "Item reserved",
        )
        .with_detail("The item has already been reserved.")
        .into_laravel_error())
}

fn web(router: &mut Router) {
    router.get("/inventory", inventory);
}

fn main() -> ExitCode {
    Application::configure()
        .with_providers(|providers| {
            providers.add(ProblemDetailsProvider);
        })
        .with_routing(|routing, _| {
            routing.web(web);
        })
        .run()
}
