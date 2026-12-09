//! Which way the phone reaches the laptop (Ali's U4, OK 2026-12-08): "the status bar shows which".
//! Code decides from the connection's chosen path, never a guess:
//! - through iroh's relay                         → Tunnel ("🌍 Away · tunnel")
//! - straight to a home/private address           → Home   ("🏠 Wi-Fi")
//! - straight to an internet address (away, but the two found each other directly) → Direct
use std::net::{IpAddr, Ipv4Addr};
use serde::Serialize;

/// How long after the last request the status bar still shows the phone (each request is a short connection).
pub const FRESH_MS: u64 = 120_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Route { Home, Direct, Tunnel }

/// An address only reachable inside a home or office network (or this same computer).
/// 100.64.0.0/10 (mobile carriers' shared space) is NOT home: a phone on 4G gets one.
pub fn is_home_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => home_v4(v),
        IpAddr::V6(v) => match v.to_ipv4_mapped() {
            Some(m) => home_v4(m),
            None => {
                let s = v.segments()[0];
                v.is_loopback() || (s & 0xfe00) == 0xfc00 /* fc00::/7 private */ || (s & 0xffc0) == 0xfe80 /* fe80::/10 link */
            }
        },
    }
}

fn home_v4(v: Ipv4Addr) -> bool { v.is_private() || v.is_loopback() || v.is_link_local() }

/// The route of the path the connection uses now. `relay` = the chosen path goes through the relay;
/// `ip` = its address when it is a direct one. No chosen path → None (nothing is claimed).
pub fn route_of(relay: bool, ip: Option<IpAddr>) -> Option<Route> {
    if relay { return Some(Route::Tunnel); }
    ip.map(|ip| if is_home_ip(ip) { Route::Home } else { Route::Direct })
}

/// What the status bar shows: the paired phone seen most recently within FRESH_MS, with its route.
/// Equal times: the one recorded last wins (`max_by_key` keeps the last of equals).
/// `phones`: (id, name, still paired); `seen`: (id, route, when).
pub fn bar<'a>(link_on: bool, phones: &'a [(String, String, bool)], seen: &[(String, Route, u64)], now: u64) -> Option<(&'a str, Route)> {
    if !link_on { return None; }
    seen.iter()
        .filter(|(_, _, t)| *t <= now && now - *t <= FRESH_MS)
        .filter_map(|(id, r, t)| phones.iter().find(|(pid, _, paired)| pid == id && *paired).map(|(_, n, _)| (n.as_str(), *r, *t)))
        .max_by_key(|&(_, _, t)| t)
        .map(|(n, r, _)| (n, r))
}
