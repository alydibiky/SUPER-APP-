//! Gmail in the app (GG2): the pasted keys are checked, the outgoing email can't be bent, and the whole sign-in is
//! played end to end on this computer — a pretend browser answers on 127.0.0.1 and a pretend Google gives keys — so
//! every promise is checked: only our own answer is used, the permissions are exactly those asked, the long key goes
//! to the key store, and a wrong or refused answer leaves nothing connected.

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::sync::{Arc, Mutex};
use superapp_desktop_lib::connections::{Card, Connections, KeyStore, State};
use superapp_desktop_lib::gmail_desk::*;
use superapp_desktop_lib::google::Http;

#[test]
fn pasted_keys_are_checked() {
    assert!(check_client(" 1234-abc.apps.googleusercontent.com ", " GOCSPX-abc_DEF ").is_ok());
    assert_eq!(check_client("1234-abc", "s").unwrap_err(), "client_id_looks_wrong");
    assert_eq!(check_client("x y.apps.googleusercontent.com", "s").unwrap_err(), "client_id_looks_wrong");
    assert_eq!(check_client("1-a.apps.googleusercontent.com", "").unwrap_err(), "secret_looks_wrong");
    assert_eq!(check_client("1-a.apps.googleusercontent.com", "has space").unwrap_err(), "secret_looks_wrong");
}

#[test]
fn the_email_cannot_grow_extra_headers() {
    let c = Card { app: "gmail".into(), from: "support@attune".into(), to: vec!["mona@example.com\r\nBcc: spy@evil.example".into()],
        subject: "Re: charged twice\r\nBcc: spy@evil.example".into(), text: "أهلا منى،\nتم.".into(), files: vec![] };
    let raw = raw_email(&c);
    let head = raw.split("\r\n\r\n").next().unwrap();
    assert_eq!(head.lines().count(), 5, "{head}");
    assert!(!head.lines().any(|l| l.starts_with("Bcc")), "{head}");
    let ar = Card { subject: "رد: الفاتورة".into(), ..c.clone() };
    assert!(raw_email(&ar).contains("Subject: =?UTF-8?B?"));
    use base64::Engine as _;
    let body: String = raw.split("\r\n\r\n").nth(1).unwrap().split("\r\n").collect();
    assert_eq!(String::from_utf8(base64::engine::general_purpose::STANDARD.decode(body).unwrap()).unwrap(), "أهلا منى،\r\nتم.");
}

#[test]
fn keys_drive_connections() {
    let s: Arc<dyn Secrets> = Arc::new(MemSecrets::default());
    let mut k = GoogleKeys(s.clone());
    assert!(!k.has("gmail"));
    s.set("SuperApp/google/gmail", "1//r").unwrap();
    assert!(k.has("gmail") && !k.has("outlook"));
    k.remove("gmail");
    assert!(s.get("SuperApp/google/gmail").is_none(), "Disconnect removes the key (GG-U6)");
}

/// A pretend Google token server.
struct Google { asked: Mutex<Vec<Vec<(String, String)>>>, give_scope: String, give_refresh: bool }
impl Http for &Google {
    fn post_form(&mut self, _url: &str, form: &[(&'static str, String)]) -> Result<Value, String> {
        self.asked.lock().unwrap().push(form.iter().map(|(a, b)| (a.to_string(), b.clone())).collect());
        let mut v = json!({"access_token": "ya29.a", "expires_in": 3599, "scope": self.give_scope});
        if self.give_refresh { v["refresh_token"] = json!("1//long"); }
        Ok(v)
    }
    fn get(&mut self, _: &str, _: &str) -> Result<Value, String> { unreachable!() }
    fn post_json(&mut self, _: &str, _: &str, _: &Value) -> Result<Value, String> { unreachable!() }
}

/// A pretend browser: reads the sign-in address, then calls 127.0.0.1 like Google's redirect would.
fn browser(how: &'static str) -> impl Fn(&str) -> Result<(), String> {
    move |url: &str| {
        let q = url.split_once('?').unwrap().1.to_string();
        let get = |k: &str| q.split('&').find_map(|kv| kv.strip_prefix(&format!("{k}="))).unwrap_or("").to_string();
        let redirect = get("redirect_uri").replace("%3A", ":").replace("%2F", "/");
        let state = get("state");
        assert_eq!(get("code_challenge_method"), "S256");
        let port = redirect.rsplit(':').next().unwrap().to_string();
        std::thread::spawn(move || {
            let call = |path: String| {
                let mut s = std::net::TcpStream::connect(format!("127.0.0.1:{port}")).unwrap();
                s.write_all(format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").as_bytes()).unwrap();
                let mut r = String::new();
                let _ = s.read_to_string(&mut r);
                r
            };
            let r = call("/favicon.ico".into());
            assert!(r.starts_with("HTTP/1.1 404"), "{r}");
            match how {
                "ok" => { assert!(call(format!("/?state={state}&code=4%2F0Agood&scope=x")).contains("connected")); }
                "wrong_state_then_ok" => { call("/?state=WRONG&code=4%2F0Abad".into()); call(format!("/?state={state}&code=4%2F0Agood")); }
                "cancel" => { call(format!("/?state={state}&error=access_denied")); }
                _ => unreachable!(),
            }
        });
        Ok(())
    }
}

fn with_client() -> Arc<dyn Secrets> {
    let s: Arc<dyn Secrets> = Arc::new(MemSecrets::default());
    s.set("SuperApp/google/client", &json!({"id": "1-a.apps.googleusercontent.com", "secret": "GOCSPX-x"}).to_string()).unwrap();
    s
}

#[test]
fn sign_in_end_to_end() {
    let read = "https://www.googleapis.com/auth/gmail.readonly";
    // the right answer: code swapped with the same verifier, long key kept
    let s = with_client();
    let g = Google { asked: Mutex::new(vec![]), give_scope: read.into(), give_refresh: true };
    sign_in(&*s, &mut &g, false, &browser("ok")).unwrap();
    assert_eq!(s.get("SuperApp/google/gmail").as_deref(), Some("1//long"));
    let form = &g.asked.lock().unwrap()[0];
    let get = |k: &str| form.iter().find(|(a, _)| a == k).unwrap().1.clone();
    assert_eq!((get("code"), get("grant_type")), ("4/0Agood".to_string(), "authorization_code".to_string()));
    assert_eq!(get("code_verifier").len(), 43);
    // an answer to someone else's question is ignored; ours is used
    let s = with_client();
    let g = Google { asked: Mutex::new(vec![]), give_scope: read.into(), give_refresh: true };
    sign_in(&*s, &mut &g, false, &browser("wrong_state_then_ok")).unwrap();
    assert_eq!(g.asked.lock().unwrap().len(), 1, "only one code was swapped");
    assert_eq!(g.asked.lock().unwrap()[0].iter().find(|(a, _)| a == "code").unwrap().1, "4/0Agood");
    // Ali pressed Cancel → nothing kept
    let s = with_client();
    let g = Google { asked: Mutex::new(vec![]), give_scope: read.into(), give_refresh: true };
    assert_eq!(sign_in(&*s, &mut &g, false, &browser("cancel")).unwrap_err(), "google:access_denied");
    assert!(s.get("SuperApp/google/gmail").is_none() && g.asked.lock().unwrap().is_empty());
    // Google gave sending while we asked reading only → refused, nothing kept
    let s = with_client();
    let g = Google { asked: Mutex::new(vec![]), give_scope: format!("{read} https://www.googleapis.com/auth/gmail.send"), give_refresh: true };
    assert!(sign_in(&*s, &mut &g, false, &browser("ok")).unwrap_err().starts_with("scopes_differ"));
    assert!(s.get("SuperApp/google/gmail").is_none());
    // no client pasted yet → nothing opened
    let empty: Arc<dyn Secrets> = Arc::new(MemSecrets::default());
    assert_eq!(sign_in(&*empty, &mut &g, false, &|_: &str| panic!("must not open")).unwrap_err(), "gmail_client_missing");
    // after it, Connections sees Gmail as reading only (never sending by itself)
    let s = with_client();
    let g = Google { asked: Mutex::new(vec![]), give_scope: read.into(), give_refresh: true };
    sign_in(&*s, &mut &g, false, &browser("ok")).unwrap();
    let mut c = Connections::open(None, Box::new(GoogleKeys(s.clone())));
    assert_eq!(c.connected("gmail").unwrap(), State::Reading);
}
