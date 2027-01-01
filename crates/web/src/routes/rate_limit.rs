//! A limit on how many requests one address may send per minute, so a single
//! script cannot keep the server and the database busy.
//!
//! The address comes from `X-Forwarded-For`, which Caddy writes. Without a
//! proxy (in development) the header is missing and nothing is limited.
//!
//! If a CDN is ever put in front of Caddy, Caddy must be told to trust it
//! (`trusted_proxies`), otherwise all visitors look like the CDN.

use std::{
    net::{IpAddr, Ipv6Addr},
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};

use axum::{
    extract::{Request, State},
    http::{HeaderMap, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use moka::future::Cache;

use crate::{auth::LOGIN_PATH, state::AppState};

/// The counters start again after this time.
const WINDOW: Duration = Duration::from_secs(60);

/// Pages and forms. Generous, because many people can share one address
/// (mobile operators, universities).
const PAGE_LIMIT: u32 = 600;

/// Login pages: a person needs only a few of these.
const AUTH_LIMIT: u32 = 30;

/// Profile photos. An unknown id costs a database query, so they are limited
/// too, with their own counter: a page full of photos does not use up the
/// limit of the pages.
const AVATAR_LIMIT: u32 = 600;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Group {
    Pages,
    Auth,
    Avatars,
}

impl Group {
    /// `None` for files: one-page loads many of them and they are cheap.
    fn of(path: &str) -> Option<Self> {
        let is_file = ["/static/", "/assets/", "/book/img/"]
            .iter()
            .any(|prefix| path.starts_with(prefix));

        // `/health` asks the database, so it is limited like a page. The health
        // check of Docker has no `X-Forwarded-For`, so it is never limited.
        if is_file || path == "/favicon.ico" {
            None
        } else if path.starts_with("/avatars/") {
            Some(Self::Avatars)
        } else if path.starts_with("/auth/") || path == LOGIN_PATH || path == "/admin/emergency" {
            Some(Self::Auth)
        } else {
            Some(Self::Pages)
        }
    }

    fn limit(self) -> u32 {
        match self {
            Self::Pages => PAGE_LIMIT,
            Self::Auth => AUTH_LIMIT,
            Self::Avatars => AVATAR_LIMIT,
        }
    }
}

#[derive(Clone)]
pub struct RateLimiter {
    hits: Cache<(IpAddr, Group), Arc<AtomicU32>>,
}

impl RateLimiter {
    pub fn new() -> Self {
        let hits = Cache::builder()
            .max_capacity(50_000)
            // Counted from the first request, so this is a fixed window.
            .time_to_live(WINDOW)
            .build();

        Self { hits }
    }

    /// Counts one request. `false` means the address sent too many.
    async fn allow(&self, ip: IpAddr, group: Group) -> bool {
        let counter = self
            .hits
            .get_with((bucket(ip), group), async { Arc::new(AtomicU32::new(0)) })
            .await;

        counter.fetch_add(1, Ordering::Relaxed) < group.limit()
    }
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new()
    }
}

/// The address that is counted. One home or server usually owns a whole IPv6
/// `/64` network and can use a new address for every request, so all of it
/// shares one counter.
fn bucket(ip: IpAddr) -> IpAddr {
    match ip.to_canonical() {
        IpAddr::V6(v6) => {
            let [a, b, c, d, ..] = v6.segments();

            IpAddr::V6(Ipv6Addr::new(a, b, c, d, 0, 0, 0, 0))
        }
        v4 => v4,
    }
}

/// The last address of the list is the one our own proxy added. The earlier
/// ones come from the visitor and cannot be trusted.
fn client_ip(headers: &HeaderMap) -> Option<IpAddr> {
    headers
        .get_all("x-forwarded-for")
        .iter()
        .next_back()?
        .to_str()
        .ok()?
        .rsplit(',')
        .next()?
        .trim()
        .parse()
        .ok()
}

pub async fn limit(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let group = Group::of(request.uri().path());

    if let (Some(group), Some(ip)) = (group, client_ip(request.headers()))
        && !state.rate_limiter.allow(ip, group).await
    {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            [(header::RETRY_AFTER, "60")],
            "درخواست‌ها بیش از حد است. یک دقیقه بعد دوباره تلاش کنید.",
        )
            .into_response();
    }

    next.run(request).await
}
