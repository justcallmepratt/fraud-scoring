//! `fraud-scoring healthcheck`: the container health check. The runtime image is
//! distroless (no shell, no curl), so the binary probes its own `/health` endpoint.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use anyhow::{Context, Result, bail};

/// Connect, read and write timeout for the probe.
pub const PROBE_TIMEOUT: Duration = Duration::from_secs(2);

/// Succeeds when `GET /health` on `addr` answers 200.
pub fn probe(addr: SocketAddr) -> Result<()> {
    let mut stream = TcpStream::connect_timeout(&addr, PROBE_TIMEOUT)
        .with_context(|| format!("connecting to {addr}"))?;
    stream.set_read_timeout(Some(PROBE_TIMEOUT))?;
    stream.set_write_timeout(Some(PROBE_TIMEOUT))?;
    stream.write_all(b"GET /health HTTP/1.0\r\nHost: localhost\r\n\r\n")?;

    let mut response = Vec::new();
    stream.read_to_end(&mut response)?;
    let status_line = response
        .split(|&b| b == b'\n')
        .next()
        .map(String::from_utf8_lossy)
        .unwrap_or_default();
    if status_line.split_whitespace().nth(1) == Some("200") {
        Ok(())
    } else {
        bail!("health check failed: {}", status_line.trim())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;

    async fn serve(router: axum::Router) -> SocketAddr {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
        addr
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn probe_passes_against_the_real_app() {
        let addr = serve(crate::app()).await;
        tokio::task::spawn_blocking(move || probe(addr))
            .await
            .unwrap()
            .unwrap();
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn probe_fails_when_health_is_missing() {
        let addr = serve(axum::Router::new()).await;
        let err = tokio::task::spawn_blocking(move || probe(addr))
            .await
            .unwrap()
            .unwrap_err();
        assert!(err.to_string().contains("404"), "{err}");
    }

    #[test]
    fn probe_fails_when_nothing_listens() {
        // Port 9 (discard) on loopback is closed on CI runners and laptops.
        assert!(probe(SocketAddr::from(([127, 0, 0, 1], 9))).is_err());
    }
}
