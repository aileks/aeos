fn main() {
    println!("cargo:rerun-if-changed=../../../icons/aeos.ico");
    println!("cargo:rerun-if-changed=aeos-shell.manifest");
    embed_resource::compile_for("aeos.rc", ["aeos-agent", "aeosctl"], embed_resource::NONE)
        .manifest_optional()
        .expect("embed the Aeos icon");
    embed_resource::compile_for("aeos-shell.rc", ["aeos-shell"], embed_resource::NONE)
        .manifest_required()
        .expect("embed the manifest for the recovery window");
}
