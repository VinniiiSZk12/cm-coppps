// Stage 1: compile the dedicated main window and shared theme.
fn main() {
    println!("cargo:rerun-if-changed=ui/main.slint");
    println!("cargo:rerun-if-changed=ui/theme.slint");

    slint_build::compile("ui/main.slint")
        .expect("Falha ao compilar a interface Slint");
}
