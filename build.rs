use std::process::Command;

fn main() {
    // Compile handlebars templates
    let output = Command::new("handlebars")
        .args(&["--input", "assets/templates/", "--output", "src/templates/"])
        .output()
        .expect("Failed to compile handlebars templates");
    
    if !output.status.success() {
        panic!("Template compilation failed: {}", String::from_utf8_lossy(&output.stderr));
    }
    
    // Generate version info
    println!("cargo:rerun-if-changed=build.rs");
}
