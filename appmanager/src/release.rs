//! Wydania z API GitHuba i `SHA256SUMS.txt`. Wszystko z sieci jest obce: odpowiedzi mają limity rozmiaru,
//! adresy pobierania muszą wskazywać pliki wydania tego repozytorium, sumy muszą wyglądać jak sumy SHA-256.

use std::io::Read;
use std::time::Duration;

use serde_json::Value;

use crate::lang::{t, tf};
use crate::sha256::{hex, Sha256};
use crate::version::Version;

const MAX_API: u64 = 2 * 1024 * 1024;
const MAX_SUMS: u64 = 64 * 1024;
/// Największa paczka, jaką pobieramy (AppImage okna panelu z GStreamerem ma ok. 150 MB).
pub const MAX_PACKAGE: u64 = 1024 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct Asset {
    pub name: String,
    pub size: u64,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Release {
    pub version: Version,
    /// data wydania RRRR-MM-DD
    pub date: String,
    pub assets: Vec<Asset>,
}

impl Release {
    pub fn asset(&self, name: &str) -> Option<&Asset> {
        self.assets.iter().find(|a| a.name == name)
    }
}

fn safe_name(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 200
        && !n.starts_with('.')
        && n.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-+".contains(&b))
}

/// Odpowiedź `GET /repos/{repo}/releases/latest`.
pub fn parse_release(json: &str, repo: &str) -> Result<Release, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| tf("odpowiedź GitHuba: {e}", &[("e", &e.to_string())]))?;
    release_from(&v, repo, "")
}

/// Lista `GET /repos/{repo}/releases` (od najnowszego): pierwsze wydanie bez szkicu i wydania wstępnego ze znacznikiem
/// `<prefix><wersja>` – centrum wydaje pod znacznikami `appmanager-v…` (obok mogą kiedyś stanąć inne).
pub fn parse_tagged(json: &str, repo: &str, prefix: &str) -> Result<Release, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| tf("odpowiedź GitHuba: {e}", &[("e", &e.to_string())]))?;
    v.as_array()
        .map(|a| a.as_slice())
        .unwrap_or(&[])
        .iter()
        .take(100)
        .filter(|r| r["draft"].as_bool() != Some(true) && r["prerelease"].as_bool() != Some(true))
        .find(|r| r["tag_name"].as_str().is_some_and(|tag| tag.starts_with(prefix)))
        .ok_or_else(|| tf("brak wydania {prefix}…", &[("prefix", prefix)]))
        .and_then(|r| release_from(r, repo, prefix))
}

fn release_from(v: &Value, repo: &str, prefix: &str) -> Result<Release, String> {
    if v["draft"].as_bool() == Some(true) {
        return Err(t("wydanie jest szkicem"));
    }
    let tag = v["tag_name"].as_str().ok_or_else(|| t("wydanie bez znacznika"))?;
    let version = tag.strip_prefix(prefix).and_then(Version::parse).ok_or_else(|| {
        tf(
            "nieznany znacznik wydania: {tag}",
            &[("tag", &tag.chars().take(40).collect::<String>())],
        )
    })?;
    let date = v["published_at"]
        .as_str()
        .unwrap_or("")
        .chars()
        .take(10)
        .collect::<String>();
    let date = if date.len() == 10 && date.bytes().all(|b| b.is_ascii_digit() || b == b'-') {
        date
    } else {
        String::new()
    };
    let prefix = format!("https://github.com/{repo}/releases/download/{tag}/");
    let mut assets = Vec::new();
    for a in v["assets"]
        .as_array()
        .map(|a| a.as_slice())
        .unwrap_or(&[])
        .iter()
        .take(200)
    {
        let (Some(name), Some(url), Some(size)) = (
            a["name"].as_str(),
            a["browser_download_url"].as_str(),
            a["size"].as_u64(),
        ) else {
            continue;
        };
        if safe_name(name) && url == format!("{prefix}{name}") {
            assets.push(Asset {
                name: name.into(),
                size,
                url: url.into(),
            });
        }
    }
    Ok(Release { version, date, assets })
}

/// `SHA256SUMS.txt`: wiersze `<64 znaki szesnastkowe>  <plik>` (także `*plik` z trybu binarnego).
pub fn parse_sums(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|l| {
            let (h, n) = l.trim().split_once(char::is_whitespace)?;
            let n = n.trim().trim_start_matches('*');
            // nazwy ze spacjami (bundler Tauri: „VizRS CG Artist_…”) – GitHub przy wgrywaniu zamienia spacje na kropki
            let dotted = n.replace(' ', ".");
            (h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()) && safe_name(&dotted))
                .then(|| (h.to_ascii_lowercase(), dotted))
        })
        .collect()
}

pub fn sum_for<'a>(sums: &'a [(String, String)], name: &str) -> Option<&'a str> {
    sums.iter().find(|(_, n)| n == name).map(|(h, _)| h.as_str())
}

fn agent(body_timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_recv_body(Some(body_timeout))
        .user_agent(format!("vizrs-appmanager/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

fn get_text(url: &str, limit: u64) -> Result<String, String> {
    let mut r = agent(Duration::from_secs(60))
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("{e}"))?;
    r.body_mut()
        .with_config()
        .limit(limit)
        .read_to_string()
        .map_err(|e| format!("{e}"))
}

/// Najnowsze wydanie repozytorium (bez wstępnych – GitHub `latest` je pomija).
pub fn latest(repo: &str) -> Result<Release, String> {
    let json = get_text(&format!("https://api.github.com/repos/{repo}/releases/latest"), MAX_API)?;
    parse_release(&json, repo)
}

/// Najnowsze wydanie repozytorium ze znacznikiem `<prefix><wersja>` (bez wstępnych).
pub fn latest_tagged(repo: &str, prefix: &str) -> Result<Release, String> {
    let json = get_text(
        &format!("https://api.github.com/repos/{repo}/releases?per_page=30"),
        MAX_API * 4,
    )?;
    parse_tagged(&json, repo, prefix)
}

pub fn sums(rel: &Release) -> Result<Vec<(String, String)>, String> {
    let a = rel
        .asset("SHA256SUMS.txt")
        .ok_or_else(|| t("wydanie bez SHA256SUMS.txt – paczki nie da się sprawdzić"))?;
    Ok(parse_sums(&get_text(&a.url, MAX_SUMS)?))
}

/// Pobiera paczkę do `dst`, licząc SHA-256 w locie; zgodność rozmiaru i sumy – inaczej plik jest usuwany.
pub fn download(
    asset: &Asset,
    want_sha: &str,
    dst: &std::path::Path,
    progress: &dyn Fn(u64, u64),
) -> Result<(), String> {
    if asset.size == 0 || asset.size > MAX_PACKAGE {
        return Err(tf(
            "nieoczekiwany rozmiar paczki: {n} B",
            &[("n", &asset.size.to_string())],
        ));
    }
    let res = (|| {
        let r = agent(Duration::from_secs(60 * 60))
            .get(&asset.url)
            .call()
            .map_err(|e| format!("{e}"))?;
        let mut body = r.into_body().into_reader();
        let mut f = std::fs::File::create(dst).map_err(|e| format!("{}: {e}", dst.display()))?;
        let mut sha = Sha256::default();
        let mut buf = vec![0u8; 256 * 1024];
        let mut got = 0u64;
        loop {
            let n = body
                .read(&mut buf)
                .map_err(|e| tf("pobieranie: {e}", &[("e", &e.to_string())]))?;
            if n == 0 {
                break;
            }
            got += n as u64;
            if got > asset.size {
                return Err(t("paczka większa niż w opisie wydania"));
            }
            sha.update(&buf[..n]);
            std::io::Write::write_all(&mut f, &buf[..n]).map_err(|e| format!("{}: {e}", dst.display()))?;
            progress(got, asset.size);
        }
        f.sync_all().map_err(|e| format!("{}: {e}", dst.display()))?;
        if got != asset.size {
            return Err(tf(
                "pobrano {got} z {all} B",
                &[("got", &got.to_string()), ("all", &asset.size.to_string())],
            ));
        }
        let have = hex(&sha.finish());
        if have != want_sha {
            return Err(tf(
                "suma SHA-256 się nie zgadza (jest {have}…, ma być {want}…) – paczka odrzucona",
                &[("have", &have[..12]), ("want", &want_sha[..12])],
            ));
        }
        Ok(())
    })();
    if res.is_err() {
        let _ = std::fs::remove_file(dst);
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPO: &str = "sdorpl/VizRS-CG-Playout";

    fn json(assets: &str) -> String {
        format!(r#"{{"tag_name":"v26.11.40","draft":false,"published_at":"2026-11-29T08:10:00Z","assets":[{assets}]}}"#)
    }

    #[test]
    fn reads_release_and_rejects_foreign_links() {
        let ok = "https://github.com/sdorpl/VizRS-CG-Playout/releases/download/v26.11.40/VizRS-CG-Playout-26.11.40-x86_64.AppImage";
        let a = format!(
            r#"{{"name":"VizRS-CG-Playout-26.11.40-x86_64.AppImage","size":5,"browser_download_url":"{ok}"}},
               {{"name":"zły.exe","size":5,"browser_download_url":"https://evil.example/zły.exe"}},
               {{"name":"inny.dmg","size":5,"browser_download_url":"https://github.com/kto/inny/releases/download/v26.11.40/inny.dmg"}},
               {{"name":"../x","size":5,"browser_download_url":"https://github.com/sdorpl/VizRS-CG-Playout/releases/download/v26.11.40/../x"}}"#
        );
        let r = parse_release(&json(&a), REPO).unwrap();
        assert_eq!(r.version.as_str(), "26.11.40");
        assert_eq!(r.date, "2026-11-29");
        assert_eq!(r.assets.len(), 1);
        assert_eq!(r.assets[0].url, ok);
        assert!(parse_release(r#"{"tag_name":"nightly"}"#, REPO).is_err());
        assert!(parse_release(r#"{"tag_name":"v1.0","draft":true}"#, REPO).is_err());
    }

    #[test]
    fn reads_tagged_release_from_list() {
        let hub = "sdorpl/VizRS";
        let url = "https://github.com/sdorpl/VizRS/releases/download/appmanager-v26.12.3/SHA256SUMS.txt";
        let list = format!(
            r#"[{{"tag_name":"appmanager-v26.12.4-rc1","prerelease":true,"assets":[]}},
               {{"tag_name":"inne-v9.0","assets":[]}},
               {{"tag_name":"appmanager-v26.12.3","published_at":"2026-12-02T10:00:00Z",
                 "assets":[{{"name":"SHA256SUMS.txt","size":9,"browser_download_url":"{url}"}}]}},
               {{"tag_name":"appmanager-v26.12.2","assets":[]}}]"#
        );
        let r = parse_tagged(&list, hub, "appmanager-v").unwrap();
        assert_eq!(r.version.as_str(), "26.12.3");
        assert_eq!(r.assets.len(), 1);
        assert!(parse_tagged("[]", hub, "appmanager-v").is_err());
        assert!(parse_tagged(r#"[{"tag_name":"appmanager-vX"}]"#, hub, "appmanager-v").is_err());
    }

    #[test]
    fn reads_sums() {
        let h = "a".repeat(64);
        let text = format!(
            "{h}  plik.deb\n{h} *plik2.exe\nzła linia\n{}  krótka\n{h}  ../x\n{h}  VizRS CG Artist_26.11.14_amd64.deb\n",
            "b".repeat(10)
        );
        let s = parse_sums(&text);
        assert_eq!(s.len(), 3);
        // CG Artist 26.11.14: suma liczona dla nazwy ze spacjami, plik w wydaniu z kropkami
        assert_eq!(sum_for(&s, "VizRS.CG.Artist_26.11.14_amd64.deb"), Some(h.as_str()));
        assert_eq!(sum_for(&s, "plik2.exe"), Some(h.as_str()));
        assert_eq!(sum_for(&s, "brak"), None);
    }
}

/// Prawdziwe wydanie z GitHuba: `cargo test -- --ignored` (sieć; pobiera ok. 5 MB).
#[cfg(test)]
mod network {
    use super::*;
    use crate::catalog::{Scope, APPS};
    use crate::platform::{Arch, LinuxPkg, Os, Platform};

    #[test]
    #[ignore]
    fn downloads_and_checks_a_real_package() {
        let trio = &APPS[0];
        let rel = latest(trio.repo).unwrap();
        let p = Platform {
            os: Os::Linux,
            arch: Arch::X86_64,
            pkg: LinuxPkg::Apt,
        };
        let (_, name) = trio.package_for(&p, Scope::System, rel.version.as_str()).unwrap();
        let asset = rel.asset(&name).unwrap();
        let s = sums(&rel).unwrap();
        let want = sum_for(&s, &name).unwrap();
        let dir = std::env::temp_dir().join(format!("vizrs-am-net-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join(&name);
        let calls = std::cell::Cell::new(0u32);
        download(asset, want, &f, &|_, _| calls.set(calls.get() + 1)).unwrap();
        assert_eq!(std::fs::metadata(&f).unwrap().len(), asset.size);
        assert!(calls.get() > 0);
        // zła suma – paczka odrzucona i usunięta
        let bad = "0".repeat(64);
        let e = download(asset, &bad, &f, &|_, _| {}).unwrap_err();
        assert!(e.contains("SHA-256"), "{e}");
        assert!(!f.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Wydanie AppManagera w centrum ma paczkę dla każdego sposobu instalacji (samoaktualizacja).
    #[test]
    #[ignore]
    fn appmanager_release_has_every_package() {
        use crate::selfupdate::{Install, REPO, TAG_PREFIX};
        let rel = latest_tagged(REPO, TAG_PREFIX).unwrap();
        let v = rel.version.as_str();
        let s = sums(&rel).unwrap();
        let p = std::path::PathBuf::new;
        for inst in [
            Install::AppImage(p()),
            Install::Deb,
            Install::Rpm,
            Install::Tar(p()),
            Install::WinSetup { exe: p(), user: true },
            Install::WinZip(p()),
        ] {
            let name = inst.asset(v);
            assert!(rel.asset(&name).is_some() && sum_for(&s, &name).is_some(), "{name}");
        }
        // obraz .dmg: Apple Silicon zawsze, Intel od 26.12.4 (nazwa z Install::asset zależy od architektury budowy)
        let mut macs = vec![format!("VizRS-AppManager-{v}-macos-arm64.dmg")];
        if rel.version >= crate::version::Version::parse("26.12.4").unwrap() {
            macs.push(format!("VizRS-AppManager-{v}-macos-x86_64.dmg"));
        }
        for name in macs {
            assert!(rel.asset(&name).is_some() && sum_for(&s, &name).is_some(), "{name}");
        }
    }

    /// Samoaktualizacja z archiwum `.tar.gz` na Linuksie: pobranie, suma, rozpakowanie i podmiana programu na miejscu.
    #[cfg(target_os = "linux")]
    #[test]
    #[ignore]
    fn self_update_from_tar() {
        use crate::selfupdate::{apply, Install, REPO, TAG_PREFIX};
        let rel = latest_tagged(REPO, TAG_PREFIX).unwrap();
        let dir = std::env::temp_dir().join(format!("vizrs-am-self-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("work")).unwrap();
        let exe = dir.join("vizrs-appmanager");
        std::fs::write(&exe, "#!/bin/sh\necho stara\n").unwrap();
        let inst = Install::Tar(exe.clone());
        let name = inst.asset(rel.version.as_str());
        let s = sums(&rel).unwrap();
        let file = dir.join("work").join(&name);
        download(
            rel.asset(&name).unwrap(),
            sum_for(&s, &name).unwrap(),
            &file,
            &|_, _| {},
        )
        .unwrap();
        let p = Platform {
            os: Os::Linux,
            arch: Arch::X86_64,
            pkg: LinuxPkg::Apt,
        };
        apply(&inst, &p, &file, &dir.join("work")).unwrap();
        let out = std::process::Command::new(&exe).arg("--version").output().unwrap();
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).trim(),
            format!("vizrs-appmanager {}", rel.version.as_str())
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
