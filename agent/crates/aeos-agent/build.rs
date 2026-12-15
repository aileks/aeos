fn main() {
    println!("cargo:rerun-if-changed=../../../icons/aeos.ico");
    embed_resource::compile("aeos.rc", embed_resource::NONE)
        .manifest_optional()
        .expect("embed the Aeos icon");
}
