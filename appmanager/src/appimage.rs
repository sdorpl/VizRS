//! Informacja o aktualizacji AppImage – ten sam mechanizm co menedżery AppImage (Gear Lever, AppImageUpdate).
//!
//! Wydania pakietu wpisują do sekcji ELF `.upd_info` runtime'u AppImage napis
//! `gh-releases-zsync|sdorpl|<repo>|latest|<wzór>.AppImage.zsync` i dokładają obok plik `.zsync`
//! (`deploy/appimage/update-info.sh` w VizRS CG System; STYKI.md centrum). AppManager czyta tę samą sekcję:
//! po niej rozpoznaje AppImage aplikacji pakietu niezależnie od nazwy pliku (Gear Lever nadaje własne) i aktualizuje
//! taki plik na miejscu – bez drugiej kopii obok.

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// Największa sekcja `.upd_info`, jaką czytamy (runtime typ 2 ma 1024 B).
const MAX_INFO: u64 = 4096;

/// Napis z sekcji `.upd_info` pliku ELF (AppImage typ 2); pusta sekcja albo brak – `None`.
pub fn update_info(path: &Path) -> Option<String> {
    let mut f = std::fs::File::open(path).ok()?;
    update_info_from(&mut f)
}

fn read_at<R: Read + Seek>(r: &mut R, off: u64, buf: &mut [u8]) -> Option<()> {
    r.seek(SeekFrom::Start(off)).ok()?;
    r.read_exact(buf).ok()
}

fn u16_at(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}

fn u32_at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(b[i..i + 4].try_into().unwrap_or_default())
}

fn u64_at(b: &[u8], i: usize) -> u64 {
    u64::from_le_bytes(b[i..i + 8].try_into().unwrap_or_default())
}

/// ELF64 little-endian (AppImage x86_64): nagłówek → tablica sekcji → nazwy sekcji → `.upd_info`.
fn update_info_from<R: Read + Seek>(r: &mut R) -> Option<String> {
    let mut eh = [0u8; 64];
    read_at(r, 0, &mut eh)?;
    if &eh[..4] != b"\x7fELF" || eh[4] != 2 || eh[5] != 1 {
        return None;
    }
    let (shoff, shentsize, shnum, shstrndx) = (
        u64_at(&eh, 0x28),
        u16_at(&eh, 0x3A) as u64,
        u16_at(&eh, 0x3C) as u64,
        u16_at(&eh, 0x3E) as u64,
    );
    if shentsize != 64 || shnum == 0 || shnum > 512 || shstrndx >= shnum {
        return None;
    }
    let mut table = vec![0u8; (shnum * 64) as usize];
    read_at(r, shoff, &mut table)?;
    let sec = |i: usize| -> (u32, u64, u64) {
        let s = &table[i * 64..(i + 1) * 64];
        (u32_at(s, 0), u64_at(s, 24), u64_at(s, 32))
    };
    let (_, str_off, str_size) = sec(shstrndx as usize);
    if str_size == 0 || str_size > 64 * 1024 {
        return None;
    }
    let mut names = vec![0u8; str_size as usize];
    read_at(r, str_off, &mut names)?;
    let name_of = |n: u32| -> &[u8] {
        let rest = names.get(n as usize..).unwrap_or_default();
        &rest[..rest.iter().position(|&b| b == 0).unwrap_or(rest.len())]
    };
    let (_, off, size) = (0..shnum as usize)
        .map(sec)
        .find(|&(n, _, _)| name_of(n) == b".upd_info")?;
    if size == 0 || size > MAX_INFO {
        return None;
    }
    let mut data = vec![0u8; size as usize];
    read_at(r, off, &mut data)?;
    let end = data.iter().position(|&b| b == 0).unwrap_or(data.len());
    let s = std::str::from_utf8(&data[..end]).ok()?.trim();
    (!s.is_empty()).then(|| s.to_string())
}

/// Repozytorium (`właściciel/repo`) z informacji `gh-releases-zsync|właściciel|repo|latest|wzór.zsync`.
pub fn github_repo(info: &str) -> Option<String> {
    let p: Vec<&str> = info.split('|').collect();
    let ok = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b));
    (p.len() == 5 && p[0] == "gh-releases-zsync" && ok(p[1]) && ok(p[2]) && p[4].ends_with(".zsync"))
        .then(|| format!("{}/{}", p[1], p[2]))
}

/// AppImage tej aplikacji według informacji o aktualizacji (wskazuje jej repozytorium).
pub fn is_of_repo(path: &Path, repo: &str) -> bool {
    update_info(path)
        .and_then(|i| github_repo(&i))
        .is_some_and(|r| r == repo)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::io::Cursor;

    /// Minimalny ELF64 LE: sekcje [null, .shstrtab, .upd_info] (jak runtime AppImage, z danymi po nagłówku).
    pub fn elf_with(info: &str) -> Vec<u8> {
        let names = b"\0.shstrtab\0.upd_info\0".to_vec();
        let mut upd = vec![0u8; 1024];
        upd[..info.len()].copy_from_slice(info.as_bytes());
        let names_off = 64u64;
        let upd_off = names_off + names.len() as u64;
        let shoff = upd_off + upd.len() as u64;
        let mut f = vec![0u8; 64];
        f[..4].copy_from_slice(b"\x7fELF");
        f[4] = 2;
        f[5] = 1;
        f[0x28..0x30].copy_from_slice(&shoff.to_le_bytes());
        f[0x3A..0x3C].copy_from_slice(&64u16.to_le_bytes());
        f[0x3C..0x3E].copy_from_slice(&3u16.to_le_bytes());
        f[0x3E..0x40].copy_from_slice(&1u16.to_le_bytes());
        f.extend_from_slice(&names);
        f.extend_from_slice(&upd);
        let sh = |name: u32, off: u64, size: u64| {
            let mut s = vec![0u8; 64];
            s[..4].copy_from_slice(&name.to_le_bytes());
            s[24..32].copy_from_slice(&off.to_le_bytes());
            s[32..40].copy_from_slice(&size.to_le_bytes());
            s
        };
        f.extend(sh(0, 0, 0));
        f.extend(sh(1, names_off, names.len() as u64));
        f.extend(sh(11, upd_off, upd.len() as u64));
        // dalej obraz squashfs – AppManager go nie czyta
        f.extend_from_slice(b"hsqs");
        f
    }

    #[test]
    fn reads_update_info_section() {
        let info = "gh-releases-zsync|sdorpl|VizRS-CG-System|latest|VizRS-Trio-*-x86_64.AppImage.zsync";
        assert_eq!(
            update_info_from(&mut Cursor::new(elf_with(info))).as_deref(),
            Some(info)
        );
        // pusta sekcja (AppImage sprzed informacji o aktualizacji), nie ELF, ucięty plik
        assert_eq!(update_info_from(&mut Cursor::new(elf_with(""))), None);
        assert_eq!(update_info_from(&mut Cursor::new(b"#!/bin/sh\n".to_vec())), None);
        let mut cut = elf_with(info);
        cut.truncate(100);
        assert_eq!(update_info_from(&mut Cursor::new(cut)), None);
    }

    #[test]
    fn repo_from_update_info() {
        assert_eq!(
            github_repo("gh-releases-zsync|sdorpl|VizRS-CG-Artist|latest|VizRS.CG.Artist_*_amd64.AppImage.zsync")
                .as_deref(),
            Some("sdorpl/VizRS-CG-Artist")
        );
        assert_eq!(github_repo("zsync|https://example.com/x.AppImage.zsync"), None);
        assert_eq!(github_repo("gh-releases-zsync|a/b|c|latest|x.zsync"), None);
        assert_eq!(github_repo("gh-releases-zsync|a|b|latest|x.AppImage"), None);
    }
}
