# Archived: phone status bar with three ways (Wi-Fi / away · direct / away · tunnel)

**Archived 2026-12-09.** Two sessions built Ali's U4 ("the status bar shows which way") at the same time.
The one kept in the app is the phone-app branch's (`link::way_of`, two words: **Wi-Fi** or **tunnel**,
Lesson 92), because that session owns the phone code and its version is on both the phone and the laptop.
This copy is kept so it can come back with one prompt.

## What this version did differently
- **Three ways instead of two:** relay → "🌍 Away · tunnel"; direct to a home/private address → "🏠 Wi-Fi";
  direct to an internet address (away, but the two found each other without the relay) → "🌍 Away · direct".
  The kept version calls both "away" cases "tunnel".
- 4G carrier addresses (100.64.0.0/10) are never home; IPv4-mapped IPv6, fd00::/8 and fe80::/10 handled.
- Shown in the status bar for 2 minutes after the phone's last request (`FRESH_MS`).

## Files
- `route.rs` — was `app/phonelink/src/route.rs` (`is_home_ip`, `route_of`, `bar`).
- `route_generators.rs` — was `app/phonelink/tests/route_generators.rs`: 10,000 addresses + held-out against
  a separate answer key in number ranges; 10,000 status bars + held-out; 0 wrong; two broken versions caught.
- `change.patch` — the whole change (link.rs `State::new/saw/bar`, `phone_app.rs` `PhoneView.bar`,
  `PhoneSection.tsx` `PhoneBar`, `phone.ts` `barKey`, i18n `phone.bar*`, screenshots script), made against
  commit ad6d2d9. Commit with the build: 9f9320e on branch `ccr-ad7ecc60-0hbac6`.

## To bring it back
Ask: "bring back archive/phone-bar-3ways (three ways in the status bar)". The ideas to reuse in the kept
version are the third word ("Away · direct") and the 100.64/10 rule with its generator test; the code would be
moved into `link::way_of`, not added beside it.
