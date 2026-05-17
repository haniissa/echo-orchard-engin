use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    //1.Tell Cargo to rerun this script if the shaders change
    println!("cargo:return-if-changed=shaders/base.vert");
    println!("cargo:return-if-changed=shaders/base.frag");

    //2. Define the path to glslc (using your specific path)
    // Senior Note: In a final version, we'd look this up via environment
    let glslc_path = r"C:\VulkanSDK\1.3.283.0\glslc_shader\Bin\glslc.exe";

    let shader_dir = "shaders";
    let out_dir = env::var("OUT_DIR").unwrap();

    let shaders = [
        ("base.vert", "base_vert.spv"),
        ("base.frag", "base_frag.spv"),
    ];

    for (src, dst) in shaders {
        let src_path = format!("{}/{}", shader_dir, src);
        let dest_path = PathBuf::from(&out_dir).join(dst);

        let status = Command::new(glslc_path)
            .arg(&src_path)
            .arg("-o")
            .arg(&dest_path)
            .status()
            .expect(&format!("Failed to run glslc on {}", src));

        if !status.success() {
            panic!("Shader compilation failed for {}", src);
        }
    }
    //to access the compiled bytes from build.rs
    // let vert_spv = include_bytes!(concat!(env!("OUT_DIR"), "/base_vert.spv"));
    // let frag_spv = include_bytes!(concat!(env!("OUT_DIR"), "/base_frag.spv"));

    println!("cargo:info=Shaders compiled successfully to SPIR-V");
}
