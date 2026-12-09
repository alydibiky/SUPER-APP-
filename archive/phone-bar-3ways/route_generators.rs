//! U4 "the status bar shows which": the route decided from the connection's path.
//! Generators of 10,000 HARD cases + held-out seeds; answers worked out a different way (number ranges
//! on the whole address, not the standard library's checks the code uses).
use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use superapp_phonelink::route::{bar, is_home_ip, route_of, Route, FRESH_MS};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn below(&mut self, n: u64) -> u64 { self.next() % n }
}

/// The answer key: home ranges as plain numbers.
fn home_key_v4(a: u32) -> bool {
    let inr = |base: u32, bits: u32| (a >> (32 - bits)) == (base >> (32 - bits));
    inr(0x0A00_0000, 8) || inr(0xAC10_0000, 12) || inr(0xC0A8_0000, 16) || inr(0x7F00_0000, 8) || inr(0xA9FE_0000, 16)
}
fn home_key(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => home_key_v4(u32::from(v)),
        IpAddr::V6(v) => {
            let n = u128::from(v);
            if n >> 32 == 0xffff { return home_key_v4(n as u32); }
            n == 1 || (n >> 121) == (0xfc00u128 >> 9) || (n >> 118) == (0xfe80u128 >> 6)
        }
    }
}

/// Addresses from the shapes a phone really meets, edges included.
fn address(r: &mut Rng) -> (IpAddr, &'static str) {
    let edge = |r: &mut Rng, base: u32, bits: u32| -> u32 {
        let span = 1u64 << (32 - bits);
        match r.below(4) { 0 => base, 1 => base + (span - 1) as u32, 2 => base.wrapping_sub(1), _ => base.wrapping_add(span as u32) }
    };
    let k = r.below(16);
    let v4 = |a: u32| IpAddr::V4(Ipv4Addr::from(a));
    match k {
        0 => (v4(0xC0A8_0000 | (r.below(1 << 16) as u32)), "192.168 home Wi-Fi"),
        1 => (v4(0x0A00_0000 | (r.below(1 << 24) as u32)), "10/8 office"),
        2 => (v4(0xAC10_0000 | (r.below(1 << 20) as u32)), "172.16/12"),
        3 => (v4(edge(r, 0xAC10_0000, 12)), "172.16/12 edges (172.15 / 172.32 are internet)"),
        4 => (v4(0x6440_0000 | (r.below(1 << 22) as u32)), "100.64/10 carrier 4G (away)"),
        5 => (v4(edge(r, 0xC0A8_0000, 16)), "192.168 edges"),
        6 => (v4(r.next() as u32), "any IPv4"),
        7 => (v4(0x7F00_0000 | (r.below(1 << 24) as u32)), "loopback"),
        8 => (v4(0xA9FE_0000 | (r.below(1 << 16) as u32)), "169.254 link"),
        9 => { let a = 0xC0A8_0000 | (r.below(1 << 16) as u32); (IpAddr::V6(Ipv4Addr::from(a).to_ipv6_mapped()), "IPv6-mapped home") }
        10 => (IpAddr::V6(Ipv4Addr::from(r.next() as u32).to_ipv6_mapped()), "IPv6-mapped any"),
        11 => (IpAddr::V6(Ipv6Addr::from((0xfd00u128 << 112) | (r.next() as u128))), "fd00 home IPv6"),
        12 => (IpAddr::V6(Ipv6Addr::from((0xfe80u128 << 112) | (r.next() as u128))), "fe80 link"),
        13 => (IpAddr::V6(Ipv6Addr::from((0x2001_0db8u128 << 96) | ((r.next() as u128) << 32))), "2000::/3 internet"),
        14 => (IpAddr::V6(Ipv6Addr::from(((r.next() as u128) << 64) | r.next() as u128)), "any IPv6"),
        _ => (IpAddr::V6(Ipv6Addr::LOCALHOST), "::1"),
    }
}

fn routes(seed: u64, n: usize) -> (usize, usize) {
    let mut r = Rng(seed);
    let (mut wrong, mut shapes) = (0, HashSet::new());
    for _ in 0..n {
        let (ip, shape) = address(&mut r);
        let relay = r.below(3) == 0;
        let has_ip = r.below(10) != 0;
        let want = if relay { Some(Route::Tunnel) } else if !has_ip { None } else if home_key(ip) { Some(Route::Home) } else { Some(Route::Direct) };
        let got = route_of(relay, has_ip.then_some(ip));
        shapes.insert(format!("{shape}|{relay}|{has_ip}|{:?}", want));
        if got != want || (!relay && has_ip && is_home_ip(ip) != home_key(ip)) { wrong += 1; println!("WRONG {ip} relay={relay} got {got:?} want {want:?}"); }
    }
    (wrong, shapes.len())
}

#[test]
fn ten_thousand_routes() {
    let (wrong, shapes) = routes(20261209, 10_000);
    println!("route shapes: {shapes}");
    assert_eq!(wrong, 0);
}

#[test]
fn routes_held_out() { assert_eq!(routes(0xbadc0ffee, 10_000).0, 0); }

#[test]
fn routes_sample_2500_and_fixed_cases() {
    assert_eq!(routes(7, 2_500).0, 0);
    let p = |s: &str| s.parse::<IpAddr>().unwrap();
    for (ip, home) in [("192.168.1.23", true), ("10.0.0.5", true), ("172.31.255.255", true), ("172.32.0.1", false), ("172.15.255.255", false),
                       ("100.72.4.9", false), ("41.33.10.2", false), ("127.0.0.1", true), ("::1", true), ("fd12::1", true), ("fe80::1", true),
                       ("::ffff:192.168.0.10", true), ("::ffff:8.8.8.8", false), ("2a02:8108::1", false)] {
        assert_eq!(is_home_ip(p(ip)), home, "{ip}");
    }
}

/// The bar: which phone and which way, from paired phones and their last routes.
fn bars(seed: u64, n: usize) -> (usize, usize) {
    let mut r = Rng(seed);
    let names = ["Ali's Honor", "هاتف علي", "  Site phone ", "Phone 2", "😀"];
    let (mut wrong, mut shapes) = (0, HashSet::new());
    for _ in 0..n {
        let now = 1_000_000 + r.below(1_000_000_000);
        let on = r.below(8) != 0;
        let k = r.below(4) as usize;
        let phones: Vec<(String, String, bool)> = (0..k).map(|i| (format!("{i:064x}"), names[r.below(5) as usize].to_string(), r.below(6) != 0)).collect();
        let mut seen = vec![];
        for _ in 0..r.below(5) {
            let id = format!("{:064x}", r.below(6)); // sometimes a phone that isn't in the list
            let age = match r.below(5) { 0 => FRESH_MS, 1 => FRESH_MS + 1, 2 => 0, 3 => r.below(FRESH_MS), _ => r.below(10 * FRESH_MS) };
            let t = if r.below(30) == 0 { now + 5_000 } else { now - age }; // a clock that jumped back
            let route = [Route::Home, Route::Direct, Route::Tunnel][r.below(3) as usize];
            seen.push((id, route, t));
        }
        // answer key: walk every (seen, phone) pair by hand
        let mut best: Option<(String, Route, u64)> = None;
        if on {
            for (id, route, t) in &seen {
                if *t > now || now - t > FRESH_MS { continue; }
                for (pid, name, paired) in &phones {
                    if pid == id && *paired && best.as_ref().map(|b| *t >= b.2).unwrap_or(true) { best = Some((name.clone(), *route, *t)); }
                }
            }
        }
        let got = bar(on, &phones, &seen, now).map(|(n, r)| (n.to_string(), r));
        let want = best.map(|(n, r, _)| (n, r));
        // equal times: the one recorded last wins (State::saw adds the newest at the end)
        shapes.insert(format!("{on}|{k}|{}|{:?}", seen.len(), want.as_ref().map(|w| w.1)));
        if got != want { wrong += 1; if wrong < 3 { println!("BAR now={now} on={on} phones={phones:?} seen={seen:?} got={got:?} want={want:?}"); } }
    }
    (wrong, shapes.len())
}

#[test]
fn ten_thousand_bars() { let (w, s) = bars(31, 10_000); println!("bar shapes: {s}"); assert_eq!(w, 0); }
#[test]
fn bars_held_out() { assert_eq!(bars(99_000_017, 10_000).0, 0); }
