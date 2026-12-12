use axum::{http::HeaderMap, Json};

use crate::{access, payloads::AccessResponse};

#[utoipa::path(
    get,
    path = "/access",
    security((), ("access-code" = [])),
    responses(
        (status = 200, description = "Ok", body = AccessResponse),
        (status = 429, description = "Too many requests"),
    ),
    tag = "info",
)]
/// Check whether an access code is required to create events, and whether
/// the one sent is valid
pub async fn check_access(headers: HeaderMap) -> Json<AccessResponse> {
    Json(AccessResponse {
        required: access::is_required(),
        valid: access::is_valid(&headers),
    })
}
