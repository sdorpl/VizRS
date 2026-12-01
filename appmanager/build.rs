//! Zasoby programu Windows (MSVC): ikona pliku (Eksplorator, Menu Start, pasek zadań), manifest (Windows 10,
//! świadomość DPI per monitor, kontrolki v6, UTF-8) i VERSIONINFO (opis w Menedżerze zadań, „Szczegóły” pliku).
//! Plik `.res` składany tutaj z `assets/icons/appmanager.ico` – bez crate'a i bez `rc.exe`; link.exe przyjmuje `.res`
//! wprost. Inne systemy i cel GNU – bez zasobów (ikona okna i tak idzie z `ViewportBuilder::with_icon`).

use std::path::PathBuf;

const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
const RT_VERSION: u16 = 16;
const RT_MANIFEST: u16 = 24;
const LANG_EN_US: u16 = 0x0409;

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity type="win32" name="VizRS.AppManager" version="1.0.0.0" processorArchitecture="amd64"/>
  <description>VizRS AppManager</description>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0"
        processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
      <activeCodePage xmlns="http://schemas.microsoft.com/SMI/2019/WindowsSettings">UTF-8</activeCodePage>
    </windowsSettings>
  </application>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
</assembly>
"#;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icons/appmanager.ico");
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    if var("CARGO_CFG_TARGET_OS") != "windows" || var("CARGO_CFG_TARGET_ENV") != "msvc" {
        return;
    }
    let ico = std::fs::read("assets/icons/appmanager.ico").expect("assets/icons/appmanager.ico");
    let res = resources(&ico, &var("CARGO_PKG_VERSION"));
    let out = PathBuf::from(var("OUT_DIR")).join("vizrs-appmanager.res");
    std::fs::write(&out, res).expect("zapis .res");
    println!("cargo:rustc-link-arg-bins={}", out.display());
}

fn u16le(v: &mut Vec<u8>, x: u16) {
    v.extend_from_slice(&x.to_le_bytes());
}

fn u32le(v: &mut Vec<u8>, x: u32) {
    v.extend_from_slice(&x.to_le_bytes());
}

fn align4(v: &mut Vec<u8>) {
    while !v.len().is_multiple_of(4) {
        v.push(0);
    }
}

fn utf16z(v: &mut Vec<u8>, s: &str) {
    for c in s.encode_utf16().chain([0]) {
        u16le(v, c);
    }
}

/// Wpis pliku `.res`: nagłówek (typ i nazwa jako liczby) i dane wyrównane do 4 bajtów.
fn entry(res: &mut Vec<u8>, ty: u16, id: u16, lang: u16, data: &[u8]) {
    u32le(res, data.len() as u32);
    u32le(res, 32);
    for x in [0xFFFF, ty, 0xFFFF, id] {
        u16le(res, x);
    }
    u32le(res, 0); // DataVersion
    u16le(res, 0x1030); // MOVEABLE | PURE | DISCARDABLE
    u16le(res, lang);
    u32le(res, 0); // Version
    u32le(res, 0); // Characteristics
    res.extend_from_slice(data);
    align4(res);
}

fn resources(ico: &[u8], version: &str) -> Vec<u8> {
    let rd16 = |o: usize| u16::from_le_bytes([ico[o], ico[o + 1]]);
    let rd32 = |o: usize| u32::from_le_bytes(ico[o..o + 4].try_into().unwrap());
    assert!(rd16(0) == 0 && rd16(2) == 1, "appmanager.ico: to nie plik .ico");
    let n = rd16(4) as usize;
    // pierwszy wpis pliku .res – pusty (znacznik formatu 32-bitowego)
    let mut res = Vec::new();
    u32le(&mut res, 0);
    u32le(&mut res, 32);
    for x in [0xFFFF, 0, 0xFFFF, 0] {
        u16le(&mut res, x);
    }
    res.extend_from_slice(&[0; 16]);

    let mut group = Vec::new();
    for x in [0, 1, n as u16] {
        u16le(&mut group, x);
    }
    for i in 0..n {
        let d = 6 + 16 * i;
        let (size, offset) = (rd32(d + 8), rd32(d + 12) as usize);
        let id = (i + 1) as u16;
        entry(&mut res, RT_ICON, id, LANG_EN_US, &ico[offset..offset + size as usize]);
        group.extend_from_slice(&ico[d..d + 8]); // szer., wys., kolory, 0, płaszczyzny, bity
        u32le(&mut group, size);
        u16le(&mut group, id);
    }
    entry(&mut res, RT_GROUP_ICON, 1, LANG_EN_US, &group);
    entry(&mut res, RT_VERSION, 1, LANG_EN_US, &version_info(version));
    entry(&mut res, RT_MANIFEST, 1, LANG_EN_US, MANIFEST.as_bytes());
    res
}

/// Węzeł VERSIONINFO: długość, długość wartości, typ (1 – tekst), klucz, wartość, dzieci.
fn node(key: &str, value: &[u8], value_len: u16, text: bool, children: &[Vec<u8>]) -> Vec<u8> {
    let mut v = vec![0, 0];
    u16le(&mut v, value_len);
    u16le(&mut v, text as u16);
    utf16z(&mut v, key);
    align4(&mut v);
    v.extend_from_slice(value);
    for c in children {
        align4(&mut v);
        v.extend_from_slice(c);
    }
    let len = v.len() as u16;
    v[..2].copy_from_slice(&len.to_le_bytes());
    v
}

fn string(key: &str, val: &str) -> Vec<u8> {
    let mut data = Vec::new();
    utf16z(&mut data, val);
    node(key, &data, (data.len() / 2) as u16, true, &[])
}

fn version_info(version: &str) -> Vec<u8> {
    // 26.11.4(-rc1) → 26.11.4.0
    let mut p = version
        .split('-')
        .next()
        .unwrap_or("")
        .split('.')
        .map(|x| x.parse::<u16>().unwrap_or(0));
    let [a, b, c] = [(); 3].map(|_| p.next().unwrap_or(0));
    let ms = (a as u32) << 16 | b as u32;
    let ls = (c as u32) << 16;
    let mut fixed = Vec::new();
    for x in [
        0xFEEF04BD,
        0x0001_0000,
        ms,
        ls,
        ms,
        ls,
        0x3F,
        0,
        0x0004_0004,
        1,
        0,
        0,
        0,
    ] {
        u32le(&mut fixed, x); // podpis, wersja struktury, wersje pliku i produktu, flagi, NT_WINDOWS32, VFT_APP
    }
    let strings = [
        ("CompanyName", "VizRS"),
        ("FileDescription", "VizRS AppManager"),
        ("FileVersion", version),
        ("InternalName", "vizrs-appmanager"),
        ("LegalCopyright", "MIT License"),
        ("OriginalFilename", "vizrs-appmanager.exe"),
        ("ProductName", "VizRS AppManager"),
        ("ProductVersion", version),
    ]
    .map(|(k, v)| string(k, v));
    let table = node("040904B0", &[], 0, true, &strings);
    let sfi = node("StringFileInfo", &[], 0, true, &[table]);
    let mut translation = Vec::new();
    u16le(&mut translation, LANG_EN_US);
    u16le(&mut translation, 1200); // Unicode
    let var = node("Translation", &translation, 4, false, &[]);
    let vfi = node("VarFileInfo", &[], 0, true, &[var]);
    node("VS_VERSION_INFO", &fixed, fixed.len() as u16, false, &[sfi, vfi])
}
