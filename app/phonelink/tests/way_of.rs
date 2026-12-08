//! U4 "Wi-Fi at home, tunnel away": which way a connection went, from its open paths.
//! 10,000 random path sets (+ a held-out seed): the expected answer is worked out HERE from the address
//! ranges written out by hand (RFC 1918, 169.254/16, 127/8, fc00::/7, fe80::/10, ::1, IPv4-mapped), never from
//! `way_of` or the standard library's helpers.
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use iroh::{RelayUrl, TransportAddr};
use superapp_phonelink::link::way_of;

struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn below(&mut self, k: u64) -> u64 { self.n() % k }
}

fn home_v4(o: [u8; 4]) -> bool {
    o[0] == 10 || (o[0] == 172 && (16..=31).contains(&o[1])) || (o[0] == 192 && o[1] == 168)
        || (o[0] == 169 && o[1] == 254) || o[0] == 127
}

fn v4(r: &mut R) -> [u8; 4] {
    let b = |r: &mut R| r.below(256) as u8;
    match r.below(9) {
        0 => [10, b(r), b(r), b(r)],
        1 => [172, 16 + r.below(16) as u8, b(r), b(r)],
        2 => [172, if r.below(2) == 0 { 15 } else { 32 }, b(r), b(r)],   // just outside 172.16/12
        3 => [192, 168, b(r), b(r)],
        4 => [192, if r.below(2) == 0 { 167 } else { 169 }, b(r), b(r)], // just outside 192.168/16
        5 => [169, 254, b(r), b(r)],
        6 => [127, b(r), b(r), b(r)],
        _ => [b(r), b(r), b(r), b(r)],
    }
}

/// One path and whether it is "home", worked out by hand.
fn path(r: &mut R) -> (TransportAddr, bool) {
    let port = 1 + r.below(65_000) as u16;
    match r.below(6) {
        0 => (TransportAddr::Relay("https://euw1-1.relay.n0.iroh.link./".parse::<RelayUrl>().unwrap()), false),
        1 | 2 => { let o = v4(r); (TransportAddr::Ip(SocketAddr::new(IpAddr::V4(Ipv4Addr::from(o)), port)), home_v4(o)) }
        3 => { let o = v4(r); (TransportAddr::Ip(SocketAddr::new(IpAddr::V6(Ipv4Addr::from(o).to_ipv6_mapped()), port)), home_v4(o)) }
        _ => {
            let mut seg = [0u16; 8];
            for s in seg.iter_mut() { *s = r.below(65_536) as u16; }
            let home = match r.below(5) {
                0 => { seg[0] = 0xfc00 | (r.below(0x200) as u16); true }          // fc00::/7
                1 => { seg[0] = 0xfe80 | (r.below(0x40) as u16); true }           // fe80::/10
                2 => { seg = [0, 0, 0, 0, 0, 0, 0, 1]; true }                     // ::1
                3 => { seg[0] = 0x2000 | (r.below(0x1000) as u16); false }        // global 2000::/4
                _ => { seg[0] = [0xfbff, 0xfec0, 0x2a00][r.below(3) as usize]; false } // just outside
            };
            (TransportAddr::Ip(SocketAddr::new(IpAddr::V6(Ipv6Addr::from(seg)), port)), home)
        }
    }
}

fn run(seed: u64, n: usize) -> (usize, usize) {
    let mut r = R(seed | 1);
    let (mut wrong, mut wifi) = (0, 0);
    for i in 0..n {
        let k = r.below(4) as usize; // 0 paths (closed) … 3
        let ps: Vec<(TransportAddr, bool)> = (0..k).map(|_| path(&mut r)).collect();
        let want = if ps.iter().any(|p| p.1) { "wifi" } else { "tunnel" };
        if want == "wifi" { wifi += 1; }
        let got = way_of(ps.iter().map(|p| p.0.clone()));
        if got != want { wrong += 1; if wrong < 5 { eprintln!("case {i}: {:?} → {got}, want {want}", ps); } }
    }
    (wrong, wifi)
}

#[test]
fn ten_thousand_path_sets() {
    let (wrong, wifi) = run(20261208, 10_000);
    println!("way_of: 10,000 cases, {wrong} wrong, {wifi} home");
    assert_eq!(wrong, 0);
    assert!(wifi > 2_000 && wifi < 8_000, "both answers well covered: {wifi}");
}

#[test]
fn held_out() {
    assert_eq!(run(777_777, 10_000).0, 0);
}

#[test]
fn the_laptop_keeps_the_way_per_phone() {
    use superapp_phonelink::pairing::Devices;
    let (a, b) = ([1u8; 32], [2u8; 32]);
    let mut d = Devices::default();
    d.allow(&a, "Ali's Honor", 1).unwrap();
    assert_eq!(d.list[0].way, "", "nothing before the first request");
    d.set_way(&a, "tunnel");
    d.set_way(&b, "wifi"); // not paired: ignored
    d.set_way(&a, "carrier pigeon"); // not a way: ignored
    assert_eq!((d.list.len(), d.list[0].way.as_str()), (1, "tunnel"));
    // a list saved before this field existed still opens
    let old = r#"{"list":[{"id":"0101010101010101010101010101010101010101010101010101010101010101","name":"P","paired_ms":1,"seen_ms":2}]}"#;
    assert_eq!(Devices::from_json(old).list[0].way, "");
    assert!(Devices::from_json(&d.to_json()).list[0].way == "tunnel");
}
