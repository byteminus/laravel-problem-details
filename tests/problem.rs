use laravel::Application;
use laravel::axum::http::StatusCode;
use laravel::prelude::Router;
use laravel::testing::MakesHttpRequests;
use laravel_problem_details::{PROBLEM_JSON, Problem, ProblemDetailsProvider, ReservedMember};
use serde_json::json;

#[test]
fn serializes_client_details_and_extensions() {
    let mut problem = Problem::new(StatusCode::UNPROCESSABLE_ENTITY)
        .unwrap()
        .with_type(
            "https://example.com/problems/invalid-address",
            "Invalid address",
        )
        .with_detail("A postcode is required.")
        .with_instance("/requests/42");

    problem
        .insert_extension("field", json!("postcode"))
        .unwrap();
    assert_eq!(
        problem.insert_extension("status", json!(200)),
        Err(ReservedMember("status".into()))
    );
    assert_eq!(
        serde_json::to_value(&problem).unwrap(),
        json!({
            "type": "https://example.com/problems/invalid-address",
            "title": "Invalid address",
            "status": 422,
            "detail": "A postcode is required.",
            "instance": "/requests/42",
            "field": "postcode"
        })
    );
}

#[test]
fn defaults_to_about_blank_and_omits_optional_fields() {
    let problem = Problem::new(StatusCode::NOT_FOUND).unwrap();
    assert_eq!(
        serde_json::to_value(problem).unwrap(),
        json!({"type":"about:blank", "status":404, "title":"Not Found"})
    );
    assert!(Problem::new(StatusCode::OK).is_err());
    assert!(Problem::new(StatusCode::FOUND).is_err());
}

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(ProblemDetailsProvider);
        })
        .with_routing(|routing, _| {
            routing.web(web);
        })
        .create()
}

fn web(router: &mut Router) {
    router.get("/inventory", inventory);
}

async fn inventory() -> laravel::Result<&'static str> {
    Err(Problem::new(StatusCode::CONFLICT)?
        .with_detail("The item has already been reserved.")
        .into_laravel_error())
}

#[laravel::test(app = create)]
async fn renders_typed_errors_through_laravel(app: Application) {
    let response = app.get("/inventory").await;
    response
        .assert_status(409)
        .assert_header("content-type", PROBLEM_JSON);
}
