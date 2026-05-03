use std::path::Path;

fn main() {
    let dist = Path::new("../frontend/dist");

    if dist.exists() {
        println!("cargo:rustc-cfg=frontend_embedded");
        println!("cargo:rerun-if-changed=../frontend/dist");
        println!("cargo:rerun-if-changed=../frontend/package.json");
    } else {
        println!(
            "cargo:warning=frontend/dist/ not found — run 'cd frontend && npm install && npm run build' first"
        );
        println!("cargo:warning=the binary will serve API only (no web UI)");
    }
}
