fn main() {
    println!("cargo:rerun-if-changed=.generated/runtime-policy.json");
    let policy = std::fs::read_to_string(".generated/runtime-policy.json")
        .expect("请先执行 npm run prepare-package 生成运行配置");
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    std::fs::write(out.join("runtime-policy.json"), policy).unwrap();
    tauri_build::build();
    // tauri-build links its Windows resources to product binaries, not examples.
    // The native CI probe also needs the Common Controls v6 activation manifest.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile_for_examples(out.join("resource.rc"), embed_resource::NONE)
            .manifest_required()
            .unwrap();
    }
}
