use super::*;
use flate2::{Compression, write::GzEncoder};
use serde_json::json;
use sha2::{Digest, Sha256};

fn archive(path: &Path, label: &str) {
    let mut tar = tar::Builder::new(GzEncoder::new(
        File::create(path).unwrap(),
        Compression::fast(),
    ));
    let mut append = |name: &str, bytes: &[u8]| {
        let mut header = tar::Header::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        tar.append_data(&mut header, name, bytes).unwrap();
    };
    let build = format!("commit={}\nplatform={TARGET}\n", "a".repeat(40));
    let worker = if cfg!(windows) {
        "bin/richview-sql-worker.exe"
    } else {
        "bin/richview-sql-worker"
    };
    let uninstall = if cfg!(windows) {
        "uninstall.ps1"
    } else {
        "uninstall.sh"
    };
    let mut sums = String::new();
    for (name, data) in [
        (package::CLI, label),
        (worker, label),
        ("BUILD", &build),
        (uninstall, "uninstall"),
    ] {
        append(name, data.as_bytes());
        sums.push_str(&format!("{:x}  {name}\n", Sha256::digest(data.as_bytes())));
    }
    append("SHA256SUMS", sums.as_bytes());
    tar.into_inner().unwrap().finish().unwrap();
}

#[test]
fn switches_whole_owned_packages_and_recovers_history_before_rollback() {
    let dir = tempfile::tempdir().unwrap();
    let live = dir.path().join("live");
    fs::create_dir(&live).unwrap();
    let file = dir.path().join("archive");
    archive(&file, "old");
    package::unpack(&file, &live).unwrap();
    let mut install = Install::open(live.clone()).unwrap();
    assert!(Install::open(live.clone()).is_err());
    let stage = install.stage().unwrap();
    archive(&file, "new");
    package::unpack(&file, stage.path()).unwrap();
    fs::write(live.join("my-report.rmd"), "keep").unwrap();
    assert!(install.replace(stage).is_err());
    assert_eq!(fs::read(live.join(package::CLI)).unwrap(), b"old");
    fs::remove_file(live.join("my-report.rmd")).unwrap();
    let stage = install.stage().unwrap();
    package::unpack(&file, stage.path()).unwrap();
    let slot = stage.path().to_owned();
    // Simulate process exit after the filesystem switch but before committing the new history.
    let pending = json!({"pending":{"from":package::identity(&live).unwrap(),"to":package::identity(&slot).unwrap(),"slot":slot.file_name().unwrap().to_str().unwrap()},"previous":null});
    install.replace(stage).unwrap();
    assert_eq!(fs::read(live.join(package::CLI)).unwrap(), b"new");
    drop(install);
    write_json(
        &dir.path().join("live.richview-update/history.json"),
        &pending,
    )
    .unwrap();
    Install::open(live.clone()).unwrap().rollback().unwrap();
    assert_eq!(fs::read(live.join(package::CLI)).unwrap(), b"old");
    package::verify(&live).unwrap();
}

#[tokio::test]
async fn verifies_manifest_origin_size_and_digest_before_using_the_archive() {
    use axum::{Router, routing::get};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let wanted = format!("{:x}", Sha256::digest(b"abc"));
    let fixture = |schema, url: String, size, hash: String| {
        json!({
            "schema":schema,"version":"3.2.2","released_at":"2026-12-04T00:00:00Z",
            "notes_url":"https://github.com/1vecera/richview/releases/tag/v3.2.2",
            "targets":{(TARGET):{"url":url,"size":size,"sha256":hash}}
        })
    };
    let url = format!("{base}/archive");
    let good = fixture(1, url.clone(), 3, wanted.clone());
    let body = good.to_string();
    let app = Router::new()
        .route(
            "/latest.json",
            get(move |headers: axum::http::HeaderMap| async move {
                assert_eq!(headers["user-agent"], "RichView");
                assert!(!headers.contains_key("authorization") && !headers.contains_key("referer"));
                body
            }),
        )
        .route("/archive", get(|| async { "abc" }));
    let host = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let source = Source::new(Some(format!("{base}/latest.json"))).unwrap();
    let release = source.latest().await.unwrap();
    let dir = tempfile::tempdir().unwrap();
    source
        .download(&release, &dir.path().join("good"))
        .await
        .unwrap();
    assert!(
        source
            .parse(&serde_json::to_vec(&fixture(2, url.clone(), 3, wanted.clone())).unwrap())
            .is_err()
    );
    assert!(
        source
            .parse(
                &serde_json::to_vec(&fixture(
                    1,
                    "http://127.0.0.1:1/archive".into(),
                    3,
                    wanted.clone()
                ))
                .unwrap()
            )
            .is_err()
    );
    assert!(
        Source::new(None)
            .unwrap()
            .parse(good.to_string().as_bytes())
            .is_err()
    );
    for (name, size, hash) in [
        ("truncated", 4, wanted.clone()),
        ("oversize", 2, wanted),
        ("checksum", 3, "0".repeat(64)),
    ] {
        let bad = source
            .parse(fixture(1, url.clone(), size, hash).to_string().as_bytes())
            .unwrap();
        assert!(source.download(&bad, &dir.path().join(name)).await.is_err());
    }
    host.abort();
}
