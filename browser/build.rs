use std::{env,fs,path::PathBuf,process::Command};
fn main(){
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let sdk = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap()).join(r"Windows Kits\10\bin");
    let rc = fs::read_dir(sdk).unwrap().flatten().map(|d|d.path().join(r"x64\rc.exe")).filter(|p|p.is_file()).max().unwrap_or("rc.exe".into());
    let res=out.join("truel.res");
    assert!(Command::new(rc).args(["/nologo","/fo"]).arg(&res).arg("assets/truel.rc").status().expect("Windows SDK").success());
    println!("cargo:rustc-link-arg={}",res.display());
    for p in ["assets/truel.ico","assets/truel.rc","ui/index.html","ui/ui.css","ui/ui.js","assets/bosque.jpg","assets/tree.svg"]{
        println!("cargo:rerun-if-changed={p}");
    }
    let bytes=fs::read("assets/bosque.jpg").unwrap();
    let mut b64=String::new();
    let map=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    for c in bytes.chunks(3) {
        let n = ((c[0] as u32)<<16) | ((c.get(1).copied().unwrap_or(0) as u32)<<8) | (c.get(2).copied().unwrap_or(0) as u32);
        for i in 0..4 { b64.push(if i>c.len(){'='}else{map[((n>>(18-i*6))&63) as usize] as char}); }
    }
    let html = fs::read_to_string("ui/index.html").unwrap()
        .replace("@style",&fs::read_to_string("ui/ui.css").unwrap())
        .replace("@logic",&fs::read_to_string("ui/ui.js").unwrap())
        .replace("@tree",&fs::read_to_string("assets/tree.svg").unwrap())
        .replace("@forest",&b64);
    fs::write(out.join("truel.html"),html).unwrap();
}
