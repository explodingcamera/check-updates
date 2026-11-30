use std::time::Duration;

use thiserror::Error;

/// An HTTP body could not be read safely.
#[derive(Debug, Error)]
pub(crate) enum BodyError {
    #[error(transparent)]
    Request(#[from] reqwest::Error),
    #[error("registry metadata exceeds {limit_mib} MiB")]
    TooLarge { limit_mib: usize },
}

/// Common client defaults, leaving protocol and rate policies to each backend.
pub(crate) fn client_builder() -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        .user_agent(crate::USER_AGENT)
        .timeout(Duration::from_secs(30))
        .http2_adaptive_window(true)
}

/// Read metadata with a limit on decompressed bytes, including chunked responses.
pub(crate) async fn read_body(
    response: &mut reqwest::Response,
    limit_mib: usize,
) -> Result<Vec<u8>, BodyError> {
    let limit_bytes = limit_mib * 1024 * 1024;
    if response
        .content_length()
        .is_some_and(|length| length > limit_bytes as u64)
    {
        return Err(BodyError::TooLarge { limit_mib });
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        if chunk.len() > limit_bytes - bytes.len() {
            return Err(BodyError::TooLarge { limit_mib });
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::read_body;

    const MIB: usize = 1024 * 1024;

    #[tokio::test]
    async fn when_body_is_at_limit_then_read_body_should_accept_it() {
        let mut response = http::Response::new(vec![0; MIB]).into();

        let bytes = read_body(&mut response, 1).await.unwrap();

        assert_eq!(bytes.len(), MIB);
    }

    #[tokio::test]
    async fn when_known_length_exceeds_limit_then_read_body_should_reject_it() {
        let mut response = http::Response::new(vec![0; MIB + 1]).into();

        let error = read_body(&mut response, 1).await.unwrap_err();

        assert_eq!(error.to_string(), "registry metadata exceeds 1 MiB");
    }
}
