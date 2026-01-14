//! Default Compute template program.

pub mod macros;
pub mod shielding;

use fastly::http::{header, Method, StatusCode};
use fastly::{Error, Request, Response};

static SHIELD_POP: &str = "yul";

fn main() -> Result<(), Error> {
    //fn main(req: Request) -> Result<Response, Error> {
    let mut req = Request::from_client();
    let req_clone = req.clone_without_body();

    // Log service version
    println!(
        "FASTLY_SERVICE_VERSION: {}",
        std::env::var("FASTLY_SERVICE_VERSION").unwrap_or_else(|_| String::new())
    );

    // Filter request methods...
    match req.get_method() {
        // Block requests with unexpected methods
        &Method::PATCH | &Method::DELETE => {
            Response::from_status(StatusCode::METHOD_NOT_ALLOWED)
                .with_header(header::ALLOW, "GET, HEAD, PURGE")
                .with_body_text_plain("This method is not allowed\n")
                .send_to_client();
            return Ok(());
        }

        // Let any other requests through
        _ => (),
    };

    match retry!(shielding::init(SHIELD_POP.to_string())) {
        Ok(Some(backend)) => {
            let (mut streaming_body, pending_req) = retry!(req_clone
                .clone_without_body()
                .send_async_streaming(backend.clone()))?;

            streaming_body.append(req.take_body());
            streaming_body.finish()?;
            let resp = pending_req.wait()?;
            resp.send_to_client();
            return Ok(());
        }
        _ => {
            // If we're unable to make a connection to the shield, handle the request on the edge
            // POP.
        }
    }

    // Origin logic begins...

    Response::from_status(StatusCode::OK)
        .with_body_text_plain(&format!("You are on POP: {}", get_pop()))
        .send_to_client();
    Ok(())
}

fn get_pop() -> String {
    std::env::var("FASTLY_POP").unwrap_or_else(|_| String::new())
}
