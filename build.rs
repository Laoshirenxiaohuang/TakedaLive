use flate2::write::GzEncoder;
use flate2::Compression;
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

fn gzip_asset(src: &str, dst: &Path) {
    println!("cargo:rerun-if-changed={}", src);
    let raw = fs::read(src).unwrap_or_else(|e| panic!("failed to read {}: {}", src, e));
    let mut enc = GzEncoder::new(Vec::with_capacity(raw.len() / 2), Compression::best());
    enc.write_all(&raw).expect("gzip write failed");
    let gz = enc.finish().expect("gzip finish failed");
    fs::write(dst, gz).unwrap_or_else(|e| panic!("failed to write {}: {}", dst.display(), e));
}

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));

    gzip_asset("web/index.html", &out_dir.join("index.html.gz"));
    gzip_asset("web/design.css", &out_dir.join("design.css.gz"));
    gzip_asset("web/hls.min.js", &out_dir.join("hls.min.js.gz"));

    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=assets/app.manifest");

    let res_obj = out_dir.join("app_icon.o");
    let mut compiled = false;
    for tool in ["x86_64-w64-mingw32-windres", "llvm-windres", "windres"] {
        if let Ok(status) = Command::new(tool)
            .args(["-I", "assets", "-i", "assets/app.rc", "-o"])
            .arg(&res_obj)
            .args(["-O", "coff"])
            .status()
        {
            if status.success() {
                compiled = true;
                break;
            }
        }
    }
    if !compiled {
        panic!("Failed to compile assets/app.rc into COFF resource object via windres");
    }
    println!("cargo:rustc-link-arg={}", res_obj.display());
}
