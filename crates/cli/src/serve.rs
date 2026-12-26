//! The application in a browser on this computer.
//!
//! It answers only on the loopback address, only under its own name, and only
//! to somebody who has the token it prints when it starts. A web page from
//! elsewhere therefore reaches nothing, even if the browser is on this
//! computer.

use http_body_util::combinators::BoxBody;
use http_body_util::{BodyExt, Full, Limited, StreamBody};
use hyper::body::{Bytes, Frame, Incoming};
use hyper::header::{self, HeaderValue};
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::{TokioIo, TokioTimer};
use std::convert::Infallible;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::broadcast::error::RecvError;
use vertex_core::{App, AppEvent, Fault, FaultKind, Result};

mod built {
    include!(concat!(env!("OUT_DIR"), "/ui.rs"));
}

/// Files are sent as base64, so this leaves room for a tech-support file.
const LARGEST: usize = 512 << 20;

type Body = BoxBody<Bytes, Infallible>;

pub struct Site {
    app: Arc<App>,
    token: String,
    port: u16,
    ui: Option<PathBuf>,
}

fn whole(status: StatusCode, kind: &'static str, body: impl Into<Bytes>) -> Response<Body> {
    let mut r = Response::new(Full::new(body.into()).boxed());
    *r.status_mut() = status;
    r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static(kind));
    r
}

fn fault(status: StatusCode, f: &Fault) -> Response<Body> {
    whole(status, "application/json", serde_json::to_vec(f).unwrap_or_default())
}

fn kind_of(name: &str) -> &'static str {
    match name.rsplit_once('.').map_or("", |(_, e)| e) {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        "json" | "webmanifest" => "application/json",
        "woff2" => "font/woff2",
        "wasm" => "application/wasm",
        _ => "application/octet-stream",
    }
}

/// Compares without telling by its duration how much was right.
fn same(a: &str, b: &str) -> bool {
    aws_lc_rs::constant_time::verify_slices_are_equal(a.as_bytes(), b.as_bytes()).is_ok()
}

impl Site {
    /// The file with this name, from a folder or from the program itself.
    async fn file(&self, name: &str) -> Option<Bytes> {
        if let Some(ui) = &self.ui {
            let path = Path::new(name);
            if !path.components().all(|c| matches!(c, Component::Normal(_))) {
                return None;
            }
            return tokio::fs::read(ui.join(path)).await.ok().map(Bytes::from);
        }
        built::FILES.iter().find(|(n, _)| *n == name).map(|(_, data)| Bytes::from_static(data))
    }

    async fn page(&self, path: &str) -> Response<Body> {
        let name = path.trim_start_matches('/');
        let found = if name.is_empty() { None } else { self.file(name).await };
        let (name, data) = match found {
            Some(d) => (name, Some(d)),
            None if name.contains('.') => (name, None),
            None => ("index.html", self.file("index.html").await),
        };
        let Some(data) = data else {
            return whole(StatusCode::NOT_FOUND, "text/plain; charset=utf-8", "There is nothing here.");
        };
        let mut r = whole(StatusCode::OK, kind_of(name), data);
        let lasting = if name.starts_with("assets/") { "max-age=31536000, immutable" } else { "no-cache" };
        r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static(lasting));
        r
    }

    fn allowed(&self, r: &Request<Incoming>) -> bool {
        let given = r.headers().get(header::AUTHORIZATION).and_then(|v| v.to_str().ok());
        given.and_then(|v| v.strip_prefix("Bearer ")).is_some_and(|t| same(t, &self.token))
    }

    /// Pages that point their own name at this computer are turned away.
    fn expected_host(&self, r: &Request<Incoming>) -> bool {
        let host = r.headers().get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or_default();
        [format!("127.0.0.1:{}", self.port), format!("localhost:{}", self.port)].iter().any(|h| h == host)
    }

    async fn request(&self, method: &str, r: Request<Incoming>) -> Response<Body> {
        let id = r.headers().get("x-call").and_then(|v| v.to_str().ok()).map(str::to_owned);
        let body = match Limited::new(r.into_body(), LARGEST).collect().await {
            Ok(b) => b.to_bytes(),
            Err(e) => return fault(StatusCode::PAYLOAD_TOO_LARGE, &Fault::input(e.to_string())),
        };
        let params = match serde_json::from_slice(&body) {
            Ok(p) => p,
            Err(e) => {
                return fault(
                    StatusCode::BAD_REQUEST,
                    &Fault::input(format!("The request is not JSON: {e}")),
                );
            }
        };
        match self.app.call(method, params, id).await {
            Ok(text) => whole(StatusCode::OK, "application/json", text),
            Err(f) => {
                let status = match f.kind {
                    FaultKind::Input => StatusCode::BAD_REQUEST,
                    FaultKind::Missing => StatusCode::NOT_FOUND,
                    FaultKind::Unconfirmed => StatusCode::PRECONDITION_REQUIRED,
                    // As web servers say when whoever asked has gone.
                    FaultKind::Cancelled => StatusCode::from_u16(499).unwrap_or(StatusCode::CONFLICT),
                    FaultKind::Internal => StatusCode::INTERNAL_SERVER_ERROR,
                    _ => StatusCode::CONFLICT,
                };
                fault(status, &f)
            }
        }
    }

    /// Everything the application says, for as long as the page is open.
    fn events(&self) -> Response<Body> {
        let line =
            |e: &AppEvent| Bytes::from(format!("data: {}\n\n", serde_json::to_string(e).unwrap_or_default()));
        let stream = futures::stream::unfold(self.app.events(), move |mut news| async move {
            let next = match tokio::time::timeout(Duration::from_secs(20), news.recv()).await {
                Ok(Ok(e)) => line(&e),
                // The page was too slow and has to look again for itself.
                Ok(Err(RecvError::Lagged(_))) => Bytes::from_static(b"event: lost\ndata: {}\n\n"),
                Ok(Err(RecvError::Closed)) => return None,
                Err(_) => Bytes::from_static(b": still here\n\n"),
            };
            Some((Ok::<_, Infallible>(Frame::data(next)), news))
        });
        let mut r = Response::new(BodyExt::boxed(StreamBody::new(SyncStream(Box::pin(stream)))));
        r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("text/event-stream"));
        r
    }

    async fn answer(&self, r: Request<Incoming>) -> Response<Body> {
        if !self.expected_host(&r) {
            return whole(StatusCode::MISDIRECTED_REQUEST, "text/plain; charset=utf-8", "Not here.");
        }
        let path = r.uri().path().to_owned();
        let method = path.strip_prefix("/rpc/");
        if method.is_none() && path != "/events" {
            if r.method() != Method::GET {
                return whole(StatusCode::METHOD_NOT_ALLOWED, "text/plain; charset=utf-8", "");
            }
            return self.page(&path).await;
        }
        if !self.allowed(&r) {
            let f = Fault::new(FaultKind::Refused, "Open the address that was printed when VERTEX started");
            return fault(StatusCode::UNAUTHORIZED, &f);
        }
        match method {
            Some(m) if r.method() == Method::POST => self.request(m, r).await,
            None if r.method() == Method::GET => self.events(),
            _ => whole(StatusCode::METHOD_NOT_ALLOWED, "text/plain; charset=utf-8", ""),
        }
    }
}

/// A body may be looked at from several threads, though it never is.
struct SyncStream<S>(std::pin::Pin<Box<S>>);

impl<S: futures::Stream> futures::Stream for SyncStream<S> {
    type Item = S::Item;
    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<S::Item>> {
        self.0.as_mut().poll_next(cx)
    }
}

const POLICY: &str = "default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; \
    font-src 'self' data:; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'none'; \
    frame-ancestors 'none'";

fn harden(r: &mut Response<Body>) {
    let h = r.headers_mut();
    h.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(POLICY));
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    h.insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    h.insert("cross-origin-opener-policy", HeaderValue::from_static("same-origin"));
    h.insert("cross-origin-resource-policy", HeaderValue::from_static("same-origin"));
}

/// A token nobody can guess. Unattended tests may bring their own.
fn token() -> Result<String> {
    if let Ok(t) = std::env::var("VERTEX_TOKEN") {
        return if t.len() >= 24 {
            Ok(t)
        } else {
            Err(Fault::input("VERTEX_TOKEN needs at least 24 characters"))
        };
    }
    let mut bytes = [0u8; 24];
    aws_lc_rs::rand::fill(&mut bytes).map_err(|_| Fault::internal("no random numbers"))?;
    Ok(hex::encode(bytes))
}

/// Opens the door and returns the address to use and what keeps it open.
pub async fn open(
    app: Arc<App>,
    port: u16,
    ui: Option<PathBuf>,
) -> Result<(String, impl Future<Output = ()> + Send)> {
    if ui.is_none() && built::FILES.is_empty() {
        return Err(Fault::input("This program was built without its interface. Name the folder with --ui"));
    }
    let listener = tokio::net::TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, port))).await?;
    let port = listener.local_addr()?.port();
    let token = token()?;
    let address = format!("http://127.0.0.1:{port}/#token={token}");
    let site = Arc::new(Site { app, token, port, ui });
    let run = async move {
        loop {
            let Ok((stream, _)) = listener.accept().await else {
                // Out of handles, perhaps. Trying again at once would only make that worse.
                tokio::time::sleep(Duration::from_millis(100)).await;
                continue;
            };
            let site = site.clone();
            tokio::spawn(async move {
                let serve = service_fn(move |r| {
                    let site = site.clone();
                    async move {
                        let mut a = site.answer(r).await;
                        harden(&mut a);
                        Ok::<_, Infallible>(a)
                    }
                });
                let connection = hyper::server::conn::http1::Builder::new()
                    .timer(TokioTimer::new())
                    .header_read_timeout(Duration::from_secs(20))
                    .serve_connection(TokioIo::new(stream), serve);
                if let Err(e) = connection.await {
                    tracing::debug!(error = %e, "a connection ended");
                }
            });
        }
    };
    Ok((address, run))
}
