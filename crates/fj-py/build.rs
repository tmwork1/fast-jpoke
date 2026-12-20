//! windows-gnu 向けリンク補助。
//!
//! maturin は abi3 + Windows の場合インタプリタを指定せずに PyO3 をビルドし
//! (`PYO3_USE_RAW_DYLIB=0` だと) `-lpython3` の検索パスが渡らない。
//! ここで `PYO3_PYTHON` (既定 `.venv/Scripts/python.exe`、.cargo/config.toml) の
//! `sys.base_prefix/libs` を検索パスに追加する (python3.lib は GNU ld でも読める)。
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=PYO3_PYTHON");
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if os != "windows" || env != "gnu" {
        return;
    }
    let python = std::env::var("PYO3_PYTHON").unwrap_or_else(|_| "python".into());
    let out = Command::new(&python)
        .args([
            "-c",
            "import os, sys; print(os.path.join(sys.base_prefix, 'libs'))",
        ])
        .output();
    match out {
        Ok(o) if o.status.success() => {
            let dir = String::from_utf8_lossy(&o.stdout).trim().to_string();
            println!("cargo:rustc-link-search=native={dir}");
        }
        _ => println!("cargo:warning=Python の libs ディレクトリを取得できません ({python})"),
    }
}
