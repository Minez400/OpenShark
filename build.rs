fn main() {
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rerun-if-changed=assets/openshark.rc");
        println!("cargo:rerun-if-changed=assets/openshark.ico");
        embed_resource::compile("assets/openshark.rc", embed_resource::NONE)
            .manifest_required()
            .expect("failed to compile Windows icon resource (assets/openshark.rc)");
    }
}
