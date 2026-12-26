//! Consoles and copies against real SSH servers on this machine.
#![allow(clippy::unwrap_used, clippy::panic)]

use russh::keys::HashAlg;
use secrecy::SecretString;
use std::sync::Arc;
use std::time::Duration;
use vertex_lab::{Lab, Runner};
use vertex_term::dropbox::{Delivery, DeliveryState, Dropbox, USER};
use vertex_term::ssh::{Connection, Login, Target};
use vertex_term::{Output, TermError};

fn target(port: u16, user: &str, password: &str, known: Option<String>) -> Target {
    Target {
        host: "127.0.0.1".into(),
        port,
        user: user.into(),
        login: Login::Password(SecretString::from(password.to_owned())),
        known,
        old_algorithms: false,
    }
}

/// Repeats the command, or prints many lines.
fn echo() -> Runner {
    Arc::new(|device, user, line| {
        Box::pin(async move {
            match line.as_str() {
                "long" => (0..5000).map(|n| format!("line {n}\n")).collect(),
                _ => format!("{user} on {device}: {line}"),
            }
        })
    })
}

async fn known(port: u16) -> String {
    match Connection::open(&target(port, "admin", "vertex-lab", None)).await {
        Err(TermError::UnknownHost { fingerprint, algorithm, .. }) => {
            assert_eq!(algorithm, "ssh-ed25519");
            fingerprint
        }
        other => panic!("{:?}", other.err()),
    }
}

#[tokio::test]
async fn hosts_and_users_are_checked() {
    let lab = Lab::start(None).await.unwrap();
    let port = lab.open_consoles(None, echo()).await.unwrap()[1].1.port();
    let key = known(port).await;
    assert!(key.starts_with("SHA256:"));
    let wrong = Connection::open(&target(port, "admin", "vertex-lab", Some("SHA256:other".into()))).await;
    assert!(matches!(wrong, Err(TermError::ChangedHost { fingerprint, .. }) if fingerprint == key));
    let refused = Connection::open(&target(port, "admin", "wrong", Some(key))).await;
    assert!(matches!(refused, Err(TermError::Refused { .. })), "{:?}", refused.err());
    drop(lab);
    let gone = Connection::open(&target(1, "admin", "x", None)).await;
    assert!(matches!(gone, Err(TermError::Unreachable { .. } | TermError::Timeout { .. })));
}

#[tokio::test]
async fn a_console_is_used_by_hand() {
    let lab = Lab::start(None).await.unwrap();
    let port = lab.open_consoles(None, echo()).await.unwrap()[1].1.port();
    let c = Connection::open(&target(port, "admin", "vertex-lab", Some(known(port).await))).await.unwrap();
    let (keys, mut output) = c.shell(120, 40).await.unwrap();
    let mut text = String::new();
    let mut read = async |until: &str, text: &mut String| {
        while !text.contains(until) {
            match tokio::time::timeout(Duration::from_secs(10), output.recv()).await.unwrap() {
                Some(Output::Data(d)) => text.push_str(&String::from_utf8_lossy(&d)),
                other => panic!("{other:?} after {text}"),
            }
        }
        std::mem::take(text)
    };
    assert!(read("> ", &mut text).await.contains("simulated device"));
    keys.resize(80, 24).await.unwrap();
    // A correction, and the same line again with the arrow key.
    keys.write("shoq\x7fw clock\r").await.unwrap();
    assert!(read(": show clock\r\n", &mut text).await.contains("admin on"));
    keys.write("\x1b[A\r").await.unwrap();
    read(": show clock\r\n", &mut text).await;
    // All of it arrives, however much it is.
    keys.write("long\r").await.unwrap();
    assert_eq!(read("line 4999\r\n", &mut text).await.matches("\nline ").count(), 5000);
    keys.write("exit\r").await.unwrap();
    loop {
        match tokio::time::timeout(Duration::from_secs(10), output.recv()).await.unwrap() {
            Some(Output::Closed(why)) => break assert_eq!(why, "The device ended the session"),
            Some(Output::Data(_)) => {}
            None => panic!("no reason"),
        }
    }
}

/// Speaks the SCP protocol as a firewall does.
async fn copy(
    port: u16,
    key: &str,
    password: &str,
    command: &str,
    send: &[u8],
) -> Result<Vec<u8>, TermError> {
    let c =
        russh::client::connect(Arc::default(), ("127.0.0.1", port), Trusting(key.to_owned())).await.unwrap();
    let mut c = c;
    if !c.authenticate_password(USER, password).await.unwrap().success() {
        return Err(TermError::Refused { host: String::new() });
    }
    let mut ch = c.channel_open_session().await.unwrap();
    ch.exec(true, command).await.unwrap();
    ch.data_bytes(send.to_vec()).await.unwrap();
    ch.eof().await.unwrap();
    let mut out = Vec::new();
    while let Some(m) = ch.wait().await {
        match m {
            russh::ChannelMsg::Data { data } => out.extend_from_slice(&data),
            russh::ChannelMsg::Failure => return Err(TermError::Closed),
            _ => {}
        }
    }
    Ok(out)
}

struct Trusting(String);

impl russh::client::Handler for Trusting {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        key: &russh::keys::PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        let russh::keys::PublicKeyOrCertificate::PublicKey { key, .. } = key else { return Ok(false) };
        Ok(key.fingerprint(HashAlg::Sha256).to_string() == self.0)
    }
}

#[tokio::test]
async fn firewalls_drop_and_fetch_files() {
    let folder = tempfile::tempdir().unwrap();
    let (tell, mut news) = tokio::sync::mpsc::unbounded_channel();
    let tell = move |d: &Delivery| tell.send(d.clone()).unwrap_or_default();
    let here = "127.0.0.1".parse().unwrap();
    let d = Dropbox::start(folder.path().to_owned(), here, 0, tell).await.unwrap();
    let (port, key, pass) = (d.address.port(), d.fingerprint.clone(), d.password.clone());
    let big = vec![7u8; 3_000_000];
    let mut message = b"T1700000000 0 1700000000 0\nC0644 3000000 ../evil/ts.tgz\n".to_vec();
    message.extend(&big);
    message.push(0);
    let reply = copy(port, &key, &pass, "scp -p -t /anywhere", &message).await.unwrap();
    assert_eq!(reply, [0, 0, 0, 0]);
    assert_eq!(std::fs::read(folder.path().join("ts.tgz")).unwrap(), big);
    let first = news.recv().await.unwrap();
    assert_eq!((first.file.as_str(), first.size, first.done), ("ts.tgz", 3_000_000, 0));
    let mut last = first.clone();
    while last.state == DeliveryState::Running {
        last = news.recv().await.unwrap();
    }
    assert_eq!((last.id, last.state, last.done), (first.id, DeliveryState::Complete, 3_000_000));
    // Half a file leaves nothing behind.
    copy(port, &key, &pass, "scp -t x", b"C0644 100 half.bin\nshort").await.unwrap();
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 1);
    let half = std::iter::from_fn(|| news.try_recv().ok()).last().unwrap();
    assert_eq!((half.file.as_str(), half.state), ("half.bin", DeliveryState::Failed), "{half:?}");

    let got = copy(port, &key, &pass, "scp -f ts.tgz", &[0, 0, 0]).await.unwrap();
    assert!(got.starts_with(b"C0644 3000000 ts.tgz\n") && got.len() == 21 + big.len() + 1);
    let none = copy(port, &key, &pass, "scp -f ../../secret", &[0]).await.unwrap();
    assert!(String::from_utf8_lossy(&none).contains("no such file"));
    assert!(copy(port, &key, &pass, "whoami", b"").await.is_err());
    assert!(copy(port, &key, "guess", "scp -t x", b"").await.is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn files_with_the_same_name_are_kept_apart() {
    use vertex_term::files::Files;
    let folder = tempfile::tempdir().unwrap();
    let here = "127.0.0.1".parse().unwrap();
    let d = Dropbox::start(folder.path().to_owned(), here, 0, |_| {}).await.unwrap();
    let (port, key, pass) = (d.address.port(), d.fingerprint.clone(), d.password.clone());
    // Three firewalls send their file at the same time, one way or the other.
    let message = |mark: u8| {
        let mut m = b"C0644 2000000 running-config.xml\n".to_vec();
        m.resize(m.len() + 2_000_000, mark);
        m.push(0);
        m
    };
    let (one, two) = (message(1), message(2));
    let from = folder.path().join("from");
    std::fs::create_dir(&from).unwrap();
    let own = from.join("x");
    std::fs::write(&own, vec![3u8; 2_000_000]).unwrap();
    let f = Files::open(&target(port, USER, &pass, Some(key.clone()))).await.unwrap();
    let (a, b, c) = tokio::join!(
        copy(port, &key, &pass, "scp -t /", &one),
        copy(port, &key, &pass, "scp -t /", &two),
        f.send(&own, "/Running-Config.xml", |_, _| {})
    );
    assert_eq!((a.unwrap(), b.unwrap(), c.unwrap()), (vec![0, 0, 0], vec![0, 0, 0], 2_000_000));
    // The same is true for a file that is fetched twice at the same time.
    let any = f.list("/").await.unwrap().into_iter().find(|f| !f.folder).unwrap().name;
    let (a, b) = tokio::join!(f.fetch(&any, &from, |_, _| {}), f.fetch(&any, &from, |_, _| {}));
    assert_ne!(a.unwrap(), b.unwrap());
    let mut marks = Vec::new();
    for f in std::fs::read_dir(folder.path()).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file()) {
        let data = std::fs::read(&f).unwrap();
        assert!(data.len() == 2_000_000 && data.iter().all(|b| *b == data[0]), "{}", f.display());
        marks.push(data[0]);
    }
    marks.sort_unstable();
    assert_eq!(marks, [1, 2, 3]);
}

#[tokio::test]
async fn files_travel_over_sftp() {
    use vertex_term::files::Files;
    let folder = tempfile::tempdir().unwrap();
    let here = "127.0.0.1".parse().unwrap();
    let d = Dropbox::start(folder.path().to_owned(), here, 0, |_| {}).await.unwrap();
    let f =
        Files::open(&target(d.address.port(), USER, &d.password, Some(d.fingerprint.clone()))).await.unwrap();
    assert_eq!(f.home().await.unwrap(), "/");
    let here = tempfile::tempdir().unwrap();
    let big: Vec<u8> = (0..5_000_000u32).map(|n| (n % 251) as u8).collect();
    let from = here.path().join("big.bin");
    std::fs::write(&from, &big).unwrap();
    let mut told = 0;
    assert_eq!(f.send(&from, "/../x/big.bin", |n, _| told = n).await.unwrap(), 5_000_000);
    assert_eq!(told, 5_000_000);
    assert_eq!(std::fs::read(folder.path().join("big.bin")).unwrap(), big);
    // The same name again does not replace the first.
    f.send(&from, "/big.bin", |_, _| {}).await.unwrap();
    let names: Vec<String> = f.list("/").await.unwrap().into_iter().map(|f| f.name).collect();
    assert_eq!(names, ["big (2).bin", "big.bin"]);
    // Neither does it when it comes back.
    let back = f.fetch("/../../big.bin", here.path(), |_, _| {}).await.unwrap();
    assert_eq!(back, here.path().join("big (2).bin"));
    assert_eq!(std::fs::read(&back).unwrap(), big);
    // A visitor can neither delete nor look elsewhere.
    let no = f.remove("/big.bin", false).await.unwrap_err().to_string();
    assert!(no.ends_with(": this user is not allowed to do that with /big.bin"), "{no}");
    assert!(f.rename("/big.bin", "/other").await.is_err());
    assert!(f.make_folder("/sub").await.is_err());
    let none = f.fetch("/nothing", here.path(), |_, _| {}).await.unwrap_err().to_string();
    assert!(none.ends_with(": there is no /nothing"), "{none}");
    assert!(f.fetch("/..", here.path(), |_, _| {}).await.is_err());
    assert_eq!(std::fs::read_dir(here.path()).unwrap().count(), 2);
}
