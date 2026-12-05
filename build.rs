use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

include!("src/crest_sdf.rs");

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/crest_sdf.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let Some(rc_path) = find_rc_exe() else {
        return;
    };

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let ico_path = out_dir.join("wa_icon.ico");
    let rc_file = out_dir.join("wa_icon.rc");
    let res_file = out_dir.join("wa_icon.res");

    fs::write(&ico_path, build_wa_ico_64()).expect("write wa_icon.ico");
    fs::write(&rc_file, "1 ICON \"wa_icon.ico\"\n").expect("write wa_icon.rc");

    let status = Command::new(rc_path)
        .current_dir(&out_dir)
        .args(["/nologo", "/fo"])
        .arg(&res_file)
        .arg(&rc_file)
        .status();

    if let Ok(st) = status
        && st.success()
    {
        println!(
            "cargo:rustc-link-arg-bin=nevermore-typewriter={}",
            res_file.display()
        );
    }
}

fn find_rc_exe() -> Option<PathBuf> {
    if let Ok(path) = env::var("PATH") {
        for dir in env::split_paths(&path) {
            let candidate = dir.join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    let kits_bin = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = fs::read_dir(kits_bin) {
        let mut versions: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|x| x.path())).collect();
        versions.sort();
        versions.reverse();
        for ver in versions {
            let candidate = ver.join("x64").join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn build_wa_ico_64() -> Vec<u8> {
    let size = 64u32;
    let pixel_bytes = (size * size * 4) as usize;
    let mask_row_bytes = (size.div_ceil(32) * 4) as usize;
    let mask_bytes = mask_row_bytes * size as usize;
    let dib_size = 40 + pixel_bytes + mask_bytes;

    let mut out = Vec::with_capacity(6 + 16 + dib_size);
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.push(size as u8);
    out.push(size as u8);
    out.push(0);
    out.push(0);
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&(dib_size as u32).to_le_bytes());
    out.extend_from_slice(&22u32.to_le_bytes());

    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(size as i32).to_le_bytes());
    out.extend_from_slice(&((size * 2) as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(pixel_bytes as u32).to_le_bytes());
    out.extend_from_slice(&[0u8; 16]);

    out.extend_from_slice(&render_wa_crest_pixels(size, true));
    out.resize(out.len() + mask_bytes, 0);
    out
}
