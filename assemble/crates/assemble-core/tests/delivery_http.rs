//! End-to-end delivery proof over real HTTP against the published catalog.
//!
//! This test is `#[ignore]`d because it depends on a local artifact that is not
//! committed: `assemble-packs/.test-release/` (produced by `pack-cli publish`).
//! It starts its own HTTP server on a random loopback port, serves the published
//! `catalog.json`, `catalog.sig` and pack ZIPs, then exercises the real
//! `HttpTransport` -> `fetch_signed_catalog` -> `install_signed` pipeline.
//!
//! Run it after publishing with a development key:
//!
//! ```text
//! cd assemble/tools/pack-cli
//! ASSEMBLE_TEST_PRIVATE_KEY_PEM="$(cat ~/.assemble/dev/ed25519.pem)" \
//!   node src/main.ts publish ../../../assemble-packs \
//!   ../../../assemble-packs/.test-release --base-url http://127.0.0.1:8765/
//! cd ../..
//! cargo test --test delivery_http -- --ignored --nocapture
//! ```

use assemble_core::error::Result;
use assemble_core::packs::catalog::PathAvailability;
use assemble_core::packs::install::{
    HttpTransport, Selection, fetch_signed_catalog, install_signed,
};
use assemble_core::storage::Storage;
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Development Ed25519 public key (public half is not secret). Must match the key
/// used by `pack-cli publish` when regenerating `.test-release`.
const DEV_PUBLIC_KEY: &str = "533c37233a1fb53def8c8361758688e5c55f81c799875d15ca80ea02f1d899b7";

fn release_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assemble-packs/.test-release")
}

struct Server {
    addr: SocketAddr,
    shutdown: Arc<AtomicBool>,
    handle: JoinHandle<()>,
}

impl Server {
    fn start(release_dir: PathBuf) -> Self {
        // The published catalog bakes in `--base-url http://127.0.0.1:8765/`,
        // so the server must bind that port to match the pack URLs.
        let listener = TcpListener::bind("127.0.0.1:8765").expect("bind loopback server on 8765");
        listener.set_nonblocking(true).expect("server non-blocking");
        let addr = listener.local_addr().expect("server address");
        let shutdown = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&shutdown);
        let handle = thread::spawn(move || {
            loop {
                if flag.load(Ordering::SeqCst) {
                    break;
                }
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let _ = serve_request(&mut stream, &release_dir);
                    }
                    Err(ref error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            addr,
            shutdown,
            handle,
        }
    }

    fn stop(self) {
        self.shutdown.store(true, Ordering::SeqCst);
        let _ = self.handle.join();
    }
}

fn serve_request(stream: &mut TcpStream, release_dir: &Path) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut buffer = [0_u8; 2048];
    let read = stream.read(&mut buffer).unwrap_or(0);
    if read == 0 {
        return Ok(());
    }
    let request = String::from_utf8_lossy(&buffer[..read]);
    let path = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");
    let name = path.rsplit('/').next().unwrap_or("catalog.json");
    let name = name.split('?').next().unwrap_or(name);

    let file = release_dir.join(name);
    let (status, body) = match fs::read(&file) {
        Ok(bytes) => ("200 OK", bytes),
        Err(_) => ("404 Not Found", b"not found".to_vec()),
    };
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(&body)?;
    stream.flush()
}

fn temp_root(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "assemble-delivery-http-{name}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&path).expect("temp root");
    path
}

fn walk_contains_solution(dir: &Path) -> bool {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return false,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().and_then(|name| name.to_str()) == Some("solution") {
                return true;
            }
            if walk_contains_solution(&path) {
                return true;
            }
        }
    }
    false
}

#[test]
#[ignore = "requires pack-cli publish to populate assemble-packs/.test-release"]
fn fetches_and_installs_ml_engineer_over_http() -> Result<()> {
    let release = release_dir();
    if !release.join("catalog.json").exists() {
        eprintln!(
            "skipping: {} does not exist; run pack-cli publish first",
            release.display()
        );
        return Ok(());
    }

    let server = Server::start(release);
    let catalog_url = format!("http://{}/catalog.json", server.addr);

    let signed = fetch_signed_catalog(&HttpTransport, &catalog_url, DEV_PUBLIC_KEY)?;
    let families = &signed.catalog.path_families;
    assert!(
        families.len() >= 14,
        "catalog should carry at least 14 path families, got {}",
        families.len()
    );
    let available: Vec<&str> = families
        .iter()
        .filter(|family| family.availability == PathAvailability::Available)
        .map(|family| family.id.as_str())
        .collect();
    assert!(available.contains(&"sde"), "sde family available");
    assert!(available.contains(&"ai"), "ai family available");
    assert!(
        signed.catalog.find("ai.ml-engineer").is_some(),
        "catalog should include the ai.ml-engineer pack"
    );

    let root = temp_root("install");
    let storage = Storage::open(root.join("db/assemble.sqlite3")).expect("storage opens");
    let app_data = root.join("app-data");
    // Mirrors selection_pack_ids: a neutral path (no sector) auto-includes the
    // neutral `general` sector so its sector-agnostic missions become playable.
    let selection = Selection {
        pack_ids: &["ai.ml-engineer".to_string(), "general".to_string()],
        sectors: &[],
    };
    let result = install_signed(
        &storage,
        &app_data,
        &signed,
        DEV_PUBLIC_KEY,
        &HttpTransport,
        selection,
        "0.1.0",
    )?;

    assert!(result.activated, "install should activate");
    assert_eq!(
        result.installed_pack_ids,
        vec!["ai.ml-engineer".to_string(), "general".to_string()]
    );
    assert!(
        result
            .mission_keys
            .iter()
            .any(|key| key.contains("fitting-a-constant")),
        "mission_keys: {:?}",
        result.mission_keys
    );
    assert!(
        result
            .mission_keys
            .iter()
            .any(|key| key.contains("fitting-a-line")),
        "mission_keys: {:?}",
        result.mission_keys
    );
    assert!(
        result
            .mission_keys
            .iter()
            .any(|key| key.contains("gradient-descent")),
        "mission_keys: {:?}",
        result.mission_keys
    );

    let active = app_data.join("packs/active");
    let installed = fs::read_dir(&active)
        .expect("active dir reads")
        .flatten()
        .map(|entry| entry.path())
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("ai.ml-engineer-"))
        })
        .expect("ai.ml-engineer pack directory exists");

    assert!(
        !walk_contains_solution(&installed),
        "published pack must not contain a solution/ directory"
    );
    assert!(
        installed.join("missions/fitting-a-line/brief.md").exists(),
        "mission brief should be present: {}",
        installed.display()
    );

    server.stop();
    let _ = fs::remove_dir_all(&root);
    Ok(())
}
