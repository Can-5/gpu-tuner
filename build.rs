fn main() {
    println!("cargo:rustc-link-lib=nvidia-ml");
    println!("cargo:rustc-link-search=/usr/lib64");
}
