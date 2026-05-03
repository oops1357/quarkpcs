use std::path::Path;

fn main() {
    let dist = Path::new("../frontend/dist");

    // If frontend not built, create a minimal placeholder so rust-embed can compile
    if !dist.exists() {
        std::fs::create_dir_all(dist).ok();
        let index = dist.join("index.html");
        if !index.exists() {
            std::fs::write(
                &index,
                r#"<!DOCTYPE html><html><head><meta charset="UTF-8">
<title>QuarkPCS</title></head>
<body style="font-family:sans-serif;max-width:600px;margin:80px auto;text-align:center">
<h1 style="color:#409eff">QuarkPCS</h1>
<p>API server is running.</p>
<p>Build the frontend: <code>cd frontend && npm install && npm run build</code></p>
</body></html>"#,
            )
            .ok();
        }
    }

    println!("cargo:rerun-if-changed=../frontend/dist");
    println!("cargo:rerun-if-changed=../frontend/package.json");
}
