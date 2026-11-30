fn main() {
    println!("cargo:rerun-if-changed=.generated/runtime-policy.json");
    let policy = std::fs::read_to_string(".generated/runtime-policy.json")
        .expect("请先执行 npm run prepare-package 生成运行配置");
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    std::fs::write(out.join("runtime-policy.json"), policy).unwrap();
    tauri_build::build()
}
