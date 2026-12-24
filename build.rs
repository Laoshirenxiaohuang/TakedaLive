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

fn compile_rc_msvc(out_dir: &Path) -> bool {
    let res_file = out_dir.join("app_icon.res");
    // Try rc.exe directly first (available in MSVC Developer Command Prompt / GitHub Actions windows-latest)
    let mut candidates: Vec<PathBuf> = vec![PathBuf::from("rc.exe"), PathBuf::from("rc")];
    if let Ok(sdk_dir) = env::var("WindowsSdkDir") {
        let bin = PathBuf::from(sdk_dir).join("bin");
        if let Ok(rd) = fs::read_dir(&bin) {
            let mut vers: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
            vers.sort();
            vers.reverse();
            for v in vers {
                let p = v.join("x64").join("rc.exe");
                if p.is_file() {
                    candidates.push(p);
                }
            }
        }
    }
    for rc in candidates {
        if let Ok(status) = Command::new(&rc)
            .args(["/nologo", "/I", "assets", "/fo"])
            .arg(&res_file)
            .arg("assets/app.rc")
            .status()
        {
            if status.success() && res_file.is_file() {
                println!("cargo:rustc-link-arg={}", res_file.display());
                return true;
            }
        }
    }
    false
}

fn compile_rc_gnu(out_dir: &Path) -> bool {
    let res_obj = out_dir.join("app_icon.o");
    for tool in ["x86_64-w64-mingw32-windres", "llvm-windres", "windres"] {
        if let Ok(status) = Command::new(tool)
            .args(["-I", "assets", "-i", "assets/app.rc", "-o"])
            .arg(&res_obj)
            .args(["-O", "coff"])
            .status()
        {
            if status.success() && res_obj.is_file() {
                println!("cargo:rustc-link-arg={}", res_obj.display());
                return true;
            }
        }
    }
    false
}

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));

    gzip_asset("web/index.html", &out_dir.join("index.html.gz"));
    gzip_asset("web/design.css", &out_dir.join("design.css.gz"));
    gzip_asset("web/hls.min.js", &out_dir.join("hls.min.js.gz"));
    gzip_asset("web/i18n.js", &out_dir.join("i18n.js.gz"));
    gzip_asset("web/app.js", &out_dir.join("app.js.gz"));

    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=assets/app.manifest");

    let target = env::var("TARGET").unwrap_or_default();
    if target.contains("windows") {
        let compiled = if target.contains("msvc") {
            compile_rc_msvc(&out_dir) || compile_rc_gnu(&out_dir)
        } else {
            compile_rc_gnu(&out_dir) || compile_rc_msvc(&out_dir)
        };
        if !compiled {
            panic!("Failed to compile assets/app.rc into Windows resource object (tried windres/llvm-windres/rc.exe)");
        }
    }
}
