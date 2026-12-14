use std::path::Path;

fn main() {
    // libvgm-sys is currently a stub: it does not compile or link libVGM
    // yet (src/lib.rs is empty and nothing in the workspace depends on
    // libvgm-rs). The libVGM source tree is not vendored in this
    // repository, so its absence must not fail the workspace build --
    // warn instead of panicking. When real libVGM bindings land, place
    // the tree in libvgm-sys/libvgm or the workspace root (keeping its
    // own licence files) and build/link it here.
    let local_path = Path::new("libvgm");
    let workspace_path = Path::new("../libvgm");

    if local_path.exists() {
        println!("cargo:warning=Using local libvgm directory");
    } else if workspace_path.exists() {
        println!("cargo:warning=Using workspace root libvgm directory");
    } else {
        println!(
            "cargo:warning=libvgm source tree not present; libvgm-sys builds as an empty stub (no libVGM bindings yet)"
        );
    }
}
