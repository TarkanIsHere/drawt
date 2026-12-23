fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=windows/drawt.rc");
        println!("cargo:rerun-if-changed=windows/drawt.ico");
        embed_resource::compile("windows/drawt.rc", embed_resource::NONE)
            .manifest_required()
            .expect("Drawt simgesi eklenemedi");
    }
}
